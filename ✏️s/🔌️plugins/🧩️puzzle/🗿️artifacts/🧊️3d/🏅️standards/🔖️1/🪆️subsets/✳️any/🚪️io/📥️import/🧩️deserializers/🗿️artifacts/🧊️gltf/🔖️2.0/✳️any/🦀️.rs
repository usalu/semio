//! 📥️ puzzle3d ← glTF/GLB: the file becomes one new object whose mesh url carries the geometry.
use crate::assembly::part_object;
use semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot;

pub fn deserialize_bytes(bytes: &[u8]) -> Result<Puzzle3dSnapshot, semio_framework_diagnostic::TextError> {
    let object = part_object("part", bytes, &[]).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("puzzle3d←gltf: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    Ok(Puzzle3dSnapshot { objects: vec![object], ..Puzzle3dSnapshot::default() })
}
