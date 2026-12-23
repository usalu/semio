//! 🪄️ generation2d → svg — the evaluated drawing written as SVG 1.1 straight from the drawing kernel's scenes, so
//! transforms, gradients, clips, dashes, caps, joins and text survive as the preview paints them.
//!
//! 🔖 `IoFidelity::Lossy`: a page drawing, not the document — there is no svg import. Fonts are referenced by family, not embedded.
//!
//! @see https://www.w3.org/TR/SVG11/painting.html
//! @see https://html.spec.whatwg.org/multipage/canvas.html#drawing-model

use std::fmt::Write;

use crate::export::formats::{DrawingWriter, ExportedFile, WriterStep};
use semio_s_artifact_stdio_semio_drawing::io::refusal::Noticed;
use crate::export::page::{ellipse_outline, Page, PageFill, PageItem, PageShape, PageStroke};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::PathSegment;

pub fn register() {}

/// ✍️ The incremental SVG writer: one turn frames the page, then one turn per item.
#[derive(Default)]
pub struct SvgWriter {
    page: Page,
    written: usize,
    definitions: usize,
    body: String,
}

impl DrawingWriter for SvgWriter {
    fn push_scene(&mut self, scene_json: &str) -> Result<(), String> {
        self.page.push_scene(scene_json)
    }

    fn step(&mut self) -> Result<WriterStep, String> {
        if self.body.is_empty() {
            let frame = self.page.frame()?;
            let [width, height] = frame.canvas;
            let [x, y] = frame.translation;
            self.body = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><g transform="matrix(1,0,0,1,{x},{y})">"#);
            return Ok(WriterStep::Progress);
        }
        if let Some(item) = self.page.items.get(self.written) {
            write_item(&mut self.body, &mut self.definitions, item);
            self.written += 1;
            return Ok(WriterStep::Progress);
        }
        self.body.push_str("</g></svg>");
        Ok(WriterStep::Done(Noticed { value: ExportedFile { data: std::mem::take(&mut self.body), encoding: None }, notices: std::mem::take(&mut self.page.notices) }))
    }

    fn held_bytes(&self) -> usize {
        self.body.capacity() + self.page.items.capacity() * size_of::<PageItem>()
    }
}

fn hex([r, g, b, _]: [f64; 4]) -> String {
    let byte = |channel: f64| (channel * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(r), byte(g), byte(b))
}

fn attribute(output: &mut String, name: &str, value: impl std::fmt::Display) {
    write!(output, r#" {name}="{value}""#).expect("formatting into a String is infallible");
}

fn alpha(output: &mut String, name: &str, value: f64) {
    if value < 1.0 {
        attribute(output, name, value);
    }
}

fn path_data(segments: &[PathSegment]) -> String {
    let commands: Vec<String> = segments
        .iter()
        .map(|segment| match *segment {
            PathSegment::MoveTo { to } => format!("M {} {}", to.x, to.y),
            PathSegment::LineTo { to } => format!("L {} {}", to.x, to.y),
            PathSegment::QuadTo { c, to } => format!("Q {} {} {} {}", c.x, c.y, to.x, to.y),
            PathSegment::CubicTo { c1, c2, to } => format!("C {} {} {} {} {} {}", c1.x, c1.y, c2.x, c2.y, to.x, to.y),
            PathSegment::ArcTo { rx, ry, x_rotation, large_arc, sweep, to } => format!("A {rx} {ry} {x_rotation} {} {} {} {}", u8::from(large_arc), u8::from(sweep), to.x, to.y),
            PathSegment::Close => "Z".to_string(),
        })
        .collect();
    commands.join(" ")
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn write_gradient(body: &mut String, tag: &str, id: &str, geometry: &[(&str, f64)], stops: &[(f64, [f64; 4])]) {
    write!(body, r#"<defs><{tag} id="{id}" gradientUnits="userSpaceOnUse""#).expect("formatting into a String is infallible");
    for (name, value) in geometry {
        attribute(body, name, value);
    }
    body.push('>');
    for (offset, color) in stops {
        body.push_str("<stop");
        attribute(body, "offset", offset);
        attribute(body, "stop-color", hex(*color));
        alpha(body, "stop-opacity", color[3]);
        body.push_str("/>");
    }
    write!(body, "</{tag}></defs>").expect("formatting into a String is infallible");
}

fn write_paint(element: &mut String, body: &mut String, definitions: &mut usize, item: &PageItem) {
    if item.evenodd && !matches!(item.shape, PageShape::Text { .. }) {
        attribute(element, "fill-rule", "evenodd");
    }
    match &item.fill {
        None => attribute(element, "fill", "none"),
        Some(PageFill::Solid(color)) => {
            attribute(element, "fill", hex(*color));
            alpha(element, "fill-opacity", color[3] * item.opacity);
        }
        Some(gradient) => {
            *definitions += 1;
            let id = format!("paint-{definitions}");
            match gradient {
                PageFill::Linear { line: [x1, y1, x2, y2], stops } => write_gradient(body, "linearGradient", &id, &[("x1", *x1), ("y1", *y1), ("x2", *x2), ("y2", *y2)], stops),
                PageFill::Radial { circle: [cx, cy, r], stops } => write_gradient(body, "radialGradient", &id, &[("cx", *cx), ("cy", *cy), ("r", *r)], stops),
                PageFill::Solid(_) => {}
            }
            attribute(element, "fill", format_args!("url(#{id})"));
            alpha(element, "fill-opacity", item.opacity);
        }
    }
    if let Some(PageStroke { color, width, cap, join, miter_limit, dash }) = &item.stroke {
        attribute(element, "stroke", hex(*color));
        alpha(element, "stroke-opacity", color[3] * item.opacity);
        attribute(element, "stroke-width", width);
        attribute(element, "stroke-linecap", cap);
        attribute(element, "stroke-linejoin", join);
        if *join == "miter" {
            attribute(element, "stroke-miterlimit", miter_limit);
        }
        if !dash.is_empty() {
            attribute(element, "stroke-dasharray", dash.iter().map(f64::to_string).collect::<Vec<_>>().join(","));
        }
    }
}

fn write_item(body: &mut String, definitions: &mut usize, item: &PageItem) {
    let mut element = String::new();
    if item.transform != [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] {
        let [a, b, c, d, e, f] = item.transform;
        attribute(&mut element, "transform", format_args!("matrix({a},{b},{c},{d},{e},{f})"));
    }
    if let Some(clip) = &item.clip {
        *definitions += 1;
        let id = format!("clip-{definitions}");
        write!(body, r#"<defs><clipPath id="{id}" clipPathUnits="userSpaceOnUse"><path d="{}"/></clipPath></defs>"#, path_data(clip)).expect("formatting into a String is infallible");
        attribute(&mut element, "clip-path", format_args!("url(#{id})"));
    }
    let outline = |mut element: String, segments: &[PathSegment], body: &mut String, definitions: &mut usize| {
        attribute(&mut element, "d", path_data(segments));
        write_paint(&mut element, body, definitions, item);
        write!(body, "<path{element}/>").expect("formatting into a String is infallible");
    };
    match &item.shape {
        PageShape::Path(segments) => outline(element, segments, body, definitions),
        PageShape::Ellipse { center, radii } => outline(element, &ellipse_outline(*center, *radii), body, definitions),
        PageShape::Text { x, y, content, size, family } => {
            attribute(&mut element, "x", x);
            attribute(&mut element, "y", y);
            let quoted = if family.contains(' ') { format!("'{family}'") } else { family.to_string() };
            attribute(&mut element, "font-family", format_args!("{quoted}, sans-serif"));
            attribute(&mut element, "font-size", size);
            write_paint(&mut element, body, definitions, item);
            let lines: Vec<&str> = semio_framework_2d::text::drawing_text_lines(content).collect();
            let content = if lines.len() < 2 {
                escaped(content)
            } else {
                let line = |(index, text): (usize, &&str)| (!text.is_empty()).then(|| format!(r#"<tspan x="{x}" y="{}">{}</tspan>"#, y + index as f64 * size * semio_framework_2d::text::DRAWING_TEXT_LINE_HEIGHT, escaped(text)));
                lines.iter().enumerate().filter_map(line).collect()
            };
            write!(body, r#"<text{element} xml:space="preserve">{content}</text>"#).expect("formatting into a String is infallible");
        }
    }
}

/// 🖨️ The whole file of the given kernel scenes.
pub fn svg_of_scenes(scenes_json: &[String]) -> Result<String, String> {
    Ok(noticed_svg_of_scenes(scenes_json)?.value)
}

/// 🩹️ [`svg_of_scenes`] with what had to be adjusted.
pub fn noticed_svg_of_scenes(scenes_json: &[String]) -> Result<Noticed<String>, String> {
    let mut writer = SvgWriter::default();
    for scene in scenes_json {
        writer.push_scene(scene)?;
    }
    loop {
        if let WriterStep::Done(file) = writer.step()? {
            return Ok(file.map(|file| file.data));
        }
    }
}

pub fn serialize_bytes(snapshot: &Generation2dSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(serialize_noticed(snapshot)?.value)
}

/// 🩹️ The file and what had to be adjusted to write it.
pub fn serialize_noticed(snapshot: &Generation2dSnapshot) -> Result<Noticed<Vec<u8>>, semio_framework_diagnostic::TextError> {
    crate::generation2d_scenes(snapshot)
        .and_then(|scenes| noticed_svg_of_scenes(&scenes))
        .map(|svg| svg.map(String::into_bytes))
        .map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("generation2d→svg: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))
}
