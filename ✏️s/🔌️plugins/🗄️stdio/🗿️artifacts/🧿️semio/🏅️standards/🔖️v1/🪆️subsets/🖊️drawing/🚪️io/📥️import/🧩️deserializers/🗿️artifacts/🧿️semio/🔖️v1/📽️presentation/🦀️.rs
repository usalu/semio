//! 📽️ `s.stdio.semio/v1/presentation` → `drawing`: one page per slide. A presentation whose shapes reach beyond
//! 100 000 units is read as EMU (12 700 per point, the pptx unit); otherwise its units are kept.

use crate::deserializers::artifacts::semio::v1::pages::{frame, line_height, paged_drawing, text, wrap};
use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_document::schema::snapshot::DocBlock;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_presentation::schema::snapshot::{SemioPresentationSnapshot, SlideFrame, SlideShape};

const EMU_PER_POINT: f64 = 12_700.0;
const EMU_THRESHOLD: f64 = 100_000.0;
const DEFAULT_WIDTH: f64 = 960.0;
const DEFAULT_HEIGHT: f64 = 540.0;
const BODY: f64 = 18.0;

fn frame_of(shape: &SlideShape) -> &SlideFrame {
    match shape {
        SlideShape::TextBox { frame, .. } | SlideShape::Picture { frame, .. } | SlideShape::Table { frame, .. } | SlideShape::Placeholder { frame, .. } => frame,
    }
}

fn plain(blocks: &[DocBlock], out: &mut Vec<String>) {
    for block in blocks {
        match block {
            DocBlock::Paragraph { runs, .. } | DocBlock::Heading { runs, .. } => out.push(runs.iter().map(|run| run.text.as_str()).collect()),
            DocBlock::Code { text, .. } => out.push(text.clone()),
            DocBlock::Quote { blocks } => plain(blocks, out),
            DocBlock::List { items, .. } => items.iter().for_each(|item| plain(&item.blocks, out)),
            _ => {}
        }
    }
}

fn block_text(blocks: &[DocBlock], x: f64, y: f64, width: f64, out: &mut Vec<DrawNode>) {
    let mut paragraphs = Vec::new();
    plain(blocks, &mut paragraphs);
    for (index, line) in paragraphs.iter().flat_map(|paragraph| wrap(paragraph, BODY, width)).enumerate() {
        out.push(text(&line, x, y + BODY + index as f64 * line_height(BODY), BODY, None));
    }
}

/// 🎞️ The slides of `presentation` as pages.
pub fn presentation_to_drawing(presentation: &SemioPresentationSnapshot) -> Noticed<SemioDrawingSnapshot> {
    let reach = presentation.slides.iter().flat_map(|slide| &slide.shapes).map(frame_of).fold([0.0f64; 2], |[w, h], f| [w.max(f.origin.x + f.width), h.max(f.origin.y + f.height)]);
    let unit = if reach[0].max(reach[1]) > EMU_THRESHOLD { EMU_PER_POINT } else { 1.0 };
    let width = if reach[0] > 0.0 { (reach[0] / unit).max(DEFAULT_WIDTH) } else { DEFAULT_WIDTH };
    let height = if reach[1] > 0.0 { (reach[1] / unit).max(DEFAULT_HEIGHT) } else { DEFAULT_HEIGHT };
    let mut placeholders = 0usize;
    let pages = presentation.slides.iter().map(|slide| {
        let mut nodes = vec![frame(0.0, 0.0, width, height)];
        for shape in &slide.shapes {
            let place = frame_of(shape);
            let (x, y, w, h) = (place.origin.x / unit, place.origin.y / unit, place.width / unit, place.height / unit);
            match shape {
                SlideShape::TextBox { blocks, .. } => block_text(blocks, x, y, w, &mut nodes),
                SlideShape::Picture { image, .. } => nodes.push(DrawNode::Image { at: SemioPoint2 { x, y }, width: w, height: h, mime: image.mime.clone(), bytes: image.bytes.clone() }),
                SlideShape::Table { rows, .. } => {
                    let columns = rows.iter().map(|row| row.cells.len()).max().unwrap_or(0).max(1);
                    let (cell_width, cell_height) = (w / columns as f64, h / rows.len().max(1) as f64);
                    for (row_index, row) in rows.iter().enumerate() {
                        for (column, cell) in row.cells.iter().enumerate() {
                            let (left, top) = (x + column as f64 * cell_width, y + row_index as f64 * cell_height);
                            nodes.push(frame(left, top, cell_width, cell_height));
                            block_text(&cell.blocks, left, top, cell_width, &mut nodes);
                        }
                    }
                }
                SlideShape::Placeholder { .. } => placeholders += 1,
            }
        }
        nodes
    }).collect();
    let mut notices = vec![Notice::new("convert.structureFlattened", &[], "slide shapes become placed text, pictures and lines", "Folienformen werden zu platziertem Text, Bildern und Linien")];
    if presentation.slides.iter().any(|slide| !slide.notes.is_empty()) {
        notices.push(Notice::new("convert.notesDropped", &[], "speaker notes are left out", "Sprechernotizen werden weggelassen"));
    }
    if placeholders > 0 {
        notices.push(Notice::new("convert.placeholdersEmpty", &[("count", placeholders.to_string())], "placeholders hold no content and are left out", "Platzhalter haben keinen Inhalt und werden weggelassen"));
    }
    if !presentation.masters.is_empty() || !presentation.layouts.is_empty() {
        notices.push(Notice::new("convert.mastersDropped", &[], "masters and layouts are not drawn", "Folienmaster und Layouts werden nicht gezeichnet"));
    }
    Noticed { value: paged_drawing(width, height, pages), notices }
}
