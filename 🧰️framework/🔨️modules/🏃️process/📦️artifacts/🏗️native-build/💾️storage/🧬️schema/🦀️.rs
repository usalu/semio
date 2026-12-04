//! 🧬️ Provides the authored storage definitions shared by native image observers.

use semio_framework_schema_validator::{JsonBufferBounds, JsonValue, parse_bounded_buffer};
use std::sync::LazyLock;

const SOURCE: &str = include_str!("🔣️.json");
static CONTRACT: LazyLock<JsonValue> = LazyLock::new(|| {
    parse_bounded_buffer(SOURCE, JsonBufferBounds::for_bytes(SOURCE.len()), &|| false)
        .expect("native storage schema")
});

/// 📐️ Returns the single parsed native storage definition document.
pub fn definitions() -> &'static JsonValue { &CONTRACT["definitions"] }
