//! 📑️ The inputs as TSV, one `path` and `value` per field.

use crate::formats::long_rows;
use crate::leaves::Schema;
use crate::ExchangeError;
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_tsv::standards::iana::subsets::any::io::text::snapshot::encode_tsv;
use semio_s_artifact_stdio_tsv::standards::iana::subsets::any::schema::snapshot::{LineEnding, TsvSnapshot, STDIO_TSV_DOCUMENT_SCHEMA};

/// 📤️ `value` as TSV bytes.
pub fn write(value: &DslValue, schema: &Schema) -> Result<Vec<u8>, ExchangeError> {
    Ok(encode_tsv(&TsvSnapshot { schema: STDIO_TSV_DOCUMENT_SCHEMA.into(), records: long_rows(value, schema), trailing_newline: true, line_ending: LineEnding::Lf }).into_bytes())
}
