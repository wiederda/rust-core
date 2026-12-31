//! Laden, Speichern und Validieren gemeinsamer Anwendungskonfigurationen.

use std::io::Write;
use std::path::Path;

use rust_core::types::AppConfig;
use rust_core_error::{CoreError, Result};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreConfig {
    pub app: AppConfig,
    pub filesystem: FilesystemConfig,
    pub network: NetworkConfig,
    pub security: SecurityConfig,
    pub platform: PlatformConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilesystemConfig {
    pub temp_dirs: Vec<String>,
    pub max_file_size: u64,
    pub backup_filename: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub host: String,
    pub port: u16,
    pub timeout: u64,
    pub max_connections: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub password_policy: PasswordPolicy,
    pub session_timeout: u32,
    pub enable_2fa: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordPolicy {
    pub min_length: usize,
    pub require_uppercase: bool,
    pub require_lowercase: bool,
    pub require_numbers: bool,
    pub require_special_chars: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformConfig {
    pub windows: WindowsConfig,
    pub linux: LinuxConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowsConfig {
    pub app_data_path: String,
    pub registry_base: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinuxConfig {
    pub config_dir: String,
    pub data_dir: String,
    pub cache_dir: String,
}

impl Default for CoreConfig {
    fn default() -> Self {
        Self {
            app: AppConfig::default(),
            filesystem: FilesystemConfig {
                temp_dirs: vec![std::env::temp_dir().to_string_lossy().into_owned()],
                max_file_size: 100 * 1024 * 1024,
                backup_filename: "backup_{}".to_owned(),
            },
            network: NetworkConfig {
                host: "127.0.0.1".to_owned(),
                port: 8080,
                timeout: 30,
                max_connections: 10,
            },
            security: SecurityConfig {
                password_policy: PasswordPolicy {
                    min_length: 12,
                    require_uppercase: true,
                    require_lowercase: true,
                    require_numbers: true,
                    require_special_chars: true,
                },
                session_timeout: 30,
                enable_2fa: false,
            },
            platform: PlatformConfig {
                windows: WindowsConfig {
                    app_data_path: r"%PROGRAMDATA%\application".to_owned(),
                    registry_base: r"HKEY_LOCAL_MACHINE\SOFTWARE\Application".to_owned(),
                },
                linux: LinuxConfig {
                    config_dir: "~/.config/application".to_owned(),
                    data_dir: "~/.local/share/application".to_owned(),
                    cache_dir: "~/.cache/application".to_owned(),
                },
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum ConfigFormat {
    Toml,
    Json,
    Yaml,
}

fn config_format(path: &Path) -> Result<ConfigFormat> {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("toml")
        .to_ascii_lowercase()
        .as_str()
    {
        "toml" => Ok(ConfigFormat::Toml),
        "json" => Ok(ConfigFormat::Json),
        "yaml" | "yml" => Ok(ConfigFormat::Yaml),
        extension => Err(CoreError::Config(format!(
            "Nicht unterstütztes Konfigurationsformat: .{extension}"
        ))),
    }
}

/// Lädt eine TOML-, JSON- oder YAML-Konfigurationsdatei anhand ihrer Dateiendung.
pub fn load_config<P: AsRef<Path>>(path: P) -> Result<CoreConfig> {
    let path = path.as_ref();
    let content = std::fs::read_to_string(path).map_err(|e| {
        CoreError::Config(format!(
            "Konfiguration '{}' kann nicht gelesen werden: {e}",
            path.display()
        ))
    })?;
    let format = config_format(path)?;
    let config: CoreConfig = match format {
        ConfigFormat::Toml => toml::from_str(&content)
            .map_err(|e| CoreError::Config(format!("TOML-Konfiguration ist ungültig: {e}")))?,
        ConfigFormat::Json => serde_json::from_str(&content)
            .map_err(|e| CoreError::Config(format!("JSON-Konfiguration ist ungültig: {e}")))?,
        ConfigFormat::Yaml => serde_yaml::from_str(&content)
            .map_err(|e| CoreError::Config(format!("YAML-Konfiguration ist ungültig: {e}")))?,
    };
    validate_config(&config)?;
    Ok(config)
}

/// Speichert eine Konfiguration als TOML-, JSON- oder YAML-Datei anhand ihrer Dateiendung.
pub fn save_config<P: AsRef<Path>>(path: P, config: &CoreConfig) -> Result<()> {
    validate_config(config)?;
    let path = path.as_ref();
    let content = match config_format(path)? {
        ConfigFormat::Toml => toml::to_string_pretty(config).map_err(|e| {
            CoreError::Config(format!(
                "TOML-Konfiguration kann nicht serialisiert werden: {e}"
            ))
        })?,
        ConfigFormat::Json => serde_json::to_string_pretty(config).map_err(|e| {
            CoreError::Config(format!(
                "JSON-Konfiguration kann nicht serialisiert werden: {e}"
            ))
        })?,
        ConfigFormat::Yaml => serde_yaml::to_string(config).map_err(|e| {
            CoreError::Config(format!(
                "YAML-Konfiguration kann nicht serialisiert werden: {e}"
            ))
        })?,
    };
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent)?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent).map_err(|e| {
        CoreError::Config(format!(
            "Temporäre Konfigurationsdatei kann nicht erstellt werden: {e}"
        ))
    })?;
    temporary.write_all(content.as_bytes()).map_err(|e| {
        CoreError::Config(format!("Konfiguration kann nicht geschrieben werden: {e}"))
    })?;
    temporary.as_file().sync_all().map_err(|e| {
        CoreError::Config(format!(
            "Konfiguration kann nicht synchronisiert werden: {e}"
        ))
    })?;
    temporary.persist(path).map_err(|e| {
        CoreError::Config(format!(
            "Konfigurationsdatei kann nicht ersetzt werden: {}",
            e.error
        ))
    })?;
    Ok(())
}

/// Prüft die wesentlichen Konfigurationswerte.
pub fn validate_config(config: &CoreConfig) -> Result<()> {
    if config.app.name.trim().is_empty() {
        return Err(CoreError::Validation(
            "App-Name darf nicht leer sein".to_owned(),
        ));
    }
    if config.filesystem.max_file_size == 0 {
        return Err(CoreError::Validation(
            "Maximale Dateigröße muss größer als 0 sein".to_owned(),
        ));
    }
    if config.network.host.trim().is_empty() {
        return Err(CoreError::Validation(
            "Netzwerk-Host darf nicht leer sein".to_owned(),
        ));
    }
    if config.network.port == 0 {
        return Err(CoreError::Validation(
            "Netzwerk-Port darf nicht 0 sein".to_owned(),
        ));
    }
    if config.network.timeout == 0 || config.network.max_connections == 0 {
        return Err(CoreError::Validation(
            "Netzwerk-Timeout und maximale Verbindungen müssen größer als 0 sein".to_owned(),
        ));
    }
    if config.security.password_policy.min_length == 0 {
        return Err(CoreError::Validation(
            "Mindestlänge der Passwortrichtlinie muss größer als 0 sein".to_owned(),
        ));
    }
    Ok(())
}

/// Lädt eine TOML-Datei in einen beliebigen Anwendungstyp.
///
/// Ergänzt [`load_config`] für anwendungsspezifische Konfigurationen, die
/// nicht dem gemeinsamen [`CoreConfig`]-Schema folgen.
pub fn load_toml<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let content = std::fs::read_to_string(path).map_err(|e| {
        CoreError::Config(format!(
            "Konfiguration '{}' kann nicht gelesen werden: {e}",
            path.display()
        ))
    })?;
    toml::from_str(&content)
        .map_err(|e| CoreError::Config(format!("TOML-Konfiguration ist ungültig: {e}")))
}

/// Speichert einen beliebigen Anwendungstyp atomar als TOML-Datei.
///
/// Die Datei wird zunächst vollständig in eine temporäre Datei im selben
/// Verzeichnis geschrieben und anschließend das Ziel ersetzt.
pub fn save_toml<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let content = toml::to_string_pretty(value).map_err(|e| {
        CoreError::Config(format!(
            "TOML-Konfiguration kann nicht serialisiert werden: {e}"
        ))
    })?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent)?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent).map_err(|e| {
        CoreError::Config(format!(
            "Temporäre Konfigurationsdatei kann nicht erstellt werden: {e}"
        ))
    })?;
    temporary.write_all(content.as_bytes()).map_err(|e| {
        CoreError::Config(format!("Konfiguration kann nicht geschrieben werden: {e}"))
    })?;
    temporary.as_file().sync_all().map_err(|e| {
        CoreError::Config(format!(
            "Konfiguration kann nicht synchronisiert werden: {e}"
        ))
    })?;
    temporary.persist(path).map_err(|e| {
        CoreError::Config(format!(
            "Konfigurationsdatei kann nicht ersetzt werden: {}",
            e.error
        ))
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        assert!(validate_config(&CoreConfig::default()).is_ok());
    }

    #[test]
    fn rejects_zero_port() {
        let mut config = CoreConfig::default();
        config.network.port = 0;
        assert!(validate_config(&config).is_err());
    }

    #[test]
    fn saves_and_loads_toml() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.toml");
        let config = CoreConfig::default();
        save_config(&path, &config).unwrap();
        let loaded = load_config(&path).unwrap();
        assert_eq!(loaded.app.name, config.app.name);
        assert_eq!(loaded.network.port, config.network.port);
    }

    #[test]
    fn saves_and_loads_application_toml() {
        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        struct AppSettings {
            theme: String,
            parallel: usize,
        }

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.toml");
        let settings = AppSettings {
            theme: "dark".to_owned(),
            parallel: 3,
        };
        save_toml(&path, &settings).unwrap();
        let loaded: AppSettings = load_toml(&path).unwrap();
        assert_eq!(loaded, settings);
    }
}
