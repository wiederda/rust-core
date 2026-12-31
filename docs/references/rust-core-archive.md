# rust-core-archive

Archivfunktionen für RustCore-Anwendungen. Die erste Ausbaustufe erstellt
ZIP-Archive mit DEFLATE-Kompression und liest Eintragsnamen aus ZIP-Dateien.
Archiviert werden nur explizit angegebene Dateien; Verzeichnisse werden nicht
automatisch rekursiv eingebunden.

- Crate: `rust-core-archive` (Bibliotheksname `rust_core_archive`)
- Abhängigkeiten: `rust-core-error`, `zip` 2.6 (Feature `deflate`), `tempfile`
- Plattform: plattformneutral

## Einbindung

```toml
[dependencies]
rust-core-archive = { git = "https://github.com/wiederda/rust-core", package = "rust-core-archive" }
```

## Öffentliche API

### `struct ZipEntry`

```rust
pub struct ZipEntry {
    pub source: PathBuf,      // Quellpfad auf dem lokalen Dateisystem
    pub archive_name: String, // Name im Archiv, mit `/` als Trenner
}
```

- Leitet `Debug`, `Clone`, `PartialEq`, `Eq` ab.
- `ZipEntry::new(source: impl AsRef<Path>, archive_name: impl Into<String>) -> Self`
  erstellt einen Eintrag.

### Funktionen

| Funktion | Signatur | Verhalten |
|---|---|---|
| `is_safe_archive_name` | `pub fn is_safe_archive_name(name: &str) -> bool` | Lehnt leere Namen, führende `/` oder `\`, Nullbytes, `:` sowie Komponenten `.` und `..` ab (Trennung an `/` und `\`); verhindert Pfadausbrüche |
| `create_zip` | `pub fn create_zip(zip_path: &Path, entries: &[ZipEntry], overwrite: bool) -> Result<()>` | Erstellt ein ZIP-Archiv (DEFLATE, Unix-Berechtigungen `0o644`) aus den übergebenen Dateien |
| `list_zip_names` | `pub fn list_zip_names(zip_path: &Path) -> Result<Vec<String>>` | Liest die Eintragsnamen in Archivreihenfolge |

### Verhalten von `create_zip`

- Fehler (`CoreError::Validation`):
  - `zip_path` ist ein Verzeichnis.
  - `zip_path` existiert und `overwrite` ist `false`.
  - `entries` ist leer.
  - Ein Archivname ist unsicher (`is_safe_archive_name`).
  - Ein Archivname kommt doppelt vor (nach Vereinheitlichung von `\` zu `/`).
- Fehler (`CoreError::Filesystem`):
  - Eine Quelldatei existiert nicht oder ist keine Datei.
  - Temporäre Datei, Verzeichnis, Eintrag, Kopieren, Abschluss, Synchronisation, Entfernen des Ziels oder Verschieben schlagen fehl.
- Ablauf:
  - Legt das Zielverzeichnis an.
  - Schreibt das Archiv in eine temporäre Datei `.rustbuilder-zip-*.tmp` im
    selben Verzeichnis, kopiert die Quelldateien per DEFLATE hinein, ruft
    `finish`, `flush` und `sync_all` auf.
  - Entfernt ein vorhandenes Ziel nur bei `overwrite = true` und verschiebt die
    temporäre Datei anschließend an den Zielpfad (`persist`).
  - Backslashes in `archive_name` werden beim Schreiben zu `/`.

## Beispiel

```rust
use std::path::Path;
use rust_core_archive::{create_zip, list_zip_names, ZipEntry};

let entries = [ZipEntry::new("bericht.txt", "bericht.txt")];
create_zip(Path::new("ausgabe.zip"), &entries, false)?;
assert_eq!(list_zip_names(Path::new("ausgabe.zip"))?, vec!["bericht.txt"]);
# Ok::<(), rust_core_error::CoreError>(())
```

## Hinweise und Grenzen

- Nur Dateien werden archiviert; Verzeichnisse müssen vom Aufrufer rekursiv
  aufgelistet werden (z. B. mit `rust-core-filesystem::dir_ops::plan_tree`).
- `create_zip` ist nicht vollständig atomar, wenn `overwrite = true`: Das
  vorhandene Ziel wird vor dem Verschieben der temporären Datei entfernt.
- Archivnamen werden nur geprüft, nicht umgeschrieben; `\` wird beim Schreiben
  durch `/` ersetzt.
- Es wird nur DEFLATE-Kompression angeboten; Lesen erfolgt ausschließlich zur
  Namensauflistung.

## Tests

Unit-Tests prüfen die Ablehnung unsicherer Archivnamen, das Erstellen und
Auslesen eines ZIP-Archivs sowie das Überschreibverhalten
(`cargo test -p rust-core-archive`).
