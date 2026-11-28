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
}
