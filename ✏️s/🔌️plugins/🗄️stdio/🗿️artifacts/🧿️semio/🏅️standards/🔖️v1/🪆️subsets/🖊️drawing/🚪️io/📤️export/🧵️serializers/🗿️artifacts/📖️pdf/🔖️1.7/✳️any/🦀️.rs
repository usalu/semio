//! 📤️ `s.stdio.semio/v1/drawing` → `pdf` (1.7) — one page the size of the canvas carrying every
//! visible layer as real content-stream operators, in the painting model the svg and png leaves
//! share: a `Path` fills (non-zero) then strokes with the style's caps, joins, miter limit (4
//! where none is stated) and dashes, a gradient is an axial or radial shading inside the path, a clip is a
//! clipping path, a node without a style fills black, `opacity` becomes an ExtGState alpha, and a `Group`'s transform is a `cm` inside a
//! `q`/`Q` pair. `Text` honours its family, size, transform and line breaks: a shipped family is painted as
//! the same glyph outlines the png leaf paints, under an invisible Helvetica layer that keeps the page
//! searchable, and a standard-14 family is shown as real text. Drawing space is y-down and PDF space
//! y-up, so one base `cm` flips the page and every coordinate is written verbatim.
//! Quadratic segments are raised to cubics exactly; arcs become at most one cubic per quarter turn.
//!
//! 🔖 Documented lossiness, each reported as a [`Notice`]: an `Image` node is left out, shipped-family text
//! outside Latin-1 is painted but not searchable, a standard-14 text outside Latin-1 is painted as Anta, and the
//! opacities of one gradient's stops are averaged because a shading carries colour only.
//!
//! @see https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;

use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioRgba};
use semio_s_artifact_stdio_semio_drawing_png_export::text::{drawing_text_baselines, drawing_text_outline, drawing_text_typography, paintable_drawing, DrawingPaintRefusal, DrawingTextFace};
use semio_framework_2d::text::DrawingTextFamily;
use semio_s_artifact_stdio_semio_drawing::io::refusal::{note_loss, DrawingLossCode, Notice, Noticed};
use semio_framework_2d::text::DrawingSourceTextMetadata;
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{arc_to_cubics, semio_transform_affine};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawFillRule, DrawGradient, DrawGradientKind, DrawLineCap, DrawLineJoin, DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_pdf_lower::standards::v1_7::subsets::base::schema::snapshot::{PdfColorSpace, PdfExtGState, PdfFont, PdfFunction, PdfLineCap, PdfLineJoin, PdfOp, PdfPage, PdfShading, PdfShadingKind, PdfTextString};
use semio_s_artifact_stdio_pdf_lower::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("drawing") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.pdf", standard: StandardId("1.7"), subset: SubsetId::ANY };
const STANDARD_FONTS: [(&str, &str); 3] = [("F1", "Helvetica"), ("F2", "Times-Roman"), ("F3", "Courier")];
const SEARCH_FONT: &str = "Helvetica";
const INVISIBLE: u32 = 3;

/// 🕳️ Whether a style fills by the even-odd rule.
fn evenodd(style: Option<&DrawStyle>) -> bool {
    style.and_then(|style| style.paint.as_ref()).is_some_and(|paint| paint.fill_rule == Some(DrawFillRule::Evenodd))
}

struct Painter<'a> {
    styles: &'a [DrawStyle],
    ops: Vec<PdfOp>,
    states: Vec<PdfExtGState>,
    fonts: [bool; 3],
    shadings: Vec<PdfShading>,
    losses: Vec<Notice>,
}

impl Painter<'_> {
    fn alpha_state(&mut self, fill_alpha: f64, stroke_alpha: f64) -> Option<String> {
        if fill_alpha >= 1.0 && stroke_alpha >= 1.0 {
            return None;
        }
        if let Some(state) = self.states.iter().find(|s| s.fill_alpha == Some(fill_alpha) && s.stroke_alpha == Some(stroke_alpha)) {
            return Some(state.id.clone());
        }
        let id = format!("GS{}", self.states.len() + 1);
        self.states.push(PdfExtGState { id: id.clone(), fill_alpha: Some(fill_alpha), stroke_alpha: Some(stroke_alpha), ..PdfExtGState::default() });
        Some(id)
    }

    fn path(&mut self, segments: &[PathSegment]) -> bool {
        let mut pen = [0.0, 0.0];
        let mut start = [0.0, 0.0];
        let mut drew = false;
        for segment in segments {
            match segment {
                PathSegment::MoveTo { to } => {
                    pen = [to.x, to.y];
                    start = pen;
                    self.ops.push(PdfOp::MoveTo { x: to.x, y: to.y });
                }
                PathSegment::LineTo { to } => {
                    pen = [to.x, to.y];
                    drew = true;
                    self.ops.push(PdfOp::LineTo { x: to.x, y: to.y });
                }
                PathSegment::CubicTo { c1, c2, to } => {
                    pen = [to.x, to.y];
                    drew = true;
                    self.ops.push(PdfOp::CurveTo { x1: c1.x, y1: c1.y, x2: c2.x, y2: c2.y, x3: to.x, y3: to.y });
                }
                PathSegment::QuadTo { c, to } => {
                    let (c1, c2) = ([pen[0] + 2.0 / 3.0 * (c.x - pen[0]), pen[1] + 2.0 / 3.0 * (c.y - pen[1])], [to.x + 2.0 / 3.0 * (c.x - to.x), to.y + 2.0 / 3.0 * (c.y - to.y)]);
                    pen = [to.x, to.y];
                    drew = true;
                    self.ops.push(PdfOp::CurveTo { x1: c1[0], y1: c1[1], x2: c2[0], y2: c2[1], x3: to.x, y3: to.y });
                }
                PathSegment::ArcTo { rx, ry, x_rotation, large_arc, sweep, to } => {
                    for [c1, c2, end] in arc_to_cubics(pen, *rx, *ry, *x_rotation, *large_arc, *sweep, [to.x, to.y]) {
                        self.ops.push(PdfOp::CurveTo { x1: c1[0], y1: c1[1], x2: c2[0], y2: c2[1], x3: end[0], y3: end[1] });
                    }
                    pen = [to.x, to.y];
                    drew = true;
                }
                PathSegment::Close => {
                    pen = start;
                    self.ops.push(PdfOp::ClosePath);
                }
            }
        }
        drew
    }

    fn style(&self, name: Option<&str>) -> Option<DrawStyle> {
        name.and_then(|name| self.styles.iter().find(|s| s.name == name)).cloned()
    }

    fn pen(&mut self, color: SemioRgba, width: f64, style: Option<&DrawStyle>) {
        let paint = style.and_then(|style| style.paint.as_ref());
        let cap = match paint.and_then(|paint| paint.cap).unwrap_or_default() {
            DrawLineCap::Butt => PdfLineCap::Butt,
            DrawLineCap::Round => PdfLineCap::Round,
            DrawLineCap::Square => PdfLineCap::Square,
        };
        let join = match paint.and_then(|paint| paint.join).unwrap_or_default() {
            DrawLineJoin::Miter => PdfLineJoin::Miter,
            DrawLineJoin::Round => PdfLineJoin::Round,
            DrawLineJoin::Bevel => PdfLineJoin::Bevel,
        };
        let limit = paint.and_then(|paint| paint.miter_limit).unwrap_or(4.0);
        self.ops.extend([PdfOp::SetStrokeRgb { r: f64::from(color.r), g: f64::from(color.g), b: f64::from(color.b) }, PdfOp::SetLineWidth { width }, PdfOp::SetLineCap { cap }, PdfOp::SetLineJoin { join }, PdfOp::SetMiterLimit { limit }]);
        if let Some(paint) = paint.filter(|paint| !paint.dash.is_empty()) {
            self.ops.push(PdfOp::SetDash { array: paint.dash.clone(), phase: 0.0 });
        }
    }

    fn clip(&mut self, style: Option<&DrawStyle>) {
        let Some(paint) = style.and_then(|style| style.paint.as_ref()).filter(|paint| !paint.clip.is_empty()) else { return };
        let clip = paint.clip.clone();
        self.path(&clip);
        self.ops.extend([PdfOp::Clip, PdfOp::EndPath]);
    }

    /// 🖍️ Sets alpha, colours and pen; answers whether the node fills with a solid colour and whether it strokes.
    fn paint(&mut self, style: Option<&DrawStyle>, solid_fill: bool) -> (bool, bool) {
        let black = SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
        let (fill, stroke, width, opacity) = match style {
            Some(s) => (s.fill, s.stroke.filter(|_| s.stroke_width.unwrap_or(1.0) > 0.0), s.stroke_width.unwrap_or(1.0), f64::from(s.opacity.unwrap_or(1.0))),
            None => (Some(black), None, 1.0, 1.0),
        };
        let fill = fill.filter(|_| solid_fill);
        if fill.is_none() && stroke.is_none() {
            return (false, false);
        }
        let fill_alpha = fill.map_or(1.0, |c| (f64::from(c.a) * opacity).clamp(0.0, 1.0));
        let stroke_alpha = stroke.map_or(1.0, |c| (f64::from(c.a) * opacity).clamp(0.0, 1.0));
        if let Some(state) = self.alpha_state(fill_alpha, stroke_alpha) {
            self.ops.push(PdfOp::SetExtGState { name: state });
        }
        if let Some(c) = fill {
            self.ops.push(PdfOp::SetFillRgb { r: f64::from(c.r), g: f64::from(c.g), b: f64::from(c.b) });
        }
        if let Some(c) = stroke {
            self.pen(c, width, style);
        }
        (fill.is_some(), stroke.is_some())
    }

    /// 🌈️ Paints `gradient` inside `segments` as a shading clipped to the path.
    fn shade(&mut self, segments: &[PathSegment], gradient: &DrawGradient, style: &DrawStyle) {
        let Some(first) = gradient.stops.first().copied() else { return };
        let mut stops = gradient.stops.clone();
        if first.offset > 0.0 {
            stops.insert(0, semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawGradientStop { offset: 0.0, ..first });
        }
        let last = *stops.last().expect("non-empty");
        if last.offset < 1.0 || stops.len() < 2 {
            stops.push(semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawGradientStop { offset: 1.0, ..last });
        }
        let alpha = stops.iter().map(|stop| f64::from(stop.color.a)).sum::<f64>() / stops.len() as f64;
        if stops.iter().any(|stop| stop.color.a != first.color.a) {
            note_loss(&mut self.losses, DrawingLossCode::GradientStopOpacity, &style.name);
        }
        let rgb = |color: SemioRgba| vec![f64::from(color.r), f64::from(color.g), f64::from(color.b)];
        let functions: Vec<PdfFunction> = stops.windows(2).map(|pair| PdfFunction::Exponential { domain: vec![0.0, 1.0], range: None, c0: rgb(pair[0].color), c1: rgb(pair[1].color), n: 1.0 }).collect();
        let mut bounds = Vec::new();
        for stop in &stops[1..stops.len() - 1] {
            let floor = bounds.last().copied().unwrap_or(0.0);
            bounds.push(stop.offset.max(floor + 1e-6).min(1.0 - 1e-6));
        }
        let encode = functions.iter().flat_map(|_| [0.0, 1.0]).collect();
        let function = PdfFunction::Stitching { domain: vec![0.0, 1.0], range: None, functions, bounds, encode };
        let kind = match gradient.kind {
            DrawGradientKind::Linear => PdfShadingKind::Axial { coords: [gradient.start.x, gradient.start.y, gradient.end.x, gradient.end.y], domain: None, function, extend: [true, true] },
            DrawGradientKind::Radial => PdfShadingKind::Radial { coords: [gradient.start.x, gradient.start.y, 0.0, gradient.start.x, gradient.start.y, gradient.radius], domain: None, function, extend: [true, true] },
        };
        let name = format!("Sh{}", self.shadings.len() + 1);
        self.shadings.push(PdfShading { id: name.clone(), color_space: PdfColorSpace::DeviceRgb, kind, background: None, bbox: None, anti_alias: false, extra: Vec::new() });
        self.ops.push(PdfOp::Save);
        self.path(segments);
        self.ops.extend([if evenodd(Some(style)) { PdfOp::ClipEvenOdd } else { PdfOp::Clip }, PdfOp::EndPath]);
        let alpha = (alpha * f64::from(style.opacity.unwrap_or(1.0))).clamp(0.0, 1.0);
        if let Some(state) = self.alpha_state(alpha, 1.0) {
            self.ops.push(PdfOp::SetExtGState { name: state });
        }
        if let Some(m) = gradient.transform {
            self.ops.push(PdfOp::Transform { matrix: m.as_array() });
        }
        self.ops.extend([PdfOp::PaintShading { name }, PdfOp::Restore]);
    }

    fn shape(&mut self, segments: &[PathSegment], style: Option<&str>) {
        let style = self.style(style);
        let style = style.as_ref();
        self.ops.push(PdfOp::Save);
        self.clip(style);
        let gradient = style.and_then(|style| Some((style.paint.as_ref()?.gradient.clone()?, style)));
        if let Some((gradient, style)) = &gradient {
            self.shade(segments, gradient, style);
        }
        let (fill, stroke) = self.paint(style, gradient.is_none());
        if fill || stroke {
            let drew = self.path(segments);
            self.ops.push(match (drew, fill, stroke) {
                (false, _, _) => PdfOp::EndPath,
                (true, true, true) if evenodd(style) => PdfOp::FillStrokeEvenOdd,
                (true, true, true) => PdfOp::FillStroke,
                (true, true, false) if evenodd(style) => PdfOp::FillEvenOdd,
                (true, true, false) => PdfOp::Fill,
                (true, false, _) => PdfOp::Stroke,
            });
        }
        self.ops.push(PdfOp::Restore);
    }

    fn show(&mut self, line: String, at: SemioPoint2, font: &str, size: f64, mode: u32) {
        let Some(index) = STANDARD_FONTS.iter().position(|(_, base)| *base == font) else { return };
        self.fonts[index] = true;
        self.ops.extend([PdfOp::Save, PdfOp::Transform { matrix: [1.0, 0.0, 0.0, -1.0, at.x, at.y] }, PdfOp::BeginText]);
        if mode != 0 {
            self.ops.push(PdfOp::SetTextRenderingMode { mode });
        }
        self.ops.extend([
            PdfOp::SetFont { name: STANDARD_FONTS[index].0.into(), size },
            PdfOp::SetTextMatrix { matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] },
            PdfOp::ShowText { text: PdfTextString::text(line) },
            PdfOp::EndText,
            PdfOp::Restore,
        ]);
    }

    fn text(&mut self, value: &str, at: SemioPoint2, style: Option<&str>, metadata: Option<&DrawingSourceTextMetadata>) -> Result<(), DrawingPaintRefusal> {
        let typography = drawing_text_typography(metadata, value, &mut self.losses);
        if typography.size <= 0.0 {
            return Ok(());
        }
        let latin = |line: &str| line.chars().all(|c| matches!(c, ' '..='~' | '\u{a0}'..='\u{ff}'));
        let lines = drawing_text_baselines(value, at, typography.size);
        let face = match typography.face {
            DrawingTextFace::Standard(font) if !lines.iter().all(|(line, _)| latin(line)) => {
                note_loss(&mut self.losses, DrawingLossCode::FontSubstituted, font);
                DrawingTextFace::Shipped(DrawingTextFamily::Anta)
            }
            face => face,
        };
        self.ops.extend([PdfOp::Save, PdfOp::Transform { matrix: typography.matrix }]);
        match face {
            DrawingTextFace::Shipped(family) => {
                let outline = drawing_text_outline(value, at, typography.size, family, &mut self.losses)?;
                self.shape(&outline, style);
                if lines.iter().any(|(line, _)| !latin(line)) {
                    note_loss(&mut self.losses, DrawingLossCode::TextUnsearchable, value);
                }
                for (line, baseline) in lines.into_iter().filter(|(line, _)| !line.is_empty() && latin(line)) {
                    self.show(line, baseline, SEARCH_FONT, typography.size, INVISIBLE);
                }
            }
            DrawingTextFace::Standard(font) => {
                let style = self.style(style);
                let style = style.as_ref();
                self.ops.push(PdfOp::Save);
                self.clip(style);
                let flat = style.and_then(|style| style.paint.as_ref()?.gradient.as_ref()?.stops.last().map(|stop| (stop.color, style.name.clone())));
                if let Some((color, name)) = &flat {
                    note_loss(&mut self.losses, DrawingLossCode::GradientFlattened, name);
                    self.ops.push(PdfOp::SetFillRgb { r: f64::from(color.r), g: f64::from(color.g), b: f64::from(color.b) });
                }
                let (solid, stroke) = self.paint(style, flat.is_none());
                if solid || stroke || flat.is_some() {
                    let mode = match (solid || flat.is_some(), stroke) {
                        (true, true) => 2,
                        (false, true) => 1,
                        _ => 0,
                    };
                    for (line, baseline) in lines.into_iter().filter(|(line, _)| !line.is_empty()) {
                        self.show(line, baseline, font, typography.size, mode);
                    }
                }
                self.ops.push(PdfOp::Restore);
            }
        }
        self.ops.push(PdfOp::Restore);
        Ok(())
    }

    fn node(&mut self, node: &DrawNode) -> Result<(), DrawingPaintRefusal> {
        match node {
            DrawNode::Group { transform, children } => {
                self.ops.push(PdfOp::Save);
                self.ops.push(PdfOp::Transform { matrix: semio_transform_affine(transform) });
                for child in children {
                    self.node(child)?;
                }
                self.ops.push(PdfOp::Restore);
                Ok(())
            }
            DrawNode::Path { segments, style } => {
                self.shape(segments, style.as_deref());
                Ok(())
            }
            DrawNode::Text { value, at, style, metadata } => self.text(value, *at, style.as_deref(), metadata.as_ref()),
            DrawNode::Image { width, height, mime, .. } => {
                if *width > 0.0 && *height > 0.0 {
                    note_loss(&mut self.losses, DrawingLossCode::ImageDropped, mime);
                }
                Ok(())
            }
        }
    }
}

/// 📄️ The drawing as a one-page vector PDF (see the module doc for the painting model).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn drawing_to_pdf(drawing: &SemioDrawingSnapshot) -> Result<PdfSnapshot, DrawingPaintRefusal> {
    Ok(drawing_to_pdf_reporting(drawing)?.value)
}

/// 🩹️ The one-page PDF of `drawing` and what had to be adjusted to write it.
pub fn drawing_to_pdf_reporting(drawing: &SemioDrawingSnapshot) -> Result<Noticed<PdfSnapshot>, DrawingPaintRefusal> {
    let mut losses = Vec::new();
    let drawing = &paintable_drawing(drawing, &mut losses)?;
    let (width, height) = (drawing.canvas.width, drawing.canvas.height);
    if !(width > 0.0 && height > 0.0) {
        return Err(DrawingPaintRefusal::CanvasSize);
    }
    let mut painter = Painter { styles: &drawing.styles, ops: vec![PdfOp::Save, PdfOp::Transform { matrix: [1.0, 0.0, 0.0, -1.0, 0.0, height] }], states: Vec::new(), fonts: [false; 3], shadings: Vec::new(), losses };
    if let Some(background) = &drawing.canvas.background {
        painter.ops.extend([PdfOp::SetFillRgb { r: f64::from(background.r), g: f64::from(background.g), b: f64::from(background.b) }, PdfOp::Rectangle { x: 0.0, y: 0.0, width, height }, PdfOp::Fill]);
    }
    for layer in drawing.layers.iter().filter(|layer| layer.visible) {
        painter.node(&layer.root)?;
    }
    painter.ops.push(PdfOp::Restore);
    let mut page = PdfPage::new(width, height);
    page.content = painter.ops.into_iter().collect();
    let mut snapshot = PdfSnapshot { pages: vec![page], ext_g_states: painter.states, shadings: painter.shadings, ..PdfSnapshot::default() };
    for ((id, base), used) in STANDARD_FONTS.into_iter().zip(painter.fonts) {
        if used {
            snapshot.fonts.push(PdfFont::standard(id, base));
        }
    }
    Ok(Noticed { value: snapshot, notices: painter.losses })
}

//#region 🔖️Serializer
pub struct SemioDrawingToPdf;

impl ArtifactSerializer for SemioDrawingToPdf {
    type From = SemioDrawingSnapshot;
    type Into = PdfSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        drawing_to_pdf(from).map_err(|detail| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, detail.to_string())))
    }
}
//#endregion 🔖️Serializer

//#region 🔌️Conversion
/// 🧾️ This leaf's composer row, built once.
pub fn entries() -> &'static [semio_plugin::io::ComposerEntry] {
    static ENTRIES: std::sync::OnceLock<Vec<semio_plugin::io::ComposerEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| vec![semio_plugin::serializer_entry_of::<SemioDrawingToPdf>()]).as_slice()
}

/// 🔌️ Registers and declares the `drawing` → pdf composer row; a composition root that offers pdf names it next to the
/// subset's own export conversion.
pub const CONVERSION: semio_s_artifact_stdio_semio_base::SemioConversion = semio_s_artifact_stdio_semio_base::SemioConversion { declare, register };

fn declare(builder: semio_plugin::app::ArtifactDeclarationBuilder<semio_plugin::app::DeclarationReady>) -> semio_plugin::app::ArtifactDeclarationBuilder<semio_plugin::app::DeclarationReady> {
    static COMPOSERS: std::sync::OnceLock<Vec<semio_plugin::io::ComposerEntry>> = std::sync::OnceLock::new();
    builder.composers(semio_s_artifact_stdio_semio_base::semio_written(entries(), &COMPOSERS))
}

fn register() {
    semio_plugin::io::register_composer_entries(entries()).expect("static Stdio registration must be available and conflict-free");
}
//#endregion 🔌️Conversion

//#region 📄️Encoding
/// 📄️ The file bytes of `drawing` as a PDF declaring `version` (empty: 1.7) — the one pdf writer every domain artifact
/// that projects into a drawing calls.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn encode_drawing_pdf(drawing: &SemioDrawingSnapshot, version: &str) -> Result<Vec<u8>, String> {
    Ok(encode_drawing_pdf_reporting(drawing, version)?.value)
}

/// 🩹️ [`encode_drawing_pdf`] with what had to be adjusted.
pub fn encode_drawing_pdf_reporting(drawing: &SemioDrawingSnapshot, version: &str) -> Result<Noticed<Vec<u8>>, String> {
    use semio_s_artifact_stdio_pdf_conformance_support::standards::v1_7::subsets::base::modules::writer::{serialize_document, DocumentTrailer, WriteOptions};
    use semio_s_artifact_stdio_pdf_lower::standards::v1_7::subsets::base::modules::lower::{lower_document, LowerOptions};
    let version = if version.is_empty() { "1.7" } else { version };
    if !version.bytes().all(|byte| byte.is_ascii_digit() || byte == b'.') {
        return Err(semio_s_artifact_stdio_pdf_lower::standards::v1_7::subsets::base::io::error::PdfEngineError::Malformed("declared PDF version is not numeric".into()).to_string());
    }
    let Noticed { value: mut pdf, notices } = drawing_to_pdf_reporting(drawing).map_err(|refusal| refusal.to_string())?;
    pdf.declared_version = version.into();
    let document = lower_document(&pdf, 1, LowerOptions::default()).map_err(|error| error.to_string())?;
    let trailer = DocumentTrailer { root: document.root, info: document.info, id: pdf.document_id, extra: Vec::new() };
    Ok(Noticed { value: serialize_document(version, &document.objects, &trailer, &WriteOptions::default()).map_err(|error| error.to_string())?, notices })
}
//#endregion 📄️Encoding

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
