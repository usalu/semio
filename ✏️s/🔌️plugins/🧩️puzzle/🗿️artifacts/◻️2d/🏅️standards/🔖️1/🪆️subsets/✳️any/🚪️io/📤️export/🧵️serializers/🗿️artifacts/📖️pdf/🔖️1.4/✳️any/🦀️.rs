//! 📤️ puzzle2d → pdf: the page drawing (`puzzle2d_board_drawing`) written as a one-page vector PDF 1.4 by
//! `s.stdio.semio/v1/drawing`'s own pdf leaf. Labels are set in Helvetica, so they stay real, searchable and re-readable text.
//!
//! 🔖 `IoFidelity::Lossy`: a page drawing, not the document; what it cannot hold is reported as notices.
use crate::standards::v1::subsets::any::io::{puzzle2d_board_drawing, puzzle2d_picture_losses};
use crate::Puzzle2dSnapshot;
use semio_framework_diagnostic::notice::Noticed;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, DrawingNamedFamily, DrawingSourceTextMetadata};
use semio_s_artifact_stdio_semio_drawing_pdf_export::encode_drawing_pdf_reporting;

pub fn register() {}

fn set_in_helvetica(node: &mut DrawNode) {
    match node {
        DrawNode::Text { metadata, .. } => *metadata = DrawingNamedFamily::new("Helvetica".into()).ok().map(|family| DrawingSourceTextMetadata { family: Some(family), size: None, transform: None }),
        DrawNode::Group { children, .. } => children.iter_mut().for_each(set_in_helvetica),
        _ => {}
    }
}

pub fn serialize_reporting(snapshot: &Puzzle2dSnapshot) -> Result<Noticed<Vec<u8>>, semio_framework_diagnostic::TextError> {
    let mut drawing = puzzle2d_board_drawing(snapshot);
    drawing.layers.iter_mut().for_each(|layer| set_in_helvetica(&mut layer.root));
    let mut written = encode_drawing_pdf_reporting(&drawing, "1.4").map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("puzzle2d→pdf: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    written.notices.splice(0..0, puzzle2d_picture_losses(snapshot));
    Ok(written)
}

pub fn serialize_bytes(snapshot: &Puzzle2dSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(serialize_reporting(snapshot)?.value)
}
