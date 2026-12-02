//! Cross-workspace event bus and notification messages.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Application workspace identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WorkspaceType {
    #[serde(alias = "SolidCraft")]
    MCAD,
    #[serde(alias = "PcbCraft", alias = "PCBCraft")]
    ECAD,
    #[serde(alias = "FieldCraft")]
    SIM,
    CAM,
    #[serde(alias = "Data", alias = "DATA", alias = "data")]
    DATA,
    TREE,
}

impl WorkspaceType {
    pub const ALL: [WorkspaceType; 6] = [
        WorkspaceType::MCAD,
        WorkspaceType::SIM,
        WorkspaceType::ECAD,
        WorkspaceType::CAM,
        WorkspaceType::DATA,
        WorkspaceType::TREE,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            WorkspaceType::MCAD => "MCAD",
            WorkspaceType::ECAD => "ECAD",
            WorkspaceType::SIM => "SIM",
            WorkspaceType::CAM => "CAM",
            WorkspaceType::DATA => "DATA",
            WorkspaceType::TREE => "TREE",
        }
    }

    pub fn full_title(&self) -> &'static str {
        match self {
            WorkspaceType::MCAD => "MCAD — Mechanical Computer-Aided Design",
            WorkspaceType::ECAD => "ECAD — Electronic Computer-Aided Design",
            WorkspaceType::SIM => "SIM — Engineering Simulation",
            WorkspaceType::CAM => "CAM — Computer-Aided Manufacturing",
            WorkspaceType::DATA => "Data — Scientific Visualization",
            WorkspaceType::TREE => "TREE — Version Control",
        }
    }

    pub fn subtitle(&self) -> &'static str {
        match self {
            WorkspaceType::MCAD => "3D Solid & Parametric Mechanical CAD",
            WorkspaceType::ECAD => "Schematics & Multi-layer PCB Layout",
            WorkspaceType::SIM => "FEA, FEM & Multiphysics Simulation",
            WorkspaceType::CAM => {
                "Computer-Aided Manufacturing. CNC machining, toolpath generation, process planning, machining simulation, and G-code generation."
            }
            WorkspaceType::DATA => {
                "Data analysis and 2D/3D scientific visualization. Engineering data exploration, 2D/3D visualization, and post-processing."
            }
            WorkspaceType::TREE => {
                "Version Control. Integrated project and engineering-document version control, revision tracking, comparison, branching, and merging."
            }
        }
    }

    pub fn is_planned(&self) -> bool {
        matches!(
            self,
            WorkspaceType::CAM | WorkspaceType::DATA | WorkspaceType::TREE
        )
    }
}

/// Events broadcast across UniCraft workspaces.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UniCraftEvent {
    WorkspaceSwitched {
        from: WorkspaceType,
        to: WorkspaceType,
    },
    SettingsUpdated,
    DocumentOpened {
        workspace: WorkspaceType,
        path: PathBuf,
    },
    AssistantCommand {
        target: WorkspaceType,
        command: String,
        payload_json: String,
    },
}
