//! 📤️ block2d → png: the node kind's page drawing. `IoFidelity::Lossy`; what it cannot hold is reported as notices.
use crate::picture::write_drawing;
use semio_framework_diagnostic::notice::Noticed;
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;

pub fn serialize_reporting(snapshot: &Block2dSnapshot) -> Result<Noticed<Vec<u8>>, String> {
    write_drawing(snapshot, SemioDrawingFormat::Png)
}
