//! 💠️ lowpoly -> png — a shaded isometric picture of the model: every object's world-space n-gons
//! (`export_objects`, triangulated) become one `s.stdio.semio/v1/mesh` painted by that subset's own
//! view leaf. Lowpoly is y-up and the view is z-up, so `(x, y, z)` is drawn as `(x, -z, y)`.
//!
//! 🔖 `IoFidelity::Lossy`: a picture, not the model — there is no png import.
use crate::scene::{export_objects, text_error, triangles_of, ExportOptions, UpAxis};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use {semio_s_artifact_stdio_semio_mesh_export::encode_mesh, semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology};

pub fn serialize_bytes(snapshot: &LowpolySnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    let meshes = export_objects(snapshot, &ExportOptions { apply_transforms: true, up_axis: UpAxis::Z, ..Default::default() })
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
    encode_mesh(&SemioMeshSnapshot { meshes, ..SemioMeshSnapshot::default() }, SemioMeshFormat::Png).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("lowpoly->png: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))
}
