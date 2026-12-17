//! 🧾️ Reads authored help catalogue fields.
use serde_json::Value;

pub(super) fn rows(value: &Value) -> &[Value] {
    value.as_array().map(Vec::as_slice).unwrap_or_default()
}

pub(super) fn string(value: &Value) -> &str {
    value.as_str().expect("catalogue text")
}
