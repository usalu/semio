//! 🧾️ The inputs from JSON.

use crate::formats::utf8;
use crate::leaves::Schema;
use crate::ExchangeError;
use semio_framework_value::DslValue;

/// 📥️ The value tree of a JSON file; a repeated member is refused.
pub fn read(bytes: &[u8], _schema: &Schema) -> Result<DslValue, ExchangeError> {
    semio_framework_pack_json::from_json_str::<DslValue>(utf8(bytes, "json")?, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| ExchangeError::new("json", error.to_string()))
}
