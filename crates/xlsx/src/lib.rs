//! Anwendungsneutrale Helfer für Excel-Dateien und Arbeitsblattnamen.
//!
//! Die Regeln orientieren sich an den Vorgaben von Excel: Blattnamen dürfen
//! höchstens 31 Zeichen lang sein und bestimmte Zeichen nicht enthalten.

use std::collections::HashSet;
use std::path::PathBuf;

/// Standardname, wenn ein Ordnername keinen gültigen Blattnamen ergibt.
pub const DEFAULT_SHEET_NAME: &str = "Ordner";

/// Macht aus einem Ordnernamen einen gültigen Excel-Blattnamen.
///
/// Excel erlaubt maximal 31 Zeichen und keine der Zeichen `: \ / ? * [ ]`.
/// Leere Namen werden durch [`DEFAULT_SHEET_NAME`] ersetzt. Der in Excel
/// reservierte Name `History` wird mit einem Unterstrich ergänzt.
pub fn sanitize_sheet_name(name: &str) -> String {
    sanitize_sheet_name_or(name, DEFAULT_SHEET_NAME)
}

/// Wie [`sanitize_sheet_name`], aber mit einem eigenen Ersatznamen.
pub fn sanitize_sheet_name_or(name: &str, fallback: &str) -> String {
    let mut cleaned: String = name
        .chars()
        .map(|character| match character {
            ':' | '\\' | '/' | '?' | '*' | '[' | ']' => '_',
            character if character.is_control() => '_',
            character => character,
        })
        .collect();

    cleaned = cleaned.trim().trim_matches('\'').trim().to_string();

    if cleaned.is_empty() {
        cleaned = fallback.to_string();
    } else if cleaned.eq_ignore_ascii_case("history") {
        // "History" ist in Excel reserviert.
        cleaned.push('_');
    }

    cleaned.chars().take(31).collect()
}

/// Liefert einen eindeutigen Blattnamen und merkt ihn in `used` vor.
///
/// Die Prüfung erfolgt ohne Beachtung der Groß-/Kleinschreibung, weil Excel
/// Blattnamen so vergleicht. Bei Kollisionen wird ` (n)` angehängt.
pub fn unique_sheet_name(base: &str, used: &mut HashSet<String>) -> String {
    let base = sanitize_sheet_name(base);
    let mut counter = 1;

    loop {
        let candidate = if counter == 1 {
            base.clone()
        } else {
            let suffix = format!(" ({counter})");
            let max = 31usize.saturating_sub(suffix.chars().count());
            let stem: String = base.chars().take(max).collect();
            format!("{stem}{suffix}")
        };

        if used.insert(candidate.to_lowercase()) {
            return candidate;
        }

        counter += 1;
    }
}

/// Ergänzt die Endung `.xlsx`, falls sie noch nicht vorhanden ist.
pub fn with_xlsx_extension(mut path: PathBuf) -> PathBuf {
    let has_xlsx_extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.eq_ignore_ascii_case("xlsx"))
        .unwrap_or(false);

    if !has_xlsx_extension {
        path.set_extension("xlsx");
    }

    path
}

/// Ersetzt alle Zeichen, die nicht ASCII-alphanumerisch sind, durch `_`.
///
/// Führende und abschließende Unterstriche werden entfernt. Bleibt nichts
/// übrig, wird `fallback` zurückgegeben.
pub fn sanitize_filename(name: &str, fallback: &str) -> String {
    let label: String = name
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect();

    let label = label.trim_matches('_');

    if label.is_empty() {
        fallback.to_string()
    } else {
        label.to_string()
    }
}

/// Bereinigt einen Dateinamen und wandelt deutsche Umlaute und `ß` in ASCII um.
///
/// `ä`, `ö`, `ü`, `Ä`, `Ö`, `Ü` werden zu `ae`, `oe`, `ue`, `Ae`, `Oe`, `Ue`,
/// `ß` zu `ss`. Leerzeichen und sonstige nicht unterstützte Zeichen werden
/// durch `_` ersetzt. Führende und abschließende Unterstriche werden entfernt.
/// Bleibt nichts übrig, wird `fallback` zurückgegeben.
pub fn sanitize_filename_transliterated(name: &str, fallback: &str) -> String {
    let mut label = String::with_capacity(name.len());

    for character in name.chars() {
        match character {
            'ä' => label.push_str("ae"),
            'ö' => label.push_str("oe"),
            'ü' => label.push_str("ue"),
            'Ä' => label.push_str("Ae"),
            'Ö' => label.push_str("Oe"),
            'Ü' => label.push_str("Ue"),
            'ß' => label.push_str("ss"),
            character if character.is_ascii_alphanumeric() => label.push(character),
            _ => label.push('_'),
        }
    }

    let label = label.trim_matches('_');

    if label.is_empty() {
        fallback.to_string()
    } else {
        label.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_sheet_names() {
        assert_eq!(sanitize_sheet_name("Projekte"), "Projekte");
        assert_eq!(sanitize_sheet_name("a:b\\c/d?e*f[g]"), "a_b_c_d_e_f_g_");
        assert_eq!(sanitize_sheet_name(""), "Ordner");
        assert_eq!(sanitize_sheet_name_or("", "Sheet"), "Sheet");
        assert_eq!(sanitize_sheet_name("History"), "History_");
        assert_eq!(sanitize_sheet_name(&"x".repeat(40)).chars().count(), 31);
    }

    #[test]
    fn deduplicates_sheet_names() {
        let mut used = HashSet::new();

        assert_eq!(unique_sheet_name("Downloads", &mut used), "Downloads");
        assert_eq!(unique_sheet_name("Downloads", &mut used), "Downloads (2)");
        assert_eq!(unique_sheet_name("downloads", &mut used), "downloads (3)");
    }

    #[test]
    fn adds_xlsx_extension_only_when_missing() {
        assert_eq!(
            with_xlsx_extension(PathBuf::from("Bericht")),
            PathBuf::from("Bericht.xlsx")
        );
        assert_eq!(
            with_xlsx_extension(PathBuf::from("Bericht.XLSX")),
            PathBuf::from("Bericht.XLSX")
        );
    }

    #[test]
    fn sanitizes_filenames() {
        assert_eq!(sanitize_filename("C:\\Users", "Export"), "C__Users");
        assert_eq!(sanitize_filename("___", "Export"), "Export");
        assert_eq!(sanitize_filename("Projekt 2026", "Export"), "Projekt_2026");
        assert_eq!(
            sanitize_filename("Müller Projekt", "Export"),
            "M_ller_Projekt"
        );
        assert_eq!(sanitize_filename("Straße", "Export"), "Stra_e");
    }

    #[test]
    fn transliterates_german_filenames() {
        assert_eq!(
            sanitize_filename_transliterated("Müller Projekt", "Export"),
            "Mueller_Projekt"
        );
        assert_eq!(
            sanitize_filename_transliterated("Schönberg", "Export"),
            "Schoenberg"
        );
        assert_eq!(
            sanitize_filename_transliterated("Straße", "Export"),
            "Strasse"
        );
        assert_eq!(
            sanitize_filename_transliterated("Änderungen 2026", "Export"),
            "Aenderungen_2026"
        );
        assert_eq!(
            sanitize_filename_transliterated("Projekt/Test", "Export"),
            "Projekt_Test"
        );
        assert_eq!(
            sanitize_filename_transliterated("äöüÄÖÜß", "Export"),
            "aeoeueAeOeUess"
        );
    }

    #[test]
    fn transliterated_filenames_trim_underscores_and_use_fallback() {
        assert_eq!(
            sanitize_filename_transliterated("___Müller___", "Export"),
            "Mueller"
        );
        assert_eq!(
            sanitize_filename_transliterated("Projekt 2026", "Export"),
            "Projekt_2026"
        );
        assert_eq!(
            sanitize_filename_transliterated("C:\\Users", "Export"),
            "C__Users"
        );
        assert_eq!(sanitize_filename_transliterated("", "Export"), "Export");
        assert_eq!(sanitize_filename_transliterated("___", "Export"), "Export");
        assert_eq!(sanitize_filename_transliterated("   ", "Export"), "Export");
        assert_eq!(sanitize_filename_transliterated("é/€", "Export"), "Export");
    }
}
