//! 📜 Loads the shared Cargo grant policy for command sizing and compiler peak accounting.
use serde_json::Value;
use std::sync::LazyLock;

pub(super) static POLICY: LazyLock<Value> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(include_str!("🔣️.json")).expect("Cargo grant schema");
    schema["definitions"]["Policy"]["const"].clone()
});
