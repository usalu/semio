//! 📑️ Layout into the document hub: each page's text flow and pictures in paint order, a page break between pages. A story
//! threaded through several frames appears once, where its first shown frame is. The hub has no page geometry.
use std::collections::BTreeSet;

use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::Dialect;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_layout_layout_model::snapshot::page_projection::linked_picture;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, TextStory};
use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, DocImage, DocRun, DocStyle, RunStyle, SemioDocumentSnapshot};

use crate::interchange::{loss, InterchangeDiagnostic};
use crate::routes::{self, checkpoint, outcome, pack, shown_frames};

fn run_style(doc: &LayoutSnapshot, paragraph: Option<&str>, character: Option<&str>) -> RunStyle {
    let paragraph = paragraph.and_then(|id| doc.paragraph_styles.iter().find(|style| style.id == id));
    let character = character.and_then(|id| doc.character_styles.iter().find(|style| style.id == id));
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    RunStyle {
        bold: character.and_then(|style| style.font_weight).or_else(|| paragraph.map(|style| style.font_weight)).is_some_and(|weight| weight >= 600),
        italic: character.and_then(|style| style.italic).unwrap_or(false),
        underline: false,
        size: character.and_then(|style| style.font_size).or_else(|| paragraph.map(|style| style.font_size)),
        font: character.and_then(|style| style.font_family.clone()).or_else(|| paragraph.map(|style| style.font_family.clone())),
        color: character.and_then(|style| style.color).map(|[r, g, b, _]| format!("#{:02x}{:02x}{:02x}", channel(r), channel(g), channel(b))),
        link: None,
    }
}

/// 🔤️ One paragraph per line of the story, each split into runs where its style ranges change.
pub(crate) fn paragraphs(doc: &LayoutSnapshot, story: &TextStory) -> Vec<DocBlock> {
    let mut start = 0;
    story.content.split('\n').map(|line| {
        let end = start + line.len();
        let mut cuts = BTreeSet::from([start, end]);
        for run in &story.style_runs {
            for edge in [run.start, run.end] {
                let edge = edge as usize;
                if edge > start && edge < end && story.content.is_char_boundary(edge) {
                    cuts.insert(edge);
                }
            }
        }
        let cuts: Vec<usize> = cuts.into_iter().collect();
        let covering = |at: usize| story.style_runs.iter().find(|run| (run.start as usize) <= at && at < run.end as usize);
        let style_id = covering(start).or_else(|| story.style_runs.first()).and_then(|run| run.paragraph_style_id.clone());
        let runs = cuts.windows(2).map(|pair| {
            let run = covering(pair[0]);
            DocRun { text: story.content[pair[0]..pair[1]].to_string(), style: run_style(doc, run.and_then(|run| run.paragraph_style_id.as_deref()), run.and_then(|run| run.character_style_id.as_deref())) }
        }).collect();
        start = end + 1;
        DocBlock::Paragraph { style_id, runs }
    }).collect()
}

/// 📄️ The document of every page and what it does not carry.
pub fn layout_into_document(doc: &LayoutSnapshot) -> Result<(SemioDocumentSnapshot, Vec<InterchangeDiagnostic>), String> {
    let mut document = SemioDocumentSnapshot::default();
    let mut losses = vec![loss("layout.export.page-geometry", None)];
    let mut stories = BTreeSet::new();
    for (index, page) in doc.pages.iter().enumerate() {
        if index > 0 {
            document.blocks.push(DocBlock::PageBreak);
        }
        for frame in shown_frames(doc, page) {
            match frame.as_ref() {
                Frame::Text { story_id, .. } => {
                    let story = doc.stories.iter().find(|story| &story.id == story_id).ok_or_else(|| format!("layout export: missing story {story_id}"))?;
                    if stories.insert(story_id.clone()) {
                        document.blocks.extend(paragraphs(doc, story));
                    }
                }
                Frame::Image { link_id, bounds, .. } => {
                    let link = doc.links.iter().find(|link| &link.id == link_id);
                    match linked_picture(link) {
                        Some((mime, bytes)) => {
                            if !document.images.iter().any(|image| &image.id == link_id) {
                                document.images.push(DocImage { id: link_id.clone(), mime: mime.into(), bytes });
                            }
                            document.blocks.push(DocBlock::Image { image_id: link_id.clone(), alt: link.map(|link| link.path.clone()).unwrap_or_default(), width: Some(bounds.width), height: Some(bounds.height) });
                        }
                        None => losses.push(loss("layout.export.image-placeholder", Some(link_id))),
                    }
                }
                Frame::Rect { id, .. } => losses.push(loss("layout.export.shape-dropped", Some(id))),
                Frame::Card { id, .. } => losses.push(loss("layout.export.card-dropped", Some(id))),
            }
        }
    }
    document.styles = doc.paragraph_styles.iter().map(|style| DocStyle { id: style.id.clone(), name: style.name.clone(), based_on: None }).collect();
    Ok((document, losses))
}

pub struct LayoutIntoDocument;

impl Serializer<LayoutSnapshot> for LayoutIntoDocument {
    const INTO: Dialect = routes::DOCUMENT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &LayoutSnapshot, _children: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        checkpoint(control)?;
        let (document, losses) = layout_into_document(from).map_err(routes::refusal)?;
        Ok(outcome(pack(&document), losses))
    }
}
