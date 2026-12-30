//! 📤️ PDF page editor export: chosen pages or the whole document as plain text, as SVG drawn from the canvas layers, or as PNG pictures from the page raster, offered as downloads; printing hands the SVG pages to the host.
//! A PNG export is drawn a few canvas layers per step, so it shows progress and can be cancelled.

use super::*;
use semio_framework_io_base64::{base64_standard_encode_controlled, Base64Control};
use semio_plugin::__job::{OriginalTurnFailure, StepContext};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactPageProgress, ArtifactPageProgressPhase};
use semio_plugin::app::ArtifactOutputChunks;
use semio_plugin::ArtifactApp;
use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::{PdfFormXObject, PdfOp, PdfProgram};
use std::sync::Arc;

//#region 📤️Export
pub const EXPORT_FORMATS: [&str; 4] = ["text", "svg", "png", "images"];
/// 📏️ The resolutions a PNG export offers, in pixels per inch; the second is the default.
pub const EXPORT_RESOLUTIONS: [u32; 3] = [72, 150, 300];
/// 📏️ Resolves the offered PNG quality exactly, using the default only for an absent request.
pub fn png_resolution(requested: Option<f64>) -> Result<u32, Fault> {
    let Some(value) = requested else { return Ok(EXPORT_RESOLUTIONS[1]) };
    EXPORT_RESOLUTIONS.into_iter().find(|&resolution| f64::from(resolution) == value)
        .ok_or_else(|| fault(format!("a picture has {EXPORT_RESOLUTIONS:?} pixels per inch, not {value}")))
}

/// 🧱️ The most pixels one exported picture may have.
const PNG_PIXEL_LIMIT: usize = 40_000_000;
/// 🍰️ Pixels one export step visits before it yields.
const PNG_STEP_PIXELS: usize = 2_000_000;
/// 🧮️ Image cells one PNG turn composites, with 64 texture taps in each.
const PNG_IMAGE_STEP_CELLS: usize = 16_384;
/// 🪄️ Maximum raster colors converted to output bytes in one export turn.
const PNG_COLOR_STEP_PIXELS: usize = 262_144;
/// 🖨️ The host command that prints SVG pages.
pub const PRINT_COMMAND_ID: &str = "os.print-document";

/// 🔁️ Tracks form references along a single export traversal branch.
#[derive(Default)]
struct ExportFormPath<'a>(Vec<&'a str>);

impl<'a> ExportFormPath<'a> {
    fn visit<T>(&mut self, snapshot: &'a PdfSnapshot, name: &str, visit: impl FnOnce(&mut Self, &'a PdfFormXObject) -> T) -> Option<T> {
        if self.0.len() >= 24 || self.0.contains(&name) {
            return None;
        }
        let form = snapshot.form(name)?;
        self.0.push(form.id.as_str());
        let result = visit(self, form);
        self.0.pop();
        Some(result)
    }
}

/// 🔤️ Reads page and form text with the visibility policy of the selected output.
struct PageTexts<'s, 'v> {
    snapshot: &'s PdfSnapshot,
    page: &'s PdfPage,
    visible: Option<&'v Layers>,
}

impl<'s> PageTexts<'s, '_> {
    fn visit<E>(&self, content: &dyn PdfProgram, objects: Vec<PageObject>, metrics: &mut FontMeasurements<'s>, forms: &mut ExportFormPath<'s>, visit: &mut impl FnMut(PageObject) -> Result<(), E>) -> Result<(), E> {
        let hidden = self.visible.map(|layers| layers.hidden_operators(content));
        let visibility = self.visible.zip(hidden.as_ref());
        for object in objects {
            if visibility.is_some_and(|(layers, hidden)| layers.hides(self.snapshot, self.page, &object, hidden)) {
                continue;
            }
            match object.kind {
                ObjectKind::Text => visit(object)?,
                ObjectKind::Form => {
                    forms.visit(self.snapshot, &object.text, |forms, form| {
                        let inner = form_objects(self.snapshot, form, &object, object.ctm, metrics);
                        self.visit(&form.content, inner, metrics, forms, visit)
                    }).transpose()?;
                }
                _ => {}
            }
        }
        Ok(())
    }
}

fn visit_page_texts<'a, E>(snapshot: &'a PdfSnapshot, index: usize, page: &'a PdfPage, metrics: &mut FontMeasurements<'a>, visible: Option<&Layers>, mut visit: impl FnMut(PageObject) -> Result<(), E>) -> Result<(), E> {
    let objects = page_objects(snapshot, index, page, metrics);
    PageTexts { snapshot, page, visible }.visit(&page.content, objects, metrics, &mut ExportFormPath::default(), &mut visit)
}

fn page_texts<'a>(snapshot: &'a PdfSnapshot, index: usize, page: &'a PdfPage, metrics: &mut FontMeasurements<'a>, visible: Option<&Layers>) -> Vec<PageObject> {
    let mut found = Vec::new();
    visit_page_texts(snapshot, index, page, metrics, visible, |object| {
        found.push(object);
        Ok::<(), std::convert::Infallible>(())
    }).unwrap();
    found
}

fn page_text_fragments(objects: &[PageObject]) -> impl Iterator<Item = &str> {
    let mut baseline = None::<f64>;
    let mut ends_in_space = true;
    objects.iter().flat_map(move |object| {
        let at = object.quad[0].1;
        let separator = if baseline.is_some_and(|last| (last - at).abs() > object.font_size.abs() * 0.5) {
            "\n"
        } else if baseline.is_some() && !ends_in_space && !object.text.starts_with(char::is_whitespace) {
            " "
        } else {
            ""
        };
        baseline = Some(at);
        ends_in_space = if object.text.is_empty() { ends_in_space || !separator.is_empty() } else { object.text.ends_with(char::is_whitespace) };
        [separator, object.text.as_str()]
    }).chain(std::iter::once("\n"))
}

/// 📝️ The plain text of `pages`, a new line wherever the baseline moves and a form feed between pages.
pub fn export_text(snapshot: &PdfSnapshot, pages: std::ops::Range<usize>) -> String {
    let mut metrics = FontMeasurements::new(snapshot);
    let mut out = String::new();
    for (index, page) in pages.filter_map(|index| snapshot.pages.get(index).map(|page| (index, page))) {
        if !out.is_empty() { out.push('\u{c}'); }
        let objects = page_texts(snapshot, index, page, &mut metrics, None);
        out.extend(page_text_fragments(&objects));
    }
    out
}

#[derive(Default)]
struct SvgBuffer {
    output: String,
    maximum: usize,
    failure: Option<Fault>,
}

impl std::fmt::Write for SvgBuffer {
    fn write_str(&mut self, value: &str) -> std::fmt::Result {
        let required = self.output.len().checked_add(value.len()).filter(|&size| size <= self.maximum);
        let Some(required) = required else {
            self.failure = Some(refuse(PdfFault::SvgExportLimit, "the SVG export exceeds the download size limit"));
            return Err(std::fmt::Error);
        };
        if required > self.output.capacity() {
            let target = self.output.capacity().saturating_mul(2).max(64).max(required).min(self.maximum);
            if self.output.try_reserve_exact(target - self.output.len()).is_err() {
                self.failure = Some(fault("there is not enough memory to collect the SVG output"));
                return Err(std::fmt::Error);
            }
        }
        self.output.push_str(value);
        Ok(())
    }
}

fn svg_stroke_dash(dash: &[Value], offset: &Value, maximum: usize) -> Result<String, Fault> {
    use std::fmt::Write;

    let mut output = SvgBuffer { maximum, ..Default::default() };
    let result = (|| -> std::fmt::Result {
        output.write_str(" stroke-dasharray=\"")?;
        for (index, value) in dash.iter().enumerate() {
            if index != 0 { output.write_char(' ')?; }
            write!(&mut output, "{}", number(value))?;
        }
        write!(&mut output, "\" stroke-dashoffset=\"{}\"", number(offset))
    })();
    result.map_err(|_| output.failure.take().unwrap_or_else(|| fault("the SVG stroke could not be collected")))?;
    Ok(output.output)
}

/// 🫥️ The visible words of page index as selectable SVG text, admitted before their encoded bytes are appended.
fn text_overlay(snapshot: &PdfSnapshot, index: usize, viewport: PageViewport, maximum: usize) -> Result<String, Fault> {
    use std::fmt::Write;

    let Some(page) = snapshot.pages.get(index) else { return Ok(String::new()) };
    let mut metrics = FontMeasurements::new(snapshot);
    let visible = Layers::new(snapshot, "");
    let mut out = SvgBuffer { maximum, ..Default::default() };
    visit_page_texts(snapshot, index, page, &mut metrics, Some(&visible), |object| {
        if object.text.trim().is_empty() { return Ok(()); }
        let [origin, along, _, above] = object.quad.map(|(x, y)| viewport.point(x, y));
        let (width, height) = ((along.0 - origin.0).hypot(along.1 - origin.1), (above.0 - origin.0).hypot(above.1 - origin.1));
        let angle = (along.1 - origin.1).atan2(along.0 - origin.0).to_degrees();
        write!(&mut out, "<text transform=\"translate({} {}) rotate({angle})\" font-size=\"{height}\" textLength=\"{width}\" lengthAdjust=\"spacingAndGlyphs\" fill-opacity=\"0\" xml:space=\"preserve\">{}</text>", origin.0, origin.1, escaped(&object.text))
            .map_err(|_| out.failure.take().unwrap_or_else(|| fault("the SVG text could not be collected")))
    })?;
    Ok(out.output)
}

struct EscapedSvgText<'a>(&'a str);

impl std::fmt::Display for EscapedSvgText<'_> {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut start = 0;
        for (at, character) in self.0.char_indices() {
            let entity = match character {
                '&' => "&amp;",
                '<' => "&lt;",
                '>' => "&gt;",
                '"' => "&quot;",
                '\u{fffe}' | '\u{ffff}' => "",
                character if character.is_control() => "",
                _ => continue,
            };
            out.write_str(&self.0[start..at])?;
            out.write_str(entity)?;
            start = at + character.len_utf8();
        }
        out.write_str(&self.0[start..])
    }
}

fn escaped(text: &str) -> EscapedSvgText<'_> {
    EscapedSvgText(text)
}

fn number(value: &Value) -> f64 {
    value.as_f64().filter(|number| number.is_finite()).unwrap_or(0.0)
}

struct SvgColor<'a>(&'a Value);

impl std::fmt::Display for SvgColor<'_> {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let channel = |index: usize| (number(&self.0[index]).clamp(0.0, 1.0) * 255.0).round() as u8;
        write!(out, "#{:02x}{:02x}{:02x}", channel(0), channel(1), channel(2))
    }
}

fn rgb(color: &Value) -> (SvgColor<'_>, f64) {
    (SvgColor(color), color[3].as_f64().unwrap_or(1.0))
}

struct SvgPoint<'a>(&'a Value);

impl std::fmt::Display for SvgPoint<'_> {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "{} {}", number(&self.0[0]), number(&self.0[1]))
    }
}

fn path_data(segments: &Value, maximum: usize) -> Result<String, Fault> {
    use std::fmt::Write;

    let mut data = SvgBuffer { maximum, ..Default::default() };
    for segment in segments.as_array().into_iter().flatten() {
        let to = SvgPoint(&segment["to"]);
        let (first, second) = (&segment["ctrl1"], &segment["ctrl2"]);
        let wrote = match segment["kind"].as_str().unwrap_or_default() {
            "move" => write!(&mut data, "M{to}"),
            "close" => data.write_char('Z'),
            _ if first.is_array() && second.is_array() => write!(&mut data, "C{} {} {to}", SvgPoint(first), SvgPoint(second)),
            _ if first.is_array() => write!(&mut data, "Q{} {to}", SvgPoint(first)),
            _ => write!(&mut data, "L{to}"),
        };
        if wrote.is_err() { return Err(data.failure.unwrap_or_else(|| fault("the SVG path could not be collected"))); }
    }
    Ok(data.output)
}

/// 🔗️ Wraps a painted layer in its nested clips, copying the body once regardless of clip depth.
fn clip_svg_layers(drawn: String, clips: Vec<String>, definitions: &mut String, next: &mut usize) -> Result<String, Fault> {
    use std::fmt::Write;

    if clips.is_empty() { return Ok(drawn); }
    let too_large = || fault("the SVG clip output is too large");
    let end = next.checked_add(clips.len()).ok_or_else(too_large)?;
    let digits = (end.ilog10() + 1) as usize;
    let group_bytes = "<g clip-path=\"url(#c)\"></g>".len() + digits;
    let size = clips.len().checked_mul(group_bytes).and_then(|bytes| bytes.checked_add(drawn.len())).ok_or_else(too_large)?;
    let definitions_bytes = clips.iter().try_fold(0usize, |total, clip| {
        total.checked_add("<clipPath id=\"c\"></clipPath>".len() + digits)?.checked_add(clip.len())
    }).ok_or_else(too_large)?;
    let mut wrapped = String::new();
    wrapped.try_reserve_exact(size).map_err(|_| fault("there is not enough memory to assemble the SVG clips"))?;
    definitions.try_reserve(definitions_bytes).map_err(|_| fault("there is not enough memory for the SVG clip definitions"))?;

    let ids = *next + 1..=end;
    for (id, clip) in ids.clone().zip(&clips) {
        write!(definitions, "<clipPath id=\"c{id}\">{clip}</clipPath>").expect("admitted SVG clip definition");
    }
    for id in ids.rev() {
        write!(wrapped, "<g clip-path=\"url(#c{id})\">").expect("admitted SVG clip group");
    }
    wrapped.push_str(&drawn);
    for _ in clips { wrapped.push_str("</g>"); }
    *next = end;
    Ok(wrapped)
}

fn svg_clip(maximum: usize, write_clip: impl FnOnce(&mut SvgBuffer) -> std::fmt::Result) -> Result<String, Fault> {
    let mut output = SvgBuffer { maximum, ..Default::default() };
    write_clip(&mut output).map_err(|_| output.failure.take().unwrap_or_else(|| fault("the SVG clip could not be collected")))?;
    Ok(output.output)
}

fn svg_clips(layer: &Value, drawn: String, definitions: &mut String, definitions_start: usize, next: &mut usize, maximum: usize) -> Result<String, Fault> {
    use std::fmt::Write;

    let used = definitions.len().checked_sub(definitions_start).and_then(|bytes| bytes.checked_add(drawn.len()));
    let mut remaining = used.and_then(|used| maximum.checked_sub(used))
        .ok_or_else(|| refuse(PdfFault::SvgExportLimit, "the SVG export exceeds the download size limit"))?;
    let mut clips = Vec::new();
    if let Some(rect) = layer["clipRect"].as_array() {
        if rect.len() < 4 { return Err(fault("the SVG clip rectangle is incomplete")); }
        let clip = svg_clip(remaining, |out| write!(out, "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/>", number(&rect[0]), number(&rect[1]), number(&rect[2]), number(&rect[3])))?;
        remaining -= clip.len();
        clips.push(clip);
    }
    for polygon in layer["clipPolygons"].as_array().into_iter().flatten() {
        let clip = svg_clip(remaining, |out| {
            out.write_str("<polygon points=\"")?;
            for (index, point) in polygon.as_array().into_iter().flatten().enumerate() {
                if index > 0 { out.write_char(' ')?; }
                write!(out, "{},{}", number(&point[0]), number(&point[1]))?;
            }
            out.write_str("\"/>")
        })?;
        remaining -= clip.len();
        clips.push(clip);
    }
    for path in layer["clipPaths"].as_array().into_iter().flatten() {
        let rule = if path["fillRule"] == "evenodd" { "evenodd" } else { "nonzero" };
        let data = path_data(&path["segments"], remaining)?;
        let clip = svg_clip(remaining, |out| write!(out, "<path d=\"{data}\" clip-rule=\"{rule}\"/>"))?;
        remaining -= clip.len();
        clips.push(clip);
    }
    clip_svg_layers(drawn, clips, definitions, next)
}

fn svg_gradient(fill: &Value, stops: &[Value], id: usize, maximum: usize) -> Result<String, Fault> {
    use std::fmt::Write;

    let mut output = SvgBuffer { maximum, ..Default::default() };
    let result = (|| -> std::fmt::Result {
        write!(&mut output, "<linearGradient id=\"g{id}\" gradientUnits=\"userSpaceOnUse\" x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\">", number(&fill["x1"]), number(&fill["y1"]), number(&fill["x2"]), number(&fill["y2"]))?;
        for stop in stops {
            let (color, alpha) = rgb(&stop["color"]);
            write!(&mut output, "<stop offset=\"{}\" stop-color=\"{}\" stop-opacity=\"{alpha}\"/>", number(&stop["offset"]), color)?;
        }
        output.write_str("</linearGradient>")
    })();
    result.map_err(|_| output.failure.take().unwrap_or_else(|| fault("the SVG gradient could not be collected")))?;
    Ok(output.output)
}

struct SvgGlyphPoint([f64; 2]);

impl std::fmt::Display for SvgGlyphPoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let finite = |value: f64| if value.is_finite() { value } else { 0.0 };
        write!(out, "{} {}", finite(self.0[0]), finite(self.0[1]))
    }
}

fn svg_glyph_path(layer: &Value, maximum: usize) -> Result<String, Fault> {
    use std::fmt::Write;
    use TrueTypeOutlineSegment::*;

    let mut data = SvgBuffer { maximum, ..Default::default() };
    let result = visit_glyph_segments(layer, |segment| match segment {
        MoveTo(to) => write!(&mut data, "M{}", SvgGlyphPoint(to)),
        LineTo(to) => write!(&mut data, "L{}", SvgGlyphPoint(to)),
        QuadraticTo { control, to } => write!(&mut data, "Q{} {}", SvgGlyphPoint(control), SvgGlyphPoint(to)),
        CubicTo { first, second, to } => write!(&mut data, "C{} {} {}", SvgGlyphPoint(first), SvgGlyphPoint(second), SvgGlyphPoint(to)),
        Close => data.write_char('Z'),
    });
    result.map_err(|_| data.failure.take().unwrap_or_else(|| fault("the SVG path could not be collected")))?;
    Ok(data.output)
}

/// 🎭️ The CSS name of a canvas blend mode.
fn svg_blend_mode(mode: &str) -> Option<&'static str> {
    Some(match mode {
        "multiply" => "multiply",
        "screen" => "screen",
        "overlay" => "overlay",
        "darken" => "darken",
        "lighten" => "lighten",
        "colorDodge" => "color-dodge",
        "colorBurn" => "color-burn",
        "hardLight" => "hard-light",
        "softLight" => "soft-light",
        "difference" => "difference",
        "exclusion" => "exclusion",
        "hue" => "hue",
        "saturation" => "saturation",
        "color" => "color",
        "luminosity" => "luminosity",
        _ => return None,
    })
}

/// 🖌️ One canvas layer as SVG, its gradient and clips declared in `definitions`.
fn svg_layer(layer: &Value, definitions: &mut String, next: &mut usize, maximum: usize) -> Result<String, Fault> {
    use std::fmt::Write;

    let definitions_start = definitions.len();

    let mut paint = String::new();
    let fill = &layer["fill"];
    if let Some(stops) = fill["stops"].as_array() {
        let id = next.checked_add(1).ok_or_else(|| fault("the SVG gradient ID is too large"))?;
        let gradient = svg_gradient(fill, stops, id, maximum)?;
        definitions.try_reserve(gradient.len()).map_err(|_| fault("there is not enough memory to collect the SVG output"))?;
        definitions.push_str(&gradient);
        *next = id;
        paint.push_str(&format!(" fill=\"url(#g{next})\""));
    } else if fill["color"].is_array() {
        let (color, alpha) = rgb(&fill["color"]);
        paint.push_str(&format!(" fill=\"{color}\" fill-opacity=\"{alpha}\""));
    } else {
        paint.push_str(" fill=\"none\"");
    }
    let stroke = &layer["stroke"];
    if stroke["color"].is_array() {
        let (color, alpha) = rgb(&stroke["color"]);
        paint.push_str(&format!(" stroke=\"{color}\" stroke-opacity=\"{alpha}\" stroke-width=\"{}\"", stroke["width"].as_f64().unwrap_or(1.0)));
        for (key, attribute) in [("cap", "stroke-linecap"), ("join", "stroke-linejoin")] {
            if let Some(value) = stroke[key].as_str() { paint.push_str(&format!(" {attribute}=\"{value}\"")); }
        }
        if let Some(limit) = stroke["miterLimit"].as_f64() { paint.push_str(&format!(" stroke-miterlimit=\"{limit}\"")); }
        if let Some(dash) = stroke["dash"].as_array().filter(|dash| !dash.is_empty()) {
            paint.push_str(&svg_stroke_dash(dash, &stroke["dashOffset"], maximum)?);
        }
    }
    let matrix = layer["transform"].as_array().filter(|matrix| matrix.len() == 6).map(|matrix| matrix.iter().map(number).collect::<Vec<_>>());
    let transform = matrix.as_ref().map(|matrix| format!(" transform=\"matrix({})\"", matrix.iter().map(f64::to_string).collect::<Vec<_>>().join(" "))).unwrap_or_default();
    let mut opacity = layer["opacity"].as_f64().map(|opacity| format!(" opacity=\"{opacity}\"")).unwrap_or_default();
    if let Some(mode) = layer["blendMode"].as_str().filter(|mode| *mode != "normal").and_then(svg_blend_mode) { opacity.push_str(&format!(" style=\"mix-blend-mode:{mode}\"")); }
    let drawn = if layer["segments"].is_array() {
        let rule = if layer["fillRule"] == "nonzero" { "nonzero" } else { "evenodd" };
        format!("<path d=\"{}\" fill-rule=\"{rule}\"{paint}{transform}{opacity}/>", path_data(&layer["segments"], maximum)?)
    } else if layer["text"].is_object() {
        format!("<path d=\"{}\" fill-rule=\"nonzero\"{paint}{transform}{opacity}/>", svg_glyph_path(layer, maximum)?)
    } else if let Some(source) = layer["image"]["src"].as_str() {
        let mut image = SvgBuffer { maximum, ..Default::default() };
        write!(&mut image, "<image href=\"{}\" x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"none\"{transform}{opacity}/>",
            escaped(source), number(&layer["width"]), number(&layer["height"]))
            .map_err(|_| image.failure.take().unwrap_or_else(|| fault("the SVG image could not be collected")))?;
        image.output
    } else {
        return Ok(String::new());
    };
    svg_clips(layer, drawn, definitions, definitions_start, next, maximum)
}

/// 🖼️ `pages` as one SVG, drawn from the same layers as the canvas and stacked as the canvas stacks them.
pub fn export_svg(snapshot: &PdfSnapshot, pages: std::ops::Range<usize>, _locale: Locale) -> Result<String, Fault> {
    let sheet = PageSheet::arranged(snapshot, PageLayout::COLUMN);
    export_svg_on_sheet(snapshot, &sheet, pages)
}

fn export_svg_on_sheet(snapshot: &PdfSnapshot, sheet: &PageSheet, pages: std::ops::Range<usize>) -> Result<String, Fault> {
    let mut document = SvgDocument::new(sheet, pages.clone())?;
    for page in pages { document.draw(snapshot, sheet, page)?; }
    document.finish()
}

struct SvgDocument {
    header: String,
    remaining: usize,
    definitions: String,
    paper: String,
    graphics: String,
    text: String,
    next_clip: usize,
}

impl SvgDocument {
    fn new(sheet: &PageSheet, pages: std::ops::Range<usize>) -> Result<Self, Fault> {
        let shown = sheet.viewports().get(pages).filter(|shown| !shown.is_empty()).ok_or_else(|| fault("there is no page to export"))?;
        let [_, top, ..] = shown[0].clip_rect();
        let [_, last_top, _, last_height] = shown[shown.len() - 1].clip_rect();
        let width = shown.iter().map(|viewport| viewport.clip_rect()[2]).fold(0.0, f64::max);
        let height = last_top + last_height - top;
        let header = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}pt\" height=\"{height}pt\" viewBox=\"0 {top} {width} {height}\"><defs>");
        let remaining = ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES.checked_sub(header.len() + "</defs></svg>".len())
            .ok_or_else(|| refuse(PdfFault::SvgExportLimit, "the SVG export exceeds the download size limit"))?;
        Ok(Self {
            header,
            remaining,
            definitions: String::new(),
            paper: String::new(),
            graphics: String::new(),
            text: String::new(),
            next_clip: 0,
        })
    }

    fn draw(&mut self, snapshot: &PdfSnapshot, sheet: &PageSheet, page: usize) -> Result<(), Fault> {
        let (viewport, painted) = painted_pages(snapshot, sheet, &[page], "").into_iter().next().ok_or_else(|| fault("there is no page to export"))?;
        let paper = page_paper_layer(format!("p{page}:paper"), viewport.clip_rect());
        let mut definitions = String::new();
        let painted_paper = svg_layer(&paper, &mut definitions, &mut self.next_clip, self.remaining)?;
        Self::append_fragments(&mut self.remaining, [(&mut self.definitions, &definitions), (&mut self.paper, &painted_paper)])?;
        let prefix = format!("p{page}:");
        for layer in painted.objects.iter().flat_map(|object| &object.layers) {
            let Some(name) = layer["id"].as_str().and_then(|id| id.strip_prefix(&prefix)) else { continue };
            if !matches!(name, "preserved" | "truncated") {
                definitions.clear();
                let graphics = svg_layer(layer, &mut definitions, &mut self.next_clip, self.remaining)?;
                Self::append_fragments(&mut self.remaining, [(&mut self.definitions, &definitions), (&mut self.graphics, &graphics)])?;
            }
        }
        let text = text_overlay(snapshot, page, viewport, self.remaining)?;
        Self::append_fragments(&mut self.remaining, [(&mut self.text, &text)])
    }

    fn append_fragments<const N: usize>(remaining: &mut usize, mut fragments: [(&mut String, &str); N]) -> Result<(), Fault> {
        let left = fragments.iter().try_fold(*remaining, |left, (_, fragment)| left.checked_sub(fragment.len()))
            .ok_or_else(|| refuse(PdfFault::SvgExportLimit, "the SVG export exceeds the download size limit"))?;
        for (output, fragment) in &mut fragments {
            output.try_reserve(fragment.len()).map_err(|_| fault("there is not enough memory to collect the SVG output"))?;
        }
        for (output, fragment) in fragments { output.push_str(fragment); }
        *remaining = left;
        Ok(())
    }

    fn finish(self) -> Result<String, Fault> {
        let mut svg = self.header;
        let parts = [self.definitions.as_str(), "</defs>", &self.paper, &self.graphics, &self.text, "</svg>"];
        let tail = ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES - self.remaining - svg.len();
        svg.try_reserve_exact(tail).map_err(|_| fault("there is not enough memory to assemble the SVG output"))?;
        for part in parts { svg.push_str(part); }
        Ok(svg)
    }
}

struct SvgExport {
    sheet: PageSheet,
    pages: std::vec::IntoIter<usize>,
    total: usize,
    stacked: Option<SvgDocument>,
    names: std::collections::BTreeMap<usize, usize>,
}

impl SvgExport {
    fn new(snapshot: &PdfSnapshot, selection: &[usize]) -> Result<Self, Fault> {
        if snapshot.pages.is_empty() || selection.iter().any(|&page| page >= snapshot.pages.len()) {
            return Err(fault("there is no page to export"));
        }
        let sheet = PageSheet::arranged(snapshot, PageLayout::COLUMN);
        let all = 0..snapshot.pages.len();
        let (pages, stacked): (Vec<_>, _) = if selection.is_empty() {
            (all.clone().collect(), Some(SvgDocument::new(&sheet, all)?))
        } else {
            (selection.to_vec(), None)
        };
        let total = pages.len();
        Ok(Self { sheet, pages: pages.into_iter(), total, stacked, names: Default::default() })
    }

    fn progress(&self) -> (usize, usize) { (self.total - self.pages.len(), self.total) }

    fn advance(&mut self, snapshot: &PdfSnapshot) -> Result<(bool, Option<OutputFile>), Fault> {
        let Some(page) = self.pages.next() else { return Ok((true, None)) };
        let done = self.pages.len() == 0;
        let (name, document) = if let Some(stacked) = self.stacked.as_mut() {
            stacked.draw(snapshot, &self.sheet, page)?;
            if !done { return Ok((false, None)); }
            let document = self.stacked.take().ok_or_else(|| fault("the SVG document output is unavailable"))?;
            ("document.svg".into(), document.finish()?)
        } else {
            let occurrence = self.names.entry(page).or_insert(0);
            *occurrence += 1;
            (page_output_name(page, *occurrence, "svg"), export_svg_on_sheet(snapshot, &self.sheet, page..page + 1)?)
        };
        Ok((done, Some(OutputFile { name, mime_type: "image/svg+xml", bytes: document.into_bytes() })))
    }
}

/// 📐️ A checked raster that fits the PNG export pixel budget.
fn png_page_dimensions(viewport: PageViewport, page: usize, resolution: u32) -> Result<PageRasterDimensions, Fault> {
    let frame = viewport.clip_rect();
    let edge = frame[2].max(frame[3]) * f64::from(resolution) / 72.0;
    PageRaster::dimensions(frame, edge)
        .filter(|dimensions| dimensions.pixel_count() <= PNG_PIXEL_LIMIT)
        .ok_or_else(|| fault(format!("page {} is too large for a picture at {resolution} pixels per inch", page_number(page))))
}

enum PendingPageImage {
    Decode(PageImageGeometry),
    Paint(PageImagePaint),
}

/// 🖼️ One page being drawn: its raster and the layers still to lay on it.
struct PageDraft {
    raster: PageRaster,
    objects: Arc<Vec<PaintedObject>>,
    object: usize,
    layer: usize,
    image: Option<PendingPageImage>,
}

impl PageDraft {
    /// 🖌️ Advances through borrowed layers in paint order, including empty objects in the work budget.
    fn draw(&mut self, pixels: usize) -> Result<bool, PageRasterError> {
        let mut visited = 0usize;
        while visited < pixels {
            let Some(object) = self.objects.get(self.object) else { break };
            if let Some(image) = self.image.take() {
                match image {
                    PendingPageImage::Decode(geometry) => {
                        let layer = object.layers.get(self.layer).ok_or(PageRasterError::ImageUnsupported)?;
                        self.image = Some(PendingPageImage::Paint(geometry.with_image(PageRaster::decode_png_layer(layer)?)));
                        return Ok(false);
                    }
                    PendingPageImage::Paint(mut image) => {
                        let (painted, complete) = image.advance(&mut self.raster, PNG_IMAGE_STEP_CELLS.min(pixels - visited));
                        visited += painted;
                        if !complete {
                            self.image = Some(PendingPageImage::Paint(image));
                            return Ok(false);
                        }
                        self.layer += 1;
                        continue;
                    }
                }
            }
            if let Some(layer) = object.layers.get(self.layer) {
                let (painted, image) = self.raster.prepare_export_layer(layer)?;
                if let Some(image) = image {
                    self.image = Some(PendingPageImage::Decode(image));
                    return Ok(false);
                }
                visited = visited.saturating_add(painted.max(1));
                self.layer += 1;
            } else {
                visited += 1;
                self.object += 1;
                self.layer = 0;
            }
        }
        Ok(self.object == self.objects.len())
    }
}

/// 📸️ A PNG export of one retained snapshot, with a shared layout and bounded drawing steps.
pub struct PngExport {
    sheet: PageSheet,
    pages: Vec<usize>,
    resolution: u32,
    next: usize,
    names: std::collections::BTreeMap<usize, usize>,
    draft: Option<PageDraft>,
    color: Option<PageRasterFinish>,
    effects: Vec<semio_plugin::Effect>,
    bundle: Option<OutputBundle>,
    failure: Option<PageRasterError>,
}

impl PngExport {
    /// 🧾️ Refuses an unoffered resolution and a page too large for a picture before anything is drawn.
    pub fn new(snapshot: &PdfSnapshot, pages: Vec<usize>, resolution: Option<u32>) -> Result<Self, Fault> {
        let resolution = png_resolution(resolution.map(f64::from))?;
        let sheet = PageSheet::arranged(snapshot, PageLayout::COLUMN);
        for &page in &pages {
            let viewport = sheet.viewport(page).ok_or_else(|| fault("there is no page to export"))?;
            png_page_dimensions(viewport, page, resolution)?;
        }
        Ok(Self { sheet, pages, resolution, next: 0, names: Default::default(), draft: None, color: None, effects: Vec::new(), bundle: None, failure: None })
    }

    /// 🗜️ Collects the pictures for one paged download instead of one inline download each.
    pub fn bundled(mut self) -> Self {
        self.bundle = Some(OutputBundle::default());
        self
    }

    /// 📦️ The paged download of a [`Self::bundled`] export that is done.
    pub fn take_bundle(&mut self, german: bool) -> Result<Option<semio_plugin::app::ArtifactDownloadOutput>, Fault> {
        if let Some(error) = self.failure { return Err(png_export_raster_fault(error)); }
        if self.next != self.pages.len() { return Err(fault("PNG export is not complete")); }
        match self.bundle.take() {
            Some(bundle) => bundle.download(pages_archive(german)),
            None => Ok(None),
        }
    }

    /// 📊️ Pictures finished and pictures asked for.
    pub fn progress(&self) -> (usize, usize) { (self.next, self.pages.len()) }

    fn fail_raster(&mut self, error: PageRasterError) -> Fault {
        self.failure = Some(error);
        self.draft = None;
        self.color = None;
        self.effects.clear();
        self.bundle = None;
        png_export_raster_fault(error)
    }

    /// 👣️ Draws until about `pixels` pixels were visited or a page is finished; returns the downloads once every page is.
    pub fn advance(&mut self, snapshot: &PdfSnapshot, pixels: usize) -> Result<Option<Vec<semio_plugin::Effect>>, Fault> {
        if let Some(error) = self.failure { return Err(png_export_raster_fault(error)); }
        let Some(&page) = self.pages.get(self.next) else { return Ok(Some(std::mem::take(&mut self.effects))) };
        let raster = if let Some(color) = self.color.as_mut() {
            if !color.is_complete() {
                color.advance(PNG_COLOR_STEP_PIXELS.min(pixels));
                return Ok(None);
            }
            let Some(raster) = self.color.take().and_then(PageRasterFinish::into_image) else {
                return Err(self.fail_raster(PageRasterError::Capacity));
            };
            raster
        } else {
            let Some(draft) = &mut self.draft else {
                let (viewport, painted) = painted_pages(snapshot, &self.sheet, &[page], "").into_iter().next().ok_or_else(|| fault("there is no page to export"))?;
                let dimensions = png_page_dimensions(viewport, page, self.resolution)?;
                let Some(raster) = PageRaster::new(dimensions, None, true) else {
                    return Err(self.fail_raster(PageRasterError::Capacity));
                };
                self.draft = Some(PageDraft { raster, objects: Arc::clone(&painted.objects), object: 0, layer: 0, image: None });
                return Ok(None);
            };
            let done = match draft.draw(pixels) {
                Ok(done) => done,
                Err(error) => return Err(self.fail_raster(error)),
            };
            if !done { return Ok(None); }
            let Some(draft) = self.draft.take() else { return Ok(None) };
            let Some(color) = draft.raster.begin_finish(1.0) else {
                return Err(self.fail_raster(PageRasterError::Capacity));
            };
            self.color = Some(color);
            return Ok(None);
        };
        let picture = semio_framework_pixels::encode_png(&raster).map_err(|error| fault(error.to_string()))?;
        let occurrence = self.names.entry(page).or_insert(0);
        *occurrence += 1;
        let name = page_output_name(page, *occurrence, "png");
        match self.bundle.as_mut() {
            Some(bundle) => bundle.push(OutputFile { name, mime_type: "image/png", bytes: picture })?,
            None => self.effects.push(download(name, "image/png", &picture)?),
        }
        self.next += 1;
        Ok((self.next == self.pages.len()).then(|| std::mem::take(&mut self.effects)))
    }
}

fn png_export_raster_fault(error: PageRasterError) -> Fault {
    match error {
        PageRasterError::Capacity => refuse(PdfFault::PngExportCapacity, "there is not enough memory to rasterize the page"),
        PageRasterError::ImageUnsupported => refuse(PdfFault::PngExportImageUnsupported, "a visible image could not be rasterized"),
        PageRasterError::Complexity => refuse(PdfFault::PngExportComplexity, "a dashed stroke exceeded the raster limit"),
    }
}

fn page_output_name(page: usize, occurrence: usize, format: &str) -> String {
    if occurrence == 1 { format!("page-{}.{format}", page_number(page)) } else { format!("page-{}-{occurrence}.{format}", page_number(page)) }
}

/// 📸️ Page `page` as a PNG at `resolution` pixels per inch.
pub fn export_png(snapshot: &PdfSnapshot, page: usize, resolution: u32) -> Result<Vec<u8>, Fault> {
    let mut export = PngExport::new(snapshot, vec![page], Some(resolution))?;
    let effects = loop {
        if let Some(effects) = export.advance(snapshot, usize::MAX)? { break effects; }
    };
    let Some(semio_plugin::Effect::DownloadMediaExport { data, .. }) = effects.into_iter().next() else { return Err(fault("there is no page to export")) };
    semio_framework_io_base64::base64_standard_decode(&data).map_err(|error| fault(error.to_string()))
}

/// 📄️ What an export command asks for: its format, the chosen pages (none means all) and the resolution.
pub fn export_request(snapshot: &PdfSnapshot, payload: &str) -> Result<(String, Vec<usize>, Option<u32>), Fault> {
    let value: Value = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
    let selection = match value.get("extra") {
        None | Some(Value::Null) => "",
        Some(Value::String(selection)) => selection.as_str(),
        _ => return Err(fault("the page range must be text")),
    };
    let pages = match value.get("page") {
        _ if selection.trim() == "all" => Vec::new(),
        _ if !selection.is_empty() => parse_page_selection(selection, snapshot.pages.len())?,
        None | Some(Value::Null) => Vec::new(),
        Some(number) => {
            let one_based = number.as_u64().ok_or_else(|| refuse(PdfFault::NumberInvalid, "invalid page number").with_param("argument", "page"))?;
            vec![resolve_page(snapshot.pages.len(), one_based)?]
        }
    };
    let format = value.get("object").and_then(Value::as_str).unwrap_or("");
    let resolution = if format == "png" {
        let requested = match value.get("x") {
            None | Some(Value::Null) => None,
            Some(number) => Some(number.as_f64().ok_or_else(|| refuse(PdfFault::NumberInvalid, "invalid PNG resolution").with_param("argument", "x"))?),
        };
        Some(png_resolution(requested)?)
    } else {
        None
    };
    Ok((format.to_owned(), pages, resolution))
}

struct ImageExportEntry {
    page: usize,
    form: Option<String>,
    operator: usize,
    fill: [f64; 3],
}

/// 🗃️ Every image of the chosen pages, those inside form XObjects included, one file each: a step collects one page or writes one image.
pub struct ImageExport {
    pages: std::collections::VecDeque<usize>,
    found: std::collections::VecDeque<ImageExportEntry>,
    seen: std::collections::BTreeSet<String>,
    effects: Vec<semio_plugin::Effect>,
    archive: Option<OutputBundle>,
    written: usize,
    skipped: usize,
    german: bool,
}

impl ImageExport {
    pub fn new(snapshot: &PdfSnapshot, pages: &[usize], german: bool) -> Self {
        let pages = if pages.is_empty() { (0..snapshot.pages.len()).collect() } else { pages.iter().copied().collect() };
        Self { pages, found: Default::default(), seen: Default::default(), effects: Vec::new(), archive: None, written: 0, skipped: 0, german }
    }

    /// 🗜️ Collects the images into one archive for a paged download instead of one inline download each.
    pub fn archived(mut self) -> Self {
        self.archive = Some(OutputBundle::default());
        self
    }

    fn collect<'a>(&mut self, snapshot: &'a PdfSnapshot, page: &PdfPage, form: Option<&PdfFormXObject>, objects: Vec<PageObject>, metrics: &mut FontMeasurements<'a>, forms: &mut ExportFormPath<'a>) {
        let content: &dyn PdfProgram = match form {
            Some(form) => &form.content,
            None => &page.content,
        };
        for object in objects {
            match object.kind {
                ObjectKind::Image => {
                    match content.get(object.end) {
                        Some(PdfOp::InlineImage { .. }) => (),
                        Some(PdfOp::PaintXObject { name }) if self.seen.insert(name.clone()) => (),
                        _ => continue,
                    }
                    self.found.push_back(ImageExportEntry { page: object.page, form: form.map(|form| form.id.clone()), operator: object.end, fill: object.fill });
                }
                ObjectKind::Form => {
                    let _ = forms.visit(snapshot, &object.text, |forms, form| {
                        let inner = form_objects(snapshot, form, &object, object.ctm, metrics);
                        self.collect(snapshot, page, Some(form), inner, metrics, forms);
                    });
                }
                _ => {}
            }
        }
    }

    /// ⏭️ One step; the inline downloads and a notice of what could not be written once every image is done.
    pub fn advance(&mut self, snapshot: &PdfSnapshot) -> Option<Vec<semio_plugin::Effect>> {
        if !self.step(snapshot) {
            return None;
        }
        let mut effects = std::mem::take(&mut self.effects);
        effects.push(semio_plugin::Effect::Notify { message: self.message() });
        Some(effects)
    }

    /// 📦️ The paged download of an [`Self::archived`] extraction that is done, `None` when no image was written. When some could not be written the archive's name and a note inside it say so.
    pub fn take_archive(&mut self) -> Result<Option<semio_plugin::app::ArtifactDownloadOutput>, Fault> {
        let Some(mut archive) = self.archive.take().filter(|_| self.written > 0) else { return Ok(None) };
        let name = if self.skipped == 0 {
            if self.german { "bilder.zip" } else { "images.zip" }.to_owned()
        } else {
            let note = if self.german { "nicht-extrahiert.txt" } else { "not-extracted.txt" };
            archive.push(OutputFile { name: note.to_owned(), mime_type: "text/plain", bytes: self.message().into_bytes() })?;
            format!("{}-{}.zip", if self.german { "bilder-nicht-extrahiert" } else { "images-not-extracted" }, self.skipped)
        };
        archive.download(&name)
    }

    /// 👣️ Collects one page or writes one image; `true` once nothing is left.
    pub fn step(&mut self, snapshot: &PdfSnapshot) -> bool {
        if let Some(image) = self.found.pop_front() {
            let stem = format!("image-{}-page-{}", self.written + 1, page_number(image.page));
            let operation = match image.form {
                Some(form) => snapshot.form(&form).and_then(|form| form.content.get(image.operator)),
                None => snapshot.pages.get(image.page).and_then(|page| page.content.get(image.operator)),
            };
            let written = image_file(snapshot, operation, image.fill, &stem).and_then(|file| match self.archive.as_mut() {
                Some(archive) => archive.push(file),
                None => Ok(self.effects.push(image_effect(file))),
            });
            match written {
                Ok(()) => self.written += 1,
                Err(_) => self.skipped += 1,
            }
            return false;
        }
        let Some(index) = self.pages.pop_front() else { return true };
        if let Some(page) = snapshot.pages.get(index) {
            let mut metrics = FontMeasurements::new(snapshot);
            let objects = page_objects(snapshot, index, page, &mut metrics);
            self.collect(snapshot, page, None, objects, &mut metrics, &mut ExportFormPath::default());
        }
        false
    }

    pub fn message(&self) -> String {
        match (self.written, self.skipped, self.german) {
            (0, 0, false) => "There is no image to extract.".to_string(),
            (0, 0, true) => "Es gibt kein Bild zum Extrahieren.".to_string(),
            (written, 0, false) => format!("Images extracted: {written}"),
            (written, 0, true) => format!("Extrahierte Bilder: {written}"),
            (written, skipped, false) => format!("Images extracted: {written}; could not be extracted: {skipped}"),
            (written, skipped, true) => format!("Extrahierte Bilder: {written}; nicht extrahierbar: {skipped}"),
        }
    }
}

/// 🗣️ Whether an export command asks for German notices.
pub fn export_in_german(payload: &str) -> bool {
    serde_json::from_str::<Value>(payload).is_ok_and(|value| value.get("text").and_then(Value::as_str) == Some("de"))
}

struct TextExport {
    total: usize,
    pages: std::iter::Peekable<std::iter::Enumerate<std::vec::IntoIter<usize>>>,
    body: String,
    name: String,
}

impl TextExport {
    fn new(pages: Vec<usize>) -> Self {
        let name = match pages.as_slice() {
            [page] => format!("page-{}.txt", page_number(*page)),
            _ => "document.txt".to_owned(),
        };
        let total = pages.len();
        Self { total, pages: pages.into_iter().enumerate().peekable(), body: String::new(), name }
    }

    fn progress(&self) -> (usize, usize) { (self.total - self.pages.len(), self.total) }

    fn collect_page(&mut self, snapshot: &PdfSnapshot, maximum: usize) -> Result<(), Fault> {
        if let Some(&(index, page)) = self.pages.peek() {
            let source = snapshot.pages.get(page).ok_or_else(|| fault("there is no page to export"))?;
            let mut metrics = FontMeasurements::new(snapshot);
            let objects = page_texts(snapshot, page, source, &mut metrics, None);
            let additional = page_text_fragments(&objects).try_fold(usize::from(index != 0), |total, fragment| total.checked_add(fragment.len()))
                .filter(|&size| size <= maximum.saturating_sub(self.body.len()))
                .ok_or_else(|| fault("the text export exceeds the download size limit"))?;
            self.body.try_reserve(additional).map_err(|_| fault("there is not enough memory to export the text"))?;
            if index != 0 { self.body.push('\u{c}'); }
            self.body.extend(page_text_fragments(&objects));
            let _ = self.pages.next();
        }
        Ok(())
    }

    fn advance(&mut self, snapshot: &PdfSnapshot, maximum: usize) -> Result<Option<OutputFile>, Fault> {
        self.collect_page(snapshot, maximum)?;
        Ok((self.pages.len() == 0).then(|| OutputFile {
            name: std::mem::take(&mut self.name),
            mime_type: "text/plain",
            bytes: std::mem::take(&mut self.body).into_bytes(),
        }))
    }
}

struct SvgPrint {
    source: SvgExport,
    pages: Vec<String>,
}

impl SvgPrint {
    fn new(snapshot: &PdfSnapshot, pages: &[usize]) -> Result<Self, Fault> {
        let all;
        let selection = if pages.is_empty() {
            all = (0..snapshot.pages.len()).collect::<Vec<_>>();
            all.as_slice()
        } else { pages };
        Ok(Self { source: SvgExport::new(snapshot, selection)?, pages: Vec::new() })
    }

    fn advance(&mut self, snapshot: &PdfSnapshot) -> Result<Option<Vec<String>>, Fault> {
        let (done, file) = self.source.advance(snapshot)?;
        if let Some(file) = file {
            self.pages.push(String::from_utf8(file.bytes).map_err(|error| fault(error.to_string()))?);
        }
        Ok(done.then(|| std::mem::take(&mut self.pages)))
    }
}

fn print_pages_effect(pages: Vec<String>) -> semio_plugin::Effect {
    use semio_framework_value::DslValue;

    let pages = pages.into_iter().map(DslValue::String).collect();
    let args = DslValue::Object(vec![("pages".into(), DslValue::Array(pages))]);
    semio_plugin::Effect::ReplayShellCommand { action_id: PRINT_COMMAND_ID.to_string(), args: Some(args) }
}

/// 🧵️ The retained export command publishes progress between cancellable preparation steps.
pub struct ExportWork<A: ArtifactApp> {
    tool: &'static str,
    payload: fn(&A::Command) -> Option<&str>,
    maximum_items: usize,
    pictures: Option<PngExport>,
    images: Option<ImageExport>,
    text: Option<TextExport>,
    svg: Option<(SvgExport, OutputBundle)>,
    print: Option<SvgPrint>,
}

impl<A: ArtifactApp> ExportWork<A> {
    pub fn new(tool: &'static str, payload: fn(&A::Command) -> Option<&str>, maximum_items: usize) -> Self {
        Self { tool, payload, maximum_items, pictures: None, images: None, text: None, svg: None, print: None }
    }
}

impl<A: ArtifactApp<Snapshot = PdfSnapshot>> ArtifactCommandWork<A> for ExportWork<A> {
    fn tool_id(&self) -> &'static str { self.tool }

    fn supports_checkpoint(&self) -> bool { false }

    fn page_progress(&self) -> Option<ArtifactPageProgress> {
        if let Some(text) = self.text.as_ref() {
            let (completed, total) = text.progress();
            if total == 0 { return None; }
            let phase = if completed == total { ArtifactPageProgressPhase::Package } else { ArtifactPageProgressPhase::Extract };
            return Some(ArtifactPageProgress { phase, completed_pages: u32::try_from(completed).ok()?, total_pages: u32::try_from(total).ok()? });
        }
        let (completed, total, encoding) = if let Some(pictures) = self.pictures.as_ref() {
            let (completed, total) = pictures.progress();
            (completed, total, pictures.color.as_ref().is_some_and(PageRasterFinish::is_complete))
        } else if let Some(print) = self.print.as_ref() {
            let (completed, total) = print.source.progress();
            if completed == total { return None; }
            (completed, total, false)
        } else {
            let (svg, _) = self.svg.as_ref()?;
            let (completed, total) = svg.progress();
            (completed, total, false)
        };
        let phase = if completed == total {
            ArtifactPageProgressPhase::Package
        } else if encoding {
            ArtifactPageProgressPhase::Encode
        } else {
            ArtifactPageProgressPhase::Render
        };
        Some(ArtifactPageProgress {
            phase,
            completed_pages: u32::try_from(completed).ok()?,
            total_pages: u32::try_from(total).ok()?,
        })
    }

    fn extent(&self, command: &A::Command, _snapshot: &PdfSnapshot, _interaction: &semio_plugin::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>) -> Option<usize> {
        (self.payload)(command).map(|_| self.maximum_items)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
        if cx.is_cancelled() { return Err(Fault::from("pdf-export-cancelled").into()); }
        let Some(payload) = (self.payload)(input.command) else { return Err(Fault::from("pdf-export-command-mismatch").into()) };
        if cx.fuel_remaining() < 1 { return Ok(ArtifactCommandWorkStep::Pending { stage: "export-yield", preview: b"" }); }
        cx.consume_fuel(1);
        let snapshot = input.snapshot;
        if let Some(print) = self.print.as_mut() {
            return Ok(match print.advance(snapshot)? {
                Some(pages) => ArtifactCommandWorkStep::Complete(semio_plugin::Emit::effect(print_pages_effect(pages))),
                None => ArtifactCommandWorkStep::Progress { stage: "print-pages", preview: b"" },
            });
        }
        if let Some(text) = self.text.as_mut() {
            if text.progress().0 < text.progress().1 {
                text.collect_page(snapshot, ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES)?;
                return Ok(ArtifactCommandWorkStep::Progress { stage: "export-text", preview: b"" });
            }
            return Ok(match text.advance(snapshot, ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES)? {
                Some(file) => ArtifactCommandWorkStep::CompleteDownload { download: paged_download(file)?, ephemeral: Default::default() },
                None => ArtifactCommandWorkStep::Progress { stage: "export-text", preview: b"" },
            });
        }
        if let Some((svg, bundle)) = self.svg.as_mut() {
            let (done, file) = svg.advance(snapshot)?;
            if let Some(file) = file {
                bundle.push(file)?;
                let stage = if done { "export-svg-package" } else { "export-svg" };
                return Ok(ArtifactCommandWorkStep::Progress { stage, preview: b"" });
            }
            return Ok(if done {
                let download = std::mem::take(bundle).download(pages_archive(export_in_german(payload)))?.ok_or_else(|| fault("there is no page to export"))?;
                ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() }
            } else {
                ArtifactCommandWorkStep::Progress { stage: "export-svg", preview: b"" }
            });
        }
        if let Some(images) = self.images.as_mut() {
            if !images.step(snapshot) {
                return Ok(ArtifactCommandWorkStep::Progress { stage: "export-images", preview: b"" });
            }
            return Ok(match images.take_archive()? {
                Some(download) => ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() },
                None => ArtifactCommandWorkStep::Complete(semio_plugin::Emit::effect(semio_plugin::Effect::Notify { message: images.message() })),
            });
        }
        if self.pictures.is_none() {
            let (format, pages, resolution) = export_request(snapshot, payload)?;
            if self.tool == "print-document" {
                self.print = Some(SvgPrint::new(snapshot, &pages)?);
                return Ok(ArtifactCommandWorkStep::Progress { stage: "print-pages", preview: b"" });
            }
            if format == "text" {
                let pages = if pages.is_empty() { (0..snapshot.pages.len()).collect() } else { pages };
                if pages.is_empty() { return Err(fault("there is no page to export").into()); }
                self.text = Some(TextExport::new(pages));
                return Ok(ArtifactCommandWorkStep::Progress { stage: "export-text", preview: b"" });
            }
            if format == "images" {
                self.images = Some(ImageExport::new(snapshot, &pages, export_in_german(payload)).archived());
                return Ok(ArtifactCommandWorkStep::Progress { stage: "export-images", preview: b"" });
            }
            if format == "svg" {
                self.svg = Some((SvgExport::new(snapshot, &pages)?, OutputBundle::default()));
                return Ok(ArtifactCommandWorkStep::Progress { stage: "export-svg", preview: b"" });
            }
            if format != "png" { return Err(fault(format!("unknown export format '{format}'; text, svg, png and images are offered")).into()); }
            let pages = if pages.is_empty() { (0..snapshot.pages.len()).collect() } else { pages };
            self.pictures = Some(PngExport::new(snapshot, pages, resolution)?.bundled());
        }
        let pictures = self.pictures.as_mut().ok_or_else(|| Fault::from("pdf-export-state"))?;
        let (completed, total) = pictures.progress();
        if completed == total {
            let download = pictures.take_bundle(export_in_german(payload))?.ok_or_else(|| fault("there is no page to export"))?;
            return Ok(ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() });
        }
        let stage = if pictures.advance(snapshot, PNG_STEP_PIXELS)?.is_some() { "export-png-package" } else { "export-png" };
        Ok(ArtifactCommandWorkStep::Progress { stage, preview: b"" })
    }
}

/// 💾️ The retained "Save image" command: the file of the selected image as one paged download.
pub struct ImageSaveWork<A: ArtifactApp> {
    tool: &'static str,
    payload: fn(&A::Command) -> Option<&str>,
}

impl<A: ArtifactApp> ImageSaveWork<A> {
    pub fn new(tool: &'static str, payload: fn(&A::Command) -> Option<&str>) -> Self {
        Self { tool, payload }
    }
}

impl<A: ArtifactApp<Snapshot = PdfSnapshot>> ArtifactCommandWork<A> for ImageSaveWork<A> {
    fn tool_id(&self) -> &'static str { self.tool }

    fn extent(&self, command: &A::Command, _snapshot: &PdfSnapshot, _interaction: &semio_plugin::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<A>>) -> Option<usize> {
        (self.payload)(command).map(|_| 1)
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, A>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<A>, OriginalTurnFailure> {
        if cx.is_cancelled() { return Err(Fault::from("pdf-export-cancelled").into()); }
        let Some(payload) = (self.payload)(input.command) else { return Err(Fault::from("pdf-export-command-mismatch").into()) };
        if cx.fuel_remaining() < 1 { return Ok(ArtifactCommandWorkStep::Pending { stage: "export-yield", preview: b"" }); }
        cx.consume_fuel(1);
        let value: Value = serde_json::from_str(payload).map_err(|error| fault(error.to_string()))?;
        let file = selected_image_file(input.snapshot, value.get("object").and_then(Value::as_str).unwrap_or(""))?;
        let download = paged_download(file)?;
        Ok(ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() })
    }
}

fn download(filename: String, mime: &str, body: &[u8]) -> Result<semio_plugin::Effect, Fault> {
    let mut progress = |_| true;
    let data = base64_standard_encode_controlled(body, &mut Base64Control { maximum_output_bytes: usize::MAX, progress: &mut progress }).map_err(|error| fault(error.to_string()))?;
    Ok(semio_plugin::Effect::DownloadMediaExport { filename, mime_type: mime.to_string(), data, encoding: Some("base64".to_string()) })
}

/// 🗜️ The name of the archive several exported pages arrive in.
fn pages_archive(german: bool) -> &'static str {
    if german { "seiten.zip" } else { "pages.zip" }
}

/// 📝️ The text or SVG files of `pages` (every page when empty): one text file, one SVG per chosen page or one for the document.
pub fn export_files(snapshot: &PdfSnapshot, format: &str, pages: &[usize]) -> Result<Vec<OutputFile>, Fault> {
    if snapshot.pages.is_empty() || pages.iter().any(|&page| page >= snapshot.pages.len()) {
        return Err(fault("there is no page to export"));
    }
    match format {
        "text" => {
            let chosen = if pages.is_empty() { (0..snapshot.pages.len()).collect() } else { pages.to_vec() };
            let mut export = TextExport::new(chosen);
            loop {
                if let Some(file) = export.advance(snapshot, usize::MAX)? { break Ok(vec![file]); }
            }
        }
        "svg" => {
            let mut export = SvgExport::new(snapshot, pages)?;
            let mut files = Vec::new();
            loop {
                let (done, file) = export.advance(snapshot)?;
                files.extend(file);
                if done { break Ok(files); }
            }
        }
        other => Err(fault(format!("unknown export format '{other}'; text, svg, png and images are offered"))),
    }
}

/// 📥️ The downloads of `pages` (every page when empty) as `format`: one text file, one SVG per chosen page or one for the document, one PNG per page.
pub fn export_effects(snapshot: &PdfSnapshot, format: &str, pages: &[usize], resolution: Option<u32>) -> Result<Vec<semio_plugin::Effect>, Fault> {
    if matches!(format, "text" | "svg") {
        return export_files(snapshot, format, pages)?.into_iter().map(|file| download(file.name, file.mime_type, &file.bytes)).collect();
    }
    if snapshot.pages.is_empty() || pages.iter().any(|&page| page >= snapshot.pages.len()) {
        return Err(fault("there is no page to export"));
    }
    let every;
    let chosen = if pages.is_empty() {
        every = (0..snapshot.pages.len()).collect::<Vec<_>>();
        every.as_slice()
    } else { pages };
    match format {
        "png" => {
            let mut export = PngExport::new(snapshot, chosen.to_vec(), resolution)?;
            loop {
                if let Some(effects) = export.advance(snapshot, usize::MAX)? { return Ok(effects); }
            }
        }
        "images" => {
            let mut export = ImageExport::new(snapshot, chosen, false);
            loop {
                if let Some(effects) = export.advance(snapshot) { return Ok(effects); }
            }
        }
        other => Err(fault(format!("unknown export format '{other}'; text, svg, png and images are offered"))),
    }
}

/// 🖨️ Hands `pages` (every page when empty), one SVG each, to the host's print facility.
pub fn print_effects(snapshot: &PdfSnapshot, pages: &[usize]) -> Result<Vec<semio_plugin::Effect>, Fault> {
    let mut print = SvgPrint::new(snapshot, pages)?;
    loop {
        if let Some(pages) = print.advance(snapshot)? {
            return Ok(vec![print_pages_effect(pages)]);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::{PdfFont, PdfImage, PdfOp, PdfTextString};

    #[test]
    fn png_bundle_never_publishes_after_a_visible_image_fails() {
        let snapshot = PdfSnapshot { pages: vec![PdfPage::new(20.0, 20.0), PdfPage::new(20.0, 20.0)], ..Default::default() };
        let mut export = PngExport::new(&snapshot, vec![0, 1], None).unwrap().bundled();
        export.bundle.as_mut().unwrap().push(OutputFile { name: "page-1.png".into(), mime_type: "image/png", bytes: vec![1] }).unwrap();
        export.next = 1;
        let raster = PageRaster::new(PageRaster::dimensions([0.0, 0.0, 20.0, 20.0], 20.0).unwrap(), None, true).unwrap();
        let object = PaintedObject {
            id: "image".into(),
            kind: ObjectKind::Image,
            bounds: [0.0, 0.0, 10.0, 10.0],
            displayed: true,
            frame: [0.0, 0.0, 10.0, 10.0],
            clip: [0.0, 0.0, 10.0, 10.0],
            layers: vec![json!({"image":{"src":"data:image/jpeg;base64,abc"},"width":10.0,"height":10.0})],
        };
        export.draft = Some(PageDraft { raster, objects: Arc::new(vec![object]), object: 0, layer: 0, image: None });
        assert!(export.advance(&snapshot, 100).unwrap().is_none());
        assert!(matches!(export.draft.as_ref().and_then(|draft| draft.image.as_ref()), Some(PendingPageImage::Decode(_))));
        assert!(export.advance(&snapshot, 100).is_err());
        assert!(export.bundle.is_none());
        assert!(export.effects.is_empty());
        assert!(export.take_bundle(false).is_err());
        assert!(export.advance(&snapshot, 100).is_err());
    }

    #[test]
    fn svg_escaping_keeps_utf8_and_excludes_invalid_xml_scalars() {
        assert_eq!(escaped("café & <A> \"B\"\u{0001}\u{fffe}\u{ffff}").to_string(), "café &amp; &lt;A&gt; &quot;B&quot;");
        let image = "data:image/png;base64,abc+/xyz==";
        assert_eq!(escaped(image).to_string(), image);
    }

    #[test]
    fn svg_glyph_path_preserves_outline_and_refuses_one_short() {
        let layer = json!({"text":{"content":"Agé","fontFamily":"Anta","size":20.0},"x":2.0,"y":10.0,"width":100.0,"height":20.0});
        let path = svg_glyph_path(&layer, 100_000).unwrap();
        assert!(path.starts_with('M'));
        assert!(path.contains('Z'));
        assert_eq!(svg_glyph_path(&layer, path.len()).unwrap(), path);
        assert_eq!(svg_glyph_path(&layer, path.len() - 1).unwrap_err().code.as_str(), PdfFault::SvgExportLimit.code());
        let mut definitions = String::new();
        let mut next = 0;
        let output = svg_layer(&layer, &mut definitions, &mut next, 100_000).unwrap();
        assert!(output.contains("fill-rule=\"nonzero\""));
        assert!(output.contains(&format!("d=\"{path}\"")));
    }

    #[test]
    fn svg_stroke_dash_is_bounded_and_preserves_layer_paint_and_clips() {
        let values = [json!(1), json!(2.5), Value::Null];
        let offset = json!(-0.25);
        let expected = " stroke-dasharray=\"1 2.5 0\" stroke-dashoffset=\"-0.25\"";
        assert_eq!(svg_stroke_dash(&values, &offset, expected.len()).unwrap(), expected);
        let failure = svg_stroke_dash(&values, &offset, expected.len() - 1).unwrap_err();
        assert_eq!(failure.code.as_str(), PdfFault::SvgExportLimit.code());

        let mut layer = json!({
            "segments": [{"kind":"move","to":[0,0]}, {"kind":"line","to":[10,10]}],
            "stroke": {"color":[1,0,0,1],"width":2.5}
        });
        let mut definitions = String::new();
        let mut next = 0;
        let plain = svg_layer(&layer, &mut definitions, &mut next, 1024).unwrap();
        assert_eq!(plain, "<path d=\"M0 0L10 10\" fill-rule=\"evenodd\" fill=\"none\" stroke=\"#ff0000\" stroke-opacity=\"1\" stroke-width=\"2.5\"/>");
        assert!(definitions.is_empty());
        assert_eq!(next, 0);
        layer["clipRect"] = json!([0, 0, 10, 10]);
        let clipped = svg_layer(&layer, &mut definitions, &mut next, 1024).unwrap();
        assert_eq!(clipped, format!("<g clip-path=\"url(#c1)\">{plain}</g>"));
        assert_eq!(definitions, "<clipPath id=\"c1\"><rect x=\"0\" y=\"0\" width=\"10\" height=\"10\"/></clipPath>");
        layer["stroke"]["dash"] = json!([1, 2.5, null]);
        layer["stroke"]["dashOffset"] = json!(-0.25);
        layer["clipRect"] = Value::Null;
        definitions.clear();
        let dashed = svg_layer(&layer, &mut definitions, &mut next, 1024).unwrap();
        assert_eq!(dashed, plain.replace("/>", &format!("{expected}/>")));
        assert!(definitions.is_empty());
        assert_eq!(next, 1);
    }

    #[test]
    fn short_svg_clip_rectangle_refuses_without_changing_clip_state() {
        let malformed = json!({ "clipRect": [42.0] });
        let mut definitions = String::new();
        let mut next = 0;
        assert!(svg_clips(&malformed, "<path/>".into(), &mut definitions, 0, &mut next, 1024).is_err());
        assert!(definitions.is_empty());
        assert_eq!(next, 0);
    }

    #[test]
    fn print_assembles_only_one_sheet_per_step_and_keeps_repeated_picks() {
        let snapshot = PdfSnapshot { pages: vec![PdfPage::new(120.0, 100.0), PdfPage::new(160.0, 140.0)], ..Default::default() };
        let mut print = SvgPrint::new(&snapshot, &[1, 0, 1]).unwrap();
        assert!(print.advance(&snapshot).unwrap().is_none());
        assert_eq!(print.pages.len(), 1);
        assert!(print.advance(&snapshot).unwrap().is_none());
        assert_eq!(print.pages.len(), 2);
        let result = print.advance(&snapshot).unwrap().unwrap();
        assert_eq!(result.len(), 3);
        assert_eq!(result[0], result[2]);
        assert!(result[0].contains("width=\"160pt\""));
        assert!(result[1].contains("width=\"120pt\""));
        assert!(print.pages.is_empty());
    }

    #[test]
    fn print_handoff_moves_each_svg_string_storage() {
        use semio_framework_value::DslValue;

        let first = "<svg><text>First</text></svg>".to_owned();
        let second = "<svg><text>Second</text></svg>".to_owned();
        let pointers = [first.as_ptr(), second.as_ptr()];
        let effect = print_pages_effect(vec![first, second]);
        let semio_plugin::Effect::ReplayShellCommand { action_id, args: Some(DslValue::Object(args)) } = effect else {
            panic!("expected one print command");
        };
        assert_eq!(action_id, PRINT_COMMAND_ID);
        let [(field, DslValue::Array(pages))] = args.as_slice() else { panic!("expected one page array") };
        assert_eq!(field, "pages");
        assert_eq!(pages.len(), pointers.len());
        for (page, pointer) in pages.iter().zip(pointers) {
            let DslValue::String(svg) = page else { panic!("expected SVG text") };
            assert_eq!(svg.as_ptr(), pointer);
        }
    }

    #[test]
    fn text_export_refusal_preserves_the_next_sheet_and_written_prefix() {
        let snapshot = PdfSnapshot { pages: vec![PdfPage::new(72.0, 72.0)], ..Default::default() };
        let mut export = TextExport::new(vec![0, 0]);
        assert!(export.advance(&snapshot, 2).unwrap().is_none());
        assert!(export.advance(&snapshot, 2).is_err());
        assert_eq!(export.body, "\n");
        let output = export.advance(&snapshot, 3).unwrap().unwrap();
        assert_eq!(output.name, "document.txt");
        assert_eq!(output.bytes.as_slice(), b"\n\x0c\n");
    }

    #[test]
    fn svg_exports_advance_by_page_and_preserve_explicit_picks() {
        let page = |width, height, ink| {
            let mut page = PdfPage::new(width, height);
            page.content = vec![
                PdfOp::SetFillGray { gray: ink },
                PdfOp::Rectangle { x: 10.0, y: 10.0, width: 20.0, height: 20.0 },
                PdfOp::Fill,
            ].into();
            page
        };
        let snapshot = PdfSnapshot { pages: vec![page(120.0, 100.0, 0.1), page(160.0, 140.0, 0.6)], ..Default::default() };
        let mut stacked = SvgExport::new(&snapshot, &[]).unwrap();
        assert_eq!(stacked.progress(), (0, 2));
        let (done, file) = stacked.advance(&snapshot).unwrap();
        assert!(!done && file.is_none());
        assert_eq!(stacked.progress(), (1, 2));
        let (done, file) = stacked.advance(&snapshot).unwrap();
        assert!(done);
        let document = file.unwrap();
        assert_eq!(stacked.progress(), (2, 2));
        assert!(matches!(stacked.advance(&snapshot), Ok((true, None))));
        assert_eq!(document.name, "document.svg");
        assert_eq!(document.mime_type, "image/svg+xml");
        assert_eq!(document.bytes, export_svg(&snapshot, 0..2, Locale::En).unwrap().into_bytes());

        let mut selection = SvgExport::new(&snapshot, &[1, 0, 1]).unwrap();
        let mut output = Vec::new();
        for index in 0..3 {
            let (done, file) = selection.advance(&snapshot).unwrap();
            assert_eq!(done, index == 2);
            output.push(file.unwrap());
        }
        assert_eq!(output.iter().map(|file| file.name.as_str()).collect::<Vec<_>>(), ["page-2.svg", "page-1.svg", "page-2-2.svg"]);
        assert_eq!(output[0].bytes, output[2].bytes);
        assert_ne!(output[0].bytes, output[1].bytes);
        assert!(SvgExport::new(&snapshot, &[2]).is_err());
    }

    #[test]
    fn text_export_yields_per_page_and_keeps_blank_pages_in_selection_order() {
        let page = |text: Option<&str>| {
            let mut page = PdfPage::new(240.0, 240.0);
            if let Some(text) = text {
                page.content = vec![
                    PdfOp::BeginText,
                    PdfOp::SetFont { name: "F1".into(), size: 12.0 },
                    PdfOp::SetTextMatrix { matrix: [1.0, 0.0, 0.0, 1.0, 30.0, 200.0] },
                    PdfOp::ShowText { text: PdfTextString::text(text) },
                    PdfOp::EndText,
                ].into();
            }
            page
        };
        let snapshot = PdfSnapshot {
            pages: vec![page(Some("First page")), page(None), page(Some("Third page"))],
            fonts: vec![PdfFont::standard("F1", "Helvetica")],
            ..Default::default()
        };
        let mut export = TextExport::new(vec![2, 1, 0]);
        assert!(export.advance(&snapshot, 25).unwrap().is_none());
        assert!(export.advance(&snapshot, 25).unwrap().is_none());
        let file = export.advance(&snapshot, 25).unwrap().unwrap();
        assert_eq!(file.name, "document.txt");
        assert_eq!(file.mime_type, "text/plain");
        assert_eq!(file.bytes, b"Third page\n\x0c\n\x0cFirst page\n");
        let blank = export_files(&snapshot, "text", &[1]).unwrap().pop().unwrap();
        assert_eq!(blank.name, "page-2.txt");
        assert_eq!(blank.bytes, b"\n");
        let mut too_large = TextExport::new(vec![2, 1, 0]);
        assert!(too_large.advance(&snapshot, 24).unwrap().is_none());
        assert!(too_large.advance(&snapshot, 24).unwrap().is_none());
        assert!(too_large.advance(&snapshot, 24).is_err());
    }

    #[test]
    fn export_form_paths_skip_cycles_and_keep_independent_placements() {
        let bounds = [0.0, 0.0, 120.0, 120.0];
        let draw = |name: &str| PdfOp::PaintXObject { name: name.into() };
        let mut page = PdfPage::new(240.0, 240.0);
        page.content.extend([draw("Outer"), draw("Outer"), draw("Missing")]);
        let snapshot = PdfSnapshot {
            pages: vec![page],
            forms: vec![
                PdfFormXObject::new("Outer", bounds, vec![draw("Inner")]),
                PdfFormXObject::new("Inner", bounds, vec![draw("Inner"), draw("Outer"), draw("Missing")]),
            ],
            ..Default::default()
        };
        let mut path = ExportFormPath::default();
        for _ in 0..2 {
            assert_eq!(path.visit(&snapshot, "Outer", |path, _| {
                path.visit(&snapshot, "Inner", |path, _| {
                    assert!(path.visit(&snapshot, "Inner", |_, _| unreachable!()).is_none());
                    assert!(path.visit(&snapshot, "Outer", |_, _| unreachable!()).is_none());
                    assert!(path.visit(&snapshot, "Missing", |_, _| unreachable!()).is_none());
                    2
                })
            }), Some(Some(2)));
        }
        let mut export = ImageExport::new(&snapshot, &[], false);
        assert!(!export.step(&snapshot));
        assert!(export.step(&snapshot));
        assert_eq!(export.message(), "There is no image to extract.");
        assert_eq!(export_text(&snapshot, 0..1), "\n");
    }

    #[test]
    fn image_export_resolves_inline_and_named_images_in_their_own_program() {
        use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::{PdfColorSpace, PdfImageBody, PdfInlineImage};

        let inline = |width, height, rgb: [u8; 3]| PdfOp::InlineImage {
            image: Box::new(PdfInlineImage {
                width, height, bits_per_component: 8, color_space: Some(PdfColorSpace::DeviceRgb), image_mask: false, decode: Vec::new(), interpolate: false,
                body: PdfImageBody::Samples { packed: rgb.repeat((width * height) as usize) }, extra: Vec::new(),
            }),
        };
        let draw = |name: &str| PdfOp::PaintXObject { name: name.into() };
        let mut page = PdfPage::new(240.0, 240.0);
        page.content.extend([inline(2, 3, [0, 0, 255]), draw("Outer")]);
        let snapshot = PdfSnapshot {
            pages: vec![page],
            images: vec![PdfImage::rgb8("2×3", 1, 1, vec![0, 255, 0])],
            forms: vec![
                PdfFormXObject::new("Outer", [0.0, 0.0, 20.0, 20.0], vec![draw("Inner")]),
                PdfFormXObject::new("Inner", [0.0, 0.0, 20.0, 20.0], vec![draw("2×3"), inline(1, 1, [255, 0, 0]), draw("2×3")]),
            ],
            ..Default::default()
        };
        let root_inline = selected_image_file(&snapshot, "p0:i0").unwrap();
        let image = semio_framework_pixels::decode_png(&root_inline.bytes).unwrap();
        assert_eq!((image.width, image.height, image.pixels), (2, 3, [0, 0, 255, 255].repeat(6)));

        let mut export = ImageExport::new(&snapshot, &[], false).archived();
        while !export.step(&snapshot) {}
        assert_eq!(export.message(), "Images extracted: 3");
        let archive = export.take_archive().unwrap().unwrap();
        let mut bytes = Vec::new();
        while let Some(chunk) = archive.chunks.take_chunk().unwrap() {
            bytes.extend_from_slice(&chunk);
        }
        let archive = semio_framework_deflate::zip_archive::ZipArchive::parse(&bytes).unwrap();
        assert_eq!(archive.entries().len(), 3);
        let expected = [(2, 3, [0, 0, 255, 255]), (1, 1, [0, 255, 0, 255]), (1, 1, [255, 0, 0, 255])];
        for (index, (entry, (width, height, rgba))) in archive.entries().iter().zip(expected).enumerate() {
            assert_eq!(entry.name, format!("image-{}-page-1.png", index + 1));
            let bytes = archive.read_entry(entry, usize::MAX).unwrap();
            let raster = semio_framework_pixels::decode_png(&bytes).unwrap();
            assert_eq!((raster.width, raster.height, raster.pixels), (width, height, rgba.repeat((width * height) as usize)));
        }
    }

    #[test]
    fn image_export_writes_before_scanning_the_next_page_and_skips_shared_resources() {
        let page = |images: &[&str]| {
            let mut page = PdfPage::new(240.0, 240.0);
            for (slot, &name) in images.iter().enumerate() {
                page.content.extend([
                    PdfOp::Save,
                    PdfOp::Transform { matrix: [20.0, 0.0, 0.0, 20.0, 20.0 + slot as f64 * 30.0, 50.0] },
                    PdfOp::PaintXObject { name: name.into() },
                    PdfOp::Restore,
                ]);
            }
            page
        };
        let snapshot = PdfSnapshot {
            pages: vec![page(&["Red", "Blue", "Red"]), page(&["Blue", "Green", "Red"])],
            images: vec![PdfImage::rgb8("Red", 1, 1, vec![255, 0, 0]), PdfImage::rgb8("Blue", 1, 1, vec![0, 0, 255]), PdfImage::rgb8("Green", 1, 1, vec![0, 255, 0])],
            ..Default::default()
        };
        let mut export = ImageExport::new(&snapshot, &[], false);
        assert!(!export.step(&snapshot));
        assert_eq!((export.found.len(), export.pages.len(), export.written), (2, 1, 0));
        assert!(!export.step(&snapshot));
        assert_eq!((export.found.len(), export.pages.len(), export.written), (1, 1, 1));
        assert!(!export.step(&snapshot));
        assert_eq!((export.found.len(), export.pages.len(), export.written), (0, 1, 2));
        assert!(!export.step(&snapshot));
        assert_eq!((export.found.len(), export.pages.len(), export.written), (1, 0, 2));
        assert!(!export.step(&snapshot));
        assert!(export.step(&snapshot));
        assert_eq!((export.written, export.skipped), (3, 0));
    }
}
//#endregion 📤️Export
