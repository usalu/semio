//! 🧾️ gismap <- json
use crate::GisMapSnapshot;
use semio_framework_value::FromValue;
use semio_s_artifact_stdio_json::{JsonSnapshot, STDIO_JSON_DOCUMENT_SCHEMA};

/// 📏️ The largest file any gismap import reads.
pub const MAX_IMPORT_BYTES: usize = 16 * 1024 * 1024;
/// 🧮️ The most map features one import yields.
pub const MAX_IMPORT_FEATURES: usize = 100_000;

pub fn register() {}

/// 🚫️ A refused import, carrying its reason.
pub fn import_error(label: &str, reason: impl std::fmt::Display) -> semio_framework_diagnostic::TextError {
    semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("{label}: {reason}"), semio_framework_diagnostic::TextSpan::at(1, 1))
}

/// 🛑️ `bytes` if they fit [`MAX_IMPORT_BYTES`].
pub fn bounded_source<'a>(label: &str, bytes: &'a [u8]) -> Result<&'a [u8], semio_framework_diagnostic::TextError> {
    if bytes.len() > MAX_IMPORT_BYTES {
        return Err(import_error(label, format!("the file has {} bytes, above the import limit of {MAX_IMPORT_BYTES}", bytes.len())));
    }
    Ok(bytes)
}

/// 🔡️ A bounded UTF-8 source without its byte order mark.
pub fn utf8_source<'a>(label: &str, bytes: &'a [u8]) -> Result<&'a str, semio_framework_diagnostic::TextError> {
    let text = std::str::from_utf8(bounded_source(label, bytes)?).map_err(|error| import_error(label, error))?;
    Ok(text.trim_start_matches('\u{feff}'))
}

/// 🧭️ `snapshot` if it is within [`MAX_IMPORT_FEATURES`] and every geometry passes `geometry_fault`.
pub fn checked_import(label: &str, snapshot: GisMapSnapshot) -> Result<GisMapSnapshot, semio_framework_diagnostic::TextError> {
    let count = snapshot.positions.len() + snapshot.routes.len() + snapshot.regions.len();
    if count > MAX_IMPORT_FEATURES {
        return Err(import_error(label, format!("the file has {count} features, above the import limit of {MAX_IMPORT_FEATURES}")));
    }
    for (collection, features) in [("positions", &snapshot.positions), ("routes", &snapshot.routes), ("regions", &snapshot.regions)] {
        for feature in features.iter() {
            if let Some(fault) = crate::schema::feature::geometry_fault(collection, &feature.data) {
                return Err(import_error(label, format!("feature \"{}\": {fault}", feature.id)));
            }
        }
    }
    Ok(snapshot)
}

pub fn deserialize(from: &JsonSnapshot) -> Result<GisMapSnapshot, semio_framework_diagnostic::TextError> {
    let _ = STDIO_JSON_DOCUMENT_SCHEMA;
    let dsl_value = semio_framework_value::DslValue::from(&from.to_serde_value());
    let snapshot = GisMapSnapshot::from_value(dsl_value).map_err(|e| semio_framework_diagnostic::TextError::new(e.kind, format!("gismap<-json: {e}"), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    checked_import("gismap<-json", snapshot)
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<GisMapSnapshot, semio_framework_diagnostic::TextError> {
    let text = utf8_source("gismap<-json", bytes)?;
    let raw: serde_json::Value = serde_json::from_str(text).map_err(|error| import_error("gismap<-json", error))?;
    deserialize(&JsonSnapshot::from_value(raw))
}
