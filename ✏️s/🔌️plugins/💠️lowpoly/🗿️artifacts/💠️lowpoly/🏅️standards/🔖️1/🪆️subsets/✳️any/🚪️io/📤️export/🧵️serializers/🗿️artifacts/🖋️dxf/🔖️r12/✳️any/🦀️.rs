//! 🔺️ lowpoly -> dxf
//!
//! One `3DFACE` per triangle in world space, the object name as its layer.
//!
//! 🔖 `IoFidelity::Lossy`: positions and layer names only.
use crate::scene::{export_objects, text_error, triangles_of, ExportOptions};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology};
use semio_s_artifact_stdio_semio_mesh_export::encode_mesh;

pub fn register() {}

/// 📤️ The DXF file of the chosen objects, placed as `options` ask.
pub fn serialize_with(snapshot: &LowpolySnapshot, options: &ExportOptions) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    let meshes = export_objects(snapshot, &ExportOptions { apply_transforms: true, ..options.clone() })
        .map_err(text_error)?
        .into_iter()
        .map(|object| SemioMesh {
            id: object.name.clone(),
            primitives: vec![SemioPrimitive {
                id: object.name.clone(),
                topology: SemioTopology::Triangles,
                positions: object.positions.iter().map(|p| SemioPoint3 { x: f64::from(p[0]), y: f64::from(p[1]), z: f64::from(p[2]) }).collect(),
                normals: Vec::new(),
                uvs: Vec::new(),
                colors: Vec::new(),
                indices: object.faces.iter().flat_map(|face| triangles_of(&object.positions, face).into_iter().flat_map(|triple| triple.map(|i| face.corners[i].vertex))).collect(),
                material_id: None,
            }],
        })
        .collect();
    encode_mesh(&SemioMeshSnapshot { meshes, ..SemioMeshSnapshot::default() }, SemioMeshFormat::Dxf).map_err(|error| text_error(format!("lowpoly->dxf: {error}")))
}

pub fn serialize_bytes(snapshot: &LowpolySnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    serialize_with(snapshot, &ExportOptions::default())
}
