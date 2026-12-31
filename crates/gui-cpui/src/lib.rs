//! Optionale CPUI-Hilfsfunktionen. Dieses Crate ist nicht erforderlich für CLI-Anwendungen.
//!
//! CPUI ist ein Immediate-Mode-Framework mit Zustands- und Ereignismodell: Dialoge werden
//! über einen Schlüssel geöffnet ([`cpui::Ui::open_dialog`]) und in jedem Durchlauf deklariert.
//! Die Helfer in diesem Crate orientieren sich an diesem Modell. CPUI führt pro Frame mehrere
//! Durchläufe (`App::ui`) aus, bis das Layout stabil ist; Ereignisrückgaben wie `true` nach
//! einer Bestätigung gelten deshalb nur für den Durchlauf, in dem das Ereignis eintritt.
//! Aktionen sollten im selben Durchlauf ausgeführt oder gesammelt werden.

use cpui::{Color, Edges, Options, Style, Ui};
use rust_core_error::CoreError;

/// Einfache Dialoge.
///
/// Alle Dialogfunktionen setzen einen zuvor mit [`Ui::open_dialog`] geöffneten
/// CPUI-Dialogzustand unter `key` voraus. Ein Dialog kann mit Escape oder einem Klick
/// auf den Hintergrund geschlossen werden; [`Ui::dialog_dismissed`] meldet dies.
pub mod dialogs {
    use super::*;
    use std::hash::Hash;

    use cpui::Tone;

    fn show_message_dialog(
        ui: &mut Ui<'_>,
        key: impl Hash + Copy,
        title: &str,
        tone: Tone,
        message: &str,
    ) -> bool {
        let _ = ui.dialog(key).title(title).children(|ui| {
            ui.alert(message).tone(tone);
            ui.row().w_fill().justify_end().children(|ui| {
                if ui.button("OK").primary().clicked() {
                    ui.close_dialog(key);
                }
            });
        });
        ui.is_dialog_open(key)
    }

    /// Zeigt einen Informationsdialog. Liefert `true`, solange der Dialogzustand offen ist.
    pub fn show_info_dialog(
        ui: &mut Ui<'_>,
        key: impl Hash + Copy,
        title: &str,
        message: &str,
    ) -> bool {
        show_message_dialog(ui, key, title, Tone::Accent, message)
    }

    /// Zeigt einen Bestätigungsdialog mit `"OK"` und `"Abbrechen"`.
    ///
    /// Liefert ausschließlich in dem Durchlauf `true`, in dem `"OK"` angeklickt wird.
    /// Der Dialog wird dabei geschlossen; `"Abbrechen"` schließt ihn ohne Bestätigung.
    pub fn show_confirmation_dialog(
        ui: &mut Ui<'_>,
        key: impl Hash + Copy,
        title: &str,
        message: &str,
    ) -> bool {
        ui.alert_dialog(key, title)
            .description(message)
            .confirm("OK")
            .cancel("Abbrechen")
            .confirmed()
    }

    /// Zeigt einen Fehlerdialog mit `"Fehler: <error>"` in der Warnfarbe.
    pub fn show_error_dialog(
        ui: &mut Ui<'_>,
        key: impl Hash + Copy,
        title: &str,
        error: &CoreError,
    ) -> bool {
        show_message_dialog(ui, key, title, Tone::Danger, &format!("Fehler: {error}"))
    }

    /// Zeigt einen Warnungsdialog mit `"Warnung: <message>"`.
    pub fn show_warning_dialog(
        ui: &mut Ui<'_>,
        key: impl Hash + Copy,
        title: &str,
        message: &str,
    ) -> bool {
        show_message_dialog(
            ui,
            key,
            title,
            Tone::Warning,
            &format!("Warnung: {message}"),
        )
    }

    /// Zeigt einen Erfolgsdialog.
    pub fn show_success_dialog(
        ui: &mut Ui<'_>,
        key: impl Hash + Copy,
        title: &str,
        message: &str,
    ) -> bool {
        show_message_dialog(ui, key, title, Tone::Success, message)
    }
}

/// Native Datei- und Verzeichnisauswahl.
///
/// Die Funktionen blockieren bis zum Abschluss des nativen Dialogs und nutzen wie
/// `rust-core-gui` die frameworkunabhängige Bibliothek `rfd`. Filterendungen werden
/// ohne Punkt erwartet; führende `"*."` oder `"."` werden ebenso entfernt wie
/// Leerzeichen. Eine leere Filterliste oder ein leerer Filtername deaktiviert den Filter.
pub mod file_select {
    use std::path::PathBuf;

    /// Normalisiert eine einzelne Dateiendung für einen Filter.
    pub fn normalize_extension(extension: &str) -> String {
        extension
            .trim()
            .trim_start_matches("*.")
            .trim_start_matches('.')
            .to_owned()
    }

    /// Normalisiert eine Liste von Dateiendungen und entfernt leere Einträge.
    pub fn normalize_extensions(extensions: &[&str]) -> Vec<String> {
        extensions
            .iter()
            .map(|extension| normalize_extension(extension))
            .filter(|extension| !extension.is_empty())
            .collect()
    }

    fn with_filter(
        dialog: rfd::FileDialog,
        filter_name: &str,
        extensions: &[&str],
    ) -> rfd::FileDialog {
        let normalized = normalize_extensions(extensions);
        if filter_name.trim().is_empty() || normalized.is_empty() {
            dialog
        } else {
            dialog.add_filter(filter_name, &normalized)
        }
    }

    /// Öffnet einen nativen Dateidialog. `filter` ist eine Dateiendung ohne Punkt
    /// (`"*.md"` und `".md"` werden ebenfalls akzeptiert). Ein leerer Filter öffnet
    /// den Dialog ohne Filter. Liefert den vollen Pfad als String.
    pub fn open_file_dialog(title: &str, filter: &str) -> Option<String> {
        let extension = normalize_extension(filter);
        let dialog = rfd::FileDialog::new().set_title(title);
        let selected = if extension.is_empty() {
            dialog.pick_file()
        } else {
            with_filter(dialog, &extension, &[extension.as_str()]).pick_file()
        };
        selected.map(|path| path.to_string_lossy().into_owned())
    }

    /// Öffnet einen nativen Verzeichnisdialog und liefert den vollen Pfad als String.
    pub fn open_directory_dialog(title: &str) -> Option<String> {
        pick_folder_with_title(title).map(|path| path.to_string_lossy().into_owned())
    }

    /// Öffnet einen Dateidialog ohne Titel und liefert den vollen Pfad.
    pub fn pick_file() -> Option<PathBuf> {
        rfd::FileDialog::new().pick_file()
    }

    /// Öffnet einen Dateidialog mit Titel.
    pub fn pick_file_with_title(title: &str) -> Option<PathBuf> {
        rfd::FileDialog::new().set_title(title).pick_file()
    }

    /// Öffnet einen Dateidialog mit einem Filter aus mehreren Endungen.
    ///
    /// `filter_name` ist die sichtbare Bezeichnung, `extensions` enthält die
    /// Endungen ohne Punkt (z. B. `&["asc", "pgp"]`).
    pub fn pick_file_filtered(
        title: &str,
        filter_name: &str,
        extensions: &[&str],
    ) -> Option<PathBuf> {
        with_filter(
            rfd::FileDialog::new().set_title(title),
            filter_name,
            extensions,
        )
        .pick_file()
    }

    /// Öffnet einen Dialog zur Mehrfachauswahl von Dateien.
    pub fn pick_files() -> Option<Vec<PathBuf>> {
        rfd::FileDialog::new().pick_files()
    }

    /// Öffnet einen Dialog zur Mehrfachauswahl von Dateien mit einem Filter aus mehreren Endungen.
    ///
    /// `filter_name` ist die sichtbare Bezeichnung, `extensions` enthält die
    /// Endungen ohne Punkt (z. B. `&["mp4", "mkv"]`).
    pub fn pick_files_filtered(
        title: &str,
        filter_name: &str,
        extensions: &[&str],
    ) -> Option<Vec<PathBuf>> {
        with_filter(
            rfd::FileDialog::new().set_title(title),
            filter_name,
            extensions,
        )
        .pick_files()
    }

    /// Öffnet einen Verzeichnisdialog ohne Titel.
    pub fn pick_folder() -> Option<PathBuf> {
        rfd::FileDialog::new().pick_folder()
    }

    /// Öffnet einen Verzeichnisdialog mit Titel.
    pub fn pick_folder_with_title(title: &str) -> Option<PathBuf> {
        rfd::FileDialog::new().set_title(title).pick_folder()
    }

    /// Öffnet einen Dialog zur Mehrfachauswahl von Verzeichnissen.
    pub fn pick_folders() -> Option<Vec<PathBuf>> {
        rfd::FileDialog::new().pick_folders()
    }

    /// Öffnet einen Dialog zur Mehrfachauswahl von Verzeichnissen mit Titel.
    pub fn pick_folders_with_title(title: &str) -> Option<Vec<PathBuf>> {
        rfd::FileDialog::new().set_title(title).pick_folders()
    }

    /// Öffnet einen Speichern-Dialog mit vorgeschlagenem Dateinamen.
    ///
    /// Ein leerer `default_name` wird ignoriert. Der Aufrufer muss ein
    /// bereits vorhandenes Ziel selbst prüfen.
    pub fn save_file(default_name: &str) -> Option<PathBuf> {
        let dialog = rfd::FileDialog::new();
        let dialog = if default_name.is_empty() {
            dialog
        } else {
            dialog.set_file_name(default_name)
        };
        dialog.save_file()
    }

    /// Öffnet einen Speichern-Dialog mit Titel, vorgeschlagenem Dateinamen und Filter.
    ///
    /// Ein leerer `default_name` wird ignoriert; ein leerer Filter wird nicht gesetzt.
    pub fn save_file_filtered(
        title: &str,
        default_name: &str,
        filter_name: &str,
        extensions: &[&str],
    ) -> Option<PathBuf> {
        let dialog = rfd::FileDialog::new().set_title(title);
        let dialog = if default_name.is_empty() {
            dialog
        } else {
            dialog.set_file_name(default_name)
        };
        with_filter(dialog, filter_name, extensions).save_file()
    }
}

/// Bestätigungsfunktionen.
pub mod confirmations {
    use super::*;
    use std::hash::Hash;

    /// Bestätigungsdialog für eine möglicherweise nicht umkehrbare Operation.
    ///
    /// Liefert `true` nur in dem Durchlauf, in dem bestätigt wurde. Der Bestätigungsbutton
    /// ist als gefährlich markiert; CPUI setzt den Anfangsfokus auf `"Abbrechen"`.
    pub fn confirm_critical_operation(
        ui: &mut Ui<'_>,
        key: impl Hash + Copy,
        operation: &str,
    ) -> bool {
        let message = format!(
            "Soll {operation} wirklich ausgeführt werden? Diese Aktion kann möglicherweise nicht rückgängig gemacht werden."
        );
        ui.alert_dialog(key, "Kritische Operation")
            .description(message)
            .confirm("OK")
            .cancel("Abbrechen")
            .danger()
            .confirmed()
    }

    /// Normaler Bestätigungsdialog mit `"OK"` und `"Abbrechen"`.
    pub fn confirm_normal_operation(
        ui: &mut Ui<'_>,
        key: impl Hash + Copy,
        operation: &str,
    ) -> bool {
        let message = format!("Möchten Sie {operation} wirklich ausführen?");
        ui.alert_dialog(key, "Bestätigung")
            .description(message)
            .confirm("OK")
            .cancel("Abbrechen")
            .confirmed()
    }
}

/// Fehlermeldungen und Statusdialoge.
pub mod error_display {
    use super::*;
    use std::hash::Hash;

    /// Zeigt einen Fehlerdialog. Standardtitel ist `"Fehler"`.
    pub fn show_error(
        ui: &mut Ui<'_>,
        key: impl Hash + Copy,
        error: &CoreError,
        title: Option<&str>,
    ) -> bool {
        dialogs::show_error_dialog(ui, key, title.unwrap_or("Fehler"), error)
    }

    /// Zeigt einen Warnungsdialog. Standardtitel ist `"Warnung"`.
    pub fn show_warning(
        ui: &mut Ui<'_>,
        key: impl Hash + Copy,
        message: &str,
        title: Option<&str>,
    ) -> bool {
        dialogs::show_warning_dialog(ui, key, title.unwrap_or("Warnung"), message)
    }

    /// Zeigt einen Informationsdialog. Standardtitel ist `"Information"`.
    pub fn show_info(
        ui: &mut Ui<'_>,
        key: impl Hash + Copy,
        message: &str,
        title: Option<&str>,
    ) -> bool {
        dialogs::show_info_dialog(ui, key, title.unwrap_or("Information"), message)
    }

    /// Zeigt einen Erfolgsdialog. Standardtitel ist `"Erfolg"`.
    pub fn show_success(
        ui: &mut Ui<'_>,
        key: impl Hash + Copy,
        message: &str,
        title: Option<&str>,
    ) -> bool {
        dialogs::show_success_dialog(ui, key, title.unwrap_or("Erfolg"), message)
    }
}

/// Statusanzeigen im aktuellen CPUI-Layout.
pub mod status_display {
    use super::*;

    /// Semantischer Statustyp.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum StatusType {
        Info,
        Success,
        Warning,
        Error,
    }

    impl StatusType {
        /// Liefert die CPUI-Farbe (den [`Tone`](cpui::Tone)) für diesen Statustyp.
        pub fn tone(self) -> cpui::Tone {
            match self {
                StatusType::Info => cpui::Tone::Accent,
                StatusType::Success => cpui::Tone::Success,
                StatusType::Warning => cpui::Tone::Warning,
                StatusType::Error => cpui::Tone::Danger,
            }
        }

        /// Liefert die sichtbare Bezeichnung für diesen Statustyp.
        pub fn label(self) -> &'static str {
            match self {
                StatusType::Info => "Information",
                StatusType::Success => "Erfolg",
                StatusType::Warning => "Warnung",
                StatusType::Error => "Fehler",
            }
        }
    }

    /// Zeigt Text und Fortschrittsbalken inline an.
    ///
    /// Der Fortschritt wird auf `0.0..=1.0` begrenzt; `NaN` wird als `0.0` behandelt.
    /// Liefert die Antwort des Fortschrittsbalkens.
    pub fn show_progress_bar(ui: &mut Ui<'_>, progress: f32, text: &str) -> cpui::Response {
        let fraction = progress_display::clamp_progress(progress) as f64;
        let mut bar = None;
        ui.column().w_fill().gap(6).children(|ui| {
            ui.text(text);
            bar = Some(ui.progress(fraction).w_fill().response());
        });
        bar.expect("Fortschrittsbalken wurde angelegt")
    }

    /// Zeigt eine Statusmeldung als ganzbreiten CPUI-Alert mit passendem Ton und Titel.
    /// Liefert die Antwort des Alerts, etwa um [`cpui::Response::closed`] auszuwerten.
    pub fn show_status_text(
        ui: &mut Ui<'_>,
        status: &str,
        status_type: StatusType,
    ) -> cpui::Response {
        ui.alert(status)
            .title(status_type.label())
            .tone(status_type.tone())
            .response()
    }
}

/// Fortschrittsanzeigen.
pub mod progress_display {
    use super::*;
    use std::hash::Hash;

    use cpui::Place;

    /// Begrenzt einen Fortschrittswert auf `0.0..=1.0`; `NaN` wird zu `0.0`.
    pub fn clamp_progress(progress: f32) -> f32 {
        if progress.is_nan() {
            0.0
        } else {
            progress.clamp(0.0, 1.0)
        }
    }

    /// Zeigt einen modalen Fortschrittsdialog `"Bitte warten ..."`.
    ///
    /// Der Dialogzustand wird über `key` geöffnet ([`Ui::open_dialog`]) und verwaltet.
    /// Liefert `true`, solange der Dialog offen ist. CPUI sperrt währenddessen die
    /// übrige Oberfläche über einen modalen Scrim.
    pub fn show_modal_progress(
        ui: &mut Ui<'_>,
        key: impl Hash + Copy,
        progress: f32,
        message: &str,
    ) -> bool {
        let fraction = clamp_progress(progress) as f64;
        ui.dialog(key).title("Bitte warten ...").children(|ui| {
            ui.column().w_fill().items_center().gap(10).children(|ui| {
                ui.progress(fraction).w_fill();
                ui.text(message);
            });
        });
        ui.is_dialog_open(key)
    }

    /// Zeigt eine nicht modale Fortschrittsanzeige unten rechts über der Oberfläche.
    ///
    /// Die Anzeige wird in dem Durchlauf gezeichnet, in dem die Funktion aufgerufen wird,
    /// und blockiert keine Eingaben. Zum Ausblenden den Aufruf unterlassen.
    pub fn show_non_modal_progress(ui: &mut Ui<'_>, progress: f32, message: &str) {
        let fraction = clamp_progress(progress) as f64;
        let theme = ui.theme();
        let (width, height) = ui.window_size();
        let panel_width = 320.0_f32.min((width - 32.0).max(0.0));
        let x = (width - panel_width - 16.0).max(0.0);
        let y = (height - 100.0).max(16.0);
        ui.overlay(Place::At(x, y))
            .w(panel_width)
            .p(14)
            .gap(8)
            .bg_surface()
            .rounded(theme.radius)
            .border(1, theme.border)
            .shadow(12, 4, theme.shadow)
            .children(|ui| {
                ui.text(message);
                ui.progress(fraction).w_fill();
            });
    }
}

/// Wiederverwendbare UI-Komponenten.
pub mod ui_components {
    use super::*;

    /// Primäre Schaltfläche in der Akzentfarbe des CPUI-Themes.
    pub fn primary_button(ui: &mut Ui<'_>, text: &str) -> cpui::Response {
        ui.button(text).primary().response()
    }

    /// Sekundäre Schaltfläche in der Standarddarstellung.
    pub fn secondary_button(ui: &mut Ui<'_>, text: &str) -> cpui::Response {
        ui.button(text).response()
    }

    /// Beschriftetes einzeiliges Textfeld.
    ///
    /// Nutzt das CPUI-Feldlayout; der zurückgegebene [`cpui::Response`] gehört zum
    /// Textfeld und meldet etwa [`cpui::Response::changed`] oder [`cpui::Response::submitted`].
    pub fn text_field(ui: &mut Ui<'_>, label: &str, text: &mut String) -> cpui::Response {
        ui.field(label)
            .children(|ui| ui.text_input(text).w_fill().response())
    }

    /// Beschriftetes Auswahlfeld mit den Optionen `options`.
    ///
    /// `selected` wird vor der Anzeige auf einen gültigen Index begrenzt. Bei leerer
    /// Auswahlliste wird eine deaktivierte Schaltfläche mit `label` angezeigt.
    pub fn combo_box(
        ui: &mut Ui<'_>,
        label: &str,
        options: &[&str],
        selected: &mut usize,
    ) -> cpui::Response {
        if options.is_empty() {
            return ui.button(label).disabled(true).response();
        }
        *selected = (*selected).min(options.len() - 1);
        let choices: Vec<(usize, &str)> = options
            .iter()
            .enumerate()
            .map(|(index, option)| (index, *option))
            .collect();
        ui.field(label)
            .children(|ui| ui.select(selected, &choices).w_fill().response())
    }
}

/// Abstände und Layout.
pub mod layout {
    use super::*;

    /// Liefert die Standardabstände von 8 Pixeln an allen vier Seiten.
    pub fn get_standard_margin() -> Edges {
        Edges::all(8)
    }

    /// Ordnet die Inhalte horizontal zentriert in einer Spalte an.
    pub fn centered_layout<'a>(ui: &mut Ui<'a>, add_contents: impl FnOnce(&mut Ui<'a>)) {
        ui.column().w_fill().items_center().children(add_contents);
    }

    /// Fügt einen vertikalen Abstand mit fester Höhe ein. Negative Werte werden zu `0.0`.
    pub fn vertical_spacer(ui: &mut Ui<'_>, height: f32) {
        let height = height.max(0.0);
        if height > 0.0 {
            ui.container(Style::default().h(height)).children(|_| {});
        }
    }
}

/// Darstellung zusätzlicher Informationen in Dialogen.
pub mod info_display {
    use super::*;
    use std::hash::Hash;

    /// Zeigt einen Informationsdialog mit `content`. Liefert `true`, solange er offen ist.
    ///
    /// Der Dialogzustand wird über `key` geöffnet ([`Ui::open_dialog`]) und mit Escape,
    /// Klick auf den Hintergrund oder [`Ui::close_dialog`] geschlossen.
    pub fn show_info_window(
        ui: &mut Ui<'_>,
        key: impl Hash + Copy,
        title: &str,
        content: &str,
    ) -> bool {
        let _ = ui.dialog(key).title(title).children(|ui| {
            ui.text(content);
        });
        ui.is_dialog_open(key)
    }

    /// Zeigt eigene CPUI-Inhalte in einem Konfigurationsdialog an.
    ///
    /// Der Dialogzustand wird über `key` geöffnet ([`Ui::open_dialog`]). Liefert das
    /// Ergebnis der Inhalts-Closure, wenn der Dialog in diesem Durchlauf dargestellt wird,
    /// sonst `None` (auch während des Einblendens).
    pub fn show_config_window<R>(
        ui: &mut Ui<'_>,
        key: impl Hash + Copy,
        title: &str,
        add_contents: impl FnOnce(&mut Ui<'_>) -> R,
    ) -> Option<R> {
        ui.dialog(key).title(title).children(add_contents)
    }
}

/// Erstellt die Standard-Fenstereinstellungen für ein CPUI-Fenster.
///
/// CPUI erzeugt Fenster nicht pro Frame, sondern über [`cpui::Options`] beim Start
/// oder beim Öffnen mit [`cpui::AppControl::open_window`]. Liefert Optionen mit
/// `title` und den CPUI-Standardwerten (800 × 600, verschieb- und größenänderbar).
pub fn create_default_window(title: impl Into<String>) -> Options {
    Options::new(title)
}

/// Liefert den Standardstil für ein CPUI-Fenster mit hellgrauem Hintergrund
/// (RGB 245, 245, 245).
pub fn get_default_window_style() -> Style {
    Style::default().bg(Color::hex(0xF5F5F5))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cpui::{Sizing, Tone};

    #[test]
    fn status_types_map_to_tones_and_labels() {
        assert_eq!(status_display::StatusType::Info.tone(), Tone::Accent);
        assert_eq!(status_display::StatusType::Success.tone(), Tone::Success);
        assert_eq!(status_display::StatusType::Warning.tone(), Tone::Warning);
        assert_eq!(status_display::StatusType::Error.tone(), Tone::Danger);

        assert_eq!(status_display::StatusType::Info.label(), "Information");
        assert_eq!(status_display::StatusType::Success.label(), "Erfolg");
        assert_eq!(status_display::StatusType::Warning.label(), "Warnung");
        assert_eq!(status_display::StatusType::Error.label(), "Fehler");
    }

    #[test]
    fn progress_is_clamped_and_nan_becomes_zero() {
        assert_eq!(progress_display::clamp_progress(-0.5), 0.0);
        assert_eq!(progress_display::clamp_progress(0.25), 0.25);
        assert_eq!(progress_display::clamp_progress(1.5), 1.0);
        assert_eq!(progress_display::clamp_progress(f32::NAN), 0.0);
        assert_eq!(progress_display::clamp_progress(f32::INFINITY), 1.0);
        assert_eq!(progress_display::clamp_progress(f32::NEG_INFINITY), 0.0);
    }

    #[test]
    fn filter_extensions_are_normalized() {
        use file_select::{normalize_extension, normalize_extensions};

        assert_eq!(normalize_extension("md"), "md");
        assert_eq!(normalize_extension("  *.md  "), "md");
        assert_eq!(normalize_extension(".md"), "md");
        assert_eq!(normalize_extension(""), "");
        assert_eq!(
            normalize_extensions(&["*.txt", ".md", " ", "png"]),
            vec!["txt", "md", "png"]
        );
        assert!(normalize_extensions(&[]).is_empty());
    }

    #[test]
    fn layout_helpers_use_standard_values() {
        let margin = layout::get_standard_margin();
        assert_eq!(margin, Edges::all(8));
        assert_eq!(margin.left, 8.0);
        assert_eq!(margin.right, 8.0);
        assert_eq!(margin.top, 8.0);
        assert_eq!(margin.bottom, 8.0);
    }

    #[test]
    fn default_window_uses_cpui_defaults_and_grey_style() {
        let options = create_default_window("Titel");
        assert_eq!(options.title, "Titel");
        assert_eq!(options.size, (800.0, 600.0));
        assert!(options.resizable);
        assert!(!options.centered);

        let style = get_default_window_style();
        assert_eq!(style.background, Some(Color::hex(0xF5F5F5)));
        assert_eq!(style.width, Sizing::Fit);
        assert_eq!(style.height, Sizing::Fit);
    }
}
