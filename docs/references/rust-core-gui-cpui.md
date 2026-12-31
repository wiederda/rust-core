# rust-core-gui-cpui

Optionale CPUI-Komponenten und native Datei-/Verzeichnisauswahl. Gleichwertige
CPUI-Alternative zu `rust-core-gui`; nicht erforderlich für CLI-Anwendungen.

- Crate: `rust-core-gui-cpui` (Bibliotheksname `rust_core_gui_cpui`)
- Abhängigkeiten: `rust-core-error`, `cpui` 0.5.0, `rfd` 0.15
- Dev-Abhängigkeit: `cpui-test` 0.5.0 (Oberflächentests ohne Fenster)
- Plattform: Windows x86-64 und Linux x86-64 (Release-Ziele des Workspace).
  CPUI 0.5.0 unterstützt macOS 13, Windows 10 und Linux glibc 2.28; iOS 16 und
  Android 8 sind laut CPUI experimentell. Native Dateidialoge laufen über `rfd`
  (unter Linux ggf. über Portal, `zenity` oder `kdialog`).
- Mindest-Rust-Version: 1.89 (CPUI 0.5.0; die Workspace-`rust-version` wurde
  entsprechend von 1.88 auf 1.89 angehoben).
- CPUI ist ein Immediate-Mode-Framework mit Zustands- und Ereignismodell:
  Dialoge werden über einen Schlüssel geöffnet (`cpui::Ui::open_dialog`) und in
  jedem Durchlauf deklariert. CPUI führt pro Frame mehrere Durchläufe
  (`App::ui`) aus, bis das Layout stabil ist. Ereignisrückgaben wie `true` nach
  einer Bestätigung gelten nur für den Durchlauf, in dem das Ereignis eintritt;
  Aktionen sollten im selben Durchlauf ausgeführt oder gesammelt werden.

## Einbindung

```toml
[dependencies]
rust-core-gui-cpui = { git = "https://github.com/wiederda/rust-core", package = "rust-core-gui-cpui" }
```

Die Anwendung startet das Fenster selbst mit `cpui::run`:

```rust
use cpui::{App, Ui};
use rust_core_gui_cpui::{create_default_window, dialogs};

struct MeinFenster {
    zeigen: bool,
}

impl App for MeinFenster {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui.button("Info öffnen").clicked() {
            self.zeigen = true;
            ui.open_dialog("info");
        }
        dialogs::show_info_dialog(ui, "info", "Information", "Hallo CPUI");
    }
}

fn main() -> Result<(), cpui::Error> {
    cpui::run(create_default_window("Mein Fenster"), MeinFenster { zeigen: false })
}
```

## Öffentliche API

Alle Funktionen mit `ui: &mut Ui<'_>` zeichnen in den aktuellen CPUI-Durchlauf.
Funktionen mit einem Schlüssel `key: impl Hash + Copy` setzen voraus, dass der
zugehörige CPUI-Dialog zuvor mit `ui.open_dialog(key)` geöffnet wurde; sie
deklarieren den Dialog dann in jedem Durchlauf. Geschlossen wird über den
eigenen Button, `ui.close_dialog(key)`, Escape oder (bei normalen Dialogen) den
Hintergrund. `ui.dialog_dismissed(key)` meldet eine Schließung durch den Nutzer.
CPUI speichert den Dialogzustand selbst; es gibt keine pro Aufruf neu erzeugte
Fensterstruktur wie bei egui.

### `mod dialogs`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `show_info_dialog` | `pub fn show_info_dialog(ui: &mut Ui<'_>, key: impl Hash + Copy, title: &str, message: &str) -> bool` | Modaler Dialog mit Titel, `ui.alert(message)` in Akzentfarbe und OK-Button; OK schließt den Dialog. Liefert `true`, solange der Dialogzustand offen ist. |
| `show_confirmation_dialog` | `pub fn show_confirmation_dialog(ui: &mut Ui<'_>, key: impl Hash + Copy, title: &str, message: &str) -> bool` | Bestätigungsdialog (`ui.alert_dialog`) mit `"OK"` und `"Abbrechen"`. Liefert ausschließlich in dem Durchlauf `true`, in dem `"OK"` geklickt wird; OK schließt, Abbrechen schließt ohne Bestätigung. |
| `show_error_dialog` | `pub fn show_error_dialog(ui: &mut Ui<'_>, key: impl Hash + Copy, title: &str, error: &CoreError) -> bool` | Info-Dialog mit `"Fehler: <error>"` in der Gefahrenfarbe (`Tone::Danger`) und OK-Button. |
| `show_warning_dialog` | `pub fn show_warning_dialog(ui: &mut Ui<'_>, key: impl Hash + Copy, title: &str, message: &str) -> bool` | Info-Dialog mit `"Warnung: <message>"` in der Warnfarbe (`Tone::Warning`) und OK-Button. |
| `show_success_dialog` | `pub fn show_success_dialog(ui: &mut Ui<'_>, key: impl Hash + Copy, title: &str, message: &str) -> bool` | Erfolgsdialog mit `message` in der Erfolgsfarbe (`Tone::Success`) und OK-Button. Zusätzliche Funktion gegenüber `rust-core-gui`. |

### `mod file_select`

Native Dialoge über `rfd` (blockierend bis zum Abschluss des Dialogs); alle
Funktionen liefern `Option<PathBuf>` bzw. `Option<Vec<PathBuf>>`, die beiden
`open_*`-Funktionen `Option<String>`. Filterendungen werden ohne Punkt erwartet;
führende `"*."`, `"."` und Leerzeichen werden entfernt. Ein leerer Filtername
oder eine leere Endungsliste deaktiviert den Filter.

| Funktion | Signatur | Verhalten |
|---|---|---|
| `normalize_extension` | `pub fn normalize_extension(extension: &str) -> String` | Normalisiert eine einzelne Dateiendung für einen Filter. |
| `normalize_extensions` | `pub fn normalize_extensions(extensions: &[&str]) -> Vec<String>` | Normalisiert mehrere Endungen und entfernt leere Einträge. |
| `open_file_dialog` | `pub fn open_file_dialog(title: &str, filter: &str) -> Option<String>` | Dateiauswahl; `filter` ist eine Endung ohne Punkt (`"*.md"` und `".md"` werden ebenfalls akzeptiert). Leerer Filter öffnet ohne Filter. |
| `open_directory_dialog` | `pub fn open_directory_dialog(title: &str) -> Option<String>` | Verzeichnisauswahl mit Titel. |
| `pick_file` | `pub fn pick_file() -> Option<PathBuf>` | Dateiauswahl ohne Titel. |
| `pick_file_with_title` | `pub fn pick_file_with_title(title: &str) -> Option<PathBuf>` | Dateiauswahl mit Titel. |
| `pick_file_filtered` | `pub fn pick_file_filtered(title: &str, filter_name: &str, extensions: &[&str]) -> Option<PathBuf>` | Dateiauswahl mit sichtbarem Filternamen und Endungen ohne Punkt (z. B. `&["asc", "pgp"]`). |
| `pick_files` | `pub fn pick_files() -> Option<Vec<PathBuf>>` | Mehrfachauswahl ohne Titel. |
| `pick_files_filtered` | `pub fn pick_files_filtered(title: &str, filter_name: &str, extensions: &[&str]) -> Option<Vec<PathBuf>>` | Mehrfachauswahl mit Filter. |
| `pick_folder` | `pub fn pick_folder() -> Option<PathBuf>` | Verzeichnisauswahl ohne Titel. |
| `pick_folder_with_title` | `pub fn pick_folder_with_title(title: &str) -> Option<PathBuf>` | Verzeichnisauswahl mit Titel. |
| `pick_folders` | `pub fn pick_folders() -> Option<Vec<PathBuf>>` | Mehrfachauswahl von Verzeichnissen ohne Titel. Zusätzliche Funktion. |
| `pick_folders_with_title` | `pub fn pick_folders_with_title(title: &str) -> Option<Vec<PathBuf>>` | Mehrfachauswahl von Verzeichnissen mit Titel. Zusätzliche Funktion. |
| `save_file` | `pub fn save_file(default_name: &str) -> Option<PathBuf>` | Speichern-Dialog; leerer `default_name` wird ignoriert. Der Aufrufer prüft ein vorhandenes Ziel selbst. |
| `save_file_filtered` | `pub fn save_file_filtered(title: &str, default_name: &str, filter_name: &str, extensions: &[&str]) -> Option<PathBuf>` | Speichern-Dialog mit Titel, vorgeschlagenem Dateinamen und Filter; leerer `default_name` bzw. leerer Filter wird ignoriert. Zusätzliche Funktion. |

### `mod confirmations`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `confirm_critical_operation` | `pub fn confirm_critical_operation(ui: &mut Ui<'_>, key: impl Hash + Copy, operation: &str) -> bool` | Bestätigungsdialog `"Kritische Operation"` mit Warnung vor möglicher Nicht-Umkehrbarkeit und Text `"Soll <operation> wirklich ausgeführt werden? Diese Aktion kann möglicherweise nicht rückgängig gemacht werden."`; als kritisch (`danger`) markiert, Anfangsfokus liegt auf `"Abbrechen"`. |
| `confirm_normal_operation` | `pub fn confirm_normal_operation(ui: &mut Ui<'_>, key: impl Hash + Copy, operation: &str) -> bool` | Bestätigungsdialog `"Bestätigung"` mit `"Möchten Sie <operation> wirklich ausführen?"`. |

### `mod error_display`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `show_error` | `pub fn show_error(ui: &mut Ui<'_>, key: impl Hash + Copy, error: &CoreError, title: Option<&str>) -> bool` | Fehlerdialog; Standardtitel `"Fehler"`. |
| `show_warning` | `pub fn show_warning(ui: &mut Ui<'_>, key: impl Hash + Copy, message: &str, title: Option<&str>) -> bool` | Warnungsdialog; Standardtitel `"Warnung"`. |
| `show_info` | `pub fn show_info(ui: &mut Ui<'_>, key: impl Hash + Copy, message: &str, title: Option<&str>) -> bool` | Informationsdialog; Standardtitel `"Information"`. Zusätzliche Funktion. |
| `show_success` | `pub fn show_success(ui: &mut Ui<'_>, key: impl Hash + Copy, message: &str, title: Option<&str>) -> bool` | Erfolgsdialog; Standardtitel `"Erfolg"`. Zusätzliche Funktion. |

### `mod status_display`

```rust
pub enum StatusType { Info, Success, Warning, Error } // Debug, Clone, Copy, PartialEq, Eq
```

| Funktion | Signatur | Verhalten |
|---|---|---|
| `StatusType::tone` | `pub fn tone(self) -> cpui::Tone` | Bildet den Statustyp auf eine CPUI-Farbe ab: Info → `Accent`, Success → `Success`, Warning → `Warning`, Error → `Danger`. |
| `StatusType::label` | `pub fn label(self) -> &'static str` | Sichtbare Bezeichnung: `"Information"`, `"Erfolg"`, `"Warnung"`, `"Fehler"`. |
| `show_progress_bar` | `pub fn show_progress_bar(ui: &mut Ui<'_>, progress: f32, text: &str) -> cpui::Response` | Zeichnet Text und darunter einen CPUI-Fortschrittsbalken (`ui.progress`) im aktuellen Layout. `progress` wird auf `0.0..=1.0` begrenzt, `NaN` wird `0.0`. Liefert die Antwort des Fortschrittsbalkens. |
| `show_status_text` | `pub fn show_status_text(ui: &mut Ui<'_>, status: &str, status_type: StatusType) -> cpui::Response` | Zeigt einen ganzbreiten CPUI-Alert mit passendem `Tone` und Titel aus `StatusType::label()`; der Text steht in `status`. Liefert die Antwort des Alerts (z. B. für `closed()`). |

### `mod progress_display`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `clamp_progress` | `pub fn clamp_progress(progress: f32) -> f32` | Begrenzt einen Fortschrittswert auf `0.0..=1.0`; `NaN` wird zu `0.0`, `+∞` zu `1.0`, `-∞` zu `0.0`. |
| `show_modal_progress` | `pub fn show_modal_progress(ui: &mut Ui<'_>, key: impl Hash + Copy, progress: f32, message: &str) -> bool` | Modaler CPUI-Dialog `"Bitte warten ..."` mit Fortschrittsbalken und `message`. Sperrt die übrige Oberfläche über den modalen Scrim; Escape, Klick auf den Hintergrund oder `ui.close_dialog(key)` schließt. Liefert `true`, solange der Dialogzustand offen ist. |
| `show_non_modal_progress` | `pub fn show_non_modal_progress(ui: &mut Ui<'_>, progress: f32, message: &str) | Zeichnet eine nicht modale Karte unten rechts über der Oberfläche (`ui.overlay(Place::At(..))`) mit Text und Fortschrittsbalken; blockiert keine Eingaben. Zum Ausblenden den Aufruf unterlassen. |

### `mod ui_components`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `primary_button` | `pub fn primary_button(ui: &mut Ui<'_>, text: &str) -> cpui::Response` | CPUI-Button in Akzentfarbe (`ButtonVariant::Primary`). |
| `secondary_button` | `pub fn secondary_button(ui: &mut Ui<'_>, text: &str) -> cpui::Response` | Standard-Button (`ButtonVariant::Secondary`). |
| `text_field` | `pub fn text_field(ui: &mut Ui<'_>, label: &str, text: &mut String) -> cpui::Response` | CPUI-Feld (`ui.field`) mit Beschriftung und einzeiligem Textfeld (`ui.text_input`); Antwort des Textfelds (`changed()`/`submitted()`). |
| `combo_box` | `pub fn combo_box(ui: &mut Ui<'_>, label: &str, options: &[&str], selected: &mut usize) -> cpui::Response` | CPUI-Feld mit `ui.select`; `selected` wird vor der Anzeige auf den gültigen Bereich begrenzt. Bei leerer Auswahlliste wird eine deaktivierte Schaltfläche mit `label` angezeigt. |

### `mod layout`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `get_standard_margin` | `pub fn get_standard_margin() -> cpui::Edges` | `Edges::all(8)`. |
| `centered_layout` | `pub fn centered_layout<'a>(ui: &mut Ui<'a>, add_contents: impl FnOnce(&mut Ui<'a>))` | Zentrierte vertikale Anordnung (`ui.column().w_fill().items_center()`). |
| `vertical_spacer` | `pub fn vertical_spacer(ui: &mut Ui<'_>, height: f32)` | Abstand mit fester Höhe; negative Werte werden zu `0.0` (ein Wert von `0.0` zeichnet nichts). |

### `mod info_display`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `show_info_window` | `pub fn show_info_window(ui: &mut Ui<'_>, key: impl Hash + Copy, title: &str, content: &str) -> bool` | Modaler CPUI-Dialog mit Titel und Text; liefert `true`, solange der Dialogzustand offen ist. |
| `show_config_window` | `pub fn show_config_window<R>(ui: &mut Ui<'_>, key: impl Hash + Copy, title: &str, add_contents: impl FnOnce(&mut Ui<'_>) -> R) -> Option<R>` | Modaler CPUI-Dialog mit eigener CPUI-Inhalts-Closure; liefert deren Ergebnis, wenn der Dialog in diesem Durchlauf dargestellt wird, sonst `None` (auch während des Einblendens). |

### Top-Level

| Funktion | Signatur | Verhalten |
|---|---|---|
| `create_default_window` | `pub fn create_default_window(title: impl Into<String>) -> Options` | Erstellt CPUI-`Options` mit `title` und den CPUI-Standardwerten (Größe 800 × 600, verschieb- und größenänderbar, `centered: false`). Wird an `cpui::run` oder `AppControl::open_window` übergeben. |
| `get_default_window_style` | `pub fn get_default_window_style() -> Style` | CPUI-`Style` mit hellgrauem Hintergrund `Color::hex(0xF5F5F5)`. |

## Beispiel

Innerhalb von `App::ui`; Dialoge werden zusätzlich zur Deklaration mit
`ui.open_dialog` geöffnet. Das vollständige Beispiel liegt unter
`crates/gui-cpui/examples/demo.rs` (`cargo run -p rust-core-gui-cpui --example demo`).

```rust
use cpui::{App, Ui};
use rust_core_error::CoreError;
use rust_core_gui_cpui::{
    confirmations, create_default_window, dialogs, error_display, file_select,
    progress_display, status_display, ui_components,
};

struct Demo {
    name: String,
    progress: f32,
    gespeichert: bool,
}

impl App for Demo {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui.button("Löschen").danger().clicked() {
            ui.open_dialog("delete");
        }
        if ui.button("Datei öffnen").clicked() {
            if let Some(path) = file_select::pick_file_filtered("Öffnen", "Text", &["txt", "md"]) {
                self.name = path.display().to_string();
            }
        }
        if ui_components::primary_button(ui, "Speichern").clicked() {
            self.gespeichert = true;
        }
        ui_components::text_field(ui, "Name", &mut self.name);
        status_display::show_progress_bar(ui, self.progress, "Fortschritt");
        status_display::show_status_text(ui, "Gespeichert", status_display::StatusType::Success);

        if confirmations::confirm_critical_operation(ui, "delete", "Datei löschen") {
            // Nur im Bestätigungs-Durchlauf true: Aktion hier ausführen.
        }
        dialogs::show_info_dialog(ui, "info", "Information", "Hinweis");
        let _ = error_display::show_error(
            ui,
            "error",
            &CoreError::General("Beispielfehler".to_owned()),
            None,
        );
        let _ = progress_display::show_modal_progress(ui, "work", self.progress, "Läuft");
    }
}

fn main() -> Result<(), cpui::Error> {
    cpui::run(create_default_window("Demo"), Demo {
        name: String::new(),
        progress: 0.5,
        gespeichert: false,
    })
}
```

## Abweichungen zu `rust-core-gui`

`rust-core-gui` bleibt unverändert. Fachlich gleiche Funktionen sind vorhanden;
die CPUI-Umsetzung folgt deren Zustands-, Schlüssel- und Ereignismodell:

- **Kein `Context`-Parameter:** CPUI übergibt `&mut Ui<'_>` an `App::ui`. Die
  vergleichbaren Dialog- und Anzeigefunktionen nehmen stattdessen `ui` und einen
  Dialogschlüssel `key: impl Hash + Copy` entgegen.
- **Zustandsbehaftete Dialoge:** egui-Fenster werden zustandslos in jedem Frame
  deklariert. CPUI-Dialoge werden mit `ui.open_dialog(key)` geöffnet und über
  `ui.close_dialog(key)`, Escape, Hintergrundklick oder den eigenen Button
  geschlossen. Die Dialogfunktionen kehren zurück, wenn der Dialogzustand offen
  ist (`bool`) bzw. die Inhalts-Closure wird nur bei dargestellten Dialogen
  ausgeführt (`Option<R>`).
- **Mehrere Durchläufe pro Frame:** CPUI ruft `App::ui` mehrfach pro Frame auf,
  bis das Layout stabil ist. `true` aus Bestätigungen gilt nur für den
  Durchlauf des Klicks; Zustände, die über Frames erhalten bleiben sollen,
  müssen im App-Zustand gespeichert werden.
- **Blockierende native Dialoge über `rfd`:** CPUI besitzt mit
  `Ui::show_file_dialog` und `Ui::file_dialog_result` ein nicht blockierendes,
  schlüsselbasiertes Dateidialog-Modell, das keine Mehrfach-Ordnerauswahl kennt
  und auf Linux von Portal-/Systemwerkzeugen abhängt. Für die synchrone,
  gleichwertige API von `rust-core-gui` nutzt dieses Crate daher wie
  `rust-core-gui` `rfd` (blockierend, inklusive Mehrfach-Ordnerauswahl über
  `pick_folders`). Filter werden zusätzlich normalisiert.
- **Layout statt separater Fenster:** `show_progress_bar` zeichnet Text und
  Balken im aktuellen Layout, nicht in einem eigenen Fenster `"Fortschritt"`.
  `show_status_text` ist ein CPUI-Alert mit `Tone` statt eines Fensters
  `"Status"` mit eingefärbtem Text.
- **Fortschrittsanzeigen:** `show_modal_progress` nutzt einen echten modalen
  CPUI-Dialog mit Scrim (Sperre der übrigen Oberfläche) statt eines normalen
  egui-Fensters und liefert den Offen-Zustand als `bool`.
  `show_non_modal_progress` ist eine nicht blockierende Overlay-Karte unten
  rechts statt eines separaten Fensters.
- **Fenster und Stil:** `create_default_window` erzeugt CPUI-`Options` (Titel
  und Standardgröße 800 × 600) statt eines egui-Fensters mit Inhalts-Widget;
  das Fenster wird über `cpui::run` oder `AppControl::open_window` gestartet.
  `get_default_window_style` liefert einen CPUI-`Style` statt eines
  `egui::Frame`.
- **Zusätzliche Funktionen:** `dialogs::show_success_dialog`,
  `error_display::show_info`, `error_display::show_success`,
  `file_select::pick_folders`, `pick_folders_with_title`,
  `save_file_filtered`, `normalize_extension`, `normalize_extensions`,
  `status_display::StatusType::{tone,label}` und
  `progress_display::clamp_progress` ergänzen die gemeinsame API.
- **Rückgaben statt `()`:** Dialog-, Status- und Fortschrittsfunktionen liefern
  CPUI-`Response` bzw. Offen-Zustände, damit Aufrufer Ereignisse und Zustände
  auswerten können, ohne auf frameworkfremde APIs auszuweichen.
- **Keine `rust-core-gui-api`:** Allgemeine GUI-Funktionen werden in beiden
  GUI-Crates gepflegt; frameworkspezifische Funktionen bleiben in der jeweiligen
  Crate. Abweichungen werden hier dokumentiert.

## Tests

- Unit-Tests in `src/lib.rs`: Status-Farben und -Bezeichnungen,
  Fortschrittsbegrenzung, Filter-Normalisierung, Standardabstand sowie
  Fenster-Optionen und -Stil.
- Oberflächentests in `tests/ui.rs` mit `cpui-test::Harness` (ohne Fenster):
  Öffnen, Bedienen und Schließen von Informations-, Bestätigungs-, Fehler-,
  Warnungs-, Erfolgs- und Konfigurationsdialogen; Bestätigungsrückgaben und
  Anfangsfokus bei kritischen Operationen; Status- und Fortschrittsanzeigen
  (modal und nicht modal); Schaltflächen, Textfeld und Auswahlfeld per Zeiger,
  Tastatur und Bedienhilfen; Layout-Helfer.
