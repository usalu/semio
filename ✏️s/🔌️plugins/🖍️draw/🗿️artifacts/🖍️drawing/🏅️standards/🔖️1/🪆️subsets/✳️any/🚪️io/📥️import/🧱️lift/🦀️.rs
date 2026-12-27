//! 🧱️ The one lift from the semio drawing hub into a Draw document, and what an import could not hold, counted by kind.
use std::collections::BTreeMap;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::affine::drawing_matrix_to_transform;
use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily;
use semio_s_artifact_draw_drawing_model::stroke::{StrokeCap, StrokeJoin};
use semio_s_artifact_draw_drawing_model::{DrawingArtboard, DrawingAttributes, DrawingGroupBody, DrawingLayerBase, DrawingLayerNode, DrawingPathBody, DrawingTextBody, FillStyle, PathSegment, StrokeStyle};
use semio_s_artifact_stdio_semio_drawing::schema::geometry::semio_transform_affine;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawFillRule, DrawLineCap, DrawLineJoin, DrawNode, DrawStyle, PathSegment as SemioSegment, SemioDrawingSnapshot};
use semio_framework_diagnostic::{Diagnostic, FaultCode, FaultScope, Severity};

const ARTBOARD_MAXIMUM: f64 = semio_s_artifact_draw_drawing_geometry::view::DRAWING_ARTBOARD_MAXIMUM;
const IDENTITY: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
/// 🔢️ The most layer nodes one import builds; the rest is counted as left out.
pub const NODE_LIMIT: usize = 65_536;

/// 🗂️ The kinds of source content Draw leaves out or changes, in notice order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dropped { Image, Block, Entity, LineType, Gradient, Pattern, Clip, Mask, Annotation, Font, ColorSpace, HiddenText, Tilted, Overflow }

impl Dropped {
    /// 🔑️ The language-neutral key, shared with the fixtures.
    pub fn key(self) -> &'static str {
        match self { Self::Image => "image", Self::Block => "block", Self::Entity => "entity", Self::LineType => "line-type", Self::Gradient => "gradient", Self::Pattern => "pattern", Self::Clip => "clip", Self::Mask => "mask", Self::Annotation => "annotation", Self::Font => "font", Self::ColorSpace => "color-space", Self::HiddenText => "hidden-text", Self::Tilted => "tilted-geometry", Self::Overflow => "too-many-objects" }
    }
    /// 🏷️ The notice code of the warning that this kind was left out.
    pub fn code(self) -> &'static str {
        match self { Self::Image => "drawing.import.dropped-image", Self::Block => "drawing.import.dropped-block", Self::Entity => "drawing.import.dropped-entity", Self::LineType => "drawing.import.dropped-line-type", Self::Gradient => "drawing.import.dropped-gradient", Self::Pattern => "drawing.import.dropped-pattern", Self::Clip => "drawing.import.dropped-clip", Self::Mask => "drawing.import.dropped-mask", Self::Annotation => "drawing.import.dropped-annotation", Self::Font => "drawing.import.dropped-font", Self::ColorSpace => "drawing.import.dropped-color-space", Self::HiddenText => "drawing.import.dropped-hidden-text", Self::Tilted => "drawing.import.dropped-tilted-geometry", Self::Overflow => "drawing.import.dropped-too-many-objects" }
    }
    fn label(self, german: bool) -> &'static str {
        let (en, de) = match self {
            Self::Image => ("images", "Bilder"), Self::Block => ("block references", "Blockreferenzen"), Self::Entity => ("unsupported entities", "nicht unterstützte Elemente"),
            Self::LineType => ("line types", "Linientypen"), Self::Gradient => ("gradients", "Verläufe"), Self::Pattern => ("pattern fills", "Musterfüllungen"), Self::Clip => ("clipping paths", "Beschneidungspfade"),
            Self::Mask => ("masks", "Masken"), Self::Annotation => ("annotations", "Anmerkungen"), Self::Font => ("fonts replaced by Anta", "durch Anta ersetzte Schriften"), Self::ColorSpace => ("colour spaces shown in black", "in Schwarz gezeigte Farbräume"),
            Self::HiddenText => ("invisible text", "unsichtbarer Text"), Self::Tilted => ("tilted or three-dimensional objects", "geneigte oder räumliche Objekte"), Self::Overflow => ("objects beyond the import limit", "Objekte über der Importgrenze"),
        };
        if german { de } else { en }
    }
}

/// 🧾️ What one import left out, per kind.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Losses(pub BTreeMap<Dropped, usize>);

impl Losses {
    pub fn add(&mut self, kind: Dropped) {
        self.add_many(kind, 1);
    }
    pub fn add_many(&mut self, kind: Dropped, count: usize) {
        if count > 0 {
            *self.0.entry(kind).or_insert(0) += count;
        }
    }
    /// 📣️ One sentence with a count per kind; empty when nothing was dropped.
    pub fn notice(&self, format: &str, german: bool) -> String {
        if self.0.is_empty() {
            return String::new();
        }
        let parts = self.0.iter().map(|(kind, count)| format!("{} ×{count}", kind.label(german))).collect::<Vec<_>>().join(", ");
        if german { format!("Nicht aus der {format}-Datei übernommen: {parts}.") } else { format!("Not imported from the {format} file: {parts}.") }
    }
    /// ⚠️ One warning per dropped kind.
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        self.0.iter().map(|(kind, count)| Diagnostic { code: FaultCode::new(kind.code()), severity: Severity::Warning, span: Default::default(), message: format!("{} ×{count}", kind.key()), expected: None, scope: FaultScope::default() }).collect()
    }
}

/// 📥️ An imported document and what its source stated that the document does not hold.
#[derive(Clone, Debug)]
pub struct Imported {
    pub snapshot: DrawingSnapshot,
    pub losses: Losses,
}

struct Lift<'a> {
    styles: BTreeMap<&'a str, &'a DrawStyle>,
    losses: Losses,
    nodes: usize,
}

fn base(id: &str, name: &str, matrix: [f64; 6], attributes: DrawingAttributes) -> DrawingLayerBase {
    DrawingLayerBase { id: id.into(), name: name.into(), visible: true, locked: false, opacity: 1.0, blend_mode: "normal".into(), transform: drawing_matrix_to_transform(matrix), attributes }
}

fn rgba(color: semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba) -> [f64; 4] {
    let exact = |channel: f32| (f64::from(channel) * 1e6).round() / 1e6;
    [exact(color.r), exact(color.g), exact(color.b), exact(color.a)]
}

fn segment(value: &SemioSegment) -> PathSegment {
    match *value {
        SemioSegment::MoveTo { to } => PathSegment::Move { to: [to.x, to.y] },
        SemioSegment::LineTo { to } => PathSegment::Line { to: [to.x, to.y] },
        SemioSegment::QuadTo { c, to } => PathSegment::Quad { ctrl: [c.x, c.y], to: [to.x, to.y] },
        SemioSegment::CubicTo { c1, c2, to } => PathSegment::Cubic { ctrl1: [c1.x, c1.y], ctrl2: [c2.x, c2.y], to: [to.x, to.y] },
        SemioSegment::ArcTo { rx, ry, x_rotation, large_arc, sweep, to } => PathSegment::Arc { rx, ry, rotation: x_rotation, large_arc, sweep, to: [to.x, to.y] },
        SemioSegment::Close => PathSegment::Close,
    }
}

impl Lift<'_> {
    fn attributes(&mut self, style: Option<&str>, text: bool) -> (DrawingAttributes, f64) {
        let mut attributes = DrawingAttributes::default();
        let black = [0.0, 0.0, 0.0, 1.0];
        let Some(style) = style.and_then(|name| self.styles.get(name)) else {
            if text {
                attributes.fill = Some(FillStyle::Solid { color: black });
            } else {
                attributes.stroke = Some(stroke(black, 1.0, None));
            }
            return (attributes, 1.0);
        };
        let paint = style.paint.as_ref();
        if paint.is_some_and(|paint| paint.gradient.is_some()) {
            self.losses.add(Dropped::Gradient);
        }
        if paint.is_some_and(|paint| !paint.clip.is_empty()) {
            self.losses.add(Dropped::Clip);
        }
        attributes.fill_rule = match paint.and_then(|paint| paint.fill_rule) { Some(DrawFillRule::Evenodd) => FillRule::Evenodd, _ => FillRule::Nonzero };
        attributes.fill = style.fill.map(|color| FillStyle::Solid { color: rgba(color) });
        attributes.stroke = style.stroke.map(|color| stroke(rgba(color), style.stroke_width.unwrap_or(1.0), paint));
        (attributes, style.opacity.map_or(1.0, |opacity| f64::from(opacity).clamp(0.0, 1.0)))
    }

    fn node(&mut self, node: &DrawNode, id: String, depth: usize) -> Option<DrawingLayerNode> {
        if self.nodes >= NODE_LIMIT || depth > 64 {
            self.losses.add(Dropped::Overflow);
            return None;
        }
        self.nodes += 1;
        match node {
            DrawNode::Path { segments, style } => {
                if segments.is_empty() {
                    return None;
                }
                let (attributes, opacity) = self.attributes(style.as_deref(), false);
                let mut layer = base(&id, "path", IDENTITY, attributes);
                layer.opacity = opacity;
                Some(DrawingLayerNode::Path(DrawingPathBody { base: layer, segments: segments.iter().map(segment).collect::<Vec<_>>().into() }))
            }
            DrawNode::Text { value, at, style, metadata } => {
                if value.is_empty() {
                    return None;
                }
                let size = metadata.as_ref().and_then(|metadata| metadata.size.as_ref()).and_then(|size| size.as_unitless()).filter(|size| *size > 0.0).unwrap_or(16.0);
                let family = match metadata.as_ref().and_then(|metadata| metadata.family.as_ref()) {
                    Some(name) => DrawingFontFamily::from_catalog_family(name.as_str()).unwrap_or_else(|_| {
                        self.losses.add(Dropped::Font);
                        DrawingFontFamily::Anta
                    }),
                    None => DrawingFontFamily::Anta,
                };
                let matrix = metadata.as_ref().and_then(|metadata| metadata.transform).map_or(IDENTITY, |m| [m.a, m.b, m.c, m.d, m.e, m.f]);
                let (attributes, opacity) = self.attributes(style.as_deref(), true);
                let mut layer = base(&id, value.lines().next().unwrap_or("text"), matrix, attributes);
                layer.opacity = opacity;
                Some(DrawingLayerNode::Text(DrawingTextBody { base: layer, x: at.x, y: at.y - size, content: value.as_str().into(), size, font_family: family, typography: None, path: None }))
            }
            DrawNode::Group { transform, children } => {
                let children = self.children(children, &id, depth + 1);
                (!children.is_empty()).then(|| group(&id, "group", semio_transform_affine(transform), children))
            }
            DrawNode::Image { .. } => {
                self.losses.add(Dropped::Image);
                None
            }
        }
    }

    fn children(&mut self, nodes: &[DrawNode], parent: &str, depth: usize) -> Vec<DrawingLayerNode> {
        nodes.iter().enumerate().filter_map(|(index, node)| self.node(node, format!("{parent}.{index}"), depth)).collect()
    }
}

fn stroke(color: [f64; 4], width: f64, paint: Option<&semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawPaint>) -> StrokeStyle {
    let cap = match paint.and_then(|paint| paint.cap) { Some(DrawLineCap::Round) => StrokeCap::Round, Some(DrawLineCap::Square) => StrokeCap::Square, _ => StrokeCap::Butt };
    let join = match paint.and_then(|paint| paint.join) { Some(DrawLineJoin::Round) => StrokeJoin::Round, Some(DrawLineJoin::Bevel) => StrokeJoin::Bevel, _ => StrokeJoin::Miter };
    let dash = paint.filter(|paint| !paint.dash.is_empty()).map(|paint| paint.dash.clone().into());
    StrokeStyle { color, width, cap, join, dash, miter_limit: paint.and_then(|paint| paint.miter_limit), dash_offset: None, align: None, start_arrow: None, end_arrow: None, paint: None }
}

fn group(id: &str, name: &str, matrix: [f64; 6], children: Vec<DrawingLayerNode>) -> DrawingLayerNode {
    DrawingLayerNode::Group(DrawingGroupBody { isolation: false, base: base(id, name, matrix, DrawingAttributes::default()), children: children.into_iter().collect() })
}

/// 🧱️ The Draw document of a hub drawing: one named group layer per hub layer, in painting order.
pub fn lift(drawing: &SemioDrawingSnapshot, id: &str, mut losses: Losses) -> Imported {
    let mut cx = Lift { styles: drawing.styles.iter().map(|style| (style.name.as_str(), style)).collect(), losses: std::mem::take(&mut losses), nodes: 0 };
    let mut layers = Vec::new();
    for (index, layer) in drawing.layers.iter().enumerate() {
        let id = format!("layer{index}");
        let (matrix, children) = match &layer.root {
            DrawNode::Group { transform, children } => (semio_transform_affine(transform), cx.children(children, &id, 1)),
            node => (IDENTITY, cx.node(node, format!("{id}.0"), 1).into_iter().collect()),
        };
        let mut node = group(&id, &layer.name, matrix, children);
        if let DrawingLayerNode::Group(body) = &mut node {
            body.base.visible = layer.visible;
        }
        layers.push(node);
    }
    let (width, height) = (drawing.canvas.width, drawing.canvas.height);
    let artboard = (width >= 1.0 && height >= 1.0 && width <= ARTBOARD_MAXIMUM && height <= ARTBOARD_MAXIMUM).then_some(DrawingArtboard { width, height });
    let snapshot = DrawingSnapshot { id: id.into(), layers: layers.into_iter().collect(), artboard, ..Default::default() };
    Imported { snapshot, losses: cx.losses }
}
