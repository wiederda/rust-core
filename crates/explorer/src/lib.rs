//! Windows-Dateizuordnungen für Anwendungen des aktuellen Benutzers.
//! Die Auswahl in Windows UserChoice bleibt dem Benutzer in den Einstellungen überlassen.

use std::collections::BTreeMap;

/// Sicherung der bisherigen benutzereigenen Standardzuordnung je Dateiendung.
pub type AssociationBackup = BTreeMap<String, Option<String>>;

/// Anwendungsdaten für die Explorer-Integration. Endungen werden ohne Punkt angegeben.
#[derive(Clone, Copy, Debug)]
pub struct AssociationConfig<'a> {
    pub app_name: &'a str,
    /// Eindeutige, über Programmversionen hinweg unveränderte Kennung.
    pub prog_id: &'a str,
    pub description: &'a str,
    pub extensions: &'a [&'a str],
    /// Endungen, die im Menü erscheinen dürfen, aber keinen Standard erhalten sollen.
    pub default_exclusions: &'a [&'a str],
}

impl<'a> AssociationConfig<'a> {
    fn validate(&self) -> Result<(), String> {
        if self.app_name.trim().is_empty()
            || self.description.trim().is_empty()
            || self.prog_id.is_empty()
            || !self
                .prog_id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'.' || c == b'_')
            || self.prog_id.starts_with('.')
        {
            return Err("Ungültige Anwendungsdaten für die Dateizuordnung.".into());
        }
        let mut seen = std::collections::HashSet::new();
        for extension in self.extensions {
            if extension.is_empty()
                || !extension.bytes().all(|c| c.is_ascii_alphanumeric())
                || !seen.insert(extension.to_ascii_lowercase())
            {
                return Err(format!("Ungültige oder doppelte Dateiendung: {extension}"));
            }
        }
        Ok(())
    }

    #[cfg(any(windows, test))]
    fn default_extensions(&self) -> impl Iterator<Item = &'a str> + '_ {
        self.extensions.iter().copied().filter(|extension| {
            !self
                .default_exclusions
                .iter()
                .any(|excluded| extension.eq_ignore_ascii_case(excluded))
        })
    }
}

#[cfg(not(windows))]
pub fn sync(
    config: &AssociationConfig<'_>,
    open_with: bool,
    default_player: bool,
    _backup: &mut AssociationBackup,
) -> Result<(), String> {
    config.validate()?;
    if open_with || default_player {
        return Err("Dateizuordnungen werden nur unter Windows unterstützt.".into());
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn open_default_apps_settings() -> Result<(), String> {
    Err("Die Auswahl der Standard-Apps gibt es nur unter Windows.".into())
}

#[cfg(not(windows))]
pub fn conflicting_user_choices(_config: &AssociationConfig<'_>) -> Vec<String> {
    Vec::new()
}

#[cfg(windows)]
pub fn sync(
    config: &AssociationConfig<'_>,
    open_with: bool,
    default_player: bool,
    backup: &mut AssociationBackup,
) -> Result<(), String> {
    config.validate()?;
    let prog_id = config.prog_id;
    use win::{delete_tree, delete_value, notify_shell, read_string, write_string};

    let exe = std::env::current_exe()
        .map_err(|error| format!("Der Programmpfad konnte nicht ermittelt werden: {error}"))?;
    let file_name = exe
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| "Der Programmname konnte nicht ermittelt werden.".to_string())?;
    let exe = exe.to_string_lossy().into_owned();
    let icon = format!("\"{exe}\",0");
    let command = format!("\"{exe}\" \"%1\"");

    if open_with || default_player {
        write_string(
            &format!("Software\\Classes\\{prog_id}"),
            None,
            config.description,
        )?;
        write_string(
            &format!("Software\\Classes\\{prog_id}"),
            Some("FriendlyTypeName"),
            config.description,
        )?;
        write_string(
            &format!("Software\\Classes\\{prog_id}\\DefaultIcon"),
            None,
            &icon,
        )?;
        write_string(
            &format!("Software\\Classes\\{prog_id}\\shell\\open\\command"),
            None,
            &command,
        )?;
        write_string(
            &format!("Software\\Classes\\{prog_id}\\Application"),
            None,
            config.app_name,
        )?;
        write_string(
            &format!("Software\\Classes\\{prog_id}\\Application"),
            Some("ApplicationName"),
            config.app_name,
        )?;
        write_string(
            &format!("Software\\Classes\\{prog_id}\\Application"),
            Some("ApplicationIcon"),
            &icon,
        )?;
        let capabilities = format!("Software\\{prog_id}\\Capabilities");
        write_string(&capabilities, Some("ApplicationName"), config.app_name)?;
        write_string(
            &capabilities,
            Some("ApplicationDescription"),
            config.description,
        )?;
        write_string(&capabilities, Some("ApplicationIcon"), &icon)?;
        for extension in config.extensions {
            write_string(
                &format!("{capabilities}\\FileAssociations"),
                Some(&format!(".{extension}")),
                prog_id,
            )?;
        }
        write_string(
            "Software\\RegisteredApplications",
            Some(prog_id),
            &capabilities,
        )?;
    }

    let app_key = format!("Software\\Classes\\Applications\\{file_name}");
    if open_with {
        write_string(&app_key, Some("FriendlyAppName"), config.app_name)?;
        write_string(&format!("{app_key}\\DefaultIcon"), None, &icon)?;
        write_string(&format!("{app_key}\\shell\\open\\command"), None, &command)?;
        // Frühere Versionen haben SupportedTypes als Unterschlüssel angelegt.
        delete_tree(&format!("{app_key}\\SupportedTypes"))?;
        for extension in config.extensions {
            write_string(
                &format!("{app_key}\\SupportedTypes"),
                Some(&format!(".{extension}")),
                "",
            )?;
            write_string(
                &format!("Software\\Classes\\.{extension}\\OpenWithProgids"),
                Some(prog_id),
                "",
            )?;
        }
    } else {
        delete_tree(&app_key)?;
    }

    if default_player {
        for extension in config.default_extensions() {
            let key = format!("Software\\Classes\\.{extension}");
            let current = read_string(&key, None)?;
            backup
                .entry(extension.to_string())
                .or_insert_with(|| current.filter(|value| !value.eq_ignore_ascii_case(prog_id)));
            write_string(&key, None, prog_id)?;
            write_string(&format!("{key}\\OpenWithProgids"), Some(prog_id), "")?;
        }
    } else {
        // Nur Einträge zurücknehmen, die noch auf diese Anwendung zeigen.
        for (extension, previous) in backup.clone() {
            if extension.is_empty() || !extension.bytes().all(|c| c.is_ascii_alphanumeric()) {
                return Err(format!("Ungültige gesicherte Dateiendung: {extension}"));
            }
            let key = format!("Software\\Classes\\.{extension}");
            if read_string(&key, None)?
                .as_deref()
                .is_some_and(|value| value.eq_ignore_ascii_case(prog_id))
            {
                match previous {
                    Some(value) => write_string(&key, None, &value)?,
                    None => delete_value(&key, None)?,
                }
            }
            backup.remove(&extension);
        }
    }

    if !open_with {
        for extension in config.extensions {
            if default_player
                && config
                    .default_extensions()
                    .any(|item| item.eq_ignore_ascii_case(extension))
            {
                continue;
            }
            delete_value(
                &format!("Software\\Classes\\.{extension}\\OpenWithProgids"),
                Some(prog_id),
            )?;
        }
    }

    if !open_with && !default_player {
        delete_value("Software\\RegisteredApplications", Some(prog_id))?;
        delete_tree(&format!("Software\\{prog_id}\\Capabilities"))?;
        delete_tree(&format!("Software\\Classes\\{prog_id}"))?;
    }

    notify_shell();
    Ok(())
}

/// Dateiendungen, für die Windows bereits eine andere Standard-App des Benutzers kennt.
///
/// Windows 10/11 speichert die Auswahl des Benutzers in `UserChoice` und ignoriert
/// programmatische Änderungen daran. Diese Endungen müssen in den Windows-Einstellungen
/// bestätigt werden.
#[cfg(windows)]
pub fn conflicting_user_choices(config: &AssociationConfig<'_>) -> Vec<String> {
    config.default_extensions()
        .filter(|extension| {
            let path = format!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\FileExts\\.{extension}\\UserChoice");
            win::read_string(&path, Some("ProgId")).ok().flatten()
                .is_some_and(|prog_id| !prog_id.eq_ignore_ascii_case(config.prog_id))
        })
        .map(str::to_owned)
        .collect()
}

#[cfg(windows)]
pub fn open_default_apps_settings() -> Result<(), String> {
    std::process::Command::new("explorer.exe")
        .arg("ms-settings:defaultapps")
        .spawn()
        .map(|_| ())
        .map_err(|error| {
            format!("Die Windows-Einstellungen konnten nicht geöffnet werden: {error}")
        })
}

#[cfg(windows)]
mod win {
    use std::ffi::c_void;

    type Hkey = *mut c_void;

    const HKEY_CURRENT_USER: Hkey = 0x8000_0001_u32 as Hkey;
    const KEY_READ: u32 = 0x2_0019;
    const KEY_WRITE: u32 = 0x2_0006;
    const REG_SZ: u32 = 1;
    const ERROR_SUCCESS: i32 = 0;
    const ERROR_FILE_NOT_FOUND: i32 = 2;
    const SHCNE_ASSOCCHANGED: i32 = 0x0800_0000;

    struct Key(Hkey);

    impl Drop for Key {
        fn drop(&mut self) {
            unsafe { RegCloseKey(self.0) };
        }
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn name_ptr(name: &Option<Vec<u16>>) -> *const u16 {
        name.as_ref().map_or(std::ptr::null(), |name| name.as_ptr())
    }

    fn open(path: &str, access: u32) -> Option<Key> {
        let path = wide(path);
        let mut key: Hkey = std::ptr::null_mut();
        let status =
            unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, access, &mut key) };
        (status == ERROR_SUCCESS).then_some(Key(key))
    }

    fn create(path: &str) -> Result<Key, String> {
        let path = wide(path);
        let mut key: Hkey = std::ptr::null_mut();
        let mut disposition = 0_u32;
        let status = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                path.as_ptr(),
                0,
                std::ptr::null(),
                0,
                KEY_READ | KEY_WRITE,
                std::ptr::null(),
                &mut key,
                &mut disposition,
            )
        };
        if status != ERROR_SUCCESS {
            return Err(format!(
                "Der Registrierungseintrag konnte nicht geöffnet werden (Fehler {status})."
            ));
        }
        Ok(Key(key))
    }

    pub fn write_string(path: &str, name: Option<&str>, value: &str) -> Result<(), String> {
        let key = create(path)?;
        let name = name.map(wide);
        let data = wide(value);
        let status = unsafe {
            RegSetValueExW(
                key.0,
                name_ptr(&name),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                (data.len() * std::mem::size_of::<u16>()) as u32,
            )
        };
        if status != ERROR_SUCCESS {
            return Err(format!(
                "Der Registrierungswert konnte nicht geschrieben werden (Fehler {status})."
            ));
        }
        Ok(())
    }

    pub fn read_string(path: &str, name: Option<&str>) -> Result<Option<String>, String> {
        let Some(key) = open(path, KEY_READ) else {
            return Ok(None);
        };
        let name = name.map(wide);
        let mut kind = 0_u32;
        let mut size = 0_u32;
        let status = unsafe {
            RegQueryValueExW(
                key.0,
                name_ptr(&name),
                std::ptr::null_mut(),
                &mut kind,
                std::ptr::null_mut(),
                &mut size,
            )
        };
        if status != ERROR_SUCCESS || size == 0 {
            return Ok(None);
        }
        let mut data = vec![0_u8; size as usize];
        let status = unsafe {
            RegQueryValueExW(
                key.0,
                name_ptr(&name),
                std::ptr::null_mut(),
                &mut kind,
                data.as_mut_ptr(),
                &mut size,
            )
        };
        if status != ERROR_SUCCESS {
            return Ok(None);
        }
        let text = data
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .take_while(|unit| *unit != 0)
            .collect::<Vec<u16>>();
        Ok(Some(String::from_utf16_lossy(&text)))
    }

    pub fn delete_value(path: &str, name: Option<&str>) -> Result<(), String> {
        let Some(key) = open(path, KEY_READ | KEY_WRITE) else {
            return Ok(());
        };
        let name = name.map(wide);
        let status = unsafe { RegDeleteValueW(key.0, name_ptr(&name)) };
        if status != ERROR_SUCCESS && status != ERROR_FILE_NOT_FOUND {
            return Err(format!(
                "Der Registrierungswert konnte nicht entfernt werden (Fehler {status})."
            ));
        }
        Ok(())
    }

    pub fn delete_tree(path: &str) -> Result<(), String> {
        let path = wide(path);
        let status = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, path.as_ptr()) };
        if status != ERROR_SUCCESS && status != ERROR_FILE_NOT_FOUND {
            return Err(format!(
                "Der Registrierungseintrag konnte nicht entfernt werden (Fehler {status})."
            ));
        }
        Ok(())
    }

    pub fn notify_shell() {
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, 0, std::ptr::null(), std::ptr::null()) };
    }

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegCreateKeyExW(
            key: Hkey,
            sub_key: *const u16,
            reserved: u32,
            class: *const u16,
            options: u32,
            access: u32,
            security: *const c_void,
            result: *mut Hkey,
            disposition: *mut u32,
        ) -> i32;
        fn RegOpenKeyExW(
            key: Hkey,
            sub_key: *const u16,
            options: u32,
            access: u32,
            result: *mut Hkey,
        ) -> i32;
        fn RegSetValueExW(
            key: Hkey,
            name: *const u16,
            reserved: u32,
            kind: u32,
            data: *const u8,
            len: u32,
        ) -> i32;
        fn RegQueryValueExW(
            key: Hkey,
            name: *const u16,
            reserved: *mut u32,
            kind: *mut u32,
            data: *mut u8,
            len: *mut u32,
        ) -> i32;
        fn RegDeleteValueW(key: Hkey, name: *const u16) -> i32;
        fn RegDeleteTreeW(key: Hkey, sub_key: *const u16) -> i32;
        fn RegCloseKey(key: Hkey) -> i32;
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHChangeNotify(event: i32, flags: u32, item1: *const c_void, item2: *const c_void);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: AssociationConfig<'static> = AssociationConfig {
        app_name: "Example",
        prog_id: "Example.File",
        description: "Example file",
        extensions: &["txt", "iso"],
        default_exclusions: &["ISO"],
    };

    #[test]
    fn validates_and_filters_extensions() {
        assert!(CONFIG.validate().is_ok());
        assert_eq!(CONFIG.default_extensions().collect::<Vec<_>>(), ["txt"]);
    }

    #[test]
    fn rejects_invalid_and_duplicate_extensions() {
        for extensions in [&[".txt"][..], &["txt", "TXT"][..], &["a\\b"][..]] {
            assert!(
                AssociationConfig {
                    extensions,
                    ..CONFIG
                }
                .validate()
                .is_err()
            );
        }
        assert!(
            AssociationConfig {
                prog_id: "../bad",
                ..CONFIG
            }
            .validate()
            .is_err()
        );
    }
}
