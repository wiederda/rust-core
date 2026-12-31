# rust-core-platform

Betriebssystem-, Architektur-, Verzeichnis-, System- und Admin-Funktionen
sowie das Öffnen von URLs, Dateien und Verzeichnissen.

- Crate: `rust-core-platform` (Bibliotheksname `rust_core_platform`)
- Abhängigkeiten: `rust-core-error`, `sysinfo`, `dirs`, `url`
- Plattform: Windows und Linux (einzelne Funktionen nur dort)

## Einbindung

```toml
[dependencies]
rust-core-platform = { git = "https://github.com/wiederda/rust-core", package = "rust-core-platform" }
```

## Öffentliche API

### Top-Level

`get_platform_info() -> String` liefert `"<os> / <arch> (<platform>)"`,
z. B. `"windows / x86-64 (Windows x86-64)"`.

### `mod detection`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `get_os` | `pub const fn get_os() -> &'static str` | `std::env::consts::OS` |
| `get_platform` | `pub fn get_platform() -> &'static str` | `"Windows x86-64"`, `"Linux x86-64"`, `"Windows (andere Architektur)"`, `"Linux (andere Architektur)"`, sonst `"Nicht unterstützte Plattform"` |
| `is_windows` | `pub const fn is_windows() -> bool` | Compile-Ziel prüfen (`cfg!(target_os = "windows")`) |
| `is_linux` | `pub const fn is_linux() -> bool` | Compile-Ziel `linux` |
| `is_macos` | `pub const fn is_macos() -> bool` | Compile-Ziel `macos` |

### `mod architecture`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `get_arch` | `pub fn get_arch() -> &'static str` | `x86_64` → `"x86-64"`, `aarch64` → `"ARM64"`, `x86` → `"x86"`, `arm` → `"ARM"`, sonst unverändert `std::env::consts::ARCH` |
| `is_x86_64` | `pub const fn is_x86_64() -> bool` | Compile-Ziel `x86_64` |
| `is_aarch64` | `pub const fn is_aarch64() -> bool` | Compile-Ziel `aarch64` |

### `mod directories`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `temp_dir` | `pub fn temp_dir() -> String` | `std::env::temp_dir()` |
| `home_dir` | `pub fn home_dir() -> Result<String>` | Home-Verzeichnis über `dirs`; Fehler als `CoreError::Platform` |
| `current_dir` | `pub fn current_dir() -> Result<String>` | Aktuelles Arbeitsverzeichnis |
| `app_data_dir` | `pub fn app_data_dir(app_name: &str) -> Result<String>` | `dirs::data_dir().join(app_name)` (Windows: `%APPDATA%`, Linux: `~/.local/share`); erstellt das Verzeichnis nicht |
| `config_dir` | `pub fn config_dir(app_name: &str) -> Result<String>` | `dirs::config_dir().join(app_name)`; erstellt nicht |
| `cache_dir` | `pub fn cache_dir(app_name: &str) -> Result<String>` | `dirs::cache_dir().join(app_name)`; erstellt nicht |

### `mod system_info`

```rust
pub struct SystemInfo {
    pub os: &'static str,
    pub arch: &'static str,
    pub platform: &'static str,
    pub hostname: String,
    pub cpu_count: u32,
    pub memory_total: u64, // gesamter physischer Speicher in MiB
}
```

`get_system_info() -> SystemInfo` liest reale Werte über `sysinfo`; ein nicht
ermittelbarer Hostname wird `"unbekannt"`. `cpu_count` wird auf `u32` abgebildet
(bei Überlauf `u32::MAX`).

### `mod os_functions`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `open_url` | `pub fn open_url(url: &str) -> Result<()>` | Parst die URL mit `url::Url`; nur Schemes `http`, `https`, `mailto` erlaubt (sonst `CoreError::Validation`); öffnet das Ziel ohne Warten |
| `open_file` | `pub fn open_file(path: &str) -> Result<()>` | Prüft `is_file()`; öffnet sonst mit `CoreError::Platform` |
| `open_directory` | `pub fn open_directory(path: &str) -> Result<()>` | Prüft `is_dir()`; öffnet sonst mit `CoreError::Platform` |

Öffnen erfolgt unter Windows über `explorer.exe <ziel>`, unter Linux über
`xdg-open <ziel>`. Auf anderen Plattformen (insbesondere macOS) liefert die
Funktion derzeit einen `CoreError::Platform`-Fehler.

### `mod admin`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `restart_system` | `pub fn restart_system() -> Result<()>` | Führt echte Systembefehle aus: Windows `shutdown /r /t 0`, Linux `shutdown -r now` |
| `shutdown_system` | `pub fn shutdown_system() -> Result<()>` | Windows `shutdown /s /t 0`, Linux `shutdown -h now` |

- Erfolg/Failure wird über den Exit-Status geprüft; stderr wird bei Fehlern
  in die Meldung übernommen.
- Die Befehle benötigen passende Rechte und wirken sofort.
- Auf anderen Plattformen als Windows/Linux wird `CoreError::Platform`
  geliefert.
- Einsatz nur nach ausdrücklicher Benutzerbestätigung.

## Beispiel

```rust
use rust_core_platform::{detection, directories, os_functions, system_info};

println!("{}", rust_core_platform::get_platform_info());
println!("OS: {}, Architektur: {}", detection::get_os(), rust_core_platform::architecture::get_arch());

let app_dir = directories::app_data_dir("MeineApp")?;
println!("Datenverzeichnis: {app_dir}");

let info = system_info::get_system_info();
println!("{} CPUs, {} MiB RAM", info.cpu_count, info.memory_total);

os_functions::open_url("https://example.com")?;
# Ok::<(), rust_core_error::CoreError>(())
```

## Hinweise und Grenzen

- Verzeichnisfunktionen liefern nur Pfade; das Anlegen übernimmt der Aufrufer
  (z. B. mit `rust-core-filesystem`).
- `open_url` beschränkt die Schemes auf `http`, `https` und `mailto`.
- `open_*`-Funktionen starten den Prozess und warten nicht auf dessen Ende.
- `admin`-Funktionen lösen unmittelbar reale Systemaktionen aus.
- Obwohl `detection::is_macos()` existiert, unterstützt das Öffnen von Zielen
  laut Quellcode derzeit nur Windows und Linux.

## Tests

Unit-Tests prüfen, dass OS-/Architektur-/Plattformwerte nicht leer sind und
`get_platform_info` OS und Architektur enthält
(`cargo test -p rust-core-platform`).
