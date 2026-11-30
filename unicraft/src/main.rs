//! UniCraft Primary Executable Entry Point.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_arch = "wasm32"))]
use eframe::NativeOptions;
#[cfg(not(target_arch = "wasm32"))]
use unicraft::{UniCraftApp, install_unified_icons};

#[cfg(not(target_arch = "wasm32"))]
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

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    log::info!("Starting UniCraft Unified Engineering Suite...");

    install_unified_icons();

    eframe::run_native(
        "UniCraft",
        native_options(),
        Box::new(|cc| Ok(Box::new(UniCraftApp::new(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {}
