//! 🪄️ generation2d ← dwg — read by `s.stdio.semio/v1/drawing`'s import leaf.

use semio_framework_diagnostic::notice::Noticed;
use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;

/// 🧊️ The drawing of the file and what it cannot carry.
pub fn decode_bytes(bytes: &[u8]) -> Result<Noticed<SemioDrawingSnapshot>, String> {
    semio_s_artifact_stdio_semio_drawing_import::decode_drawing(bytes, SemioDrawingFormat::Dwg)
}
