//! 📥️ A drawing file read into sources of the graph: a note holding a scene and the `draw.io.scene` node that paints it.
//! SVG, DXF, DWG and PDF go through the semio drawing importers; the scene is written in bounded steps and split into
//! parts that each fit one evaluation request.
//!
//! @see ../../../../../../../../../🌊️flow/🧩️extensions/🖍️draw/📥️import/🧬️schema/🔣️.json

use semio_framework_artifact_flow_flow::{FlowHostSnapshot, SynapseSpec, Widget, WidgetLayout};
use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_procedural_2d_model::widget_id;
use semio_s_artifact_procedural_2d_mut_synapses::connect_synapse;
use semio_s_artifact_procedural_2d_mut_widgets::{create_widget, move_widget};
use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;
use semio_s_artifact_stdio_semio_drawing::schema::geometry::DrawingAxis;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawFillRule, DrawGradient, DrawGradientKind, DrawLineCap, DrawLineJoin, DrawNode, DrawStyle, DrawingSourceTextMetadata, DrawingTextAffine, PathSegment, SemioDrawingSnapshot};
use std::collections::BTreeMap;
use std::fmt::Write;

/// 📏️ Largest scene of one part as an evaluation request carries it, quotes and backslashes four bytes each. The request
/// holds the part twice (input and dependency) and may hold 65 536 bytes.
pub const PART_MAXIMUM_WIRE_BYTES: usize = 30_720;
/// 📏️ Most parts one import adds: five durable items each, within the 32 of one gesture.
pub const PARTS_MAXIMUM: usize = 6;
/// 📏️ Largest scene text of all parts, within one edit and a document that still opens.
pub const SCENE_MAXIMUM_BYTES: usize = 98_304;
const GROUP_OPEN: &str = "{\"group\":[";
const SCENE_OPEN: &str = "{\"drawing\":1,\"nodes\":[";
/// 🪜️ Nodes written per step.
const STEP_NODES: usize = 128;
/// 🎯️ Significant digits tried until the scene fits.
const DIGITS: [i32; 3] = [7, 5, 3];
const FAMILIES: [&str; 4] = ["Anta", "Kelly Slab", "Share Tech Mono", "Noto Emoji"];

/// 🚫️ Why a file gives no drawing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DrawingImportRefusal {
    UnknownFormat,
    Unreadable(String),
    Empty,
    /// The scene of the whole drawing, and the parts it would take.
    TooLarge { scene_bytes: usize, parts: usize },
    /// The largest single shape, as an evaluation request carries it.
    ShapeTooLarge { shape_bytes: usize },
}

impl DrawingImportRefusal {
    /// 🔤️ The stable code.
    pub const fn code(&self) -> &'static str {
        match self {
            Self::UnknownFormat => "generation2d.import.format",
            Self::Unreadable(_) => "generation2d.import.unreadable",
            Self::Empty => "generation2d.import.empty",
            Self::TooLarge { .. } | Self::ShapeTooLarge { .. } => "generation2d.import.size",
        }
    }
}

impl std::fmt::Display for DrawingImportRefusal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownFormat => out.write_str("this is no SVG, DXF, DWG or PDF file | dies ist keine SVG-, DXF-, DWG- oder PDF-Datei"),
            Self::Unreadable(reason) => write!(out, "the file cannot be read: {reason} | die Datei kann nicht gelesen werden: {reason}"),
            Self::Empty => out.write_str("the file holds nothing to draw | die Datei enthält nichts zu Zeichnendes"),
            Self::TooLarge { scene_bytes, parts } => {
                let (needed, limit) = (scene_bytes.div_ceil(1024), SCENE_MAXIMUM_BYTES / 1024);
                write!(out, "the drawing is too large: its scene takes {needed} KiB in {parts} parts, and one import takes at most {limit} KiB in {PARTS_MAXIMUM} parts, because the drawing is stored in graph nodes of the document | die Zeichnung ist zu groß: ihre Szene braucht {needed} KiB in {parts} Teilen, und ein Import nimmt höchstens {limit} KiB in {PARTS_MAXIMUM} Teilen an, weil die Zeichnung in Graphknoten des Dokuments gespeichert wird")
            }
            Self::ShapeTooLarge { shape_bytes } => {
                let (needed, limit) = (shape_bytes.div_ceil(1024), PART_MAXIMUM_WIRE_BYTES / 1024);
                write!(out, "one shape of the drawing is too large: it takes {needed} KiB, and one part holds at most {limit} KiB, because each part has to fit into one evaluation request | eine Form der Zeichnung ist zu groß: sie braucht {needed} KiB, und ein Teil fasst höchstens {limit} KiB, weil jeder Teil in eine Auswertungsanfrage passen muss")
            }
        }
    }
}

fn note(notices: &mut Vec<Notice>, key: &str, en: &str, de: &str) {
    let code = format!("import.drawing.{key}");
    if !notices.iter().any(|held| held.code.0 == code) {
        notices.push(Notice::new(&code, &[], en, de));
    }
}

/// 📦️ The bytes of a transferred payload: a data URL or the text itself.
fn bytes_of(payload: &str) -> Result<Vec<u8>, DrawingImportRefusal> {
    let Some((header, body)) = payload.strip_prefix("data:").and_then(|url| url.split_once(',')) else { return Ok(payload.as_bytes().to_vec()) };
    if !header.ends_with(";base64") {
        return Ok(body.as_bytes().to_vec());
    }
    let mut progress = |_: semio_framework_io_base64::Base64Progress| true;
    let mut control = semio_framework_io_base64::Base64Control { maximum_output_bytes: body.len(), progress: &mut progress };
    semio_framework_io_base64::base64_standard_decode_controlled(body.as_bytes(), &mut control).map_err(|error| DrawingImportRefusal::Unreadable(error.to_string()))
}

/// 🔎️ The format the file name states, else the one the bytes show.
pub fn format_of(name: &str, bytes: &[u8]) -> Option<&'static str> {
    let extension = name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase());
    if let Some(format) = extension.and_then(|extension| ["svg", "dxf", "dwg", "pdf"].into_iter().find(|format| *format == extension)) {
        return Some(format);
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]);
    if head.starts_with("%PDF") {
        Some("pdf")
    } else if head.starts_with("AC10") {
        Some("dwg")
    } else if head.contains("<svg") {
        Some("svg")
    } else if head.contains("SECTION") {
        Some("dxf")
    } else {
        None
    }
}

/// 🧊️ The drawing of the file, what had to be adjusted, and whether its format states no paint.
fn read(name: &str, payload: &str) -> Result<(SemioDrawingSnapshot, Vec<Notice>, bool), DrawingImportRefusal> {
    let bytes = bytes_of(payload)?;
    let format = format_of(name, &bytes).ok_or(DrawingImportRefusal::UnknownFormat)?;
    let unreadable = DrawingImportRefusal::Unreadable;
    let mut notices = Vec::new();
    let drawing = match format {
        "svg" | "dwg" => {
            let format = if format == "svg" { SemioDrawingFormat::Svg } else { SemioDrawingFormat::Dwg };
            let Noticed { value, notices: found } = semio_s_artifact_stdio_semio_drawing_import::decode_drawing(&bytes, format).map_err(unreadable)?;
            notices = found;
            value
        }
        "dxf" => {
            let document = semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document(&String::from_utf8_lossy(&bytes)).map_err(|error| unreadable(error.to_string()))?;
            let drawing = semio_s_artifact_stdio_semio_drawing_import::deserializers::artifacts::dxf::v_r12::any::drawing_from_dxf(&document, DrawingAxis::Page);
            let drawn: usize = drawing.layers.iter().map(|layer| count(&layer.root) - 1).sum();
            if drawn < document.entities.len() {
                note(&mut notices, "dxf-entities-left-out", "Block references and unsupported DXF entities are left out.", "Blockreferenzen und nicht unterstützte DXF-Elemente werden weggelassen.");
            }
            drawing
        }
        _ => {
            note(&mut notices, "pdf-text-only", "Only the text of a PDF page is read.", "Von einer PDF-Seite wird nur der Text gelesen.");
            semio_s_artifact_stdio_semio_drawing_pdf_import::decode_drawing_pdf(&bytes).map_err(unreadable)?
        }
    };
    Ok((drawing, notices, matches!(format, "dxf" | "dwg")))
}

fn number(value: f64, digits: i32) -> String {
    if value == 0.0 || !value.is_finite() {
        return "0".into();
    }
    let shift = digits - 1 - value.abs().log10().floor() as i32;
    let factor = 10f64.powi(shift.abs());
    let rounded = if shift >= 0 { (value * factor).round() / factor } else { (value / factor).round() * factor };
    format!("{}", rounded + 0.0)
}

fn numbers(values: &[f64], digits: i32) -> String {
    let mut out = String::from("[");
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&number(*value, digits));
    }
    out.push(']');
    out
}

fn quoted(text: &str) -> String {
    semio_framework_pack_json::to_json_string(&text.to_string())
}

/// ✏️ SVG path data of `segments`; `None` when nothing would be drawn.
fn path_data(segments: &[PathSegment], digits: i32) -> Option<String> {
    let mut data = String::new();
    let mut drawn = 0;
    let mut open = false;
    let n = |value: f64| number(value, digits);
    for segment in segments {
        let end = match segment {
            PathSegment::MoveTo { to } | PathSegment::LineTo { to } | PathSegment::CubicTo { to, .. } | PathSegment::QuadTo { to, .. } | PathSegment::ArcTo { to, .. } => Some(to),
            PathSegment::Close => None,
        };
        if end.is_some_and(|to| !to.x.is_finite() || !to.y.is_finite()) || (!open && end.is_none()) {
            continue;
        }
        if !open {
            let to = end?;
            let _ = write!(data, "M{} {}", n(to.x), n(to.y));
            open = true;
            if matches!(segment, PathSegment::MoveTo { .. }) {
                continue;
            }
        }
        drawn += 1;
        let _ = match segment {
            PathSegment::MoveTo { to } => write!(data, "M{} {}", n(to.x), n(to.y)),
            PathSegment::LineTo { to } => write!(data, "L{} {}", n(to.x), n(to.y)),
            PathSegment::CubicTo { c1, c2, to } => write!(data, "C{} {} {} {} {} {}", n(c1.x), n(c1.y), n(c2.x), n(c2.y), n(to.x), n(to.y)),
            PathSegment::QuadTo { c, to } => write!(data, "Q{} {} {} {}", n(c.x), n(c.y), n(to.x), n(to.y)),
            PathSegment::ArcTo { rx, ry, x_rotation, large_arc, sweep, to } => write!(data, "A{} {} {} {} {} {} {}", n(*rx), n(*ry), n(*x_rotation), u8::from(*large_arc), u8::from(*sweep), n(to.x), n(to.y)),
            PathSegment::Close => write!(data, "Z"),
        };
    }
    (drawn > 0).then_some(data)
}

fn matrix_of(transform: &SemioTransform) -> [f64; 6] {
    let angle = 2.0 * transform.rotation.z.atan2(transform.rotation.w);
    let (sin, cos) = angle.sin_cos();
    [cos * transform.scale.x, sin * transform.scale.x, -sin * transform.scale.y, cos * transform.scale.y, transform.translation.x, transform.translation.y]
}

fn rgba(color: SemioRgba) -> [f64; 4] {
    [color.r, color.g, color.b, color.a].map(|channel| f64::from(channel).clamp(0.0, 1.0))
}

fn gradient_of(gradient: &DrawGradient, digits: i32, notices: &mut Vec<Notice>) -> String {
    let DrawingTextAffine { a, b, c, d, e, f } = gradient.transform.unwrap_or(DrawingTextAffine { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 });
    let similar = |x: f64, y: f64| (x - y).abs() <= 1e-6 * (x.abs() + y.abs()).max(1.0);
    if !((similar(a, d) && similar(b, -c)) || (similar(a, -d) && similar(b, c))) {
        note(notices, "gradient-approximated", "A skewed or unevenly scaled gradient is approximated.", "Ein geneigter oder ungleich skalierter Verlauf wird angenähert.");
    }
    let at = |x: f64, y: f64| [a * x + c * y + e, b * x + d * y + f];
    let [x1, y1] = at(gradient.start.x, gradient.start.y);
    let geometry = match gradient.kind {
        DrawGradientKind::Linear => {
            let [x2, y2] = at(gradient.end.x, gradient.end.y);
            format!("\"linear\":{}", numbers(&[x1, y1, x2, y2], digits))
        }
        DrawGradientKind::Radial => format!("\"radial\":{}", numbers(&[x1, y1, gradient.radius * (a * d - b * c).abs().sqrt()], digits)),
    };
    let stops: Vec<String> = gradient.stops.iter().map(|stop| { let [r, g, b, alpha] = rgba(stop.color); numbers(&[stop.offset, r, g, b, alpha], digits) }).collect();
    format!("{{{geometry},\"stops\":[{}]}}", stops.join(","))
}

/// 🖌️ The paint members of one path or text node, each with its leading comma.
fn paint_of(style: Option<&DrawStyle>, text: bool, outline: Option<f64>, digits: i32, notices: &mut Vec<Notice>) -> String {
    let mut out = String::new();
    let Some(style) = style else {
        match outline.filter(|_| !text) {
            Some(width) => {
                note(notices, "default-outline", "The file states no paint: lines are drawn thin and black.", "Die Datei nennt keine Darstellung: Linien werden dünn und schwarz gezeichnet.");
                let _ = write!(out, ",\"stroke\":{{\"color\":[0,0,0,1],\"width\":{}}}", number(width, digits));
            }
            None => out.push_str(",\"fill\":{\"color\":[0,0,0,1]}"),
        }
        return out;
    };
    let paint = style.paint.clone().unwrap_or_default();
    if let Some(gradient) = &paint.gradient {
        let _ = write!(out, ",\"fill\":{}", gradient_of(gradient, digits, notices));
    } else if let Some(fill) = style.fill {
        let _ = write!(out, ",\"fill\":{{\"color\":{}}}", numbers(&rgba(fill), digits));
    }
    match paint.fill_rule {
        Some(DrawFillRule::Evenodd) => out.push_str(",\"rule\":\"evenodd\""),
        Some(DrawFillRule::Nonzero) => out.push_str(",\"rule\":\"nonzero\""),
        None => {}
    }
    if let Some(color) = style.stroke {
        let width = style.stroke_width.unwrap_or(1.0).max(0.0);
        let _ = write!(out, ",\"stroke\":{{\"color\":{},\"width\":{}", numbers(&rgba(color), digits), number(width, digits));
        match paint.cap {
            Some(DrawLineCap::Round) => out.push_str(",\"cap\":\"round\""),
            Some(DrawLineCap::Square) => out.push_str(",\"cap\":\"square\""),
            _ => {}
        }
        match paint.join {
            Some(DrawLineJoin::Round) => out.push_str(",\"join\":\"round\""),
            Some(DrawLineJoin::Bevel) => out.push_str(",\"join\":\"bevel\""),
            _ => {}
        }
        if let Some(miter) = paint.miter_limit.filter(|miter| *miter != 4.0) {
            let _ = write!(out, ",\"miter\":{}", number(miter.max(1.0), digits));
        }
        if paint.dash.iter().any(|length| *length > 0.0) {
            let _ = write!(out, ",\"dash\":{}", numbers(&paint.dash.iter().map(|length| length.max(0.0)).collect::<Vec<_>>(), digits));
        }
        out.push('}');
    }
    if let Some(opacity) = style.opacity {
        let _ = write!(out, ",\"opacity\":{}", number(f64::from(opacity).clamp(0.0, 1.0), digits));
    }
    if let Some(data) = path_data(&paint.clip, digits) {
        let _ = write!(out, ",\"clip\":{}", quoted(&data));
    }
    out
}

/// 🔠️ The size and family a text is painted with.
fn lettering(metadata: Option<&DrawingSourceTextMetadata>, notices: &mut Vec<Notice>) -> (f64, &'static str) {
    let stated = metadata.and_then(|metadata| metadata.family.as_ref());
    let family = stated.and_then(|stated| FAMILIES.into_iter().find(|family| *family == stated.as_str()));
    if stated.is_some() && family.is_none() {
        note(notices, "font-substituted", "A font is replaced by Anta.", "Eine Schrift wird durch Anta ersetzt.");
    }
    let size = metadata.and_then(|metadata| metadata.size.as_ref()).map(|size| {
        size.as_unitless().or_else(|| size.as_expression().and_then(|text| text.trim().trim_end_matches("px").parse().ok())).unwrap_or_else(|| {
            note(notices, "text-size-defaulted", "A text size that is no number is read as 16.", "Eine Schriftgröße, die keine Zahl ist, wird als 16 gelesen.");
            16.0
        })
    });
    (size.unwrap_or(16.0), family.unwrap_or("Anta"))
}

/// 🧭️ The longest prefix of `line` within `bytes` bytes.
fn clipped(line: &str, bytes: usize) -> &str {
    let mut end = line.len().min(bytes);
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    &line[..end]
}

/// 📐️ The bytes `text` takes in an evaluation request.
fn wire(text: &str) -> usize {
    text.len() + 3 * text.bytes().filter(|byte| matches!(byte, b'"' | b'\\')).count()
}

/// 📤️ The scene of one drawing, written node by node into parts.
struct SceneWriter {
    out: String,
    parts: Vec<String>,
    wire: usize,
    painted: bool,
    oversized: usize,
    stack: Vec<(std::vec::IntoIter<DrawNode>, String)>,
    styles: BTreeMap<String, DrawStyle>,
    outline: Option<f64>,
    digits: i32,
    total: usize,
    written: usize,
}

fn count(node: &DrawNode) -> usize {
    match node {
        DrawNode::Group { children, .. } => 1 + children.iter().map(count).sum::<usize>(),
        _ => 1,
    }
}

impl SceneWriter {
    fn new(drawing: SemioDrawingSnapshot, cad: bool, digits: i32, notices: &mut Vec<Notice>) -> Self {
        let mut roots = Vec::new();
        for layer in drawing.layers {
            if layer.visible {
                roots.push(layer.root);
            } else {
                note(notices, "hidden-layer", "Hidden layers are left out.", "Ausgeblendete Ebenen werden weggelassen.");
            }
        }
        let extent = drawing.canvas.width.max(drawing.canvas.height);
        let outline = cad.then(|| if extent.is_finite() && extent > 0.0 { extent / 500.0 } else { 1.0 });
        let total = roots.iter().map(count).sum();
        let styles = drawing.styles.into_iter().map(|style| (style.name.clone(), style)).collect();
        let mut writer = Self { out: SCENE_OPEN.into(), parts: Vec::new(), wire: wire(SCENE_OPEN), painted: false, oversized: 0, stack: vec![(roots.into_iter(), "]}".into())], styles, outline, digits, total, written: 0 };
        if let Some(background) = drawing.canvas.background {
            let (w, h) = (number(drawing.canvas.width, digits), number(drawing.canvas.height, digits));
            writer.shape(&format!("{{\"path\":\"M0 0L{w} 0L{w} {h}L0 {h}Z\",\"fill\":{{\"color\":{}}}}}", numbers(&rgba(background), digits)));
        }
        writer
    }

    fn append(&mut self, item: &str) {
        if !self.out.ends_with('[') {
            self.out.push(',');
            self.wire += 1;
        }
        self.out.push_str(item);
        self.wire += wire(item);
    }

    fn closing(&self) -> usize {
        self.stack.iter().map(|(_, close)| wire(close)).sum()
    }

    /// ✂️ Appends one shape, first starting a new part when this one is full.
    fn shape(&mut self, item: &str) {
        let needed = wire(item) + 1 + self.closing();
        if self.painted && self.wire + needed > PART_MAXIMUM_WIRE_BYTES {
            let mut full = std::mem::replace(&mut self.out, SCENE_OPEN.into());
            self.stack.iter().rev().for_each(|(_, close)| full.push_str(close));
            self.parts.push(full);
            (1..self.stack.len()).for_each(|_| self.out.push_str(GROUP_OPEN));
            self.wire = wire(&self.out);
        }
        self.append(item);
        self.painted = true;
        let taken = self.wire + self.closing();
        if taken > PART_MAXIMUM_WIRE_BYTES {
            self.oversized = self.oversized.max(taken);
        }
    }

    fn bytes(&self) -> usize {
        self.parts.iter().map(String::len).sum::<usize>() + self.out.len()
    }

    fn overflows(&self) -> bool {
        self.oversized > 0 || self.parts.len() >= PARTS_MAXIMUM || self.bytes() > SCENE_MAXIMUM_BYTES
    }

    fn write(&mut self, node: DrawNode, notices: &mut Vec<Notice>) {
        let digits = self.digits;
        match node {
            DrawNode::Group { transform, children } => {
                self.append(GROUP_OPEN);
                let matrix = matrix_of(&transform);
                let close = if matrix == [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] { "]}".to_string() } else { format!("],\"matrix\":{}}}", numbers(&matrix, digits)) };
                self.stack.push((children.into_iter(), close));
            }
            DrawNode::Path { segments, style } => {
                let Some(data) = path_data(&segments, digits) else { return };
                let paint = paint_of(style.as_ref().and_then(|name| self.styles.get(name)), false, self.outline, digits, notices);
                self.shape(&format!("{{\"path\":{}{paint}}}", quoted(&data)));
            }
            DrawNode::Text { value, at, style, metadata } => {
                let (size, family) = lettering(metadata.as_ref(), notices);
                if !(size > 0.0 && size.is_finite() && at.x.is_finite() && at.y.is_finite()) {
                    note(notices, "text-left-out", "A text without a position or size is left out.", "Ein Text ohne Position oder Größe wird weggelassen.");
                    return;
                }
                let paint = paint_of(style.as_ref().and_then(|name| self.styles.get(name)), true, self.outline, digits, notices);
                let matrix = metadata.and_then(|metadata| metadata.transform).map_or_else(String::new, |m| format!(",\"matrix\":{}", numbers(&[m.a, m.b, m.c, m.d, m.e, m.f], digits)));
                for (index, line) in value.lines().enumerate().filter(|(_, line)| !line.is_empty()) {
                    let content = clipped(line, 4096);
                    if content.len() < line.len() {
                        note(notices, "text-shortened", "A very long line of text is shortened.", "Eine sehr lange Textzeile wird gekürzt.");
                    }
                    let y = at.y + index as f64 * size * 1.2;
                    self.shape(&format!("{{\"text\":{},\"at\":{},\"size\":{},\"family\":{}{paint}{matrix}}}", quoted(content), numbers(&[at.x, y], digits), number(size, digits), quoted(family)));
                }
            }
            DrawNode::Image { .. } => note(notices, "image-left-out", "Raster images are left out.", "Rasterbilder werden weggelassen."),
        }
    }

    /// 🪜️ Writes at most [`STEP_NODES`] nodes; `true` once the scene is closed.
    fn step(&mut self, notices: &mut Vec<Notice>) -> bool {
        for _ in 0..STEP_NODES {
            let Some((nodes, _)) = self.stack.last_mut() else { return true };
            match nodes.next() {
                Some(node) => {
                    self.written += 1;
                    self.write(node, notices);
                }
                None => {
                    if let Some((_, close)) = self.stack.pop() {
                        self.out.push_str(&close);
                        self.wire += wire(&close);
                    }
                }
            }
        }
        self.stack.is_empty()
    }
}

/// 🚶️ One import, advanced step by step; dropping it cancels it.
pub struct DrawingImport {
    name: String,
    payload: String,
    attempt: usize,
    writer: Option<SceneWriter>,
    notices: Vec<Notice>,
}

impl DrawingImport {
    pub fn new(name: &str, payload: &str) -> Self {
        Self { name: name.into(), payload: payload.into(), attempt: 0, writer: None, notices: Vec::new() }
    }

    /// 📊️ Nodes written and nodes of the drawing; both zero while the file is being read.
    pub fn progress(&self) -> (usize, usize) {
        self.writer.as_ref().map_or((0, 0), |writer| (writer.written, writer.total))
    }

    /// 🪜️ One step: reads the file whole, or writes some nodes; the scene parts and their adjustments once complete.
    pub fn step(&mut self) -> Result<Option<Noticed<Vec<String>>>, DrawingImportRefusal> {
        let Some(writer) = self.writer.as_mut() else {
            let (drawing, notices, cad) = read(&self.name, &self.payload)?;
            self.notices = notices;
            if self.attempt > 0 {
                note(&mut self.notices, "precision-reduced", "Coordinates are rounded so the drawing fits into the document.", "Koordinaten werden gerundet, damit die Zeichnung in das Dokument passt.");
            }
            self.writer = Some(SceneWriter::new(drawing, cad, DIGITS[self.attempt], &mut self.notices));
            return Ok(None);
        };
        let done = writer.step(&mut self.notices);
        if self.attempt + 1 < DIGITS.len() && writer.overflows() {
            self.writer = None;
            self.attempt += 1;
            return Ok(None);
        }
        if !done {
            return Ok(None);
        }
        let mut parts = std::mem::take(&mut writer.parts);
        if writer.painted {
            parts.push(std::mem::take(&mut writer.out));
        }
        if parts.is_empty() {
            return Err(DrawingImportRefusal::Empty);
        }
        if writer.oversized > 0 {
            return Err(DrawingImportRefusal::ShapeTooLarge { shape_bytes: writer.oversized });
        }
        let scene_bytes = parts.iter().map(String::len).sum();
        if parts.len() > PARTS_MAXIMUM || scene_bytes > SCENE_MAXIMUM_BYTES {
            return Err(DrawingImportRefusal::TooLarge { scene_bytes, parts: parts.len() });
        }
        if parts.len() > 1 {
            note(&mut self.notices, "split", "A large drawing is added as several sources. Combining all of them again may be more than one evaluation takes.", "Eine große Zeichnung wird als mehrere Quellen eingefügt. Alle wieder zusammenzuführen kann mehr sein, als eine Auswertung aufnimmt.");
        }
        Ok(Some(Noticed { value: parts, notices: std::mem::take(&mut self.notices) }))
    }
}

/// 🌱️ The leaves that add `scenes` to the graph as sources below what is there: per part the note, the node painting it,
/// the wire.
pub fn drawing_source_leaves(graph: &FlowHostSnapshot, scenes: Vec<String>) -> Vec<Generation2dMutation> {
    let taken = |id: &str| graph.widgets.iter().any(|widget| widget_id(widget) == id);
    let top = graph.layout.iter().map(|(_, layout)| layout.y + 160.0).fold(120.0, f64::max);
    let mut leaves = Vec::with_capacity(scenes.len() * 5);
    let mut index = 0usize;
    for (part, scene) in scenes.into_iter().enumerate() {
        index += 1;
        while taken(&format!("drawing-file-{index}")) || taken(&format!("drawing-{index}")) {
            index += 1;
        }
        let (file, painted) = (format!("drawing-file-{index}"), format!("drawing-{index}"));
        let (at, y) = (graph.widgets.len() + 2 * part, top + 160.0 * part as f64);
        let note = Widget::InputNote { id: file.clone(), text: scene };
        let node = Widget::Neuron { id: painted.clone(), neuron_kind: "draw.io.scene".into(), params: semio_os_flow::neural::Dictionary::new(), input_ports: Vec::new(), output_ports: Vec::new(), preview: true };
        let wire = SynapseSpec { id: format!("{file}-{painted}"), from: file.clone(), to: painted.clone(), from_port: "text".into(), to_port: "scene".into() };
        leaves.extend([create_widget(at, note), create_widget(at + 1, node), move_widget(file, WidgetLayout { x: 120.0, y }), move_widget(painted, WidgetLayout { x: 420.0, y }), connect_synapse(graph.synapses.len() + part, wire)]);
    }
    leaves
}
