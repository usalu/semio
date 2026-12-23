//! 🏔️ gisterrain → stl: the terrain surface as ASCII STL (z up), written by `s.stdio.semio/v1/mesh`'s own export leaf.
//!
//! 🔖 `IoFidelity::Lossy`: surface geometry in true metres only; [`export_notices`](crate::standards::v1::subsets::any::io::exchange::export_notices) lists what is left out.
use crate::standards::v1::subsets::any::io::exchange::export_bytes;
use crate::GisTerrainSnapshot;

pub fn register() {}

pub fn serialize_bytes(snapshot: &GisTerrainSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    export_bytes(snapshot, "stl").map_err(|error| semio_framework_diagnostic::TextError::new(
        semio_framework_value::ValueRefusalKind::InvalidValue,
        format!("gisterrain→stl: {error}"),
        semio_framework_diagnostic::TextSpan::at(1, 1),
    ))
}
