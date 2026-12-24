//! 🏔️ gisterrain → png: a picture of the drawn surface, vertical exaggeration included, rendered by `s.stdio.semio/v1/mesh`'s own export leaf.
use crate::standards::v1::subsets::any::io::exchange::export_bytes;
use crate::GisTerrainSnapshot;

pub fn register() {}

pub fn serialize_bytes(snapshot: &GisTerrainSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    export_bytes(snapshot, "png").map_err(|error| semio_framework_diagnostic::TextError::new(
        semio_framework_value::ValueRefusalKind::InvalidValue,
        format!("gisterrain→png: {error}"),
        semio_framework_diagnostic::TextSpan::at(1, 1),
    ))
}
