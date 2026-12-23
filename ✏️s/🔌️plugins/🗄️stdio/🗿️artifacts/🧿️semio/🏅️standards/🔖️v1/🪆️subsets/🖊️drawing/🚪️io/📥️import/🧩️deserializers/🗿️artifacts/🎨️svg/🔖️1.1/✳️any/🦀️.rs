//! 📥️ `svg` (1.1) → `s.stdio.semio/v1/drawing`: the XML tree of an SVG document walked into the recursive `DrawNode` scene graph.
//!
//! - Every shape becomes a `Path`; circles, ellipses and rounded corners stay true elliptical arcs.
//! - Paint is cascaded (presentation attributes, simple style sheet selectors, `style`, inheritance, `currentColor`); linear and radial
//!   gradients and clip paths become `DrawPaint`; `use`, `symbol`, nested `svg`, `switch` and `a` are expanded.
//! - `viewBox` offsets and `transform` lists become group transforms; a skewing map is applied to the geometry itself.
//! - Only text that is no XML or has no `svg` root is refused. Everything the drawing cannot hold is adjusted or left out and reported
//!   once per kind as an `import.<key>` notice.
//!
//! @see <https://www.w3.org/TR/SVG11/>

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_stdio_semio_drawing::io::refusal::{Notice, Noticed};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawFillRule, DrawGradient, DrawGradientKind, DrawGradientStop, DrawLayer, DrawLineCap, DrawLineJoin, DrawNode, DrawPaint, DrawStyle, DrawingNamedFamily, DrawingSourceTextMetadata, DrawingSourceTextSize, DrawingTextAffine, PathSegment, SemioDrawingSnapshot, STDIO_SEMIODRAWING_DOCUMENT_SCHEMA};
use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_svg::{
    schema::snapshot::{transform_ops_to_matrix, PathCommand},
    SvgSnapshot,
};
use semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::attributes::{native_svg_node, parse_path_data, parse_points, parse_transform_list, parse_view_box, path_data_prefix, points_prefix};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlDocument, XmlNode};
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
use std::collections::BTreeMap;

#[path = "🎨️style/🦀️.rs"]
mod style;
#[path = "📐️geometry/🦀️.rs"]
mod geometry;
#[path = "📣️loss/🦀️.rs"]
mod loss;

pub use loss::SvgLossCode;
use geometry::{Bounds, Matrix, IDENTITY};
use style::{attribute, cascade, colour, fraction, length, Computed, Rule};

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.svg", standard: StandardId("1.1"), subset: SubsetId::ANY };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("drawing") };

/// 🧯️ The most elements one import expands `use` references into.
const ELEMENT_BUDGET: usize = 100_000;
const REFERENCE_DEPTH: usize = 32;
const BLACK: SemioRgba = SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };

//#region 🔖️PathResolve
/// 🖊️ Real `d`-grammar interpretation: relative→absolute, `H`/`V` expansion, `S`/`T` reflected
/// control points — walks the command list with a running current/subpath-start point, exactly
/// what a renderer does (not a syntax-preserving passthrough).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn resolve_path_commands(cmds: &[PathCommand]) -> Vec<PathSegment> {
    let mut segs = Vec::with_capacity(cmds.len());
    let (mut cur_x, mut cur_y) = (0.0, 0.0);
    let (mut start_x, mut start_y) = (0.0, 0.0);
    let mut last_cubic_ctrl: Option<(f64, f64)> = None;
    let mut last_quad_ctrl: Option<(f64, f64)> = None;
    for cmd in cmds {
        match *cmd {
            PathCommand::MoveTo { x, y, relative } => {
                let (nx, ny) = if relative { (cur_x + x, cur_y + y) } else { (x, y) };
                segs.push(PathSegment::MoveTo { to: SemioPoint2 { x: nx, y: ny } });
                cur_x = nx;
                cur_y = ny;
                start_x = nx;
                start_y = ny;
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
            }
            PathCommand::LineTo { x, y, relative } => {
                let (nx, ny) = if relative { (cur_x + x, cur_y + y) } else { (x, y) };
                segs.push(PathSegment::LineTo { to: SemioPoint2 { x: nx, y: ny } });
                cur_x = nx;
                cur_y = ny;
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
            }
            PathCommand::HorizontalLineTo { x, relative } => {
                let nx = if relative { cur_x + x } else { x };
                segs.push(PathSegment::LineTo { to: SemioPoint2 { x: nx, y: cur_y } });
                cur_x = nx;
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
            }
            PathCommand::VerticalLineTo { y, relative } => {
                let ny = if relative { cur_y + y } else { y };
                segs.push(PathSegment::LineTo { to: SemioPoint2 { x: cur_x, y: ny } });
                cur_y = ny;
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
            }
            PathCommand::CurveTo { x1, y1, x2, y2, x, y, relative } => {
                let (c1, c2, to) = if relative { ((cur_x + x1, cur_y + y1), (cur_x + x2, cur_y + y2), (cur_x + x, cur_y + y)) } else { ((x1, y1), (x2, y2), (x, y)) };
                segs.push(PathSegment::CubicTo { c1: SemioPoint2 { x: c1.0, y: c1.1 }, c2: SemioPoint2 { x: c2.0, y: c2.1 }, to: SemioPoint2 { x: to.0, y: to.1 } });
                last_cubic_ctrl = Some(c2);
                last_quad_ctrl = None;
                cur_x = to.0;
                cur_y = to.1;
            }
            PathCommand::SmoothCurveTo { x2, y2, x, y, relative } => {
                let (c2, to) = if relative { ((cur_x + x2, cur_y + y2), (cur_x + x, cur_y + y)) } else { ((x2, y2), (x, y)) };
                let c1 = last_cubic_ctrl.map_or((cur_x, cur_y), |(lx, ly)| (2.0 * cur_x - lx, 2.0 * cur_y - ly));
                segs.push(PathSegment::CubicTo { c1: SemioPoint2 { x: c1.0, y: c1.1 }, c2: SemioPoint2 { x: c2.0, y: c2.1 }, to: SemioPoint2 { x: to.0, y: to.1 } });
                last_cubic_ctrl = Some(c2);
                last_quad_ctrl = None;
                cur_x = to.0;
                cur_y = to.1;
            }
            PathCommand::QuadraticCurveTo { x1, y1, x, y, relative } => {
                let (c, to) = if relative { ((cur_x + x1, cur_y + y1), (cur_x + x, cur_y + y)) } else { ((x1, y1), (x, y)) };
                segs.push(PathSegment::QuadTo { c: SemioPoint2 { x: c.0, y: c.1 }, to: SemioPoint2 { x: to.0, y: to.1 } });
                last_quad_ctrl = Some(c);
                last_cubic_ctrl = None;
                cur_x = to.0;
                cur_y = to.1;
            }
            PathCommand::SmoothQuadraticCurveTo { x, y, relative } => {
                let to = if relative { (cur_x + x, cur_y + y) } else { (x, y) };
                let c = last_quad_ctrl.map_or((cur_x, cur_y), |(lx, ly)| (2.0 * cur_x - lx, 2.0 * cur_y - ly));
                segs.push(PathSegment::QuadTo { c: SemioPoint2 { x: c.0, y: c.1 }, to: SemioPoint2 { x: to.0, y: to.1 } });
                last_quad_ctrl = Some(c);
                last_cubic_ctrl = None;
                cur_x = to.0;
                cur_y = to.1;
            }
            PathCommand::Arc { rx, ry, x_axis_rotation, large_arc, sweep, x, y, relative } => {
                let to = if relative { (cur_x + x, cur_y + y) } else { (x, y) };
                segs.push(PathSegment::ArcTo { rx, ry, x_rotation: x_axis_rotation, large_arc, sweep, to: SemioPoint2 { x: to.0, y: to.1 } });
                cur_x = to.0;
                cur_y = to.1;
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
            }
            PathCommand::ClosePath => {
                segs.push(PathSegment::Close);
                cur_x = start_x;
                cur_y = start_y;
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
            }
        }
    }
    segs
}
//#endregion 🔖️PathResolve

//#region 🔖️Values
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn decode_data_uri(href: &str) -> Option<(String, Vec<u8>)> {
    let rest = href.strip_prefix("data:")?;
    let (meta, data) = rest.split_once(',')?;
    let mime = meta.split(';').next().unwrap_or("application/octet-stream").to_string();
    if !meta.contains("base64") {
        return None;
    }
    let bytes = base64_decode(data)?;
    Some((mime, bytes))
}

/// 🔤️ Minimal, dependency-free base64 decoder (standard alphabet, `=` padding) — this repo's "no
/// external libraries for runtime purposes" rule; used ONLY by this bridge's own `data:` URI
/// convention for embedded `DrawNode::Image` bytes.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn base64_decode(s: &str) -> Option<Vec<u8>> {
    fn val(c: u8) -> Option<u8> {
        match c {
            b'A'..=b'Z' => Some(c - b'A'),
            b'a'..=b'z' => Some(c - b'a' + 26),
            b'0'..=b'9' => Some(c - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let clean: Vec<u8> = s.bytes().filter(|&b| b != b'=' && !b.is_ascii_whitespace()).collect();
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    for chunk in clean.chunks(4) {
        let vals: Vec<u8> = chunk.iter().map(|&b| val(b)).collect::<Option<Vec<u8>>>()?;
        let n = vals.len();
        let combined = vals.iter().fold(0u32, |acc, &v| (acc << 6) | v as u32) << ((4 - n) * 6);
        out.push((combined >> 16) as u8);
        if n > 2 {
            out.push((combined >> 8) as u8);
        }
        if n > 3 {
            out.push(combined as u8);
        }
    }
    Some(out)
}

fn element_parts(node: &XmlNode) -> Option<(&str, &[XmlAttr], &[XmlNode])> {
    match node {
        XmlNode::Element { name, attrs, children } => Some((name.strip_prefix("svg:").unwrap_or(name), attrs, children)),
        _ => None,
    }
}

fn link(attrs: &[XmlAttr]) -> Option<&str> {
    attribute(attrs, "href").or_else(|| attribute(attrs, "xlink:href")).map(str::trim)
}

/// 🔗️ The fragment of `url(#id)` and what follows it.
fn reference(value: &str) -> Option<(&str, &str)> {
    let (inner, rest) = value.trim().strip_prefix("url(")?.split_once(')')?;
    let id = inner.trim().trim_matches(|ch| ch == '"' || ch == '\'').strip_prefix('#')?;
    Some((id, rest.trim()))
}

fn mean(stops: &[DrawGradientStop]) -> SemioRgba {
    let part = |read: fn(SemioRgba) -> f32| stops.iter().map(|stop| read(stop.color)).sum::<f32>() / stops.len().max(1) as f32;
    SemioRgba { r: part(|c| c.r), g: part(|c| c.g), b: part(|c| c.b), a: part(|c| c.a) }
}

/// 🌀️ The dash pattern that starts `offset` into `dash`; the flag says whether it starts inside a gap.
fn shifted_dash(dash: &[f64], offset: f64) -> (Vec<f64>, bool) {
    let mut left = offset.rem_euclid(dash.iter().sum());
    let Some(at) = dash.iter().position(|length| {
        let inside = left < *length;
        if !inside {
            left -= length;
        }
        inside
    }) else {
        return (dash.to_vec(), false);
    };
    if at == 0 && left == 0.0 {
        return (dash.to_vec(), false);
    }
    let gap = at % 2 == 1;
    let mut out = if gap { vec![0.0, dash[at] - left] } else { vec![dash[at] - left] };
    out.extend_from_slice(&dash[at + 1..]);
    out.extend_from_slice(&dash[..at]);
    out.push(left);
    if !gap {
        out.push(0.0);
    }
    (out, gap)
}

fn affine(m: Matrix) -> DrawingTextAffine {
    DrawingTextAffine { a: m[0], b: m[1], c: m[2], d: m[3], e: m[4], f: m[5] }
}

fn matrix(t: DrawingTextAffine) -> Matrix {
    [t.a, t.b, t.c, t.d, t.e, t.f]
}

fn bounds_in(node: &DrawNode, m: Matrix) -> Option<Bounds> {
    match node {
        DrawNode::Path { segments, .. } => geometry::bounds(&geometry::transform(segments, m)),
        DrawNode::Group { transform, children } => {
            let m = geometry::multiply(m, geometry::matrix_of(transform));
            children.iter().fold(None, |found, child| geometry::unite(found, bounds_in(child, m)))
        }
        DrawNode::Image { at, width, height, .. } => geometry::bounds(&geometry::transform(&geometry::rectangle(at.x, at.y, *width, *height, 0.0, 0.0), m)),
        DrawNode::Text { .. } => None,
    }
}
//#endregion 🔖️Values

//#region 🔖️Walk
/// 🧭️ What a child element receives from its parents.
#[derive(Clone)]
struct Context {
    computed: Computed,
    font: f64,
    font_stated: bool,
    viewport: [f64; 2],
}

impl Context {
    fn diagonal(&self) -> f64 {
        self.viewport[0].hypot(self.viewport[1]) / std::f64::consts::SQRT_2
    }

    fn colour(&self) -> SemioRgba {
        self.computed.get("color").and_then(colour).unwrap_or(BLACK)
    }
}

/// 🚶️ One import run; every painted leaf owns one entry of `styles` until they are merged at the end.
struct Walker<'a> {
    ids: BTreeMap<&'a str, &'a XmlNode>,
    rules: Vec<Rule>,
    styles: Vec<DrawStyle>,
    notices: Vec<Notice>,
    expanding: Vec<&'a str>,
    budget: usize,
}

impl<'a> Walker<'a> {
    fn note(&mut self, code: SvgLossCode, subject: &str) {
        loss::note(&mut self.notices, code, subject);
    }

    fn number(&mut self, attrs: &[XmlAttr], name: &str, whole: f64, font: f64) -> Option<f64> {
        let text = attribute(attrs, name)?;
        let value = length(text, whole, font);
        if value.is_none() && text.trim() != "auto" {
            self.note(SvgLossCode::ValueIgnored, &format!("{name}=\"{text}\""));
        }
        value
    }

    fn size(&mut self, attrs: &[XmlAttr], name: &str, whole: f64, font: f64) -> Option<f64> {
        let value = self.number(attrs, name, whole, font)?;
        if value < 0.0 {
            self.note(SvgLossCode::ValueIgnored, &format!("{name}=\"{value}\""));
            return None;
        }
        Some(value)
    }

    fn context(&mut self, tag: &str, attrs: &[XmlAttr], parent: &Context) -> Context {
        let computed = cascade(tag, attrs, &self.rules, &parent.computed, &mut self.notices);
        let size = computed.inherited.get("font-size").filter(|size| parent.computed.inherited.get("font-size") != Some(*size)).and_then(|size| length(size, parent.font, parent.font));
        Context { font: size.unwrap_or(parent.font), font_stated: parent.font_stated || parent.computed.inherited.contains_key("font-size"), viewport: parent.viewport, computed }
    }

    fn transform_of(&mut self, text: Option<&str>) -> Matrix {
        let Some(text) = text else { return IDENTITY };
        if let Ok(operations) = parse_transform_list(text) {
            let m = transform_ops_to_matrix(&operations);
            let m = [m.a, m.b, m.c, m.d, m.e, m.f];
            if m.iter().all(|value| value.is_finite()) {
                return m;
            }
        }
        self.note(SvgLossCode::ValueIgnored, text);
        IDENTITY
    }

    fn own_transform(&mut self, attrs: &[XmlAttr], context: &Context) -> Matrix {
        let m = self.transform_of(attribute(attrs, "transform"));
        let Some(origin) = context.computed.get("transform-origin").map(str::to_owned).or_else(|| attribute(attrs, "transform-origin").map(str::to_owned)) else { return m };
        let parts: Vec<Option<f64>> = origin.split_ascii_whitespace().enumerate().map(|(axis, part)| length(part, context.viewport[axis.min(1)], context.font)).collect();
        match parts.as_slice() {
            [Some(x), Some(y)] | [Some(x), Some(y), _] => geometry::multiply(geometry::multiply([1.0, 0.0, 0.0, 1.0, *x, *y], m), [1.0, 0.0, 0.0, 1.0, -x, -y]),
            _ => {
                self.note(SvgLossCode::ValueIgnored, &origin);
                m
            }
        }
    }

    fn style_mut(&mut self, held: &mut Option<String>) -> &mut DrawStyle {
        let index = match held.as_deref().and_then(|name| name.parse::<usize>().ok()) {
            Some(index) => index,
            None => {
                let index = self.styles.len();
                self.styles.push(DrawStyle { name: index.to_string(), fill: Some(BLACK), stroke: None, stroke_width: None, opacity: None, paint: None });
                *held = Some(index.to_string());
                index
            }
        };
        &mut self.styles[index]
    }

    //#region 🔖️Paint
    fn gradient(&mut self, id: &str, context: &Context, bounds: Option<Bounds>, fallback: Option<SemioRgba>, text: bool) -> (Option<SemioRgba>, Option<DrawGradient>) {
        let (mut values, mut stops, mut seen) = (BTreeMap::<&str, &str>::new(), None, Vec::new());
        let mut next = self.ids.get(id).copied();
        let mut radial = None;
        while let Some(node) = next {
            let Some((tag, attrs, children)) = element_parts(node) else { break };
            if !matches!(tag, "linearGradient" | "radialGradient") || seen.len() > REFERENCE_DEPTH || seen.iter().any(|held| std::ptr::eq(*held, node)) {
                break;
            }
            seen.push(node);
            radial.get_or_insert(tag == "radialGradient");
            for attr in attrs {
                values.entry(attr.name.as_str()).or_insert(attr.value.as_str());
            }
            if stops.is_none() && children.iter().any(|child| element_parts(child).is_some_and(|(tag, ..)| tag == "stop")) {
                stops = Some((attrs, children));
            }
            next = link(attrs).and_then(|href| href.strip_prefix('#')).and_then(|id| self.ids.get(id).copied());
        }
        let Some((holder, children)) = stops else { return (None, None) };
        let holder = cascade("linearGradient", holder, &self.rules, &context.computed, &mut self.notices);
        let (mut found, mut floor) = (Vec::new(), 0.0);
        for child in children {
            let Some(("stop", attrs, _)) = element_parts(child) else { continue };
            let computed = cascade("stop", attrs, &self.rules, &holder, &mut self.notices);
            floor = attribute(attrs, "offset").and_then(fraction).unwrap_or(0.0).max(floor);
            let current = computed.get("color").and_then(colour).unwrap_or(BLACK);
            let stated = computed.get("stop-color").map_or(BLACK, |value| colour(value).unwrap_or(current));
            let opacity = computed.get("stop-opacity").and_then(fraction).unwrap_or(1.0);
            found.push(DrawGradientStop { offset: floor, color: SemioRgba { a: stated.a * opacity as f32, ..stated } });
        }
        let last = found.last().map(|stop| stop.color);
        if found.len() < 2 {
            return (last, None);
        }
        let boxed = values.get("gradientUnits").is_none_or(|units| *units != "userSpaceOnUse");
        let mut base = IDENTITY;
        if boxed {
            if text {
                self.note(SvgLossCode::TextGradient, id);
                return (Some(mean(&found)), None);
            }
            let Some([x0, y0, x1, y1]) = bounds.filter(|b| b[2] > b[0] && b[3] > b[1]) else { return (fallback, None) };
            base = [x1 - x0, 0.0, 0.0, y1 - y0, x0, y0];
        }
        if values.get("spreadMethod").is_some_and(|spread| *spread != "pad") {
            self.note(SvgLossCode::GradientSpread, id);
        }
        let (width, height, diagonal) = if boxed { (1.0, 1.0, 1.0) } else { (context.viewport[0], context.viewport[1], context.diagonal()) };
        let at = |name: &str, default: &str, whole: f64| values.get(name).and_then(|value| length(value, whole, context.font)).or_else(|| length(default, whole, context.font)).unwrap_or(0.0);
        let (kind, start, end, radius, focal) = if radial == Some(true) {
            let centre = SemioPoint2 { x: at("cx", "50%", width), y: at("cy", "50%", height) };
            let radius = at("r", "50%", diagonal);
            let moved = values.contains_key("fx") && at("fx", "50%", width) != centre.x || values.contains_key("fy") && at("fy", "50%", height) != centre.y || at("fr", "0", diagonal) > 0.0;
            (DrawGradientKind::Radial, centre, centre, radius, moved)
        } else {
            let start = SemioPoint2 { x: at("x1", "0%", width), y: at("y1", "0%", height) };
            (DrawGradientKind::Linear, start, SemioPoint2 { x: at("x2", "100%", width), y: at("y2", "0%", height) }, 0.0, false)
        };
        let collapsed = match kind {
            DrawGradientKind::Linear => start == end,
            DrawGradientKind::Radial => radius <= 0.0,
        };
        let local = self.transform_of(values.get("gradientTransform").copied());
        let m = geometry::multiply(base, local);
        if collapsed || geometry::invert(m).is_none() {
            return (last, None);
        }
        if focal {
            self.note(SvgLossCode::GradientFocal, id);
        }
        (Some(mean(&found)), Some(DrawGradient { kind, start, end, radius, stops: found, transform: (m != IDENTITY).then(|| affine(m)) }))
    }

    fn server(&mut self, value: &str, context: &Context, bounds: Option<Bounds>, text: bool) -> (Option<SemioRgba>, Option<DrawGradient>) {
        let plain = |value: &str| if value.eq_ignore_ascii_case("currentColor") { Some(context.colour()) } else { colour(value) };
        let Some((id, rest)) = reference(value) else { return (plain(value), None) };
        let fallback = plain(rest);
        match self.ids.get(id).copied().and_then(element_parts).map(|(tag, ..)| tag) {
            Some("linearGradient" | "radialGradient") => self.gradient(id, context, bounds, fallback, text),
            Some("pattern") => {
                self.note(SvgLossCode::PatternDropped, id);
                (fallback, None)
            }
            _ => {
                self.note(SvgLossCode::ReferenceMissing, id);
                (fallback, None)
            }
        }
    }

    /// 🖌️ The style of one shape or text, `None` where no paint property reaches it.
    fn style(&mut self, context: &Context, bounds: Option<Bounds>, text: bool) -> Option<String> {
        const PAINTING: [&str; 10] = ["fill-rule", "fill", "stroke", "fill-opacity", "stroke-width", "opacity", "stroke-linecap", "stroke-linejoin", "stroke-miterlimit", "stroke-dasharray"];
        if PAINTING.iter().all(|name| context.computed.get(name).is_none()) {
            return None;
        }
        let get = |name: &str| context.computed.get(name);
        let faded = |color: SemioRgba, name: &str| SemioRgba { a: color.a * get(name).and_then(fraction).unwrap_or(1.0) as f32, ..color };
        let (fill, mut gradient) = self.server(get("fill").unwrap_or("#000000"), context, bounds, text);
        if let Some(gradient) = gradient.as_mut() {
            for stop in &mut gradient.stops {
                stop.color = faded(stop.color, "fill-opacity");
            }
        }
        let fill = fill.map(|color| faded(color, "fill-opacity"));
        let (stroke, outline) = self.server(get("stroke").unwrap_or("none"), context, bounds, text);
        if outline.is_some() {
            self.note(SvgLossCode::StrokeGradient, get("stroke").unwrap_or_default());
        }
        let stroke = stroke.map(|color| faded(color, "stroke-opacity"));
        let stroke_width = get("stroke-width").and_then(|width| length(width, context.diagonal(), context.font));
        let cap = get("stroke-linecap").and_then(|cap| match cap { "butt" => Some(DrawLineCap::Butt), "round" => Some(DrawLineCap::Round), "square" => Some(DrawLineCap::Square), _ => None });
        let join = get("stroke-linejoin").and_then(|join| match join { "miter" => Some(DrawLineJoin::Miter), "round" => Some(DrawLineJoin::Round), "bevel" => Some(DrawLineJoin::Bevel), _ => None });
        let miter_limit = get("stroke-miterlimit").and_then(|limit| limit.parse::<f64>().ok());
        let mut dash: Vec<f64> = get("stroke-dasharray").map(|dash| dash.split([',', ' ', '\t', '\n', '\r']).filter(|part| !part.is_empty()).filter_map(|part| length(part, context.diagonal(), context.font)).collect()).unwrap_or_default();
        if dash.iter().all(|length| *length == 0.0) {
            dash.clear();
        }
        let offset = get("stroke-dashoffset").and_then(|offset| length(offset, context.diagonal(), context.font)).unwrap_or(0.0);
        if offset != 0.0 && !dash.is_empty() {
            if dash.len() % 2 == 1 {
                dash.extend_from_within(..);
            }
            let (moved, in_gap) = shifted_dash(&dash, offset);
            dash = moved;
            if in_gap && matches!(cap, Some(DrawLineCap::Round | DrawLineCap::Square)) {
                self.note(SvgLossCode::DashOffset, get("stroke-dashoffset").unwrap_or_default());
            }
        }
        let fill_rule = (get("fill-rule") == Some("evenodd")).then_some(DrawFillRule::Evenodd);
        let paint = DrawPaint { gradient, cap, join, miter_limit, fill_rule, dash, clip: Vec::new() };
        let mut held = None;
        let style = self.style_mut(&mut held);
        *style = DrawStyle { name: style.name.clone(), fill, stroke, stroke_width, opacity: None, paint: (!paint.is_plain()).then_some(paint) };
        held
    }
    //#endregion 🔖️Paint

    //#region 🔖️Placement
    /// 🔀️ Applies a skewing or collapsing map to the geometry itself.
    fn bake(&mut self, node: DrawNode, m: Matrix) -> DrawNode {
        match node {
            DrawNode::Path { segments, mut style } => {
                if style.is_some() {
                    let scale = geometry::mean_scale(m);
                    let held = self.style_mut(&mut style);
                    let stroked = held.stroke.is_some();
                    if stroked {
                        held.stroke_width = Some(held.stroke_width.unwrap_or(1.0) * scale);
                    }
                    if let Some(paint) = held.paint.as_mut() {
                        paint.dash.iter_mut().for_each(|length| *length *= scale);
                        paint.clip = geometry::transform(&paint.clip, m);
                        if let Some(gradient) = paint.gradient.as_mut() {
                            gradient.transform = Some(affine(geometry::multiply(m, gradient.transform.map_or(IDENTITY, matrix))));
                        }
                    }
                    if stroked && !geometry::is_similarity(m) {
                        self.note(SvgLossCode::StrokeUnevenScale, "transform");
                    }
                }
                DrawNode::Path { segments: geometry::transform(&segments, m), style }
            }
            DrawNode::Text { value, at, style, metadata } => {
                let mut metadata = metadata.unwrap_or(DrawingSourceTextMetadata { family: None, size: None, transform: None });
                metadata.transform = Some(affine(geometry::multiply(m, metadata.transform.map_or(IDENTITY, matrix))));
                DrawNode::Text { value, at, style, metadata: Some(metadata) }
            }
            DrawNode::Group { transform, children } => {
                let m = geometry::multiply(m, geometry::matrix_of(&transform));
                let children = children.into_iter().map(|child| self.place(child, m)).collect();
                DrawNode::Group { transform: SemioTransform::identity(), children }
            }
            DrawNode::Image { at, width, height, mime, bytes } => {
                self.note(SvgLossCode::ImageSkewed, "image");
                DrawNode::Image { at: geometry::apply(m, at), width: width * m[0].hypot(m[1]), height: height * m[2].hypot(m[3]), mime, bytes }
            }
        }
    }

    /// 📍️ The node seen through `m`: a group transform where the map allows one, else applied to the geometry.
    fn place(&mut self, node: DrawNode, m: Matrix) -> DrawNode {
        if m == IDENTITY {
            return node;
        }
        let Some(placed) = geometry::decompose(m) else { return self.bake(node, m) };
        match node {
            DrawNode::Group { transform, children } if transform == SemioTransform::identity() => DrawNode::Group { transform: placed, children },
            other => DrawNode::Group { transform: placed, children: vec![other] },
        }
    }

    /// 🌫️ Multiplies `opacity` into every painted leaf and returns their number.
    fn fade(&mut self, node: &mut DrawNode, opacity: f32) -> usize {
        match node {
            DrawNode::Path { style, .. } | DrawNode::Text { style, .. } => {
                let held = self.style_mut(style);
                held.opacity = Some(held.opacity.unwrap_or(1.0) * opacity);
                1
            }
            DrawNode::Group { children, .. } => children.iter_mut().map(|child| self.fade(child, opacity)).sum(),
            DrawNode::Image { .. } => {
                if opacity < 1.0 {
                    self.note(SvgLossCode::ImageEffect, "opacity");
                }
                1
            }
        }
    }

    /// ✂️ Limits every leaf to `clip`, given in the coordinates of `node`.
    fn clip(&mut self, node: &mut DrawNode, clip: &[PathSegment]) {
        match node {
            DrawNode::Path { style, .. } => self.clip_style(style, clip.to_vec()),
            DrawNode::Text { style, metadata, .. } => match metadata.as_ref().and_then(|metadata| metadata.transform) {
                Some(t) => match geometry::invert(matrix(t)) {
                    Some(back) => self.clip_style(style, geometry::transform(clip, back)),
                    None => {}
                },
                None => self.clip_style(style, clip.to_vec()),
            },
            DrawNode::Group { transform, children } => {
                let Some(back) = geometry::invert(geometry::matrix_of(transform)) else { return };
                let inner = geometry::transform(clip, back);
                for child in children {
                    self.clip(child, &inner);
                }
            }
            DrawNode::Image { .. } => self.note(SvgLossCode::ImageEffect, "clip-path"),
        }
    }

    fn clip_style(&mut self, style: &mut Option<String>, outer: Vec<PathSegment>) {
        let paint = self.style_mut(style).paint.get_or_insert_with(DrawPaint::default);
        let holds = |frame: &[PathSegment], content: &[PathSegment]| match (geometry::as_rectangle(frame), geometry::bounds(content)) {
            (Some(f), Some(c)) => f[0] <= c[0] && f[1] <= c[1] && f[2] >= c[2] && f[3] >= c[3],
            _ => false,
        };
        if paint.clip.is_empty() || holds(&paint.clip, &outer) {
            paint.clip = outer;
        } else if !holds(&outer, &paint.clip) {
            self.note(SvgLossCode::ClipNested, "clip-path");
        }
    }

    /// 🔪️ The outline of the clip path `id` for a node with box `bounds`: `None` where it cannot be applied, empty where nothing remains.
    fn clip_outline(&mut self, id: &str, context: &Context, bounds: Option<Bounds>) -> Option<Vec<PathSegment>> {
        let Some(("clipPath", attrs, children)) = self.ids.get(id).copied().and_then(element_parts) else {
            self.note(SvgLossCode::ReferenceMissing, id);
            return None;
        };
        let mut m = self.transform_of(attribute(attrs, "transform"));
        if attribute(attrs, "clipPathUnits") == Some("objectBoundingBox") {
            let Some([x0, y0, x1, y1]) = bounds else {
                self.note(SvgLossCode::ClipContent, id);
                return None;
            };
            m = geometry::multiply(m, [x1 - x0, 0.0, 0.0, y1 - y0, x0, y0]);
        }
        let holder = self.context("clipPath", attrs, context);
        if holder.computed.own.contains_key("clip-path") {
            self.note(SvgLossCode::ClipNested, id);
        }
        let mut shapes: Vec<Vec<PathSegment>> = Vec::new();
        for child in children {
            let Some((mut tag, mut attrs, _)) = element_parts(child) else { continue };
            let mut context = self.context(tag, attrs, &holder);
            let mut local = self.own_transform(attrs, &context);
            if tag == "use" {
                let x = self.number(attrs, "x", context.viewport[0], context.font).unwrap_or(0.0);
                let y = self.number(attrs, "y", context.viewport[1], context.font).unwrap_or(0.0);
                let Some((target_tag, target, _)) = link(attrs).and_then(|href| href.strip_prefix('#')).and_then(|id| self.ids.get(id).copied()).and_then(element_parts) else {
                    self.note(SvgLossCode::ReferenceMissing, id);
                    continue;
                };
                context = self.context(target_tag, target, &context);
                local = geometry::multiply(geometry::multiply(local, [1.0, 0.0, 0.0, 1.0, x, y]), self.own_transform(target, &context));
                (tag, attrs) = (target_tag, target);
            }
            if context.computed.get("display") == Some("none") || matches!(context.computed.get("visibility"), Some("hidden" | "collapse")) {
                continue;
            }
            if context.computed.own.contains_key("clip-path") {
                self.note(SvgLossCode::ClipNested, id);
            }
            let Some(segments) = self.shape(tag, attrs, &context) else {
                if tag == "text" {
                    self.note(SvgLossCode::ClipContent, id);
                }
                continue;
            };
            if context.computed.get("clip-rule") == Some("evenodd") && segments.iter().filter(|segment| matches!(segment, PathSegment::MoveTo { .. })).count() > 1 {
                self.note(SvgLossCode::ClipRule, id);
            }
            shapes.push(geometry::transform(&segments, geometry::multiply(m, local)));
        }
        let cancels = shapes.iter().enumerate().any(|(i, a)| {
            shapes[i + 1..].iter().any(|b| match (geometry::bounds(a), geometry::bounds(b)) {
                (Some(p), Some(q)) => p[0] < q[2] && q[0] < p[2] && p[1] < q[3] && q[1] < p[3] && geometry::signed_area(a) * geometry::signed_area(b) < 0.0,
                _ => false,
            })
        });
        if cancels {
            self.note(SvgLossCode::ClipUnion, id);
        }
        Some(shapes.concat())
    }
    //#endregion 🔖️Placement

    //#region 🔖️Elements
    /// 🔷️ The outline of a basic shape or path, `None` for any other element.
    fn shape(&mut self, tag: &str, attrs: &[XmlAttr], context: &Context) -> Option<Vec<PathSegment>> {
        let [width, height] = context.viewport;
        let (diagonal, font) = (context.diagonal(), context.font);
        Some(match tag {
            "rect" => {
                let x = self.number(attrs, "x", width, font).unwrap_or(0.0);
                let y = self.number(attrs, "y", height, font).unwrap_or(0.0);
                let w = self.size(attrs, "width", width, font).unwrap_or(0.0);
                let h = self.size(attrs, "height", height, font).unwrap_or(0.0);
                let (rx, ry) = (self.size(attrs, "rx", width, font), self.size(attrs, "ry", height, font));
                geometry::rectangle(x, y, w, h, rx.or(ry).unwrap_or(0.0), ry.or(rx).unwrap_or(0.0))
            }
            "circle" => {
                let cx = self.number(attrs, "cx", width, font).unwrap_or(0.0);
                let cy = self.number(attrs, "cy", height, font).unwrap_or(0.0);
                let r = self.size(attrs, "r", diagonal, font).unwrap_or(0.0);
                geometry::ellipse(cx, cy, r, r)
            }
            "ellipse" => {
                let cx = self.number(attrs, "cx", width, font).unwrap_or(0.0);
                let cy = self.number(attrs, "cy", height, font).unwrap_or(0.0);
                let (rx, ry) = (self.size(attrs, "rx", width, font), self.size(attrs, "ry", height, font));
                geometry::ellipse(cx, cy, rx.or(ry).unwrap_or(0.0), ry.or(rx).unwrap_or(0.0))
            }
            "line" => {
                let x1 = self.number(attrs, "x1", width, font).unwrap_or(0.0);
                let y1 = self.number(attrs, "y1", height, font).unwrap_or(0.0);
                let x2 = self.number(attrs, "x2", width, font).unwrap_or(0.0);
                let y2 = self.number(attrs, "y2", height, font).unwrap_or(0.0);
                vec![PathSegment::MoveTo { to: SemioPoint2 { x: x1, y: y1 } }, PathSegment::LineTo { to: SemioPoint2 { x: x2, y: y2 } }]
            }
            "polyline" | "polygon" => {
                let text = attribute(attrs, "points").unwrap_or_default();
                let points = points_prefix(text);
                if parse_points(text).is_err() {
                    self.note(SvgLossCode::DataTruncated, tag);
                }
                let mut segments: Vec<PathSegment> = points.iter().take_while(|(x, y)| x.is_finite() && y.is_finite()).enumerate().map(|(i, &(x, y))| if i == 0 { PathSegment::MoveTo { to: SemioPoint2 { x, y } } } else { PathSegment::LineTo { to: SemioPoint2 { x, y } } }).collect();
                if tag == "polygon" && !segments.is_empty() {
                    segments.push(PathSegment::Close);
                }
                segments
            }
            "path" => {
                let text = attribute(attrs, "d").unwrap_or_default();
                if parse_path_data(text).is_err() {
                    self.note(SvgLossCode::DataTruncated, tag);
                }
                let mut segments = resolve_path_commands(&path_data_prefix(text));
                let finite = segments.iter().take_while(|segment| geometry::bounds(std::slice::from_ref(*segment)).is_none_or(|b| b.iter().all(|value| value.is_finite()))).count();
                if finite < segments.len() {
                    self.note(SvgLossCode::DataTruncated, tag);
                    segments.truncate(finite);
                }
                segments
            }
            _ => return None,
        })
    }

    fn children(&mut self, children: &'a [XmlNode], context: &Context) -> DrawNode {
        DrawNode::Group { transform: SemioTransform::identity(), children: children.iter().filter_map(|child| self.element(child, context)).collect() }
    }

    /// 🪟️ The content of a `svg` or `symbol` element in a viewport of the given size, with the map into its parent.
    fn viewport(&mut self, attrs: &[XmlAttr], children: &'a [XmlNode], context: &Context, size: [Option<f64>; 2]) -> Option<(DrawNode, Matrix)> {
        let x = self.number(attrs, "x", context.viewport[0], context.font).unwrap_or(0.0);
        let y = self.number(attrs, "y", context.viewport[1], context.font).unwrap_or(0.0);
        let width = size[0].or_else(|| self.size(attrs, "width", context.viewport[0], context.font)).unwrap_or(context.viewport[0]);
        let height = size[1].or_else(|| self.size(attrs, "height", context.viewport[1], context.font)).unwrap_or(context.viewport[1]);
        let view = attribute(attrs, "viewBox").and_then(|text| parse_view_box(text).ok()).filter(|view| view.width > 0.0 && view.height > 0.0);
        let mut inner = context.clone();
        let (mut scale, mut shift) = ([1.0, 1.0], [x, y]);
        if let Some(view) = view {
            inner.viewport = [view.width, view.height];
            let ratio = attribute(attrs, "preserveAspectRatio").unwrap_or("xMidYMid meet");
            scale = [width / view.width, height / view.height];
            if !ratio.starts_with("none") {
                let one = if ratio.ends_with("slice") { scale[0].max(scale[1]) } else { scale[0].min(scale[1]) };
                scale = [one, one];
            }
            let part = |min: &str, max: &str| if ratio.contains(min) { 0.0 } else if ratio.contains(max) { 1.0 } else { 0.5 };
            shift = [x + (width - view.width * scale[0]) * part("xMin", "xMax") - view.min_x * scale[0], y + (height - view.height * scale[1]) * part("YMin", "YMax") - view.min_y * scale[1]];
        } else {
            inner.viewport = [width, height];
        }
        if !(scale[0] > 0.0 && scale[1] > 0.0) {
            return None;
        }
        let region = [(x - shift[0]) / scale[0], (y - shift[1]) / scale[1], width / scale[0], height / scale[1]];
        let mut node = self.children(children, &inner);
        let visible = attribute(attrs, "overflow") == Some("visible");
        if !visible && bounds_in(&node, IDENTITY).is_some_and(|b| b[0] < region[0] - 1e-6 || b[1] < region[1] - 1e-6 || b[2] > region[0] + region[2] + 1e-6 || b[3] > region[1] + region[3] + 1e-6) {
            self.clip(&mut node, &geometry::rectangle(region[0], region[1], region[2], region[3], 0.0, 0.0));
        }
        Some((node, [scale[0], 0.0, 0.0, scale[1], shift[0], shift[1]]))
    }

    fn reference_use(&mut self, attrs: &'a [XmlAttr], context: &Context) -> Option<DrawNode> {
        let id = link(attrs).and_then(|href| href.strip_prefix('#'))?;
        let Some(target) = self.ids.get(id).copied() else {
            self.note(SvgLossCode::ReferenceMissing, id);
            return None;
        };
        if self.expanding.contains(&id) || self.expanding.len() >= REFERENCE_DEPTH {
            self.note(SvgLossCode::ReferenceCut, id);
            return None;
        }
        self.expanding.push(id);
        let node = match element_parts(target) {
            Some((tag @ ("symbol" | "svg"), inner, children)) => {
                let size = [self.size(attrs, "width", context.viewport[0], context.font), self.size(attrs, "height", context.viewport[1], context.font)];
                let context = self.context(tag, inner, context);
                self.viewport(inner, children, &context, size).map(|(node, m)| self.place(node, m))
            }
            _ => self.element(target, context),
        };
        self.expanding.pop();
        node
    }

    fn text(&mut self, attrs: &[XmlAttr], children: &[XmlNode], context: &Context) -> DrawNode {
        let [width, height] = context.viewport;
        let at = |walker: &mut Self, name: &str, whole: f64| {
            let parts: Vec<&str> = attribute(attrs, name).map(|text| text.split(|ch: char| ch == ',' || ch.is_ascii_whitespace()).filter(|part| !part.is_empty()).collect()).unwrap_or_default();
            if parts.len() > 1 {
                walker.note(SvgLossCode::TextRunsMerged, name);
            }
            parts.first().and_then(|part| length(part, whole, context.font)).unwrap_or(0.0)
        };
        let (x, y) = (at(self, "x", width), at(self, "y", height));
        let (dx, dy) = (at(self, "dx", width), at(self, "dy", height));
        let mut value = String::new();
        let mut broken = false;
        self.runs(children, context, [x, y], &mut value, &mut broken);
        for (name, plain) in [("text-anchor", "start"), ("font-weight", "normal"), ("font-style", "normal"), ("letter-spacing", "normal"), ("word-spacing", "normal"), ("text-decoration", "none")] {
            if context.computed.get(name).is_some_and(|stated| stated != plain && stated != "0" && stated != "400") {
                self.note(SvgLossCode::TextStyle, name);
            }
        }
        let style = self.style(context, None, true);
        let family = context.computed.get("font-family").and_then(|family| match DrawingNamedFamily::new(family.to_owned()) {
            Ok(family) => Some(family),
            Err(_) => {
                self.note(SvgLossCode::TextMetadata, "font-family");
                None
            }
        });
        let size = context.computed.get("font-size").and_then(|stated| {
            let relative = context.font_stated && !stated.ends_with("px") && stated.parse::<f64>().is_err() && length(stated, 1.0, 1.0).is_some_and(|_| stated.ends_with('%') || stated.ends_with("em") || stated.ends_with("ex"));
            match DrawingSourceTextSize::expression(if relative { context.font.to_string() } else { stated.to_owned() }) {
                Ok(size) => Some(size),
                Err(_) => {
                    self.note(SvgLossCode::TextMetadata, "font-size");
                    None
                }
            }
        });
        let metadata = (family.is_some() || size.is_some()).then_some(DrawingSourceTextMetadata { family, size, transform: None });
        DrawNode::Text { value, at: SemioPoint2 { x: x + dx, y: y + dy }, style, metadata }
    }

    fn runs(&mut self, children: &[XmlNode], context: &Context, at: [f64; 2], value: &mut String, broken: &mut bool) {
        for child in children {
            match child {
                XmlNode::Text { text } | XmlNode::CData { text } => {
                    *broken |= text.contains(['\n', '\r']);
                    value.push_str(text);
                }
                _ => {
                    let Some((tag @ ("tspan" | "textPath" | "a"), attrs, inner)) = element_parts(child) else { continue };
                    let run = self.context(tag, attrs, context);
                    let first = |name: &str| attribute(attrs, name).and_then(|text| text.split_ascii_whitespace().next()).and_then(|part| length(part, context.viewport[0], context.font));
                    let moved = first("x").is_some_and(|x| x != at[0]) || first("dx").is_some_and(|dx| dx != 0.0) || !*broken && (first("y").is_some_and(|y| y != at[1]) || first("dy").is_some_and(|dy| dy != 0.0));
                    let restyled = ["fill", "stroke", "fill-opacity", "stroke-width", "opacity", "font-family", "font-size", "font-weight", "font-style", "display", "visibility"].iter().any(|name| run.computed.get(name) != context.computed.get(name));
                    if tag == "textPath" || moved || restyled {
                        self.note(SvgLossCode::TextRunsMerged, tag);
                    }
                    *broken = false;
                    self.runs(inner, &run, at, value, broken);
                }
            }
        }
    }

    fn image(&mut self, attrs: &[XmlAttr], context: &Context) -> Option<DrawNode> {
        let Some((mime, bytes)) = link(attrs).and_then(decode_data_uri) else {
            self.note(SvgLossCode::ImageDropped, link(attrs).map_or("image", |href| href.get(..href.len().min(64)).unwrap_or("image")));
            return None;
        };
        let at = SemioPoint2 { x: self.number(attrs, "x", context.viewport[0], context.font).unwrap_or(0.0), y: self.number(attrs, "y", context.viewport[1], context.font).unwrap_or(0.0) };
        let width = self.size(attrs, "width", context.viewport[0], context.font).unwrap_or(0.0);
        let height = self.size(attrs, "height", context.viewport[1], context.font).unwrap_or(0.0);
        Some(DrawNode::Image { at, width, height, mime, bytes })
    }

    /// 🧱️ One element as a node in the coordinates of its parent.
    fn element(&mut self, node: &'a XmlNode, parent: &Context) -> Option<DrawNode> {
        let (tag, attrs, children) = element_parts(node)?;
        match tag {
            "title" | "desc" | "metadata" | "defs" | "style" | "linearGradient" | "radialGradient" | "stop" | "clipPath" | "symbol" | "marker" | "mask" | "filter" | "pattern" | "font" | "font-face" | "color-profile" | "view" | "cursor" => return None,
            "animate" | "animateColor" | "animateMotion" | "animateTransform" | "set" | "script" => {
                self.note(SvgLossCode::AnimationDropped, tag);
                return None;
            }
            _ if tag.contains(':') => return None,
            _ => {}
        }
        let subject = attribute(attrs, "id").unwrap_or(tag);
        if self.budget == 0 {
            self.note(SvgLossCode::ReferenceCut, subject);
            return None;
        }
        self.budget -= 1;
        let context = self.context(tag, attrs, parent);
        if context.computed.get("display") == Some("none") {
            self.note(SvgLossCode::HiddenDropped, subject);
            return None;
        }
        let leaf = matches!(tag, "rect" | "circle" | "ellipse" | "line" | "polyline" | "polygon" | "path" | "text" | "image");
        if leaf && matches!(context.computed.get("visibility"), Some("hidden" | "collapse")) {
            self.note(SvgLossCode::HiddenDropped, subject);
            return None;
        }
        let effects = [("mask", "none"), ("filter", "none"), ("mix-blend-mode", "normal"), ("vector-effect", "none")];
        let marked = leaf && ["marker", "marker-start", "marker-mid", "marker-end"].iter().any(|name| context.computed.get(name).is_some_and(|value| value != "none"));
        if marked || effects.iter().any(|(name, plain)| context.computed.own.get(*name).is_some_and(|value| value != plain)) {
            self.note(SvgLossCode::EffectDropped, subject);
        }
        let mut own = self.own_transform(attrs, &context);
        let (mut node, group) = match tag {
            "g" | "a" => (self.children(children, &context), true),
            "switch" => {
                let chosen = children.iter().find(|child| element_parts(child).is_some_and(|(_, attrs, _)| attribute(attrs, "requiredExtensions").is_none()));
                (DrawNode::Group { transform: SemioTransform::identity(), children: chosen.and_then(|child| self.element(child, &context)).into_iter().collect() }, true)
            }
            "svg" => {
                let (node, inner) = self.viewport(attrs, children, &context, [None, None])?;
                own = geometry::multiply(own, inner);
                (node, true)
            }
            "use" => {
                let x = self.number(attrs, "x", context.viewport[0], context.font).unwrap_or(0.0);
                let y = self.number(attrs, "y", context.viewport[1], context.font).unwrap_or(0.0);
                let target = self.reference_use(attrs, &context)?;
                own = geometry::multiply(own, [1.0, 0.0, 0.0, 1.0, x, y]);
                (DrawNode::Group { transform: SemioTransform::identity(), children: vec![target] }, true)
            }
            "text" => (self.text(attrs, children, &context), false),
            "image" => (self.image(attrs, &context)?, false),
            _ => {
                let Some(segments) = self.shape(tag, attrs, &context) else {
                    self.note(SvgLossCode::ElementDropped, tag);
                    return None;
                };
                let outline = geometry::bounds(&segments);
                let style = self.style(&context, outline, false);
                (DrawNode::Path { segments, style }, false)
            }
        };
        if let Some(value) = context.computed.own.get("clip-path").filter(|value| *value != "none") {
            match reference(value) {
                Some((id, _)) => {
                    let bounds = bounds_in(&node, IDENTITY);
                    match self.clip_outline(id, &context, bounds) {
                        Some(outline) if outline.is_empty() => {
                            self.note(SvgLossCode::ClippedAway, subject);
                            return None;
                        }
                        Some(outline) => self.clip(&mut node, &outline),
                        None => {}
                    }
                }
                None => self.note(SvgLossCode::ClipContent, value),
            }
        }
        if let Some(opacity) = context.computed.own.get("opacity").and_then(|value| fraction(value)) {
            let painted = self.fade(&mut node, opacity as f32);
            if group && painted > 1 && opacity < 1.0 {
                self.note(SvgLossCode::GroupOpacity, subject);
            }
        }
        if let DrawNode::Text { metadata, .. } = &mut node {
            if attribute(attrs, "transform").is_some() {
                metadata.get_or_insert(DrawingSourceTextMetadata { family: None, size: None, transform: None }).transform = Some(affine(own));
            }
            return Some(node);
        }
        Some(self.place(node, own))
    }
    //#endregion 🔖️Elements

    /// 🧺️ Keeps one style per distinct paint, named in the order of first use.
    fn merge(&self, node: &mut DrawNode, merged: &mut Vec<DrawStyle>) {
        match node {
            DrawNode::Path { style, .. } | DrawNode::Text { style, .. } => {
                let Some(held) = style.as_deref().and_then(|name| name.parse::<usize>().ok()).map(|index| &self.styles[index]) else { return };
                let found = merged.iter().position(|one| one.fill == held.fill && one.stroke == held.stroke && one.stroke_width == held.stroke_width && one.opacity == held.opacity && one.paint == held.paint);
                let index = found.unwrap_or_else(|| {
                    merged.push(DrawStyle { name: format!("style{}", merged.len()), ..held.clone() });
                    merged.len() - 1
                });
                *style = Some(merged[index].name.clone());
            }
            DrawNode::Group { children, .. } => children.iter_mut().for_each(|child| self.merge(child, merged)),
            DrawNode::Image { .. } => {}
        }
    }
}
//#endregion 🔖️Walk

//#region 🔖️Document
/// 🌳️ The drawing of the document whose root element is `root`, with what had to be adjusted.
pub fn drawing_from_svg_node(root: &XmlNode) -> Result<Noticed<SemioDrawingSnapshot>, String> {
    let Some(("svg", attrs, children)) = element_parts(root) else { return Err("svg→semio/drawing: root element is not <svg>".into()) };
    let mut walker = Walker { ids: BTreeMap::new(), rules: Vec::new(), styles: Vec::new(), notices: Vec::new(), expanding: Vec::new(), budget: ELEMENT_BUDGET };
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        let Some((tag, attrs, children)) = element_parts(node) else { continue };
        if let Some(id) = attribute(attrs, "id") {
            walker.ids.entry(id).or_insert(node);
        }
        if tag == "style" {
            let css: String = children.iter().filter_map(|child| match child { XmlNode::Text { text } | XmlNode::CData { text } => Some(text.as_str()), _ => None }).collect();
            style::style_sheet(&css, &mut walker.rules, &mut walker.notices);
        }
        pending.extend(children.iter().rev());
    }
    let view = attribute(attrs, "viewBox").and_then(|text| match parse_view_box(text) {
        Ok(view) if view.width > 0.0 && view.height > 0.0 && [view.min_x, view.min_y, view.width, view.height].iter().all(|value| value.is_finite()) => Some(view),
        _ => {
            walker.note(SvgLossCode::ValueIgnored, text);
            None
        }
    });
    let page = [("width", view.as_ref().map_or(0.0, |view| view.width)), ("height", view.as_ref().map_or(0.0, |view| view.height))].map(|(name, whole)| attribute(attrs, name).and_then(|text| length(text, whole, 16.0)).map(|value| value.max(0.0)));
    let size = match &view {
        Some(view) => [view.width, view.height],
        None => [page[0].unwrap_or(0.0), page[1].unwrap_or(0.0)],
    };
    if view.is_some() && page.iter().zip(size).any(|(stated, used)| stated.is_some_and(|stated| (stated - used).abs() > 1e-6)) {
        walker.note(SvgLossCode::ViewportScale, "viewBox");
    }
    let outer = Context { computed: Computed::default(), font: 16.0, font_stated: false, viewport: size };
    let context = walker.context("svg", attrs, &outer);
    let mut canvas = DrawCanvas { width: size[0], height: size[1], background: None };
    let first = children.iter().position(|child| element_parts(child).is_some());
    let mut skipped = None;
    if let Some(("rect", rect, _)) = first.and_then(|first| element_parts(&children[first])) {
        if attribute(rect, "id") == Some("canvas-background") && attribute(rect, "transform").is_none() {
            let computed = cascade("rect", rect, &walker.rules, &context.computed, &mut walker.notices);
            canvas.background = computed.get("fill").and_then(colour).map(|color| SemioRgba { a: color.a * computed.get("fill-opacity").and_then(fraction).unwrap_or(1.0) as f32, ..color });
            skipped = first;
        }
    }
    let nodes = children.iter().enumerate().filter(|(index, _)| Some(*index) != skipped).filter_map(|(_, child)| walker.element(child, &context)).collect();
    let mut body = DrawNode::Group { transform: SemioTransform::identity(), children: nodes };
    if let Some(opacity) = context.computed.own.get("opacity").and_then(|value| fraction(value)) {
        if walker.fade(&mut body, opacity as f32) > 1 && opacity < 1.0 {
            walker.note(SvgLossCode::GroupOpacity, "svg");
        }
    }
    let own = walker.own_transform(attrs, &context);
    let origin = view.as_ref().map_or(IDENTITY, |view| [1.0, 0.0, 0.0, 1.0, -view.min_x, -view.min_y]);
    let mut body = walker.place(body, geometry::multiply(origin, own));
    let mut styles = Vec::new();
    walker.merge(&mut body, &mut styles);
    let layers = vec![DrawLayer { id: "0".into(), name: "root".into(), visible: true, root: body }];
    Ok(Noticed { value: SemioDrawingSnapshot { schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(), canvas, styles, layers }, notices: walker.notices })
}

/// 📜️ The drawing of SVG source text; only text that is no XML or has no `svg` root is refused.
pub fn drawing_from_svg_text(text: &str) -> Result<Noticed<SemioDrawingSnapshot>, String> {
    let mut document = semio_framework_dsl_record::__rt::DecodedFieldOwner::new(xml_document_from_text(text.trim_start_matches('\u{feff}'))?, semio_s_artifact_stdio_xml::schema::snapshot::ownership::retire_xml_document);
    drawing_from_svg_node(document.as_mut().root.as_ref().ok_or("svg→semio/drawing: document has no root element")?)
}
//#endregion 🔖️Document

//#region 🔖️Deserializer
pub struct SemioDrawingFromSvg;

impl ArtifactDeserializer for SemioDrawingFromSvg {
    type From = SvgSnapshot;
    type Into = SemioDrawingSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        Ok(Self::deserialize_noticed(from).await?.value)
    }

    async fn deserialize_noticed(from: &Self::From) -> Result<Noticed<Self::Into>, store::PackError> {
        let refuse = |detail: String| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, detail));
        let root_node = from.doc.root.as_ref().ok_or_else(|| refuse("svg→semio/drawing: document has no root element".into()))?;
        let mut native = semio_framework_dsl_record::__rt::DecodedFieldOwner::new(XmlDocument { root: Some(native_svg_node(root_node)), ..Default::default() }, semio_s_artifact_stdio_xml::schema::snapshot::ownership::retire_xml_document);
        drawing_from_svg_node(native.as_mut().root.as_ref().expect("SVG physical bridge root")).map_err(refuse)
    }
}
//#endregion 🔖️Deserializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
