//! UniCraft Primary Executable Entry Point.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assistant;
mod navigation;
mod onboarding;
mod project_manager;
mod settings;
mod window_manager;
mod workspace;

use app::UniCraftApp;
use eframe::NativeOptions;

fn native_options() -> NativeOptions {
    let viewport = egui::ViewportBuilder::default()
        .with_title("UniCraft — Unified Engineering Suite")
        .with_inner_size([1400.0, 900.0])
        .with_min_inner_size([960.0, 600.0]);

    NativeOptions {
        viewport,
        ..Default::default()
    }
}

fn main() -> eframe::Result {
    log::info!("Starting UniCraft Unified Engineering Suite...");

    app::install_unified_icons();

    eframe::run_native(
        "UniCraft",
        native_options(),
        Box::new(|cc| Ok(Box::new(UniCraftApp::new(cc)))),
    )
}
