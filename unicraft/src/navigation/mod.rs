//! Unified top-right application switcher for UniCraft.

use egui::Ui;
use unicraft_shared::{UniCraftConfig, WorkspaceType, render_module_switcher};

pub struct TopRightSwitcher {
    pub hovered_workspace: Option<WorkspaceType>,
}

impl TopRightSwitcher {
    pub fn new() -> Self {
        Self {
            hovered_workspace: None,
        }
    }

    pub fn ui(
        &mut self,
        ui: &mut Ui,
        active_ws: WorkspaceType,
        _config: &UniCraftConfig,
    ) -> Option<WorkspaceType> {
        render_module_switcher(ui, active_ws)
    }
}
