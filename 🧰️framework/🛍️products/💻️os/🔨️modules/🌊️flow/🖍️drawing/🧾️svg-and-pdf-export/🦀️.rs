//! 🧾️ SVG and PDF export of the drawing kernel: both walk the flattened scene with its transforms, styles, gradients, opacity and clips. See [`super`].

use super::*;
use super::affine_path_geometry::{cubic_segments, include_segments, Bounds};
use semio_framework_2d::PathSegment;
use std::fmt::Write as _;
use super::store_and_geometry::{scene_bounds, text_box};

// #region 🔖️Style
/// ✂️ The stroke that actually paints: finite and wider than nothing.
fn painted_stroke(node: &SceneNode) -> Option<&StrokeStyle> {
    node.stroke.as_ref().filter(|stroke| stroke.width.is_finite() && stroke.width > 0.0)
}

/// ➖️ The dash list, when both SVG and PDF accept it as a dash pattern.
fn painted_dash(stroke: &StrokeStyle) -> Option<String> {
    let valid = stroke.dash.iter().all(|value| value.is_finite() && *value >= 0.0) && stroke.dash.iter().any(|value| *value > 0.0);
    valid.then(|| stroke.dash.iter().map(f64::to_string).collect::<Vec<_>>().join(" "))
}
// #endregion 🔖️Style

/// 🕳️ Whether a node paints by the even-odd rule.
fn evenodd(node: &SceneNode) -> bool {
    node.fill_rule == Some(FillRule::Evenodd)
}

// #region 🔖️Svg
fn color_css(color: [f64; 4]) -> String {
    let [r, g, b] = [0, 1, 2].map(|channel| (color[channel] * 255.0).round().clamp(0.0, 255.0) as u8);
    let a = color[3].clamp(0.0, 1.0);
    if (a - 1.0).abs() < f64::EPSILON {
        format!("#{:02x}{:02x}{:02x}", r, g, b)
    } else {
        format!("rgba({r},{g},{b},{a:.3})")
    }
}

fn segments_to_svg_d(segments: &[PathSegment]) -> String {
    let mut out = String::new();
    for segment in segments {
        let _ = match segment {
            PathSegment::Move { to } => write!(out, "M {} {} ", to[0], to[1]),
            PathSegment::Line { to } => write!(out, "L {} {} ", to[0], to[1]),
            PathSegment::Quad { ctrl, to } => write!(out, "Q {} {} {} {} ", ctrl[0], ctrl[1], to[0], to[1]),
            PathSegment::Cubic { ctrl1, ctrl2, to } => write!(out, "C {} {} {} {} {} {} ", ctrl1[0], ctrl1[1], ctrl2[0], ctrl2[1], to[0], to[1]),
            PathSegment::Arc { rx, ry, rotation, large_arc, sweep, to } => write!(out, "A {} {} {} {} {} {} {} ", rx, ry, rotation, u8::from(*large_arc), u8::from(*sweep), to[0], to[1]),
            PathSegment::Close => write!(out, "Z "),
        };
    }
    out.truncate(out.trim_end().len());
    out
}

fn append_xml_text(output: &mut String, text: &str) {
    for character in text.chars() {
        match character {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '\r' => output.push_str("&#13;"),
            character => output.push(character),
        }
    }
}

/// 🌈️ Writes the gradient definition of one node and returns its `fill` value.
fn svg_paint(defs: &mut String, fill: &FillStyle, index: usize) -> String {
    let (tag, id, geometry, stops) = match fill {
        FillStyle::Solid { color } => return color_css(*color),
        FillStyle::LinearGradient { x1, y1, x2, y2, stops } => ("linearGradient", format!("lg{index}"), format!(r#"x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}""#), stops),
        FillStyle::RadialGradient { cx, cy, r, stops } => ("radialGradient", format!("rg{index}"), format!(r#"cx="{cx}" cy="{cy}" r="{r}""#), stops),
    };
    if stops.is_empty() {
        return "none".into();
    }
    let _ = write!(defs, r#"<{tag} id="{id}" gradientUnits="userSpaceOnUse" {geometry}>"#);
    for stop in stops {
        let [r, g, b, a] = stop.color;
        let _ = write!(defs, r#"<stop offset="{}" stop-color="{}""#, stop.offset, color_css([r, g, b, 1.0]));
        if a < 1.0 {
            let _ = write!(defs, r#" stop-opacity="{}""#, a.max(0.0));
        }
        defs.push_str("/>");
    }
    let _ = write!(defs, "</{tag}>");
    format!("url(#{id})")
}

fn svg_stroke(out: &mut String, node: &SceneNode) {
    let Some(stroke) = painted_stroke(node) else { return };
    let cap = match stroke.cap { LineCap::Butt => "butt", LineCap::Round => "round", LineCap::Square => "square" };
    let join = match stroke.join { LineJoin::Miter => "miter", LineJoin::Round => "round", LineJoin::Bevel => "bevel" };
    let _ = write!(out, r#" stroke="{}" stroke-width="{}" stroke-linecap="{cap}" stroke-linejoin="{join}""#, color_css(stroke.color), stroke.width);
    if let Some(limit) = node.miter_limit {
        let _ = write!(out, r#" stroke-miterlimit="{limit}""#);
    }
    if let Some(dash) = painted_dash(stroke) {
        let _ = write!(out, r#" stroke-dasharray="{dash}""#);
    }
}

fn svg_text(out: &mut String, x: f64, y: f64, content: &str, size: f64) {
    let multiline = content.contains(['\r', '\n']);
    if multiline {
        out.push_str(r#" xml:space="preserve""#);
    }
    out.push('>');
    if !multiline {
        append_xml_text(out, content);
        return;
    }
    let mut remaining = content;
    let mut line = 0;
    loop {
        let end = remaining.find(['\r', '\n']).unwrap_or(remaining.len());
        let baseline = y + line as f64 * size * semio_framework_2d::text::DRAWING_TEXT_LINE_HEIGHT;
        let _ = write!(out, r#"<tspan x="{x}" y="{baseline}">"#);
        append_xml_text(out, &remaining[..end]);
        out.push_str("</tspan>");
        if end == remaining.len() {
            break;
        }
        let width = if remaining[end..].starts_with("\r\n") { 2 } else { 1 };
        append_xml_text(out, &remaining[end..end + width]);
        remaining = &remaining[end + width..];
        line += 1;
    }
}

pub(super) fn serialize_svg(scene: &DrawingScene) -> String {
    let mut body = String::new();
    for (index, node) in scene.nodes.iter().enumerate() {
        let segments = DrawingStore::node_to_segments(&node.node);
        let text = matches!(node.node, DrawingNode::Text { .. });
        if segments.is_empty() && !text {
            continue;
        }
        let mut defs = String::new();
        let fill = node.fill.as_ref().map_or_else(|| if text { "black".into() } else { "none".into() }, |fill| svg_paint(&mut defs, fill, index));
        let clip = node.clip.as_ref().map(|clip| {
            let _ = write!(defs, r#"<clipPath id="clip{index}"><path d="{}"/></clipPath>"#, segments_to_svg_d(clip));
            format!(r#" clip-path="url(#clip{index})""#)
        });
        if !defs.is_empty() {
            let _ = write!(body, "<defs>{defs}</defs>");
        }
        let [a, b, c, d, e, f] = node.transform.0;
        let mut attributes = String::new();
        svg_stroke(&mut attributes, node);
        if evenodd(node) && !matches!(node.node, DrawingNode::Text { .. }) {
            attributes.push_str(r#" fill-rule="evenodd""#);
        }
        if node.opacity != 1.0 {
            let _ = write!(attributes, r#" opacity="{}""#, node.opacity);
        }
        attributes.push_str(clip.as_deref().unwrap_or(""));
        if let DrawingNode::Text { x, y, content, size, family } = &node.node {
            let _ = write!(body, r#"<text x="{x}" y="{y}" font-size="{size}" font-family="{}" transform="matrix({a} {b} {c} {d} {e} {f})" fill="{fill}"{attributes}"#, family.as_str());
            svg_text(&mut body, *x, *y, content, *size);
            body.push_str("</text>");
        } else {
            let _ = write!(body, r#"<path d="{}""#, segments_to_svg_d(&segments));
            if node.transform != Affine2D::identity() {
                let _ = write!(body, r#" transform="matrix({a} {b} {c} {d} {e} {f})""#);
            }
            let _ = write!(body, r#" fill="{fill}"{attributes}/>"#);
        }
    }
    let [x, y, ..] = scene_bounds(&scene.nodes);
    let (width, height) = (scene.width - x, scene.height - y);
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="{x} {y} {width} {height}">{body}</svg>"#)
}
// #endregion 🔖️Svg

// #region 🔖️Pdf
/// 🗂️ The indirect objects and named page resources of one PDF document.
#[derive(Default)]
struct PdfDocument {
    states: String,
    shadings: String,
    forms: Vec<String>,
}

/// 🌈️ One gradient as PDF shading geometry plus stops that span `0..=1`.
struct PdfGradient {
    kind: u8,
    coordinates: String,
    stops: Vec<(f64, [f64; 4])>,
}

enum PdfPaint {
    None,
    Solid([f64; 4]),
    Gradient(PdfGradient),
}

/// 🎨️ Resolves a fill the way SVG paints it: no stops paint nothing, a degenerate gradient paints its last stop.
fn pdf_paint(fill: Option<&FillStyle>, text: bool) -> PdfPaint {
    let (kind, coordinates, degenerate, stops) = match fill {
        None => return if text { PdfPaint::Solid([0.0, 0.0, 0.0, 1.0]) } else { PdfPaint::None },
        Some(FillStyle::Solid { color }) => return PdfPaint::Solid(*color),
        Some(FillStyle::LinearGradient { x1, y1, x2, y2, stops }) => (2, format!("{x1} {y1} {x2} {y2}"), x1 == x2 && y1 == y2, stops),
        Some(FillStyle::RadialGradient { cx, cy, r, stops }) => (3, format!("{cx} {cy} 0 {cx} {cy} {r}"), *r <= 0.0, stops),
    };
    let Some(last) = stops.last() else { return PdfPaint::None };
    if degenerate || stops.len() == 1 {
        return PdfPaint::Solid(last.color);
    }
    let mut offset = 0.0_f64;
    let mut spanned: Vec<(f64, [f64; 4])> = stops.iter().map(|stop| {
        offset = offset.max(stop.offset.clamp(0.0, 1.0));
        (offset, stop.color)
    }).collect();
    if spanned[0].0 > 0.0 {
        spanned.insert(0, (0.0, spanned[0].1));
    }
    if offset < 1.0 {
        spanned.push((1.0, last.color));
    }
    PdfPaint::Gradient(PdfGradient { kind, coordinates, stops: spanned })
}

fn unit(value: f64) -> f64 {
    value.clamp(0.0, 1.0)
}

fn components(color: [f64; 4], channels: std::ops::Range<usize>) -> String {
    color[channels].iter().map(|value| unit(*value).to_string()).collect::<Vec<_>>().join(" ")
}

/// 🧮️ The shading dictionary of a gradient over its colour channels or its alpha channel.
fn pdf_shading(gradient: &PdfGradient, space: &str, channels: std::ops::Range<usize>) -> String {
    let (mut functions, mut bounds) = (Vec::new(), Vec::new());
    for pair in gradient.stops.windows(2).filter(|pair| pair[1].0 > pair[0].0) {
        if !functions.is_empty() {
            bounds.push(pair[0].0.to_string());
        }
        functions.push(format!("<< /FunctionType 2 /Domain [0 1] /C0 [{}] /C1 [{}] /N 1 >>", components(pair[0].1, channels.clone()), components(pair[1].1, channels.clone())));
    }
    let encode = vec!["0 1"; functions.len()].join(" ");
    format!(
        "<< /ShadingType {} /ColorSpace /{space} /Coords [{}] /Function << /FunctionType 3 /Domain [0 1] /Functions [{}] /Bounds [{}] /Encode [{encode}] >> /Extend [true true] >>",
        gradient.kind, gradient.coordinates, functions.join(" "), bounds.join(" ")
    )
}

fn pdf_path(out: &mut String, segments: &[PathSegment]) {
    for segment in cubic_segments(segments) {
        let _ = match segment {
            PathSegment::Move { to } => writeln!(out, "{} {} m", to[0], to[1]),
            PathSegment::Line { to } => writeln!(out, "{} {} l", to[0], to[1]),
            PathSegment::Cubic { ctrl1, ctrl2, to } => writeln!(out, "{} {} {} {} {} {} c", ctrl1[0], ctrl1[1], ctrl2[0], ctrl2[1], to[0], to[1]),
            _ => writeln!(out, "h"),
        };
    }
}

/// 🔤️ The WinAnsi code of a character; characters outside the standard font's encoding print as `?`.
fn win_ansi(character: char) -> u8 {
    const HIGH: [(char, u8); 27] = [('€', 0x80), ('‚', 0x82), ('ƒ', 0x83), ('„', 0x84), ('…', 0x85), ('†', 0x86), ('‡', 0x87), ('ˆ', 0x88), ('‰', 0x89), ('Š', 0x8a), ('‹', 0x8b), ('Œ', 0x8c), ('Ž', 0x8e), ('‘', 0x91), ('’', 0x92), ('“', 0x93), ('”', 0x94), ('•', 0x95), ('–', 0x96), ('—', 0x97), ('˜', 0x98), ('™', 0x99), ('š', 0x9a), ('›', 0x9b), ('œ', 0x9c), ('ž', 0x9e), ('Ÿ', 0x9f)];
    match character {
        ' '..='~' | '\u{a0}'..='\u{ff}' => character as u8,
        other => HIGH.iter().find(|(candidate, _)| *candidate == other).map_or(b'?', |(_, code)| *code),
    }
}

/// 🖋️ One text object in the given render mode, upright in the y-down scene space.
fn pdf_text(out: &mut String, x: f64, y: f64, content: &str, size: f64, mode: u8) {
    let _ = writeln!(out, "BT\n/F0 {size} Tf\n{mode} Tr");
    for (line, text) in semio_framework_2d::text::drawing_text_lines(content).enumerate() {
        let baseline = y + line as f64 * size * semio_framework_2d::text::DRAWING_TEXT_LINE_HEIGHT;
        let _ = write!(out, "1 0 0 -1 {x} {baseline} Tm\n<");
        for character in text.chars() {
            let _ = write!(out, "{:02x}", win_ansi(character));
        }
        out.push_str("> Tj\n");
    }
    out.push_str("ET\n");
}

fn pdf_stroke_state(out: &mut String, stroke: &StrokeStyle, miter_limit: Option<f64>) {
    let cap = match stroke.cap { LineCap::Butt => 0, LineCap::Round => 1, LineCap::Square => 2 };
    let join = match stroke.join { LineJoin::Miter => 0, LineJoin::Round => 1, LineJoin::Bevel => 2 };
    let _ = writeln!(out, "{} RG\n{} w\n{cap} J\n{join} j\n{} M", components(stroke.color, 0..3), stroke.width, miter_limit.unwrap_or(4.0));
    if let Some(dash) = painted_dash(stroke) {
        let _ = writeln!(out, "[{dash}] 0 d");
    }
}

impl PdfDocument {
    /// 🫥️ Selects constant fill and stroke alpha when either is translucent.
    fn alpha(&mut self, out: &mut String, name: std::fmt::Arguments<'_>, fill: f64, stroke: f64) {
        if fill < 1.0 || stroke < 1.0 {
            let _ = write!(self.states, " /{name} << /ca {fill} /CA {stroke} >>");
            let _ = writeln!(out, "/{name} gs");
        }
    }

    /// 🌫️ Installs a luminosity soft mask that carries the alpha ramp of a gradient.
    fn soft_mask(&mut self, out: &mut String, index: usize, gradient: &PdfGradient, bounds: Bounds) {
        let stream = "/S0 sh";
        let form = format!(
            "<< /Type /XObject /Subtype /Form /BBox [{} {} {} {}] /Group << /S /Transparency /CS /DeviceGray >> /Resources << /Shading << /S0 {} >> >> /Length {} >>\nstream\n{stream}\nendstream",
            bounds[0], bounds[1], bounds[2], bounds[3], pdf_shading(gradient, "DeviceGray", 3..4), stream.len()
        );
        self.forms.push(form);
        let _ = write!(self.states, " /M{index} << /SMask << /Type /Mask /S /Luminosity /G {} 0 R >> >>", 5 + self.forms.len());
        let _ = writeln!(out, "/M{index} gs");
    }

    /// 🧱️ Paints one scene node: placement, clip, fill and stroke.
    fn node(&mut self, out: &mut String, index: usize, node: &SceneNode) {
        let segments = DrawingStore::node_to_segments(&node.node);
        let text = match &node.node {
            DrawingNode::Text { x, y, content, size, .. } => Some((*x, *y, content.as_str(), *size)),
            _ => None,
        };
        if segments.is_empty() && text.is_none() {
            return;
        }
        let stroke = painted_stroke(node);
        let paint = pdf_paint(node.fill.as_ref(), text.is_some());
        if stroke.is_none() && matches!(paint, PdfPaint::None) {
            return;
        }
        out.push_str("q\n");
        if node.transform != Affine2D::identity() {
            let [a, b, c, d, e, f] = node.transform.0;
            let _ = writeln!(out, "{a} {b} {c} {d} {e} {f} cm");
        }
        if let Some(clip) = &node.clip {
            pdf_path(out, clip);
            out.push_str("W n\n");
        }
        let opacity = unit(node.opacity);
        let stroke_alpha = stroke.map_or(1.0, |stroke| opacity * unit(stroke.color[3]));
        match &paint {
            PdfPaint::Gradient(gradient) => {
                let first = gradient.stops[0].1[3];
                out.push_str("q\n");
                if gradient.stops.iter().all(|stop| stop.1[3] == first) {
                    self.alpha(out, format_args!("G{index}"), opacity * unit(first), 1.0);
                } else {
                    let bounds = text.map_or_else(|| {
                        let mut bounds = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
                        include_segments(&mut bounds, &segments, Affine2D::identity());
                        bounds
                    }, |(x, y, content, size)| text_box(x, y, content, size));
                    self.alpha(out, format_args!("G{index}"), opacity, 1.0);
                    self.soft_mask(out, index, gradient, bounds);
                }
                match text {
                    Some((x, y, content, size)) => pdf_text(out, x, y, content, size, 7),
                    None => {
                        pdf_path(out, &segments);
                        out.push_str(if evenodd(node) { "W* n\n" } else { "W n\n" });
                    }
                }
                let _ = write!(self.shadings, " /S{index} {}", pdf_shading(gradient, "DeviceRGB", 0..3));
                let _ = writeln!(out, "/S{index} sh\nQ");
                if let Some(stroke) = stroke {
                    self.alpha(out, format_args!("H{index}"), 1.0, stroke_alpha);
                    pdf_stroke_state(out, stroke, node.miter_limit);
                    match text {
                        Some((x, y, content, size)) => pdf_text(out, x, y, content, size, 1),
                        None => {
                            pdf_path(out, &segments);
                            out.push_str("S\n");
                        }
                    }
                }
            }
            solid => {
                let color = match solid {
                    PdfPaint::Solid(color) => Some(*color),
                    _ => None,
                };
                self.alpha(out, format_args!("G{index}"), color.map_or(1.0, |color| opacity * unit(color[3])), stroke_alpha);
                if let Some(color) = color {
                    let _ = writeln!(out, "{} rg", components(color, 0..3));
                }
                if let Some(stroke) = stroke {
                    pdf_stroke_state(out, stroke, node.miter_limit);
                }
                match text {
                    Some((x, y, content, size)) => pdf_text(out, x, y, content, size, match (color, stroke) { (Some(_), Some(_)) => 2, (None, _) => 1, _ => 0 }),
                    None => {
                        pdf_path(out, &segments);
                        out.push_str(match (color, stroke) { (Some(_), Some(_)) if evenodd(node) => "B*\n", (Some(_), Some(_)) => "B\n", (Some(_), None) if evenodd(node) => "f*\n", (Some(_), None) => "f\n", _ => "S\n" });
                    }
                }
            }
        }
        out.push_str("Q\n");
    }
}

pub(super) fn serialize_pdf(scene: &DrawingScene) -> Vec<u8> {
    let [x, y, ..] = scene_bounds(&scene.nodes);
    let (width, height) = (scene.width - x, scene.height - y);
    let mut document = PdfDocument::default();
    let mut content = format!("1 0 0 -1 {} {} cm\n", 0.0 - x, height + y);
    for (index, node) in scene.nodes.iter().enumerate() {
        document.node(&mut content, index, node);
    }
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] /Contents 4 0 R /Resources << /Font << /F0 5 0 R >> /ExtGState <<{} >> /Shading <<{} >> >> >>",
            document.states, document.shadings
        ),
        format!("<< /Length {} >>\nstream\n{content}\nendstream", content.len()),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_string(),
    ];
    objects.append(&mut document.forms);
    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets = Vec::with_capacity(objects.len());
    for (number, object) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        let _ = write!(pdf, "{} 0 obj\n{object}\nendobj\n", number + 1);
    }
    let xref = pdf.len();
    let size = objects.len() + 1;
    let _ = write!(pdf, "xref\n0 {size}\n0000000000 65535 f \n");
    for offset in offsets {
        let _ = write!(pdf, "{offset:010} 00000 n \n");
    }
    let _ = write!(pdf, "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n");
    pdf.into_bytes()
}
// #endregion 🔖️Pdf
