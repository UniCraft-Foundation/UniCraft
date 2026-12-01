//! UniCraft Core Library Definition.

pub mod app;
pub mod assistant;
pub mod home;
pub mod navigation;
pub mod onboarding;
pub mod project_manager;
pub mod settings;
pub mod window_manager;
pub mod workspace;

pub use app::{UniCraftApp, install_unified_icons};
