//! Traductor Rust - Punto de entrada principal

mod app;
mod generated;
mod translation;
mod ocr;
mod lang;
mod settings;
mod ui;
mod utils;

use tracing_subscriber::{fmt, EnvFilter};

fn main() {
    // Inicializar logging
    init_logging();

    // Configurar panic hook
    std::panic::set_hook(Box::new(|panic_info| {
        tracing::error!("Panic: {}", panic_info);
        if let Some(location) = panic_info.location() {
            tracing::error!("En {}:{}", location.file(), location.line());
        }
    }));

    // Ejecutar aplicación nativa con eframe
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1200.0, 800.0])
        .with_min_inner_size([800.0, 600.0])
        .with_title("Traductor Rust - Offline Translator with OCR");
    
    if let Some(icon) = load_icon() {
        viewport = viewport.with_icon(icon);
    }
    
    let native_options = eframe::NativeOptions {
        viewport,
        centered: true,
        renderer: eframe::Renderer::Wgpu,
        multisampling: 4,
        depth_buffer: 0,
        stencil_buffer: 0,
        hardware_acceleration: eframe::HardwareAcceleration::Preferred,
        persist_window: true,
        ..Default::default()
    };

    if let Err(e) = eframe::run_native(
        "Traductor Rust",
        native_options,
        Box::new(|cc| Ok(Box::new(app::TraductorApp::new(cc)))),
    ) {
        tracing::error!("Error ejecutando aplicación: {}", e);
        std::process::exit(1);
    }
}

fn init_logging() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,traductor_rust=debug,eframe=warn,egui=warn"));

    fmt()
        .with_env_filter(filter)
        .with_target(false)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true)
        .with_ansi(cfg!(not(target_os = "windows")))
        .init();

    tracing::info!("=== Iniciando Traductor Rust v{} ===", env!("CARGO_PKG_VERSION"));
    tracing::info!("OS: {}, Arch: {}", std::env::consts::OS, std::env::consts::ARCH);
}

fn load_icon() -> Option<std::sync::Arc<egui::IconData>> {
    let icon_path = std::path::Path::new("assets/icons/app.png");
    if icon_path.exists() {
        if let Ok(img) = image::open(icon_path) {
            let rgba = img.to_rgba8();
            let (width, height) = rgba.dimensions();
            return Some(std::sync::Arc::new(egui::IconData {
                rgba: rgba.into_raw(),
                width,
                height,
            }));
        }
    }
    None
}