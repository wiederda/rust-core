# rust-core

Grundtypen, Hilfsfunktionen und minimale Core-API des Workspaces.

- Crate: `rust-core` (Bibliotheksname `rust_core`)
- Abhängigkeiten: `rust-core-error`, `tracing`, `serde` (derive)
- Plattform: plattformneutral
- Architekturregel: darf `rust-core-error` verwenden, aber keine Feature-Crates

## Einbindung

```toml
[dependencies]
rust-core = { git = "https://github.com/wiederda/rust-core", package = "rust-core" }
```

## Öffentliche API

### Top-Level-Funktionen und Re-Exports

| Element | Signatur | Verhalten |
|---|---|---|
| `CoreError` | Re-Export aus `rust-core-error` | Gemeinsamer Fehlertyp |
| `Result<T>` | Re-Export aus `rust-core-error` | Gemeinsamer Ergebnistyp |
| `get_version()` | `pub const fn get_version() -> &'static str` | Liefert die Paketversion des Crates (`CARGO_PKG_VERSION`) |
| `initialize()` | `pub fn initialize() -> Result<()>` | Schreibt eine Debug-Meldung (`tracing`) mit Version und liefert `Ok(())`; reserviert keine globalen Ressourcen |
| `get_system_info()` | `pub fn get_system_info() -> String` | Kurztext `"Rust-Core v<Version> auf <OS> / <ARCH>"` |

### `mod helpers`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `str_equals_ignore_case` | `pub fn str_equals_ignore_case(a: &str, b: &str) -> bool` | Vergleicht per `to_lowercase()` ohne Beachtung der Groß-/Kleinschreibung |
| `abs_path` | `pub fn abs_path(path: &str) -> String` | Liefert einen absoluten, **lexikalisch** normalisierten Pfad; der Pfad muss nicht existieren. Ist der Pfad relativ, wird das aktuelle Arbeitsverzeichnis vorangestellt. Schlägt `current_dir()` fehl, wird der Eingabepfad unverändert zurückgegeben. |

`abs_path` entfernt `.`-Komponenten und löst `..` lexikalisch auf; es werden
keine Symlinks oder das Dateisystem berücksichtigt.

### `mod types`

| Element | Signatur/Bedeutung |
|---|---|
| `CoreResult<T>` | `pub type CoreResult<T> = rust_core_error::Result<T>;` |
| `struct AppConfig` | `pub struct AppConfig { pub name: String, pub version: String, pub debug: bool }` |

`AppConfig` leitet `Debug`, `Clone`, `PartialEq`, `Eq`, `Serialize`,
`Deserialize` ab. `Default` setzt:
- `name = "application"`
- `version = env!("CARGO_PKG_VERSION")` (Version von `rust-core`)
- `debug = false`

### `mod progress`

| Element | Signatur/Bedeutung |
|---|---|
| `struct Progress` | `pub struct Progress { pub done: u64, pub total: u64 }` — `Debug`, `Clone`, `Copy`, `Default`, `PartialEq`, `Eq` |
| `Progress::new` | `pub const fn new(done: u64, total: u64) -> Self` |
| `Progress::percent` | `pub fn percent(self) -> u8` — `0..=100`; bei `total == 0` gilt `100`; Werte über 100 werden gekappt |
| `Progress::fraction` | `pub fn fraction(self) -> f32` — `0.0..=1.0`; bei `total == 0` gilt `1.0`; Werte über 1.0 werden gekappt |

`Progress` enthält bewusst keine Callback-, Thread- oder Drosselungslogik; die
Darstellung bleibt in der Anwendung.

## Beispiel

```rust
use rust_core::helpers::{abs_path, str_equals_ignore_case};
use rust_core::progress::Progress;
use rust_core::types::AppConfig;

assert!(str_equals_ignore_case("Rust", "rUsT"));
assert!(std::path::Path::new(&abs_path("some/relative/path")).is_absolute());

let progress = Progress::new(50, 200);
assert_eq!(progress.percent(), 25);
assert_eq!(progress.fraction(), 0.25);
assert_eq!(Progress::new(0, 0).percent(), 100);

let config = AppConfig::default();
assert_eq!(config.name, "application");
assert!(!config.debug);

let _ = rust_core::initialize();
println!("{}", rust_core::get_system_info());
```

## Tests

Unit-Tests prüfen Stringvergleich, absoluten Pfad und `Progress`-Berechnung
(`cargo test -p rust-core`).
