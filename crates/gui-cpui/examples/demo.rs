//! Beispielanwendung für `rust-core-gui-cpui`.
//!
//! Start mit `cargo run -p rust-core-gui-cpui --example demo`. Die Anwendung zeigt
//! Dialoge, Bestätigungen, Status- und Fortschrittsanzeigen, wiederverwendbare
//! Komponenten, Layout-Helfer, Einstellungen sowie die nativen Dateidialoge.

use cpui::{App, Ui};
use rust_core_error::CoreError;
use rust_core_gui_cpui::{
    confirmations, create_default_window, dialogs, error_display, file_select, info_display,
    layout, progress_display, status_display, ui_components,
};

struct Demo {
    name: String,
    choice: usize,
    progress: f32,
    clicks: u32,
    last_action: String,
    last_file: Option<String>,
    status_message: String,
    status_kind: Option<status_display::StatusType>,
    modal_running: bool,
    non_modal_visible: bool,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            name: String::new(),
            choice: 0,
            progress: 0.35,
            clicks: 0,
            last_action: "Noch keine Aktion ausgeführt.".to_owned(),
            last_file: None,
            status_message: "Bereit.".to_owned(),
            status_kind: None,
            modal_running: false,
            non_modal_visible: false,
        }
    }
}

impl Demo {
    fn report(&mut self, action: &str) {
        self.last_action = action.to_owned();
    }
}

impl App for Demo {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let margin = layout::get_standard_margin();
        ui.column().w_fill().p(margin.left).gap(12).children(|ui| {
            ui.heading("rust-core-gui-cpui Demo");
            ui.text("CPUI-Alternative zu rust-core-gui mit Zustands- und Ereignismodell.")
                .muted();

            ui.labeled_separator("Dialoge und Bestätigungen");
            ui.row().gap(8).children(|ui| {
                if ui.button("Info-Dialog").clicked() {
                    ui.open_dialog("info");
                }
                if ui.button("Bestätigung").clicked() {
                    ui.open_dialog("confirm");
                }
                if ui.button("Kritische Bestätigung").danger().clicked() {
                    ui.open_dialog("critical");
                }
            });
            ui.row().gap(8).children(|ui| {
                if ui.button("Fehlerdialog").clicked() {
                    ui.open_dialog("error");
                }
                if ui.button("Warnung").clicked() {
                    ui.open_dialog("warning");
                }
                if ui.button("Erfolg").clicked() {
                    ui.open_dialog("success");
                }
            });

            ui.labeled_separator("Status und Fortschritt");
            ui.row().gap(8).children(|ui| {
                if ui.button("Fortschritt erhöhen").clicked() {
                    self.progress = (self.progress + 0.1).min(1.0);
                }
                if ui.button("Zurücksetzen").clicked() {
                    self.progress = 0.0;
                }
                if ui.button("Modal starten (Esc schließt)").clicked() {
                    self.modal_running = true;
                    ui.open_dialog("modal-progress");
                }
                if ui.button("Nicht-modal umschalten").clicked() {
                    self.non_modal_visible = !self.non_modal_visible;
                }
            });
            status_display::show_progress_bar(ui, self.progress, "Fortschritt der Demo");
            let kind = self.status_kind.unwrap_or(status_display::StatusType::Info);
            status_display::show_status_text(ui, &self.status_message, kind);

            ui.labeled_separator("Wiederverwendbare Komponenten");
            ui.row().gap(8).children(|ui| {
                if ui_components::primary_button(ui, "Speichern").clicked() {
                    self.clicks += 1;
                    self.report("Primäre Schaltfläche geklickt.");
                }
                if ui_components::secondary_button(ui, "Abbrechen").clicked() {
                    self.report("Sekundäre Schaltfläche geklickt.");
                }
                ui.text(format!("Klicks: {}", self.clicks));
            });
            ui_components::text_field(ui, "Name", &mut self.name);
            ui_components::combo_box(ui, "Auswahl", &["Eins", "Zwei", "Drei"], &mut self.choice);

            ui.labeled_separator("Native Dateidialoge (blockierend über rfd)");
            ui.row().gap(8).children(|ui| {
                if ui.button("Datei öffnen").clicked() {
                    let selected = file_select::pick_file_filtered(
                        "Datei öffnen",
                        "Textdateien",
                        &["txt", "md"],
                    );
                    if let Some(path) = selected {
                        self.last_file = Some(path.display().to_string());
                        self.report("Datei ausgewählt.");
                    }
                }
                if ui.button("Mehrere Dateien").clicked()
                    && let Some(paths) = file_select::pick_files_filtered(
                        "Dateien öffnen",
                        "Textdateien",
                        &["txt", "md"],
                    )
                {
                    let joined = paths
                        .iter()
                        .map(|path| path.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ");
                    self.last_file = Some(joined);
                    self.report("Mehrere Dateien ausgewählt.");
                }
                if ui.button("Ordner wählen").clicked()
                    && let Some(path) = file_select::pick_folder_with_title("Ordner wählen")
                {
                    self.last_file = Some(path.display().to_string());
                    self.report("Ordner ausgewählt.");
                }
                if ui.button("Mehrere Ordner").clicked()
                    && let Some(paths) = file_select::pick_folders_with_title("Ordner wählen")
                {
                    let joined = paths
                        .iter()
                        .map(|path| path.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ");
                    self.last_file = Some(joined);
                    self.report("Mehrere Ordner ausgewählt.");
                }
                if ui.button("Speichern unter").clicked() {
                    let selected = file_select::save_file_filtered(
                        "Speichern unter",
                        "demo.txt",
                        "Textdateien",
                        &["txt"],
                    );
                    if let Some(path) = selected {
                        self.last_file = Some(path.display().to_string());
                        self.report("Ziel für Speichern ausgewählt.");
                    }
                }
            });
            if let Some(path) = &self.last_file {
                ui.text(format!("Auswahl: {path}"));
            }

            ui.labeled_separator("Fenster und Einstellungen");
            ui.row().gap(8).children(|ui| {
                if ui.button("Einstellungen").clicked() {
                    ui.open_dialog("settings");
                }
                if ui.button("Über diese Demo").clicked() {
                    ui.open_dialog("about");
                }
                if ui.button("Erfolg melden").clicked() {
                    self.status_message = "Aktion erfolgreich abgeschlossen.".to_owned();
                    self.status_kind = Some(status_display::StatusType::Success);
                }
                if ui.button("Warnung melden").clicked() {
                    self.status_message = "Bitte Eingaben prüfen.".to_owned();
                    self.status_kind = Some(status_display::StatusType::Warning);
                }
                if ui.button("Fehler melden").clicked() {
                    self.status_message = "Aktion fehlgeschlagen.".to_owned();
                    self.status_kind = Some(status_display::StatusType::Error);
                }
            });

            ui.text(format!("Letzte Aktion: {}", self.last_action));
        });

        dialogs::show_info_dialog(
            ui,
            "info",
            "Information",
            "Dies ist ein CPUI-Informationsdialog mit einem OK-Button.",
        );
        if dialogs::show_confirmation_dialog(
            ui,
            "confirm",
            "Bestätigung",
            "Möchten Sie die Demo-Aktion wirklich ausführen?",
        ) {
            self.report("Bestätigung angenommen.");
        }
        if confirmations::confirm_critical_operation(ui, "critical", "alle Demo-Daten löschen") {
            self.report("Kritische Operation bestätigt.");
        }
        let _ = error_display::show_error(
            ui,
            "error",
            &CoreError::General("Beispielfehler".to_owned()),
            Some("Beispielfehler"),
        );
        let _ = error_display::show_warning(ui, "warning", "Dies ist eine Beispielwarnung.", None);
        let _ = error_display::show_success(
            ui,
            "success",
            "Die Aktion wurde erfolgreich abgeschlossen.",
            None,
        );

        info_display::show_config_window(ui, "settings", "Einstellungen", |ui| {
            layout::centered_layout(ui, |ui| {
                ui.text(format!(
                    "Hallo, {}.",
                    if self.name.is_empty() {
                        "Welt"
                    } else {
                        self.name.as_str()
                    }
                ));
            });
            layout::vertical_spacer(ui, 8.0);
            ui_components::combo_box(ui, "Auswahl", &["Eins", "Zwei", "Drei"], &mut self.choice);
            ui.row().gap(8).children(|ui| {
                if ui.button("Übernehmen").primary().clicked() {
                    self.report("Einstellungen übernommen.");
                    ui.close_dialog("settings");
                }
                if ui.button("Abbrechen").clicked() {
                    ui.close_dialog("settings");
                }
            });
        });
        info_display::show_info_window(
            ui,
            "about",
            "Über diese Demo",
            "rust-core-gui-cpui – gleichwertige CPUI-Alternative zu rust-core-gui.",
        );

        if self.modal_running
            && !progress_display::show_modal_progress(
                ui,
                "modal-progress",
                self.progress,
                "Demo-Verarbeitung läuft. Escape oder Klick auf den Hintergrund schließt.",
            )
        {
            self.modal_running = false;
        }
        if self.non_modal_visible {
            progress_display::show_non_modal_progress(ui, self.progress, "Hintergrundarbeit läuft");
        }
    }
}

fn main() -> Result<(), cpui::Error> {
    cpui::run(
        create_default_window("rust-core-gui-cpui Demo"),
        Demo::default(),
    )
}
