//! Plattformfunktionen für Windows und Linux.

use rust_core_error::{CoreError, Result};
use std::process::Command;

/// Betriebssystemerkennung.
pub mod detection {
    pub const fn get_os() -> &'static str {
        std::env::consts::OS
    }

    // String-Muster können in const fn nicht verwendet werden.
    pub fn get_platform() -> &'static str {
        match (std::env::consts::OS, std::env::consts::ARCH) {
            ("windows", "x86_64") => "Windows x86-64",
            ("linux", "x86_64") => "Linux x86-64",
            ("windows", _) => "Windows (andere Architektur)",
            ("linux", _) => "Linux (andere Architektur)",
            _ => "Nicht unterstützte Plattform",
        }
    }

    pub const fn is_windows() -> bool {
        cfg!(target_os = "windows")
    }
    pub const fn is_linux() -> bool {
        cfg!(target_os = "linux")
    }
    pub const fn is_macos() -> bool {
        cfg!(target_os = "macos")
    }
}

/// Architekturinformationen.
pub mod architecture {
    // Auch hier ist ein String-Match in const fn nicht zulässig.
    pub fn get_arch() -> &'static str {
        match std::env::consts::ARCH {
            "x86_64" => "x86-64",
            "aarch64" => "ARM64",
            "x86" => "x86",
            "arm" => "ARM",
            _ => std::env::consts::ARCH,
        }
    }

    pub const fn is_x86_64() -> bool {
        cfg!(target_arch = "x86_64")
    }
    pub const fn is_aarch64() -> bool {
        cfg!(target_arch = "aarch64")
    }
}

/// Plattformabhängige Verzeichnisse.
pub mod directories {
    use super::*;

    pub fn temp_dir() -> String {
        std::env::temp_dir().to_string_lossy().into_owned()
    }

    pub fn home_dir() -> Result<String> {
        dirs::home_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .ok_or_else(|| {
                CoreError::Platform("Home-Verzeichnis konnte nicht ermittelt werden".to_owned())
            })
    }

    pub fn current_dir() -> Result<String> {
        std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .map_err(|e| {
                CoreError::Platform(format!(
                    "Arbeitsverzeichnis kann nicht ermittelt werden: {e}"
                ))
            })
    }

    pub fn app_data_dir(app_name: &str) -> Result<String> {
        let base = dirs::data_dir().ok_or_else(|| {
            CoreError::Platform("Datenverzeichnis konnte nicht ermittelt werden".to_owned())
        })?;
        Ok(base.join(app_name).to_string_lossy().into_owned())
    }

    pub fn config_dir(app_name: &str) -> Result<String> {
        let base = dirs::config_dir().ok_or_else(|| {
            CoreError::Platform(
                "Konfigurationsverzeichnis konnte nicht ermittelt werden".to_owned(),
            )
        })?;
        Ok(base.join(app_name).to_string_lossy().into_owned())
    }

    pub fn cache_dir(app_name: &str) -> Result<String> {
        let base = dirs::cache_dir().ok_or_else(|| {
            CoreError::Platform("Cache-Verzeichnis konnte nicht ermittelt werden".to_owned())
        })?;
        Ok(base.join(app_name).to_string_lossy().into_owned())
    }
}

/// Reale Informationen zum laufenden System.
pub mod system_info {
    use super::*;
    use sysinfo::System;

    #[derive(Debug, Clone)]
    pub struct SystemInfo {
        pub os: &'static str,
        pub arch: &'static str,
        pub platform: &'static str,
        pub hostname: String,
        pub cpu_count: u32,
        /// Gesamter physischer Speicher in MiB.
        pub memory_total: u64,
    }

    pub fn get_system_info() -> SystemInfo {
        let system = System::new_all();
        SystemInfo {
            os: detection::get_os(),
            arch: architecture::get_arch(),
            platform: detection::get_platform(),
            hostname: System::host_name().unwrap_or_else(|| "unbekannt".to_owned()),
            cpu_count: system.cpus().len().try_into().unwrap_or(u32::MAX),
            memory_total: system.total_memory() / (1024 * 1024),
        }
    }
}

/// Öffnen von URLs, Dateien und Verzeichnissen.
pub mod os_functions {
    use super::*;

    fn open_target(target: &str) -> Result<()> {
        #[cfg(windows)]
        let result = Command::new("explorer.exe").arg(target).spawn();

        #[cfg(target_os = "linux")]
        let result = Command::new("xdg-open").arg(target).spawn();

        #[cfg(not(any(windows, target_os = "linux")))]
        let result: std::io::Result<std::process::Child> = Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Öffnen wird auf dieser Plattform nicht unterstützt",
        ));

        result
            .map(|_| ())
            .map_err(|e| CoreError::Platform(format!("'{target}' kann nicht geöffnet werden: {e}")))
    }

    pub fn open_url(url: &str) -> Result<()> {
        let parsed = url::Url::parse(url)
            .map_err(|e| CoreError::Validation(format!("Ungültige URL: {e}")))?;

        if !matches!(parsed.scheme(), "http" | "https" | "mailto") {
            return Err(CoreError::Validation(
                "Nur http-, https- und mailto-URLs sind erlaubt".to_owned(),
            ));
        }

        open_target(url)
    }

    pub fn open_file(path: &str) -> Result<()> {
        let path = std::path::Path::new(path);
        if !path.is_file() {
            return Err(CoreError::Platform(format!(
                "Datei existiert nicht: {}",
                path.display()
            )));
        }
        open_target(&path.to_string_lossy())
    }

    pub fn open_directory(path: &str) -> Result<()> {
        let path = std::path::Path::new(path);
        if !path.is_dir() {
            return Err(CoreError::Platform(format!(
                "Verzeichnis existiert nicht: {}",
                path.display()
            )));
        }
        open_target(&path.to_string_lossy())
    }
}

/// Systemneustart und Herunterfahren. Diese Funktionen führen reale Systembefehle aus.
pub mod admin {
    use super::*;

    fn run_shutdown(args: &[&str]) -> Result<()> {
        #[cfg(any(windows, target_os = "linux"))]
        let output = Command::new("shutdown").args(args).output();

        #[cfg(not(any(windows, target_os = "linux")))]
        let output: std::io::Result<std::process::Output> = Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Systemaktion wird auf dieser Plattform nicht unterstützt",
        ));

        let output = output.map_err(|e| {
            CoreError::Platform(format!("Systembefehl konnte nicht gestartet werden: {e}"))
        })?;

        if output.status.success() {
            Ok(())
        } else {
            Err(CoreError::Platform(format!(
                "Systemaktion fehlgeschlagen: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )))
        }
    }

    pub fn restart_system() -> Result<()> {
        #[cfg(windows)]
        {
            run_shutdown(&["/r", "/t", "0"])
        }

        #[cfg(target_os = "linux")]
        {
            run_shutdown(&["-r", "now"])
        }

        #[cfg(not(any(windows, target_os = "linux")))]
        {
            run_shutdown(&[])
        }
    }

    pub fn shutdown_system() -> Result<()> {
        #[cfg(windows)]
        {
            run_shutdown(&["/s", "/t", "0"])
        }

        #[cfg(target_os = "linux")]
        {
            run_shutdown(&["-h", "now"])
        }

        #[cfg(not(any(windows, target_os = "linux")))]
        {
            run_shutdown(&[])
        }
    }
}

pub fn get_platform_info() -> String {
    format!(
        "{} / {} ({})",
        detection::get_os(),
        architecture::get_arch(),
        detection::get_platform()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_known_compile_target() {
        assert!(!detection::get_os().is_empty());
        assert!(!architecture::get_arch().is_empty());
        assert!(!detection::get_platform().is_empty());
    }

    #[test]
    fn platform_info_contains_os_and_architecture() {
        let info = get_platform_info();
        assert!(info.contains(detection::get_os()));
        assert!(info.contains(architecture::get_arch()));
    }
}
