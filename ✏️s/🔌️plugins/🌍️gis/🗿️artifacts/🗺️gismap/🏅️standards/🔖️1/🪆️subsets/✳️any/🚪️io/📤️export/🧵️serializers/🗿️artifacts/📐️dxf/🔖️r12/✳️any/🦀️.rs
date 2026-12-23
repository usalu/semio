//! 🗺️ gismap → dxf — the map's world drawing (`gis_map_snapshot_to_world_drawing`: every vertex its own
//! `lon`/`lat`, positions as circles of `GIS_WORLD_MARKER_RADIUS`) written as DXF R12 entities by
//! `s.stdio.semio/v1/drawing`'s own export leaf; the sibling import leaf reads it back.
//!
//! 🔖 `IoFidelity::Lossy`: geometry survives feature for feature, feature ids and payloads beyond
//! geometry do not.
use crate::standards::v1::subsets::any::schema::drawing_bridge::gis_map_snapshot_to_world_drawing;
use crate::GisMapSnapshot;
use {semio_s_artifact_stdio_semio_drawing_export::encode_world_drawing, semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat};

pub fn register() {}

pub fn serialize_bytes(snapshot: &GisMapSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    encode_world_drawing(&gis_map_snapshot_to_world_drawing(snapshot), SemioDrawingFormat::Dxf).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("gismap→dxf: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))
}
