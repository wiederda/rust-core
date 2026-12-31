# rust-core-xlsx

Anwendungsneutrale Helfer für Excel-Dateien: Bereinigung und Eindeutigkeit von
Blattnamen, Ergänzung der `.xlsx`-Endung und Bereinigung von Dateinamen.

- Crate: `rust-core-xlsx` (Bibliotheksname `rust_core_xlsx`)
- Abhängigkeiten: keine (nur `std`)
- Plattform: plattformneutral

## Einbindung

```toml
[dependencies]
rust-core-xlsx = { git = "https://github.com/wiederda/rust-core", package = "rust-core-xlsx" }
```

## Öffentliche API

### Konstante

| Element | Bedeutung |
|---|---|
| `DEFAULT_SHEET_NAME: &str = "Ordner"` | Standard-Blattname, wenn kein gültiger Name übrig bleibt |

### Blattnamen

| Funktion | Rückgabe | Verhalten |
|---|---|---|
| `sanitize_sheet_name(name: &str)` | `String` | Bereinigt einen Namen mit `DEFAULT_SHEET_NAME` als Ersatz |
| `sanitize_sheet_name_or(name: &str, fallback: &str)` | `String` | Wie oben, mit eigenem Ersatznamen |
| `unique_sheet_name(base: &str, used: &mut HashSet<String>)` | `String` | Liefert einen eindeutigen Blattnamen und merkt ihn in `used` vor |

Bereinigung in `sanitize_sheet_name_or`:

1. Die Zeichen `: \ / ? * [ ]` sowie Steuerzeichen werden durch `_` ersetzt.
2. Der Name wird um führende/abschließende Leerzeichen und einfache Anführungszeichen (`'`) bereinigt.
3. Bleibt nichts übrig, wird `fallback` verwendet (nicht erneut bereinigt, aber auf 31 Zeichen gekürzt).
4. `History` (ohne Beachtung der Groß-/Kleinschreibung) wird zu `History_`, weil der Name in Excel reserviert ist.
5. Das Ergebnis wird auf maximal 31 Zeichen gekürzt.

`unique_sheet_name`:

- Bereinigt `base` zuerst mit `sanitize_sheet_name`.
- Prüft ohne Beachtung der Groß-/Kleinschreibung über die kleingeschriebenen Schlüssel in `used`.
- Bei Kollisionen wird ` (2)`, ` (3)`, … angehängt; der Basisname wird dabei so gekürzt, dass das Endergebnis höchstens 31 Zeichen lang bleibt.
- Der zurückgegebene Name wird in `used` eingetragen.

### Dateinamen und Endungen

| Funktion | Rückgabe | Verhalten |
|---|---|---|
| `with_xlsx_extension(path: PathBuf)` | `PathBuf` | Ergänzt `.xlsx`, falls die vorhandene Endung nicht (Groß-/Kleinschreibung egal) `xlsx` ist |
| `sanitize_filename(name: &str, fallback: &str)` | `String` | Ersetzt alle nicht-ASCII-alphanumerischen Zeichen durch `_`, entfernt führende/abschließende `_` und liefert `fallback`, wenn nichts übrig bleibt |
| `sanitize_filename_transliterated(name: &str, fallback: &str)` | `String` | Wie `sanitize_filename`, wandelt aber deutsche Umlaute und `ß` vorher in ASCII um |

### `sanitize_filename_transliterated`

```rust
pub fn sanitize_filename_transliterated(name: &str, fallback: &str) -> String
```

Parameter:

- `name`: zu bereinigender Dateiname.
- `fallback`: Ersatzwert, wenn nach der Bereinigung nichts übrig bleibt.

Rückgabe: bereinigter Dateiname; führende und abschließende Unterstriche werden
entfernt.

Umwandlungsregeln:

| Zeichen | Umwandlung |
|---|---|
| `ä` | `ae` |
| `ö` | `oe` |
| `ü` | `ue` |
| `Ä` | `Ae` |
| `Ö` | `Oe` |
| `Ü` | `Ue` |
| `ß` | `ss` |
| Leerzeichen | `_` |
| Sonstige nicht unterstützte Zeichen | `_` |

Unterschied zu `sanitize_filename`:

- `sanitize_filename` lässt die bestehende API unverändert und ersetzt alle
  nicht-ASCII-alphanumerischen Zeichen (einschließlich Umlaute und `ß`) durch
  `_`; z. B. wird `Müller Projekt` zu `M_ller_Projekt`.
- `sanitize_filename_transliterated` wandelt die genannten deutschen Zeichen
  in lesbare ASCII-Folgen um; z. B. wird `Müller Projekt` zu `Mueller_Projekt`.
- Beide Funktionen entfernen führende/abschließende `_` und verwenden `fallback`
  bei leerem Ergebnis.

Hinweise:

- `with_xlsx_extension` **ersetzt** eine vorhandene andere Endung, z. B. wird `bericht.txt` zu `bericht.xlsx`.
- `sanitize_filename` akzeptiert nur ASCII-Buchstaben und -Ziffern; Umlaute und Sonderzeichen werden zu `_`.
- `sanitize_filename_transliterated` kehrt nur `ä`, `ö`, `ü`, `Ä`, `Ö`, `Ü` und `ß` um; andere Nicht-ASCII-Zeichen (z. B. `é`) werden zu `_`.

## Beispiel

```rust
use std::collections::HashSet;
use std::path::PathBuf;
use rust_core_xlsx::{
    sanitize_filename, sanitize_filename_transliterated, sanitize_sheet_name, unique_sheet_name,
    with_xlsx_extension,
};

assert_eq!(sanitize_sheet_name("Projekte"), "Projekte");
assert_eq!(sanitize_sheet_name("a:b/c?d"), "a_b_c_d");
assert_eq!(sanitize_sheet_name(""), "Ordner");
assert_eq!(sanitize_sheet_name("History"), "History_");

let mut used = HashSet::new();
assert_eq!(unique_sheet_name("Downloads", &mut used), "Downloads");
assert_eq!(unique_sheet_name("Downloads", &mut used), "Downloads (2)");
assert_eq!(unique_sheet_name("downloads", &mut used), "downloads (3)");

assert_eq!(with_xlsx_extension(PathBuf::from("Bericht")), PathBuf::from("Bericht.xlsx"));
assert_eq!(with_xlsx_extension(PathBuf::from("Bericht.XLSX")), PathBuf::from("Bericht.XLSX"));
assert_eq!(sanitize_filename("Projekt 2026", "Export"), "Projekt_2026");
assert_eq!(sanitize_filename("___", "Export"), "Export");

// Transliteration deutscher Zeichen
assert_eq!(sanitize_filename_transliterated("Müller Projekt", "Export"), "Mueller_Projekt");
assert_eq!(sanitize_filename_transliterated("Schönberg", "Export"), "Schoenberg");
assert_eq!(sanitize_filename_transliterated("Straße", "Export"), "Strasse");
assert_eq!(sanitize_filename_transliterated("Änderungen 2026", "Export"), "Aenderungen_2026");
assert_eq!(sanitize_filename_transliterated("Projekt/Test", "Export"), "Projekt_Test");
assert_eq!(sanitize_filename_transliterated("___", "Export"), "Export");
```

## Tests

Das Crate enthält Unit-Tests für Blattnamen-Bereinigung, Eindeutigkeit,
`.xlsx`-Endung sowie Dateinamen-Bereinigung einschließlich Transliteration
deutscher Umlaute und `ß` (`cargo test -p rust-core-xlsx`).
