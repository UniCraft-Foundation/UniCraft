//! Bounded local telemetry queue backed by persistent disk storage.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

const MAX_QUEUE_SIZE: usize = 1000;
const EVENT_EXPIRY_SECS: u64 = 14 * 24 * 60 * 60; // 14 days

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventPayload {
    pub event_name: String,
    pub event_category: String,
    pub module_name: String,
    pub timestamp: String,
    pub timestamp_epoch_secs: u64,
    pub duration_ms: Option<u64>,
    pub success: bool,
    pub error_category: Option<String>,
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EventQueue {
    pub events: Vec<EventPayload>,
}

impl EventQueue {
    pub fn queue_file_path() -> PathBuf {
        if let Some(config_dir) = std::env::var_os("UNICRAFT_CONFIG_DIR") {
            PathBuf::from(config_dir).join("telemetry_queue.json")
        } else if let Some(home) = std::env::var_os("HOME") {
            PathBuf::from(home)
                .join(".config")
                .join("unicraft")
                .join("telemetry_queue.json")
        } else {
            PathBuf::from("telemetry_queue.json")
        }
    }

    pub fn load() -> Self {
        let path = Self::queue_file_path();
        fs::read_to_string(&path)
            .ok()
            .and_then(|content| serde_json::from_str::<Self>(&content).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        let path = Self::queue_file_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let json = serde_json::to_string(self)?;
        fs::write(path, json)
    }

    pub fn push(&mut self, payload: EventPayload, current_epoch_secs: u64) {
        // Prune expired events (>14 days)
        self.events.retain(|ev| {
            current_epoch_secs.saturating_sub(ev.timestamp_epoch_secs) <= EVENT_EXPIRY_SECS
        });

        // Enforce max queue size
        if self.events.len() >= MAX_QUEUE_SIZE {
            self.events.remove(0); // Evict oldest
        }

        self.events.push(payload);
        let _ = self.save();
    }

    pub fn drain(&mut self, limit: usize) -> Vec<EventPayload> {
        let count = limit.min(self.events.len());
        let drained = self.events.drain(0..count).collect();
        let _ = self.save();
        drained
    }
}
