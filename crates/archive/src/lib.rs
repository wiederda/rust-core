//! Archivfunktionen für RustCore-Anwendungen.
//!
//! Die erste Ausbaustufe stellt das Erstellen von ZIP-Archiven mit
//! DEFLATE-Kompression bereit. Archiviert werden nur explizit angegebene
//! Dateien; Verzeichnisse werden nicht automatisch rekursiv eingebunden.

use rust_core_error::{CoreError, Result};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Ein Eintrag für ein zu erstellendes ZIP-Archiv.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZipEntry {
    /// Quellpfad auf dem lokalen Dateisystem.
    pub source: PathBuf,
    /// Name innerhalb des Archivs (mit `/` als Trenner).
    pub archive_name: String,
}

impl ZipEntry {
    pub fn new(source: impl AsRef<Path>, archive_name: impl Into<String>) -> Self {
        Self {
            source: source.as_ref().to_path_buf(),
            archive_name: archive_name.into(),
        }
    }
}

/// Prüft, ob ein Archivname sicher ist und keine Pfadausbrüche enthält.
pub fn is_safe_archive_name(name: &str) -> bool {
    if name.is_empty() || name.starts_with('/') || name.starts_with('\\') || name.contains('\0') {
        return false;
    }
    if name.contains(':') {
        return false;
    }
    name.split(['/', '\\'])
        .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// Erstellt ein ZIP-Archiv aus den übergebenen Dateien.
///
/// Das Archiv wird zunächst in eine temporäre Datei im selben Verzeichnis
/// geschrieben und erst nach erfolgreichem Abschluss an den Zielpfad
/// verschoben. Ein bestehendes Archiv wird nur mit `overwrite = true` ersetzt.
pub fn create_zip(zip_path: &Path, entries: &[ZipEntry], overwrite: bool) -> Result<()> {
    if zip_path.is_dir() {
        return Err(CoreError::Validation(format!(
            "ZIP-Ziel '{}' ist ein Verzeichnis",
            zip_path.display()
        )));
    }
    if zip_path.exists() && !overwrite {
        return Err(CoreError::Validation(format!(
            "ZIP-Datei '{}' existiert bereits",
            zip_path.display()
        )));
    }
    if entries.is_empty() {
        return Err(CoreError::Validation(
            "ZIP-Archiv benötigt mindestens einen Eintrag".to_owned(),
        ));
    }

    let parent = zip_path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent).map_err(|error| {
        CoreError::Filesystem(format!(
            "ZIP-Verzeichnis '{}' kann nicht erstellt werden: {error}",
            parent.display()
        ))
    })?;

    let mut seen = std::collections::HashSet::new();
    for entry in entries {
        if !is_safe_archive_name(&entry.archive_name) {
            return Err(CoreError::Validation(format!(
                "Unsicherer Archivname: '{}'",
                entry.archive_name
            )));
        }
        if !seen.insert(entry.archive_name.replace('\\', "/")) {
            return Err(CoreError::Validation(format!(
                "Doppelter Archivname: '{}'",
                entry.archive_name
            )));
        }
        if !entry.source.is_file() {
            return Err(CoreError::Filesystem(format!(
                "ZIP-Quelldatei '{}' existiert nicht",
                entry.source.display()
            )));
        }
    }

    let mut temporary = tempfile::Builder::new()
        .prefix(".rustbuilder-zip-")
        .suffix(".tmp")
        .tempfile_in(parent)
        .map_err(|error| {
            CoreError::Filesystem(format!(
                "Temporäre ZIP-Datei kann nicht erstellt werden: {error}"
            ))
        })?;

    {
        let mut writer = zip::ZipWriter::new(temporary.as_file_mut());
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .unix_permissions(0o644);
        for entry in entries {
            let archive_name = entry.archive_name.replace('\\', "/");
            writer.start_file(&archive_name, options).map_err(|error| {
                CoreError::Filesystem(format!("ZIP-Eintrag kann nicht erstellt werden: {error}"))
            })?;
            let mut source = std::fs::File::open(&entry.source).map_err(|error| {
                CoreError::Filesystem(format!(
                    "Quelldatei '{}' kann nicht geöffnet werden: {error}",
                    entry.source.display()
                ))
            })?;
            std::io::copy(&mut source, &mut writer).map_err(|error| {
                CoreError::Filesystem(format!(
                    "Datei '{}' kann nicht in das ZIP-Archiv geschrieben werden: {error}",
                    entry.source.display()
                ))
            })?;
        }
        let file = writer.finish().map_err(|error| {
            CoreError::Filesystem(format!(
                "ZIP-Archiv kann nicht abgeschlossen werden: {error}"
            ))
        })?;
        file.flush().map_err(|error| {
            CoreError::Filesystem(format!("ZIP-Archiv kann nicht geleert werden: {error}"))
        })?;
        file.sync_all().map_err(|error| {
            CoreError::Filesystem(format!(
                "ZIP-Archiv kann nicht synchronisiert werden: {error}"
            ))
        })?;
    }

    if zip_path.exists() {
        std::fs::remove_file(zip_path).map_err(|error| {
            CoreError::Filesystem(format!(
                "Bestehende ZIP-Datei '{}' kann nicht ersetzt werden: {error}",
                zip_path.display()
            ))
        })?;
    }
    temporary.persist(zip_path).map_err(|error| {
        CoreError::Filesystem(format!(
            "ZIP-Archiv kann nicht nach '{}' verschoben werden: {}",
            zip_path.display(),
            error.error
        ))
    })?;
    Ok(())
}

/// Liest die Eintragsnamen eines ZIP-Archivs in Archivreihenfolge.
pub fn list_zip_names(zip_path: &Path) -> Result<Vec<String>> {
    let file = std::fs::File::open(zip_path).map_err(|error| {
        CoreError::Filesystem(format!(
            "ZIP-Archiv '{}' kann nicht geöffnet werden: {error}",
            zip_path.display()
        ))
    })?;
    let mut archive = zip::ZipArchive::new(file).map_err(|error| {
        CoreError::Filesystem(format!(
            "ZIP-Archiv '{}' ist ungültig: {error}",
            zip_path.display()
        ))
    })?;
    let mut names = Vec::with_capacity(archive.len());
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(|error| {
            CoreError::Filesystem(format!("ZIP-Eintrag kann nicht gelesen werden: {error}"))
        })?;
        names.push(entry.name().to_owned());
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsafe_archive_names() {
        assert!(is_safe_archive_name("README.md"));
        assert!(is_safe_archive_name("docs/README.md"));
        assert!(!is_safe_archive_name("../secret.txt"));
        assert!(!is_safe_archive_name("/abs/path"));
        assert!(!is_safe_archive_name("C:\\temp\\file.txt"));
        assert!(!is_safe_archive_name(""));
    }

    #[test]
    fn creates_zip_with_files() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("hello.txt");
        std::fs::write(&source, b"hello world").unwrap();
        let zip_path = directory.path().join("out.zip");
        create_zip(&zip_path, &[ZipEntry::new(&source, "hello.txt")], false).unwrap();
        assert!(zip_path.is_file());

        let file = std::fs::File::open(&zip_path).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        let mut entry = archive.by_name("hello.txt").unwrap();
        let mut content = String::new();
        std::io::Read::read_to_string(&mut entry, &mut content).unwrap();
        assert_eq!(content, "hello world");
    }

    #[test]
    fn does_not_overwrite_existing_zip_without_flag() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("hello.txt");
        std::fs::write(&source, b"hello").unwrap();
        let zip_path = directory.path().join("out.zip");
        std::fs::write(&zip_path, b"existing").unwrap();
        let result = create_zip(&zip_path, &[ZipEntry::new(&source, "hello.txt")], false);
        assert!(result.is_err());
        assert_eq!(std::fs::read(&zip_path).unwrap(), b"existing");

        create_zip(&zip_path, &[ZipEntry::new(&source, "hello.txt")], true).unwrap();
    }
}
