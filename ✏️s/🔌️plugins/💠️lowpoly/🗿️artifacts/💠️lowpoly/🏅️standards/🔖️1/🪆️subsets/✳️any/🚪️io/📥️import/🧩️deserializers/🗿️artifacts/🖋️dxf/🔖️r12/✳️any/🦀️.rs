//! 🔺️ lowpoly <- dxf
//!
//! `3DFACE`, `SOLID` and polyface or polygon meshes, one object of triangles per layer, coordinates as written. Every other entity has no surface and is
//! counted by [`scene_and_skipped`] so the editor can name it.
use crate::scene::{snapshot_from_scene, text_error, weld, Face, Scene, SceneError, SceneObject};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document;
use semio_s_artifact_stdio_dxf::DxfSnapshot;
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::dxf::v_r12::any::{dxf_skipped_entities, SemioMeshFromDxf};
use semio_plugin::ArtifactDeserializer;

pub fn register() {}

fn scene_of(from: &DxfSnapshot, stem: &str) -> Result<Scene, SceneError> {
    let mesh = semio_framework_async::poll::resolve_ready(SemioMeshFromDxf::deserialize(from)).map_err(|error| SceneError::unreadable(error.to_string()))?;
    let objects = mesh.meshes.into_iter().map(|mesh| {
        let mut object = SceneObject { name: if mesh.id == "0" { stem.to_string() } else { mesh.id }, ..SceneObject::default() };
        for primitive in mesh.primitives {
            let base = object.positions.len() as u32;
            object.positions.extend(primitive.positions.iter().map(|p| [p.x as f32, p.y as f32, p.z as f32]));
            object.faces.extend((0..primitive.positions.len() as u32 / 3).map(|t| Face::flat([0, 1, 2].map(|corner| base + t * 3 + corner))));
        }
        weld(&mut object);
        object
    });
    Ok(Scene { objects: objects.collect() })
}

/// 📥️ The scene of a DXF drawing and how often each entity kind without a surface occurs.
pub fn scene_and_skipped(bytes: &[u8], stem: &str) -> Result<(Scene, Vec<(String, usize)>), SceneError> {
    let text = std::str::from_utf8(bytes).map_err(|error| SceneError::unreadable(error.to_string()))?;
    let drawing = parse_dxf_document(text).map_err(SceneError::unreadable)?;
    Ok((scene_of(&drawing, stem)?, dxf_skipped_entities(&drawing)))
}

pub fn deserialize(from: &DxfSnapshot) -> Result<LowpolySnapshot, semio_framework_diagnostic::TextError> {
    snapshot_from_scene(scene_of(from, "DXF Mesh").map_err(text_error)?).map_err(text_error)
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<LowpolySnapshot, semio_framework_diagnostic::TextError> {
    snapshot_from_scene(scene_and_skipped(bytes, "DXF Mesh").map_err(text_error)?.0).map_err(text_error)
}
