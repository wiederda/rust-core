//! Einheitliches Logging auf Basis von `tracing`.

use chrono::Local;
use rust_core::types::AppConfig;
use rust_core_error::{CoreError, Result};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use tracing::Level;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Layer};

static FILE_GUARD: OnceLock<Mutex<Option<tracing_appender::non_blocking::WorkerGuard>>> =
    OnceLock::new();

fn store_guard(guard: tracing_appender::non_blocking::WorkerGuard) -> Result<()> {
    let slot = FILE_GUARD.get_or_init(|| Mutex::new(None));
    let mut slot = slot
        .lock()
        .map_err(|_| CoreError::General("Logging-Guard ist vergiftet".to_owned()))?;
    *slot = Some(guard);
    Ok(())
}

/// Komfortfunktionen für Log-Level.
pub mod levels {
    pub fn trace(message: &str) {
        tracing::trace!("{message}");
    }
    pub fn debug(message: &str) {
        tracing::debug!("{message}");
    }
    pub fn info(message: &str) {
        tracing::info!("{message}");
    }
    pub fn warn(message: &str) {
        tracing::warn!("{message}");
    }
    pub fn error(message: &str) {
        tracing::error!("{message}");
    }
    /// Tracing besitzt kein eigenes Fatal-Level; Fatal wird als Error mit Feld markiert.
    pub fn fatal(message: &str) {
        tracing::error!(fatal = true, "{message}");
    }
}

/// Konsolenlogger.
pub mod console {
    use super::*;

    pub fn init_console_logger(level: Level, enable_colors: bool) -> Result<()> {
        let filter = EnvFilter::try_from_env("RUST_LOG")
            .unwrap_or_else(|_| EnvFilter::new(level.to_string()));
        let layer = tracing_subscriber::fmt::layer()
            .with_writer(std::io::stdout)
            .with_ansi(enable_colors)
            .with_timer(tracing_subscriber::fmt::time::ChronoLocal::new(
                "%Y-%m-%d %H:%M:%S%.3f".to_owned(),
            ))
            .with_level(true)
            .with_target(true)
            .with_thread_ids(true)
            .with_file(true)
            .with_line_number(true)
            .with_filter(filter);
        tracing_subscriber::registry()
            .with(layer)
            .try_init()
            .map_err(|e| {
                CoreError::General(format!(
                    "Konsolenlogger kann nicht initialisiert werden: {e}"
                ))
            })
    }
}

/// Dateilogger mit stündlicher Rotation.
pub mod file {
    use super::*;

    /// Initialisiert einen Dateilogger mit stündlicher Rotation.
    pub fn init_file_logger(log_file: &str) -> Result<()> {
        let path = Path::new(log_file);
        let directory = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let filename = path
            .file_name()
            .ok_or_else(|| CoreError::Validation("Logdateiname fehlt".to_owned()))?;
        std::fs::create_dir_all(directory).map_err(|e| {
            CoreError::General(format!("Log-Verzeichnis kann nicht erstellt werden: {e}"))
        })?;

        let appender = tracing_appender::rolling::RollingFileAppender::new(
            tracing_appender::rolling::Rotation::HOURLY,
            directory,
            filename,
        );
        let (writer, guard) = tracing_appender::non_blocking(appender);
        let layer = tracing_subscriber::fmt::layer()
            .with_writer(writer)
            .with_ansi(false)
            .with_timer(tracing_subscriber::fmt::time::ChronoLocal::new(
                "%Y-%m-%d %H:%M:%S%.3f".to_owned(),
            ))
            .with_level(true)
            .with_target(true)
            .with_thread_ids(true)
            .with_file(true)
            .with_line_number(true)
            .with_filter(
                EnvFilter::try_from_env("RUST_LOG").unwrap_or_else(|_| EnvFilter::new("info")),
            );

        tracing_subscriber::registry()
            .with(layer)
            .try_init()
            .map_err(|e| {
                CoreError::General(format!("Dateilogger kann nicht initialisiert werden: {e}"))
            })?;
        store_guard(guard)?;
        Ok(())
    }
}

/// Zeitstempel.
pub mod timestamps {
    use super::*;

    pub fn now_iso() -> String {
        Local::now().format("%Y-%m-%dT%H:%M:%S%.3f%:z").to_string()
    }
    pub fn human_readable() -> String {
        Local::now().format("%d.%m.%Y %H:%M:%S").to_string()
    }
}

/// Formatierungsfunktionen.
pub mod formatting {
    use super::*;

    pub fn format_log(level: &str, message: &str, target: &str) -> String {
        format!(
            "[{}][{}][{}]: {}",
            timestamps::now_iso(),
            level,
            target,
            message
        )
    }

    pub fn format_error(error: &CoreError) -> String {
        format!("ERROR: {error}")
    }
}

/// Logger-Konfiguration.
pub mod configuration {
    use super::*;

    pub fn configure_from_app(app_config: &AppConfig) -> Result<()> {
        set_level(if app_config.debug {
            Level::DEBUG
        } else {
            Level::INFO
        })
    }

    pub fn set_level(level: Level) -> Result<()> {
        let layer = tracing_subscriber::fmt::layer().with_filter(EnvFilter::new(level.to_string()));
        tracing_subscriber::registry()
            .with(layer)
            .try_init()
            .map_err(|e| CoreError::General(format!("Log-Level kann nicht gesetzt werden: {e}")))
    }
}

/// Fehlerberichte und Diagnoseinformationen.
pub mod error_reporting {
    use super::*;

    pub fn create_error_report(error: &CoreError, context: &str) -> String {
        format!(
            "=== Fehlerbericht ===\n{}\n{}\nKontext: {}\n========================\n",
            timestamps::now_iso(),
            formatting::format_error(error),
            context
        )
    }

    pub fn export_diagnostics() -> String {
        format!(
            "=== Diagnoseinformationen ===\nZeitstempel: {}\nRUST_LOG: {}\nOS: {}\nArchitektur: {}\n========================\n",
            timestamps::human_readable(),
            std::env::var("RUST_LOG").unwrap_or_else(|_| "(nicht gesetzt)".to_owned()),
            std::env::consts::OS,
            std::env::consts::ARCH
        )
    }
}

pub fn init_default_logger() -> Result<()> {
    console::init_console_logger(Level::INFO, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_timestamp_contains_timezone() {
        let timestamp = timestamps::now_iso();
        let offset = &timestamp[timestamp.len() - 6..];
        assert!(offset.starts_with('+') || offset.starts_with('-'));
    }

    #[test]
    fn formats_error() {
        let error = CoreError::General("test".to_owned());
        assert!(formatting::format_error(&error).contains("test"));
    }
}
