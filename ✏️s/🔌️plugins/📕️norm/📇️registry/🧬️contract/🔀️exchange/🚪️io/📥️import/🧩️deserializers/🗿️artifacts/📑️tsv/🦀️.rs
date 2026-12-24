//! 📑️ The inputs from TSV.

use crate::formats::{read_long, utf8};
use crate::leaves::Schema;
use crate::ExchangeError;
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_tsv::standards::iana::subsets::any::io::text::snapshot::decode_tsv;

/// 📥️ The value tree of a `path`/`value` TSV file.
pub fn read(bytes: &[u8], schema: &Schema) -> Result<DslValue, ExchangeError> {
    read_long(decode_tsv(utf8(bytes, "tsv")?).records, schema)
}
