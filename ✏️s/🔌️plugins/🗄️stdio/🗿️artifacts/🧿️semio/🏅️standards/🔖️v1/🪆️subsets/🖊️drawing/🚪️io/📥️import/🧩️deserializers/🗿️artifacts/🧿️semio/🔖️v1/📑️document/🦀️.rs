//! 📑️ `s.stdio.semio/v1/document` → `drawing`: a paged layout on A4 pages at one unit per point. Text is wrapped with
//! an estimated advance, headings are larger, code is monospaced, tables are ruled with equal columns.

use crate::deserializers::artifacts::semio::v1::pages::{frame, line_height, paged_drawing, text, wrap};
use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, DocImage, DocRun, SemioDocumentSnapshot};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, SemioDrawingSnapshot};

pub const PAGE_WIDTH: f64 = 595.0;
pub const PAGE_HEIGHT: f64 = 842.0;
pub const MARGIN: f64 = 56.0;
const BODY: f64 = 11.0;
const INDENT: f64 = 18.0;
const GAP: f64 = 6.0;

struct Layout<'a> {
    images: &'a [DocImage],
    pages: Vec<Vec<DrawNode>>,
    y: f64,
    styled: bool,
    skipped: usize,
}

impl Layout<'_> {
    fn turn(&mut self) {
        self.pages.push(Vec::new());
        self.y = MARGIN;
    }

    fn room(&mut self, height: f64) {
        if self.y + height > PAGE_HEIGHT - MARGIN && self.y > MARGIN {
            self.turn();
        }
    }

    fn push(&mut self, node: DrawNode) {
        self.pages.last_mut().expect("one page always exists").push(node);
    }

    fn words(&mut self, runs: &[DocRun]) -> String {
        self.styled |= runs.iter().any(|run| run.style != Default::default());
        runs.iter().map(|run| run.text.as_str()).collect()
    }

    fn lines(&mut self, value: &str, x: f64, size: f64, family: Option<&str>) {
        for line in wrap(value, size, PAGE_WIDTH - MARGIN - x) {
            self.room(line_height(size));
            self.y += line_height(size);
            self.push(text(&line, x, self.y - (line_height(size) - size), size, family));
        }
    }

    fn block(&mut self, block: &DocBlock, x: f64) {
        match block {
            DocBlock::Paragraph { runs, .. } => {
                let value = self.words(runs);
                self.lines(&value, x, BODY, None);
            }
            DocBlock::Heading { level, runs, .. } => {
                let value = self.words(runs);
                self.lines(&value, x, BODY + 2.0 * f64::from(7u8.saturating_sub((*level).clamp(1, 6))), None);
            }
            DocBlock::List { ordered, items } => {
                for (index, item) in items.iter().enumerate() {
                    let marker = if *ordered { format!("{}.", index + 1) } else { "•".to_string() };
                    self.room(line_height(BODY));
                    self.push(text(&marker, x, self.y + BODY, BODY, None));
                    item.blocks.iter().for_each(|block| self.block(block, x + INDENT));
                }
            }
            DocBlock::Table { rows } => {
                let columns = rows.iter().map(|row| row.cells.len()).max().unwrap_or(0);
                if columns == 0 {
                    return;
                }
                let cell_width = (PAGE_WIDTH - MARGIN - x) / columns as f64;
                for row in rows {
                    let cells: Vec<Vec<String>> = row.cells.iter().map(|cell| wrap(&self.plain(&cell.blocks), BODY, cell_width - GAP)).collect();
                    let height = cells.iter().map(Vec::len).max().unwrap_or(1) as f64 * line_height(BODY) + GAP;
                    self.room(height);
                    for column in 0..columns {
                        let left = x + column as f64 * cell_width;
                        self.push(frame(left, self.y, cell_width, height));
                        for (line, value) in cells.get(column).into_iter().flatten().enumerate() {
                            self.push(text(value, left + GAP / 2.0, self.y + GAP / 2.0 + BODY + line as f64 * line_height(BODY), BODY, None));
                        }
                    }
                    self.y += height;
                }
            }
            DocBlock::Code { text: code, .. } => self.lines(code, x + INDENT, BODY - 1.0, Some("monospace")),
            DocBlock::Quote { blocks } => blocks.iter().for_each(|block| self.block(block, x + INDENT)),
            DocBlock::Image { image_id, width, height, .. } => {
                let Some(image) = self.images.iter().find(|image| image.id == *image_id) else {
                    self.skipped += 1;
                    return;
                };
                let wide = width.filter(|w| *w > 0.0).unwrap_or(PAGE_WIDTH - 2.0 * MARGIN);
                let high = height.filter(|h| *h > 0.0).unwrap_or(wide * 0.75);
                let scale = ((PAGE_WIDTH - MARGIN - x) / wide).min((PAGE_HEIGHT - 2.0 * MARGIN) / high).min(1.0);
                self.room(high * scale);
                self.push(DrawNode::Image { at: SemioPoint2 { x, y: self.y }, width: wide * scale, height: high * scale, mime: image.mime.clone(), bytes: image.bytes.clone() });
                self.y += high * scale;
            }
            DocBlock::PageBreak => self.turn(),
        }
        self.y += GAP;
    }

    fn plain(&mut self, blocks: &[DocBlock]) -> String {
        blocks.iter().map(|block| match block {
            DocBlock::Paragraph { runs, .. } | DocBlock::Heading { runs, .. } => self.words(runs),
            DocBlock::Code { text, .. } => text.clone(),
            DocBlock::Quote { blocks } => self.plain(blocks),
            DocBlock::List { items, .. } => items.iter().map(|item| self.plain(&item.blocks)).collect::<Vec<_>>().join("\n"),
            _ => {
                self.skipped += 1;
                String::new()
            }
        }).collect::<Vec<_>>().join("\n")
    }
}

/// 📰️ The pages of `document`.
pub fn document_to_drawing(document: &SemioDocumentSnapshot) -> Noticed<SemioDrawingSnapshot> {
    let mut layout = Layout { images: &document.images, pages: vec![Vec::new()], y: MARGIN, styled: false, skipped: 0 };
    document.blocks.iter().for_each(|block| layout.block(block, MARGIN));
    let mut notices = vec![Notice::new("convert.structureFlattened", &[], "headings, lists and tables become placed text and lines", "Überschriften, Listen und Tabellen werden zu platziertem Text und Linien")];
    if layout.styled || !document.styles.is_empty() {
        notices.push(Notice::new("convert.textStylesDropped", &[], "character styles, named styles and links are left out", "Zeichenformate, Formatvorlagen und Verknüpfungen werden weggelassen"));
    }
    if layout.skipped > 0 {
        notices.push(Notice::new("convert.blocksSkipped", &[("count", layout.skipped.to_string())], "some content has no place in the layout and is left out", "einige Inhalte haben keinen Platz im Satz und werden weggelassen"));
    }
    Noticed { value: paged_drawing(PAGE_WIDTH, PAGE_HEIGHT, layout.pages), notices }
}
