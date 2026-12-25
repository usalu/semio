//! 🚪️ Drawing from PDF: the stdio PDF reader decodes pages, fonts and forms; this leaf walks the content operators and keeps
//! paths with their curves, paint, optional content layers and text as text.
//!
//! @see https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf — PDF 1.7, chapters 8 and 9.
use crate::lift::{lift, Dropped, Imported, Losses, NODE_LIMIT};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use std::collections::HashMap;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::foreign_artifacts::NativePdfArtifactResources;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::modules::fonts::FontCodec;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::{PdfLineCap, PdfLineJoin, PdfOp, PdfPage, PdfPropertyList, PdfSnapshot, PdfTextArrayItem, PdfTextString};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawFillRule, DrawLayer, DrawLineCap, DrawLineJoin, DrawNode, DrawPaint, DrawStyle, DrawingNamedFamily, DrawingSourceTextMetadata, DrawingSourceTextSize, DrawingTextAffine, PathSegment, SemioDrawingSnapshot, STDIO_SEMIODRAWING_DOCUMENT_SCHEMA};

pub const PDF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.pdf", standard: StandardId("1.4"), subset: SubsetId::ANY };

type Matrix = [f64; 6];
const PAGE_GAP: f64 = 16.0;

fn then(inner: Matrix, outer: Matrix) -> Matrix {
    let [a, b, c, d, e, f] = inner;
    let [g, h, i, j, k, l] = outer;
    [a * g + b * i, a * h + b * j, c * g + d * i, c * h + d * j, e * g + f * i + k, e * h + f * j + l]
}

fn apply(m: Matrix, x: f64, y: f64) -> SemioPoint2 {
    SemioPoint2 { x: m[0] * x + m[2] * y + m[4], y: m[1] * x + m[3] * y + m[5] }
}

/// 📃️ User space of a page to its shown y-down page, and the shown width and height.
fn shown(page: &PdfPage) -> (Matrix, f64, f64) {
    let [ax, ay, bx, by] = page.crop_box.unwrap_or(page.media_box);
    let (x0, y0, x1, y1) = (ax.min(bx), ay.min(by), ax.max(bx), ay.max(by));
    let unit = page.user_unit.map_or(1.0, f64::from);
    let (width, height) = ((x1 - x0) * unit, (y1 - y0) * unit);
    match i64::from(page.rotate).rem_euclid(360) {
        90 => ([0.0, unit, unit, 0.0, -y0 * unit, -x0 * unit], height, width),
        180 => ([-unit, 0.0, 0.0, unit, x1 * unit, -y0 * unit], width, height),
        270 => ([0.0, -unit, -unit, 0.0, y1 * unit, x1 * unit], height, width),
        _ => ([unit, 0.0, 0.0, -unit, -x0 * unit, y1 * unit], width, height),
    }
}

#[derive(Clone)]
struct State {
    ctm: Matrix,
    fill: [f64; 3],
    stroke: [f64; 3],
    fill_alpha: f64,
    stroke_alpha: f64,
    fill_space: String,
    stroke_space: String,
    width: f64,
    cap: DrawLineCap,
    join: DrawLineJoin,
    miter: f64,
    dash: Vec<f64>,
    char_spacing: f64,
    word_spacing: f64,
    horizontal: f64,
    leading: f64,
    font: String,
    size: f64,
    rise: f64,
    mode: u32,
}

fn device_cmyk(c: f64, m: f64, y: f64, k: f64) -> [f64; 3] {
    [(1.0 - c) * (1.0 - k), (1.0 - m) * (1.0 - k), (1.0 - y) * (1.0 - k)]
}

fn rgba(color: [f64; 3], alpha: f64) -> SemioRgba {
    let channel = |value: f64| value.clamp(0.0, 1.0) as f32;
    SemioRgba { r: channel(color[0]), g: channel(color[1]), b: channel(color[2]), a: channel(alpha) }
}

struct Walk<'a> {
    pdf: &'a PdfSnapshot,
    codecs: HashMap<&'a str, FontCodec>,
    losses: Losses,
    styles: Vec<DrawStyle>,
    layers: Vec<(String, Vec<DrawNode>)>,
    nodes: usize,
}

impl Walk<'_> {
    fn push(&mut self, layer: &str, node: DrawNode) {
        if self.nodes >= NODE_LIMIT {
            self.losses.add(Dropped::Overflow);
            return;
        }
        self.nodes += 1;
        match self.layers.iter_mut().find(|entry| entry.0 == layer) {
            Some(entry) => entry.1.push(node),
            None => self.layers.push((layer.to_string(), vec![node])),
        }
    }

    fn style(&mut self, style: DrawStyle) -> String {
        let found = self.styles.iter().find(|known| known.fill == style.fill && known.stroke == style.stroke && known.stroke_width == style.stroke_width && known.paint == style.paint);
        if let Some(found) = found {
            return found.name.clone();
        }
        let name = format!("pdf{}", self.styles.len());
        self.styles.push(DrawStyle { name: name.clone(), ..style });
        name
    }

    fn layer_name(&self, id: &str) -> String {
        let group = self.pdf.properties.iter().find(|list| list.name == id).and_then(|list| list.entries.iter().find(|entry| entry.key == "OCG")).and_then(|entry| entry.value.as_name()).unwrap_or(id);
        self.pdf.optional_content.iter().flat_map(|content| &content.groups).find(|candidate| candidate.id == group).map_or_else(|| group.to_string(), |candidate| candidate.name.clone())
    }

    fn components(&mut self, space: &str, values: &[f64]) -> [f64; 3] {
        match values {
            [gray] if space == "DeviceGray" || space == "CalGray" || space.is_empty() => [*gray; 3],
            [r, g, b] => [*r, *g, *b],
            [c, m, y, k] => device_cmyk(*c, *m, *y, *k),
            _ => {
                self.losses.add(Dropped::ColorSpace);
                [0.0; 3]
            }
        }
    }

    fn paint(&mut self, path: &mut Vec<PathSegment>, state: &State, layer: &str, fill: Option<DrawFillRule>, stroke: bool) {
        if path.is_empty() || (fill.is_none() && !stroke) {
            path.clear();
            return;
        }
        let scale = (state.ctm[0] * state.ctm[3] - state.ctm[1] * state.ctm[2]).abs().sqrt();
        let dashed = stroke && !state.dash.is_empty();
        let paint = DrawPaint { gradient: None, cap: stroke.then_some(state.cap), join: stroke.then_some(state.join), miter_limit: stroke.then_some(state.miter), fill_rule: fill, dash: if dashed { state.dash.iter().map(|length| length * scale).collect() } else { Vec::new() }, clip: Vec::new() };
        let style = self.style(DrawStyle { name: String::new(), fill: fill.map(|_| rgba(state.fill, state.fill_alpha)), stroke: stroke.then(|| rgba(state.stroke, state.stroke_alpha)), stroke_width: stroke.then(|| state.width * scale), opacity: None, paint: Some(paint) });
        self.push(layer, DrawNode::Path { segments: std::mem::take(path), style: Some(style) });
    }

    /// 🔡️ The text a show operator stands for and how far it moves the pen, in text space.
    fn shown_run(&mut self, state: &State, text: &PdfTextString) -> (String, f64) {
        let codec = self.codecs.get(state.font.as_str());
        let glyphs = match (codec, text) {
            (Some(codec), PdfTextString::Codes { codes }) => Some(codec.decode_codes(codes)),
            (Some(codec), PdfTextString::Text { text }) => codec.encode(text).map(|bytes| codec.decode(&bytes)),
            (None, _) => None,
        };
        let advance = |width: f64, space: bool| (width / 1000.0 * state.size + state.char_spacing + if space { state.word_spacing } else { 0.0 }) * state.horizontal;
        match glyphs {
            Some(glyphs) => (glyphs.iter().map(|glyph| glyph.text.as_deref().unwrap_or("\u{fffd}")).collect(), glyphs.iter().map(|glyph| advance(glyph.width, glyph.is_space_char)).sum()),
            None => {
                let text = match text { PdfTextString::Text { text } => text.clone(), PdfTextString::Codes { codes } => codes.iter().filter_map(|code| char::from_u32(*code)).collect() };
                let moved = text.chars().map(|character| advance(500.0, character == ' ')).sum();
                (text, moved)
            }
        }
    }

    fn text(&mut self, state: &State, matrix: &mut Matrix, layer: &str, items: &[PdfTextArrayItem]) {
        let start = *matrix;
        let mut value = String::new();
        let mut moved = 0.0;
        for item in items {
            let text = match item {
                PdfTextArrayItem::Adjust { amount } => {
                    moved -= amount / 1000.0 * state.size * state.horizontal;
                    if *amount < -200.0 && !value.is_empty() && !value.ends_with(' ') {
                        value.push(' ');
                    }
                    continue;
                }
                PdfTextArrayItem::Text { text } => PdfTextString::Text { text: text.clone() },
                PdfTextArrayItem::Codes { codes } => PdfTextString::Codes { codes: codes.clone() },
            };
            let (shown, width) = self.shown_run(state, &text);
            value.push_str(&shown);
            moved += width;
        }
        *matrix = then([1.0, 0.0, 0.0, 1.0, moved, 0.0], *matrix);
        if value.trim().is_empty() {
            return;
        }
        if state.mode == 3 || state.mode == 7 {
            self.losses.add(Dropped::HiddenText);
            return;
        }
        let full = then(start, state.ctm);
        let [a, b, c, d, ..] = full;
        let scale = a.hypot(b);
        if scale <= 0.0 || state.size <= 0.0 {
            return;
        }
        let at = apply(full, 0.0, state.rise);
        let [a, b, c, d] = [a / scale, b / scale, -c / scale, -d / scale].map(|value| if (value - 1.0).abs() < 1e-9 { 1.0 } else if value.abs() < 1e-9 { 0.0 } else { value });
        let transform = ([a, b, c, d] != [1.0, 0.0, 0.0, 1.0]).then(|| DrawingTextAffine { a, b, c, d, e: at.x - (a * at.x + c * at.y), f: at.y - (b * at.x + d * at.y) });
        let font = self.pdf.fonts.iter().find(|font| font.id == state.font).map_or("", |font| font.base_font());
        let family = font.split_once('+').map_or(font, |(_, name)| name);
        let family = DrawingNamedFamily::new(family.to_string()).ok();
        let size = DrawingSourceTextSize::unitless(state.size * scale).ok();
        let paint = if state.mode == 1 || state.mode == 5 { rgba(state.stroke, state.stroke_alpha) } else { rgba(state.fill, state.fill_alpha) };
        let style = self.style(DrawStyle { name: String::new(), fill: Some(paint), stroke: None, stroke_width: None, opacity: None, paint: None });
        self.push(layer, DrawNode::Text { value, at, style: Some(style), metadata: Some(DrawingSourceTextMetadata { family, size, transform }) });
    }

    fn run<'o>(&mut self, ops: impl Iterator<Item = &'o PdfOp>, mut state: State, layer: &str, depth: usize) {
        let mut saved: Vec<State> = Vec::new();
        let mut marked: Vec<Option<String>> = Vec::new();
        let mut path: Vec<PathSegment> = Vec::new();
        let (mut current, mut start) = ((0.0, 0.0), (0.0, 0.0));
        let (mut text_matrix, mut line_matrix) = ([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
        for op in ops {
            let on = marked.iter().rev().find_map(|entry| entry.as_deref()).unwrap_or(layer).to_string();
            let next_line = |line: &mut Matrix, text: &mut Matrix, tx: f64, ty: f64| {
                *line = then([1.0, 0.0, 0.0, 1.0, tx, ty], *line);
                *text = *line;
            };
            match op {
                PdfOp::Save => saved.push(state.clone()),
                PdfOp::Restore => state = saved.pop().unwrap_or(state),
                PdfOp::Transform { matrix } => state.ctm = then(*matrix, state.ctm),
                PdfOp::SetLineWidth { width } => state.width = *width,
                PdfOp::SetLineCap { cap } => state.cap = match cap { PdfLineCap::Butt => DrawLineCap::Butt, PdfLineCap::Round => DrawLineCap::Round, PdfLineCap::Square => DrawLineCap::Square },
                PdfOp::SetLineJoin { join } => state.join = match join { PdfLineJoin::Miter => DrawLineJoin::Miter, PdfLineJoin::Round => DrawLineJoin::Round, PdfLineJoin::Bevel => DrawLineJoin::Bevel },
                PdfOp::SetMiterLimit { limit } => state.miter = *limit,
                PdfOp::SetDash { array, .. } => state.dash = array.clone(),
                PdfOp::SetExtGState { name } => {
                    if let Some(entry) = self.pdf.ext_g_states.iter().find(|entry| entry.id == *name) {
                        state.width = entry.line_width.unwrap_or(state.width);
                        state.fill_alpha = entry.fill_alpha.unwrap_or(state.fill_alpha);
                        state.stroke_alpha = entry.stroke_alpha.unwrap_or(state.stroke_alpha);
                        if entry.soft_mask.is_some() {
                            self.losses.add(Dropped::Mask);
                        }
                    }
                }
                PdfOp::MoveTo { x, y } => {
                    (current, start) = ((*x, *y), (*x, *y));
                    path.push(PathSegment::MoveTo { to: apply(state.ctm, *x, *y) });
                }
                PdfOp::LineTo { x, y } => {
                    current = (*x, *y);
                    path.push(PathSegment::LineTo { to: apply(state.ctm, *x, *y) });
                }
                PdfOp::CurveTo { x1, y1, x2, y2, x3, y3 } => {
                    current = (*x3, *y3);
                    path.push(PathSegment::CubicTo { c1: apply(state.ctm, *x1, *y1), c2: apply(state.ctm, *x2, *y2), to: apply(state.ctm, *x3, *y3) });
                }
                PdfOp::CurveToInitial { x2, y2, x3, y3 } => {
                    path.push(PathSegment::CubicTo { c1: apply(state.ctm, current.0, current.1), c2: apply(state.ctm, *x2, *y2), to: apply(state.ctm, *x3, *y3) });
                    current = (*x3, *y3);
                }
                PdfOp::CurveToFinal { x1, y1, x3, y3 } => {
                    current = (*x3, *y3);
                    path.push(PathSegment::CubicTo { c1: apply(state.ctm, *x1, *y1), c2: apply(state.ctm, *x3, *y3), to: apply(state.ctm, *x3, *y3) });
                }
                PdfOp::ClosePath => {
                    current = start;
                    path.push(PathSegment::Close);
                }
                PdfOp::Rectangle { x, y, width, height } => {
                    path.extend([
                        PathSegment::MoveTo { to: apply(state.ctm, *x, *y) },
                        PathSegment::LineTo { to: apply(state.ctm, x + width, *y) },
                        PathSegment::LineTo { to: apply(state.ctm, x + width, y + height) },
                        PathSegment::LineTo { to: apply(state.ctm, *x, y + height) },
                        PathSegment::Close,
                    ]);
                    (current, start) = ((*x, *y), (*x, *y));
                }
                PdfOp::Stroke => self.paint(&mut path, &state, &on, None, true),
                PdfOp::CloseStroke => {
                    path.push(PathSegment::Close);
                    self.paint(&mut path, &state, &on, None, true);
                }
                PdfOp::Fill => self.paint(&mut path, &state, &on, Some(DrawFillRule::Nonzero), false),
                PdfOp::FillEvenOdd => self.paint(&mut path, &state, &on, Some(DrawFillRule::Evenodd), false),
                PdfOp::FillStroke => self.paint(&mut path, &state, &on, Some(DrawFillRule::Nonzero), true),
                PdfOp::FillStrokeEvenOdd => self.paint(&mut path, &state, &on, Some(DrawFillRule::Evenodd), true),
                PdfOp::CloseFillStroke => {
                    path.push(PathSegment::Close);
                    self.paint(&mut path, &state, &on, Some(DrawFillRule::Nonzero), true);
                }
                PdfOp::CloseFillStrokeEvenOdd => {
                    path.push(PathSegment::Close);
                    self.paint(&mut path, &state, &on, Some(DrawFillRule::Evenodd), true);
                }
                PdfOp::EndPath => path.clear(),
                PdfOp::Clip | PdfOp::ClipEvenOdd => self.losses.add(Dropped::Clip),
                PdfOp::SetStrokeColorSpace { name } => state.stroke_space = name.clone(),
                PdfOp::SetFillColorSpace { name } => state.fill_space = name.clone(),
                PdfOp::SetStrokeColor { components } => state.stroke = self.components(&state.stroke_space, components),
                PdfOp::SetFillColor { components } => state.fill = self.components(&state.fill_space, components),
                PdfOp::SetStrokeColorN { components, pattern } => {
                    if pattern.is_some() {
                        self.losses.add(Dropped::Pattern);
                        state.stroke = [0.0; 3];
                    } else {
                        state.stroke = self.components(&state.stroke_space, components);
                    }
                }
                PdfOp::SetFillColorN { components, pattern } => {
                    if pattern.is_some() {
                        self.losses.add(Dropped::Pattern);
                        state.fill = [0.0; 3];
                    } else {
                        state.fill = self.components(&state.fill_space, components);
                    }
                }
                PdfOp::SetStrokeGray { gray } => state.stroke = [*gray; 3],
                PdfOp::SetFillGray { gray } => state.fill = [*gray; 3],
                PdfOp::SetStrokeRgb { r, g, b } => state.stroke = [*r, *g, *b],
                PdfOp::SetFillRgb { r, g, b } => state.fill = [*r, *g, *b],
                PdfOp::SetStrokeCmyk { c, m, y, k } => state.stroke = device_cmyk(*c, *m, *y, *k),
                PdfOp::SetFillCmyk { c, m, y, k } => state.fill = device_cmyk(*c, *m, *y, *k),
                PdfOp::PaintShading { .. } => self.losses.add(Dropped::Gradient),
                PdfOp::InlineImage { .. } => self.losses.add(Dropped::Image),
                PdfOp::PaintXObject { name } => match self.pdf.forms.iter().find(|form| form.id == *name) {
                    Some(form) if depth < 16 => {
                        let mut inner = state.clone();
                        inner.ctm = then(form.matrix, state.ctm);
                        let own = form.optional_content.as_deref().map_or_else(|| on.clone(), |id| self.layer_name(id));
                        self.run(form.content.iter(), inner, &own, depth + 1);
                    }
                    Some(_) => self.losses.add(Dropped::Overflow),
                    None if self.pdf.images.iter().any(|image| image.id == *name) => self.losses.add(Dropped::Image),
                    None => self.losses.add(Dropped::Entity),
                },
                PdfOp::BeginText => (text_matrix, line_matrix) = ([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]),
                PdfOp::SetCharSpacing { spacing } => state.char_spacing = *spacing,
                PdfOp::SetWordSpacing { spacing } => state.word_spacing = *spacing,
                PdfOp::SetHorizontalScale { scale } => state.horizontal = scale / 100.0,
                PdfOp::SetLeading { leading } => state.leading = *leading,
                PdfOp::SetFont { name, size } => (state.font, state.size) = (name.clone(), *size),
                PdfOp::SetTextRenderingMode { mode } => state.mode = *mode,
                PdfOp::SetTextRise { rise } => state.rise = *rise,
                PdfOp::MoveText { tx, ty } => next_line(&mut line_matrix, &mut text_matrix, *tx, *ty),
                PdfOp::MoveTextSetLeading { tx, ty } => {
                    state.leading = -ty;
                    next_line(&mut line_matrix, &mut text_matrix, *tx, *ty);
                }
                PdfOp::SetTextMatrix { matrix } => (text_matrix, line_matrix) = (*matrix, *matrix),
                PdfOp::NextLine => next_line(&mut line_matrix, &mut text_matrix, 0.0, -state.leading),
                PdfOp::ShowText { text } => self.text(&state, &mut text_matrix, &on, &[item(text)]),
                PdfOp::ShowTextArray { items } => self.text(&state, &mut text_matrix, &on, items),
                PdfOp::NextLineShowText { text } => {
                    next_line(&mut line_matrix, &mut text_matrix, 0.0, -state.leading);
                    self.text(&state, &mut text_matrix, &on, &[item(text)]);
                }
                PdfOp::NextLineShowTextSpaced { word_spacing, char_spacing, text } => {
                    (state.word_spacing, state.char_spacing) = (*word_spacing, *char_spacing);
                    next_line(&mut line_matrix, &mut text_matrix, 0.0, -state.leading);
                    self.text(&state, &mut text_matrix, &on, &[item(text)]);
                }
                PdfOp::BeginMarkedContent { .. } => marked.push(None),
                PdfOp::BeginMarkedContentWithProperties { tag, properties } => marked.push(match properties { PdfPropertyList::Named { name } if tag == "OC" => Some(self.layer_name(name)), _ => None }),
                PdfOp::EndMarkedContent => {
                    marked.pop();
                }
                _ => {}
            }
        }
    }
}

fn item(text: &PdfTextString) -> PdfTextArrayItem {
    match text {
        PdfTextString::Text { text } => PdfTextArrayItem::Text { text: text.clone() },
        PdfTextString::Codes { codes } => PdfTextArrayItem::Codes { codes: codes.clone() },
    }
}

/// 🧱️ The hub drawing of `pdf`: optional content groups become layers, further pages stack below the first.
pub fn hub_from_pdf(pdf: &PdfSnapshot, losses: &mut Losses) -> SemioDrawingSnapshot {
    let resources = NativePdfArtifactResources::from_objects(&pdf.objects);
    let codecs = pdf.fonts.iter().filter_map(|font| FontCodec::new(font, &resources).ok().map(|codec| (font.id.as_str(), codec))).collect();
    let mut walk = Walk { pdf, codecs, losses: std::mem::take(losses), styles: Vec::new(), layers: Vec::new(), nodes: 0 };
    let (mut top, mut widest) = (0.0_f64, 0.0_f64);
    for (index, page) in pdf.pages.iter().enumerate() {
        let (mut ctm, width, height) = shown(page);
        ctm[5] += top;
        let layer = if pdf.pages.len() > 1 { format!("page {}", index + 1) } else { "page".to_string() };
        let state = State { ctm, fill: [0.0; 3], stroke: [0.0; 3], fill_alpha: 1.0, stroke_alpha: 1.0, fill_space: String::new(), stroke_space: String::new(), width: 1.0, cap: DrawLineCap::Butt, join: DrawLineJoin::Miter, miter: 10.0, dash: Vec::new(), char_spacing: 0.0, word_spacing: 0.0, horizontal: 1.0, leading: 0.0, font: String::new(), size: 0.0, rise: 0.0, mode: 0 };
        walk.run(page.content.iter(), state, &layer, 0);
        widest = widest.max(width);
        top += height + if index + 1 < pdf.pages.len() { PAGE_GAP } else { 0.0 };
    }
    *losses = walk.losses;
    let layers = walk.layers.into_iter().enumerate().map(|(index, (name, children))| DrawLayer { id: format!("pdf-layer{index}"), name, visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children } }).collect();
    SemioDrawingSnapshot { schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(), canvas: DrawCanvas { width: widest, height: top, background: None }, styles: walk.styles, layers }
}

/// 📥️ The drawing of the PDF `bytes`, with the identity `id`.
pub fn drawing_from_pdf_bytes(bytes: &[u8], id: &str) -> Result<Imported, String> {
    let pdf = semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::decode_pdf(bytes).map_err(|error| format!("{error:?}"))?;
    let mut losses = Losses::default();
    let annotations: usize = pdf.pages.iter().map(|page| page.annotations.len()).sum();
    losses.add_many(Dropped::Annotation, annotations);
    let hub = hub_from_pdf(&pdf, &mut losses);
    Ok(lift(&hub, id, losses))
}

pub struct PdfIntoDraw;

impl Deserializer<DrawingSnapshot> for PdfIntoDraw {
    const FROM: Dialect = PDF_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<DrawingSnapshot> {
        let bytes: &[u8] = match payload { IoPayload::Text(text) => text.as_bytes(), IoPayload::Binary(bytes) => bytes };
        let id = crate::identity(bytes, control)?;
        let imported = drawing_from_pdf_bytes(bytes, &id).map_err(crate::refused)?;
        Ok(IoOutcome { diagnostics: imported.losses.diagnostics(), value: imported.snapshot })
    }
}
