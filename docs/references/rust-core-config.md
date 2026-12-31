# rust-core-config

TOML-, JSON- und YAML-fähige Konfigurationsdaten; Laden und Speichern für das
gemeinsame `CoreConfig`-Schema sowie TOML-Helfer für beliebige
Anwendungstypen.

- Crate: `rust-core-config` (Bibliotheksname `rust_core_config`)
- Abhängigkeiten: `rust-core`, `rust-core-error`, `serde`, `serde_json`,
  `serde_yaml`, `toml`, `tempfile`
- Plattform: plattformneutral

## Einbindung

```toml
[dependencies]
rust-core-config = { git = "https://github.com/wiederda/rust-core", package = "rust-core-config" }
```

## Öffentliche API

### Konfigurationsstrukturen

Alle Strukturen leiten `Debug`, `Clone`, `Serialize` und `Deserialize` ab.
`CoreConfig` zusätzlich `Default`.

```rust
pub struct CoreConfig {
    pub app: AppConfig,            // aus rust_core::types
    pub filesystem: FilesystemConfig,
    pub network: NetworkConfig,
    pub security: SecurityConfig,
    pub platform: PlatformConfig,
}
pub struct FilesystemConfig { pub temp_dirs: Vec<String>, pub max_file_size: u64, pub backup_filename: String }
pub struct NetworkConfig { pub host: String, pub port: u16, pub timeout: u64, pub max_connections: usize }
pub struct SecurityConfig { pub password_policy: PasswordPolicy, pub session_timeout: u32, pub enable_2fa: bool }
pub struct PasswordPolicy {
    pub min_length: usize,
    pub require_uppercase: bool,
    pub require_lowercase: bool,
    pub require_numbers: bool,
    pub require_special_chars: bool,
}
pub struct PlatformConfig { pub windows: WindowsConfig, pub linux: LinuxConfig }
pub struct WindowsConfig { pub app_data_path: String, pub registry_base: String }
pub struct LinuxConfig { pub config_dir: String, pub data_dir: String, pub cache_dir: String }
```

Standardwerte von `CoreConfig::default()`:

| Feld | Standard |
|---|---|
| `app` | `AppConfig::default()` (`name = "application"`, `version` aus `rust-core`, `debug = false`) |
| `filesystem.temp_dirs` | `[std::env::temp_dir()]` |
| `filesystem.max_file_size` | `100 * 1024 * 1024` (100 MiB) |
| `filesystem.backup_filename` | `"backup_{}"` |
| `network` | Host `"127.0.0.1"`, Port `8080`, Timeout `30`, max. Verbindungen `10` |
| `security.password_policy` | Mindestlänge `12`, alle vier Zeichengruppen `true` |
| `security.session_timeout` | `30` |
| `security.enable_2fa` | `false` |
| `platform.windows` | `app_data_path = "%PROGRAMDATA%\\application"`, `registry_base = "HKEY_LOCAL_MACHINE\\SOFTWARE\\Application"` |
| `platform.linux` | `~/.config/application`, `~/.local/share/application`, `~/.cache/application` |

### Funktionen

| Funktion | Signatur | Verhalten |
|---|---|---|
| `load_config` | `pub fn load_config<P: AsRef<Path>>(path: P) -> Result<CoreConfig>` | Liest die Datei, wählt das Format anhand der Dateiendung (`.toml`, `.json`, `.yaml`, `.yml`; ohne erkannte Endung wird TOML angenommen), validiert anschließend |
| `save_config` | `pub fn save_config<P: AsRef<Path>>(path: P, config: &CoreConfig) -> Result<()>` | Validiert zuerst, serialisiert passend zur Endung, erstellt Elternverzeichnisse und schreibt atomar über eine temporäre Datei im Zielverzeichnis mit `sync_all` und anschließendem Ersetzen |
| `validate_config` | `pub fn validate_config(config: &CoreConfig) -> Result<()>` | Prüft die unten genannten Pflichtwerte |
| `load_toml` | `pub fn load_toml<T: DeserializeOwned>(path: &Path) -> Result<T>` | Lädt eine beliebige TOML-Datei in einen Anwendungstyp; ohne `CoreConfig`-Validierung |
| `save_toml` | `pub fn save_toml<T: Serialize>(path: &Path, value: &T) -> Result<()>` | Speichert einen beliebigen Typ als TOML; atomar über temporäre Datei im Zielverzeichnis, erstellt Elternverzeichnisse |

### Validierungsregeln (`validate_config`)

Fehler werden als `CoreError::Validation` geliefert, wenn:

- `app.name.trim().is_empty()`
- `filesystem.max_file_size == 0`
- `network.host.trim().is_empty()`
- `network.port == 0`
- `network.timeout == 0` oder `network.max_connections == 0`
- `security.password_policy.min_length == 0`

### Formatwahl und Fehler

- Endungen werden ohne Beachtung der Groß-/Kleinschreibung ausgewertet.
- Unbekannte Endungen liefern `CoreError::Config` mit dem Hinweis auf das nicht
  unterstützte Format.
- Lese-, Parse-, Serialisierungs- und Schreibfehler werden als
  `CoreError::Config` mit Kontext (Pfad bzw. Format) zurückgegeben.
- `load_config`/`save_config` unterstützen TOML, JSON und YAML; die
  anwendungsspezifischen Helfer `load_toml`/`save_toml` ausschließlich TOML.

## Beispiel

```rust
use rust_core_config::{load_config, save_config, CoreConfig};

let config = CoreConfig::default();
let path = std::path::Path::new("einstellungen.toml");
save_config(path, &config)?;
let loaded = load_config(path)?;
assert_eq!(loaded.app.name, config.app.name);
assert_eq!(loaded.network.port, config.network.port);
# Ok::<(), rust_core_error::CoreError>(())
```

```rust
use serde::{Deserialize, Serialize};
use rust_core_config::{load_toml, save_toml};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct AppSettings {
    theme: String,
    parallel: usize,
}

let path = std::path::Path::new("settings.toml");
let settings = AppSettings { theme: "dark".to_owned(), parallel: 3 };
save_toml(path, &settings)?;
let loaded: AppSettings = load_toml(path)?;
assert_eq!(loaded, settings);
# Ok::<(), rust_core_error::CoreError>(())
```

## Tests

Unit-Tests decken Standardvalidierung, Ablehnung von Port 0 sowie
Speichern/Laden von `CoreConfig` und anwendungsspezifischen TOML-Typen ab
(`cargo test -p rust-core-config`).
