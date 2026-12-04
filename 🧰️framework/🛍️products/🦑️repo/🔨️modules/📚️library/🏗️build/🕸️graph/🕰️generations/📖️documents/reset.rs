//! ♻️ Projects a reset plan without acquiring custody or changing files.

use super::{document, HeadError, JsonValue, OwnedJsonSchemaValidator, POINTER};
use std::sync::LazyLock;

static RESET: LazyLock<JsonValue> = LazyLock::new(|| {
    let text = include_str!("../../../🧬️schema/🗑️reset.json");
    semio_framework_schema_validator::parse_bounded_buffer(text, semio_framework_schema_validator::JsonBufferBounds::for_bytes(text.len()), &|| false).expect("graph reset schema")
});
static CONTRACT: LazyLock<serde_json::Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../🧬️schema/🗑️reset.json")).expect("graph reset declaration"));

fn schema(reference: Option<&str>) -> OwnedJsonSchemaValidator {
    let mut value = RESET.clone();
    if let Some(reference) = reference {
        let fields = value.as_object_mut().unwrap();
        for key in ["$schema", "type", "additionalProperties", "required", "properties"] { fields.remove(key); }
        fields.insert("$ref", reference.into());
    }
    OwnedJsonSchemaValidator::compile_value(&value).expect("graph reset validator")
}

static INVENTORY: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| schema(None));
static NAME: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| schema(Some("#/$defs/OwnedName")));
static ENTRY: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| schema(Some("#/$defs/OwnedEntry")));

/// 📋️ Plans selected owned graph leaves and the next tombstone from caller-observed facts.
pub fn project_reset(source: &str, unavailable: i32, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, i32> {
    if cancelled() { return Err(130); }
    if source.len() > 16 * 1024 * 1024 { return Err(unavailable); }
    let request: serde_json::Value = serde_json::from_str(source).map_err(|_| unavailable)?;
    let fields = request.as_object().ok_or(unavailable)?;
    if fields.len()!=5 || request["version"].as_u64()!=Some(1) || request["operation"].as_str()!=Some("reset-plan") || request["contract"]!=*CONTRACT ||
        !fields.contains_key("inventory") || !fields.contains_key("pointer") { return Err(unavailable); }
    let encode = |value: &serde_json::Value| serde_json::to_vec(value).map_err(|_| unavailable);
    let invalid = |error| if error == HeadError::Cancelled || cancelled() { 130 } else { unavailable };
    let inventory = document(&encode(&request["inventory"])?, &INVENTORY, cancelled).map_err(invalid)?;
    let device = inventory["device"].as_u64().ok_or(unavailable)?;
    let mut selected = Vec::new();
    for row in inventory["entries"].as_array().ok_or(unavailable)? {
        if cancelled() { return Err(130); }
        if NAME.validate_value(&row["name"]).is_ok() {
            if ENTRY.validate_value(row).is_err() || row["device"].as_u64()!=Some(device) { return Err(unavailable); }
            selected.push(row["name"].as_str().ok_or(unavailable)?.to_owned());
        }
    }
    selected.sort();
    let pointer = &request["pointer"];
    let (generation,parent) = if pointer.is_null() { (0,serde_json::Value::Null) } else {
        let valid = document(&encode(pointer)?, &POINTER, cancelled).map_err(invalid)?;
        let next = valid["generation"].as_u64().and_then(|n| n.checked_add(1)).filter(|n| *n <= 9_007_199_254_740_991).ok_or(unavailable)?;
        (next,pointer["manifest"].clone())
    };
    if cancelled() { return Err(130); }
    encode(&serde_json::json!({"version":1,"plan":{"selected":selected,"pointer":{"version":1,"generation":generation,"manifest":null,"parent":parent,"reason":"reset"}}}))
}
