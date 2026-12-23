//! 📤️ puzzle2d → png: the page drawing (`puzzle2d_board_drawing`) written as an anti-aliased PNG raster by `s.stdio.semio/v1/drawing`'s own writer.
//!
//! 🔖 `IoFidelity::Lossy`: a page drawing, not the document; what it cannot hold is reported as notices.
use crate::standards::v1::subsets::any::io::{puzzle2d_board_drawing, puzzle2d_picture_losses};
use crate::Puzzle2dSnapshot;
use semio_framework_diagnostic::notice::Noticed;
use {semio_s_artifact_stdio_semio_drawing_export::encode_drawing_reporting, semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat};

pub fn register() {}

pub fn serialize_reporting(snapshot: &Puzzle2dSnapshot) -> Result<Noticed<Vec<u8>>, semio_framework_diagnostic::TextError> {
    let mut written = encode_drawing_reporting(&puzzle2d_board_drawing(snapshot), SemioDrawingFormat::Png).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("puzzle2d→png: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    written.notices.splice(0..0, puzzle2d_picture_losses(snapshot));
    Ok(written)
}

pub fn serialize_bytes(snapshot: &Puzzle2dSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(serialize_reporting(snapshot)?.value)
}
