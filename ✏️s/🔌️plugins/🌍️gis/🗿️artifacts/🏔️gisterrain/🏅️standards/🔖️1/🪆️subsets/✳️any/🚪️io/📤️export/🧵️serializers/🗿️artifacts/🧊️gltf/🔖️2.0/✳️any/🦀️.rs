//! 🏔️ gisterrain → gltf: the terrain surface as glTF 2.0 (y up, embedded buffer) or GLB, written by `s.stdio.semio/v1/mesh`'s own export leaf.
//!
//! 🔖 `IoFidelity::Lossy`: surface geometry in true metres only; [`export_notices`](crate::standards::v1::subsets::any::io::exchange::export_notices) lists what is left out.
use crate::standards::v1::subsets::any::io::exchange::export_bytes;
use crate::GisTerrainSnapshot;

pub fn register() {}

pub fn serialize_bytes(snapshot: &GisTerrainSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    export_bytes(snapshot, "gltf").map_err(|error| semio_framework_diagnostic::TextError::new(
        semio_framework_value::ValueRefusalKind::InvalidValue,
        format!("gisterrain→gltf: {error}"),
        semio_framework_diagnostic::TextSpan::at(1, 1),
    ))
}

/// 📦️ The same surface as one binary glTF container.
pub fn serialize_binary_bytes(snapshot: &GisTerrainSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    export_bytes(snapshot, "glb").map_err(|error| semio_framework_diagnostic::TextError::new(
        semio_framework_value::ValueRefusalKind::InvalidValue,
        format!("gisterrain→glb: {error}"),
        semio_framework_diagnostic::TextSpan::at(1, 1),
    ))
}
