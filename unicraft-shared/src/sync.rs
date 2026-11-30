//! Shared live synchronization engine between UniCraft modules (SolidCraft <-> FieldCraft).

use crate::WorkspaceType;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncStatus {
    Synced,
    Synchronizing,
    UpdateAvailable,
    Failed,
}

impl SyncStatus {
    pub fn label(&self) -> &'static str {
        match self {
            SyncStatus::Synced => "Synced",
            SyncStatus::Synchronizing => "Synchronizing...",
            SyncStatus::UpdateAvailable => "Update Available",
            SyncStatus::Failed => "Sync Failed",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct BodySyncInfo {
    pub name: String,
    pub material: Option<String>,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct MaterialSyncInfo {
    pub name: String,
    pub young_modulus: Option<f64>,
    pub poisson_ratio: Option<f64>,
    pub density: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedModel {
    pub id: String,
    pub source_module: WorkspaceType,
    pub project_id: String,
    pub model_name: String,
    pub revision: u64,
    pub timestamp_ms: u64,
    pub file_path: PathBuf,
    pub geometry_format: String,
    pub sync_status: SyncStatus,
    pub error_message: Option<String>,
    #[serde(default)]
    pub bodies: Vec<BodySyncInfo>,
    #[serde(default)]
    pub materials: Vec<MaterialSyncInfo>,
}

#[derive(Debug, Default)]
pub struct SyncManager {
    models: HashMap<String, SharedModel>,
    active_model_id: Option<String>,
}

impl SyncManager {
    pub fn new() -> Self {
        Self {
            models: HashMap::new(),
            active_model_id: None,
        }
    }

    pub fn publish(&mut self, model: SharedModel) {
        let id = model.id.clone();
        self.active_model_id = Some(id.clone());
        self.models.insert(id, model);
    }

    pub fn active_model(&self) -> Option<&SharedModel> {
        self.active_model_id
            .as_ref()
            .and_then(|id| self.models.get(id))
    }

    pub fn active_model_mut(&mut self) -> Option<&mut SharedModel> {
        let id = self.active_model_id.clone()?;
        self.models.get_mut(&id)
    }

    pub fn update_status(&mut self, id: &str, status: SyncStatus, err: Option<String>) {
        if let Some(model) = self.models.get_mut(id) {
            model.sync_status = status;
            model.error_message = err;
        }
    }

    pub fn get(&self, id: &str) -> Option<&SharedModel> {
        self.models.get(id)
    }

    pub fn list(&self) -> Vec<&SharedModel> {
        self.models.values().collect()
    }
}

static GLOBAL_SYNC: OnceLock<Mutex<SyncManager>> = OnceLock::new();

pub fn sync_manager() -> &'static Mutex<SyncManager> {
    GLOBAL_SYNC.get_or_init(|| Mutex::new(SyncManager::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sync_manager_publish_and_retrieve() {
        let mut mgr = SyncManager::new();
        let model = SharedModel {
            id: "model_1".into(),
            source_module: WorkspaceType::SolidCraft,
            project_id: "proj_1".into(),
            model_name: "Bracket".into(),
            revision: 1,
            timestamp_ms: 1000,
            file_path: PathBuf::from("/tmp/bracket.step"),
            geometry_format: "step".into(),
            sync_status: SyncStatus::Synced,
            error_message: None,
            bodies: vec![BodySyncInfo {
                name: "Bracket".into(),
                material: Some("Steel".into()),
                visible: true,
            }],
            materials: vec![MaterialSyncInfo {
                name: "Steel".into(),
                young_modulus: Some(210000.0),
                poisson_ratio: Some(0.3),
                density: Some(7.85e-9),
            }],
        };

        mgr.publish(model.clone());
        assert_eq!(mgr.active_model().unwrap().revision, 1);
        assert_eq!(mgr.get("model_1").unwrap().model_name, "Bracket");

        mgr.update_status("model_1", SyncStatus::UpdateAvailable, None);
        assert_eq!(
            mgr.get("model_1").unwrap().sync_status,
            SyncStatus::UpdateAvailable
        );
    }
}
