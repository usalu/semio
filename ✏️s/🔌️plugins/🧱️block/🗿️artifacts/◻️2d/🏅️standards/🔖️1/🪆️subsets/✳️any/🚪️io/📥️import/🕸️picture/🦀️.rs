//! 📥️ A drawing read back into a node kind: the largest circle or rectangle is its presentation, the small circles are handle
//! templates placed by angle and distance from its centre, texts name the node kind and the handle kinds, and everything else is named.

use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_block_2d_io_write::picture::{DRAWING_SCALE, HANDLE_MARKER_RADIUS};
use semio_s_artifact_block_2d_model::{Block2dHandleKind, Block2dHandleTemplate, Block2dSnapshot};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::decode_pdf;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::drawing::pdf_drawing;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::{PdfOp, PdfPage, PdfSnapshot};
use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{compose_affine, flatten, semio_transform_affine, transform_point, Affine};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_drawing_import::decode_drawing;

/// 🗃️ The picture formats a node kind is read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureFormat {
    Svg,
    Dxf,
    Dwg,
    Pdf,
}

impl PictureFormat {
    /// 🔎️ The format a file name asks for, by extension.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.rsplit_once('.')?.1.to_ascii_lowercase().as_str() {
            "svg" => Some(Self::Svg),
            "dxf" => Some(Self::Dxf),
            "dwg" => Some(Self::Dwg),
            "pdf" => Some(Self::Pdf),
            _ => None,
        }
    }
}

const TEXT_ADVANCE: f64 = 6.0;
const TEXT_RISE: f64 = 4.0;
const LABEL_REACH: f64 = 2.0;

#[derive(Default)]
struct Trace {
    page: [f64; 2],
    shapes: Vec<(Vec<[f64; 2]>, bool)>,
    texts: Vec<([f64; 2], String)>,
    images: usize,
    pages: usize,
}

impl Trace {
    fn text(&mut self, at: [f64; 2], value: &str) {
        if !value.trim().is_empty() {
            self.texts.push(([at[0] + value.chars().count() as f64 * TEXT_ADVANCE / 2.0, at[1] - TEXT_RISE], value.to_string()));
        }
    }

    fn node(&mut self, node: &DrawNode, matrix: Affine) {
        match node {
            DrawNode::Path { segments, .. } => {
                for subpath in flatten(segments, 4.0) {
                    self.shapes.push((subpath.points.iter().map(|point| transform_point(&matrix, *point)).collect(), subpath.closed));
                }
            }
            DrawNode::Text { value, at, .. } => self.text(transform_point(&matrix, [at.x, at.y]), value),
            DrawNode::Group { transform, children } => {
                let matrix = compose_affine(&matrix, &semio_transform_affine(transform));
                for child in children {
                    self.node(child, matrix);
                }
            }
            DrawNode::Image { .. } => self.images += 1,
        }
    }
}

fn trace_drawing(drawing: &SemioDrawingSnapshot) -> Trace {
    let mut trace = Trace { page: [drawing.canvas.width, drawing.canvas.height], pages: 1, ..Trace::default() };
    for layer in drawing.layers.iter().filter(|layer| layer.visible) {
        trace.node(&layer.root, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
    }
    trace
}

/// 🔤️ The texts of an unrotated page with their baseline starts, y down from the top of the page.
fn pdf_texts(page: &PdfPage, height: f64, trace: &mut Trace) {
    let [x0, y0, x1, y1] = page.crop_box.unwrap_or(page.media_box);
    let unit = page.user_unit.filter(|unit| *unit > 0.0).unwrap_or(1.0);
    let shown = [unit, 0.0, 0.0, unit, -x0.min(x1) * unit, -y0.min(y1) * unit];
    let (mut ctm, mut saved) = ([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], Vec::new());
    let (mut line, mut matrix) = (ctm, ctm);
    for op in page.content.iter() {
        match op {
            PdfOp::Save => saved.push(ctm),
            PdfOp::Restore => ctm = saved.pop().unwrap_or(ctm),
            PdfOp::Transform { matrix } => ctm = compose_affine(&ctm, matrix),
            PdfOp::BeginText => (line, matrix) = ([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]),
            PdfOp::SetTextMatrix { matrix: set } => (line, matrix) = (*set, *set),
            PdfOp::MoveText { tx, ty } | PdfOp::MoveTextSetLeading { tx, ty } => {
                line = compose_affine(&line, &[1.0, 0.0, 0.0, 1.0, *tx, *ty]);
                matrix = line;
            }
            PdfOp::ShowText { .. } | PdfOp::ShowTextArray { .. } => {
                let mut probe = PdfPage::default();
                probe.content = vec![op.clone()].into();
                let [x, y] = transform_point(&compose_affine(&shown, &compose_affine(&ctm, &matrix)), [0.0, 0.0]);
                trace.text([x, height - y], probe.text().trim());
            }
            _ => {}
        }
    }
}

fn trace_pdf(snapshot: &PdfSnapshot) -> Result<Trace, String> {
    let page = snapshot.pages.iter().next().ok_or("the file has no page")?;
    let [x0, y0, x1, y1] = page.crop_box.unwrap_or(page.media_box);
    let unit = page.user_unit.filter(|unit| *unit > 0.0).unwrap_or(1.0);
    let (width, height) = ((x1 - x0).abs() * unit, (y1 - y0).abs() * unit);
    let drawing = pdf_drawing(snapshot, 0)?;
    let mut trace = Trace { page: [width, height], images: drawing.images, pages: snapshot.pages.iter().count(), ..Trace::default() };
    for path in drawing.layers.values().flatten() {
        let mut points: Vec<[f64; 2]> = path.points.iter().map(|[x, y]| [*x, height - *y]).collect();
        if path.closed {
            points.extend(points.first().copied());
        }
        trace.shapes.push((points, path.closed));
    }
    if page.rotate.rem_euclid(360) == 0 {
        pdf_texts(page, height, &mut trace);
    }
    Ok(trace)
}

#[derive(Clone, Copy)]
struct Outline {
    centre: [f64; 2],
    half: [f64; 2],
    circle: bool,
}

/// ⭕️ The least-squares circle through `points`, when they all lie on it.
fn circle(points: &[[f64; 2]]) -> Option<Outline> {
    if points.len() < 12 {
        return None;
    }
    let count = points.len() as f64;
    let mean = points.iter().fold([0.0; 2], |sum, point| [sum[0] + point[0] / count, sum[1] + point[1] / count]);
    let [mut uu, mut uv, mut vv, mut uz, mut vz] = [0.0; 5];
    for point in points {
        let (u, v) = (point[0] - mean[0], point[1] - mean[1]);
        let z = u * u + v * v;
        (uu, uv, vv, uz, vz) = (uu + u * u, uv + u * v, vv + v * v, uz + u * z, vz + v * z);
    }
    let determinant = 2.0 * (uu * vv - uv * uv);
    if determinant.abs() < 1e-12 {
        return None;
    }
    let (a, b) = ((uz * vv - vz * uv) / determinant, (vz * uu - uz * uv) / determinant);
    let radius = (a * a + b * b + (uu + vv) / count).sqrt();
    let centre = [mean[0] + a, mean[1] + b];
    points.iter().all(|point| ((point[0] - centre[0]).hypot(point[1] - centre[1]) - radius).abs() <= radius * 5e-3 + 1e-3).then_some(Outline { centre, half: [radius, radius], circle: true })
}

/// ✂️ `points` without repeats and, on a closed path, without the points that only continue a straight side.
fn corners(points: &[[f64; 2]], closed: bool) -> Vec<[f64; 2]> {
    let same = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) <= 1e-3;
    let mut kept: Vec<[f64; 2]> = Vec::new();
    for point in points {
        if !kept.last().is_some_and(|last| same(*last, *point)) {
            kept.push(*point);
        }
    }
    if closed && kept.len() > 1 && same(kept[0], kept[kept.len() - 1]) {
        kept.pop();
    }
    let mut at = 0;
    while at < kept.len() && kept.len() > 2 && (closed || (at > 0 && at + 1 < kept.len())) {
        let (before, here, after) = (kept[(at + kept.len() - 1) % kept.len()], kept[at], kept[(at + 1) % kept.len()]);
        let cross = (here[0] - before[0]) * (after[1] - before[1]) - (here[1] - before[1]) * (after[0] - before[0]);
        if cross.abs() <= 1e-3 * (after[0] - before[0]).hypot(after[1] - before[1]) {
            kept.remove(at);
        } else {
            at += 1;
        }
    }
    kept
}

fn rectangle(points: &[[f64; 2]]) -> Option<Outline> {
    if points.len() != 4 {
        return None;
    }
    let axis_aligned = (0..4).all(|at| {
        let (from, to) = (points[at], points[(at + 1) % 4]);
        (from[0] - to[0]).abs() <= 1e-3 || (from[1] - to[1]).abs() <= 1e-3
    });
    let (low, high) = points.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(low, high), point| ([low[0].min(point[0]), low[1].min(point[1])], [high[0].max(point[0]), high[1].max(point[1])]));
    axis_aligned.then_some(Outline { centre: [(low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0], half: [(high[0] - low[0]) / 2.0, (high[1] - low[1]) / 2.0], circle: false })
}

fn tidy(value: f64) -> f64 {
    let rounded = (value * 1e6).round() / 1e6;
    if rounded == 0.0 { 0.0 } else { rounded }
}

fn notice(code: &str, count: usize, en: &str, de: &str) -> Option<Notice> {
    let count_text = count.to_string();
    (count > 0).then(|| Notice::new(&format!("block2d.import.{code}"), &[("count", count_text.clone())], en.replace("{count}", &count_text), de.replace("{count}", &count_text)))
}

fn node_kind(trace: Trace, base: &Block2dSnapshot) -> Result<Noticed<Block2dSnapshot>, String> {
    let frame = [trace.page[0] / 2.0, trace.page[1] / 2.0];
    let (mut outlines, mut others) = (Vec::new(), 0usize);
    for (points, closed) in &trace.shapes {
        let closed = *closed || (points.len() > 2 && (points[0][0] - points[points.len() - 1][0]).hypot(points[0][1] - points[points.len() - 1][1]) <= 1e-3);
        match closed.then(|| rectangle(&corners(points, true)).or_else(|| circle(points))).flatten() {
            Some(found) if !found.circle && (0..2).all(|axis| (found.centre[axis] - frame[axis]).abs() <= 0.5 && (found.half[axis] - frame[axis]).abs() <= 0.5) => {}
            Some(found) => outlines.push(found),
            None => others += 1,
        }
    }
    let area = |outline: &Outline| outline.half[0] * outline.half[1];
    let main_at = (0..outlines.len()).max_by(|a, b| area(&outlines[*a]).total_cmp(&area(&outlines[*b]))).ok_or("no circle or rectangle was found")?;
    let main = outlines.remove(main_at);
    let marker = (HANDLE_MARKER_RADIUS * 1.5).max(main.half[0].min(main.half[1]) * 0.2);
    let (handles, rest): (Vec<Outline>, Vec<Outline>) = outlines.into_iter().partition(|outline| outline.circle && outline.half[0] <= marker);
    others += rest.len();
    let mut texts = trace.texts;
    let mut take = |centre: [f64; 2]| {
        let found = texts.iter().enumerate().map(|(at, (position, _))| (at, (position[0] - centre[0]).hypot(position[1] - centre[1]))).filter(|(_, distance)| *distance <= LABEL_REACH).min_by(|a, b| a.1.total_cmp(&b.1));
        found.map(|(at, _)| texts.remove(at).1)
    };
    let mut document = base.clone();
    if let Some(label) = take(main.centre) {
        if document.node_kind.label != label && document.node_kind.name != label {
            document.node_kind.label = label;
        }
    }
    let presentation = &mut document.presentation;
    if main.circle {
        presentation.shape = Some("circle".into());
        presentation.radius = Some(tidy(main.half[0] / DRAWING_SCALE));
        presentation.width = None;
        presentation.height = None;
    } else {
        presentation.shape = Some("rectangle".into());
        presentation.radius = None;
        presentation.width = Some(tidy(main.half[0] * 2.0 / DRAWING_SCALE));
        presentation.height = Some(tidy(main.half[1] * 2.0 / DRAWING_SCALE));
    }
    document.handles = Vec::with_capacity(handles.len());
    for (number, found) in handles.iter().enumerate() {
        let (dx, dy) = (found.centre[0] - main.centre[0], found.centre[1] - main.centre[1]);
        let kind = take(found.centre).unwrap_or_else(|| "handle".to_string());
        if !document.handle_kinds.iter().any(|known| known.id == kind) {
            document.handle_kinds.push(Block2dHandleKind { id: kind.clone(), name: kind.clone(), label: kind.clone(), color: "#888888".into(), default_wire_kind: String::new() });
        }
        document.handles.push(Block2dHandleTemplate { id: format!("h{number}"), handle_kind: kind, angle: tidy(dy.atan2(dx)), radius: tidy(dx.hypot(dy) / DRAWING_SCALE) });
    }
    let notices = [
        notice("shapes-skipped", others, "{count} shapes that are neither the node outline nor a handle circle were left out.", "{count} Formen, die weder Knotenumriss noch Anschlusskreis sind, wurden weggelassen."),
        notice("texts-skipped", texts.len(), "{count} texts that label nothing were left out.", "{count} Texte ohne Bezug wurden weggelassen."),
        notice("images-skipped", trace.images, "{count} images were left out.", "{count} Bilder wurden weggelassen."),
        notice("pages-skipped", trace.pages.saturating_sub(1), "{count} further pages were left out.", "{count} weitere Seiten wurden weggelassen."),
    ]
    .into_iter()
    .flatten()
    .collect();
    Ok(Noticed { value: document, notices })
}

/// 📥️ `bytes` in `format` applied to `base`: its presentation and handles are replaced, everything a drawing cannot hold is kept.
pub fn read_picture(bytes: &[u8], format: PictureFormat, base: &Block2dSnapshot) -> Result<Noticed<Block2dSnapshot>, String> {
    let drawing = |format| -> Result<Noticed<Trace>, String> { Ok(decode_drawing(bytes, format)?.map(|drawing| trace_drawing(&drawing))) };
    let trace = match format {
        PictureFormat::Svg => drawing(SemioDrawingFormat::Svg),
        PictureFormat::Dxf => drawing(SemioDrawingFormat::Dxf),
        PictureFormat::Dwg => drawing(SemioDrawingFormat::Dwg),
        PictureFormat::Pdf => decode_pdf(bytes).map_err(|error| error.to_string()).and_then(|snapshot| trace_pdf(&snapshot)).map(Noticed::plain),
    }?;
    let mut read = node_kind(trace.value, base)?;
    read.notices.splice(0..0, trace.notices);
    Ok(read)
}
