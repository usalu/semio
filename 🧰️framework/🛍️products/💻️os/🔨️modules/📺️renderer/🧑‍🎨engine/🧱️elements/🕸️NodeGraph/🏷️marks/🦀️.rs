//! ✅️ What a node graph scene opts in to beyond its records.
//!
//! 🧱️ Child module of [`super`]. Both engines read the declaration through this function.

use super::dag::{DagDropRows, DagWireInsert};
use serde_json::Value;

/// 🔀️ Whether `capabilitiesJson.wiring` is `free`: wires may close a loop and share an input port.
pub fn free_wiring(capabilities_json: Option<&str>) -> bool {
    capabilities_json.and_then(|json| serde_json::from_str::<Value>(json).ok()).is_some_and(|value| value.get("wiring").and_then(Value::as_str) == Some("free"))
}

/// ✅️ The rows `capabilitiesJson.editRows` opts this scene in to.
pub fn drop_rows(capabilities_json: Option<&str>) -> DagDropRows {
    let declared = capabilities_json.and_then(|json| serde_json::from_str::<Value>(json).ok()).and_then(|value| value.get("editRows").cloned()).unwrap_or_default();
    let flag = |field: &str| declared.get(field).and_then(Value::as_bool) == Some(true);
    let insert_wired = declared.get("insertWired").and_then(|wired| {
        let text = |field: &str| wired.get(field).and_then(Value::as_str).filter(|value| !value.is_empty()).map(str::to_string);
        Some(DagWireInsert { neuron_kind: text("neuronKind")?, input_port: text("inputPortId"), output_port: text("outputPortId") })
    });
    DagDropRows { insert: flag("insert"), insert_wired, delete: flag("delete") }
}
