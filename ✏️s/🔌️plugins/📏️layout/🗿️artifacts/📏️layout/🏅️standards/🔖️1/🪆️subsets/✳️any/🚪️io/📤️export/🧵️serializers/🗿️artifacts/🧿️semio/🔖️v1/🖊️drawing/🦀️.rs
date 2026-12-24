//! 🖊️ Layout into the drawing hub: the page scene with its cards drawn, one layer per page in page order, y-down in points.
//! Each page layer opens with an invisible `page-boundary` rectangle of the page's size and each text group with an invisible
//! `frame-bounds` rectangle of its frame's size, so the pages and frames can be read back.
use std::collections::BTreeMap;

use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::Dialect;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, ParagraphStyle};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioRgba};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, DrawStyle, DrawingSourceTextMetadata, DrawingSourceTextSize, PathSegment, SemioDrawingSnapshot};

use crate::card_scene;
use crate::interchange::{export_losses, loss, InterchangeDiagnostic};
use crate::routes::{self, checkpoint, outcome, pack, refusal, shown_frames};
use crate::vector_scene::drawing_snapshot;

pub const PAGE_BOUNDARY: &str = "page-boundary";
pub const FRAME_BOUNDS: &str = "frame-bounds";

fn rectangle(x: f64, y: f64, width: f64, height: f64, style: &str) -> DrawNode {
    let at = |x, y| SemioPoint2 { x, y };
    DrawNode::Path {
        segments: vec![
            PathSegment::MoveTo { to: at(x, y) },
            PathSegment::LineTo { to: at(x + width, y) },
            PathSegment::LineTo { to: at(x + width, y + height) },
            PathSegment::LineTo { to: at(x, y + height) },
            PathSegment::Close,
        ],
        style: Some(style.into()),
    }
}

/// 🔤️ The paragraph style that sizes each text frame, by the scene's style name of the frame.
fn text_frames(doc: &LayoutSnapshot) -> BTreeMap<String, (f64, f64, Option<&ParagraphStyle>)> {
    let mut frames = BTreeMap::new();
    for page in &doc.pages {
        for frame in shown_frames(doc, page) {
            let Frame::Text { id, story_id, bounds, .. } = frame.as_ref() else { continue };
            let paragraph = doc.stories.iter().find(|story| &story.id == story_id).and_then(|story| story.style_runs.first()).and_then(|run| run.paragraph_style_id.as_ref()).and_then(|id| doc.paragraph_styles.iter().find(|style| &style.id == id));
            frames.insert(format!("frame-{}-{id}", page.id), (bounds.width, bounds.height, paragraph));
        }
    }
    frames
}

fn annotate(node: &mut DrawNode, frames: &BTreeMap<String, (f64, f64, Option<&ParagraphStyle>)>) -> Result<(), String> {
    let DrawNode::Group { children, .. } = node else { return Ok(()) };
    let Some(&(width, height, paragraph)) = children.iter().find_map(|child| match child {
        DrawNode::Text { style: Some(style), .. } => frames.get(style),
        _ => None,
    }) else {
        return children.iter_mut().try_for_each(|child| annotate(child, frames));
    };
    let size = DrawingSourceTextSize::unitless(paragraph.map_or(12.0, |style| style.font_size)).map_err(|error| error.to_string())?;
    for child in children.iter_mut() {
        if let DrawNode::Text { metadata, .. } = child {
            *metadata = Some(DrawingSourceTextMetadata { family: None, size: Some(size.clone()), transform: None });
        }
    }
    children.insert(0, rectangle(-width * 0.5, -height * 0.5, width, height, FRAME_BOUNDS));
    Ok(())
}

/// 🖼️ The drawing of every page and what it does not carry.
pub fn layout_into_drawing(doc: &LayoutSnapshot, mut proceed: impl FnMut() -> bool) -> Result<(SemioDrawingSnapshot, Vec<InterchangeDiagnostic>), String> {
    let drawings = card_scene::CardDrawings::default();
    let mut next = 0;
    loop {
        if !proceed() {
            return Err("layout.export.cancelled".into());
        }
        if card_scene::prepare_one(doc, &mut next, &drawings) {
            break;
        }
    }
    let mut drawing = drawing_snapshot(card_scene::layout_drawing_scene(doc, &drawings, false)?, &crate::text_typography(doc));
    let frames = text_frames(doc);
    for (layer, page) in drawing.layers.iter_mut().zip(&doc.pages) {
        annotate(&mut layer.root, &frames)?;
        if let DrawNode::Group { children, .. } = &mut layer.root {
            children.insert(0, rectangle(0.0, 0.0, page.width, page.height, PAGE_BOUNDARY));
        }
    }
    let white = SemioRgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
    drawing.styles.extend([PAGE_BOUNDARY, FRAME_BOUNDS].map(|name| DrawStyle { name: name.into(), fill: Some(white), opacity: Some(0.0), ..DrawStyle::default() }));
    let mut losses = vec![loss("layout.export.trace", None)];
    losses.extend(export_losses(doc, "svg"));
    if doc.spreads.len() > 1 {
        losses.push(loss("layout.export.spreads-flattened", None));
    }
    Ok((drawing, losses))
}

pub struct LayoutIntoDrawing;

impl Serializer<LayoutSnapshot> for LayoutIntoDrawing {
    const INTO: Dialect = routes::DRAWING;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &LayoutSnapshot, _children: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        checkpoint(control)?;
        let (drawing, losses) = layout_into_drawing(from, || control.checkpoint().is_ok()).map_err(refusal)?;
        Ok(outcome(pack(&drawing), losses))
    }
}
