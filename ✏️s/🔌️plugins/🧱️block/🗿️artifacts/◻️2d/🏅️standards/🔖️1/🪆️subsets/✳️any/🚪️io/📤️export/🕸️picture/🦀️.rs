//! 🕸️ A node kind as one picture: its presentation shape in the middle, every handle template as a small circle at its polar
//! placement, labelled with its handle kind. Every page export (svg, dxf, dwg, pdf, png) draws this picture; the sibling import
//! leaves read it back.

use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_artifact_stdio_semio_drawing::io::{diagram_drawing, SemioDiagram, SemioDiagramNode, SemioDiagramShape};
pub use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, DrawingNamedFamily, DrawingSourceTextMetadata, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_drawing_export::encode_drawing_reporting;
use semio_s_artifact_stdio_semio_drawing_pdf_export::encode_drawing_pdf_reporting;

/// 📏️ Drawing units per document unit, so a node of unit size is readable.
pub const DRAWING_SCALE: f64 = 100.0;
/// ⭕️ The radius of a handle marker in drawing units.
pub const HANDLE_MARKER_RADIUS: f64 = 6.0;

/// 🔵️ The drawn outline of the node kind in drawing units.
fn outline(snapshot: &Block2dSnapshot) -> SemioDiagramShape {
    let presentation = &snapshot.presentation;
    let reach = snapshot.handles.iter().map(|handle| handle.radius.abs()).fold(0.0, f64::max);
    let reach = if reach > 0.0 { reach } else { 1.0 };
    let rectangle = presentation.shape.as_deref() == Some("rectangle") || (presentation.shape.is_none() && presentation.width.is_some());
    if rectangle {
        SemioDiagramShape::Rectangle { width: presentation.width.unwrap_or(2.0 * reach) * DRAWING_SCALE, height: presentation.height.unwrap_or(2.0 * reach) * DRAWING_SCALE }
    } else {
        SemioDiagramShape::Circle { radius: presentation.radius.unwrap_or(reach) * DRAWING_SCALE }
    }
}

/// 🖼️ The page drawing of one node kind.
pub fn picture(snapshot: &Block2dSnapshot) -> SemioDrawingSnapshot {
    let kind = &snapshot.node_kind;
    let label = [&kind.label, &kind.name].into_iter().find(|text| !text.is_empty()).cloned();
    let node = SemioDiagramNode { id: "node".into(), x: 0.0, y: 0.0, shape: outline(snapshot), label };
    let handles = snapshot.handles.iter().enumerate().map(|(at, handle)| SemioDiagramNode {
        id: format!("handle-{at}"),
        x: handle.radius * handle.angle.cos() * DRAWING_SCALE,
        y: handle.radius * handle.angle.sin() * DRAWING_SCALE,
        shape: SemioDiagramShape::Circle { radius: HANDLE_MARKER_RADIUS },
        label: Some(handle.handle_kind.clone()),
    });
    diagram_drawing(&SemioDiagram { nodes: std::iter::once(node).chain(handles).collect(), links: Vec::new(), frames: Vec::new() })
}

/// 🩹️ What a picture of a node kind cannot hold.
pub fn picture_losses(snapshot: &Block2dSnapshot) -> Vec<Notice> {
    let styles = snapshot.handle_kinds.len() + usize::from(snapshot.presentation.color.is_some()) + usize::from(snapshot.presentation.icon_kind.is_some());
    let records = snapshot.compatibility.len() + snapshot.attributes.len() + snapshot.authors.len();
    let rows: [(usize, &str, &str, &str); 3] = [
        (snapshot.handles.len(), "handle-ids", "The picture keeps no ids for {count} handles.", "Das Bild speichert keine Ids für {count} Anschlüsse."),
        (styles, "kinds", "{count} handle kinds, colours or icons are not stored.", "{count} Anschlussarten, Farben oder Symbole werden nicht gespeichert."),
        (records, "records", "{count} compatibility rules, attributes and authors are not drawn.", "{count} Kompatibilitätsregeln, Attribute und Autoren werden nicht gezeichnet."),
    ];
    rows.into_iter().filter(|(count, ..)| *count > 0).map(|(count, code, en, de)| Notice::new(&format!("block2d.export.{code}"), &[("count", count.to_string())], en.replace("{count}", &count.to_string()), de.replace("{count}", &count.to_string()))).collect()
}

fn set_in_helvetica(node: &mut DrawNode) {
    match node {
        DrawNode::Text { metadata, .. } => *metadata = DrawingNamedFamily::new("Helvetica".into()).ok().map(|family| DrawingSourceTextMetadata { family: Some(family), size: None, transform: None }),
        DrawNode::Group { children, .. } => children.iter_mut().for_each(set_in_helvetica),
        _ => {}
    }
}

/// 📤️ The picture as SVG, DXF, DWG or PNG, with what it could not hold.
pub fn write_drawing(snapshot: &Block2dSnapshot, format: SemioDrawingFormat) -> Result<Noticed<Vec<u8>>, String> {
    let mut written = encode_drawing_reporting(&picture(snapshot), format)?;
    written.notices.splice(0..0, picture_losses(snapshot));
    Ok(written)
}

/// 📤️ The picture as a one-page vector PDF with real text.
pub fn write_pdf(snapshot: &Block2dSnapshot) -> Result<Noticed<Vec<u8>>, String> {
    let mut drawing = picture(snapshot);
    drawing.layers.iter_mut().for_each(|layer| set_in_helvetica(&mut layer.root));
    let mut written = encode_drawing_pdf_reporting(&drawing, "1.4")?;
    written.notices.splice(0..0, picture_losses(snapshot));
    Ok(written)
}
