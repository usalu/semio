//! 🪄️ generation2d → dwg — the page drawing written as a binary DWG by `s.stdio.semio/v1/drawing`'s export leaf.
//!
//! 🔖 `IoFidelity::Lossy`: a page drawing, not the document.

use crate::export::writer::{ExportFormat, ExportSource, ExportedFile, Noticed, PageWriter};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;
use semio_s_artifact_stdio_semio_drawing_export::encode_drawing_reporting;

/// 🧾️ The offered DWG row and its writer.
pub const DWG_EXPORT: ExportFormat = ExportFormat { id: "dwg", kind: "s.stdio.dwg@ac1018", mime: "image/vnd.dwg", filename: "drawing.dwg", label: ["DWG Drawing", "DWG-Zeichnung"], source: ExportSource::Drawing(|| Box::new(PageWriter::new(encode))) };

fn encode(drawing: &SemioDrawingSnapshot) -> Result<Noticed<ExportedFile>, String> {
    let file = encode_drawing_reporting(drawing, SemioDrawingFormat::Dwg)?;
    Ok(Noticed { value: ExportedFile::binary(file.value), notices: file.notices })
}

/// 🩹️ The file and what had to be adjusted to write it.
pub fn serialize_noticed(snapshot: &Generation2dSnapshot) -> Result<Noticed<Vec<u8>>, semio_framework_diagnostic::TextError> {
    DWG_EXPORT.serialize_noticed(snapshot)
}

/// 🔢️ The file bytes.
pub fn serialize_bytes(snapshot: &Generation2dSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(serialize_noticed(snapshot)?.value)
}
