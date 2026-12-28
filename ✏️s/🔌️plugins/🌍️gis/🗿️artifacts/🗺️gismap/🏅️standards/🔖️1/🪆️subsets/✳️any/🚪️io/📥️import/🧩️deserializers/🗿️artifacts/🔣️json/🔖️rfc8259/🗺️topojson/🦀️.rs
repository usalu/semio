//! 🗺️ gismap ← TopoJSON — every geometry of every object, arcs stitched and quantization removed; `id` and
//! `properties` carry over, multi-part geometries become one feature per part.
//!
//! 🔖 `IoFidelity::Lossy`: the topology (shared arcs) and object names are dropped.
//!
//! @see <https://github.com/topojson/topojson-specification>
use crate::standards::v1::subsets::any::io::exchange::{require_degrees, shape_feature, topology};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::import_error;
use semio_framework_diagnostic::TextError;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::schema::GeoJsonFeature;
use serde_json::Value;

const LABEL: &str = "gismap←topojson";

/// 🧾️ The features of one parsed topology.
pub fn features(document: &Value) -> Result<Vec<GeoJsonFeature>, TextError> {
    let mut features = Vec::new();
    for member in topology::members(document).map_err(|error| import_error(LABEL, error))? {
        require_degrees(LABEL, &member.shape)?;
        let id = member.id.and_then(|id| id.as_str().map(str::to_string).or_else(|| id.is_number().then(|| id.to_string())));
        let properties = member.properties.and_then(Value::as_object).into_iter().flatten().map(|(name, value)| (name.clone(), value.clone())).collect();
        features.push(shape_feature(id, &member.shape, properties));
    }
    Ok(features)
}
