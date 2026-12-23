//! 🗺️ gismap ← txt — the body of a `s.stdio.txt` carrier parsed as this artifact's own DSL, the
//! inverse of the sibling export leaf (`IoFidelity::Exact`).
use crate::GisMapSnapshot;
use semio_s_artifact_stdio_txt_schema::TxtSnapshot;

pub fn register() {}

pub fn deserialize(from: &TxtSnapshot) -> Result<GisMapSnapshot, semio_framework_diagnostic::TextError> {
    deserialize_bytes(from.to_body().as_bytes())
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<GisMapSnapshot, semio_framework_diagnostic::TextError> {
    let text = crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::utf8_source("gismap←txt", bytes)?;
    crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::checked_import("gismap←txt", <GisMapSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?)
}
