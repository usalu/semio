//! 📥️ puzzle5d ← glTF/GLB: the file becomes one new part whose mesh url carries the geometry.
use crate::standards::v1::subsets::any::io::assembly::part_object;
use crate::Puzzle5dSnapshot;

pub fn deserialize_bytes(bytes: &[u8]) -> Result<Puzzle5dSnapshot, semio_framework_diagnostic::TextError> {
    let part = part_object("part", bytes, &[]).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("puzzle5d←gltf: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    let mut snapshot = Puzzle5dSnapshot::default();
    snapshot.parts.try_push(part).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("puzzle5d←gltf: {}", error.reason), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    Ok(snapshot)
}
