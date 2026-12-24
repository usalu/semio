//! 🪄️ generation2d → pdf — the page drawing written as a one-page vector PDF 1.4 by `s.stdio.semio/v1/drawing`'s pdf leaf.
//!
//! 🔖 `IoFidelity::Lossy`: a page drawing, not the document.

use crate::export::writer::{ExportFormat, ExportSource, ExportedFile, Noticed, PageWriter};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;

/// 🧾️ The offered PDF row and its writer.
pub const PDF_EXPORT: ExportFormat = ExportFormat { id: "pdf", kind: "s.stdio.pdf@1.4", mime: "application/pdf", filename: "drawing.pdf", label: ["PDF Document", "PDF-Dokument"], source: ExportSource::Drawing(|| Box::new(PageWriter::new(encode))) };

fn encode(drawing: &SemioDrawingSnapshot) -> Result<Noticed<ExportedFile>, String> {
    let file = semio_s_artifact_stdio_semio_drawing_pdf_export::encode_drawing_pdf_reporting(drawing, "1.4")?;
    Ok(Noticed { value: ExportedFile::binary(file.value), notices: file.notices })
}

/// 🩹️ The file and what had to be adjusted to write it.
pub fn serialize_noticed(snapshot: &Generation2dSnapshot) -> Result<Noticed<Vec<u8>>, semio_framework_diagnostic::TextError> {
    PDF_EXPORT.serialize_noticed(snapshot)
}

/// 🔢️ The file bytes.
pub fn serialize_bytes(snapshot: &Generation2dSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(serialize_noticed(snapshot)?.value)
}
