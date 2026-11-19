//! Gemeinsame Fehlerbehandlung für alle Rust-Core-Crates.

use thiserror::Error;

/// Einheitlicher Fehler-Typ für Rust-Core-Komponenten.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Konfigurationsfehler: {0}")]
    Config(String),
    #[error("Dateisystemfehler: {0}")]
    Filesystem(String),
    #[error("Netzwerkfehler: {0}")]
    Network(String),
    #[error("Plattformfehler: {0}")]
    Platform(String),
    #[error("Sicherheitsfehler: {0}")]
    Security(String),
    #[error("Prozessfehler: {0}")]
    Process(String),
    #[error("Allgemeiner Fehler: {0}")]
    General(String),
    #[error("Validierungsfehler: {0}")]
    Validation(String),
    #[error("E/A-Fehler: {0}")]
    Io(#[from] std::io::Error),
}

/// Einheitlicher Ergebnistyp.
pub type Result<T> = std::result::Result<T, CoreError>;
