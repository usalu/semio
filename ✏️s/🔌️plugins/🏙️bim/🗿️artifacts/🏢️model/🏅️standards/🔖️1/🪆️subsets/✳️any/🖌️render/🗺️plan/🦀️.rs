//! 🗺️ Shared Canvas2d scene of the BIM plan windows: one layer record per `plan-linework` primitive of a storey. Canvas coordinates are the
//! plan coordinates in metres with the y axis mirrored (`canvas = (x, -y)`), so north points up on screen; `canvas_point` and `plan_point` are
//! the only conversions and the editor picks through them. Bulged segments are flattened within `FLATTEN_TOLERANCE`. Stroke widths are world
//! units (metres) because the canvas host scales them with the camera.

use crate::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanKind, PlanLinework, PlanPolyline, PlanRegion, PlanStyle, PlanText, PlanVertex};
use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::view_linework::clip::{clip_ring, clip_segment, Rect};
use semio_framework_2d::PathSegment;
use semio_framework_geometry::bulge::BulgeSeg;
use semio_framework_geometry::Point;
use semio_plugin::{Canvas2dFraming, Canvas2dScene};
use semio_framework_value::{DslValue, ToValue};

//#region 🔖️Constants
/// 📏️ Sagitta of a flattened arc in metres.
pub const FLATTEN_TOLERANCE: f64 = 5e-4;
/// 🔤️ Text height in metres.
pub const TEXT_SIZE: f64 = 0.22;
/// 🔡️ Catalog family used for BIM canvas annotations.
pub const CANVAS_TEXT_FONT_FAMILY: &str = "Anta";
pub const ACCENT: [f64; 4] = [0.95, 0.5, 0.1, 1.0];
const FRAMING_PADDING: f64 = 48.0;
//#endregion 🔖️Constants

//#region 🔖️Coordinates
/// 🧭️ Plan coordinates (x east, y north) to canvas coordinates (y down).
pub fn canvas_point(x: f64, y: f64) -> [f64; 2] {
    [x, -y]
}

/// 🧭️ Canvas coordinates back to plan coordinates.
pub fn plan_point(x: f64, y: f64) -> [f64; 2] {
    [x, -y]
}

/// 📦️ The bounds of a plan as canvas `[x0, y0, x1, y1]`, or `None` for a plan with no primitive.
pub fn canvas_bounds(plan: &PlanLinework) -> Option<[f64; 4]> {
    let empty = plan.regions.is_empty() && plan.polylines.is_empty() && plan.texts.is_empty();
    (!empty).then(|| [plan.bounds.min_x, -plan.bounds.max_y, plan.bounds.max_x, -plan.bounds.min_y])
}
//#endregion 🔖️Coordinates

//#region 🔖️Paths
pub fn ring(vertices: &[PlanVertex], closed: bool) -> Vec<PathSegment> {
    let mut points = flat(vertices, closed);
    if closed && points.len() > 1 && points.first() == points.last() {
        points.pop();
    }
    let mut segments: Vec<PathSegment> = points.iter().enumerate().map(|(index, point)| if index == 0 { PathSegment::Move { to: canvas_point(point[0], point[1]) } } else { PathSegment::Line { to: canvas_point(point[0], point[1]) } }).collect();
    if closed {
        segments.push(PathSegment::Close);
    }
    segments
}
//#endregion 🔖️Paths

//#region 🔖️Clip
fn flat(vertices: &[PlanVertex], closed: bool) -> Vec<[f64; 2]> {
    let Some(first) = vertices.first() else { return Vec::new() };
    let mut points = vec![Point::new(first.x, first.y)];
    let spans = if closed { vertices.len() } else { vertices.len() - 1 };
    for index in 0..spans {
        let (a, b) = (vertices[index], vertices[(index + 1) % vertices.len()]);
        BulgeSeg::new(Point::new(a.x, a.y), Point::new(b.x, b.y), a.bulge).flatten_into(FLATTEN_TOLERANCE, &mut points);
    }
    points.into_iter().map(|point| [point.x, point.y]).collect()
}

fn corners(points: Vec<[f64; 2]>) -> Vec<PlanVertex> {
    points.into_iter().map(|[x, y]| PlanVertex { x, y, bulge: 0.0 }).collect()
}

/// ✂️ The part of a drawing inside `rect` (`[x0, y0, x1, y1]`), as the window of a viewport cuts it: regions and paths are cut at its edges, texts stay when their anchor is inside. A primitive that lies inside stays as it is.
/// @see https://en.wikipedia.org/wiki/Liang%E2%80%93Barsky_algorithm
pub fn clipped(plan: &PlanLinework, rect: [f64; 4]) -> PlanLinework {
    let window = Rect { x0: rect[0], y0: rect[1], x1: rect[2], y1: rect[3] };
    let inside = |vertices: &[PlanVertex]| vertices.iter().all(|vertex| vertex.bulge == 0.0 && window.contains([vertex.x, vertex.y]));
    let ring_in = |vertices: &[PlanVertex]| corners(clip_ring(&flat(vertices, true), &window));
    let regions = plan
        .regions
        .iter()
        .filter_map(|region| {
            if inside(&region.outer) && region.holes.iter().all(|hole| inside(hole)) {
                return Some(region.clone());
            }
            let outer = ring_in(&region.outer);
            let holes = region.holes.iter().map(|hole| ring_in(hole)).filter(|hole| !hole.is_empty()).collect();
            (!outer.is_empty()).then(|| PlanRegion { outer, holes, ..region.clone() })
        })
        .collect();
    let polylines = plan
        .polylines
        .iter()
        .flat_map(|line| {
            if inside(&line.vertices) {
                return vec![line.clone()];
            }
            let mut runs: Vec<Vec<[f64; 2]>> = Vec::new();
            for span in flat(&line.vertices, line.closed).windows(2) {
                let Some((a, b)) = clip_segment(span[0], span[1], &window) else { continue };
                match runs.last_mut().filter(|run| run.last().is_some_and(|last| (last[0] - a[0]).hypot(last[1] - a[1]) < 1e-9)) {
                    Some(run) => run.push(b),
                    None => runs.push(vec![a, b]),
                }
            }
            runs.into_iter().enumerate().map(|(index, run)| PlanPolyline { id: if index == 0 { line.id.clone() } else { format!("{}:{index}", line.id) }, closed: false, vertices: corners(run), ..line.clone() }).collect()
        })
        .collect();
    let texts = plan.texts.iter().filter(|text| window.contains([text.x, text.y])).cloned().collect();
    PlanLinework { regions, polylines, texts, ..plan.clone() }
}
//#endregion 🔖️Clip

//#region 🔖️Colour
/// 🖋️ The semantic inks of the canvas layer contract, resolved by the host against the active theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    Surface,
    Foreground,
    Muted,
    Accent,
    Info,
    Success,
    Warning,
    Danger,
}

impl Ink {
    pub fn role(self) -> &'static str {
        match self {
            Self::Surface => "surface",
            Self::Foreground => "foreground",
            Self::Muted => "muted",
            Self::Accent => "accent",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
        }
    }
}

/// 🎨️ What a canvas record is painted with: a literal colour on printed paper, or a theme ink with its alpha on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Colour {
    Literal([f64; 4]),
    Ink(Ink, f64),
}

impl Colour {
    pub fn alpha(self, alpha: f64) -> Self {
        match self {
            Self::Literal([r, g, b, _]) => Self::Literal([r, g, b, alpha]),
            Self::Ink(ink, _) => Self::Ink(ink, alpha),
        }
    }

    /// 🧾️ The paint entry of a canvas record: `color` channels or an `ink`.
    pub fn entry(self) -> (String, DslValue) {
        match self {
            Self::Literal(channels) => ("color".to_string(), channels.to_vec().to_value()),
            Self::Ink(ink, alpha) => ("ink".to_string(), DslValue::object([("role".to_string(), DslValue::String(ink.role().to_string())), ("alpha".to_string(), DslValue::float(alpha))])),
        }
    }
}

/// 🖨️ Where records are painted: on the themed canvas, or on the white paper of a sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medium {
    Screen,
    Paper,
}
//#endregion 🔖️Colour

//#region 🔖️Paint
struct Paint {
    fill: Option<Colour>,
    stroke: Colour,
    width: f64,
    dash: Vec<f64>,
}

fn paint(kind: PlanKind, style: PlanStyle, filled: bool, selected: bool, medium: Medium) -> Paint {
    let pick = |ink: Ink, alpha: f64, paper: [f64; 4]| match medium {
        Medium::Screen => Colour::Ink(ink, alpha),
        Medium::Paper => Colour::Literal(paper),
    };
    let (fill, stroke, width, dash) = match style {
        PlanStyle::Cut => (pick(Ink::Foreground, 1.0, [0.12, 0.12, 0.14, 1.0]), pick(Ink::Foreground, 1.0, [0.1, 0.1, 0.12, 1.0]), 0.025, Vec::new()),
        PlanStyle::Projection => (pick(Ink::Muted, 0.3, [0.78, 0.78, 0.8, 1.0]), pick(Ink::Muted, 1.0, [0.3, 0.3, 0.34, 1.0]), 0.012, Vec::new()),
        PlanStyle::Hidden => (pick(Ink::Foreground, 0.05, [0.0, 0.0, 0.0, 0.05]), pick(Ink::Muted, 1.0, [0.5, 0.5, 0.55, 1.0]), 0.01, vec![0.12, 0.08]),
        PlanStyle::Annotation => (pick(Ink::Info, 0.12, [0.2, 0.4, 0.7, 0.1]), pick(Ink::Info, 1.0, [0.2, 0.4, 0.7, 1.0]), 0.008, Vec::new()),
    };
    let stroke = if matches!(kind, PlanKind::WindowGlazing) { pick(Ink::Info, 1.0, [0.3, 0.55, 0.8, 1.0]) } else { stroke };
    let base = Paint { fill: filled.then_some(fill), stroke, width, dash };
    if selected {
        let accent = pick(Ink::Accent, 1.0, ACCENT);
        Paint { fill: base.fill.map(|_| accent.alpha(0.35)), stroke: accent, width: base.width + 0.012, dash: base.dash }
    } else {
        base
    }
}
//#endregion 🔖️Paint

//#region 🔖️Records
pub fn record(id: &str, role: &str, segments: Vec<PathSegment>, paint: &Paint) -> DslValue {
    let stroke = [
        paint.stroke.entry(),
        ("width".to_string(), DslValue::float(paint.width)),
        ("cap".to_string(), DslValue::String("round".to_string())),
        ("join".to_string(), DslValue::String("round".to_string())),
    ]
    .into_iter()
    .chain((!paint.dash.is_empty()).then(|| ("dash".to_string(), paint.dash.to_value())));
    DslValue::object([
        ("id".to_string(), DslValue::String(id.to_string())),
        ("role".to_string(), DslValue::String(role.to_string())),
        ("transform".to_string(), [1.0, 0.0, 0.0, 1.0, 0.0, 0.0_f64].to_value()),
        ("segments".to_string(), segments.to_value()),
        ("fill".to_string(), paint.fill.map_or(DslValue::Null, |fill| DslValue::object([("kind".to_string(), DslValue::String("solid".to_string())), fill.entry()]))),
        ("stroke".to_string(), DslValue::object(stroke)),
        ("opacity".to_string(), DslValue::float(1.0)),
        ("blendMode".to_string(), DslValue::String("normal".to_string())),
        ("visible".to_string(), DslValue::Bool(true)),
        ("fillRule".to_string(), DslValue::String("evenodd".to_string())),
    ])
}

fn region_record(id: &str, region: &PlanRegion, selected: bool, medium: Medium) -> DslValue {
    let segments = std::iter::once(&region.outer).chain(region.holes.iter()).flat_map(|loop_| ring(loop_, true)).collect();
    record(id, "node", segments, &paint(region.kind, region.style, true, selected, medium))
}

fn polyline_record(id: &str, line: &PlanPolyline, selected: bool, medium: Medium) -> DslValue {
    record(id, "node", ring(&line.vertices, line.closed), &paint(line.kind, line.style, false, selected, medium))
}

/// 🪧️ Where an annotation text starts and how it turns on the canvas. The plan places it by the middle of its baseline; the canvas draws from the left of the baseline, so the start moves back by half the
/// estimated advance along the text direction, and the transform rotates the text about that start (the canvas y axis is mirrored, so a counter-clockwise plan angle is a clockwise canvas angle).
fn notation_placement(text: &PlanText, size: f64) -> ([f64; 2], [f64; 6]) {
    let half = semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::annotation_layout::text_width(&text.label, size) / 2.0;
    let (sin, cos) = text.rotation.sin_cos();
    let start = [text.x - half * cos, text.y - half * sin];
    if text.rotation == 0.0 {
        return (start, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
    }
    let [px, py] = canvas_point(start[0], start[1]);
    (start, [cos, -sin, sin, cos, px - cos * px - sin * py, py + sin * px - cos * py])
}

fn text_record(id: &str, text: &PlanText, selected: bool, medium: Medium) -> DslValue {
    let content = [Some(text.label.clone()), (!text.detail.is_empty()).then(|| text.detail.clone()), text.measure.map(|area| format!("{area:.1} m\u{b2}"))].into_iter().flatten().collect::<Vec<String>>().join("\n");
    let size = if text.kind.is_notation() && text.height > 0.0 { text.height } else { TEXT_SIZE };
    let (start, transform) = if text.kind.is_notation() { notation_placement(text, size) } else { ([text.x, text.y], [1.0, 0.0, 0.0, 1.0, 0.0, 0.0_f64]) };
    let [x, y] = canvas_point(start[0], start[1]);
    let color = match medium {
        Medium::Screen => Colour::Ink(if selected { Ink::Accent } else { Ink::Foreground }, 1.0),
        Medium::Paper => paint(text.kind, text.style, true, selected, medium).stroke,
    };
    DslValue::object([
        ("id".to_string(), DslValue::String(id.to_string())),
        ("role".to_string(), DslValue::String("node".to_string())),
        ("transform".to_string(), transform.to_value()),
        ("segments".to_string(), Vec::<PathSegment>::new().to_value()),
        ("x".to_string(), DslValue::float(x)),
        ("y".to_string(), DslValue::float(y - size)),
        ("fill".to_string(), DslValue::object([("kind".to_string(), DslValue::String("solid".to_string())), color.entry()])),
        ("text".to_string(), DslValue::object([("content".to_string(), DslValue::String(content)), ("size".to_string(), DslValue::float(size)), ("fontFamily".to_string(), DslValue::String(CANVAS_TEXT_FONT_FAMILY.into()))])),
        ("opacity".to_string(), DslValue::float(1.0)),
        ("blendMode".to_string(), DslValue::String("normal".to_string())),
        ("visible".to_string(), DslValue::Bool(true)),
    ])
}

fn style_rank(style: PlanStyle) -> u8 {
    match style {
        PlanStyle::Hidden => 0,
        PlanStyle::Projection => 1,
        PlanStyle::Cut => 2,
        PlanStyle::Annotation => 3,
    }
}

/// 🗺️ The layer records of one storey in paint order: filled regions (poche) first, then paths from hidden to annotation, then text. An element in
/// `selected` is drawn in the accent colour. `medium` picks theme inks for the screen or the literal colours of the printed sheet.
pub fn layers(plan: &PlanLinework, selected: &[String], medium: Medium) -> Vec<DslValue> {
    painted(plan, "", |_| true, |element| selected.iter().any(|id| id == element), medium)
}

/// 🔦️ The records of the elements in `selected` alone, painted selected, for a lane drawn over an unchanged [`layers`] of the same plan; their ids carry the prefix `selected:`.
pub fn highlight(plan: &PlanLinework, selected: &[String], medium: Medium) -> Vec<DslValue> {
    if selected.is_empty() {
        return Vec::new();
    }
    let marked: std::collections::BTreeSet<&str> = selected.iter().map(String::as_str).collect();
    painted(plan, "selected:", |element| marked.contains(element), |_| true, medium)
}

fn painted(plan: &PlanLinework, prefix: &str, included: impl Fn(&str) -> bool, marked: impl Fn(&str) -> bool, medium: Medium) -> Vec<DslValue> {
    let mut regions: Vec<&PlanRegion> = plan.regions.iter().filter(|region| included(&region.element)).collect();
    regions.sort_by_key(|region| style_rank(region.style));
    let mut lines: Vec<&PlanPolyline> = plan.polylines.iter().filter(|line| included(&line.element)).collect();
    lines.sort_by_key(|line| style_rank(line.style));
    let id = |own: &str| format!("{prefix}{own}");
    regions
        .into_iter()
        .map(|region| region_record(&id(&region.id), region, marked(&region.element), medium))
        .chain(lines.into_iter().map(|line| polyline_record(&id(&line.id), line, marked(&line.element), medium)))
        .chain(plan.texts.iter().filter(|text| included(&text.element)).map(|text| text_record(&id(&text.id), text, marked(&text.element), medium)))
        .collect()
}

/// 🫳️ The marks of the hovered elements that are not selected, drawn over the unchanged drawing in the info ink.
pub fn hover_marks(plan: &PlanLinework, selected: &[String], hovered: &[String], medium: Medium) -> Vec<DslValue> {
    if hovered.is_empty() { return Vec::new(); }
    let marked = |element: &String| hovered.contains(element) && !selected.contains(element);
    let ink = Colour::Ink(Ink::Info, 1.0);
    let paint = |fill: Option<Colour>| Paint { fill: fill.filter(|_| medium == Medium::Screen), stroke: ink, width: 0.05, dash: Vec::new() };
    let regions = plan.regions.iter().filter(|region| marked(&region.element)).map(|region| {
        let segments = std::iter::once(&region.outer).chain(region.holes.iter()).flat_map(|loop_| ring(loop_, true)).collect();
        record(&format!("hover:{}", region.id), "overlay", segments, &paint(Some(ink.alpha(0.35))))
    });
    let lines = plan.polylines.iter().filter(|line| marked(&line.element)).map(|line| record(&format!("hover:{}", line.id), "overlay", ring(&line.vertices, line.closed), &paint(None)));
    regions.chain(lines).collect()
}
//#endregion 🔖️Records

//#region 🔖️Scene
/// 🔢️ A framing revision that changes with the storey, so switching the storey refits the window once.
pub fn framing_revision(storey: &str) -> u32 {
    storey.bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193))
}

/// 🧾️ The layers lane of a storey plan: every primitive, unmarked.
pub fn layers_json(plan: Option<&PlanLinework>) -> String {
    semio_framework_pack_json::to_json_string(&DslValue::Array(plan.map(|plan| layers(plan, &[], Medium::Screen)).unwrap_or_default()))
}

/// 🗺️ The Canvas2d scene of a storey plan: its layers lane, the marks of the selection and hover as the overlay lane above it, the stored viewport and, while the window is not framed, the fit to the plan bounds.
pub fn scene(plan: Option<&PlanLinework>, layers_json: String, viewport: &store::Viewport2d, framed: bool, selected: &[String], hovered: &[String]) -> Canvas2dScene {
    let mut scene = Canvas2dScene::base(viewport.x, viewport.y, viewport.zoom, layers_json);
    let marks = plan.map(|plan| [highlight(plan, selected, Medium::Screen), hover_marks(plan, selected, hovered, Medium::Screen)].concat()).unwrap_or_default();
    scene.overlay_layers_json = (!marks.is_empty()).then(|| semio_framework_pack_json::to_json_string(&DslValue::Array(marks)));
    scene.framing = plan.filter(|_| !framed).and_then(|plan| canvas_bounds(plan).map(|bounds| Canvas2dFraming { revision: framing_revision(&plan.storey), bounds, padding: FRAMING_PADDING }));
    scene
}
//#endregion 🔖️Scene


