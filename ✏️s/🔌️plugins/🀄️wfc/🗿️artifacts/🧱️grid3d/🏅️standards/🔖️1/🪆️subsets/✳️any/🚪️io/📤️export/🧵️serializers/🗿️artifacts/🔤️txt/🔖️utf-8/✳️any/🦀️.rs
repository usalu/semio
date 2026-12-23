//! 🔤️ grid3d → `s.stdio.txt@utf-8` — the document's own `.grid3d` DSL text, losslessly.
//!
//! This artifact's native serialization already is UTF-8 text (`ArtifactDsl::print_dsl`).
use crate::schema::snapshot::Grid3dSnapshot;
use semio_s_artifact_stdio_txt::TxtSnapshot;

pub fn serialize(snapshot: &Grid3dSnapshot) -> Result<TxtSnapshot, semio_framework_diagnostic::TextError> {
    Ok(TxtSnapshot::from_body(&<Grid3dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(snapshot)))
}

pub fn serialize_bytes(snapshot: &Grid3dSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(serialize(snapshot)?.to_body().into_bytes())
}
