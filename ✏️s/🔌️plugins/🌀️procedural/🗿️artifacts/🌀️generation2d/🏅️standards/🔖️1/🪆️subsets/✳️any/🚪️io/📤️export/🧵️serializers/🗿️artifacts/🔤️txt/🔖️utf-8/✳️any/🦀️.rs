//! 🪄️ generation2d → txt — `s.stdio.txt` is a carrier: its body is this artifact's own canonical DSL text,
//! verbatim, so the hop is `IoFidelity::Exact`.
use crate::export::writer::{ExportFormat, ExportSource, ExportedFile, Noticed};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;

/// 🧾️ The offered text row: the document's canonical DSL.
pub const TXT_EXPORT: ExportFormat = ExportFormat { id: "txt", kind: "s.stdio.txt@utf-8", mime: "text/plain", filename: "generator.txt", label: ["Text Document", "Textdokument"], source: ExportSource::Document(write) };

fn write(snapshot: &Generation2dSnapshot) -> Result<Noticed<ExportedFile>, String> {
    let bytes = serialize_bytes(snapshot).map_err(|error| error.to_string())?;
    Ok(Noticed::plain(ExportedFile::text(String::from_utf8(bytes).map_err(|error| error.to_string())?)))
}

pub fn serialize_bytes(from: &Generation2dSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(<Generation2dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(from).into_bytes())
}
