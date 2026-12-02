//! Metadata property allowlist enforcement.
//! Ensures no CAD geometry, file paths, project names, or user content are included in telemetry events.

use serde_json::{Map, Value};
use std::collections::HashSet;
use std::sync::OnceLock;

static ALLOWED_KEYS: OnceLock<HashSet<&'static str>> = OnceLock::new();

pub fn get_allowed_keys() -> &'static HashSet<&'static str> {
    ALLOWED_KEYS.get_or_init(|| {
        let mut set = HashSet::new();
        set.insert("sketch_tool");
        set.insert("extrusion_depth_bucket");
        set.insert("boolean_op_type");
        set.insert("fillet_count_bucket");
        set.insert("chamfer_count_bucket");
        set.insert("assembly_component_count_bucket");
        set.insert("mesh_element_count_bucket");
        set.insert("solver_type");
        set.insert("solver_converged");
        set.insert("schematic_sheet_count_bucket");
        set.insert("pcb_layer_count");
        set.insert("drc_error_count");
        set.insert("erc_error_count");
        set.insert("cam_toolpath_strategy");
        set.insert("visualization_type");
        set.insert("data_point_count_bucket");
        set.insert("workflow_source");
        set.insert("workflow_dest");
        set.insert("workflow_success");
        set.insert("page_category");
        set.insert("platform_download_selected");
        set.insert("download_type");
        set.insert("doc_section");
        set.insert("browser_engine");
        set.insert("language_preference");
        set.insert("hardware_class");
        set.insert("fps_bucket");
        set.insert("memory_usage_bucket");
        set.insert("startup_duration_bucket");
        set.insert("error_category");
        set
    })
}

/// Filter raw metadata JSON object keeping ONLY whitelisted property names with primitive values.
pub fn filter_metadata(raw: Value) -> Value {
    let allowed = get_allowed_keys();
    match raw {
        Value::Object(map) => {
            let mut filtered = Map::new();
            for (key, val) in map {
                if allowed.contains(key.as_str()) {
                    if val.is_string() || val.is_number() || val.is_boolean() {
                        filtered.insert(key, val);
                    }
                }
            }
            Value::Object(filtered)
        }
        _ => Value::Object(Map::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_allowlist_filtering() {
        let raw = serde_json::json!({
            "sketch_tool": "circle",
            "file_path": "/home/user/secret_cad.step",
            "project_name": "Top Secret Drone",
            "drc_error_count": 3,
            "geometry_vertices": [1.0, 2.0, 3.0]
        });

        let clean = filter_metadata(raw);
        assert_eq!(clean["sketch_tool"], "circle");
        assert_eq!(clean["drc_error_count"], 3);
        assert!(clean.get("file_path").is_none());
        assert!(clean.get("project_name").is_none());
        assert!(clean.get("geometry_vertices").is_none());
    }
}
