//! 📄️ The evaluated drawing as a strict page: every node of the flow drawing kernel's scene with all of its style. Input
//! without a sensible picture is refused; a value with one is adjusted and reported as a [`Notice`].

use semio_framework_pack_json::{JsonMemberPolicy, Value};
use semio_s_artifact_procedural_2d_io_text::drawing_frame::{DrawingExtent, DrawingFrame};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_drawing::io::refusal::{note_loss, DrawingLossCode, Notice};
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{flatten_segments, transformed_segments};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawingTextFamily, PathSegment};

/// 📏️ The page margin of the drawing frame; a stroke reaching further than it widens the page.
const PAGE_MARGIN: f64 = 16.0;

/// 🧩️ What one page item paints, in its own coordinates.
pub enum PageShape {
    Path(Vec<PathSegment>),
    Ellipse { center: [f64; 2], radii: [f64; 2] },
    Text { x: f64, y: f64, content: String, size: f64, family: &'static str },
}

/// 🪣️ A fill; stop offsets never decrease within 0..1 and gradients without an extent or with one stop are already
/// resolved to their solid colour, as SVG and the preview painter resolve them.
pub enum PageFill {
    Solid([f64; 4]),
    Linear { line: [f64; 4], stops: Vec<(f64, [f64; 4])> },
    Radial { circle: [f64; 3], stops: Vec<(f64, [f64; 4])> },
}

/// 📐️ The miter limit of a stroke that states none, as SVG and the preview paint it.
const SVG_MITER_LIMIT: f64 = 4.0;

/// 🖌️ A visible stroke.
pub struct PageStroke {
    pub color: [f64; 4],
    pub width: f64,
    pub cap: &'static str,
    pub join: &'static str,
    pub miter_limit: f64,
    pub dash: Vec<f64>,
}

/// 🖼️ One painted node; geometry, gradient and clip are local to `transform`.
pub struct PageItem {
    pub transform: [f64; 6],
    pub shape: PageShape,
    pub fill: Option<PageFill>,
    pub stroke: Option<PageStroke>,
    pub opacity: f64,
    pub clip: Option<Vec<PathSegment>>,
    pub evenodd: bool,
}

/// 📄️ The items of every delivered drawing in paint order and the extent they cover.
#[derive(Default)]
pub struct Page {
    pub items: Vec<PageItem>,
    pub notices: Vec<Notice>,
    corners: Vec<[f64; 2]>,
}

impl Page {
    /// ➕️ Appends one kernel scene (`render_scene_json`), refusing what has no sensible picture.
    pub fn push_scene(&mut self, scene_json: &str) -> Result<(), String> {
        let scene = semio_framework_pack_json::parse(scene_json, JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
        if let Some(error) = scene.get("error") {
            return Err(format!("the drawing kernel refused the scene: {error:?} / der Zeichenkern hat die Szene abgelehnt: {error:?}"));
        }
        for entry in scene.get("nodes").and_then(Value::as_array).ok_or("the scene has no node list / die Szene hat keine Knotenliste")? {
            let item = item(entry, &mut self.notices)?;
            if let Some([left, top, right, bottom]) = bounds(&item) {
                self.corners.extend([[left, top], [right, bottom]]);
                self.items.push(item);
            }
        }
        Ok(())
    }

    /// 🖼️ The padded canvas and the translation of the drawing onto it.
    pub fn frame(&self) -> Result<DrawingFrame, String> {
        let mut extent = DrawingExtent::default();
        for corner in &self.corners {
            extent.include(*corner)?;
        }
        Ok(extent.frame()?)
    }
}

fn number(value: &Value, key: &str) -> Result<f64, String> {
    value.get(key).and_then(Value::as_f64).filter(|number| number.is_finite()).ok_or_else(|| format!("{key} is not a finite number / {key} ist keine endliche Zahl"))
}

fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    value.get(key).and_then(Value::as_str).ok_or_else(|| format!("{key} is not text / {key} ist kein Text"))
}

fn numbers<const N: usize>(value: Option<&Value>, name: &str) -> Result<[f64; N], String> {
    let refused = || format!("{name} is not {N} finite numbers / {name} sind keine {N} endlichen Zahlen");
    let list = value.and_then(Value::as_array).filter(|list| list.len() == N).ok_or_else(refused)?;
    let mut out = [0.0; N];
    for (slot, entry) in out.iter_mut().zip(list) {
        *slot = entry.as_f64().filter(|number| number.is_finite()).ok_or_else(refused)?;
    }
    Ok(out)
}

fn color(value: Option<&Value>) -> Result<[f64; 4], String> {
    Ok(numbers::<4>(value, "color")?.map(|channel| channel.clamp(0.0, 1.0)))
}

fn point(value: &Value, key: &str) -> Result<SemioPoint2, String> {
    let [x, y] = numbers(value.get(key), key)?;
    Ok(SemioPoint2 { x, y })
}

fn segment(value: &Value) -> Result<PathSegment, String> {
    let flag = |key: &str| value.get(key).and_then(Value::as_bool).ok_or_else(|| format!("{key} is not a flag / {key} ist kein Wahrheitswert"));
    Ok(match text(value, "kind")? {
        "move" => PathSegment::MoveTo { to: point(value, "to")? },
        "line" => PathSegment::LineTo { to: point(value, "to")? },
        "quad" => PathSegment::QuadTo { c: point(value, "ctrl")?, to: point(value, "to")? },
        "cubic" => PathSegment::CubicTo { c1: point(value, "ctrl1")?, c2: point(value, "ctrl2")?, to: point(value, "to")? },
        "arc" => PathSegment::ArcTo { rx: number(value, "rx")?, ry: number(value, "ry")?, x_rotation: number(value, "rotation")?, large_arc: flag("largeArc")?, sweep: flag("sweep")?, to: point(value, "to")? },
        "close" => PathSegment::Close,
        other => return Err(format!("unknown path segment {other} / unbekanntes Pfadsegment {other}")),
    })
}

fn segments(value: Option<&Value>) -> Result<Vec<PathSegment>, String> {
    value.and_then(Value::as_array).ok_or("path segments are missing / Pfadsegmente fehlen")?.iter().map(segment).collect()
}

fn outline(points: &[[f64; 2]], closed: bool) -> Vec<PathSegment> {
    let at = |[x, y]: [f64; 2]| SemioPoint2 { x, y };
    points.iter().enumerate().map(|(index, point)| if index == 0 { PathSegment::MoveTo { to: at(*point) } } else { PathSegment::LineTo { to: at(*point) } }).chain(closed.then_some(PathSegment::Close)).collect()
}

fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64) -> Result<PageShape, String> {
    if rx < 0.0 || ry < 0.0 {
        return Err("an ellipse radius is negative / ein Ellipsenradius ist negativ".into());
    }
    Ok(PageShape::Ellipse { center: [cx, cy], radii: [rx, ry] })
}

/// 🥚️ An ellipse as its two half arcs.
pub fn ellipse_outline([cx, cy]: [f64; 2], [rx, ry]: [f64; 2]) -> Vec<PathSegment> {
    let half = |x: f64| PathSegment::ArcTo { rx, ry, x_rotation: 0.0, large_arc: false, sweep: true, to: SemioPoint2 { x, y: cy } };
    vec![PathSegment::MoveTo { to: SemioPoint2 { x: cx + rx, y: cy } }, half(cx - rx), half(cx + rx), PathSegment::Close]
}

fn shape(node: &Value, notices: &mut Vec<Notice>) -> Result<PageShape, String> {
    Ok(PageShape::Path(match text(node, "kind")? {
        "rect" => {
            let (x, y, width, height) = (number(node, "x")?, number(node, "y")?, number(node, "width")?, number(node, "height")?);
            outline(&[[x, y], [x + width, y], [x + width, y + height], [x, y + height]], true)
        }
        "ellipse" => return ellipse(number(node, "cx")?, number(node, "cy")?, number(node, "rx")?, number(node, "ry")?),
        "circle" => return ellipse(number(node, "cx")?, number(node, "cy")?, number(node, "r")?, number(node, "r")?),
        "line" => outline(&[[number(node, "x1")?, number(node, "y1")?], [number(node, "x2")?, number(node, "y2")?]], false),
        "polygon" => {
            let points = node.get("points").and_then(Value::as_array).ok_or("polygon points are missing / Vieleckpunkte fehlen")?;
            outline(&points.iter().map(|point| numbers(Some(point), "point")).collect::<Result<Vec<_>, _>>()?, !points.is_empty())
        }
        "path" => segments(node.get("segments"))?,
        "text" => {
            let content = text(node, "content")?;
            let carriable = |c: char| (c >= ' ' || matches!(c, '\t' | '\n' | '\r')) && !matches!(c, '\u{fffe}' | '\u{ffff}');
            if !content.chars().all(carriable) {
                note_loss(notices, DrawingLossCode::CharacterReplaced, content);
            }
            let content: String = content.chars().map(|c| if carriable(c) { c } else { '\u{fffd}' }).collect();
            let size = number(node, "size")?;
            if size <= 0.0 {
                note_loss(notices, DrawingLossCode::TextSkipped, &content);
            }
            let requested = text(node, "family")?;
            let family = DrawingTextFamily::parse(requested).unwrap_or_else(|| {
                note_loss(notices, DrawingLossCode::FontSubstituted, requested);
                DrawingTextFamily::Anta
            }).as_str();
            return Ok(PageShape::Text { x: number(node, "x")?, y: number(node, "y")?, content, size, family });
        }
        other => return Err(format!("unknown drawing node {other} / unbekannter Zeichnungsknoten {other}")),
    }))
}

fn fill(value: &Value) -> Result<Option<PageFill>, String> {
    let kind = text(value, "kind")?;
    if kind == "solid" {
        return Ok(Some(PageFill::Solid(color(value.get("color"))?)));
    }
    let (gradient, degenerate) = match kind {
        "linearGradient" => {
            let line = [number(value, "x1")?, number(value, "y1")?, number(value, "x2")?, number(value, "y2")?];
            (PageFill::Linear { line, stops: Vec::new() }, line[0] == line[2] && line[1] == line[3])
        }
        "radialGradient" => {
            let circle = [number(value, "cx")?, number(value, "cy")?, number(value, "r")?];
            if circle[2] < 0.0 {
                return Err("a gradient radius is negative / ein Verlaufsradius ist negativ".into());
            }
            (PageFill::Radial { circle, stops: Vec::new() }, circle[2] == 0.0)
        }
        other => return Err(format!("unknown fill {other} / unbekannte Füllung {other}")),
    };
    let mut stops = Vec::new();
    let mut floor = 0.0_f64;
    for stop in value.get("stops").and_then(Value::as_array).ok_or("gradient stops are missing / Verlaufsstufen fehlen")? {
        floor = number(stop, "offset")?.max(floor).min(1.0);
        stops.push((floor, color(stop.get("color"))?));
    }
    let Some(&(_, last)) = stops.last() else { return Ok(None) };
    if degenerate || stops.len() == 1 {
        return Ok(Some(PageFill::Solid(last)));
    }
    Ok(Some(match gradient {
        PageFill::Linear { line, .. } => PageFill::Linear { line, stops },
        PageFill::Radial { circle, .. } => PageFill::Radial { circle, stops },
        solid => solid,
    }))
}

fn stroke(value: &Value, miter_limit: f64) -> Result<Option<PageStroke>, String> {
    let width = number(value, "width")?;
    let cap = match text(value, "cap")? {
        "butt" => "butt",
        "round" => "round",
        "square" => "square",
        other => return Err(format!("unknown line cap {other} / unbekanntes Linienende {other}")),
    };
    let join = match text(value, "join")? {
        "miter" => "miter",
        "round" => "round",
        "bevel" => "bevel",
        other => return Err(format!("unknown line join {other} / unbekannte Linienverbindung {other}")),
    };
    let mut dash = Vec::new();
    for entry in value.get("dash").and_then(Value::as_array).into_iter().flatten() {
        dash.push(entry.as_f64().filter(|length| length.is_finite() && *length >= 0.0).ok_or("a dash length is not a finite non-negative number / eine Strichlänge ist keine endliche, nicht negative Zahl")?);
    }
    if dash.iter().all(|length| *length == 0.0) {
        dash.clear();
    }
    Ok((width > 0.0).then_some(PageStroke { color: color(value.get("color"))?, width, cap, join, miter_limit, dash }))
}

fn item(entry: &Value, notices: &mut Vec<Notice>) -> Result<PageItem, String> {
    let present = |key: &str| entry.get(key).filter(|value| !value.is_null());
    let miter_limit = if entry.get("miterLimit").is_some() { number(entry, "miterLimit")?.max(1.0) } else { SVG_MITER_LIMIT };
    Ok(PageItem {
        transform: numbers(entry.get("transform"), "transform")?,
        shape: shape(entry.get("node").ok_or("a scene node has no shape / ein Szenenknoten hat keine Form")?, notices)?,
        fill: present("fill").map(fill).transpose()?.flatten(),
        stroke: present("stroke").map(|value| stroke(value, miter_limit)).transpose()?.flatten(),
        opacity: if entry.get("opacity").is_some() { number(entry, "opacity")?.clamp(0.0, 1.0) } else { 1.0 },
        clip: present("clip").map(|clip| segments(Some(clip))).transpose()?,
        evenodd: entry.get("fillRule").and_then(Value::as_str) == Some("evenodd"),
    })
}

fn covered(points: impl Iterator<Item = [f64; 2]>) -> Option<[f64; 4]> {
    points.fold(None, |bounds, [x, y]| {
        let [left, top, right, bottom] = bounds.unwrap_or([x, y, x, y]);
        Some([left.min(x), top.min(y), right.max(x), bottom.max(y)])
    })
}

fn outline_bounds(segments: &[PathSegment], transform: &[f64; 6]) -> Option<[f64; 4]> {
    covered(flatten_segments(&transformed_segments(segments, transform), 1.0).into_iter().flat_map(|(points, _)| points))
}

fn bounds(item: &PageItem) -> Option<[f64; 4]> {
    let [a, b, c, d, e, f] = item.transform;
    let mut covered_bounds = match &item.shape {
        PageShape::Path(segments) => outline_bounds(segments, &item.transform)?,
        PageShape::Ellipse { center: [x, y], radii: [rx, ry] } => {
            if *rx == 0.0 || *ry == 0.0 {
                return None;
            }
            let (x, y) = (a * x + c * y + e, b * x + d * y + f);
            let (width, height) = ((a * rx).hypot(c * ry), (b * rx).hypot(d * ry));
            [x - width, y - height, x + width, y + height]
        }
        PageShape::Text { x, y, content, size, .. } => {
            if *size <= 0.0 {
                return None;
            }
            let [width, height] = semio_framework_2d::text::drawing_text_fallback_extent(content.as_str(), *size);
            covered([[*x, y - size], [x + width, y - size], [x + width, y - size + height], [*x, y - size + height]].into_iter().map(|[x, y]| [a * x + c * y + e, b * x + d * y + f]))?
        }
    };
    let reach = item.stroke.as_ref().map_or(0.0, |stroke| stroke.width / 2.0 * a.hypot(b).max(c.hypot(d)));
    let excess = (reach - PAGE_MARGIN).max(0.0);
    covered_bounds = [covered_bounds[0] - excess, covered_bounds[1] - excess, covered_bounds[2] + excess, covered_bounds[3] + excess];
    if let Some(clip) = &item.clip {
        let limit = outline_bounds(clip, &item.transform)?;
        covered_bounds = [covered_bounds[0].max(limit[0]), covered_bounds[1].max(limit[1]), covered_bounds[2].min(limit[2]), covered_bounds[3].min(limit[3])];
    }
    (covered_bounds[0] <= covered_bounds[2] && covered_bounds[1] <= covered_bounds[3]).then_some(covered_bounds)
}
