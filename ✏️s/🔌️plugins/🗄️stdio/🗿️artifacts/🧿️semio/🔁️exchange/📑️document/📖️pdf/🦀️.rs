//! 📖️ Documents as a paginated PDF: wrapped, styled text on A4 pages; reading recovers the text only.

use crate::{find_image, DocBlock, DocImage, DocRun, ExchangeError, LossKind, Losses, RunStyle, SemioDocumentSnapshot, MONOSPACE};
use semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io::decode_jpg;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::export::{encode_pdf, PdfTextLayout};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::{decode_pdf, page_text};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::{PdfFont, PdfImage, PdfOp, PdfPage, PdfSnapshot, PdfTextString};
use semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::decode_png;
use semio_s_artifact_stdio_png::standards::v1_2::subsets::any::schema::operations::png_rgba8_preview;

const PAGE: (f64, f64) = (595.0, 842.0);
const MARGIN: f64 = 56.0;
const BODY: f64 = 11.0;
const INDENT: f64 = 18.0;
const FACES: [&str; 5] = ["Helvetica", "Helvetica-Bold", "Helvetica-Oblique", "Helvetica-BoldOblique", "Courier"];
const MONO: usize = 4;
const PROBE: f64 = 1000.0;

/// 🔤️ One measured piece of a line.
#[derive(Clone)]
struct Piece {
    text: String,
    face: usize,
    size: f64,
    color: [f64; 3],
    underline: bool,
    width: f64,
}

struct Layout<'f, 'l> {
    document: &'f SemioDocumentSnapshot,
    measures: Vec<PdfTextLayout<'f>>,
    losses: &'l mut Losses,
    pages: Vec<Vec<PdfOp>>,
    images: Vec<PdfImage>,
    used: Vec<&'f str>,
    top: f64,
}

fn color(style: &RunStyle) -> [f64; 3] {
    let hex = style.color.as_deref().map(|color| color.trim_start_matches('#'));
    if let Some(hex) = hex.filter(|hex| hex.len() == 6 && hex.is_ascii()) {
        let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok().map(|value| f64::from(value) / 255.0);
        if let (Some(red), Some(green), Some(blue)) = (channel(0), channel(2), channel(4)) {
            return [red, green, blue];
        }
    }
    if style.link.is_some() {
        [0.02, 0.39, 0.76]
    } else {
        [0.0; 3]
    }
}

impl<'f> Layout<'f, '_> {
    fn page(&mut self) -> &mut Vec<PdfOp> {
        self.pages.last_mut().expect("at least one page")
    }

    fn new_page(&mut self) {
        self.pages.push(Vec::new());
        self.top = PAGE.1 - MARGIN;
    }

    /// 📏️ Makes room for `height`, starting a page when the current one is used up.
    fn reserve(&mut self, height: f64) {
        if self.top - height < MARGIN && !self.page().is_empty() {
            self.new_page();
        }
    }

    fn piece(&mut self, text: &str, face: usize, size: f64, style: &RunStyle) -> Piece {
        let measure = &self.measures[face];
        let mut shown = String::with_capacity(text.len());
        for character in text.chars() {
            let mut buffer = [0; 4];
            if !character.is_control() && measure.width(character.encode_utf8(&mut buffer)).is_some() {
                shown.push(character);
            } else {
                self.losses.add(LossKind::CharacterUnavailableInFont, "");
                shown.push('?');
            }
        }
        let width = self.measures[face].width(&shown).unwrap_or(0.0) * size / PROBE;
        Piece { text: shown, face, size, color: color(style), underline: style.underline || style.link.is_some(), width }
    }

    /// 🔀️ Breaks styled runs into lines no wider than `width`.
    fn wrap(&mut self, runs: &[DocRun], size: f64, bold: bool, width: f64) -> Vec<Vec<Piece>> {
        let mut lines: Vec<Vec<Piece>> = vec![Vec::new()];
        let mut used = 0.0;
        for run in runs {
            let style = &run.style;
            if style.link.is_some() {
                self.losses.add(LossKind::LinkTargetDropped, "");
            }
            let monospace = style.font.as_deref() == Some(MONOSPACE);
            if style.font.is_some() && !monospace {
                self.losses.add(LossKind::FormattingDropped, "font");
            }
            let face = if monospace { MONO } else { usize::from(style.bold || bold) + 2 * usize::from(style.italic) };
            let size = style.size.filter(|size| size.is_finite() && *size > 1.0).unwrap_or(size).min(96.0);
            for (index, part) in run.text.replace("\r\n", "\n").replace('\t', "    ").split('\n').enumerate() {
                if index > 0 {
                    lines.push(Vec::new());
                    used = 0.0;
                }
                for word in part.split_inclusive(' ') {
                    let piece = self.piece(word, face, size, style);
                    let ink = piece.width - if piece.text.ends_with(' ') { self.measures[face].width(" ").unwrap_or(0.0) * size / PROBE } else { 0.0 };
                    if used + ink <= width {
                        used += piece.width;
                        lines.last_mut().expect("one line").push(piece);
                        continue;
                    }
                    if ink <= width {
                        used = piece.width;
                        lines.push(vec![piece]);
                        continue;
                    }
                    for character in piece.text.clone().chars() {
                        let mut part = piece.clone();
                        part.text = character.to_string();
                        part.width = self.measures[face].width(&part.text).unwrap_or(0.0) * size / PROBE;
                        if used + part.width > width && used > 0.0 {
                            lines.push(Vec::new());
                            used = 0.0;
                        }
                        used += part.width;
                        lines.last_mut().expect("one line").push(part);
                    }
                }
            }
        }
        lines
    }

    fn show(&mut self, line: &[Piece], x: f64, baseline: f64) {
        let mut x = x;
        let mut joined: Vec<Piece> = Vec::new();
        for piece in line {
            match joined.last_mut() {
                Some(last) if last.face == piece.face && last.size == piece.size && last.color == piece.color && last.underline == piece.underline => {
                    last.text.push_str(&piece.text);
                    last.width += piece.width;
                }
                _ => joined.push(piece.clone()),
            }
        }
        if joined.is_empty() {
            return;
        }
        let mut underlines = Vec::new();
        let ops = self.pages.last_mut().expect("at least one page");
        ops.extend([PdfOp::BeginText, PdfOp::MoveText { tx: x, ty: baseline }]);
        for piece in joined {
            let [red, green, blue] = piece.color;
            ops.extend([PdfOp::SetFillRgb { r: red, g: green, b: blue }, PdfOp::SetFont { name: format!("F{}", piece.face + 1), size: piece.size }, PdfOp::ShowText { text: PdfTextString::text(piece.text) }]);
            if piece.underline {
                underlines.extend([PdfOp::SetFillRgb { r: red, g: green, b: blue }, PdfOp::Rectangle { x, y: baseline - piece.size * 0.15, width: piece.width, height: piece.size * 0.05 }, PdfOp::Fill]);
            }
            x += piece.width;
        }
        ops.push(PdfOp::EndText);
        ops.extend(underlines);
    }

    fn height(line: &[Piece], size: f64) -> f64 {
        line.iter().map(|piece| piece.size).fold(size, f64::max) * 1.3
    }

    fn lines(&mut self, lines: &[Vec<Piece>], x: f64, size: f64, bars: usize, marker: Option<&str>) {
        for (index, line) in lines.iter().enumerate() {
            let height = Self::height(line, size);
            self.reserve(height);
            let baseline = self.top - height * 0.75;
            for bar in 0..bars {
                let at = MARGIN + INDENT * bar as f64;
                let top = self.top;
                self.page().extend([PdfOp::SetFillRgb { r: 0.6, g: 0.6, b: 0.6 }, PdfOp::Rectangle { x: at, y: top - height, width: 2.0, height }, PdfOp::Fill]);
            }
            if let Some(marker) = marker.filter(|_| index == 0) {
                let piece = self.piece(marker, 0, size, &RunStyle::default());
                let width = piece.width;
                self.show(&[piece], x - width - 4.0, baseline);
            }
            self.show(line, x, baseline);
            self.top -= height;
        }
    }

    fn image(&mut self, image: &DocImage) -> Option<(String, f64, f64)> {
        let (width, height, rgba) = match image.mime.as_str() {
            "image/png" => {
                let decoded = decode_png(&image.bytes).ok()?;
                (decoded.image.width, decoded.image.height, png_rgba8_preview(&decoded.image).ok()?)
            }
            "image/jpeg" => {
                let decoded = decode_jpg(&image.bytes).ok()?;
                let count = decoded.image.width as usize * decoded.image.height as usize;
                let pixels = decoded.image.pixels;
                let rgba = if pixels.len() == count * 4 { pixels } else if pixels.len() == count * 3 { pixels.chunks_exact(3).flat_map(|pixel| [pixel[0], pixel[1], pixel[2], 255]).collect() } else { return None };
                (decoded.image.width, decoded.image.height, rgba)
            }
            _ => return None,
        };
        if width == 0 || height == 0 {
            return None;
        }
        let id = format!("Im{}", self.images.len() + 1);
        let rgb = rgba.chunks_exact(4).flat_map(|pixel| pixel[..3].to_vec()).collect();
        let mut picture = PdfImage::rgb8(id.clone(), width, height, rgb);
        if rgba.chunks_exact(4).any(|pixel| pixel[3] != 255) {
            let mask = format!("{id}a");
            picture.soft_mask = Some(mask.clone());
            self.images.push(PdfImage::gray8(mask, width, height, rgba.chunks_exact(4).map(|pixel| pixel[3]).collect()));
        }
        self.images.push(picture);
        Some((id, f64::from(width), f64::from(height)))
    }

    fn blocks(&mut self, blocks: &'f [DocBlock], x: f64, bars: usize, marker: &mut Option<String>) {
        let width = PAGE.0 - MARGIN - x;
        for block in blocks {
            match block {
                DocBlock::Paragraph { runs, .. } => {
                    let lines = self.wrap(runs, BODY, false, width);
                    self.lines(&lines, x, BODY, bars, marker.take().as_deref());
                    self.top -= BODY * 0.5;
                }
                DocBlock::Heading { level, runs, .. } => {
                    let size = [20.0, 16.0, 14.0, 12.5, 11.5, 11.0][usize::from((*level).clamp(1, 6)) - 1];
                    self.losses.add(LossKind::FormattingDropped, "structure");
                    let lines = self.wrap(runs, size, true, width);
                    self.reserve(size * 1.3 + BODY * 2.6);
                    self.top -= size * 0.3;
                    self.lines(&lines, x, size, bars, marker.take().as_deref());
                    self.top -= size * 0.4;
                }
                DocBlock::List { ordered, items } => {
                    self.losses.add(LossKind::ListFlattened, "");
                    for (index, item) in items.iter().enumerate() {
                        let mut marker = Some(if *ordered { format!("{}.", index + 1) } else { "\u{2022}".to_string() });
                        self.blocks(&item.blocks, x + INDENT, bars, &mut marker);
                        if let Some(marker) = marker {
                            let lines = vec![Vec::new()];
                            self.lines(&lines, x + INDENT, BODY, bars, Some(&marker));
                        }
                    }
                }
                DocBlock::Code { text, .. } => {
                    let runs = [DocRun { text: text.clone(), style: RunStyle { font: Some(MONOSPACE.into()), ..RunStyle::default() } }];
                    let lines = self.wrap(&runs, 9.0, false, width);
                    self.lines(&lines, x, 9.0, bars, marker.take().as_deref());
                    self.top -= BODY * 0.5;
                }
                DocBlock::Quote { blocks } => self.blocks(blocks, x + INDENT, bars + 1, marker),
                DocBlock::Table { rows } => {
                    self.losses.add(LossKind::LayoutDropped, "table structure");
                    let columns = rows.iter().map(|row| row.cells.len()).max().unwrap_or(0).max(1);
                    let across = width / columns as f64;
                    for row in rows {
                        let cells: Vec<Vec<Vec<Piece>>> = row.cells.iter().map(|cell| {
                            let mut lines = Vec::new();
                            for block in &cell.blocks {
                                let runs = match block {
                                    DocBlock::Paragraph { runs, .. } | DocBlock::Heading { runs, .. } => runs.clone(),
                                    DocBlock::Code { text, .. } => vec![DocRun::plain(text.clone())],
                                    _ => {
                                        self.losses.add(LossKind::UnsupportedBlock, "table cell");
                                        continue;
                                    }
                                };
                                lines.extend(self.wrap(&runs, BODY, false, (across - 8.0).max(8.0)));
                            }
                            lines
                        }).collect();
                        let count = cells.iter().map(Vec::len).max().unwrap_or(0).max(1);
                        for index in 0..count {
                            let height = cells.iter().filter_map(|cell| cell.get(index)).map(|line| Self::height(line, BODY)).fold(BODY * 1.3, f64::max);
                            self.reserve(height);
                            let (top, baseline) = (self.top, self.top - height * 0.75);
                            for column in 0..columns {
                                let left = x + across * column as f64;
                                self.page().extend([PdfOp::SetLineWidth { width: 0.5 }, PdfOp::MoveTo { x: left, y: top }, PdfOp::LineTo { x: left, y: top - height }, PdfOp::Stroke]);
                                if let Some(line) = cells.get(column).and_then(|cell| cell.get(index)) {
                                    self.show(line, left + 4.0, baseline);
                                }
                            }
                            let right = x + width;
                            self.page().extend([PdfOp::MoveTo { x: right, y: top }, PdfOp::LineTo { x: right, y: top - height }, PdfOp::Stroke]);
                            if index == 0 {
                                self.page().extend([PdfOp::MoveTo { x, y: top }, PdfOp::LineTo { x: right, y: top }, PdfOp::Stroke]);
                            }
                            if index + 1 == count {
                                self.page().extend([PdfOp::MoveTo { x, y: top - height }, PdfOp::LineTo { x: right, y: top - height }, PdfOp::Stroke]);
                            }
                            self.top -= height;
                        }
                    }
                    self.top -= BODY * 0.5;
                }
                DocBlock::Image { image_id, alt, width: wanted_width, height: wanted_height } => {
                    let found = find_image(self.document, image_id);
                    match found.and_then(|image| self.image(image)) {
                        Some((id, natural_width, natural_height)) => {
                            self.used.extend(found.map(|image| image.id.as_str()));
                            let shown = wanted_width.unwrap_or_else(|| wanted_height.map_or(natural_width, |height| height * natural_width / natural_height)) * 0.75;
                            let tall = wanted_height.map_or(shown * natural_height / natural_width, |height| height * 0.75);
                            let scale = (width / shown).min((PAGE.1 - 2.0 * MARGIN) / tall).min(1.0);
                            let (shown, tall) = (shown * scale, tall * scale);
                            self.reserve(tall);
                            let bottom = self.top - tall;
                            self.page().extend([PdfOp::Save, PdfOp::Transform { matrix: [shown, 0.0, 0.0, tall, x, bottom] }, PdfOp::PaintXObject { name: id }, PdfOp::Restore]);
                            self.top = bottom - BODY * 0.5;
                        }
                        None => {
                            self.losses.add(LossKind::ImageDropped, image_id);
                            let lines = self.wrap(&[DocRun::plain(alt.clone())], BODY, false, width);
                            self.lines(&lines, x, BODY, bars, marker.take().as_deref());
                        }
                    }
                }
                DocBlock::PageBreak => self.new_page(),
            }
        }
    }
}

/// 📄️ The paginated snapshot of a document.
pub fn snapshot(document: &SemioDocumentSnapshot, losses: &mut Losses) -> Result<PdfSnapshot, ExchangeError> {
    let fonts: Vec<PdfFont> = FACES.iter().enumerate().map(|(index, face)| PdfFont::standard(format!("F{}", index + 1), face)).collect();
    let mut snapshot = PdfSnapshot::default();
    let measures = fonts.iter().map(|font| PdfTextLayout::new(font, PROBE, &semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::foreign_artifacts::NativePdfArtifactResources::default())).collect::<Result<Vec<_>, _>>().map_err(|error| ExchangeError::new(error.to_string()))?;
    let mut layout = Layout { document, measures, losses, pages: vec![Vec::new()], images: Vec::new(), used: Vec::new(), top: PAGE.1 - MARGIN };
    layout.blocks(&document.blocks, MARGIN, 0, &mut None);
    for image in &document.images {
        if !layout.used.contains(&image.id.as_str()) {
            layout.losses.add(LossKind::ImageDropped, &image.id);
        }
    }
    if !document.styles.is_empty() {
        layout.losses.add(LossKind::FormattingDropped, "styles");
    }
    let (pages, images) = (layout.pages, layout.images);
    drop(layout.measures);
    for ops in pages {
        let mut page = PdfPage::new(PAGE.0, PAGE.1);
        page.content = ops.into_iter().collect();
        snapshot.pages.push(page);
    }
    snapshot.images = images;
    snapshot.fonts = fonts;
    Ok(snapshot)
}

pub(crate) fn write(document: &SemioDocumentSnapshot, losses: &mut Losses) -> Result<Vec<u8>, ExchangeError> {
    encode_pdf(&snapshot(document, losses)?).map_err(|error| ExchangeError::new(error.to_string()))
}

pub(crate) fn read(bytes: &[u8], losses: &mut Losses) -> Result<SemioDocumentSnapshot, ExchangeError> {
    let snapshot = decode_pdf(bytes).map_err(|error| ExchangeError::new(format!("not a readable PDF: {error}")))?;
    self::document(&snapshot, losses)
}

/// 🔎️ The text of a PDF snapshot as paragraphs, one page break per page boundary.
pub fn document(snapshot: &PdfSnapshot, losses: &mut Losses) -> Result<SemioDocumentSnapshot, ExchangeError> {
    losses.add(LossKind::TextRecoveredOnly, "");
    let mut blocks = Vec::new();
    for index in 0..snapshot.pages.len() {
        if index > 0 {
            blocks.push(DocBlock::PageBreak);
        }
        let text = page_text(snapshot, index).map_err(|error| ExchangeError::new(error.to_string()))?;
        blocks.extend(text.lines().filter(|line| !line.trim().is_empty()).map(|line| DocBlock::paragraph(line.trim_end())));
    }
    Ok(SemioDocumentSnapshot { blocks, ..SemioDocumentSnapshot::default() })
}
