//! 🪄️ generation2d → dxf — the page drawing written as DXF R12 entities by `s.stdio.semio/v1/drawing`'s export leaf.
//!
//! 🔖 `IoFidelity::Lossy`: a page drawing, not the document.

use crate::export::writer::{ExportFormat, ExportSource, ExportedFile, Noticed, PageWriter};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;
use semio_s_artifact_stdio_semio_drawing_export::encode_drawing_reporting;

/// 🧾️ The offered DXF row and its writer.
pub const DXF_EXPORT: ExportFormat = ExportFormat { id: "dxf", kind: "s.stdio.dxf@r12", mime: "image/vnd.dxf", filename: "drawing.dxf", label: ["DXF Drawing", "DXF-Zeichnung"], source: ExportSource::Drawing(|| Box::new(PageWriter::new(encode))) };

fn encode(drawing: &SemioDrawingSnapshot) -> Result<Noticed<ExportedFile>, String> {
    let file = encode_drawing_reporting(drawing, SemioDrawingFormat::Dxf)?;
    Ok(Noticed { value: ExportedFile::text(String::from_utf8(file.value).map_err(|error| error.to_string())?), notices: file.notices })
}

/// 🩹️ The file and what had to be adjusted to write it.
pub fn serialize_noticed(snapshot: &Generation2dSnapshot) -> Result<Noticed<Vec<u8>>, semio_framework_diagnostic::TextError> {
    DXF_EXPORT.serialize_noticed(snapshot)
}

/// 🔢️ The file bytes.
pub fn serialize_bytes(snapshot: &Generation2dSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(serialize_noticed(snapshot)?.value)
}
