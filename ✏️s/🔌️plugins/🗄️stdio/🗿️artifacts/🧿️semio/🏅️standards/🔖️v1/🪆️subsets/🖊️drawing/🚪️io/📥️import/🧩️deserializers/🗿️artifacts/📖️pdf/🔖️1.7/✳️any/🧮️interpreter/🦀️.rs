//! 🧮️ PDF content streams read into drawing nodes (ISO 32000-1 §8–9).

use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::{
    PdfColorSpace, PdfFont, PdfFontKind, PdfFunction, PdfLineCap, PdfLineJoin, PdfOp, PdfPage, PdfShading, PdfShadingKind, PdfSnapshot, PdfTextArrayItem, PdfTextString,
};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioRgba};
use semio_s_artifact_stdio_semio_drawing::io::refusal::Notice;
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{compose_affine, transform_point, transformed_segments, Affine};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{
    DrawFillRule, DrawGradient, DrawGradientKind, DrawGradientStop, DrawLineCap, DrawLineJoin, DrawNode, DrawPaint, DrawStyle, DrawingNamedFamily, DrawingSourceTextMetadata, DrawingSourceTextSize,
    DrawingTextAffine, PathSegment,
};

const IDENTITY: Affine = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
const MAXIMUM_FORM_DEPTH: usize = 12;

#[derive(Clone, Copy)]
enum Space {
    Gray,
    Rgb,
    Cmyk,
    Tint,
    Pattern,
    Other,
}

#[derive(Clone)]
struct State {
    ctm: Affine,
    fill: [f64; 3],
    stroke: [f64; 3],
    fill_space: Space,
    stroke_space: Space,
    fill_alpha: f64,
    stroke_alpha: f64,
    width: f64,
    cap: Option<DrawLineCap>,
    join: Option<DrawLineJoin>,
    miter: Option<f64>,
    dash: Vec<f64>,
    clips: Vec<(Vec<PathSegment>, bool)>,
    font: String,
    size: f64,
    char_spacing: f64,
    word_spacing: f64,
    horizontal: f64,
    leading: f64,
    rise: f64,
    mode: u32,
}

impl State {
    fn new(ctm: Affine) -> Self {
        Self {
            ctm,
            fill: [0.0; 3],
            stroke: [0.0; 3],
            fill_space: Space::Gray,
            stroke_space: Space::Gray,
            fill_alpha: 1.0,
            stroke_alpha: 1.0,
            width: 1.0,
            cap: None,
            join: None,
            miter: None,
            dash: Vec::new(),
            clips: Vec::new(),
            font: String::new(),
            size: 0.0,
            char_spacing: 0.0,
            word_spacing: 0.0,
            horizontal: 1.0,
            leading: 0.0,
            rise: 0.0,
            mode: 0,
        }
    }
}

/// 🧾️ How often each kind of content had no drawing counterpart.
#[derive(Default)]
pub struct Losses {
    images: usize,
    shadings: usize,
    patterns: usize,
    text: usize,
    operators: usize,
    forms: usize,
}

impl Losses {
    /// 🌐️ One bilingual notice per kind of loss that occurred.
    pub fn notices(&self) -> Vec<Notice> {
        [
            (self.images, "stdio.semio_drawing.pdf.images-dropped", "images were not imported", "Bilder wurden nicht importiert"),
            (self.shadings, "stdio.semio_drawing.pdf.shadings-dropped", "shadings other than axial or radial gradients were not imported", "Verläufe außer linearen und radialen wurden nicht importiert"),
            (self.patterns, "stdio.semio_drawing.pdf.patterns-flattened", "pattern paints were replaced by grey", "Musterfüllungen wurden durch Grau ersetzt"),
            (self.text, "stdio.semio_drawing.pdf.text-unmapped", "text strings without a Unicode mapping were dropped", "Texte ohne Unicode-Zuordnung wurden verworfen"),
            (self.operators, "stdio.semio_drawing.pdf.operators-ignored", "unknown operators were ignored", "unbekannte Operatoren wurden ignoriert"),
            (self.forms, "stdio.semio_drawing.pdf.forms-dropped", "missing or too deeply nested forms were not imported", "fehlende oder zu tief verschachtelte Formulare wurden nicht importiert"),
        ]
        .into_iter()
        .filter(|(count, ..)| *count > 0)
        .map(|(count, code, en, de)| Notice::new(code, &[("count", count.to_string())], format!("{count} {en}"), format!("{count} {de}")))
        .collect()
    }
}

/// 📄️ The affine that takes the page's user space to the drawing's y-down page space, and the canvas size.
pub fn page_frame(page: &PdfPage) -> (Affine, f64, f64) {
    let [x0, y0, x1, y1] = page.crop_box.unwrap_or(page.media_box);
    let (llx, lly, urx, ury) = (x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1));
    let u = page.user_unit.unwrap_or(1.0);
    let (width, height) = ((urx - llx) * u, (ury - lly) * u);
    match page.rotate.rem_euclid(360) {
        90 => ([0.0, u, u, 0.0, -lly * u, -llx * u], height, width),
        180 => ([-u, 0.0, 0.0, u, urx * u, -lly * u], width, height),
        270 => ([0.0, -u, -u, 0.0, ury * u, urx * u], height, width),
        _ => ([u, 0.0, 0.0, -u, -llx * u, ury * u], width, height),
    }
}

fn scale_of(m: &Affine) -> f64 {
    (m[0] * m[3] - m[1] * m[2]).abs().sqrt()
}

fn rgba(c: [f64; 3], alpha: f64) -> SemioRgba {
    SemioRgba { r: c[0].clamp(0.0, 1.0) as f32, g: c[1].clamp(0.0, 1.0) as f32, b: c[2].clamp(0.0, 1.0) as f32, a: alpha.clamp(0.0, 1.0) as f32 }
}

fn cmyk(c: f64, m: f64, y: f64, k: f64) -> [f64; 3] {
    [(1.0 - c) * (1.0 - k), (1.0 - m) * (1.0 - k), (1.0 - y) * (1.0 - k)]
}

fn components_rgb(space: Space, values: &[f64]) -> Option<[f64; 3]> {
    match (space, values) {
        (Space::Tint, [t]) => Some([1.0 - t; 3]),
        (_, [g]) => Some([*g; 3]),
        (_, [r, g, b]) => Some([*r, *g, *b]),
        (_, [c, m, y, k]) => Some(cmyk(*c, *m, *y, *k)),
        _ => None,
    }
}

fn space_of(space: &PdfColorSpace) -> Space {
    match space {
        PdfColorSpace::DeviceGray | PdfColorSpace::CalGray { .. } => Space::Gray,
        PdfColorSpace::DeviceRgb | PdfColorSpace::CalRgb { .. } => Space::Rgb,
        PdfColorSpace::DeviceCmyk => Space::Cmyk,
        PdfColorSpace::Separation { .. } => Space::Tint,
        PdfColorSpace::Pattern { .. } => Space::Pattern,
        _ => Space::Other,
    }
}

fn stops(function: &PdfFunction, low: f64, high: f64, out: &mut Vec<(f64, Vec<f64>)>) -> bool {
    match function {
        PdfFunction::Exponential { c0, c1, .. } => {
            for (offset, color) in [(low, c0), (high, c1)] {
                if !out.last().is_some_and(|(at, last)| *at == offset && last == color) {
                    out.push((offset, color.clone()));
                }
            }
            true
        }
        PdfFunction::Stitching { functions, bounds, domain, .. } => {
            let (first, last) = (domain.first().copied().unwrap_or(0.0), domain.get(1).copied().unwrap_or(1.0));
            let span = if last > first { last - first } else { 1.0 };
            let at = |value: f64| low + (value - first) / span * (high - low);
            functions.iter().enumerate().all(|(index, part)| {
                let lower = if index == 0 { low } else { bounds.get(index - 1).copied().map_or(low, at) };
                let upper = bounds.get(index).copied().map_or(high, at);
                stops(part, lower, upper, out)
            })
        }
        _ => false,
    }
}

fn gradient(shading: &PdfShading, ctm: &Affine) -> Option<DrawGradient> {
    let (kind, start, end, radius, function) = match &shading.kind {
        PdfShadingKind::Axial { coords: [x0, y0, x1, y1], function, .. } => (DrawGradientKind::Linear, [*x0, *y0], [*x1, *y1], 0.0, function),
        PdfShadingKind::Radial { coords: [x0, y0, _, x1, y1, r1], function, .. } => (DrawGradientKind::Radial, [*x0, *y0], [*x1, *y1], *r1, function),
        _ => return None,
    };
    let mut raw = Vec::new();
    if !stops(function, 0.0, 1.0, &mut raw) {
        return None;
    }
    let space = space_of(&shading.color_space);
    let stops = raw.into_iter().map(|(offset, color)| Some(DrawGradientStop { offset, color: rgba(components_rgb(space, &color)?, 1.0) })).collect::<Option<Vec<_>>>()?;
    Some(DrawGradient {
        kind,
        start: SemioPoint2 { x: start[0], y: start[1] },
        end: SemioPoint2 { x: end[0], y: end[1] },
        radius,
        stops,
        transform: (*ctm != IDENTITY).then(|| DrawingTextAffine { a: ctm[0], b: ctm[1], c: ctm[2], d: ctm[3], e: ctm[4], f: ctm[5] }),
    })
}

fn glyph_width(font: Option<&PdfFont>, code: u32) -> f64 {
    let Some(font) = font else { return 500.0 };
    match &font.kind {
        PdfFontKind::Type1 { first_char, widths, base_font, .. } | PdfFontKind::TrueType { first_char, widths, base_font, .. } => code
            .checked_sub(*first_char)
            .and_then(|index| widths.get(index as usize).copied())
            .unwrap_or(if base_font.contains("Courier") { 600.0 } else { 500.0 }),
        PdfFontKind::Type3 { first_char, widths, font_matrix, .. } => code.checked_sub(*first_char).and_then(|index| widths.get(index as usize).copied()).map_or(500.0, |width| width * font_matrix[0] * 1000.0),
        PdfFontKind::Type0 { descendant, .. } => descendant.default_width,
    }
}

fn family(font: Option<&PdfFont>) -> &'static str {
    let name = font.map(PdfFont::base_font).unwrap_or_default();
    let name = name.split_once('+').map_or(name, |(_, rest)| rest);
    if name.contains("Courier") || name.contains("Mono") {
        "Courier"
    } else if name.contains("Times") || (name.contains("Serif") && !name.contains("Sans")) {
        "Times New Roman"
    } else {
        "Helvetica"
    }
}

/// 🖌️ The interpreter of one document; `styles` collects every distinct style across its pages.
pub struct Interpreter<'a> {
    pdf: &'a PdfSnapshot,
    pub styles: Vec<DrawStyle>,
    pub losses: Losses,
    nodes: Vec<DrawNode>,
    path: Vec<PathSegment>,
    current: [f64; 2],
    start: [f64; 2],
    pending_clip: Option<bool>,
    canvas: [f64; 2],
}

impl<'a> Interpreter<'a> {
    pub fn new(pdf: &'a PdfSnapshot) -> Self {
        Self { pdf, styles: Vec::new(), losses: Losses::default(), nodes: Vec::new(), path: Vec::new(), current: [0.0; 2], start: [0.0; 2], pending_clip: None, canvas: [0.0; 2] }
    }

    /// 📃️ The nodes one page paints, in painting order.
    pub fn page(&mut self, page: &PdfPage) -> Vec<DrawNode> {
        let (frame, width, height) = page_frame(page);
        self.canvas = [width, height];
        self.path.clear();
        self.pending_clip = None;
        self.run(page.content.iter(), State::new(frame), 0);
        std::mem::take(&mut self.nodes)
    }

    fn style(&mut self, mut style: DrawStyle) -> String {
        if let Some(known) = self.styles.iter().find(|known| {
            style.name.clone_from(&known.name);
            **known == style
        }) {
            return known.name.clone();
        }
        style.name = format!("s{}", self.styles.len() + 1);
        self.styles.push(style.clone());
        style.name
    }

    fn move_to(&mut self, to: [f64; 2]) {
        self.path.push(PathSegment::MoveTo { to: SemioPoint2 { x: to[0], y: to[1] } });
        self.current = to;
        self.start = to;
    }

    fn line_to(&mut self, to: [f64; 2]) {
        self.path.push(PathSegment::LineTo { to: SemioPoint2 { x: to[0], y: to[1] } });
        self.current = to;
    }

    fn curve_to(&mut self, c1: [f64; 2], c2: [f64; 2], to: [f64; 2]) {
        let point = |p: [f64; 2]| SemioPoint2 { x: p[0], y: p[1] };
        self.path.push(PathSegment::CubicTo { c1: point(c1), c2: point(c2), to: point(to) });
        self.current = to;
    }

    fn close(&mut self) {
        self.path.push(PathSegment::Close);
        self.current = self.start;
    }

    fn paint(&mut self, state: &mut State, fill: Option<DrawFillRule>, stroke: bool) {
        let segments = transformed_segments(&std::mem::take(&mut self.path), &state.ctm);
        if (fill.is_some() || stroke) && !segments.is_empty() {
            let scale = scale_of(&state.ctm);
            let paint = DrawPaint {
                gradient: None,
                cap: state.cap.filter(|_| stroke),
                join: state.join.filter(|_| stroke),
                miter_limit: state.miter.filter(|_| stroke),
                fill_rule: fill.filter(|rule| *rule == DrawFillRule::Evenodd),
                dash: if stroke { state.dash.iter().map(|length| length * scale).collect() } else { Vec::new() },
                clip: state.clips.last().map(|(clip, _)| clip.clone()).unwrap_or_default(),
            };
            let style = DrawStyle {
                name: String::new(),
                fill: fill.map(|_| rgba(state.fill, state.fill_alpha)),
                stroke: stroke.then(|| rgba(state.stroke, state.stroke_alpha)),
                stroke_width: stroke.then(|| (state.width * scale).max(0.1)),
                opacity: None,
                paint: (!paint.is_plain()).then_some(paint),
            };
            let style = self.style(style);
            self.nodes.push(DrawNode::Path { segments: segments.clone(), style: Some(style) });
        }
        if let Some(evenodd) = self.pending_clip.take() {
            state.clips.push((segments, evenodd));
        }
    }

    fn shade(&mut self, state: &State, name: &str) {
        let Some(gradient) = self.pdf.shadings.iter().find(|shading| shading.id == name).and_then(|shading| gradient(shading, &state.ctm)) else {
            self.losses.shadings += 1;
            return;
        };
        let [width, height] = self.canvas;
        let point = |x: f64, y: f64| SemioPoint2 { x, y };
        let (segments, evenodd) = state.clips.last().cloned().unwrap_or_else(|| {
            (vec![PathSegment::MoveTo { to: point(0.0, 0.0) }, PathSegment::LineTo { to: point(width, 0.0) }, PathSegment::LineTo { to: point(width, height) }, PathSegment::LineTo { to: point(0.0, height) }, PathSegment::Close], false)
        });
        let clip = state.clips.len().checked_sub(2).map(|index| state.clips[index].0.clone()).unwrap_or_default();
        let paint = DrawPaint { gradient: Some(gradient), cap: None, join: None, miter_limit: None, fill_rule: evenodd.then_some(DrawFillRule::Evenodd), dash: Vec::new(), clip };
        let opacity = (state.fill_alpha < 1.0).then_some(state.fill_alpha as f32);
        let style = self.style(DrawStyle { name: String::new(), fill: None, stroke: None, stroke_width: None, opacity, paint: Some(paint) });
        self.nodes.push(DrawNode::Path { segments, style: Some(style) });
    }

    fn show(&mut self, state: &State, matrix: &mut Affine, items: &[PdfTextArrayItem]) {
        let pdf = self.pdf;
        let font = pdf.fonts.iter().find(|font| font.id == state.font);
        let (mut value, mut advance) = (String::new(), 0.0);
        for item in items {
            match item {
                PdfTextArrayItem::Text { text } => {
                    for c in text.chars() {
                        let word = if c == ' ' { state.word_spacing } else { 0.0 };
                        advance += (glyph_width(font, u32::from(c)) / 1000.0 * state.size + state.char_spacing + word) * state.horizontal;
                        value.push(c);
                    }
                }
                PdfTextArrayItem::Codes { .. } => self.losses.text += 1,
                PdfTextArrayItem::Adjust { amount } => {
                    advance -= amount / 1000.0 * state.size * state.horizontal;
                    if *amount < -200.0 && !value.is_empty() && !value.ends_with(' ') {
                        value.push(' ');
                    }
                }
            }
        }
        let combined = compose_affine(&state.ctm, matrix);
        *matrix = compose_affine(matrix, &[1.0, 0.0, 0.0, 1.0, advance, 0.0]);
        let scale = combined[2].hypot(combined[3]);
        if value.trim().is_empty() || scale <= 0.0 || scale_of(&combined) <= 0.0 {
            return;
        }
        let at = transform_point(&combined, [0.0, state.rise]);
        let [a, b, c, d] = [combined[0] / scale, combined[1] / scale, -combined[2] / scale, -combined[3] / scale];
        let upright = (a - 1.0).abs() < 1e-9 && b.abs() < 1e-9 && c.abs() < 1e-9 && (d - 1.0).abs() < 1e-9;
        let (at, transform) = if upright {
            (at, None)
        } else {
            let determinant = a * d - b * c;
            ([(d * at[0] - c * at[1]) / determinant, (a * at[1] - b * at[0]) / determinant], Some(DrawingTextAffine { a, b, c, d, e: 0.0, f: 0.0 }))
        };
        let filled = matches!(state.mode % 4, 0 | 2);
        let stroked = matches!(state.mode % 4, 1 | 2);
        let style = self.style(DrawStyle {
            name: String::new(),
            fill: filled.then(|| rgba(state.fill, state.fill_alpha)),
            stroke: stroked.then(|| rgba(state.stroke, state.stroke_alpha)),
            stroke_width: stroked.then(|| (state.width * scale_of(&state.ctm)).max(0.1)),
            opacity: None,
            paint: state.clips.last().map(|(clip, _)| DrawPaint { gradient: None, cap: None, join: None, miter_limit: None, fill_rule: None, dash: Vec::new(), clip: clip.clone() }),
        });
        let metadata = DrawingSourceTextMetadata { family: DrawingNamedFamily::new(family(font).into()).ok(), size: DrawingSourceTextSize::unitless((state.size * scale).abs()).ok(), transform };
        self.nodes.push(DrawNode::Text { value, at: SemioPoint2 { x: at[0], y: at[1] }, style: Some(style), metadata: Some(metadata) });
    }

    fn color_space(&self, name: &str) -> Space {
        match name {
            "DeviceGray" | "G" => Space::Gray,
            "DeviceRGB" | "RGB" => Space::Rgb,
            "DeviceCMYK" | "CMYK" => Space::Cmyk,
            "Pattern" => Space::Pattern,
            _ => self.pdf.color_spaces.iter().find(|space| space.name == name).map_or(Space::Other, |space| space_of(&space.color_space)),
        }
    }

    fn run<'o>(&mut self, ops: impl Iterator<Item = &'o PdfOp>, mut state: State, depth: usize) {
        let mut saved = Vec::new();
        let mut matrix = IDENTITY;
        let mut line = IDENTITY;
        let next_line = |matrix: &mut Affine, line: &mut Affine, tx: f64, ty: f64| {
            *line = compose_affine(line, &[1.0, 0.0, 0.0, 1.0, tx, ty]);
            *matrix = *line;
        };
        let text_of = |text: &PdfTextString| match text {
            PdfTextString::Text { text } => PdfTextArrayItem::Text { text: text.clone() },
            PdfTextString::Codes { codes } => PdfTextArrayItem::Codes { codes: codes.clone() },
        };
        for op in ops {
            match op {
                PdfOp::Save => saved.push(state.clone()),
                PdfOp::Restore => state = saved.pop().unwrap_or(state),
                PdfOp::Transform { matrix } => state.ctm = compose_affine(&state.ctm, matrix),
                PdfOp::SetLineWidth { width } => state.width = *width,
                PdfOp::SetLineCap { cap } => {
                    state.cap = match cap {
                        PdfLineCap::Butt => None,
                        PdfLineCap::Round => Some(DrawLineCap::Round),
                        PdfLineCap::Square => Some(DrawLineCap::Square),
                    }
                }
                PdfOp::SetLineJoin { join } => {
                    state.join = match join {
                        PdfLineJoin::Miter => None,
                        PdfLineJoin::Round => Some(DrawLineJoin::Round),
                        PdfLineJoin::Bevel => Some(DrawLineJoin::Bevel),
                    }
                }
                PdfOp::SetMiterLimit { limit } => state.miter = (*limit != 4.0 && *limit != 10.0).then_some(*limit),
                PdfOp::SetDash { array, .. } => state.dash = array.clone(),
                PdfOp::SetExtGState { name } => {
                    if let Some(external) = self.pdf.ext_g_states.iter().find(|external| external.id == *name) {
                        state.width = external.line_width.unwrap_or(state.width);
                        state.fill_alpha = external.fill_alpha.unwrap_or(state.fill_alpha);
                        state.stroke_alpha = external.stroke_alpha.unwrap_or(state.stroke_alpha);
                        if let Some((array, _)) = &external.dash {
                            state.dash = array.clone();
                        }
                    }
                }
                PdfOp::MoveTo { x, y } => self.move_to([*x, *y]),
                PdfOp::LineTo { x, y } => self.line_to([*x, *y]),
                PdfOp::CurveTo { x1, y1, x2, y2, x3, y3 } => self.curve_to([*x1, *y1], [*x2, *y2], [*x3, *y3]),
                PdfOp::CurveToInitial { x2, y2, x3, y3 } => self.curve_to(self.current, [*x2, *y2], [*x3, *y3]),
                PdfOp::CurveToFinal { x1, y1, x3, y3 } => self.curve_to([*x1, *y1], [*x3, *y3], [*x3, *y3]),
                PdfOp::ClosePath => self.close(),
                PdfOp::Rectangle { x, y, width, height } => {
                    self.move_to([*x, *y]);
                    self.line_to([x + width, *y]);
                    self.line_to([x + width, y + height]);
                    self.line_to([*x, y + height]);
                    self.close();
                }
                PdfOp::Stroke => self.paint(&mut state, None, true),
                PdfOp::CloseStroke => {
                    self.close();
                    self.paint(&mut state, None, true);
                }
                PdfOp::Fill => self.paint(&mut state, Some(DrawFillRule::Nonzero), false),
                PdfOp::FillEvenOdd => self.paint(&mut state, Some(DrawFillRule::Evenodd), false),
                PdfOp::FillStroke => self.paint(&mut state, Some(DrawFillRule::Nonzero), true),
                PdfOp::FillStrokeEvenOdd => self.paint(&mut state, Some(DrawFillRule::Evenodd), true),
                PdfOp::CloseFillStroke => {
                    self.close();
                    self.paint(&mut state, Some(DrawFillRule::Nonzero), true);
                }
                PdfOp::CloseFillStrokeEvenOdd => {
                    self.close();
                    self.paint(&mut state, Some(DrawFillRule::Evenodd), true);
                }
                PdfOp::EndPath => self.paint(&mut state, None, false),
                PdfOp::Clip => self.pending_clip = Some(false),
                PdfOp::ClipEvenOdd => self.pending_clip = Some(true),
                PdfOp::SetFillGray { gray } => (state.fill_space, state.fill) = (Space::Gray, [*gray; 3]),
                PdfOp::SetStrokeGray { gray } => (state.stroke_space, state.stroke) = (Space::Gray, [*gray; 3]),
                PdfOp::SetFillRgb { r, g, b } => (state.fill_space, state.fill) = (Space::Rgb, [*r, *g, *b]),
                PdfOp::SetStrokeRgb { r, g, b } => (state.stroke_space, state.stroke) = (Space::Rgb, [*r, *g, *b]),
                PdfOp::SetFillCmyk { c, m, y, k } => (state.fill_space, state.fill) = (Space::Cmyk, cmyk(*c, *m, *y, *k)),
                PdfOp::SetStrokeCmyk { c, m, y, k } => (state.stroke_space, state.stroke) = (Space::Cmyk, cmyk(*c, *m, *y, *k)),
                PdfOp::SetFillColorSpace { name } => (state.fill_space, state.fill) = (self.color_space(name), [0.0; 3]),
                PdfOp::SetStrokeColorSpace { name } => (state.stroke_space, state.stroke) = (self.color_space(name), [0.0; 3]),
                PdfOp::SetFillColor { components } => state.fill = components_rgb(state.fill_space, components).unwrap_or(state.fill),
                PdfOp::SetStrokeColor { components } => state.stroke = components_rgb(state.stroke_space, components).unwrap_or(state.stroke),
                PdfOp::SetFillColorN { components, pattern } => {
                    self.losses.patterns += usize::from(pattern.is_some());
                    state.fill = if pattern.is_some() { [0.5; 3] } else { components_rgb(state.fill_space, components).unwrap_or(state.fill) };
                }
                PdfOp::SetStrokeColorN { components, pattern } => {
                    self.losses.patterns += usize::from(pattern.is_some());
                    state.stroke = if pattern.is_some() { [0.5; 3] } else { components_rgb(state.stroke_space, components).unwrap_or(state.stroke) };
                }
                PdfOp::PaintShading { name } => self.shade(&state, name),
                PdfOp::PaintXObject { name } => {
                    let pdf = self.pdf;
                    if let Some(form) = pdf.forms.iter().find(|form| form.id == *name).filter(|_| depth < MAXIMUM_FORM_DEPTH) {
                        let mut inner = state.clone();
                        inner.ctm = compose_affine(&state.ctm, &form.matrix);
                        self.run(form.content.iter(), inner, depth + 1);
                    } else if pdf.images.iter().any(|image| image.id == *name) {
                        self.losses.images += 1;
                    } else {
                        self.losses.forms += 1;
                    }
                }
                PdfOp::InlineImage { .. } => self.losses.images += 1,
                PdfOp::BeginText => (matrix, line) = (IDENTITY, IDENTITY),
                PdfOp::SetFont { name, size } => (state.font, state.size) = (name.clone(), *size),
                PdfOp::SetCharSpacing { spacing } => state.char_spacing = *spacing,
                PdfOp::SetWordSpacing { spacing } => state.word_spacing = *spacing,
                PdfOp::SetHorizontalScale { scale } => state.horizontal = scale / 100.0,
                PdfOp::SetLeading { leading } => state.leading = *leading,
                PdfOp::SetTextRise { rise } => state.rise = *rise,
                PdfOp::SetTextRenderingMode { mode } => state.mode = *mode,
                PdfOp::MoveText { tx, ty } => next_line(&mut matrix, &mut line, *tx, *ty),
                PdfOp::MoveTextSetLeading { tx, ty } => {
                    state.leading = -ty;
                    next_line(&mut matrix, &mut line, *tx, *ty);
                }
                PdfOp::SetTextMatrix { matrix: set } => (matrix, line) = (*set, *set),
                PdfOp::NextLine => next_line(&mut matrix, &mut line, 0.0, -state.leading),
                PdfOp::ShowText { text } => self.show(&state, &mut matrix, &[text_of(text)]),
                PdfOp::ShowTextArray { items } => self.show(&state, &mut matrix, items),
                PdfOp::NextLineShowText { text } => {
                    next_line(&mut matrix, &mut line, 0.0, -state.leading);
                    self.show(&state, &mut matrix, &[text_of(text)]);
                }
                PdfOp::NextLineShowTextSpaced { word_spacing, char_spacing, text } => {
                    (state.word_spacing, state.char_spacing) = (*word_spacing, *char_spacing);
                    next_line(&mut matrix, &mut line, 0.0, -state.leading);
                    self.show(&state, &mut matrix, &[text_of(text)]);
                }
                PdfOp::Unknown { .. } => self.losses.operators += 1,
                _ => {}
            }
        }
    }
}
