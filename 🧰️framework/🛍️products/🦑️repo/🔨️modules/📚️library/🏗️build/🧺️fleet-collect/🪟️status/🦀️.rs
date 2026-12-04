//! 🪟️ Read-only projection of the collection result a worker last published.

use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::{json, Value};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("fleet collection producer schema")
});
static RESULT: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| {
    let schema = json!({"$ref":"#/definitions/ResultEnvelope","definitions":SCHEMA["definitions"]});
    OwnedJsonSchemaValidator::compile(&schema.to_string()).expect("fleet collection result schema")
});

/// 🗂️ Reads the schema-bounded collection summary for display under the caller's store custody.
pub(super) fn observe(now: u64, cancelled: &dyn Fn() -> bool, read: impl FnOnce(&str, u64) -> Option<Vec<u8>>) -> Option<Value> {
    let policy = &SCHEMA["definitions"]["Policy"]["const"];
    let name = policy["lastName"].as_str().expect("fleet collection record name");
    let maximum = policy["maximumRecordBytes"].as_u64().expect("fleet collection record limit");
    let bytes = read(name, maximum)?;
    let raw = std::str::from_utf8(&bytes).ok()?;
    let (envelope, _) = RESULT.validate_document_observing(raw, &Default::default(), cancelled).ok()?;

    let result = envelope.get("result")?;
    let at = result.get("finishedAtMs").or_else(||result.get("updatedAtMs"))?.as_f64()?;
    Some(json!({
        "id":result.get("id")?.as_str()?, "state":result.get("state")?.as_str()?, "dryRun":result.get("dryRun")?.as_bool()?,
        "ageSeconds":((now as f64-at)/1000.0).floor() as u64,
        "bytes":result.get("bytes").and_then(|bytes| bytes.as_f64()).unwrap_or_default() as u64,
    }))
}
