//! Optionale egui-Hilfsfunktionen. Dieses Crate ist nicht erforderlich für CLI-Anwendungen.

use egui::{self, Color32, Context, Frame, Response, RichText};
use rust_core_error::CoreError;

/// Einfache Dialoge.
pub mod dialogs {
    use super::*;

    pub fn show_info_dialog(ctx: &Context, title: &str, message: &str) {
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(message);
                ui.separator();
                ui.label("Schließen Sie dieses Fenster über das Fenstersymbol.");
            });
    }

    /// Liefert `true` ausschließlich in dem Frame zurück, in dem OK angeklickt wird.
    pub fn show_confirmation_dialog(ctx: &Context, title: &str, message: &str) -> bool {
        let mut confirmed = false;
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(message);
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() {
                        confirmed = true;
                    }
                });
            });
        confirmed
    }

    pub fn show_error_dialog(ctx: &Context, title: &str, error: &CoreError) {
        show_info_dialog(ctx, title, &format!("Fehler: {error}"));
    }

    pub fn show_warning_dialog(ctx: &Context, title: &str, message: &str) {
        show_info_dialog(ctx, title, &format!("Warnung: {message}"));
    }
}

/// Native Datei- und Verzeichnisauswahl.
pub mod file_select {
    use super::*;
    use std::path::PathBuf;

    /// Öffnet einen nativen Dateidialog. `filter` ist eine Dateiendung ohne Punkt.
    pub fn open_file_dialog(_ctx: &Context, title: &str, filter: &str) -> Option<String> {
        let extension = filter
            .trim()
            .trim_start_matches("*.")
            .trim_start_matches('.');
        let selected = if extension.is_empty() {
            pick_file_with_title(title)
        } else {
            pick_file_filtered(title, extension, &[extension])
        };
        selected.map(|path| path.to_string_lossy().into_owned())
    }

    pub fn open_directory_dialog(_ctx: &Context, title: &str) -> Option<String> {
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
        rfd::FileDialog::new()
            .set_title(title)
            .add_filter(filter_name, extensions)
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
        rfd::FileDialog::new()
            .set_title(title)
            .add_filter(filter_name, extensions)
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
}

/// Bestätigungsfunktionen.
pub mod confirmations {
    use super::*;

    pub fn confirm_critical_operation(ctx: &Context, operation: &str) -> bool {
        dialogs::show_confirmation_dialog(
            ctx,
            "Kritische Operation",
            &format!(
                "Soll {operation} wirklich ausgeführt werden? Diese Aktion kann möglicherweise nicht rückgängig gemacht werden."
            ),
        )
    }

    pub fn confirm_normal_operation(ctx: &Context, operation: &str) -> bool {
        dialogs::show_confirmation_dialog(
            ctx,
            "Bestätigung",
            &format!("Möchten Sie {operation} wirklich ausführen?"),
        )
    }
}

/// Fehlermeldungen.
pub mod error_display {
    use super::*;

    pub fn show_error(ctx: &Context, error: &CoreError, title: Option<&str>) {
        dialogs::show_error_dialog(ctx, title.unwrap_or("Fehler"), error);
    }

    pub fn show_warning(ctx: &Context, message: &str, title: Option<&str>) {
        dialogs::show_warning_dialog(ctx, title.unwrap_or("Warnung"), message);
    }
}

/// Statusanzeigen.
pub mod status_display {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum StatusType {
        Info,
        Success,
        Warning,
        Error,
    }

    pub fn show_progress_bar(ctx: &Context, progress: f32, text: &str) {
        egui::Window::new("Fortschritt")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.add(egui::ProgressBar::new(progress.clamp(0.0, 1.0)).text(text));
            });
    }

    pub fn show_status_text(ctx: &Context, status: &str, status_type: StatusType) {
        let color = match status_type {
            StatusType::Info => Color32::from_rgb(50, 110, 190),
            StatusType::Success => Color32::from_rgb(30, 145, 75),
            StatusType::Warning => Color32::from_rgb(190, 130, 20),
            StatusType::Error => Color32::from_rgb(190, 45, 45),
        };
        egui::Window::new("Status")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(RichText::new(status).color(color));
            });
    }
}

/// Fortschrittsfenster.
pub mod progress_display {
    use super::*;

    pub fn show_modal_progress(ctx: &Context, progress: f32, message: &str) {
        egui::Window::new("Bitte warten ...")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add(egui::ProgressBar::new(progress.clamp(0.0, 1.0)).text(message));
                });
            });
    }

    pub fn show_non_modal_progress(ctx: &Context, progress: f32, message: &str) {
        egui::Window::new("Fortschritt")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.add(egui::ProgressBar::new(progress.clamp(0.0, 1.0)).text(message));
            });
    }
}

/// Wiederverwendbare UI-Komponenten.
pub mod ui_components {
    use super::*;

    pub fn primary_button(ui: &mut egui::Ui, text: &str) -> Response {
        ui.add(egui::Button::new(text).fill(Color32::from_rgb(0, 120, 215)))
    }

    pub fn secondary_button(ui: &mut egui::Ui, text: &str) -> Response {
        ui.add(egui::Button::new(text))
    }

    pub fn text_field(ui: &mut egui::Ui, label: &str, text: &mut String) -> Response {
        ui.horizontal(|ui| {
            ui.label(label);
            ui.text_edit_singleline(text)
        })
        .response
    }

    pub fn combo_box(
        ui: &mut egui::Ui,
        label: &str,
        options: &[&str],
        selected: &mut usize,
    ) -> Response {
        if options.is_empty() {
            return ui.add_enabled(false, egui::Button::new(label));
        }
        *selected = (*selected).min(options.len() - 1);
        ui.horizontal(|ui| {
            ui.label(label);
            egui::ComboBox::from_id_salt(label)
                .selected_text(options[*selected])
                .show_ui(ui, |ui| {
                    for (index, option) in options.iter().enumerate() {
                        ui.selectable_value(selected, index, *option);
                    }
                });
        })
        .response
    }
}

/// Abstände und Layout.
pub mod layout {
    use super::*;

    pub fn get_standard_margin() -> egui::Margin {
        egui::Margin::same(8)
    }

    pub fn centered_layout(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
        ui.with_layout(egui::Layout::top_down(egui::Align::Center), add_contents);
    }

    pub fn vertical_spacer(ui: &mut egui::Ui, height: f32) {
        ui.add_space(height.max(0.0));
    }
}

/// Darstellung zusätzlicher Informationen.
pub mod info_display {
    use super::*;

    pub fn show_info_window(ctx: &Context, title: &str, content: &str) {
        egui::Window::new(title)
            .collapsible(true)
            .resizable(true)
            .show(ctx, |ui| {
                ui.label(content);
            });
    }

    /// Zeigt eigene egui-Inhalte in einem Konfigurationsfenster an.
    /// Der Inhalt wird als Closure übergeben, da egui-Widgets beim Hinzufügen konsumiert werden.
    pub fn show_config_window(
        ctx: &Context,
        title: &str,
        add_contents: impl FnOnce(&mut egui::Ui),
    ) {
        egui::Window::new(title)
            .collapsible(true)
            .resizable(true)
            .show(ctx, |ui| {
                add_contents(ui);
            });
    }
}

/// Erstellt ein Fenster mit genau einem egui-Widget.
pub fn create_default_window(ctx: &Context, title: &str, content: impl egui::Widget) {
    egui::Window::new(title)
        .collapsible(true)
        .resizable(true)
        .show(ctx, |ui| {
            ui.add(content);
        });
}

pub fn get_default_window_style() -> Frame {
    Frame::default().fill(Color32::from_rgb(245, 245, 245))
}
