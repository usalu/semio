//! 🗺️ gismap ← dwg — a DWG file read by `s.stdio.semio/v1/drawing`'s own import leaf, then taken as
//! world geometry (`gis_map_snapshot_from_drawing`): circles become positions, closed paths regions,
//! open paths routes, coordinates read as `lon`/`lat`.
//!
//! 🔖 `IoFidelity::Lossy`: text, hatches and blocks carry no map feature; feature ids are assigned.
use crate::standards::v1::subsets::any::schema::drawing_bridge::gis_map_snapshot_from_drawing;
use crate::GisMapSnapshot;
use {semio_s_artifact_stdio_semio_drawing_import::decode_world_drawing, semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat};

pub fn register() {}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<GisMapSnapshot, semio_framework_diagnostic::TextError> {
    let drawing = decode_world_drawing(crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::bounded_source("gismap←dwg", bytes)?, SemioDrawingFormat::Dwg).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("gismap←dwg: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::checked_import("gismap←dwg", gis_map_snapshot_from_drawing(&drawing))
}
