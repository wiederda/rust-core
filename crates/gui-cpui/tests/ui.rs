//! Oberflächentests mit `cpui-test`: Komponenten werden wie Bedienhilfen
//! gefunden und per Zeiger oder Tastatur bedient.

use cpui::{App, Key, Ui};
use cpui_test::{Harness, Role};
use rust_core_error::CoreError;
use rust_core_gui_cpui::{
    confirmations, dialogs, error_display, info_display, layout, progress_display, status_display,
    ui_components,
};

struct InfoDialogApp {
    shown: bool,
}

impl App for InfoDialogApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui.button("Info öffnen").clicked() {
            ui.open_dialog("info");
        }
        self.shown = dialogs::show_info_dialog(ui, "info", "Information", "Nachricht");
    }
}

#[test]
fn info_dialog_opens_and_closes_with_ok() {
    let mut harness = Harness::new(InfoDialogApp { shown: false });
    harness.frame();
    assert!(harness.find(Role::Dialog, "Information").is_none());
    assert!(!harness.app.shown);

    harness.click(Role::Button, "Info öffnen");
    assert!(harness.find(Role::Dialog, "Information").is_some());
    assert!(harness.app.shown);
    assert_eq!(
        harness.only(Role::Alert).node.value(),
        Some("Nachricht"),
        "der Hinweistext steht im Alert"
    );

    harness.click(Role::Button, "OK");
    harness.frame();
    assert!(harness.find(Role::Dialog, "Information").is_none());
    assert!(!harness.app.shown);
}

#[test]
fn dialog_can_be_dismissed_with_escape() {
    let mut harness = Harness::new(InfoDialogApp { shown: false });
    harness.click(Role::Button, "Info öffnen");
    assert!(harness.app.shown);

    harness.key(Key::Escape);
    harness.frame();
    assert!(harness.find(Role::Dialog, "Information").is_none());
    assert!(!harness.app.shown);
}

struct ConfirmationApp {
    normal_confirmed: u32,
    critical_confirmed: u32,
}

impl App for ConfirmationApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui.button("Normal").clicked() {
            ui.open_dialog("normal");
        }
        if ui.button("Kritisch").clicked() {
            ui.open_dialog("critical");
        }
        if confirmations::confirm_normal_operation(ui, "normal", "Datei löschen") {
            self.normal_confirmed += 1;
        }
        if confirmations::confirm_critical_operation(ui, "critical", "Datenträger formatieren") {
            self.critical_confirmed += 1;
        }
        dialogs::show_confirmation_dialog(ui, "plain", "Direkt", "Fortfahren?");
    }
}

#[test]
fn normal_confirmation_reports_confirm_once() {
    let mut harness = Harness::new(ConfirmationApp {
        normal_confirmed: 0,
        critical_confirmed: 0,
    });
    harness.click(Role::Button, "Normal");
    assert!(harness.find(Role::Dialog, "Bestätigung").is_some());
    assert_eq!(harness.app.normal_confirmed, 0);

    harness.click(Role::Button, "OK");
    assert_eq!(harness.app.normal_confirmed, 1);
    assert!(harness.find(Role::Dialog, "Bestätigung").is_none());
    harness.frame();
    assert_eq!(harness.app.normal_confirmed, 1);
}

#[test]
fn cancel_closes_confirmation_without_confirming() {
    let mut harness = Harness::new(ConfirmationApp {
        normal_confirmed: 0,
        critical_confirmed: 0,
    });
    harness.click(Role::Button, "Normal");

    harness.click(Role::Button, "Abbrechen");
    assert_eq!(harness.app.normal_confirmed, 0);
    assert!(harness.find(Role::Dialog, "Bestätigung").is_none());
    harness.frame();
    assert_eq!(harness.app.normal_confirmed, 0);
}

#[test]
fn critical_confirmation_starts_focus_on_cancel() {
    let mut harness = Harness::new(ConfirmationApp {
        normal_confirmed: 0,
        critical_confirmed: 0,
    });
    harness.click(Role::Button, "Kritisch");
    harness.frame();
    assert!(harness.find(Role::Dialog, "Kritische Operation").is_some());
    assert_eq!(
        harness
            .focused()
            .and_then(|element| element.name().map(str::to_owned)),
        Some("Abbrechen".to_owned())
    );

    harness.click(Role::Button, "OK");
    assert_eq!(harness.app.critical_confirmed, 1);
    assert!(harness.find(Role::Dialog, "Kritische Operation").is_none());
}
struct MessageApp;

impl App for MessageApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui.button("Fehler").clicked() {
            ui.open_dialog("error");
        }
        if ui.button("Warnung").clicked() {
            ui.open_dialog("warning");
        }
        if ui.button("Erfolg").clicked() {
            ui.open_dialog("success");
        }
        if ui.button("Info").clicked() {
            ui.open_dialog("info");
        }
        let error = CoreError::General("Testfehler".to_owned());
        error_display::show_error(ui, "error", &error, None);
        error_display::show_warning(ui, "warning", "Vorsicht", None);
        error_display::show_success(ui, "success", "Fertig", Some("Abgeschlossen"));
        error_display::show_info(ui, "info", "Hinweis", None);
    }
}

#[test]
fn message_dialogs_use_default_titles_and_texts() {
    let mut harness = Harness::new(MessageApp);
    harness.frame();

    harness.click(Role::Button, "Fehler");
    assert!(harness.find(Role::Dialog, "Fehler").is_some());
    assert_eq!(
        harness.only(Role::Alert).node.value(),
        Some("Fehler: Allgemeiner Fehler: Testfehler")
    );
    harness.click(Role::Button, "OK");
    harness.frame();

    harness.click(Role::Button, "Warnung");
    assert!(harness.find(Role::Dialog, "Warnung").is_some());
    assert_eq!(
        harness.only(Role::Alert).node.value(),
        Some("Warnung: Vorsicht")
    );
    harness.click(Role::Button, "OK");
    harness.frame();

    harness.click(Role::Button, "Erfolg");
    assert!(harness.find(Role::Dialog, "Abgeschlossen").is_some());
    assert_eq!(harness.only(Role::Alert).node.value(), Some("Fertig"));
    harness.click(Role::Button, "OK");
    harness.frame();

    harness.click(Role::Button, "Info");
    assert!(harness.find(Role::Dialog, "Information").is_some());
    assert_eq!(harness.only(Role::Alert).node.value(), Some("Hinweis"));
}

struct StatusApp {
    progress: f32,
    clicks: u32,
}

impl App for StatusApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        status_display::show_status_text(ui, "Gespeichert", status_display::StatusType::Success);
        status_display::show_progress_bar(ui, self.progress, "Wird geladen");
        if ui.button("Weiter").clicked() {
            self.clicks += 1;
        }
    }
}

#[test]
fn status_and_progress_components_are_accessible() {
    let mut harness = Harness::new(StatusApp {
        progress: 0.4,
        clicks: 0,
    });
    harness.frame();

    let alert = harness.get(Role::Alert, "Erfolg");
    assert_eq!(alert.node.value(), Some("Gespeichert"));
    let progress = harness.only(Role::ProgressIndicator);
    let value = progress.node.numeric_value().expect("Fortschrittswert");
    assert!((value - 0.4).abs() < 1e-6, "Fortschritt war {value}");

    harness.click(Role::Button, "Weiter");
    assert_eq!(harness.app.clicks, 1);
}

struct ProgressDialogApp {
    clicks: u32,
}

impl App for ProgressDialogApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui.button("Start").clicked() {
            ui.open_dialog("progress");
        }
        progress_display::show_modal_progress(ui, "progress", 0.25, "Läuft");
        progress_display::show_non_modal_progress(ui, 0.75, "Hintergrund");
        if ui.button("Zähler").clicked() {
            self.clicks += 1;
        }
    }
}

#[test]
fn modal_and_non_modal_progress_are_shown() {
    let mut harness = Harness::new(ProgressDialogApp { clicks: 0 });
    harness.frame();
    assert!(harness.find(Role::Dialog, "Bitte warten ...").is_none());
    assert_eq!(
        harness.all(Role::ProgressIndicator).len(),
        1,
        "nur die nicht-modale Anzeige ist sichtbar"
    );

    harness.click(Role::Button, "Start");
    assert!(harness.find(Role::Dialog, "Bitte warten ...").is_some());
    assert!(harness.find(Role::Label, "Läuft").is_some());
    assert!(harness.find(Role::Label, "Hintergrund").is_some());
    assert_eq!(harness.all(Role::ProgressIndicator).len(), 2);
}

#[test]
fn non_modal_progress_does_not_block_other_components() {
    let mut harness = Harness::new(ProgressDialogApp { clicks: 0 });
    harness.frame();
    harness.click(Role::Button, "Zähler");
    assert_eq!(harness.app.clicks, 1);
}

struct ComponentsApp {
    text: String,
    selected: usize,
    primary_clicks: u32,
    secondary_clicks: u32,
}

impl App for ComponentsApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui_components::primary_button(ui, "Speichern").clicked() {
            self.primary_clicks += 1;
        }
        if ui_components::secondary_button(ui, "Abbrechen").clicked() {
            self.secondary_clicks += 1;
        }
        ui_components::text_field(ui, "Name", &mut self.text);
        ui_components::combo_box(ui, "Auswahl", &["Eins", "Zwei", "Drei"], &mut self.selected);
        ui_components::combo_box(ui, "Leer", &[], &mut self.selected);
    }
}

#[test]
fn reusable_components_react_to_pointer_and_keyboard() {
    let mut harness = Harness::new(ComponentsApp {
        text: String::new(),
        selected: 0,
        primary_clicks: 0,
        secondary_clicks: 0,
    });
    harness.frame();

    harness.click(Role::Button, "Speichern");
    harness.click(Role::Button, "Abbrechen");
    assert_eq!(harness.app.primary_clicks, 1);
    assert_eq!(harness.app.secondary_clicks, 1);

    let input = harness.only(Role::TextInput).center();
    harness.click_at(input);
    harness.type_text("Hallo");
    assert_eq!(harness.app.text, "Hallo");

    let combo = harness.all(Role::ComboBox)[0].center();
    harness.click_at(combo);
    harness.click(Role::ListBoxOption, "Drei");
    assert_eq!(harness.app.selected, 2);
}

struct ClampedComboApp {
    selected: usize,
}

impl App for ClampedComboApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui_components::combo_box(ui, "Auswahl", &["Eins", "Zwei"], &mut self.selected);
    }
}

#[test]
fn combo_box_clamps_selection_to_valid_range() {
    let mut harness = Harness::new(ClampedComboApp { selected: 99 });
    harness.frame();
    assert_eq!(harness.app.selected, 1);
}

struct InfoWindowApp {
    config_open: bool,
    value: u32,
}

impl App for InfoWindowApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if ui.button("Info").clicked() {
            ui.open_dialog("info-window");
        }
        if ui.button("Konfiguration").clicked() {
            ui.open_dialog("config");
        }
        info_display::show_info_window(ui, "info-window", "Über", "Version 1.0");
        info_display::show_config_window(ui, "config", "Einstellungen", |ui| {
            if ui.button("Erhöhen").clicked() {
                self.value += 1;
            }
            if ui.button("Schließen").clicked() {
                ui.close_dialog("config");
            }
        });
        self.config_open = ui.is_dialog_open("config");
    }
}

#[test]
fn info_and_config_windows_use_dialog_state() {
    let mut harness = Harness::new(InfoWindowApp {
        config_open: false,
        value: 0,
    });
    harness.frame();

    harness.click(Role::Button, "Info");
    assert!(harness.find(Role::Dialog, "Über").is_some());
    assert!(harness.find(Role::Label, "Version 1.0").is_some());
    harness.key(Key::Escape);
    harness.frame();
    assert!(harness.find(Role::Dialog, "Über").is_none());

    harness.click(Role::Button, "Konfiguration");
    assert!(harness.find(Role::Dialog, "Einstellungen").is_some());
    assert!(harness.app.config_open);
    harness.click(Role::Button, "Erhöhen");
    assert_eq!(harness.app.value, 1);
    harness.click(Role::Button, "Schließen");
    harness.frame();
    assert!(harness.find(Role::Dialog, "Einstellungen").is_none());
    assert!(!harness.app.config_open);
}

struct LayoutApp;

impl App for LayoutApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        layout::centered_layout(ui, |ui| {
            ui.text("Zentriert");
            layout::vertical_spacer(ui, 24.0);
            layout::vertical_spacer(ui, -8.0);
            ui.text("Danach");
        });
    }
}

#[test]
fn layout_helpers_place_content() {
    let mut harness = Harness::new(LayoutApp);
    harness.frame();
    assert!(harness.find(Role::Label, "Zentriert").is_some());
    assert!(harness.find(Role::Label, "Danach").is_some());
}
