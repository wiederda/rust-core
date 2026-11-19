//! Beispielanwendungen, die den Rust-Core verwenden.
//!
//! Dieses Beispiel zeigt, wie die verschiedenen Module des Rust-Cores
//! in realen Anwendungen kombiniert werden können.

use rust_core_core::{get_version, initialize};
use rust_core_config::load_config;
use rust_core_filesystem::file_ops::create;
use rust_core_logging::levels::info;
use rust_core_process::output::execute_simple_command;
use rust_core_platform::detection::get_platform;
use rust_core_security::random::get_secure_random;
use rust_core_network::get_string;
use rust_core_error::CoreError;

/// Beispiel: Verwendung des Core-Moduls.
pub async fn example_core() -> Result<(), CoreError> {
    // Initialisiere den Core
    initialize()?;

    // Zeige die Version an
    let version = get_version();
    info(&format!("Rust-Core Version: {}", version));

    // Zeige die Plattforminformationen an
    let platform = get_platform();
    info(&format!("Plattform: {}", platform));

    Ok(())
}

/// Beispiel: Verwendung des Konfigurationsmoduls.
pub async fn example_config() -> Result<(), CoreError> {
    // Lade eine Konfiguration (in einer echten Anwendung würde eine Datei verwendet werden)
    let config = load_config(".env").unwrap_or_else(|_| {
        rust_core_config::CoreConfig::default()
    });

    info(&format!("Lade Konfiguration: {}", config.app.name));

    Ok(())
}

/// Beispiel: Verwendung des Dateisystemmoduls.
pub async fn example_filesystem() -> Result<(), CoreError> {
    // Erstelle eine Datei
    create("test.txt", "Hello, Rust-Core!")?;

    // Zeige den Inhalt an
    let content = std::fs::read_to_string("test.txt").map_err(|e| CoreError::General(e.to_string()))?;
    info(&format!("Dateiinhalt: {}", content));

    // Lösche die Datei
    std::fs::remove_file("test.txt")
        .map_err(|e| CoreError::General(e.to_string()))?;

    Ok(())
}

/// Beispiel: Verwendung des Prozessmoduls.
pub async fn example_process() -> Result<(), CoreError> {
    // Führe einen einfachen Befehl aus
    let output = execute_simple_command("echo", &["Hello from Rust-Core!"])?;

    info(&format!("Befehl Ausgabe: {}", output.stdout));

    Ok(())
}

/// Beispiel: Verwendung des Sicherheitsmoduls.
pub async fn example_security() -> Result<(), CoreError> {
    // Generiere einen sicheren Zufallswert
    let random_bytes = get_secure_random();
    info(&format!("Sichere Zufallswerte: {:x}", random_bytes));

    Ok(())
}

/// Beispiel: Verwendung des Netzwerkmoduls.
pub async fn example_network() -> Result<(), CoreError> {
    // Führe eine einfache HTTP-Anfrage aus (verwende eine bekannte API)
    let response = get_string("https://httpbin.org/get").await?;
    info(&format!("HTTP-Antwort: {}", response));

    Ok(())
}

/// Beispiel: Verwendung des GUI-Moduls.
pub async fn example_gui() -> Result<(), CoreError> {
    // In einer echten GUI-Anwendung würde dieser Code in der Haupt-Render-Loop verwendet werden
    info("GUI-Modul wäre hier verfügbar (nur für Desktop-Anwendungen)");

    Ok(())
}

/// Hauptbeispiel, das alle Module demonstriert.
pub async fn run_all_examples() -> Result<(), CoreError> {
    info("=== Rust-Core Beispieldemonstration ===");

    example_core().await?;
    example_config().await?;
    example_filesystem().await?;
    example_process().await?;
    example_security().await?;
    example_network().await?;
    example_gui().await?;

    info("=== Alle Beispiele abgeschlossen ===");
    Ok(())
}