//! 📊️ The inputs from CSV.

use crate::formats::{read_long, utf8};
use crate::leaves::Schema;
use crate::ExchangeError;
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::decode_csv_with;

/// 📥️ The value tree of a `path,value` CSV file.
pub fn read(bytes: &[u8], schema: &Schema) -> Result<DslValue, ExchangeError> {
    read_long(decode_csv_with(utf8(bytes, "csv")?, true).records.into_iter().map(|record| record.fields.into_iter().map(|field| field.value).collect()).collect(), schema)
}
