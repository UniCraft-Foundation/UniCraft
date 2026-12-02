//! Telemetry uploader sending event batches to Supabase Edge Function.

use super::buffer::EventPayload;
use crate::configuration::TelemetryConfig;
use std::sync::atomic::{AtomicU32, Ordering};

pub const SUPABASE_INGEST_ENDPOINT: &str =
    "https://ooynbkvqxulzpueglhle.supabase.co/functions/v1/telemetry-ingest";

pub struct TelemetryBatchRequest {
    pub installation_id: String,
    pub application_type: String,
    pub application_version: String,
    pub build_channel: String,
    pub operating_system: String,
    pub locale: String,
    pub country_code: Option<String>,
    pub consent_status: String,
    pub events: Vec<EventPayload>,
}

pub struct UploaderBackoff {
    current_delay_secs: AtomicU32,
}

impl UploaderBackoff {
    pub fn new() -> Self {
        Self {
            current_delay_secs: AtomicU32::new(2),
        }
    }

    pub fn reset(&self) {
        self.current_delay_secs.store(2, Ordering::Relaxed);
    }

    pub fn next_delay_secs(&self) -> u64 {
        let current = self.current_delay_secs.load(Ordering::Relaxed);
        let next = (current * 2).min(60);
        self.current_delay_secs.store(next, Ordering::Relaxed);
        current as u64
    }
}

pub fn build_batch_json(config: &TelemetryConfig, events: &[EventPayload]) -> serde_json::Value {
    let consent_str = match config.consent_status {
        crate::configuration::ConsentStatus::Enabled => "enabled",
        crate::configuration::ConsentStatus::Disabled => "disabled",
        crate::configuration::ConsentStatus::Custom => "custom",
    };

    let os_name = if cfg!(target_os = "windows") {
        "Windows"
    } else if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "linux") {
        "Linux"
    } else {
        "Other"
    };

    serde_json::json!({
        "installation_id": config.installation_id,
        "application_type": "Desktop",
        "application_version": env!("CARGO_PKG_VERSION"),
        "build_channel": "stable",
        "operating_system": os_name,
        "locale": "en-US",
        "country_code": config.user_country_override,
        "consent_status": consent_str,
        "events": events
    })
}
