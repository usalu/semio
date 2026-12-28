//! 🧭️ gismap ← GeoJSON documents whose `crs` member names a supported projected system, converted to WGS84; the
//! GeoJSON reading itself is stdio's.
use crate::standards::v1::subsets::any::io::exchange::{crs, unsupported_system};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::import_error;
use semio_framework_diagnostic::TextError;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::io::text::snapshot::read_geojson_text;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::schema::GeoJsonFeature;
use serde_json::Value;

const LABEL: &str = "gismap←geojson";

/// 🧾️ The features of one GeoJSON document.
pub fn features(text: &str) -> Result<Vec<GeoJsonFeature>, TextError> {
    let mut converted = None;
    if let Some(mut document) = text.contains("\"crs\"").then(|| serde_json::from_str::<Value>(text).ok()).flatten() {
        if crs::geojson_to_wgs84(&mut document).map_err(|system| unsupported_system(LABEL, &system))? {
            converted = Some(document.to_string());
        }
    }
    read_geojson_text(converted.as_deref().unwrap_or(text)).map(|read| read.features).map_err(|failure| import_error(LABEL, failure))
}
