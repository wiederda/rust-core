//! Plattformübergreifende Datei- und Verzeichnisoperationen.

use rust_core_error::{CoreError, Result};
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};

fn fs_error(action: &str, path: &Path, error: std::io::Error) -> CoreError {
    CoreError::Filesystem(format!("{action} '{}': {error}", path.display()))
}

/// Dateioperationen.
pub mod file_ops {
    use super::*;

    pub fn exists(path: &str) -> bool {
        Path::new(path).exists()
    }
    pub fn is_file(path: &str) -> bool {
        Path::new(path).is_file()
    }
    pub fn is_dir(path: &str) -> bool {
        Path::new(path).is_dir()
    }

    pub fn size(path: &str) -> std::io::Result<u64> {
        Ok(fs::metadata(path)?.len())
    }

    pub fn create(path: &str, content: &str) -> Result<()> {
        fs::write(path, content)
            .map_err(|e| fs_error("Datei kann nicht geschrieben werden", Path::new(path), e))
    }

    pub fn delete(path: &str) -> Result<()> {
        fs::remove_file(path)
            .map_err(|e| fs_error("Datei kann nicht gelöscht werden", Path::new(path), e))
    }

    pub fn read_bytes(path: &str) -> Result<Vec<u8>> {
        fs::read(path).map_err(|e| fs_error("Datei kann nicht gelesen werden", Path::new(path), e))
    }

    pub fn read_string(path: &str) -> Result<String> {
        fs::read_to_string(path)
            .map_err(|e| fs_error("Textdatei kann nicht gelesen werden", Path::new(path), e))
    }
}

/// Verzeichnisoperationen.
pub mod dir_ops {
    use super::*;

    pub fn create(path: &str, recursive: bool) -> Result<()> {
        let path = Path::new(path);
        let result = if recursive {
            fs::create_dir_all(path)
        } else {
            fs::create_dir(path)
        };
        result.map_err(|e| fs_error("Verzeichnis kann nicht erstellt werden", path, e))
    }

    pub fn delete(path: &str) -> Result<()> {
        fs::remove_dir_all(path)
            .map_err(|e| fs_error("Verzeichnis kann nicht gelöscht werden", Path::new(path), e))
    }

    /// Listet die direkten Einträge eines Verzeichnisses auf (keine Rekursion).
    pub fn list_files(path: &str) -> Result<Vec<String>> {
        let mut entries = Vec::new();
        for entry in fs::read_dir(path)
            .map_err(|e| fs_error("Verzeichnis kann nicht gelesen werden", Path::new(path), e))?
        {
            let entry = entry.map_err(|e| {
                CoreError::Filesystem(format!("Verzeichniseintrag kann nicht gelesen werden: {e}"))
            })?;
            entries.push(entry.file_name().to_string_lossy().into_owned());
        }
        entries.sort_unstable();
        Ok(entries)
    }

    /// Optionen für [`plan_tree`].
    #[derive(Debug, Clone, Copy)]
    pub struct WalkOptions {
        /// Symlinks folgen, statt sie zu überspringen.
        pub follow_symlinks: bool,
        /// Verzeichnisse als Einträge aufnehmen.
        pub include_directories: bool,
        /// Einträge je Verzeichnis nach Dateinamen sortieren.
        pub sort_by_name: bool,
    }

    impl Default for WalkOptions {
        fn default() -> Self {
            Self {
                follow_symlinks: false,
                include_directories: true,
                sort_by_name: true,
            }
        }
    }

    /// Ein Eintrag eines Verzeichnisplans.
    #[derive(Debug, Clone)]
    pub struct TreePlanEntry {
        /// Realer Pfad auf dem Datenträger.
        pub path: PathBuf,
        /// Relativer Name einschließlich des Wurzelordnernamens.
        pub name: PathBuf,
        pub is_dir: bool,
    }

    /// Ergebnis von [`plan_tree`].
    #[derive(Debug, Clone, Default)]
    pub struct TreePlan {
        pub entries: Vec<TreePlanEntry>,
        /// Summe der Dateigrößen in Bytes.
        pub total_bytes: u64,
        /// Übersprungene Einträge (Symlinks und Sonderdateien).
        pub skipped: u64,
    }

    /// Plant einen rekursiven Verzeichnisdurchlauf.
    ///
    /// Die Wurzel wird kanonisiert; `name` enthält den Wurzelordnernamen und
    /// danach den relativen Pfad. Symlinks und Sonderdateien werden gezählt,
    /// aber nicht aufgenommen. Einzelne nicht lesbare Einträge führen zu einem
    /// Fehler, damit kein unvollständiger Plan unbemerkt weiterverarbeitet wird.
    pub fn plan_tree(root: &Path, options: &WalkOptions) -> Result<TreePlan> {
        let root = root
            .canonicalize()
            .map_err(|error| fs_error("Verzeichnis kann nicht aufgelöst werden", root, error))?;
        let base = root
            .file_name()
            .map(PathBuf::from)
            .ok_or_else(|| CoreError::Filesystem("Ordnername nicht ermittelbar".to_owned()))?;

        let mut walker = walkdir::WalkDir::new(&root).follow_links(options.follow_symlinks);
        if options.sort_by_name {
            walker = walker.sort_by_file_name();
        }

        let mut plan = TreePlan::default();
        for entry in walker {
            let entry = entry.map_err(|error| {
                CoreError::Filesystem(format!("Verzeichnis kann nicht durchsucht werden: {error}"))
            })?;
            let relative = entry
                .path()
                .strip_prefix(&root)
                .expect("walkdir liefert Pfade unter root");
            let name = if relative.as_os_str().is_empty() {
                base.clone()
            } else {
                base.join(relative)
            };

            let file_type = entry.file_type();
            if file_type.is_dir() {
                if options.include_directories {
                    plan.entries.push(TreePlanEntry {
                        path: entry.path().to_path_buf(),
                        name,
                        is_dir: true,
                    });
                }
            } else if file_type.is_file() {
                plan.total_bytes += entry
                    .metadata()
                    .map_err(|error| {
                        CoreError::Filesystem(format!(
                            "Dateimetadaten können nicht gelesen werden: {error}"
                        ))
                    })?
                    .len();
                plan.entries.push(TreePlanEntry {
                    path: entry.path().to_path_buf(),
                    name,
                    is_dir: false,
                });
            } else {
                plan.skipped += 1;
            }
        }
        Ok(plan)
    }
}

/// Größenformatierung und Größenanalysen.
pub mod size_format {
    use super::*;

    pub fn format_bytes(bytes: u64) -> String {
        const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
        let mut value = bytes as f64;
        let mut unit = 0;
        while value >= 1024.0 && unit < UNITS.len() - 1 {
            value /= 1024.0;
            unit += 1;
        }
        if unit == 0 {
            format!("{bytes} B")
        } else {
            format!("{value:.2} {}", UNITS[unit])
        }
    }

    /// Formatiert Bytes kompakt mit dezimalen Einheitennamen und einer
    /// Dezimalstelle ab KiB, z. B. `512 B`, `1.0 KB`, `1.5 MB`, `2.3 GB`.
    ///
    /// Im Gegensatz zu [`format_bytes`] werden dezimale Namen (`KB`, `MB`, ...)
    /// statt IEC-Namen (`KiB`, `MiB`, ...) verwendet. Oberhalb von TB bleibt die
    /// Einheit TB erhalten.
    pub fn format_bytes_compact(bytes: u64) -> String {
        const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
        let mut value = bytes as f64;
        let mut unit = 0;
        while value >= 1024.0 && unit < UNITS.len() - 1 {
            value /= 1024.0;
            unit += 1;
        }
        if unit == 0 {
            format!("{bytes} B")
        } else {
            format!("{value:.1} {}", UNITS[unit])
        }
    }

    /// Formatiert eine Zahl mit Tausendertrennzeichen.
    ///
    /// Das Trennzeichen wird vom Aufrufer festgelegt, damit die Funktion nicht
    /// an eine Sprache oder ein Gebietsschema gebunden ist.
    pub fn format_thousands(value: u64, separator: char) -> String {
        let digits = value.to_string();
        let mut formatted = String::with_capacity(digits.len() + digits.len() / 3);

        for (index, character) in digits.chars().rev().enumerate() {
            if index > 0 && index % 3 == 0 {
                formatted.push(separator);
            }
            formatted.push(character);
        }

        formatted.chars().rev().collect()
    }

    /// Liefert Erweiterung und Größe der größten Datei unterhalb des Verzeichnisses.
    pub fn get_largest_file_type(dir: &str) -> Result<String> {
        let mut largest: Option<(u64, String)> = None;
        for entry in walkdir::WalkDir::new(dir).follow_links(false) {
            let entry = entry.map_err(|e| {
                CoreError::Filesystem(format!("Verzeichnis kann nicht durchsucht werden: {e}"))
            })?;
            if !entry.file_type().is_file() {
                continue;
            }
            let size = entry
                .metadata()
                .map_err(|e| {
                    CoreError::Filesystem(format!("Metadaten können nicht gelesen werden: {e}"))
                })?
                .len();
            if largest
                .as_ref()
                .is_none_or(|(largest_size, _)| size > *largest_size)
            {
                let extension = entry
                    .path()
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_owned();
                largest = Some((size, extension));
            }
        }
        match largest {
            Some((size, extension)) => Ok(format!(
                "{}, {} bytes",
                if extension.is_empty() {
                    "(ohne Erweiterung)"
                } else {
                    &extension
                },
                size
            )),
            None => Ok("Keine Dateien gefunden".to_owned()),
        }
    }
}

/// Dateimetadaten.
pub mod file_metadata {
    use super::*;

    #[derive(Debug, Clone)]
    pub struct FileMetadata {
        pub size: u64,
        pub created: Option<std::time::SystemTime>,
        pub modified: Option<std::time::SystemTime>,
        pub is_readonly: bool,
    }

    pub fn get_metadata(path: &str) -> Result<FileMetadata> {
        let metadata = fs::metadata(path).map_err(|e| {
            fs_error(
                "Dateimetadaten können nicht gelesen werden",
                Path::new(path),
                e,
            )
        })?;
        Ok(FileMetadata {
            size: metadata.len(),
            created: metadata.created().ok(),
            modified: metadata.modified().ok(),
            is_readonly: metadata.permissions().readonly(),
        })
    }
}

/// Dateiberechtigungen. Auf Unix werden POSIX-Modi unterstützt. Auf Windows wird
/// der Schreibschutz abgebildet; andere POSIX-Bits sind dort nicht verfügbar.
pub mod permissions {
    use super::*;

    pub fn get_permissions(path: &str) -> Result<u32> {
        let metadata = fs::metadata(path).map_err(|e| {
            fs_error(
                "Berechtigungen können nicht gelesen werden",
                Path::new(path),
                e,
            )
        })?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            Ok(metadata.permissions().mode() & 0o777)
        }
        #[cfg(windows)]
        {
            Ok(if metadata.permissions().readonly() {
                0o444
            } else {
                0o666
            })
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = metadata;
            Err(CoreError::Filesystem(
                "Berechtigungen werden auf dieser Plattform nicht unterstützt".to_owned(),
            ))
        }
    }

    pub fn set_permissions(path: &str, mode: u32) -> Result<()> {
        let path_ref = Path::new(path);
        let mut permissions = fs::metadata(path_ref)
            .map_err(|e| fs_error("Berechtigungen können nicht gelesen werden", path_ref, e))?
            .permissions();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            permissions.set_mode(mode & 0o777);
        }
        #[cfg(windows)]
        {
            permissions.set_readonly(mode & 0o222 == 0);
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = mode;
            return Err(CoreError::Filesystem(
                "Berechtigungen werden auf dieser Plattform nicht unterstützt".to_owned(),
            ));
        }
        fs::set_permissions(path_ref, permissions)
            .map_err(|e| fs_error("Berechtigungen können nicht gesetzt werden", path_ref, e))
    }
}

/// Temporäre Dateien und Verzeichnisse.
pub mod temp {
    use super::*;

    pub fn create_temp_dir(prefix: &str) -> Result<String> {
        let dir = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir()
            .map_err(|e| {
                CoreError::Filesystem(format!(
                    "Temporäres Verzeichnis kann nicht erstellt werden: {e}"
                ))
            })?;
        let path = dir.keep();
        Ok(path.to_string_lossy().into_owned())
    }

    pub fn delete_temp_dir(path: &str) -> Result<()> {
        fs::remove_dir_all(path).map_err(|e| {
            fs_error(
                "Temporäres Verzeichnis kann nicht gelöscht werden",
                Path::new(path),
                e,
            )
        })
    }
}

/// Sichere Dateioperationen.
pub mod safe_ops {
    use super::*;

    /// Schreibt eine Datei über eine temporäre Datei im selben Verzeichnis und ersetzt anschließend das Ziel.
    pub fn safe_write(path: &str, content: &str) -> Result<()> {
        let target = Path::new(path);
        let parent = target
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent)
            .map_err(|e| fs_error("Zielverzeichnis kann nicht erstellt werden", parent, e))?;
        let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| {
            CoreError::Filesystem(format!("Temporäre Datei kann nicht erstellt werden: {e}"))
        })?;
        temp.write_all(content.as_bytes()).map_err(|e| {
            CoreError::Filesystem(format!(
                "Temporäre Datei kann nicht geschrieben werden: {e}"
            ))
        })?;
        temp.as_file().sync_all().map_err(|e| {
            CoreError::Filesystem(format!(
                "Temporäre Datei kann nicht synchronisiert werden: {e}"
            ))
        })?;
        temp.persist(target).map_err(|e| {
            CoreError::Filesystem(format!(
                "Datei '{}' kann nicht ersetzt werden: {}",
                target.display(),
                e.error
            ))
        })?;
        Ok(())
    }

    /// Liest eine UTF-8-Datei. Es findet keine Prüfsummenprüfung statt.
    pub fn safe_read(path: &str) -> Result<String> {
        fs::read_to_string(path)
            .map_err(|e| fs_error("Datei kann nicht gelesen werden", Path::new(path), e))
    }

    /// Ergebnis einer atomaren Veröffentlichung.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PublishOutcome {
        /// Das Ziel wurde geschrieben.
        Published,
        /// Das Ziel existierte bereits und wurde nicht überschrieben.
        AlreadyExists,
    }

    /// Erzeugt eine eindeutige Teildatei im Verzeichnis von `target`.
    ///
    /// Der Name beginnt mit dem Zielnamen und endet auf `.part`. Die Datei wird
    /// exklusiv angelegt und ist auf Unix nur für den Eigentümer lesbar/schreibbar.
    pub fn create_unique_part_file(target: &Path) -> Result<(PathBuf, fs::File)> {
        let parent = target
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let prefix = target
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("datei");

        let file = tempfile::Builder::new()
            .prefix(prefix)
            .suffix(".part")
            .tempfile_in(parent)
            .map_err(|error| {
                CoreError::Filesystem(format!(
                    "Temporäre Datei zu '{}' kann nicht erstellt werden: {error}",
                    target.display()
                ))
            })?;

        let (file, path) = file.keep().map_err(|error| {
            CoreError::Filesystem(format!(
                "Temporäre Datei zu '{}' kann nicht freigegeben werden: {}",
                target.display(),
                error.error
            ))
        })?;
        Ok((path, file))
    }

    /// Liefert den Nachbarpfad für eine spätere Veröffentlichung, z. B. `name.part`.
    pub fn sibling_part_path(target: &Path) -> PathBuf {
        let mut name = target.as_os_str().to_owned();
        name.push(".part");
        PathBuf::from(name)
    }

    /// Veröffentlicht eine zuvor geschriebene Teildatei als `target`.
    ///
    /// Ohne `force` wird `hard_link` verwendet, damit ein bereits vorhandenes
    /// Ziel nicht überschrieben wird. Mit `force` ersetzt `rename` das Ziel.
    /// Nach Erfolg ist die Teildatei entfernt; bei `AlreadyExists` bleibt sie
    /// erhalten und muss vom Aufrufer gelöscht werden.
    pub fn publish_file(part: &Path, target: &Path, force: bool) -> Result<PublishOutcome> {
        if force {
            fs::rename(part, target)
                .map_err(|error| fs_error("Datei kann nicht ersetzt werden", target, error))?;
            return Ok(PublishOutcome::Published);
        }

        match fs::hard_link(part, target) {
            Ok(()) => {
                // Das Ziel ist bereits gültig; ein verbleibender Rest der
                // Teildatei ist kein Grund, die Veröffentlichung als Fehler zu melden.
                let _ = fs::remove_file(part);
                Ok(PublishOutcome::Published)
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                Ok(PublishOutcome::AlreadyExists)
            }
            Err(error) => Err(fs_error(
                "Datei kann nicht veröffentlicht werden",
                target,
                error,
            )),
        }
    }

    /// Veröffentlicht ein zuvor aufgebautes Verzeichnis als `target`.
    ///
    /// Ein vorhandenes Ziel wird nie überschrieben. Zwischen Existenzprüfung und
    /// Umbenennen besteht ein kleines Zeitfenster (TOCTOU); der Aufrufer sollte
    /// das Zielverzeichnis nicht parallel anlegen.
    pub fn publish_dir(part: &Path, target: &Path) -> Result<PublishOutcome> {
        if target.exists() {
            return Ok(PublishOutcome::AlreadyExists);
        }
        fs::rename(part, target).map_err(|error| {
            fs_error(
                "Verzeichnis kann nicht veröffentlicht werden",
                target,
                error,
            )
        })?;
        Ok(PublishOutcome::Published)
    }
}

/// Pfadnormalisierung und einfache Pfadprüfung.
pub mod path_handling {
    use super::*;

    /// Entfernt überflüssige aktuelle Verzeichnis-Komponenten und löst
    /// lexikalische Elternverzeichnis-Komponenten auf.
    pub fn normalize_path(path: &str) -> String {
        let mut normalized = PathBuf::new();

        for component in Path::new(path).components() {
            match component {
                Component::CurDir => {}
                Component::ParentDir => {
                    if !normalized.pop() {
                        normalized.push("..");
                    }
                }
                other => normalized.push(other.as_os_str()),
            }
        }

        normalized.to_string_lossy().into_owned()
    }

    /// Hängt eine Endung an den Dateinamen an, ohne eine vorhandene Endung zu
    /// ersetzen: `brief.txt` + `ctx` → `brief.txt.ctx`.
    ///
    /// Liefert `None`, wenn kein Dateiname bestimmbar ist (z. B. bei `..` oder
    /// einer leeren Endung). Die Funktion legt keine Datei an.
    pub fn with_appended_extension(path: &Path, extension: &str) -> Option<PathBuf> {
        let extension = extension.trim_start_matches('.');
        if extension.is_empty() {
            return None;
        }

        let base = if path.file_name().is_some() {
            path.to_path_buf()
        } else {
            path.canonicalize().ok()?
        };

        let name = base.file_name()?;
        let mut appended = name.to_os_string();
        appended.push(format!(".{extension}"));
        Some(base.with_file_name(appended))
    }

    /// Entfernt eine angehängte Endung vom Dateinamen: `brief.txt.ctx` + `ctx`
    /// → `brief.txt`.
    ///
    /// Liefert `None`, wenn die Endung fehlt, der Rest leer wäre oder der
    /// Dateiname kein gültiges UTF-8 ist.
    pub fn strip_appended_extension(path: &Path, extension: &str) -> Option<PathBuf> {
        let extension = extension.trim_start_matches('.');
        if extension.is_empty() {
            return None;
        }

        let name = path.file_name()?.to_str()?;
        let suffix = format!(".{extension}");
        let stripped = name.strip_suffix(&suffix)?;
        if stripped.is_empty() {
            return None;
        }
        Some(path.with_file_name(stripped))
    }

    /// Prüft, ob ein Pfad innerhalb des Basisverzeichnisses liegt.
    ///
    /// Das Basisverzeichnis muss existieren. Existierende Pfadbestandteile
    /// werden kanonisiert, damit Symlinks/Junctions berücksichtigt werden.
    /// Bei einem nicht existierenden Ziel wird der nächste existierende
    /// Vorfahr geprüft und anschließend der verbleibende Pfad angehängt.
    ///
    /// Hinweis: Dies ist eine Pfadprüfung, aber kein Schutz gegen
    /// nebenläufige Änderungen am Dateisystem (TOCTOU).
    pub fn is_safe_path(path: &str, base: &str) -> bool {
        let base_path = match Path::new(base).canonicalize() {
            Ok(path) => path,
            Err(_) => return false,
        };

        let candidate = Path::new(path);
        let absolute = if candidate.is_absolute() {
            candidate.to_path_buf()
        } else {
            base_path.join(candidate)
        };

        // Erst lexikalisch normalisieren, damit ".." nicht die
        // anschließende Komponentenprüfung umgehen kann.
        let normalized = PathBuf::from(normalize_path(&absolute.to_string_lossy()));

        // Vorhandene Pfade direkt kanonisieren.
        if let Ok(canonical) = normalized.canonicalize() {
            return canonical.starts_with(&base_path);
        }

        // Bei einem noch nicht vorhandenen Ziel den nächsten existierenden
        // Vorfahren suchen. symlink_metadata erkennt auch defekte Symlinks;
        // diese werden anschließend durch canonicalize abgelehnt.
        let mut current = normalized.as_path();
        let mut remainder = Vec::new();

        while fs::symlink_metadata(current).is_err() {
            let Some(name) = current.file_name() else {
                return false;
            };
            remainder.push(name.to_os_string());

            let Some(parent) = current.parent() else {
                return false;
            };
            current = parent;
        }

        let canonical_parent = match current.canonicalize() {
            Ok(path) => path,
            Err(_) => return false,
        };

        if !canonical_parent.starts_with(&base_path) {
            return false;
        }

        let mut resolved_candidate = canonical_parent;
        for component in remainder.iter().rev() {
            resolved_candidate.push(component);
        }

        resolved_candidate.starts_with(&base_path)
    }
}

pub fn get_temp_dir() -> Result<String> {
    Ok(std::env::temp_dir().to_string_lossy().into_owned())
}

pub fn ensure_dir(path: &str) -> Result<()> {
    fs::create_dir_all(path)
        .map_err(|e| fs_error("Verzeichnis kann nicht erstellt werden", Path::new(path), e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_sizes() {
        assert_eq!(size_format::format_bytes(0), "0 B");
        assert_eq!(size_format::format_bytes(1024), "1.00 KiB");
    }

    #[test]
    fn formats_compact_sizes() {
        for (bytes, expected) in [
            (0, "0 B"),
            (512, "512 B"),
            (1024, "1.0 KB"),
            (1536, "1.5 KB"),
            (1024 * 1024, "1.0 MB"),
            (1024 * 1024 * 1024, "1.0 GB"),
            (1024 * 1024 * 1024 * 1024, "1.0 TB"),
            (1024 * 1024 * 1024 * 1024 * 1024, "1024.0 TB"),
        ] {
            assert_eq!(size_format::format_bytes_compact(bytes), expected);
        }
    }

    #[test]
    fn formats_thousands() {
        assert_eq!(size_format::format_thousands(0, '.'), "0");
        assert_eq!(size_format::format_thousands(999, '.'), "999");
        assert_eq!(size_format::format_thousands(1_000, '.'), "1.000");
        assert_eq!(size_format::format_thousands(1_234_567, '.'), "1.234.567");
        assert_eq!(size_format::format_thousands(1_234_567, ','), "1,234,567");
    }

    #[test]
    fn safe_write_and_read_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.txt");
        safe_ops::safe_write(path.to_str().unwrap(), "test").unwrap();
        assert_eq!(safe_ops::safe_read(path.to_str().unwrap()).unwrap(), "test");
    }

    #[test]
    fn appends_and_strips_extensions() {
        let path = Path::new("ordner/brief.txt");
        assert_eq!(
            path_handling::with_appended_extension(path, "ctx").unwrap(),
            PathBuf::from("ordner/brief.txt.ctx")
        );
        assert_eq!(
            path_handling::with_appended_extension(path, ".ctx").unwrap(),
            PathBuf::from("ordner/brief.txt.ctx")
        );
        assert_eq!(
            path_handling::strip_appended_extension(Path::new("ordner/brief.txt.ctx"), "ctx")
                .unwrap(),
            PathBuf::from("ordner/brief.txt")
        );
        assert!(path_handling::with_appended_extension(path, "").is_none());
        assert!(path_handling::strip_appended_extension(Path::new("brief.txt"), "ctx").is_none());
        assert!(path_handling::strip_appended_extension(Path::new(".ctx"), "ctx").is_none());
    }

    #[test]
    fn publishes_part_file_without_overwriting() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("ziel.bin");

        let (part, mut file) = safe_ops::create_unique_part_file(&target).unwrap();
        file.write_all(b"inhalt").unwrap();
        file.sync_all().unwrap();
        drop(file);
        let part_name = part.file_name().unwrap().to_string_lossy();
        assert!(part_name.starts_with("ziel.bin"));
        assert!(part_name.ends_with(".part"));

        assert_eq!(
            safe_ops::publish_file(&part, &target, false).unwrap(),
            safe_ops::PublishOutcome::Published
        );
        assert_eq!(fs::read(&target).unwrap(), b"inhalt");
        assert!(!part.exists());

        let (second, mut file) = safe_ops::create_unique_part_file(&target).unwrap();
        file.write_all(b"neu").unwrap();
        drop(file);
        assert_eq!(
            safe_ops::publish_file(&second, &target, false).unwrap(),
            safe_ops::PublishOutcome::AlreadyExists
        );
        assert_eq!(fs::read(&target).unwrap(), b"inhalt");
        assert!(second.exists());
        fs::remove_file(&second).unwrap();
    }

    #[test]
    fn publishes_part_file_with_force() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("ziel.bin");
        fs::write(&target, b"alt").unwrap();

        let (part, mut file) = safe_ops::create_unique_part_file(&target).unwrap();
        file.write_all(b"neu").unwrap();
        drop(file);
        assert_eq!(
            safe_ops::publish_file(&part, &target, true).unwrap(),
            safe_ops::PublishOutcome::Published
        );
        assert_eq!(fs::read(&target).unwrap(), b"neu");
        assert!(!part.exists());
    }

    #[test]
    fn publishes_dir_without_overwriting() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("ausgabe");
        let part = safe_ops::sibling_part_path(&target);
        fs::create_dir(&part).unwrap();

        assert_eq!(
            safe_ops::publish_dir(&part, &target).unwrap(),
            safe_ops::PublishOutcome::Published
        );
        assert!(target.is_dir());
        assert!(!part.exists());

        let part = safe_ops::sibling_part_path(&target);
        fs::create_dir(&part).unwrap();
        assert_eq!(
            safe_ops::publish_dir(&part, &target).unwrap(),
            safe_ops::PublishOutcome::AlreadyExists
        );
        assert!(part.is_dir());
        fs::remove_dir_all(&part).unwrap();
    }

    #[test]
    fn plans_tree_with_relative_names() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("quelle");
        fs::create_dir_all(root.join("unter")).unwrap();
        fs::write(root.join("a.txt"), b"abc").unwrap();
        fs::write(root.join("unter/b.txt"), b"12345").unwrap();

        let plan = dir_ops::plan_tree(&root, &dir_ops::WalkOptions::default()).unwrap();
        assert_eq!(plan.total_bytes, 8);
        assert_eq!(plan.skipped, 0);
        assert!(
            plan.entries
                .iter()
                .any(|entry| entry.is_dir && entry.name.as_path() == Path::new("quelle/unter"))
        );
        assert!(
            plan.entries.iter().any(|entry| {
                !entry.is_dir && entry.name.as_path() == Path::new("quelle/a.txt")
            })
        );
        assert!(plan.entries.iter().any(|entry| {
            !entry.is_dir && entry.name.as_path() == Path::new("quelle/unter/b.txt")
        }));
    }
}
