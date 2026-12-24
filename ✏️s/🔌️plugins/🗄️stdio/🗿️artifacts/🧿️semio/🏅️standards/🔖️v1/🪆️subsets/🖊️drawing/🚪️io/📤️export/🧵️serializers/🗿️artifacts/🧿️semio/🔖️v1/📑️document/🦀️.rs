//! 📑️ `s.stdio.semio/v1/drawing` → `document`: the painted drawing embedded as one figure whose alternative text is the drawing's own words.

use crate::serializers::artifacts::semio::v1::image::drawing_to_image;
use semio_framework_diagnostic::notice::Noticed;
use semio_s_artifact_stdio_semio_document::schema::snapshot::SemioDocumentSnapshot;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_image_export::serializers::artifacts::semio::v1::document::figure_document;

fn words(node: &DrawNode, out: &mut Vec<String>) {
    match node {
        DrawNode::Text { value, .. } => out.push(value.clone()),
        DrawNode::Group { children, .. } => children.iter().for_each(|child| words(child, out)),
        _ => {}
    }
}

/// 🖼️ A one-figure document of `drawing`.
pub fn drawing_to_document(drawing: &SemioDrawingSnapshot) -> Result<Noticed<SemioDocumentSnapshot>, String> {
    let painted = drawing_to_image(drawing)?;
    let mut alt = Vec::new();
    drawing.layers.iter().filter(|layer| layer.visible).for_each(|layer| words(&layer.root, &mut alt));
    let mut document = figure_document(&painted.value, alt.join(" "))?;
    document.notices.splice(0..0, painted.notices);
    Ok(document)
}
