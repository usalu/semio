//! 📖️ Decks as PDF through the stdio pdf codec: one page per slide with text, tables and pictures at their frames.

use crate::{deck_of, paragraphs, place, DocBlock, DocRun, ExchangeError, SemioPoint2, SemioPresentationSnapshot, Slide, SlideFrame, SlideShape, SlideTableRow, EMU_PER_POINT};
use semio_s_artifact_stdio_exchange_table::{LossKind, Losses};
use semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::decode_jpg;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::export::{encode_pdf, PdfTextLayout};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::foreign_artifacts::NativePdfArtifactResources;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::{decode_pdf, page_text};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::{PdfFont, PdfImage, PdfOp, PdfPage, PdfSnapshot, PdfTextString};
use semio_s_artifact_stdio_png::schema::operations::png_rgba8_preview;
use semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::decode_png;
use semio_s_artifact_stdio_pptx_base_model::standards::v_ecma_376::subsets::base::schema::construction::deck::{DeckMarker, DeckParagraph, DeckRun, SLIDE_HEIGHT, SLIDE_WIDTH};

const FONTS: [(&str, &str); 4] = [("F1", "Helvetica"), ("F2", "Helvetica-Bold"), ("F3", "Helvetica-Oblique"), ("F4", "Helvetica-BoldOblique")];
const BODY_SIZE: f64 = 18.0;
const TITLE_SIZE: f64 = 32.0;
const INSET_X: f64 = 7.2;
const INSET_Y: f64 = 3.6;
const INDENT: f64 = 18.0;
const LEADING: f64 = 1.2;
const ASCENT: f64 = 0.8;

#[derive(Clone, Copy)]
struct Area {
    x: f64,
    top: f64,
    width: f64,
    height: f64,
}

struct Segment {
    text: String,
    font: usize,
    size: f64,
    color: [f64; 3],
}

struct Line {
    indent: f64,
    size: f64,
    segments: Vec<Segment>,
}

struct Painter<'a> {
    layouts: [PdfTextLayout<'a>; 4],
    height: f64,
    images: Vec<PdfImage>,
    used_fonts: bool,
}

impl Painter<'_> {
    fn width(&self, text: &str, font: usize, size: f64) -> f64 {
        self.layouts[font].codec.text_width(text).map_or(0.0, |width| width * size / 1000.0)
    }

    fn encodable(&self, text: &str, place: &str, losses: &mut Losses) -> String {
        text.chars()
            .map(|character| match character {
                '\t' => ' ',
                other if self.layouts[0].codec.text_width(other.encode_utf8(&mut [0; 4])).is_some() => other,
                _ => {
                    losses.add(LossKind::CharacterUnavailableInFont, place);
                    '?'
                }
            })
            .collect()
    }

    fn segment(&self, run: &DeckRun, default_size: f64, place: &str, losses: &mut Losses) -> Segment {
        if run.font.is_some() || run.underline {
            losses.add(LossKind::FormattingDropped, place);
        }
        if run.link.is_some() {
            losses.add(LossKind::LinkTargetDropped, place);
        }
        let color = run.color.as_deref().and_then(|digits| u32::from_str_radix(digits, 16).ok()).map_or([0.0; 3], |value| [16, 8, 0].map(|shift| f64::from((value >> shift) & 0xff) / 255.0));
        Segment { text: run.text.clone(), font: usize::from(run.bold) + 2 * usize::from(run.italic), size: run.size.map_or(default_size, |size| f64::from(size) / 100.0), color }
    }

    fn wrap(&self, segments: Vec<Segment>, indent: f64, width: f64, default_size: f64) -> Vec<Line> {
        let mut lines = vec![Line { indent, size: 0.0, segments: Vec::new() }];
        let mut used = 0.0;
        for segment in segments {
            for (hard, piece) in segment.text.split('\n').enumerate() {
                if hard > 0 {
                    lines.push(Line { indent, size: 0.0, segments: Vec::new() });
                    used = 0.0;
                }
                for word in piece.split_inclusive(' ') {
                    let mut rest = word.to_string();
                    while !rest.is_empty() {
                        let room = (width - indent - used).max(0.0);
                        let fits = self.width(rest.trim_end(), segment.font, segment.size) <= room;
                        if !fits && used > 0.0 {
                            lines.push(Line { indent, size: 0.0, segments: Vec::new() });
                            used = 0.0;
                            continue;
                        }
                        let cut = if fits {
                            rest.len()
                        } else {
                            let mut end = rest.chars().next().map_or(0, char::len_utf8);
                            for (index, character) in rest.char_indices().skip(1) {
                                if self.width(&rest[..index + character.len_utf8()], segment.font, segment.size) > room {
                                    break;
                                }
                                end = index + character.len_utf8();
                            }
                            end
                        };
                        let text: String = rest.drain(..cut).collect();
                        used += self.width(&text, segment.font, segment.size);
                        let line = lines.last_mut().expect("a line");
                        line.size = f64::max(line.size, segment.size);
                        match line.segments.last_mut().filter(|last| last.font == segment.font && last.size == segment.size && last.color == segment.color) {
                            Some(last) => last.text.push_str(&text),
                            None => line.segments.push(Segment { text, font: segment.font, size: segment.size, color: segment.color }),
                        }
                    }
                }
            }
        }
        for line in &mut lines {
            if line.size == 0.0 {
                line.size = default_size;
            }
        }
        lines
    }

    fn lines(&self, source: &[DeckParagraph], width: f64, default_size: f64, place: &str, losses: &mut Losses) -> Vec<Line> {
        let mut counters = [0usize; 9];
        let mut out = Vec::new();
        for paragraph in source {
            let level = usize::from(paragraph.level).min(8);
            counters[level + 1..].iter_mut().for_each(|counter| *counter = 0);
            let listed = paragraph.marker != DeckMarker::Plain;
            let indent = level as f64 * INDENT + if listed { INDENT } else { 0.0 };
            let marker = match paragraph.marker {
                DeckMarker::Bullet => Some("•".to_string()),
                DeckMarker::Number => {
                    counters[level] += 1;
                    Some(format!("{}.", counters[level]))
                }
                DeckMarker::Plain => {
                    counters[level] = 0;
                    None
                }
                DeckMarker::Continuation => None,
            };
            let segments: Vec<Segment> = paragraph
                .runs
                .iter()
                .map(|run| {
                    let mut segment = self.segment(run, default_size, place, losses);
                    segment.text = self.encodable(&segment.text, place, losses);
                    segment
                })
                .collect();
            let size = segments.first().map_or(default_size, |segment| segment.size);
            let mut lines = self.wrap(segments, indent, width, default_size);
            if let (Some(marker), Some(first)) = (marker, lines.first_mut()) {
                first.segments.insert(0, Segment { text: format!("{marker} "), font: 0, size, color: [0.0; 3] });
                first.indent -= INDENT;
            }
            out.append(&mut lines);
        }
        out
    }

    /// 🖋️ Shows lines downwards from the top of the area; returns the height used.
    fn show(&mut self, lines: &[Line], area: Area, ops: &mut Vec<PdfOp>, place: &str, losses: &mut Losses) -> f64 {
        let mut used = 0.0;
        for line in lines {
            let baseline = area.top - used - line.size * ASCENT;
            used += line.size * LEADING;
            if line.segments.is_empty() {
                continue;
            }
            if baseline < 0.0 {
                losses.add(LossKind::LayoutDropped, place);
                continue;
            }
            self.used_fonts = true;
            ops.extend([PdfOp::BeginText, PdfOp::SetTextMatrix { matrix: [1.0, 0.0, 0.0, 1.0, area.x + line.indent, baseline] }]);
            for segment in &line.segments {
                let [r, g, b] = segment.color;
                ops.extend([PdfOp::SetFont { name: FONTS[segment.font].0.into(), size: segment.size }, PdfOp::SetFillRgb { r, g, b }, PdfOp::ShowText { text: PdfTextString::text(segment.text.clone()) }]);
            }
            ops.push(PdfOp::EndText);
        }
        used
    }

    fn area(&self, frame: &SlideFrame, page_width: f64, place: &str, losses: &mut Losses) -> Area {
        let [x, y, width, height] = [frame.origin.x, frame.origin.y, frame.width, frame.height].map(|value| if value.is_finite() { value / EMU_PER_POINT } else { 0.0 });
        let sized = width > 2.0 * INSET_X + INDENT;
        if !sized {
            losses.add(LossKind::LayoutDropped, place);
        }
        Area { x, top: self.height - y, width: if sized { width } else { (page_width - x).max(INDENT * 4.0) }, height: height.max(0.0) }
    }

    fn text(&mut self, blocks: &[DocBlock], area: Area, ops: &mut Vec<PdfOp>, place: &str, losses: &mut Losses) {
        let (blocks, size) = match blocks {
            [DocBlock::Heading { level: 1, runs, .. }] => (vec![DocBlock::Paragraph { style_id: None, runs: runs.iter().map(|run| DocRun { text: run.text.clone(), style: run.style.clone() }).collect() }], TITLE_SIZE),
            other => (other.to_vec(), BODY_SIZE),
        };
        let source = paragraphs::of(&blocks, place, losses);
        let lines = self.lines(&source, area.width - 2.0 * INSET_X, size, place, losses);
        self.show(&lines, Area { x: area.x + INSET_X, top: area.top - INSET_Y, ..area }, ops, place, losses);
    }

    fn table(&mut self, rows: &[SlideTableRow], area: Area, ops: &mut Vec<PdfOp>, place: &str, losses: &mut Losses) {
        let columns = rows.iter().map(|row| row.cells.len()).max().unwrap_or(0);
        if columns == 0 {
            losses.add(LossKind::UnsupportedBlock, place);
            return;
        }
        let width = area.width / columns as f64;
        let minimum = area.height / rows.len() as f64;
        let mut top = area.top;
        for row in rows {
            let cells: Vec<Vec<Line>> = (0..columns)
                .map(|column| {
                    let source = row.cells.get(column).map(|cell| paragraphs::of(&cell.blocks, place, losses)).unwrap_or_default();
                    self.lines(&source, width - 2.0 * INSET_X, BODY_SIZE, place, losses)
                })
                .collect();
            let needed = cells.iter().map(|lines| lines.iter().map(|line| line.size * LEADING).sum::<f64>() + 2.0 * INSET_Y).fold(minimum, f64::max);
            for (column, lines) in cells.iter().enumerate() {
                let x = area.x + width * column as f64;
                ops.extend([PdfOp::SetStrokeGray { gray: 0.5 }, PdfOp::SetLineWidth { width: 0.75 }, PdfOp::Rectangle { x, y: top - needed, width, height: needed }, PdfOp::Stroke]);
                self.show(lines, Area { x: x + INSET_X, top: top - INSET_Y, width, height: needed }, ops, place, losses);
            }
            top -= needed;
        }
    }

    fn picture(&mut self, frame: &SlideFrame, mime: &str, bytes: &[u8], ops: &mut Vec<PdfOp>, place: &str, losses: &mut Losses) {
        let decoded = match mime {
            "image/png" => decode_png(bytes).ok().and_then(|png| Some((png.image.width, png.image.height, png_rgba8_preview(&png.image).ok()?))),
            "image/jpeg" => decode_jpg(bytes).ok().map(|jpg| (jpg.image.width, jpg.image.height, jpg.image.pixels)),
            _ => None,
        };
        let Some((width, height, pixels)) = decoded.filter(|(width, height, pixels)| pixels.len() == *width as usize * *height as usize * 4) else {
            losses.add(LossKind::ImageDropped, place);
            return;
        };
        let id = format!("Im{}", self.images.len() + 1);
        let mut image = PdfImage::rgb8(id.clone(), width, height, pixels.chunks_exact(4).flat_map(|pixel| [pixel[0], pixel[1], pixel[2]]).collect());
        if pixels.chunks_exact(4).any(|pixel| pixel[3] != 255) {
            let mask = format!("{id}a");
            image.soft_mask = Some(mask.clone());
            self.images.push(PdfImage::gray8(mask, width, height, pixels.chunks_exact(4).map(|pixel| pixel[3]).collect()));
        }
        self.images.push(image);
        let shown = |value: f64, fallback: u32| if value > 0.0 { value / EMU_PER_POINT } else { f64::from(fallback) * 0.75 };
        let (w, h) = (shown(frame.width, width), shown(frame.height, height));
        ops.extend([PdfOp::Save, PdfOp::Transform { matrix: [w, 0.0, 0.0, h, frame.origin.x / EMU_PER_POINT, self.height - frame.origin.y / EMU_PER_POINT - h] }, PdfOp::PaintXObject { name: id }, PdfOp::Restore]);
    }
}

fn extent(deck: &SemioPresentationSnapshot) -> (f64, f64) {
    let frames = deck.slides.iter().flat_map(|slide| &slide.shapes).map(|shape| match shape {
        SlideShape::TextBox { frame, .. } | SlideShape::Picture { frame, .. } | SlideShape::Table { frame, .. } | SlideShape::Placeholder { frame, .. } => frame,
    });
    let minimum = (SLIDE_WIDTH as f64 / EMU_PER_POINT, SLIDE_HEIGHT as f64 / EMU_PER_POINT);
    frames.fold(minimum, |(width, height), frame| {
        let reach = |value: f64| if value.is_finite() { (value / EMU_PER_POINT).min(14_400.0) } else { 0.0 };
        (width.max(reach(frame.origin.x + frame.width)), height.max(reach(frame.origin.y + frame.height)))
    })
}

pub(crate) fn compose(deck: &SemioPresentationSnapshot, losses: &mut Losses) -> Result<PdfSnapshot, ExchangeError> {
    let fonts = FONTS.map(|(id, base)| PdfFont::standard(id, base));
    let resources = NativePdfArtifactResources::default();
    let layout = |index: usize| PdfTextLayout::new(&fonts[index], BODY_SIZE, &resources).map_err(|error| ExchangeError::new(format!("{error:?}")));
    let (width, height) = extent(deck);
    let mut painter = Painter { layouts: [layout(0)?, layout(1)?, layout(2)?, layout(3)?], height, images: Vec::new(), used_fonts: false };
    let mut snapshot = PdfSnapshot::default();
    for (index, slide) in deck.slides.iter().enumerate() {
        let place = place(index);
        if !slide.notes.is_empty() {
            losses.add(LossKind::NotesDropped, &place);
        }
        let mut ops = Vec::new();
        for shape in &slide.shapes {
            match shape {
                SlideShape::TextBox { frame, blocks } => {
                    let area = painter.area(frame, width, &place, losses);
                    painter.text(blocks, area, &mut ops, &place, losses);
                }
                SlideShape::Table { frame, rows } => {
                    let area = painter.area(frame, width, &place, losses);
                    painter.table(rows, area, &mut ops, &place, losses);
                }
                SlideShape::Picture { frame, image } => painter.picture(frame, &image.mime, &image.bytes, &mut ops, &place, losses),
                SlideShape::Placeholder { .. } => {}
            }
        }
        let mut page = PdfPage::new(width, height);
        page.content = ops.into_iter().collect();
        snapshot.pages.push(page);
    }
    let Painter { images, used_fonts, .. } = painter;
    snapshot.images = images;
    if used_fonts {
        snapshot.fonts = fonts.to_vec();
    }
    Ok(snapshot)
}

pub(crate) fn write(deck: &SemioPresentationSnapshot, losses: &mut Losses) -> Result<Vec<u8>, ExchangeError> {
    encode_pdf(&compose(deck, losses)?).map_err(|error| ExchangeError::new(format!("{error:?}")))
}

pub(crate) fn read(bytes: &[u8], losses: &mut Losses) -> Result<SemioPresentationSnapshot, ExchangeError> {
    lift(&decode_pdf(bytes).map_err(|error| ExchangeError::new(format!("{error:?}")))?, losses)
}

pub(crate) fn lift(snapshot: &PdfSnapshot, losses: &mut Losses) -> Result<SemioPresentationSnapshot, ExchangeError> {
    let mut slides = Vec::with_capacity(snapshot.pages.len());
    for (index, page) in snapshot.pages.iter().enumerate() {
        let text = page_text(snapshot, index).map_err(|error| ExchangeError::new(format!("{error:?}")))?;
        losses.add(LossKind::TextRecoveredOnly, "");
        let blocks: Vec<DocBlock> = text.lines().filter(|line| !line.trim().is_empty()).map(DocBlock::paragraph).collect();
        let frame = SlideFrame { origin: SemioPoint2 { x: 0.0, y: 0.0 }, width: (page.width() * EMU_PER_POINT).round(), height: ((page.media_box[3] - page.media_box[1]) * EMU_PER_POINT).round() };
        let shapes = if blocks.is_empty() { Vec::new() } else { vec![SlideShape::TextBox { frame, blocks }] };
        slides.push(Slide { id: format!("slide{}", index + 1), layout_id: None, shapes, notes: Vec::new() });
    }
    Ok(deck_of(slides))
}
