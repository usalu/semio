//! 🧾️ Canonical native Energy JSON is received directly from the shared Pack JSON parser.

use crate::snapshot::EnergyModelSnapshot;
use semio_framework_diagnostic::{TextError, TextSpan};
use semio_framework_pack_json::{JsonError, JsonMemberPolicy, Value, parse, to_dsl_value};
use semio_framework_value::ValueError;
use semio_s_artifact_stdio_json::JsonSnapshot;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::write_json_pretty;

pub async fn register() {}

fn refused(error: ValueError) -> TextError {
    TextError::new(error.kind, format!("energy_model<-json: {error}"), TextSpan::at(1, 1))
}

pub(crate) fn parse_json_bytes(bytes: &[u8]) -> Result<Value, JsonError> {
    parse_json_text(std::str::from_utf8(bytes).map_err(|_| JsonError::InvalidUtf8)?)
}

pub(crate) fn parse_json_text(text: &str) -> Result<Value, JsonError> {
    parse(text.strip_prefix('\u{feff}').unwrap_or(text), JsonMemberPolicy::Reject)
}

pub(crate) fn deserialize_value(value: &Value) -> Result<EnergyModelSnapshot, TextError> {
    EnergyModelSnapshot::from_document(to_dsl_value(value)).map_err(refused)
}

/// 🌉️ Receives the native Energy document from a Stdio JSON snapshot's preserved lexemes.
pub fn deserialize(from: &JsonSnapshot) -> Result<EnergyModelSnapshot, TextError> {
    let value = parse(&write_json_pretty(&from.value), JsonMemberPolicy::Reject)
        .map_err(|error| refused(error.into_value_error()))?;
    deserialize_value(&value)
}

/// 📥️ Receives a native Energy document from physical JSON bytes.
pub fn deserialize_bytes(bytes: &[u8]) -> Result<EnergyModelSnapshot, TextError> {
    let value = parse_json_bytes(bytes)
        .map_err(|error| refused(error.into_value_error()))?;
    deserialize_value(&value)
}
