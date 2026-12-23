//! 📤️ `s.stdio.semio/v1/drawing` → `svg` (1.1) — mirrors the import leaf: `DrawNode::Path`
//! always lowers to an SVG `<path>` (absolute commands only — a documented normal form, see the
//! import leaf's module doc), `Group` composes its `SemioTransform` back into one SVG
//! `matrix(...)` (a layer's root group writes its transform on the layer's own `<g>`), `Text` becomes a `<text>` with one child text node, and `Image` becomes this
//! bridge's own `Unknown{name:"image", href: data URI}` convention (round-trips with the import
//! leaf, real bytes embedded, not a placeholder).
//!
//! Every layer is written as a sibling `<g id="layer-<id>">`; a hidden layer carries
//! `display="none"`, the canvas background is the leading `<rect id="canvas-background">`, and colors
//! are SVG 1.1 `#rrggbb` with `fill-opacity`/`stroke-opacity`. A style's gradient and clip are `userSpaceOnUse`
//! definitions, its caps, joins, miter limit and dashes the matching presentation attributes. Only non-finite input is
//! refused with a typed [`DrawingExportRefusal`]; every other adjustment is reported as a [`Notice`].

extern crate semio_os_kernel as store;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawFillRule, DrawGradient, DrawGradientKind, DrawLineCap, DrawLineJoin, DrawNode, DrawPaint, DrawStyle, PathSegment, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_drawing::io::refusal::{note_loss, sanitize_drawing, DrawingExportRefusal, DrawingLossCode, Notice, Noticed};
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_svg::{
    schema::snapshot::{ CommonAttrs, Matrix2D, PathCommand, PresentationAttrs, SvgElement, TransformOp, ViewBox},
    SvgSnapshot,
};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
use semio_s_artifact_stdio_svg::schema::snapshot::SvgDocument;
use semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::attributes::{svg_element_to_xml_node,bind_svg_node};

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("drawing") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.svg", standard: StandardId("1.1"), subset: SubsetId::ANY };

//#region 🔖️PathBuild
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn draw_path_command(segment: &PathSegment) -> PathCommand {
    match *segment {
    PathSegment::MoveTo { to } => PathCommand::MoveTo { x: to.x, y: to.y, relative: false },
    PathSegment::LineTo { to } => PathCommand::LineTo { x: to.x, y: to.y, relative: false },
    PathSegment::CubicTo { c1, c2, to } => PathCommand::CurveTo { x1: c1.x, y1: c1.y, x2: c2.x, y2: c2.y, x: to.x, y: to.y, relative: false },
    PathSegment::QuadTo { c, to } => PathCommand::QuadraticCurveTo { x1: c.x, y1: c.y, x: to.x, y: to.y, relative: false },
    PathSegment::ArcTo { rx, ry, x_rotation, large_arc, sweep, to } => PathCommand::Arc { rx, ry, x_axis_rotation: x_rotation, large_arc, sweep, x: to.x, y: to.y, relative: false },
    PathSegment::Close => PathCommand::ClosePath,
    }
}

/// 📏️ Writes one drawing segment to a caller-owned sink using the canonical SVG path writer.
pub fn write_draw_path_segment(output: &mut impl std::fmt::Write, segment: &PathSegment) -> std::fmt::Result {
    semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::attributes::write_path_command(output, &draw_path_command(segment))
}
//#endregion 🔖️PathBuild

//#region 🔖️TransformCompose
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn semio_transform_to_matrix(t: &SemioTransform) -> Matrix2D {
    let theta = 2.0 * t.rotation.z.atan2(t.rotation.w);
    let (sin, cos) = theta.sin_cos();
    Matrix2D { a: cos * t.scale.x, b: sin * t.scale.x, c: -sin * t.scale.y, d: cos * t.scale.y, e: t.translation.x, f: t.translation.y }
}
//#endregion 🔖️TransformCompose

//#region 🔖️Style
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn write_draw_color(output: &mut impl std::fmt::Write, color: &SemioRgba) -> std::fmt::Result {
    write!(output, "#{:02x}{:02x}{:02x}", (color.r * 255.0).round() as u8, (color.g * 255.0).round() as u8, (color.b * 255.0).round() as u8)
}

/// 🎨️ An SVG 1.1 paint value and, for a translucent color, its opacity property.
fn paint(color: &SemioRgba) -> (String, Option<String>) {
    let mut output = String::new();
    write_draw_color(&mut output, color).expect("formatting into a String is infallible");
    (output, (color.a < 1.0).then(|| color.a.to_string()))
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn style_to_common(style_name: Option<&str>, styles: &[DrawStyle]) -> CommonAttrs {
    let mut common = CommonAttrs::default();
    if let Some(name) = style_name {
        if let Some((index, s)) = styles.iter().enumerate().find(|(_, s)| s.name == name) {
            let mut p = PresentationAttrs::default();
            match &s.fill {
                Some(fill) => {
                    let (value, opacity) = paint(fill);
                    p.fill = Some(value);
                    p.fill_opacity = opacity;
                }
                None => p.fill = Some("none".into()),
            }
            if let Some(stroke) = &s.stroke {
                let (value, opacity) = paint(stroke);
                p.stroke = Some(value);
                p.stroke_opacity = opacity;
            }
            if let Some(sw) = s.stroke_width {
                p.stroke_width = Some(sw.to_string());
            }
            if let Some(op) = s.opacity {
                p.opacity = Some(op.to_string());
            }
            if let Some(paint) = &s.paint {
                if paint.gradient.is_some() {
                    p.fill = Some(format!("url(#gradient-{index})"));
                    p.fill_opacity = None;
                }
                common.extra_attrs = paint_attributes(index, paint);
            }
            common.presentation = p;
        }
    }
    common
}

fn attribute(name: &str, value: impl ToString) -> XmlAttr {
    XmlAttr { name: name.into(), value: value.to_string() }
}

fn paint_attributes(index: usize, paint: &DrawPaint) -> Vec<XmlAttr> {
    let mut attributes = Vec::new();
    if let Some(cap) = paint.cap {
        attributes.push(attribute("stroke-linecap", match cap { DrawLineCap::Butt => "butt", DrawLineCap::Round => "round", DrawLineCap::Square => "square" }));
    }
    if let Some(join) = paint.join {
        attributes.push(attribute("stroke-linejoin", match join { DrawLineJoin::Miter => "miter", DrawLineJoin::Round => "round", DrawLineJoin::Bevel => "bevel" }));
    }
    if paint.fill_rule == Some(DrawFillRule::Evenodd) {
        attributes.push(attribute("fill-rule", "evenodd"));
    }
    if let Some(limit) = paint.miter_limit {
        attributes.push(attribute("stroke-miterlimit", limit));
    }
    if !paint.dash.is_empty() {
        attributes.push(attribute("stroke-dasharray", paint.dash.iter().map(f64::to_string).collect::<Vec<_>>().join(",")));
    }
    if !paint.clip.is_empty() {
        attributes.push(attribute("clip-path", format!("url(#clip-{index})")));
    }
    attributes
}

fn element(name: &str, attrs: Vec<XmlAttr>, children: Vec<SvgElement>) -> SvgElement {
    SvgElement::Unknown { name: name.into(), attrs, children }
}

fn gradient_element(index: usize, gradient: &DrawGradient) -> SvgElement {
    let mut attrs = vec![attribute("id", format!("gradient-{index}")), attribute("gradientUnits", "userSpaceOnUse")];
    let name = match gradient.kind {
        DrawGradientKind::Linear => {
            attrs.extend([attribute("x1", gradient.start.x), attribute("y1", gradient.start.y), attribute("x2", gradient.end.x), attribute("y2", gradient.end.y)]);
            "linearGradient"
        }
        DrawGradientKind::Radial => {
            attrs.extend([attribute("cx", gradient.start.x), attribute("cy", gradient.start.y), attribute("r", gradient.radius)]);
            "radialGradient"
        }
    };
    if let Some(m) = gradient.transform {
        attrs.push(attribute("gradientTransform", format!("matrix({},{},{},{},{},{})", m.a, m.b, m.c, m.d, m.e, m.f)));
    }
    let stops = gradient.stops.iter().map(|stop| {
        let (color, opacity) = paint(&stop.color);
        let mut attrs = vec![attribute("offset", stop.offset), attribute("stop-color", color)];
        attrs.extend(opacity.map(|opacity| attribute("stop-opacity", opacity)));
        element("stop", attrs, Vec::new())
    }).collect();
    element(name, attrs, stops)
}

/// 🧷️ The gradient and clip definitions the styles refer to, keyed by style position.
fn definitions(styles: &[DrawStyle]) -> Option<SvgElement> {
    let mut children = Vec::new();
    for (index, style) in styles.iter().enumerate() {
        let Some(paint) = &style.paint else { continue };
        children.extend(paint.gradient.as_ref().map(|gradient| gradient_element(index, gradient)));
        if !paint.clip.is_empty() {
            let mut data = String::new();
            for segment in &paint.clip {
                write_draw_path_segment(&mut data, segment).expect("formatting into a String is infallible");
                data.push(' ');
            }
            let path = element("path", vec![attribute("d", data.trim_end())], Vec::new());
            children.push(element("clipPath", vec![attribute("id", format!("clip-{index}")), attribute("clipPathUnits", "userSpaceOnUse")], vec![path]));
        }
    }
    (!children.is_empty()).then(|| element("defs", Vec::new(), children))
}
//#endregion 🔖️Style

//#region 🔖️NodeBuild
/// 📜️ One `<tspan>` per line with the original line breaks kept as text between them: absolute baselines for a unitless size, `em` offsets otherwise.
fn text_lines(value: &str, x: f64, y: f64, size: Option<f64>) -> Vec<SvgElement> {
    let mut children = Vec::new();
    let mut remaining = value;
    let (mut line, mut placed) = (0usize, 0usize);
    loop {
        let end = remaining.find(['\r', '\n']).unwrap_or(remaining.len());
        let mut common = CommonAttrs::default();
        let baseline = match size {
            Some(size) => Some(y + line as f64 * size * semio_framework_2d::text::DRAWING_TEXT_LINE_HEIGHT),
            None => {
                if end > 0 && line > placed {
                    common.extra_attrs.push(XmlAttr { name: "dy".into(), value: format!("{}em", ((line - placed) as f64 * semio_framework_2d::text::DRAWING_TEXT_LINE_HEIGHT * 10.0).round() / 10.0) });
                }
                (line == 0).then_some(y)
            }
        };
        if end > 0 {
            placed = line;
        }
        children.push(SvgElement::Tspan { common, x: Some(x), y: baseline, children: vec![SvgElement::TextNode(remaining[..end].to_string())] });
        if end == remaining.len() {
            return children;
        }
        let width = if remaining[end..].starts_with("\r\n") { 2 } else { 1 };
        children.push(SvgElement::TextNode(remaining[end..end + width].to_string()));
        remaining = &remaining[end + width..];
        line += 1;
    }
}

const IMAGE_DATA_URI_ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// 🔤️ Minimal, dependency-free base64 encoder (mirror of the import leaf's decoder) — same
/// no-external-libraries rule.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0);
        let b2 = *chunk.get(2).unwrap_or(&0);
        let n = ((b0 as u32) << 16) | ((b1 as u32) << 8) | b2 as u32;
        out.push(IMAGE_DATA_URI_ALPHABET[(n >> 18 & 0x3f) as usize] as char);
        out.push(IMAGE_DATA_URI_ALPHABET[(n >> 12 & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 { IMAGE_DATA_URI_ALPHABET[(n >> 6 & 0x3f) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { IMAGE_DATA_URI_ALPHABET[(n & 0x3f) as usize] as char } else { '=' });
    }
    out
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn svg_element_from_draw_node(node: &DrawNode, styles: &[DrawStyle]) -> SvgElement {
    match node {
        DrawNode::Path { segments, style } => SvgElement::Path { common: style_to_common(style.as_deref(), styles), d: segments.iter().map(draw_path_command).collect() },
        DrawNode::Text { value, at, style, metadata } => {
            let mut common = style_to_common(style.as_deref(), styles);
            if let Some(metadata) = metadata {
                common.presentation.font_family = metadata.family.as_ref().map(|family| family.as_str().to_string());
                common.presentation.font_size = metadata.size.as_ref().map(|size| size.as_unitless().map(|value| value.to_string()).unwrap_or_else(|| size.as_expression().unwrap().to_string()));
                common.transform = metadata.transform.map(|m| vec![TransformOp::Matrix { a: m.a, b: m.b, c: m.c, d: m.d, e: m.e, f: m.f }]);
            }
            let size = metadata.as_ref().and_then(|metadata| metadata.size.as_ref()).and_then(|size| size.as_unitless());
            let multiline = value.contains(['\r', '\n']);
            if multiline || value.starts_with(' ') || value.ends_with(' ') || value.contains("  ") || value.contains('\t') {
                common.extra_attrs.push(XmlAttr { name: "xml:space".into(), value: "preserve".into() });
            }
            let children = if multiline { text_lines(value, at.x, at.y, size) } else { vec![SvgElement::TextNode(value.clone())] };
            SvgElement::Text { common, x: Some(at.x), y: Some(at.y), children }
        },
        DrawNode::Group { transform, children } => {
            let m = semio_transform_to_matrix(transform);
            SvgElement::Group {
                common: CommonAttrs { transform: Some(vec![TransformOp::Matrix { a: m.a, b: m.b, c: m.c, d: m.d, e: m.e, f: m.f }]), ..Default::default() },
                children: children.iter().map(|c| svg_element_from_draw_node(c, styles)).collect(),
            }
        }
        DrawNode::Image { at, width, height, mime, bytes } => SvgElement::Unknown {
            name: "image".into(),
            attrs: vec![
                XmlAttr { name: "x".into(), value: at.x.to_string() },
                XmlAttr { name: "y".into(), value: at.y.to_string() },
                XmlAttr { name: "width".into(), value: width.to_string() },
                XmlAttr { name: "height".into(), value: height.to_string() },
                XmlAttr { name: "href".into(), value: format!("data:{mime};base64,{}", base64_encode(bytes)) },
            ],
            children: vec![],
        },
    }
}
//#endregion 🔖️NodeBuild

//#region 🔖️Serializer
pub struct SemioDrawingToSvg;

impl ArtifactSerializer for SemioDrawingToSvg {
    type From = SemioDrawingSnapshot;
    type Into = SvgSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        Ok(svg_from_drawing(from)?.value)
    }
}

/// 📄️ The SVG document of `drawing` and what had to be adjusted to write it.
pub fn svg_from_drawing(drawing: &SemioDrawingSnapshot) -> Result<Noticed<SvgSnapshot>, store::PackError> {
        let mut losses = Vec::new();
        let refuse = |refusal: DrawingExportRefusal| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, refusal.to_string()));
        let from = &sanitize_drawing(drawing, &mut losses).map_err(refuse)?;
        let sized = from.canvas.width > 0.0 && from.canvas.height > 0.0;
        if !sized {
            note_loss(&mut losses, DrawingLossCode::CanvasOmitted, "canvas");
        }
        let background = from.canvas.background.as_ref().filter(|_| sized).map(|color| {
            let (value, opacity) = paint(color);
            let presentation = PresentationAttrs { fill: Some(value), fill_opacity: opacity, ..PresentationAttrs::default() };
            SvgElement::Rect { common: CommonAttrs { id: Some("canvas-background".into()), presentation, ..Default::default() }, x: 0.0, y: 0.0, width: from.canvas.width, height: from.canvas.height, rx: None, ry: None }
        });
        let layer_groups = from
            .layers
            .iter()
            .map(|layer| {
                let (transform, children) = match &layer.root {
                    DrawNode::Group { transform, children } => ((*transform != SemioTransform::identity()).then(|| semio_transform_to_matrix(transform)), children.iter().map(|c| svg_element_from_draw_node(c, &from.styles)).collect()),
                    other => (None, vec![svg_element_from_draw_node(other, &from.styles)]),
                };
                let transform = transform.map(|m| vec![TransformOp::Matrix { a: m.a, b: m.b, c: m.c, d: m.d, e: m.e, f: m.f }]);
                let extra_attrs = if layer.visible { Vec::new() } else { vec![XmlAttr { name: "display".into(), value: "none".into() }] };
                SvgElement::Group { common: CommonAttrs { id: Some(format!("layer-{}", layer.id)), transform, extra_attrs, ..Default::default() }, children }
            });
        let root = SvgElement::Svg {
            common: CommonAttrs::default(),
            view_box: sized.then(|| ViewBox { min_x: 0.0, min_y: 0.0, width: from.canvas.width, height: from.canvas.height }),
            width: sized.then(|| from.canvas.width.to_string()),
            height: sized.then(|| from.canvas.height.to_string()),
            xmlns: Some("http://www.w3.org/2000/svg".into()),
            children: definitions(&from.styles).into_iter().chain(background).chain(layer_groups).collect(),
        };
        Ok(Noticed { value: SvgSnapshot { schema: semio_s_artifact_stdio_svg::STDIO_SVG_DOCUMENT_SCHEMA.into(), doc: SvgDocument { root: Some(bind_svg_node(svg_element_to_xml_node(&root)).map_err(|detail|store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,detail)))?), doctype: None, declaration: None, prolog: Vec::new(), epilog: Vec::new() } }, notices: losses })
}
//#endregion 🔖️Serializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
