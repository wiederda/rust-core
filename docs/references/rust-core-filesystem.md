# rust-core-filesystem

Plattformübergreifende Datei-, Verzeichnis-, Pfad-, Metadaten- und
Berechtigungsfunktionen sowie sichere atomare Schreib- und
Veröffentlichungsabläufe.

- Crate: `rust-core-filesystem` (Bibliotheksname `rust_core_filesystem`)
- Abhängigkeiten: `rust-core-error`, `walkdir`, `tempfile`
- Plattform: Windows und Linux (Berechtigungen plattformabhängig)

## Einbindung

```toml
[dependencies]
rust-core-filesystem = { git = "https://github.com/wiederda/rust-core", package = "rust-core-filesystem" }
```

## Öffentliche API

### Top-Level

| Funktion | Signatur | Verhalten |
|---|---|---|
| `get_temp_dir` | `pub fn get_temp_dir() -> Result<String>` | Liefert `std::env::temp_dir()` als String |
| `ensure_dir` | `pub fn ensure_dir(path: &str) -> Result<()>` | Erstellt das Verzeichnis inklusive fehlender Elternverzeichnisse (`create_dir_all`) |

### `mod file_ops`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `exists` | `pub fn exists(path: &str) -> bool` | `Path::exists` |
| `is_file` | `pub fn is_file(path: &str) -> bool` | `Path::is_file` |
| `is_dir` | `pub fn is_dir(path: &str) -> bool` | `Path::is_dir` |
| `size` | `pub fn size(path: &str) -> std::io::Result<u64>` | Dateigröße in Bytes (unverpackter `io::Result`) |
| `create` | `pub fn create(path: &str, content: &str) -> Result<()>` | Schreibt Textinhalt mit `fs::write` |
| `delete` | `pub fn delete(path: &str) -> Result<()>` | Löscht eine Datei |
| `read_bytes` | `pub fn read_bytes(path: &str) -> Result<Vec<u8>>` | Liest Binärinhalt |
| `read_string` | `pub fn read_string(path: &str) -> Result<String>` | Liest UTF-8-Text |

Fehler werden als `CoreError::Filesystem` mit Aktion und Pfad geliefert.

### `mod dir_ops`

| Funktion / Typ | Signatur | Verhalten |
|---|---|---|
| `create` | `pub fn create(path: &str, recursive: bool) -> Result<()>` | `create_dir_all` bei `recursive = true`, sonst `create_dir` |
| `delete` | `pub fn delete(path: &str) -> Result<()>` | Löscht rekursiv mit `remove_dir_all` |
| `list_files` | `pub fn list_files(path: &str) -> Result<Vec<String>>` | Listet **direkte** Einträge (Namen, verlustbehaftet als UTF-8) und sortiert sie aufsteigend |
| `plan_tree` | `pub fn plan_tree(root: &Path, options: &WalkOptions) -> Result<TreePlan>` | Erstellt einen rekursiven Verzeichnisplan |

`WalkOptions` (`Debug`, `Clone`, `Copy`, `Default`):

```rust
pub struct WalkOptions {
    pub follow_symlinks: bool,      // Default: false
    pub include_directories: bool,  // Default: true
    pub sort_by_name: bool,         // Default: true
}
```

`TreePlanEntry` (`Debug`, `Clone`):

```rust
pub struct TreePlanEntry {
    pub path: PathBuf,   // realer Pfad auf dem Datenträger
    pub name: PathBuf,   // relativer Name einschließlich Wurzelordnername
    pub is_dir: bool,
}
```

`TreePlan` (`Debug`, `Clone`, `Default`):

```rust
pub struct TreePlan {
    pub entries: Vec<TreePlanEntry>,
    pub total_bytes: u64, // Summe der Dateigrößen
    pub skipped: u64,     // übersprungene Symlinks/Sonderdateien
}
```

Verhalten von `plan_tree`:

- Die Wurzel wird kanonisiert; der Plan enthält die Wurzel selbst als Eintrag
  mit dem Wurzelordnernamen, sofern `include_directories` gesetzt ist.
- `name` beginnt mit dem Wurzelordnernamen und enthält danach den relativen Pfad.
- Symlinks und Sonderdateien werden gezählt (`skipped`), aber nicht aufgenommen;
  mit `follow_symlinks = true` werden Symlinks verfolgt.
- Ein nicht lesbarer Eintrag führt zu einem Fehler, damit kein unvollständiger
  Plan unbemerkt weiterverarbeitet wird.

### `mod size_format`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `format_bytes` | `pub fn format_bytes(bytes: u64) -> String` | IEC-Einheiten (`B`, `KiB`, `MiB`, `GiB`, `TiB`, `PiB`), ab KiB zwei Dezimalstellen, z. B. `"1.00 KiB"` |
| `format_bytes_compact` | `pub fn format_bytes_compact(bytes: u64) -> String` | Dezimale Namen (`B`, `KB`, `MB`, `GB`, `TB`), ab KiB eine Dezimalstelle, z. B. `"1.5 KB"`; Faktor bleibt 1024, Einheit ist bei TB gekappt |
| `format_thousands` | `pub fn format_thousands(value: u64, separator: char) -> String` | Gruppiert Ziffern in Dreierblöcken mit frei wählbarem Trennzeichen |
| `get_largest_file_type` | `pub fn get_largest_file_type(dir: &str) -> Result<String>` | Sucht rekursiv (ohne Symlink-Verfolgung) die größte Datei und liefert `"<Endung>, <N> bytes"`; ohne Endung `"(ohne Erweiterung)"`; ohne Dateien `"Keine Dateien gefunden"` |

### `mod file_metadata`

```rust
pub struct FileMetadata {
    pub size: u64,
    pub created: Option<std::time::SystemTime>,
    pub modified: Option<std::time::SystemTime>,
    pub is_readonly: bool,
}
```

`get_metadata(path: &str) -> Result<FileMetadata>` liest die Metadaten; nicht
verfügbare Zeitstempel werden als `None` geliefert.

### `mod permissions`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `get_permissions` | `pub fn get_permissions(path: &str) -> Result<u32>` | Unix: POSIX-Modus `& 0o777`; Windows: `0o444` bei Readonly, sonst `0o666`; andere Plattformen: Fehler |
| `set_permissions` | `pub fn set_permissions(path: &str, mode: u32) -> Result<()>` | Unix: setzt `mode & 0o777`; Windows: Readonly, wenn `(mode & 0o222) == 0`; andere Plattformen: Fehler |

### `mod temp`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `create_temp_dir` | `pub fn create_temp_dir(prefix: &str) -> Result<String>` | Erstellt ein temporäres Verzeichnis mit Präfix und gibt den Pfad zurück (Verzeichnis bleibt bestehen) |
| `delete_temp_dir` | `pub fn delete_temp_dir(path: &str) -> Result<()>` | Löscht das Verzeichnis rekursiv |

### `mod safe_ops`

| Funktion / Typ | Signatur | Verhalten |
|---|---|---|
| `safe_write` | `pub fn safe_write(path: &str, content: &str) -> Result<()>` | Schreibt in eine temporäre Datei im Zielverzeichnis, `sync_all`, ersetzt anschließend das Ziel (`persist`); erstellt Elternverzeichnisse |
| `safe_read` | `pub fn safe_read(path: &str) -> Result<String>` | Liest UTF-8-Text; **keine** Prüfsummenprüfung |
| `PublishOutcome` | `enum { Published, AlreadyExists }` | Ergebnis einer Veröffentlichung (`Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`) |
| `create_unique_part_file` | `pub fn create_unique_part_file(target: &Path) -> Result<(PathBuf, fs::File)>` | Legt eine eindeutige, exklusive Teildatei im Zielverzeichnis an; Name beginnt mit dem Zielnamen und endet auf `.part`; auf Unix nur für den Eigentümer les-/schreibbar |
| `sibling_part_path` | `pub fn sibling_part_path(target: &Path) -> PathBuf` | Hängt `.part` an den vollständigen Pfad an |
| `publish_file` | `pub fn publish_file(part: &Path, target: &Path, force: bool) -> Result<PublishOutcome>` | Ohne `force` per `hard_link` ohne Überschreiben (`AlreadyExists` lässt `part` bestehen); mit `force` per `rename` ersetzend; nach erfolgreicher Veröffentlichung ist `part` entfernt |
| `publish_dir` | `pub fn publish_dir(part: &Path, target: &Path) -> Result<PublishOutcome>` | Benennt ein Verzeichnis um; ein vorhandenes Ziel wird nie überschrieben (`AlreadyExists`). Zwischen Existenzprüfung und Umbenennen besteht ein TOCTOU-Fenster. |

### `mod path_handling`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `normalize_path` | `pub fn normalize_path(path: &str) -> String` | Lexikalische Normalisierung: entfernt `.` und löst `..` auf; nicht auflösbare führende `..` bleiben erhalten |
| `with_appended_extension` | `pub fn with_appended_extension(path: &Path, extension: &str) -> Option<PathBuf>` | Hängt eine Endung an, ohne eine vorhandene Endung zu ersetzen (`brief.txt` + `ctx` → `brief.txt.ctx`); führende Punkte in `extension` werden entfernt; leere Endung oder fehlender Dateiname → `None`; legt keine Datei an |
| `strip_appended_extension` | `pub fn strip_appended_extension(path: &Path, extension: &str) -> Option<PathBuf>` | Entfernt eine angehängte Endung; `None`, wenn Endung fehlt, Rest leer oder Dateiname kein gültiges UTF-8 ist |
| `is_safe_path` | `pub fn is_safe_path(path: &str, base: &str) -> bool` | Prüft, ob `path` innerhalb von `base` liegt. `base` muss existieren. Vorhandene Pfadbestandteile werden kanonisiert (Symlinks/Junctions berücksichtigt); bei nicht existierendem Ziel wird der nächste existierende Vorfahr geprüft und der Rest angehängt. Kein Schutz gegen nebenläufige Änderungen (TOCTOU). |

## Beispiel

```rust
use std::io::Write;
use std::path::Path;
use rust_core_filesystem::{dir_ops, path_handling, safe_ops, size_format};

assert_eq!(size_format::format_bytes(1024), "1.00 KiB");
assert_eq!(size_format::format_bytes_compact(1536), "1.5 KB");
assert_eq!(size_format::format_thousands(1_234_567, '.'), "1.234.567");

let path = Path::new("ordner/brief.txt");
assert_eq!(
    path_handling::with_appended_extension(path, "ctx").unwrap(),
    std::path::PathBuf::from("ordner/brief.txt.ctx")
);

let target = std::env::temp_dir().join("ziel.bin");
let (part, mut file) = safe_ops::create_unique_part_file(&target)?;
file.write_all(b"inhalt")?;
file.sync_all()?;
drop(file);
assert_eq!(
    safe_ops::publish_file(&part, &target, false)?,
    safe_ops::PublishOutcome::Published
);

let plan = dir_ops::plan_tree(Path::new("."), &dir_ops::WalkOptions::default())?;
println!("{} Einträge, {} Bytes", plan.entries.len(), plan.total_bytes);
# Ok::<(), rust_core_error::CoreError>(())
```

## Hinweise und Grenzen

- `safe_read` prüft nur UTF-8, keine Prüfsummen.
- `safe_write`/`publish_file` sichern den Inhalt per `sync_all`, ersetzen aber
  kein Verzeichnis-Sync; sie sind atomar im Sinne der Dateiersetzung.
- `list_files`, `size_format` und `plan_tree` liefern verlustbehaftete
  UTF-8-Strings für Dateinamen (`lossy`), wo angegeben.
- Berechtigungen bilden auf Windows nur den Readonly-Schalter ab.

## Tests

Unit-Tests prüfen Größenformatierung, Tausendertrennzeichen,
`safe_write`/`safe_read`, angehängte Endungen, `plan_tree` sowie
Part-Datei-Veröffentlichung ohne/mit `force` und Verzeichnisveröffentlichung
(`cargo test -p rust-core-filesystem`).
