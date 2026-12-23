//! 📥️ puzzle2d ← svg, dxf, dwg, pdf: a node-link picture read back as a board. The shared stdio codecs read the file; this module recognises
//! circles and rectangles as nodes, two-point lines joining two nodes as edges, texts as labels and rectangles enclosing other shapes as
//! target regions, and names everything it could not map.
use crate::Puzzle2dSnapshot;
use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_framework_diagnostic::{TextError, TextSpan};
use semio_framework_value::ValueRefusalKind;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::decode_pdf;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::drawing::pdf_drawing;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::{PdfOp, PdfPage, PdfSnapshot};
use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{compose_affine, flatten, semio_transform_affine, transform_point, Affine};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_drawing_import::decode_drawing;
use serde_json::{json, Value};

/// 🗃️ The picture formats a board is read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardFormat {
    Svg,
    Dxf,
    Dwg,
    Pdf,
}

impl BoardFormat {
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
const REGION_LABEL_DROP: f64 = 12.0;
const LINK_REACH: f64 = 2.0;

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

impl Outline {
    fn contains(&self, other: &Outline) -> bool {
        (0..2).all(|axis| (other.centre[axis] - self.centre[axis]).abs() + other.half[axis] <= self.half[axis] + 1e-6)
    }

    fn holds(&self, point: [f64; 2]) -> bool {
        (0..2).all(|axis| (point[axis] - self.centre[axis]).abs() <= self.half[axis])
    }

    /// 📏️ Signed distance to the outline, negative inside.
    fn distance(&self, point: [f64; 2]) -> f64 {
        let (dx, dy) = (point[0] - self.centre[0], point[1] - self.centre[1]);
        if self.circle {
            return dx.hypot(dy) - self.half[0];
        }
        let (ox, oy) = (dx.abs() - self.half[0], dy.abs() - self.half[1]);
        ox.max(0.0).hypot(oy.max(0.0)) + ox.max(oy).min(0.0)
    }

    fn near(&self, point: [f64; 2], target: [f64; 2]) -> bool {
        (point[0] - target[0]).hypot(point[1] - target[1]) <= LINK_REACH
    }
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
    (count > 0).then(|| Notice::new(&format!("puzzle2d.import.{code}"), &[("count", count_text.clone())], en.replace("{count}", &count_text), de.replace("{count}", &count_text)))
}

fn board(trace: Trace) -> Result<Noticed<Puzzle2dSnapshot>, String> {
    let page_frame = Outline { centre: [trace.page[0] / 2.0, trace.page[1] / 2.0], half: [trace.page[0] / 2.0, trace.page[1] / 2.0], circle: false };
    let (mut outlines, mut lines, mut others) = (Vec::new(), Vec::new(), 0usize);
    for (points, closed) in &trace.shapes {
        let closed = *closed || (points.len() > 2 && (points[0][0] - points[points.len() - 1][0]).hypot(points[0][1] - points[points.len() - 1][1]) <= 1e-3);
        let kept = corners(points, closed);
        if closed {
            match rectangle(&kept).or_else(|| circle(points)) {
                Some(found) if !found.circle && (0..2).all(|axis| (found.centre[axis] - page_frame.centre[axis]).abs() <= 0.5 && (found.half[axis] - page_frame.half[axis]).abs() <= 0.5) => {}
                Some(found) => outlines.push(found),
                None => others += 1,
            }
        } else if kept.len() == 2 {
            lines.push([kept[0], kept[1]]);
        } else {
            others += 1;
        }
    }
    let top_label = |frame: &Outline| [frame.centre[0], frame.centre[1] - frame.half[1] + REGION_LABEL_DROP];
    let is_region: Vec<bool> = outlines
        .iter()
        .enumerate()
        .map(|(at, outline)| {
            !outline.circle
                && (outlines.iter().enumerate().any(|(other, inner)| other != at && outline.contains(inner) && (inner.half[0] < outline.half[0] || inner.half[1] < outline.half[1]))
                    || (trace.texts.iter().any(|(centre, _)| outline.near(*centre, top_label(outline))) && !trace.texts.iter().any(|(centre, _)| outline.near(*centre, outline.centre))))
        })
        .collect();
    let nodes: Vec<Outline> = outlines.iter().zip(&is_region).filter(|(_, region)| !**region).map(|(outline, _)| *outline).collect();
    let regions: Vec<Outline> = outlines.iter().zip(&is_region).filter(|(_, region)| **region).map(|(outline, _)| *outline).collect();
    let mut node_labels = vec![Vec::<&str>::new(); nodes.len()];
    let mut region_labels = vec![Vec::<&str>::new(); regions.len()];
    let area = |outline: &Outline| outline.half[0] * outline.half[1];
    let smallest = |list: &[Outline], point: [f64; 2]| list.iter().enumerate().filter(|(_, outline)| outline.holds(point)).min_by(|a, b| area(a.1).total_cmp(&area(b.1))).map(|(at, _)| at);
    let mut unmatched = 0;
    for (centre, value) in &trace.texts {
        if let Some(at) = nodes.iter().position(|node| node.near(*centre, node.centre)) {
            node_labels[at].push(value);
        } else if let Some(at) = regions.iter().position(|region| region.near(*centre, top_label(region))) {
            region_labels[at].push(value);
        } else if let Some(at) = smallest(&nodes, *centre) {
            node_labels[at].push(value);
        } else if let Some(at) = smallest(&regions, *centre) {
            region_labels[at].push(value);
        } else {
            unmatched += 1;
        }
    }
    let end = |point: [f64; 2]| nodes.iter().enumerate().filter(|(_, node)| node.distance(point) <= LINK_REACH).min_by(|a, b| a.1.distance(point).abs().total_cmp(&b.1.distance(point).abs())).map(|(at, _)| at);
    let mut handles = vec![Vec::<Value>::new(); nodes.len()];
    let mut edges = Vec::new();
    let mut loose = 0;
    for [from, to] in lines {
        match (end(from), end(to)) {
            (Some(source), Some(target)) if source != target => {
                let mut handle = |node: usize, toward: usize| {
                    let (dx, dy) = (nodes[toward].centre[0] - nodes[node].centre[0], nodes[toward].centre[1] - nodes[node].centre[1]);
                    let angle = if nodes[node].circle { dy.atan2(dx) } else { (-dx).atan2(-dy) };
                    let id = format!("n{}:h{}", node + 1, handles[node].len() + 1);
                    handles[node].push(json!({ "id": id, "angle": tidy(angle) }));
                    id
                };
                let (source, target) = (handle(source, target), handle(target, source));
                edges.push(json!({ "id": format!("e{}", edges.len() + 1), "source": source, "target": target }));
            }
            _ => loose += 1,
        }
    }
    if nodes.is_empty() && regions.is_empty() {
        return Err("no circle or rectangle was found".into());
    }
    let nodes: Vec<Value> = nodes
        .iter()
        .zip(node_labels)
        .zip(handles)
        .enumerate()
        .map(|(at, ((outline, label), handles))| {
            let mut node = json!({ "id": format!("n{}", at + 1), "x": tidy(outline.centre[0]), "y": tidy(outline.centre[1]), "handles": handles });
            if outline.circle {
                node["shape"] = json!("circle");
                node["radius"] = json!(tidy(outline.half[0]));
            } else {
                node["shape"] = json!("rectangle");
                node["width"] = json!(tidy(outline.half[0] * 2.0));
                node["height"] = json!(tidy(outline.half[1] * 2.0));
            }
            if !label.is_empty() {
                node["text"] = json!(label.join(" "));
            }
            node
        })
        .collect();
    let regions: Vec<Value> = regions
        .iter()
        .zip(region_labels)
        .enumerate()
        .map(|(at, (outline, label))| {
            let mut region = json!({ "id": format!("r{}", at + 1), "x": tidy(outline.centre[0] - outline.half[0]), "y": tidy(outline.centre[1] - outline.half[1]), "width": tidy(outline.half[0] * 2.0), "height": tidy(outline.half[1] * 2.0), "hidden": false, "locked": false });
            if !label.is_empty() {
                region["label"] = json!(label.join(" "));
            }
            region
        })
        .collect();
    let document = json!({ "schema": crate::standards::v1::subsets::any::schema::records::PUZZLE_2D_SCHEMA, "camera": { "x": 0, "y": 0, "zoom": 1 }, "nodes": nodes, "edges": edges, "targetRegions": regions, "meta": {} });
    let snapshot: Puzzle2dSnapshot = semio_framework_pack_json::from_json_str(&document.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    let notices = [
        notice("shapes-skipped", others, "{count} shapes that are no circle, rectangle or line were left out.", "{count} Formen, die weder Kreis, Rechteck noch Linie sind, wurden weggelassen."),
        notice("lines-skipped", loose, "{count} lines that do not join two nodes were left out.", "{count} Linien, die keine zwei Knoten verbinden, wurden weggelassen."),
        notice("texts-skipped", unmatched, "{count} texts outside every shape were left out.", "{count} Texte außerhalb aller Formen wurden weggelassen."),
        notice("images-skipped", trace.images, "{count} images were left out.", "{count} Bilder wurden weggelassen."),
        notice("pages-skipped", trace.pages.saturating_sub(1), "{count} further pages were left out.", "{count} weitere Seiten wurden weggelassen."),
    ]
    .into_iter()
    .flatten()
    .collect();
    Ok(Noticed { value: snapshot, notices })
}

/// 📥️ `bytes` in `format` read as a board, with what could not be mapped.
pub fn read_board(bytes: &[u8], format: BoardFormat) -> Result<Noticed<Puzzle2dSnapshot>, TextError> {
    let refuse = |error: String| TextError::new(ValueRefusalKind::InvalidValue, format!("puzzle2d←{format:?}: {error}"), TextSpan::at(1, 1));
    let drawing = |format| -> Result<Noticed<Trace>, String> { Ok(decode_drawing(bytes, format)?.map(|drawing| trace_drawing(&drawing))) };
    let trace = match format {
        BoardFormat::Svg => drawing(SemioDrawingFormat::Svg),
        BoardFormat::Dxf => drawing(SemioDrawingFormat::Dxf),
        BoardFormat::Dwg => drawing(SemioDrawingFormat::Dwg),
        BoardFormat::Pdf => decode_pdf(bytes).map_err(|error| error.to_string()).and_then(|snapshot| trace_pdf(&snapshot)).map(Noticed::plain),
    }
    .map_err(refuse)?;
    let mut read = board(trace.value).map_err(refuse)?;
    read.notices.splice(0..0, trace.notices);
    Ok(read)
}
