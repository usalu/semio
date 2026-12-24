//! 📽️ Layout into the presentation hub: one slide per page in page order, text and pictures at their frames' positions in
//! points. Slides have no size of their own and their frames no rotation.
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::Dialect;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_layout_layout_model::snapshot::page_projection::linked_picture;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, LayoutBounds};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_presentation::schema::snapshot::{SemioPresentationSnapshot, Slide, SlideFrame, SlidePictureImage, SlideShape};

use crate::export::serializers::artifacts::semio::v1::document::paragraphs;
use crate::interchange::{loss, InterchangeDiagnostic};
use crate::routes::{self, checkpoint, outcome, pack, shown_frames};

fn slide_frame(bounds: &LayoutBounds) -> SlideFrame {
    SlideFrame { origin: SemioPoint2 { x: bounds.x, y: bounds.y }, width: bounds.width, height: bounds.height }
}

/// 🎞️ The slides of every page and what they do not carry.
pub fn layout_into_presentation(doc: &LayoutSnapshot) -> Result<(SemioPresentationSnapshot, Vec<InterchangeDiagnostic>), String> {
    let mut presentation = SemioPresentationSnapshot::default();
    let mut losses = vec![loss("layout.export.page-geometry", None)];
    for page in &doc.pages {
        let mut shapes = Vec::new();
        for frame in shown_frames(doc, page) {
            let shape = match frame.as_ref() {
                Frame::Text { story_id, bounds, .. } => {
                    let story = doc.stories.iter().find(|story| &story.id == story_id).ok_or_else(|| format!("layout export: missing story {story_id}"))?;
                    Some(SlideShape::TextBox { frame: slide_frame(bounds), blocks: paragraphs(doc, story) })
                }
                Frame::Image { link_id, bounds, .. } => match linked_picture(doc.links.iter().find(|link| &link.id == link_id)) {
                    Some((mime, bytes)) => Some(SlideShape::Picture { frame: slide_frame(bounds), image: SlidePictureImage { asset_id: link_id.clone(), mime: mime.into(), bytes } }),
                    None => {
                        losses.push(loss("layout.export.image-placeholder", Some(link_id)));
                        None
                    }
                },
                Frame::Rect { id, .. } => {
                    losses.push(loss("layout.export.shape-dropped", Some(id)));
                    None
                }
                Frame::Card { id, .. } => {
                    losses.push(loss("layout.export.card-dropped", Some(id)));
                    None
                }
            };
            if let Some(shape) = shape {
                if frame.bounds().rotation != 0.0 {
                    losses.push(loss("layout.export.rotation-dropped", Some(frame.id())));
                }
                shapes.push(shape);
            }
        }
        presentation.slides.push(Slide { id: page.id.clone(), layout_id: None, shapes, notes: Vec::new() });
    }
    Ok((presentation, losses))
}

pub struct LayoutIntoPresentation;

impl Serializer<LayoutSnapshot> for LayoutIntoPresentation {
    const INTO: Dialect = routes::PRESENTATION;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &LayoutSnapshot, _children: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        checkpoint(control)?;
        let (presentation, losses) = layout_into_presentation(from).map_err(routes::refusal)?;
        Ok(outcome(pack(&presentation), losses))
    }
}
