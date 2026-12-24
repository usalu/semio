//! 📊️ The inputs as CSV, one `path,value` row per field.

use crate::formats::long_rows;
use crate::leaves::Schema;
use crate::ExchangeError;
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::encode_csv;
use semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::schema::snapshot::{CsvField, CsvRecord, CsvSnapshot};
use semio_s_artifact_stdio_csv::STDIO_CSV_DOCUMENT_SCHEMA;

/// 📤️ `value` as CSV bytes.
pub fn write(value: &DslValue, schema: &Schema) -> Result<Vec<u8>, ExchangeError> {
    let records = long_rows(value, schema).into_iter().map(|row| CsvRecord { fields: row.into_iter().map(|value| CsvField { value, quoted: false }).collect() }).collect();
    Ok(encode_csv(&CsvSnapshot { schema: STDIO_CSV_DOCUMENT_SCHEMA.into(), has_header: true, records }).into_bytes())
}
