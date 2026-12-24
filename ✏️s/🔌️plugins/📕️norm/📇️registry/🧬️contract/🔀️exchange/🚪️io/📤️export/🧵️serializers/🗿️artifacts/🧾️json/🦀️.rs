//! 🧾️ The inputs as JSON.

use crate::leaves::Schema;
use crate::ExchangeError;
use semio_framework_value::DslValue;

/// 📤️ `value` as JSON bytes.
pub fn write(value: &DslValue, _schema: &Schema) -> Result<Vec<u8>, ExchangeError> {
    Ok(semio_framework_pack_json::to_json_string(value).into_bytes())
}
