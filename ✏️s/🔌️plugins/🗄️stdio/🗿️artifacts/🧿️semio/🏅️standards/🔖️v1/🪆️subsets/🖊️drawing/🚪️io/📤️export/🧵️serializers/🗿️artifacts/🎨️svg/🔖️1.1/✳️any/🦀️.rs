//! 📤️ `s.stdio.semio/v1/drawing` → `svg` (1.1) — mirrors the import leaf: `DrawNode::Path`
//! always lowers to an SVG `<path>` (absolute commands only — a documented normal form, see the
//! import leaf's module doc), `Group` composes its `SemioTransform` back into one SVG
//! `matrix(...)` (a layer's root group writes its transform on the layer's own `<g>`), `Text` becomes a `<text>` with one child text node, and `Image` becomes this
//! bridge's own `Unknown{name:"image", href: data URI}` convention (round-trips with the import
//! leaf, real bytes embedded, not a placeholder).
//!
//! Honest lossy points (documented): only `layers[0]`'s tree is exported flattened straight into
//! `<svg>` (SVG 1.1 has no first-class "layer" concept — every layer's content is written as a
//! sibling `<g id="layer-<id>">`, so MULTIPLE layers DO survive, just not as anything SVG itself
//! calls a layer); colors are emitted as `rgba(r,g,b,a)` (matches the import leaf's own parser).

extern crate semio_os_kernel as store;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};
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
    write!(output, "rgba({},{},{},{})", (color.r * 255.0).round(), (color.g * 255.0).round(), (color.b * 255.0).round(), color.a)
}

fn color_to_css(color: &SemioRgba) -> String {
    let mut output = String::new();
    write_draw_color(&mut output, color).expect("formatting into a String is infallible");
    output
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn style_to_common(style_name: Option<&str>, styles: &[DrawStyle]) -> CommonAttrs {
    let mut common = CommonAttrs::default();
    if let Some(name) = style_name {
        if let Some(s) = styles.iter().find(|s| s.name == name) {
            let mut p = PresentationAttrs { fill: Some(s.fill.as_ref().map_or_else(|| "none".to_string(), color_to_css)), ..PresentationAttrs::default() };
            if let Some(stroke) = &s.stroke {
                p.stroke = Some(color_to_css(stroke));
            }
            if let Some(sw) = s.stroke_width {
                p.stroke_width = Some(sw.to_string());
            }
            if let Some(op) = s.opacity {
                p.opacity = Some(op.to_string());
            }
            common.presentation = p;
        }
    }
    common
}
//#endregion 🔖️Style

//#region 🔖️NodeBuild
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
            let size = metadata.as_ref().and_then(|metadata| metadata.size.as_ref()).filter(|size| size.as_unitless().is_some());
            let children = if value.contains(['\r', '\n']) && size.is_some() {
                common.extra_attrs.push(XmlAttr { name: "xml:space".into(), value: "preserve".into() });
                let mut children = Vec::new();
                let mut remaining = value.as_str();
                let mut line = 0;
                loop {
                    let end = remaining.find(['\r', '\n']).unwrap_or(remaining.len());
                    children.push(SvgElement::Tspan { common: CommonAttrs::default(), x: Some(at.x), y: Some(at.y + line as f64 * size.and_then(|size| size.as_unitless()).unwrap() * semio_framework_2d::text::DRAWING_TEXT_LINE_HEIGHT), children: vec![SvgElement::TextNode(remaining[..end].to_string())] });
                    if end == remaining.len() { break; }
                    let width = if remaining[end..].starts_with("\r\n") { 2 } else { 1 };
                    children.push(SvgElement::TextNode(remaining[end..end + width].to_string()));
                    remaining = &remaining[end + width..];
                    line += 1;
                }
                children
            } else { vec![SvgElement::TextNode(value.clone())] };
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
        let layer_groups: Vec<SvgElement> = from
            .layers
            .iter()
            .map(|layer| {
                let (transform, children) = match &layer.root {
                    DrawNode::Group { transform, children } => ((*transform != SemioTransform::identity()).then(|| semio_transform_to_matrix(transform)), children.iter().map(|c| svg_element_from_draw_node(c, &from.styles)).collect()),
                    other => (None, vec![svg_element_from_draw_node(other, &from.styles)]),
                };
                let transform = transform.map(|m| vec![TransformOp::Matrix { a: m.a, b: m.b, c: m.c, d: m.d, e: m.e, f: m.f }]);
                SvgElement::Group { common: CommonAttrs { id: Some(format!("layer-{}", layer.id)), transform, ..Default::default() }, children }
            })
            .collect();
        let root = SvgElement::Svg {
            common: CommonAttrs::default(),
            view_box: Some(ViewBox { min_x: 0.0, min_y: 0.0, width: from.canvas.width, height: from.canvas.height }),
            width: Some(from.canvas.width.to_string()),
            height: Some(from.canvas.height.to_string()),
            xmlns: Some("http://www.w3.org/2000/svg".into()),
            children: layer_groups,
        };
        Ok(SvgSnapshot { schema: semio_s_artifact_stdio_svg::STDIO_SVG_DOCUMENT_SCHEMA.into(), doc: SvgDocument { root: Some(bind_svg_node(svg_element_to_xml_node(&root)).map_err(|detail|store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,detail)))?), doctype: None, declaration: None, prolog: Vec::new(), epilog: Vec::new() } })
    }
}
//#endregion 🔖️Serializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
