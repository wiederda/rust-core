# rust-core-gui

Optionale `egui`-Komponenten und native Datei-/Verzeichnisauswahl. Nicht
erforderlich für CLI-Anwendungen.

- Crate: `rust-core-gui` (Bibliotheksname `rust_core_gui`)
- Abhängigkeiten: `rust-core-error`, `egui` 0.37, `rfd` 0.15
- Plattform: plattformneutral (GUI-Abhängigkeit bleibt optional in diesem Crate)
- egui ist Immediate-Mode: Fenster und Dialoge werden jeden Frame gezeichnet;
  Rückgabewerte gelten für den aktuellen Frame.

## Einbindung

```toml
[dependencies]
rust-core-gui = { git = "https://github.com/wiederda/rust-core", package = "rust-core-gui" }
```

## Öffentliche API

### `mod dialogs`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `show_info_dialog` | `pub fn show_info_dialog(ctx: &Context, title: &str, message: &str)` | Nicht verschieb-/größenänderbares Fenster mit Text und Hinweis, es über das Fenstersymbol zu schließen |
| `show_confirmation_dialog` | `pub fn show_confirmation_dialog(ctx: &Context, title: &str, message: &str) -> bool` | Fenster mit OK-Button; liefert `true` ausschließlich im Frame, in dem OK geklickt wurde |
| `show_error_dialog` | `pub fn show_error_dialog(ctx: &Context, title: &str, error: &CoreError)` | Info-Dialog mit `"Fehler: <error>"` |
| `show_warning_dialog` | `pub fn show_warning_dialog(ctx: &Context, title: &str, message: &str)` | Info-Dialog mit `"Warnung: <message>"` |

### `mod file_select`

Native Dialoge über `rfd`. `open_file_dialog`/`open_directory_dialog`
ignorieren den `ctx`-Parameter (API-Kompatibilität) und liefern Strings;
alle anderen Funktionen liefern `PathBuf`.

| Funktion | Signatur | Verhalten |
|---|---|---|
| `open_file_dialog` | `pub fn open_file_dialog(_ctx: &Context, title: &str, filter: &str) -> Option<String>` | Dateiauswahl; `filter` ist eine Endung ohne Punkt (`"*.md"` und `".md"` werden ebenfalls akzeptiert). Leerer Filter → Dialog ohne Filter |
| `open_directory_dialog` | `pub fn open_directory_dialog(_ctx: &Context, title: &str) -> Option<String>` | Verzeichnisauswahl mit Titel |
| `pick_file` | `pub fn pick_file() -> Option<PathBuf>` | Dateiauswahl ohne Titel |
| `pick_file_with_title` | `pub fn pick_file_with_title(title: &str) -> Option<PathBuf>` | Dateiauswahl mit Titel |
| `pick_file_filtered` | `pub fn pick_file_filtered(title: &str, filter_name: &str, extensions: &[&str]) -> Option<PathBuf>` | Dateiauswahl mit sichtbarem Filternamen und Endungen ohne Punkt (z. B. `&["asc", "pgp"]`) |
| `pick_files` | `pub fn pick_files() -> Option<Vec<PathBuf>>` | Mehrfachauswahl ohne Titel |
| `pick_files_filtered` | `pub fn pick_files_filtered(title: &str, filter_name: &str, extensions: &[&str]) -> Option<Vec<PathBuf>>` | Mehrfachauswahl mit Filter |
| `pick_folder` | `pub fn pick_folder() -> Option<PathBuf>` | Verzeichnisauswahl ohne Titel |
| `pick_folder_with_title` | `pub fn pick_folder_with_title(title: &str) -> Option<PathBuf>` | Verzeichnisauswahl mit Titel |
| `save_file` | `pub fn save_file(default_name: &str) -> Option<PathBuf>` | Speichern-Dialog; leerer `default_name` wird ignoriert. Der Aufrufer prüft ein vorhandenes Ziel selbst. |

### `mod confirmations`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `confirm_critical_operation` | `pub fn confirm_critical_operation(ctx: &Context, operation: &str) -> bool` | Bestätigungsdialog mit Warnung vor möglicher Nicht-Umkehrbarkeit |
| `confirm_normal_operation` | `pub fn confirm_normal_operation(ctx: &Context, operation: &str) -> bool` | Bestätigungsdialog mit `"Möchten Sie <operation> wirklich ausführen?"` |

### `mod error_display`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `show_error` | `pub fn show_error(ctx: &Context, error: &CoreError, title: Option<&str>)` | Fehlerdialog; Standardtitel `"Fehler"` |
| `show_warning` | `pub fn show_warning(ctx: &Context, message: &str, title: Option<&str>)` | Warnungsdialog; Standardtitel `"Warnung"` |

### `mod status_display`

```rust
pub enum StatusType { Info, Success, Warning, Error } // Debug, Clone, Copy, PartialEq, Eq
```

| Funktion | Signatur | Verhalten |
|---|---|---|
| `show_progress_bar` | `pub fn show_progress_bar(ctx: &Context, progress: f32, text: &str)` | Fenster `"Fortschritt"` mit `ProgressBar`; `progress` wird auf `0.0..=1.0` begrenzt |
| `show_status_text` | `pub fn show_status_text(ctx: &Context, status: &str, status_type: StatusType)` | Fenster `"Status"` mit eingefärbtem Text: Info blau, Success grün, Warning orange, Error rot |

### `mod progress_display`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `show_modal_progress` | `pub fn show_modal_progress(ctx: &Context, progress: f32, message: &str)` | Fenster `"Bitte warten ..."` mit zentrierter Fortschrittsanzeige (`0.0..=1.0`) |
| `show_non_modal_progress` | `pub fn show_non_modal_progress(ctx: &Context, progress: f32, message: &str)` | Fenster `"Fortschritt"` mit Fortschrittsanzeige (`0.0..=1.0`) |

Beide Funktionen zeichnen ein normales `egui::Window`; eine Sperre der
übrigen Oberfläche ist nicht implementiert.

### `mod ui_components`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `primary_button` | `pub fn primary_button(ui: &mut Ui, text: &str) -> Response` | Button mit blauer Füllung (RGB 0, 120, 215) |
| `secondary_button` | `pub fn secondary_button(ui: &mut Ui, text: &str) -> Response` | Standard-Button |
| `text_field` | `pub fn text_field(ui: &mut Ui, label: &str, text: &mut String) -> Response` | Horizontaler Label + einzeiliges Textfeld |
| `combo_box` | `pub fn combo_box(ui: &mut Ui, label: &str, options: &[&str], selected: &mut usize) -> Response` | Label + Auswahlbox; bei leerer Auswahl deaktivierter Button; `selected` wird auf den gültigen Bereich begrenzt |

### `mod layout`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `get_standard_margin` | `pub fn get_standard_margin() -> egui::Margin` | `Margin::same(8)` |
| `centered_layout` | `pub fn centered_layout(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui))` | Zentrierte Top-Down-Anordnung |
| `vertical_spacer` | `pub fn vertical_spacer(ui: &mut Ui, height: f32)` | Abstand; negative Werte werden zu `0.0` |

### `mod info_display`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `show_info_window` | `pub fn show_info_window(ctx: &Context, title: &str, content: &str)` | Verschieb- und größenänderbares, einklappbares Fenster mit Text |
| `show_config_window` | `pub fn show_config_window(ctx: &Context, title: &str, add_contents: impl FnOnce(&mut Ui))` | Einklappbares, größenänderbares Fenster mit eigener egui-Inhalts-Closure |

### Top-Level

| Funktion | Signatur | Verhalten |
|---|---|---|
| `create_default_window` | `pub fn create_default_window(ctx: &Context, title: &str, content: impl egui::Widget)` | Einklappbares, größenänderbares Fenster mit genau einem Widget |
| `get_default_window_style` | `pub fn get_default_window_style() -> egui::Frame` | `Frame` mit hellgrauer Füllung (RGB 245, 245, 245) |

## Beispiel

Innerhalb einer `egui::App::update`-Methode:

```rust
use rust_core_gui::{confirmations, file_select};

fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
    if self.show_delete_dialog && confirmations::confirm_critical_operation(ctx, "Löschen") {
        // Aktion ausführen; nur in diesem Frame true.
    }
    if ui.button("Datei öffnen").clicked() {
        if let Some(path) = file_select::pick_file_filtered("Öffnen", "Text", &["txt", "md"]) {
            self.open(path);
        }
    }
}
```

## Hinweise und Grenzen

- `show_confirmation_dialog` speichert keinen Zustand: Der Rückgabewert ist nur
  im Klick-Frame `true`; die Anwendung muss das Fenster über eigene Logik
  weiter anzeigen oder schließen.
- `file_select::open_file_dialog` und `open_directory_dialog` nehmen `ctx`
  entgegen, verwenden es aber nicht; die nativen Dialoge blockieren.
- Datei- und Verzeichnisdialoge nutzen `rfd`; Filterendungen werden ohne Punkt
  erwartet.
- Es gibt keine echte modale Sperre für Fortschrittsfenster.
- CLI-Anwendungen sollen die GUI-Abhängigkeit nicht einbinden.

## Tests

Das Crate enthält keine Unit-Tests.
