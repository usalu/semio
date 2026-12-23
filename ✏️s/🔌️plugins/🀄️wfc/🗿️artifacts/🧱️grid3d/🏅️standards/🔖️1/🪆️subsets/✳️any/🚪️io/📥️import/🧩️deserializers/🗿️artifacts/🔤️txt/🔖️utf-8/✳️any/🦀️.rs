//! 🔤️ grid3d ← `s.stdio.txt@utf-8` — the exact inverse of the txt export leaf.
use crate::schema::snapshot::Grid3dSnapshot;
use semio_s_artifact_stdio_txt::TxtSnapshot;

pub fn deserialize(from: &TxtSnapshot) -> Result<Grid3dSnapshot, semio_framework_diagnostic::TextError> {
    <Grid3dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&from.to_body())
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<Grid3dSnapshot, semio_framework_diagnostic::TextError> {
    let text = std::str::from_utf8(bytes).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("grid3d←txt: not valid utf-8: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    deserialize(&TxtSnapshot::from_body(text))
}
