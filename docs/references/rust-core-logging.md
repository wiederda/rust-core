# rust-core-logging

Einheitliches Logging auf Basis von `tracing`: Konsolen- und Dateilogger,
Level-Komfortfunktionen, Zeitstempel, Formatierung, Fehlerberichte und
Diagnoseinformationen.

- Crate: `rust-core-logging` (Bibliotheksname `rust_core_logging`)
- Abhängigkeiten: `rust-core`, `rust-core-error`, `tracing`,
  `tracing-subscriber` (Features `env-filter`, `chrono`), `tracing-appender`,
  `chrono` (Feature `clock`)
- Plattform: plattformneutral

## Einbindung

```toml
[dependencies]
rust-core-logging = { git = "https://github.com/wiederda/rust-core", package = "rust-core-logging" }
```

## Öffentliche API

### Top-Level

| Funktion | Signatur | Verhalten |
|---|---|---|
| `init_default_logger` | `pub fn init_default_logger() -> Result<()>` | Initialisiert den Konsolenlogger mit `Level::INFO` und Farben (`console::init_console_logger(Level::INFO, true)`) |

### `mod levels`

| Funktion | Verhalten |
|---|---|
| `trace(message: &str)` | `tracing::trace!("{message}")` |
| `debug(message: &str)` | `tracing::debug!("{message}")` |
| `info(message: &str)` | `tracing::info!("{message}")` |
| `warn(message: &str)` | `tracing::warn!("{message}")` |
| `error(message: &str)` | `tracing::error!("{message}")` |
| `fatal(message: &str)` | `tracing::error!(fatal = true, "{message}")` — kein eigenes Fatal-Level, wird als Error mit Feld `fatal` markiert |

### `mod console`

`init_console_logger(level: Level, enable_colors: bool) -> Result<()>`

- Filter: `RUST_LOG`-Umgebungsvariable, falls gültig, sonst das übergebene `Level`.
- Ausgabe auf `stdout`, mit/ohne ANSI-Farben gemäß `enable_colors`.
- Format: lokaler Zeitstempel `%Y-%m-%d %H:%M:%S%.3f`, Level, Target,
  Thread-ID, Datei und Zeilennummer.
- Nutzt `try_init`; eine bereits gesetzte globale Subscriber-Instanz führt zu
  `CoreError::General`.

### `mod file`

`init_file_logger(log_file: &str) -> Result<()>`

- Erstellt fehlende Elternverzeichnisse; fehlt der Dateiname, wird
  `CoreError::Validation` geliefert.
- Stündliche Rotation (`RollingFileAppender` mit `Rotation::HOURLY`) über
  `tracing_appender`; die rotierten Dateien erhalten von `tracing-appender`
  Datums-/Stunden-Suffixe.
- Nicht-blockierender Writer; der zugehörige `WorkerGuard` wird global in einem
  `OnceLock<Mutex<Option<WorkerGuard>>>` gehalten, damit die Schreibvorgänge
  nicht verloren gehen.
- Filter: `RUST_LOG` falls gültig, sonst `info`; keine ANSI-Farben; gleiches
  Zeit-/Kontextformat wie der Konsolenlogger.
- Nutzt `try_init`; eine bereits gesetzte globale Subscriber-Instanz führt zu
  `CoreError::General`.

### `mod timestamps`

| Funktion | Signatur | Format |
|---|---|---|
| `now_iso` | `pub fn now_iso() -> String` | lokale Zeit `%Y-%m-%dT%H:%M:%S%.3f%:z` (z. B. `2026-12-31T12:00:00.123+01:00`) |
| `human_readable` | `pub fn human_readable() -> String` | `%d.%m.%Y %H:%M:%S` |

### `mod formatting`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `format_log` | `pub fn format_log(level: &str, message: &str, target: &str) -> String` | `"[<now_iso>][<level>][<target>]: <message>"` |
| `format_error` | `pub fn format_error(error: &CoreError) -> String` | `"ERROR: <error>"` |

### `mod configuration`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `configure_from_app` | `pub fn configure_from_app(app_config: &AppConfig) -> Result<()>` | Setzt `Level::DEBUG`, wenn `app_config.debug`, sonst `Level::INFO` (über `set_level`) |
| `set_level` | `pub fn set_level(level: Level) -> Result<()>` | Initialisiert einen Konsolen-Subscriber mit Filter auf das angegebene Level (`try_init`); schlägt fehl, wenn bereits ein Subscriber gesetzt ist |

### `mod error_reporting`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `create_error_report` | `pub fn create_error_report(error: &CoreError, context: &str) -> String` | Mehrzeiliger Bericht mit ISO-Zeitstempel, `format_error(error)` und Kontext |
| `export_diagnostics` | `pub fn export_diagnostics() -> String` | Textblock mit Zeitstempel, `RUST_LOG`-Wert (oder `(nicht gesetzt)`), OS und Architektur |

## Beispiel

```rust
use rust_core_logging::{console, levels};
use tracing::Level;

console::init_console_logger(Level::INFO, true)?;
levels::info("Anwendung gestartet");
levels::debug("Debug-Details");
levels::fatal("Nicht behebbarer Fehler");

let report = rust_core_logging::error_reporting::create_error_report(
    &rust_core_error::CoreError::General("Beispiel".to_owned()),
    "Beim Start",
);
println!("{report}");
# Ok::<(), rust_core_error::CoreError>(())
```

Dateilogger:

```rust
rust_core_logging::file::init_file_logger("logs/app.log")?;
tracing::info!("Wird stündlich rotiert");
# Ok::<(), rust_core_error::CoreError>(())
```

## Hinweise und Grenzen

- Pro Prozess kann nur ein globaler `tracing`-Subscriber initialisiert werden.
  Konsolen- und Dateilogger sowie `set_level`/`configure_from_app` schließen
  sich daher gegenseitig aus; der zweite Aufruf liefert `CoreError::General`.
- Der Dateilogger schreibt über einen Hintergrund-Writer; der Guard wird im
  Crate gehalten, solange der Prozess lebt. Die stündliche Rotation erzeugt
  mehrere Dateien, die von der Anwendung verwaltet werden müssen.
- Ausgaben enthalten Datei- und Zeilennummern; das ist für Debugging gedacht.
- `fatal` ist eine Konventionsmarkierung (`fatal = true`), kein eigenes
  Log-Level.

## Tests

Unit-Tests prüfen ISO-Zeitstempel mit Zeitzonen-Offset und Fehlerformatierung
(`cargo test -p rust-core-logging`).
