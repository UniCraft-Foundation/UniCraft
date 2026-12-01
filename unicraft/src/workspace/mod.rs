#![allow(dead_code)]

//! Workspace lifecycle manager for MCAD, ECAD, SIM, and planned modules (CAM, Data, TREE).

use std::collections::HashMap;
use unicraft_shared::{UniCraftConfig, WorkspaceType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceState {
    NotInitialized,
    Initializing,
    Ready,
    Active,
    Inactive,
    Planned,
    Error,
}

pub struct WorkspaceStatus {
    pub workspace: WorkspaceType,
    pub state: WorkspaceState,
    pub has_unsaved_changes: bool,
    pub open_documents_count: usize,
    pub error_message: Option<String>,
}

pub struct WorkspaceLifecycleManager {
    states: HashMap<WorkspaceType, WorkspaceState>,
    active_workspace: WorkspaceType,
}

impl WorkspaceLifecycleManager {
    pub fn new(config: &UniCraftConfig) -> Self {
        let mut states = HashMap::new();

        let initial_ws = if config.active_workspace.is_planned() {
            WorkspaceType::MCAD
        } else {
            config.active_workspace
        };

        for &ws in &WorkspaceType::ALL {
            let state = if ws.is_planned() {
                WorkspaceState::Planned
            } else if ws == initial_ws {
                WorkspaceState::Active
            } else if config
                .load_on_startup
                .get(ws.name())
                .copied()
                .unwrap_or(true)
            {
                WorkspaceState::Ready
            } else {
                WorkspaceState::NotInitialized
            };
            states.insert(ws, state);
        }

        Self {
            states,
            active_workspace: initial_ws,
        }
    }

    pub fn active_workspace(&self) -> WorkspaceType {
        self.active_workspace
    }

    pub fn state_of(&self, ws: WorkspaceType) -> WorkspaceState {
        self.states
            .get(&ws)
            .copied()
            .unwrap_or(WorkspaceState::NotInitialized)
    }

    pub fn switch_to(&mut self, target: WorkspaceType) -> bool {
        if target.is_planned() || self.active_workspace == target {
            return false;
        }

        // Set previous active to Inactive (preserving state)
        if let Some(prev) = self
            .states
            .get_mut(&self.active_workspace)
            .filter(|p| **p == WorkspaceState::Active)
        {
            *prev = WorkspaceState::Inactive;
        }

        // Set target to Active
        self.states.insert(target, WorkspaceState::Active);
        self.active_workspace = target;
        true
    }

    pub fn mark_ready(&mut self, ws: WorkspaceType) {
        if ws.is_planned() {
            return;
        }
        if self.active_workspace == ws {
            self.states.insert(ws, WorkspaceState::Active);
        } else {
            self.states.insert(ws, WorkspaceState::Ready);
        }
    }

    pub fn mark_error(&mut self, ws: WorkspaceType) {
        self.states.insert(ws, WorkspaceState::Error);
    }
}
