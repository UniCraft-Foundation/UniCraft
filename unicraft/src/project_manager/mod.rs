//! Unified Project Manager for SolidCraft (.solidcraft), PCBCraft (.pc), and FieldCraft (.fieldcraft).

use std::path::{Path, PathBuf};
use unicraft_shared::WorkspaceType;

#[allow(dead_code)]
pub struct EngineeringProject {
    pub name: String,
    pub root_path: PathBuf,
    pub solidcraft_file: Option<PathBuf>,
    pub pcbcraft_file: Option<PathBuf>,
    pub fieldcraft_file: Option<PathBuf>,
}

#[allow(dead_code)]
impl EngineeringProject {
    pub fn new(name: impl Into<String>, root_path: PathBuf) -> Self {
        Self {
            name: name.into(),
            root_path,
            solidcraft_file: None,
            pcbcraft_file: None,
            fieldcraft_file: None,
        }
    }

    pub fn detect_workspace_for_path(path: &Path) -> Option<WorkspaceType> {
        let ext = path.extension()?.to_str()?.to_lowercase();
        match ext.as_str() {
            "solidcraft" | "sc" | "step" | "stp" | "3mf" => Some(WorkspaceType::SolidCraft),
            "pc" | "json" | "kicad_pcb" | "kicad_sch" => Some(WorkspaceType::PcbCraft),
            "fieldcraft" | "msh" | "inp" | "bdf" => Some(WorkspaceType::FieldCraft),
            _ => None,
        }
    }
}
