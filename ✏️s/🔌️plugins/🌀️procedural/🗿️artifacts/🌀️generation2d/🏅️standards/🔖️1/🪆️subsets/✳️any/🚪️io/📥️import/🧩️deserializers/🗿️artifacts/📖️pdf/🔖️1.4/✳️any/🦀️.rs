//! 🪄️ generation2d ← pdf — the text of the page, read by `s.stdio.semio/v1/drawing`'s pdf leaf.

use semio_framework_diagnostic::notice::Noticed;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;

/// 🧊️ The drawing of the file and what it cannot carry.
pub fn decode_bytes(bytes: &[u8]) -> Result<Noticed<SemioDrawingSnapshot>, String> {
    let value = semio_s_artifact_stdio_semio_drawing_pdf_import::decode_drawing_pdf(bytes)?;
    let mut notices = Vec::new();
    crate::import::drawing::note(&mut notices, "pdf-text-only", "Only the text of a PDF page is read.", "Von einer PDF-Seite wird nur der Text gelesen.");
    Ok(Noticed { value, notices })
}
