//! Componentes de UI reutilizables

use egui::{Color32, RichText, Ui};
use egui_notify::Toasts;

use crate::lang::Language;

/// Combo box para selección de idioma
pub fn language_combo_box(ui: &mut Ui, label: &str, current: &mut Language, id_salt: &str) {
    ui.label(label);
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(format!("{} {}", current.flag(), current.name()))
        .width(180.0)
        .show_ui(ui, |ui| {
            for lang in Language::common() {
                ui.selectable_value(current, lang, format!("{} {}", lang.flag(), lang.name()));
            }
        });
}

/// Panel de idiomas (selector fuente/destino con intercambio)
pub fn language_selector_panel(ui: &mut Ui, source: &mut Language, target: &mut Language, on_swap: impl FnOnce()) {
    ui.horizontal(|ui| {
        language_combo_box(ui, "De:", source, "source_lang");
        if ui.button(RichText::new("⇄").size(20.0)).on_hover_text("Intercambiar idiomas").clicked() {
            on_swap();
        }
        language_combo_box(ui, "A:", target, "target_lang");
    });
}

/// Indicador de estado con punto de color
pub fn status_indicator(ui: &mut Ui, label: &str, status: StatusKind) {
    let (color, symbol) = match status {
        StatusKind::Ready => (Color32::GREEN, "●"),
        StatusKind::Loading => (Color32::YELLOW, "◐"),
        StatusKind::Error => (Color32::RED, "●"),
        StatusKind::Warning => (Color32::ORANGE, "●"),
    };

    ui.horizontal(|ui| {
        ui.label(RichText::new(symbol).size(12.0).color(color));
        ui.label(RichText::new(label).size(12.0));
    });
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Ready,
    Loading,
    Error,
    Warning,
}

/// Toast personalizado para &mut Toasts
pub fn show_toast(toasts: &mut Toasts, message: &str, kind: ToastKind) {
    match kind {
        ToastKind::Success => { toasts.success(message); }
        ToastKind::Error => { toasts.error(message); }
        ToastKind::Warning => { toasts.warning(message); }
        ToastKind::Info => { toasts.info(message); }
    }
}

/// Toast personalizado para Mutex<Toasts>
pub fn show_toast_mutex(toasts: &parking_lot::Mutex<egui_notify::Toasts>, message: &str, kind: ToastKind) {
    let mut toasts_guard = toasts.lock();
    match kind {
        ToastKind::Success => { toasts_guard.success(message); }
        ToastKind::Error => { toasts_guard.error(message); }
        ToastKind::Warning => { toasts_guard.warning(message); }
        ToastKind::Info => { toasts_guard.info(message); }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Warning,
    Info,
}

/// Barra de progreso con texto
pub fn progress_bar_with_text(ui: &mut Ui, progress: f32, text: &str) {
    ui.horizontal(|ui| {
        ui.add(egui::ProgressBar::new(progress).desired_width(200.0).show_percentage());
        ui.label(RichText::new(text).size(12.0).color(ui.style().visuals.weak_text_color()));
    });
}

/// Spinner de carga
pub fn loading_spinner(ui: &mut Ui, size: f32) {
    ui.add(egui::Spinner::new().size(size));
}

/// Separador con texto
pub fn separator_with_text(ui: &mut Ui, text: &str) {
    ui.horizontal(|ui| {
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(8.0);
        ui.label(RichText::new(text).size(11.0).color(ui.style().visuals.weak_text_color()));
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(8.0);
    });
}