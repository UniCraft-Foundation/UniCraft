//! Unified Project Manager for MCAD (.mcad / .solidcraft), ECAD (.ecad / .pc), and SIM (.sim / .fieldcraft).

use std::path::{Path, PathBuf};
use unicraft_shared::WorkspaceType;

#[allow(dead_code)]
pub struct EngineeringProject {
    pub name: String,
    pub root_path: PathBuf,
    pub mcad_file: Option<PathBuf>,
    pub ecad_file: Option<PathBuf>,
    pub sim_file: Option<PathBuf>,
}

#[allow(dead_code)]
impl EngineeringProject {
    pub fn new(name: impl Into<String>, root_path: PathBuf) -> Self {
        Self {
            name: name.into(),
            root_path,
            mcad_file: None,
            ecad_file: None,
            sim_file: None,
        }
    }

    pub fn detect_workspace_for_path(path: &Path) -> Option<WorkspaceType> {
        let ext = path.extension()?.to_str()?.to_lowercase();
        match ext.as_str() {
            "mcad" | "solidcraft" | "sc" | "step" | "stp" | "3mf" => Some(WorkspaceType::MCAD),
            "ecad" | "pc" | "json" | "kicad_pcb" | "kicad_sch" => Some(WorkspaceType::ECAD),
            "sim" | "fieldcraft" | "msh" | "inp" | "bdf" => Some(WorkspaceType::SIM),
            _ => None,
        }
    }
}
