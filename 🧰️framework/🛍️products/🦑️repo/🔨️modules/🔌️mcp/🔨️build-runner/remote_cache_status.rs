use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::Value;
use std::sync::LazyLock;

use super::structured_result::{self, Error};

const DOCUMENT: &str = include_str!("../../📚️library/🏗️build/🏃️execution/🧬️schema/🌐️remote-cache.json");
const STATUS: &str = r#"{"$ref":"semio:remote-cache:v1#/definitions/Status"}"#;
static VALIDATOR: LazyLock<Option<OwnedJsonSchemaValidator>> = LazyLock::new(|| {
    OwnedJsonSchemaValidator::compile_with_documents(STATUS, &[DOCUMENT]).ok()
});

/// 📊️ Checks the authored remote-cache status report.
pub(super) fn decode(bytes: &[u8], total: usize, limit: usize, cancelled: &dyn Fn() -> bool) -> Result<(Value, usize), Error> {
    structured_result::decode(&VALIDATOR, bytes, total, limit, cancelled)
}
