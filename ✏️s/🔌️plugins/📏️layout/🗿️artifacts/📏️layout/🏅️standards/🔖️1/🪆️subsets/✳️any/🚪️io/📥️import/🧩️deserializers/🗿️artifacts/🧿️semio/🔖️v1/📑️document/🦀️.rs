//! 📑️ The document hub into layout: A4 pages split at the document's page breaks, text flowing top down inside 36 pt
//! margins with its pictures between, a further page where the next block no longer fits.
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::Dialect;
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{CharacterStyle, LayoutBounds, LayoutRect, Page, ParagraphStyle, TextStyleRun};
use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, DocRun, RunStyle, SemioDocumentSnapshot};

use crate::import::deserializers::artifacts::semio::draft;
use crate::interchange::{loss, InterchangeDiagnostic};
use crate::routes::{self, checkpoint, outcome, unpack};

const PAGE: (f64, f64) = (595.28, 841.89);
const MARGIN: f64 = 36.0;
const SIZE: f64 = 12.0;

struct Flow {
    doc: LayoutSnapshot,
    page: Option<Page>,
    y: f64,
    content: String,
    runs: Vec<TextStyleRun>,
    height: f64,
    lost: std::collections::BTreeSet<&'static str>,
}

impl Flow {
    fn page(&mut self) -> Result<(Page, String), String> {
        let page = match self.page.take() {
            Some(page) => page,
            None => {
                let mut page = draft::page(&self.doc, PAGE.0, PAGE.1)?;
                let layer = format!("layer-{}", page.id);
                draft::layer(&mut page, layer, "Content".into(), true);
                self.y = MARGIN;
                page
            }
        };
        let layer = page.layer_ids[0].clone();
        Ok((page, layer))
    }

    fn turn(&mut self) {
        if let Some(page) = self.page.take() {
            self.doc.pages.push(page);
        }
    }

    fn flush(&mut self) -> Result<(), String> {
        if self.content.is_empty() && self.runs.is_empty() && self.height == 0.0 {
            return Ok(());
        }
        let height = std::mem::take(&mut self.height).max(SIZE * 1.2);
        if self.page.is_some() && self.y + height > PAGE.1 - MARGIN {
            self.turn();
        }
        let (mut page, layer) = self.page()?;
        let bounds = LayoutBounds { x: MARGIN, y: self.y, width: PAGE.0 - 2.0 * MARGIN, height: height.min(PAGE.1 - MARGIN - self.y), rotation: 0.0 };
        draft::text(&mut self.doc, &mut page, &layer, bounds, LayoutRect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 }, std::mem::take(&mut self.content), std::mem::take(&mut self.runs))?;
        self.y += height;
        self.page = Some(page);
        Ok(())
    }

    fn style(&mut self, run: &RunStyle, heading: Option<u8>) -> (String, Option<String>, f64) {
        let size = run.size.filter(|size| size.is_finite() && *size > 0.0).unwrap_or_else(|| heading.map_or(SIZE, |level| SIZE * (2.0 - 0.2 * f64::from(level.saturating_sub(1).min(4)))));
        let family = run.font.clone().filter(|font| !font.trim().is_empty()).unwrap_or_else(|| "Helvetica".into());
        let weight = if run.bold || heading.is_some() { 700 } else { 400 };
        let id = format!("paragraph-{family}-{size}-{weight}");
        if !self.doc.paragraph_styles.iter().any(|style| style.id == id) {
            self.doc.paragraph_styles.push(ParagraphStyle { id: id.clone(), name: heading.map_or_else(|| "Body".into(), |level| format!("Heading {level}")), font_family: family, font_size: size, font_weight: weight, leading: size * 1.2, tracking: 0.0, alignment: "left".into(), ..Default::default() });
        }
        let colour = run.color.as_deref().and_then(|value| u32::from_str_radix(value.strip_prefix('#')?, 16).ok()).map(|value| [16, 8, 0].map(|shift| f32::from((value >> shift) as u8) / 255.0)).map(|[r, g, b]| [r, g, b, 1.0]);
        let character = (run.italic || colour.is_some()).then(|| {
            let id = format!("character-{}-{}", run.italic, run.color.as_deref().unwrap_or("none"));
            if !self.doc.character_styles.iter().any(|style| style.id == id) {
                self.doc.character_styles.push(CharacterStyle { id: id.clone(), name: None, font_family: None, font_size: None, font_weight: None, italic: Some(run.italic), color: colour, tracking: None });
            }
            id
        });
        (id, character, size)
    }

    fn line(&mut self, prefix: &str, runs: &[DocRun], heading: Option<u8>) {
        if !self.runs.is_empty() || !self.content.is_empty() || self.height > 0.0 {
            self.content.push('\n');
        }
        let mut tallest = SIZE;
        let plain = [DocRun::plain("")];
        let mut prefix = prefix;
        for run in if runs.is_empty() { &plain[..] } else { runs } {
            if run.style.link.is_some() {
                self.lost.insert("layout.import.links-dropped");
            }
            if run.style.underline {
                self.lost.insert("layout.import.underline-dropped");
            }
            let (paragraph, character, size) = self.style(&run.style, heading);
            tallest = tallest.max(size);
            let start = self.content.len() as u64;
            self.content.push_str(std::mem::take(&mut prefix));
            self.content.push_str(&run.text);
            let end = self.content.len() as u64;
            if end > start {
                self.runs.push(TextStyleRun { start, end, paragraph_style_id: Some(paragraph), character_style_id: character });
            }
        }
        self.height += tallest * 1.2;
    }

    fn blocks(&mut self, document: &SemioDocumentSnapshot, blocks: &[DocBlock], prefix: &str) -> Result<(), String> {
        for block in blocks {
            match block {
                DocBlock::Paragraph { runs, .. } => self.line(prefix, runs, None),
                DocBlock::Heading { level, runs, .. } => self.line(prefix, runs, Some(*level)),
                DocBlock::List { ordered, items } => {
                    self.lost.insert("layout.import.lists-flattened");
                    for (index, item) in items.iter().enumerate() {
                        let marker = if *ordered { format!("{prefix}{}. ", index + 1) } else { format!("{prefix}• ") };
                        self.blocks(document, &item.blocks, &marker)?;
                    }
                }
                DocBlock::Table { rows } => {
                    self.lost.insert("layout.import.tables-flattened");
                    for row in rows {
                        let cells = row.cells.iter().map(|cell| cell.blocks.iter().filter_map(|block| match block {
                            DocBlock::Paragraph { runs, .. } | DocBlock::Heading { runs, .. } => Some(runs.iter().map(|run| run.text.as_str()).collect::<String>()),
                            _ => None,
                        }).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\t");
                        self.line(prefix, &[DocRun::plain(cells)], None);
                    }
                }
                DocBlock::Code { text, .. } => text.split('\n').for_each(|line| self.line(prefix, &[DocRun::plain(line)], None)),
                DocBlock::Quote { blocks } => self.blocks(document, blocks, prefix)?,
                DocBlock::Image { image_id, width, height, .. } => {
                    let Some(source) = document.images.iter().find(|image| &image.id == image_id) else {
                        self.lost.insert("layout.import.image-missing");
                        continue;
                    };
                    self.flush()?;
                    let room = PAGE.0 - 2.0 * MARGIN;
                    let wanted = width.unwrap_or(room).max(1.0);
                    let scale = (room / wanted).min(1.0);
                    let (width, height) = (wanted * scale, height.unwrap_or(wanted * 0.75).max(1.0) * scale);
                    if self.page.is_some() && self.y + height > PAGE.1 - MARGIN {
                        self.turn();
                    }
                    let (mut page, layer) = self.page()?;
                    draft::image(&mut self.doc, &mut page, &layer, LayoutBounds { x: MARGIN, y: self.y, width, height, rotation: 0.0 }, &source.mime, &source.bytes)?;
                    self.y += height;
                    self.page = Some(page);
                }
                DocBlock::PageBreak => {
                    self.flush()?;
                    let (page, _) = self.page()?;
                    self.page = Some(page);
                    self.turn();
                }
            }
        }
        Ok(())
    }
}

/// 📄️ The pages of `document` and what they do not carry.
pub fn document_into_layout(document: &SemioDocumentSnapshot) -> Result<(LayoutSnapshot, Vec<InterchangeDiagnostic>), String> {
    let mut flow = Flow { doc: draft::document(), page: None, y: MARGIN, content: String::new(), runs: Vec::new(), height: 0.0, lost: Default::default() };
    flow.blocks(document, &document.blocks, "")?;
    flow.flush()?;
    if matches!(document.blocks.last(), Some(DocBlock::PageBreak) | None) {
        let (page, _) = flow.page()?;
        flow.page = Some(page);
    }
    flow.turn();
    let mut losses = vec![loss("layout.import.page-geometry-assumed", None)];
    losses.extend(flow.lost.iter().map(|code| loss(code, None)));
    Ok((draft::finish(flow.doc)?, losses))
}

pub struct DocumentIntoLayout;

impl Deserializer<LayoutSnapshot> for DocumentIntoLayout {
    const FROM: Dialect = routes::DOCUMENT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<LayoutSnapshot> {
        checkpoint(control)?;
        let (doc, losses) = document_into_layout(&unpack(payload)?).map_err(routes::refusal)?;
        Ok(outcome(doc, losses))
    }
}
