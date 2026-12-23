//! 🏔️ gisterrain → dwg: the terrain surface as a DWG polyface mesh, written by `s.stdio.semio/v1/mesh`'s own export leaf.
//!
//! 🔖 `IoFidelity::Lossy`: surface geometry in true metres only; [`export_notices`](crate::standards::v1::subsets::any::io::exchange::export_notices) lists what is left out.
use crate::standards::v1::subsets::any::io::exchange::export_bytes;
use crate::GisTerrainSnapshot;

pub fn register() {}

pub fn serialize_bytes(snapshot: &GisTerrainSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    export_bytes(snapshot, "dwg").map_err(|error| semio_framework_diagnostic::TextError::new(
        semio_framework_value::ValueRefusalKind::InvalidValue,
        format!("gisterrain→dwg: {error}"),
        semio_framework_diagnostic::TextSpan::at(1, 1),
    ))
}
