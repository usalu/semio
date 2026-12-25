//! 🔺️ lowpoly -> dwg
//!
//! Real DWG export: mesh vertices/faces (world space, fan-triangulated) go through
//! `mesh_to_dwg_drawing` -> `DwgSnapshot::from_drawing` -> `encode_dwg` (AC1024).
//!
//! 🔖 `IoFidelity::Lossy`: one polyface mesh of triangles — objects, names and paint do not survive.
use crate::scene::{export_objects, text_error, triangles_of, ExportOptions};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_plugin::MeshData;
use semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::dwg_to_bytes;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::mesh_to_dwg_drawing;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;

pub fn serialize(snapshot: &LowpolySnapshot) -> Result<DwgSnapshot, semio_framework_diagnostic::TextError> {
    serialize_snapshot(snapshot, &ExportOptions::default())
}

fn serialize_snapshot(snapshot: &LowpolySnapshot, options: &ExportOptions) -> Result<DwgSnapshot, semio_framework_diagnostic::TextError> {
    let mut mesh = MeshData::default();
    for object in export_objects(snapshot, &ExportOptions { apply_transforms: true, ..options.clone() }).map_err(text_error)? {
        let base = (mesh.positions.len() / 3) as u32;
        mesh.positions.extend(object.positions.iter().flatten());
        for face in &object.faces {
            for triple in triangles_of(&object.positions, face) {
                mesh.indices.extend(triple.map(|i| base + face.corners[i].vertex));
            }
        }
    }
    let drawing = mesh_to_dwg_drawing(&mesh).map_err(|e| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, e, semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    DwgSnapshot::from_drawing(&drawing).map_err(|e| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, e, semio_framework_diagnostic::TextSpan::at(1, 1)))
}

pub fn serialize_bytes(snapshot: &LowpolySnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    serialize_with(snapshot, &ExportOptions::default())
}

/// 📤️ The DWG file of the chosen objects, placed as `options` ask.
pub fn serialize_with(snapshot: &LowpolySnapshot, options: &ExportOptions) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    let snap = serialize_snapshot(snapshot, options)?;
    let drawing = snap.drawing.to_native().map_err(|e| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, e, semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    dwg_to_bytes(&drawing).map_err(|e| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, e, semio_framework_diagnostic::TextSpan::at(1, 1)))
}
