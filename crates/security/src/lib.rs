//! Sicherheitsbezogene Hilfsfunktionen für Speicher, Zufallswerte und temporäre Daten.
//!
//! Das Crate stellt keine Verschlüsselung bereit. Für kryptografische Protokolle
//! sind etablierte, zweckgebundene Bibliotheken zu verwenden.

use rand::RngCore;
use rust_core_error::{CoreError, Result};
use zeroize_crate::{Zeroize, Zeroizing};

/// Speicherbereinigung und geschützte Puffer.
pub mod memory {
    use super::*;

    /// Überschreibt den Inhalt des Puffers mit der Zeroize-Implementierung.
    pub fn secure_clear(buffer: &mut [u8]) {
        buffer.zeroize();
    }

    pub fn secure_string(input: &str) -> Zeroizing<String> {
        Zeroizing::new(input.to_owned())
    }

    pub fn secure_vec(input: Vec<u8>) -> Zeroizing<Vec<u8>> {
        Zeroizing::new(input)
    }
}

/// Komfortfunktionen für Zeroizing-Puffer.
pub mod zeroize {
    use super::*;

    pub fn get_secure_string(value: &str) -> Zeroizing<String> {
        Zeroizing::new(value.to_owned())
    }

    pub fn get_secure_vec(value: Vec<u8>) -> Zeroizing<Vec<u8>> {
        Zeroizing::new(value)
    }
}

/// Kryptografisch sichere Zufallswerte.
pub mod random {
    use super::*;

    pub fn get_secure_random() -> [u8; 32] {
        let mut bytes = [0_u8; 32];
        rand::thread_rng().fill_bytes(&mut bytes);
        bytes
    }

    pub fn get_secure_random_bytes(length: usize) -> Vec<u8> {
        let mut bytes = vec![0_u8; length];
        rand::thread_rng().fill_bytes(&mut bytes);
        bytes
    }
}

/// Vergleiche und Passwort-Richtlinien.
pub mod comparison {
    //use super::*;

    /// Vergleicht gleich lange Bytefolgen in konstanter Zeit.
    /// Bei unterschiedlichen Längen wird sofort `false` zurückgegeben.
    pub fn secure_compare(a: &[u8], b: &[u8]) -> bool {
        use subtle::ConstantTimeEq;
        a.len() == b.len() && bool::from(a.ct_eq(b))
    }

    /// Prüft die feste Standardrichtlinie (12 Zeichen und vier Zeichengruppen).
    pub fn is_password_secure(password: &str) -> bool {
        password.chars().count() >= 12
            && password.chars().any(|c| c.is_ascii_uppercase())
            && password.chars().any(|c| c.is_ascii_lowercase())
            && password.chars().any(|c| c.is_ascii_digit())
            && password.chars().any(|c| !c.is_ascii_alphanumeric())
    }
}

/// Temporäre Dateien mit zufälligem Namen.
pub mod temp {
    use super::*;
    use std::io::Write;
    use std::path::Path;

    pub fn create_secure_temp_file(prefix: &str, suffix: &str) -> Result<String> {
        let suffix = suffix.trim_start_matches('.');
        let suffix = if suffix.is_empty() {
            String::new()
        } else {
            format!(".{suffix}")
        };
        let file = tempfile::Builder::new()
            .prefix(prefix)
            .suffix(&suffix)
            .tempfile()
            .map_err(|e| {
                CoreError::Security(format!("Temporäre Datei kann nicht erstellt werden: {e}"))
            })?;
        let path = file.path().to_string_lossy().into_owned();
        // Das Handle wird geschlossen; die Datei bleibt für den Aufrufer bestehen.
        let _ = file.keep().map_err(|e| {
            CoreError::Security(format!(
                "Temporäre Datei kann nicht freigegeben werden: {e}"
            ))
        })?;
        Ok(path)
    }

    /// Löscht eine temporäre Datei. Das vorherige Überschreiben ist nur ein
    /// Best-Effort-Versuch und garantiert auf SSDs, Copy-on-Write-Dateisystemen
    /// oder Journaling-Dateisystemen keine physische Datenvernichtung.
    pub fn secure_delete_temp_file(path: &str) -> Result<()> {
        let path = Path::new(path);
        let metadata = std::fs::symlink_metadata(path).map_err(|e| {
            CoreError::Security(format!("Dateimetadaten können nicht gelesen werden: {e}"))
        })?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err(CoreError::Security(
                "Es werden ausschließlich reguläre Dateien gelöscht".to_owned(),
            ));
        }
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .open(path)
            .map_err(|e| {
                CoreError::Security(format!(
                    "Datei kann nicht zum Überschreiben geöffnet werden: {e}"
                ))
            })?;
        let length = metadata.len();
        let zeros = [0_u8; 8192];
        let mut remaining = length;
        while remaining > 0 {
            let count = remaining.min(zeros.len() as u64) as usize;
            file.write_all(&zeros[..count]).map_err(|e| {
                CoreError::Security(format!("Datei kann nicht überschrieben werden: {e}"))
            })?;
            remaining -= count as u64;
        }
        file.sync_all().map_err(|e| {
            CoreError::Security(format!("Datei kann nicht synchronisiert werden: {e}"))
        })?;
        drop(file);
        std::fs::remove_file(path)
            .map_err(|e| CoreError::Security(format!("Datei kann nicht gelöscht werden: {e}")))
    }
}

/// Container für sensible Bytes. Der Puffer wird beim Drop durch `Zeroizing` bereinigt.
pub mod sensitive_data {
    use super::*;

    pub struct SecureData {
        data: Zeroizing<Vec<u8>>,
    }

    impl SecureData {
        pub fn new(data: Vec<u8>) -> Self {
            Self {
                data: Zeroizing::new(data),
            }
        }

        pub fn expose(&self) -> &[u8] {
            self.data.as_slice()
        }

        /// Übergibt den Inhalt an den Aufrufer. Danach liegt die Verantwortung
        /// für die sichere Behandlung beim Aufrufer.
        pub fn into_vec(self) -> Vec<u8> {
            let mut data = self.data;
            std::mem::take(&mut *data)
        }
    }
}

/// Speicherung von Zugangsdaten in der Windows-Anmeldeinformationsverwaltung.
///
/// Unter Windows werden generische Zugangsdaten (Generic Credentials) über
/// `CredWriteW`, `CredReadW` und `CredDeleteW` verwaltet. Auf anderen
/// Plattformen stehen keine persistenten Speicherfunktionen bereit; die
/// Funktionen liefern dort einen Fehler bzw. `Ok(None)` beim Lesen.
pub mod credentials {
    use super::*;

    fn target_name(service: &str, account: &str) -> String {
        format!("{service}:{account}")
    }

    fn validate_names(service: &str, account: &str) -> Result<()> {
        if service.trim().is_empty() || account.trim().is_empty() {
            return Err(CoreError::Security(
                "Dienst und Konto für Zugangsdaten dürfen nicht leer sein".to_owned(),
            ));
        }
        Ok(())
    }

    /// Liest einen Wert aus einer Umgebungsvariable, sofern sie nicht leer ist.
    pub fn load_secret_from_env(env_name: &str) -> Option<String> {
        std::env::var(env_name)
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    }

    #[cfg(windows)]
    fn wide_null(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    #[cfg(windows)]
    pub fn store_secret(service: &str, account: &str, secret: &str) -> Result<()> {
        use windows_sys::Win32::Security::Credentials::{
            CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredWriteW,
        };

        validate_names(service, account)?;
        if secret.is_empty() {
            return Err(CoreError::Security(
                "Zugangsdaten-Geheimnis darf nicht leer sein".to_owned(),
            ));
        }
        let mut target = wide_null(&target_name(service, account));
        let mut username = wide_null(account);
        let mut blob: Vec<u16> = secret.encode_utf16().collect();
        let credential = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: target.as_mut_ptr(),
            UserName: username.as_mut_ptr(),
            CredentialBlobSize: (blob.len() * std::mem::size_of::<u16>()) as u32,
            CredentialBlob: blob.as_mut_ptr() as *mut u8,
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        let ok = unsafe { CredWriteW(&credential, 0) };
        blob.zeroize();
        if ok == 0 {
            return Err(CoreError::Security(format!(
                "Zugangsdaten können nicht gespeichert werden: {}",
                std::io::Error::last_os_error()
            )));
        }
        Ok(())
    }

    #[cfg(not(windows))]
    pub fn store_secret(service: &str, account: &str, _secret: &str) -> Result<()> {
        validate_names(service, account)?;
        Err(CoreError::Security(
            "Persistente Zugangsdatenspeicherung wird nur unter Windows unterstützt".to_owned(),
        ))
    }

    #[cfg(windows)]
    pub fn load_secret(service: &str, account: &str) -> Result<Option<String>> {
        use windows_sys::Win32::Security::Credentials::{CRED_TYPE_GENERIC, CredFree, CredReadW};

        validate_names(service, account)?;
        let target = wide_null(&target_name(service, account));
        let mut credential_ptr = std::ptr::null_mut();
        let ok = unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut credential_ptr) };
        if ok == 0 {
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() == Some(1168) {
                return Ok(None);
            }
            return Err(CoreError::Security(format!(
                "Zugangsdaten können nicht gelesen werden: {error}"
            )));
        }
        let credential = unsafe { *credential_ptr };
        let bytes = if credential.CredentialBlobSize == 0 || credential.CredentialBlob.is_null() {
            Vec::new()
        } else {
            unsafe {
                std::slice::from_raw_parts(
                    credential.CredentialBlob,
                    credential.CredentialBlobSize as usize,
                )
            }
            .to_vec()
        };
        unsafe { CredFree(credential_ptr as *const std::ffi::c_void) };
        if bytes.len() % 2 == 0 {
            let units: Vec<u16> = bytes
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                .collect();
            if let Ok(secret) = String::from_utf16(&units) {
                return Ok(Some(secret));
            }
        }
        Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
    }

    #[cfg(not(windows))]
    pub fn load_secret(service: &str, account: &str) -> Result<Option<String>> {
        validate_names(service, account)?;
        Ok(None)
    }

    #[cfg(windows)]
    pub fn delete_secret(service: &str, account: &str) -> Result<()> {
        use windows_sys::Win32::Security::Credentials::{CRED_TYPE_GENERIC, CredDeleteW};

        validate_names(service, account)?;
        let target = wide_null(&target_name(service, account));
        let ok = unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) };
        if ok == 0 {
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() == Some(1168) {
                return Ok(());
            }
            return Err(CoreError::Security(format!(
                "Zugangsdaten können nicht gelöscht werden: {error}"
            )));
        }
        Ok(())
    }

    #[cfg(not(windows))]
    pub fn delete_secret(service: &str, account: &str) -> Result<()> {
        validate_names(service, account)?;
        Ok(())
    }
}

pub fn clear_sensitive_data(data: &mut [u8]) {
    memory::secure_clear(data);
}

pub fn generate_secure_key() -> [u8; 32] {
    random::get_secure_random()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_values() {
        assert!(comparison::secure_compare(b"same", b"same"));
        assert!(!comparison::secure_compare(b"same", b"diff"));
        assert!(!comparison::secure_compare(b"a", b"aa"));
    }

    #[test]
    fn creates_random_bytes_of_requested_length() {
        assert_eq!(random::get_secure_random_bytes(37).len(), 37);
    }

    #[test]
    fn secure_data_exposes_original_bytes() {
        let value = sensitive_data::SecureData::new(vec![1, 2, 3]);
        assert_eq!(value.expose(), &[1, 2, 3]);
    }
}
