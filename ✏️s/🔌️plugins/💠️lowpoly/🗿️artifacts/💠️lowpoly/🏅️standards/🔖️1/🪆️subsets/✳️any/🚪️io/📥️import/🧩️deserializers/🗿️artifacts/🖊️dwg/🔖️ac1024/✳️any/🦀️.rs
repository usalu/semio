//! 🔺️ lowpoly <- dwg
//!
//! Geometry over the real `decode_dwg` / `dwg_drawing_to_mesh` pipeline: polyface-mesh entities
//! become one lowpoly object of triangles.
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use crate::scene::{snapshot_from_scene, text_error, weld, Face, Scene, SceneError, SceneObject};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::decode_dwg;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::{dwg_drawing_to_mesh, dwg_entities_to_mesh};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;

fn scene_of(from: &DwgSnapshot, stem: &str) -> Result<Scene, SceneError> {
    let drawing = from.drawing.to_native().map_err(|error| SceneError::unreadable(format!("{error}")))?;
    let mesh = dwg_drawing_to_mesh(&drawing).map_err(|error| SceneError::unreadable(format!("{error}")))?;
    if mesh.indices.len() < 3 || mesh.positions.len() < 9 {
        return Err(SceneError::new(LowpolyFaultKind::MediaEmpty, "the drawing holds no polyface mesh"));
    }
    let mut object = SceneObject { name: stem.to_string(), ..SceneObject::default() };
    object.positions = mesh.positions.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    object.faces = mesh.indices.chunks_exact(3).map(|t| Face::flat([t[0], t[1], t[2]])).collect();
    weld(&mut object);
    Ok(Scene { objects: vec![object] })
}

/// 📥️ The scene of a DWG drawing.
pub fn scene(bytes: &[u8], stem: &str) -> Result<Scene, SceneError> {
    scene_of(&decode_dwg(bytes).map_err(|error| SceneError::unreadable(format!("{error}")))?, stem)
}

/// 🕳️ How many entities of the drawing carry no surface.
pub fn skipped(bytes: &[u8]) -> Result<Vec<(String, usize)>, SceneError> {
    let unreadable = |error: String| SceneError::unreadable(error);
    let drawing = decode_dwg(bytes).map_err(|error| unreadable(error.to_string()))?.drawing.to_native().map_err(|error| unreadable(error.to_string()))?;
    let count = drawing.entities.iter().filter(|entity| dwg_entities_to_mesh([*entity]).is_ok_and(|mesh| mesh.indices.is_empty())).count();
    Ok((count > 0).then(|| ("DWG".to_string(), count)).into_iter().collect())
}

pub fn deserialize(from: &DwgSnapshot) -> Result<LowpolySnapshot, semio_framework_diagnostic::TextError> {
    snapshot_from_scene(scene_of(from, "DWG Mesh").map_err(text_error)?).map_err(text_error)
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<LowpolySnapshot, semio_framework_diagnostic::TextError> {
    snapshot_from_scene(scene(bytes, "DWG Mesh").map_err(text_error)?).map_err(text_error)
}
