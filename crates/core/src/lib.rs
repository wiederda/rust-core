//! Zentrale Grundfunktionen und gemeinsame Datentypen.

/// Gemeinsame Hilfsfunktionen.
pub mod helpers {
    use std::path::{Component, Path, PathBuf};

    /// Vergleicht zwei Zeichenketten ohne Beachtung der Groß-/Kleinschreibung.
    pub fn str_equals_ignore_case(a: &str, b: &str) -> bool {
        a.to_lowercase() == b.to_lowercase()
    }

    /// Ermittelt einen absoluten, lexikalisch normalisierten Pfad.
    ///
    /// Der Pfad muss nicht existieren. Bei einem Fehler beim Ermitteln des
    /// Arbeitsverzeichnisses wird der ursprüngliche Pfad zurückgegeben.
    pub fn abs_path(path: &str) -> String {
        let path = Path::new(path);
        let absolute = if path.is_absolute() {
            path.to_path_buf()
        } else {
            match std::env::current_dir() {
                Ok(current) => current.join(path),
                Err(_) => return path.to_string_lossy().into_owned(),
            }
        };
        normalize(&absolute).to_string_lossy().into_owned()
    }

    fn normalize(path: &Path) -> PathBuf {
        let mut result = PathBuf::new();
        for component in path.components() {
            match component {
                Component::CurDir => {}
                Component::ParentDir => {
                    if !result.pop() {
                        result.push(component.as_os_str());
                    }
                }
                other => result.push(other.as_os_str()),
            }
        }
        result
    }
}

/// Gemeinsame Datentypen.
pub mod types {
    /// Einheitlicher Ergebnistyp für Funktionen des Rust-Cores.
    pub type CoreResult<T> = rust_core_error::Result<T>;

    /// Allgemeine Anwendungseinstellungen.
    #[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
    pub struct AppConfig {
        pub name: String,
        pub version: String,
        pub debug: bool,
    }

    impl Default for AppConfig {
        fn default() -> Self {
            Self {
                name: "application".to_owned(),
                version: env!("CARGO_PKG_VERSION").to_owned(),
                debug: false,
            }
        }
    }
}

/// Fortschrittswert für lang laufende Operationen.
pub mod progress {
    /// Erreichte und gesamte Arbeitseinheiten, z. B. Bytes.
    ///
    /// Der Typ enthält bewusst keine Callback- oder Thread-Logik; die
    /// Drosselung und Darstellung bleibt in der jeweiligen Anwendung.
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
    pub struct Progress {
        pub done: u64,
        pub total: u64,
    }

    impl Progress {
        pub const fn new(done: u64, total: u64) -> Self {
            Self { done, total }
        }

        /// Fortschritt in Prozent (`0..=100`).
        ///
        /// Ohne bekanntes Gesamtziel (`total == 0`) gilt der Vorgang als
        /// abgeschlossen und liefert `100`.
        pub fn percent(self) -> u8 {
            if self.total == 0 {
                return 100;
            }
            ((self.done as u128 * 100) / self.total as u128).min(100) as u8
        }

        /// Fortschritt als Anteil (`0.0..=1.0`).
        ///
        /// Ohne bekanntes Gesamtziel liefert die Funktion `1.0`.
        pub fn fraction(self) -> f32 {
            if self.total == 0 {
                return 1.0;
            }
            (self.done as f64 / self.total as f64).min(1.0) as f32
        }
    }
}

/// Öffentliche Fehler- und Ergebnistypen.
pub use rust_core_error::{CoreError, Result};

/// Gibt die Paketversion zurück.
pub const fn get_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Initialisiert die grundlegenden Core-Komponenten.
///
/// Die Funktion reserviert bewusst keine globalen Ressourcen. Logging und
/// weitere optionale Dienste werden durch ihre jeweiligen Crates initialisiert.
pub fn initialize() -> Result<()> {
    tracing::debug!(version = get_version(), "Rust-Core bereit");
    Ok(())
}

/// Gibt grundlegende Informationen über das laufende System zurück.
pub fn get_system_info() -> String {
    format!(
        "Rust-Core v{} auf {} / {}",
        get_version(),
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

#[cfg(test)]
mod tests {
    use super::helpers::*;

    #[test]
    fn compares_strings_without_case() {
        assert!(str_equals_ignore_case("Rust", "rUsT"));
        assert!(!str_equals_ignore_case("Rust", "Core"));
    }

    #[test]
    fn absolute_path_is_absolute() {
        let path = abs_path("some/relative/path");
        assert!(std::path::Path::new(&path).is_absolute());
    }

    #[test]
    fn progress_reports_percentage_and_fraction() {
        use super::progress::Progress;
        assert_eq!(Progress::new(0, 0).percent(), 100);
        assert_eq!(Progress::new(0, 200).percent(), 0);
        assert_eq!(Progress::new(50, 200).percent(), 25);
        assert_eq!(Progress::new(300, 200).percent(), 100);
        assert_eq!(Progress::new(0, 0).fraction(), 1.0);
        assert_eq!(Progress::new(1, 4).fraction(), 0.25);
    }
}
