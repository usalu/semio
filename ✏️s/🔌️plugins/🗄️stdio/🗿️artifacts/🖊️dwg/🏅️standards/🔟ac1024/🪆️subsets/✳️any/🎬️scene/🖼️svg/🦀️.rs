//! 🖼️ Self-contained SVG rendering of a scene's items in pixel space.
//! [SVG paths](https://www.w3.org/TR/SVG11/paths.html)

use std::fmt::Write;

use crate::scene::math::{is_empty, P};
use crate::scene::{DwgScene, DwgSegment, DwgTextAlign, DwgTextRun};

pub const DWG_PREVIEW_CANVAS: (u32, u32) = (800, 600);

/// ⚙️ Canvas size and background of an SVG rendering.
#[derive(Clone, Copy, Debug)]
pub struct DwgSvgOptions {
    pub width: u32,
    pub height: u32,
    pub dark: bool,
}

impl Default for DwgSvgOptions {
    fn default() -> Self {
        Self { width: DWG_PREVIEW_CANVAS.0, height: DWG_PREVIEW_CANVAS.1, dark: false }
    }
}

fn number(out: &mut String, value: f64) {
    let value = if value.is_finite() { (value * 100.0).round() / 100.0 } else { 0.0 };
    let _ = write!(out, "{}", if value == 0.0 { 0.0 } else { value });
}

fn escape(out: &mut String, text: &str) {
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' => out.push(' '),
            other if other.is_control() => {}
            other => out.push(other),
        }
    }
}

fn paint(out: &mut String, attribute: &str, color: [f64; 4]) {
    let [r, g, b] = [color[0], color[1], color[2]].map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8);
    let _ = write!(out, " {attribute}=\"#{r:02x}{g:02x}{b:02x}\"");
    if color[3] < 1.0 {
        let _ = write!(out, " {attribute}-opacity=\"{:.3}\"", color[3].max(0.0));
    }
}

fn run(out: &mut String, run: &DwgTextRun, size: f64) {
    out.push_str("<tspan");
    if !run.font.is_empty() {
        out.push_str(" font-family=\"");
        escape(out, &run.font);
        out.push_str(", sans-serif\"");
    }
    if run.height_factor != 1.0 {
        let _ = write!(out, " font-size=\"{:.2}\"", size * run.height_factor);
    }
    if run.bold {
        out.push_str(" font-weight=\"bold\"");
    }
    if run.italic {
        out.push_str(" font-style=\"italic\"");
    }
    if run.underline || run.overline {
        let _ = write!(out, " text-decoration=\"{}{}\"", if run.underline { "underline " } else { "" }, if run.overline { "overline" } else { "" });
    }
    if let Some(color) = run.color {
        paint(out, "fill", color);
    }
    out.push('>');
    escape(out, &run.text);
    out.push_str("</tspan>");
}

impl DwgScene {
    /// 🖼️ The scene fitted into the canvas with a small margin.
    pub fn svg(&self, options: DwgSvgOptions) -> String {
        let (width, height) = (f64::from(options.width.max(1)), f64::from(options.height.max(1)));
        let bounds = self.bounds().filter(|bounds| !is_empty(*bounds)).unwrap_or([0.0, 0.0, 1.0, 1.0]);
        let span = [(bounds[2] - bounds[0]).max(1e-9), (bounds[3] - bounds[1]).max(1e-9)];
        let scale = (width * 0.96 / span[0]).min(height * 0.96 / span[1]);
        let offset = [(width - span[0] * scale) / 2.0, (height - span[1] * scale) / 2.0];
        let pixel = |p: P| [offset[0] + (p[0] - bounds[0]) * scale, height - offset[1] - (p[1] - bounds[1]) * scale];
        let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{0}\" height=\"{1}\" viewBox=\"0 0 {0} {1}\"><rect width=\"{0}\" height=\"{1}\" fill=\"{2}\"/><g fill=\"none\" stroke-linecap=\"round\" stroke-linejoin=\"round\">", options.width, options.height, if options.dark { "#1e1e1e" } else { "#ffffff" });
        for (index, item) in self.items().iter().enumerate() {
            let color = item.resolved_color(options.dark);
            if let Some(clip) = item.clip.filter(|_| !item.texts.is_empty()) {
                let (a, b) = (pixel([clip[0], clip[3]]), pixel([clip[2], clip[1]]));
                let _ = write!(out, "<clipPath id=\"c{index}\"><rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\"/></clipPath>", a[0], a[1], b[0] - a[0], b[1] - a[1]);
            }
            if !item.segments.is_empty() && (item.stroke || item.fill.is_some()) {
                out.push_str("<path d=\"");
                for segment in &item.segments {
                    let (command, points, count) = match *segment {
                        DwgSegment::Move(to) => ('M', [to; 3], 1),
                        DwgSegment::Line(to) => ('L', [to; 3], 1),
                        DwgSegment::Cubic(a, b, to) => ('C', [a, b, to], 3),
                        DwgSegment::Close => ('Z', [[0.0; 2]; 3], 0),
                    };
                    out.push(command);
                    for (i, point) in points.into_iter().take(count).enumerate() {
                        if i > 0 {
                            out.push(' ');
                        }
                        let at = pixel(point);
                        number(&mut out, at[0]);
                        out.push(' ');
                        number(&mut out, at[1]);
                    }
                }
                out.push('"');
                if let Some(fill) = &item.fill {
                    paint(&mut out, "fill", item.resolved(fill.color, fill.foreground, options.dark));
                    out.push_str(" fill-rule=\"evenodd\"");
                }
                if item.stroke {
                    paint(&mut out, "stroke", color);
                    out.push_str(" stroke-width=\"");
                    number(&mut out, (item.width * 96.0 / 25.4).max(0.6));
                    out.push('"');
                    let dashes: Vec<f64> = item.dashes.iter().map(|dash| dash * scale).collect();
                    if dashes.iter().sum::<f64>() >= 3.0 {
                        out.push_str(" stroke-dasharray=\"");
                        for (i, dash) in dashes.iter().enumerate() {
                            if i > 0 {
                                out.push(' ');
                            }
                            number(&mut out, *dash);
                        }
                        out.push('"');
                    }
                }
                out.push_str("/>");
            }
            for text in &item.texts {
                let at = pixel(text.anchor);
                let size = text.height * scale * 1.4;
                if size < 0.5 {
                    continue;
                }
                if item.clip.is_some() {
                    let _ = write!(out, "<g clip-path=\"url(#c{index})\">");
                }
                let _ = write!(out, "<text transform=\"translate({:.2} {:.2}) rotate({:.3}) skewX({:.3}) scale({:.4} {})\" font-family=\"sans-serif\" font-size=\"{size:.2}\"", at[0], at[1], -text.rotation.to_degrees(), -text.oblique.to_degrees(), text.width_factor, if text.mirrored { -1 } else { 1 });
                paint(&mut out, "fill", color);
                out.push_str(match text.align {
                    DwgTextAlign::Left => " text-anchor=\"start\"",
                    DwgTextAlign::Center => " text-anchor=\"middle\"",
                    DwgTextAlign::Right => " text-anchor=\"end\"",
                });
                if let Some(fit) = text.fit_width {
                    let _ = write!(out, " textLength=\"{:.2}\" lengthAdjust=\"spacingAndGlyphs\"", fit * scale / text.width_factor);
                }
                out.push_str(" stroke=\"none\" xml:space=\"preserve\">");
                text.runs.iter().for_each(|piece| run(&mut out, piece, size));
                out.push_str("</text>");
                if item.clip.is_some() {
                    out.push_str("</g>");
                }
            }
        }
        out.push_str("</g></svg>");
        out
    }
}
