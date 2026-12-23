//! 🔺️ lowpoly <- stl
//!
//! STL, ASCII or binary picked by content. Triangles are welded on bit-identical positions into one object named after the file; truncated files are refused.
use crate::scene::{snapshot_from_scene, text_error, weld, Face, Scene, SceneError, SceneObject};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_stdio_stl::engine::{decode_stl_ascii, decode_stl_binary};
use semio_s_artifact_stdio_stl::StlSnapshot;

fn scene_of(from: &StlSnapshot, stem: &str) -> Scene {
    let mut object = SceneObject { name: stem.to_string(), ..SceneObject::default() };
    for triangle in &from.triangles {
        let base = object.positions.len() as u32;
        object.positions.extend(triangle.vertices.iter().map(|v| v.map(|value| value as f32)));
        object.faces.push(Face::flat(base..base + 3));
    }
    weld(&mut object);
    Scene { objects: vec![object] }
}

fn binary_length(bytes: &[u8]) -> Option<usize> {
    let count = bytes.get(80..84)?;
    (u32::from_le_bytes([count[0], count[1], count[2], count[3]]) as usize).checked_mul(50)?.checked_add(84)
}

fn decode(bytes: &[u8]) -> Result<StlSnapshot, SceneError> {
    let framed = binary_length(bytes);
    if framed != Some(bytes.len()) {
        if let Ok(text) = std::str::from_utf8(bytes) {
            if text.trim_start().starts_with("solid") {
                if !text.contains("endsolid") {
                    return Err(SceneError::unreadable("ASCII STL ends before 'endsolid'"));
                }
                return decode_stl_ascii(text.trim_start()).map_err(SceneError::unreadable);
            }
        }
    }
    if framed.is_none_or(|length| length > bytes.len()) {
        return Err(SceneError::unreadable("binary STL is shorter than its facet count"));
    }
    decode_stl_binary(bytes).map_err(SceneError::unreadable)
}

/// 📥️ The scene of an STL file.
pub fn scene(bytes: &[u8], stem: &str) -> Result<Scene, SceneError> {
    Ok(scene_of(&decode(bytes)?, stem))
}

pub fn deserialize(from: &StlSnapshot) -> Result<LowpolySnapshot, semio_framework_diagnostic::TextError> {
    let name = Some(from.solid_name.trim()).filter(|name| !name.is_empty()).unwrap_or("STL Mesh");
    snapshot_from_scene(scene_of(from, name)).map_err(text_error)
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<LowpolySnapshot, semio_framework_diagnostic::TextError> {
    deserialize(&decode(bytes).map_err(text_error)?)
}
