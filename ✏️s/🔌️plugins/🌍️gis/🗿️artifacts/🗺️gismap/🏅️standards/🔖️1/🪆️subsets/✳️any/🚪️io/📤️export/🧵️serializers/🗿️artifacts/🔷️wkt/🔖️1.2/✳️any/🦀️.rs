//! 🔷️ gismap → well-known text — one geometry per line in WGS84, positions, routes, regions.
//!
//! 🔖 `IoFidelity::Lossy`: ids and properties are dropped.
use crate::standards::v1::subsets::any::io::exchange::{feature_shape, wkt};
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::geojson::geojson_features;
use crate::GisMapSnapshot;
use semio_framework_diagnostic::TextError;

pub fn serialize_bytes(snapshot: &GisMapSnapshot) -> Result<Vec<u8>, TextError> {
    Ok(geojson_features(snapshot)?.iter().filter_map(|feature| feature.geometry.as_ref()).map(|geometry| wkt::text(&feature_shape(geometry)) + "\n").collect::<String>().into_bytes())
}
