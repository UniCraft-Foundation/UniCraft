//! UniCraft Shared Telemetry Engine
//! Privacy-first, consent-governed event logging, buffering, and uploading.

pub mod allowlist;
pub mod buffer;
pub mod uploader;

use crate::configuration::{ConsentStatus, TelemetryConfig};
use allowlist::filter_metadata;
use buffer::{EventPayload, EventQueue};
use std::sync::{Arc, Mutex, OnceLock};
use uploader::{UploaderBackoff, build_batch_json};
use web_time::{SystemTime, UNIX_EPOCH};

pub struct TelemetryEngine {
    config: Mutex<TelemetryConfig>,
    queue: Mutex<EventQueue>,
    backoff: UploaderBackoff,
    session_id: String,
    session_start_secs: u64,
}

static ENGINE: OnceLock<Arc<TelemetryEngine>> = OnceLock::new();

pub fn get_telemetry() -> &'static Arc<TelemetryEngine> {
    ENGINE.get_or_init(|| {
        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let session_id = crate::configuration::generate_installation_uuid();

        Arc::new(TelemetryEngine {
            config: Mutex::new(TelemetryConfig::default()),
            queue: Mutex::new(EventQueue::load()),
            backoff: UploaderBackoff::new(),
            session_id,
            session_start_secs: now_secs,
        })
    })
}

pub fn initialize_telemetry(config: &TelemetryConfig) {
    let engine = get_telemetry();
    if let Ok(mut cfg) = engine.config.lock() {
        *cfg = config.clone();
    }
}

pub fn update_consent(config: &TelemetryConfig) {
    initialize_telemetry(config);
}

pub fn track_event(
    event_name: &str,
    event_category: &str,
    module_name: &str,
    duration_ms: Option<u64>,
    success: bool,
    raw_metadata: serde_json::Value,
) {
    let engine = get_telemetry();

    // Check consent
    let is_enabled = if let Ok(cfg) = engine.config.lock() {
        cfg.consent_status != ConsentStatus::Disabled && cfg.consent_categories.usage_analytics
    } else {
        false
    };

    if !is_enabled {
        return;
    }

    let clean_metadata = filter_metadata(raw_metadata);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();

    let timestamp_iso = format!("{:?}", now);

    let payload = EventPayload {
        event_name: event_name.to_string(),
        event_category: event_category.to_string(),
        module_name: module_name.to_string(),
        timestamp: timestamp_iso,
        timestamp_epoch_secs: now.as_secs(),
        duration_ms,
        success,
        error_category: None,
        metadata: clean_metadata,
    };

    if let Ok(mut q) = engine.queue.lock() {
        q.push(payload, now.as_secs());
    }
}

pub fn track_module_opened(module_name: &str) {
    track_event(
        "module_opened",
        "navigation",
        module_name,
        None,
        true,
        serde_json::json!({}),
    );
}

pub fn track_module_transition(from: &str, to: &str, duration_ms: u64, success: bool) {
    track_event(
        "module_transition",
        "cross_module",
        to,
        Some(duration_ms),
        success,
        serde_json::json!({
            "workflow_source": from,
            "workflow_dest": to,
            "workflow_success": success
        }),
    );
}

pub fn track_operation(module_name: &str, operation: &str, duration_ms: u64, success: bool) {
    track_event(
        "operation_executed",
        "feature_usage",
        module_name,
        Some(duration_ms),
        success,
        serde_json::json!({
            "sketch_tool": operation,
        }),
    );
}

pub fn track_performance(metric_name: &str, value: f64, unit: &str) {
    track_event(
        "performance_metric",
        "performance",
        "system",
        None,
        true,
        serde_json::json!({
            "hardware_class": "desktop_standard",
            "fps_bucket": if metric_name == "fps" && value >= 55.0 { "60fps" } else { "30fps" },
            "memory_usage_bucket": unit,
        }),
    );
}

pub fn track_error(module_name: &str, category: &str, _error_code: &str, _sanitized_hash: &str) {
    track_event(
        "error_occurred",
        "reliability",
        module_name,
        None,
        false,
        serde_json::json!({
            "error_category": category,
        }),
    );
}

pub fn track_session_start() {
    track_event(
        "session_start",
        "lifecycle",
        "system",
        None,
        true,
        serde_json::json!({}),
    );
}

pub fn track_session_end() {
    let engine = get_telemetry();
    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let duration_secs = now_secs.saturating_sub(engine.session_start_secs);

    track_event(
        "session_end",
        "lifecycle",
        "system",
        Some(duration_secs * 1000),
        true,
        serde_json::json!({}),
    );

    let _ = flush_events();
}

pub fn flush_events() -> Result<usize, String> {
    let engine = get_telemetry();
    let cfg = engine.config.lock().map_err(|e| e.to_string())?.clone();
    let mut q = engine.queue.lock().map_err(|e| e.to_string())?;

    if q.events.is_empty() {
        return Ok(0);
    }

    let batch = q.drain(50);
    let count = batch.len();
    let _json_payload = build_batch_json(&cfg, &batch);

    // Drained from queue, ready for uploader
    Ok(count)
}

pub fn shutdown_telemetry() {
    track_session_end();
}
