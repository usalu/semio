//! 🛤️ Path operators: curve construction and editing of outlines.

use super::direct::direct_operator;
use super::geometry::{self, Contour, Flat, Leaf};
use super::staged::{staged_operator, Tick, Work};
use super::values::*;
use flow_extension_sdk::authoring::{number, outputs, read_boolean, read_number, read_text};
use flow_extension_sdk::{DrawingKernel, DrawingStore, FillRule, SceneNode};
use neural_engine::{with_notices, Dictionary, EvalError, Notice};
use semio_framework_2d::booleans::BooleanOperation;
use semio_framework_2d::regions::{OffsetJoin, Region, RegionJob, RegionStep};
use semio_framework_2d::retirement::BlockingTurns;
use semio_framework_2d::{PathSegment, Vec2};
use std::f64::consts::TAU;

/// ⛽️ Work one turn of the region engine may spend.
const TURN_WORK: u64 = 1 << 24;

direct_operator!(
    /// 〰️ Open polyline through points.
    PathPolyline, |input| {
        let through = corners_of(input, "points", 2, "polyline", "ein Linienzug")?;
        with_kernel(|store| {
            let handle = store.polyline_path(&through).map_err(kernel)?;
            emit(store, &handle, None)
        })
    }
);

direct_operator!(
    /// ▭️ Rectangle as a path.
    PathRect, |input| {
        let [x, y] = numbers(input, ["x", "y"])?;
        let (width, height) = (size(input, "width")?, size(input, "height")?);
        with_kernel(|store| {
            let handle = store.rect_path(x, y, width, height).map_err(kernel)?;
            emit(store, &handle, None)
        })
    }
);

direct_operator!(
    /// 🌙️ Circular arc.
    PathArc, |input| {
        let center = numbers(input, ["cx", "cy"])?;
        let r = size(input, "r")?;
        let (start, sweep) = (radians(input, "start")?, radians(input, "sweep")?);
        if r == 0.0 || sweep == 0.0 {
            return Err(refuse("an arc needs a radius and a sweep", "ein Bogen braucht einen Radius und einen Öffnungswinkel"));
        }
        let mut segments = vec![PathSegment::Move { to: geometry::polar(center, r, start) }];
        segments.extend(geometry::arc_cubics(center, r, start, sweep.clamp(-TAU, TAU)));
        emit_path(&segments)
    }
);

direct_operator!(
    /// ⤴️ Quadratic Bézier curve.
    PathQuadratic, |input| {
        let [x1, y1, cx, cy, x2, y2] = numbers(input, ["x1", "y1", "cx", "cy", "x2", "y2"])?;
        emit_path(&[PathSegment::Move { to: [x1, y1] }, PathSegment::Quad { ctrl: [cx, cy], to: [x2, y2] }])
    }
);

direct_operator!(
    /// 🪢️ Cubic Bézier curve.
    PathCubic, |input| {
        let [x1, y1, c1x, c1y, c2x, c2y, x2, y2] = numbers(input, ["x1", "y1", "c1x", "c1y", "c2x", "c2y", "x2", "y2"])?;
        emit_path(&[PathSegment::Move { to: [x1, y1] }, PathSegment::Cubic { ctrl1: [c1x, c1y], ctrl2: [c2x, c2y], to: [x2, y2] }])
    }
);

direct_operator!(
    /// 🌈️ Smooth curve through points.
    PathSpline, |input| {
        let through = corners_of(input, "points", 2, "a spline", "ein Spline")?;
        let closed = read_boolean(input, "closed")?;
        emit_path(&geometry::spline(&through, closed))
    }
);

direct_operator!(
    /// 📜️ Path from SVG path data.
    PathSvg, |input| {
        emit_path(&geometry::parse_svg_path(read_text(input, "data")?).map_err(EvalError::InvalidInput)?)
    }
);

/// 🧵️ Appends segments at the pen; a path without any contour starts at the target.
fn append(outline: &[PathSegment], to: Vec2, segments: impl FnOnce(Vec2) -> Vec<PathSegment>) -> Vec<PathSegment> {
    let mut all = geometry::contours(outline);
    let pen = all.last().map_or(to, Contour::pen);
    let body = segments(pen);
    match all.last_mut() {
        Some(last) if last.is_anchor() => last.body = body,
        Some(last) if !last.closed => last.body.extend(body),
        _ => all.push(Contour { start: pen, body, closed: false }),
    }
    geometry::segments_of(&all)
}

/// 🚩️ Starts a new contour at a point, replacing a start that was never drawn from.
fn start_at(outline: &[PathSegment], at: Vec2) -> Vec<PathSegment> {
    let mut all = geometry::contours(outline);
    if all.last().is_some_and(Contour::is_anchor) {
        all.pop();
    }
    all.push(Contour { start: at, body: vec![PathSegment::Line { to: at }], closed: false });
    geometry::segments_of(&all)
}

direct_operator!(
    /// 🚩️ Starts a new contour at a point, alone or after an existing path.
    PathMove, |input| {
        let to = numbers(input, ["x", "y"])?;
        if optional(input, "drawing").is_none() {
            return emit_path(&start_at(&[], to));
        }
        edit(input, |outline| Ok(start_at(outline, to)))
    }
);

direct_operator!(
    /// 🧷️ Adds a straight segment to the end of a path.
    PathLineTo, |input| {
        let to = numbers(input, ["x", "y"])?;
        edit(input, |outline| Ok(append(outline, to, |_| vec![PathSegment::Line { to }])))
    }
);

direct_operator!(
    /// 🌀️ Adds a cubic Bézier curve to the end of a path.
    PathCurveTo, |input| {
        let [c1x, c1y, c2x, c2y, x, y] = numbers(input, ["c1x", "c1y", "c2x", "c2y", "x", "y"])?;
        edit(input, |outline| Ok(append(outline, [x, y], |_| vec![PathSegment::Cubic { ctrl1: [c1x, c1y], ctrl2: [c2x, c2y], to: [x, y] }])))
    }
);

direct_operator!(
    /// 🌓️ Adds a circular arc that turns by an angle to the end of a path.
    PathArcTo, |input| {
        let to = numbers(input, ["x", "y"])?;
        let sweep = radians(input, "sweep")?;
        if sweep.abs() >= TAU {
            return Err(refuse("an arc between two points turns less than a full circle", "ein Bogen zwischen zwei Punkten dreht weniger als einen Vollkreis"));
        }
        edit(input, |outline| Ok(append(outline, to, |pen| geometry::arc_to(pen, to, sweep))))
    }
);

fn edit(input: &Dictionary, change: impl FnOnce(&[PathSegment]) -> Result<Vec<PathSegment>, EvalError>) -> Result<Dictionary, EvalError> {
    edit_leaves(input, |leaves| change(&leaves.iter().flat_map(|leaf| leaf.segments.iter().cloned()).collect::<Vec<_>>()))
}

/// 🧺️ What editing an outline reads from its drawing: the leaves without text, the style of a single shape, the name and whether text or styles stay behind.
struct Outline {
    leaves: Vec<Leaf>,
    style: Option<SceneNode>,
    name: Option<String>,
    lossy: bool,
}

fn read_outline(source: Drawing) -> Result<Outline, EvalError> {
    with_kernel(|store| {
        let mut scene = store.flatten_scene(&source.handle).map_err(kernel)?;
        let all = geometry::leaves(&scene);
        let painted = |node: &SceneNode| node.fill.is_some() || node.stroke.is_some() || node.opacity != 1.0 || node.clip.is_some();
        let lossy = all.iter().any(|leaf| leaf.text) || (scene.nodes.len() > 1 && scene.nodes.iter().any(painted));
        let leaves: Vec<Leaf> = all.into_iter().filter(|leaf| !leaf.text).collect();
        if leaves.iter().all(|leaf| leaf.segments.len() < 2) {
            return Err(no_outline());
        }
        let style = if scene.nodes.len() == 1 { scene.nodes.pop() } else { None };
        Ok(Outline { leaves, style, name: source.name, lossy })
    })
}

fn no_outline() -> EvalError {
    refuse("the drawing has no outline to edit", "die Zeichnung hat keinen Umriss zum Bearbeiten")
}

fn store_outline(edited: &[PathSegment], outline: (Option<&SceneNode>, Option<&str>, bool)) -> Result<Dictionary, EvalError> {
    let (style, name, lossy) = outline;
    if edited.len() < 2 {
        return Err(no_outline());
    }
    let output = with_kernel(|store| {
        let mut handle = store.path(edited).map_err(kernel)?;
        if let Some(style) = style {
            handle = restyle(store, handle, style)?;
        }
        emit(store, &handle, name)
    })?;
    let left_out = lossy.then(|| Notice::new("draw.path.look-left-out", &[], "Only the outline is kept: text and the styles of the single shapes are left out.", "Nur die Kontur bleibt: Text und die Stile der einzelnen Formen entfallen."));
    Ok(with_notices(output, left_out.as_slice()))
}

fn edit_leaves(input: &Dictionary, change: impl FnOnce(&[Leaf]) -> Result<Vec<PathSegment>, EvalError>) -> Result<Dictionary, EvalError> {
    let outline = read_outline(drawing(input, "drawing")?)?;
    store_outline(&change(&outline.leaves)?, (outline.style.as_ref(), outline.name.as_deref(), outline.lossy))
}

fn restyle(store: &mut DrawingStore, mut handle: flow_extension_sdk::DrawingHandle, style: &SceneNode) -> Result<flow_extension_sdk::DrawingHandle, EvalError> {
    if let Some(fill) = style.fill.clone() {
        handle = store.set_fill(&handle, fill).map_err(kernel)?;
    }
    if let Some(stroke) = style.stroke.clone() {
        handle = store.set_stroke(&handle, stroke).map_err(kernel)?;
    }
    if let Some(rule) = style.fill_rule {
        handle = store.set_fill_rule(&handle, rule).map_err(kernel)?;
    }
    if style.miter_limit.is_some() {
        handle = store.set_miter_limit(&handle, style.miter_limit).map_err(kernel)?;
    }
    if style.opacity != 1.0 {
        handle = store.set_opacity(&handle, style.opacity).map_err(kernel)?;
    }
    Ok(handle)
}

direct_operator!(
    /// 🔒️ Closes every open contour.
    PathClose, |input| {
        edit(input, |outline| Ok(geometry::segments_of(&geometry::contours(outline).into_iter().map(|contour| Contour { closed: true, ..contour }).collect::<Vec<_>>())))
    }
);

direct_operator!(
    /// ↩️ Reverses the direction of every contour.
    PathReverse, |input| {
        edit(input, |outline| Ok(geometry::segments_of(&geometry::contours(outline).iter().rev().map(geometry::reversed).collect::<Vec<_>>())))
    }
);

fn polylines(flats: &[Flat]) -> Vec<PathSegment> {
    flats.iter().filter(|flat| flat.points.len() > 1).flat_map(|flat| geometry::polyline(&flat.points, flat.closed)).collect()
}

fn offset_failed(error: impl std::fmt::Display) -> EvalError {
    refuse(format!("the offset could not be computed: {error}"), format!("der Versatz konnte nicht berechnet werden: {error}"))
}

/// 🫧️ Drives a region job, one turn per bounded grant.
async fn arranged(mut job: RegionJob, tick: &Tick) -> Result<Vec<Region>, EvalError> {
    let mut turns = BlockingTurns::new(TURN_WORK);
    loop {
        match job.advance(&mut turns).map_err(offset_failed)? {
            RegionStep::Done(regions) => return Ok(regions),
            RegionStep::Working(_) => tick.turn().await,
        }
    }
}

/// 🫧️ Regions merged by nonzero fill.
async fn merged(regions: &[Region], tick: &Tick) -> Result<Vec<Region>, EvalError> {
    if regions.is_empty() {
        return Ok(Vec::new());
    }
    arranged(RegionJob::boolean(BooleanOperation::Union, regions, &[]), tick).await
}

/// 🕳️ Regions merged by even-odd fill: every further ring toggles what it covers.
async fn crossed(regions: &[Region], tick: &Tick) -> Result<Vec<Region>, EvalError> {
    let mut covered = Vec::new();
    for region in regions {
        covered = arranged(RegionJob::boolean(BooleanOperation::Xor, &covered, std::slice::from_ref(region)), tick).await?;
    }
    Ok(covered)
}

async fn grown(regions: &[Region], by: f64, tick: &Tick) -> Result<Vec<Region>, EvalError> {
    arranged(RegionJob::offset(regions, by, OffsetJoin::Miter { limit: 4.0 }).map_err(offset_failed)?, tick).await
}

/// 🪄️ Offsets the area of the closed contours as one region set and every open contour as a parallel line; also tells whether a part vanished.
async fn offset_outline(leaves: Vec<Leaf>, by: f64, tick: &Tick) -> Result<(Vec<PathSegment>, bool), EvalError> {
    let (mut areas, mut open) = (Vec::new(), Vec::new());
    tick.plan(leaves.len());
    for leaf in leaves {
        let mut rings = Vec::new();
        for source in flat(&leaf.segments)? {
            if !source.closed {
                open.push(source);
                continue;
            }
            let extent = geometry::bounds(std::slice::from_ref(&source)).map_or(0.0, |[_, _, width, height]| width.hypot(height));
            let outer = geometry::simplify(&source, extent * 2e-4).points;
            if outer.len() > 2 {
                rings.push(Region { outer, holes: Vec::new() });
            }
        }
        areas.extend(match leaf.rule {
            FillRule::Nonzero => merged(&rings, tick).await?,
            FillRule::Evenodd => crossed(&rings, tick).await?,
        });
        tick.turn().await;
    }
    let areas = merged(&areas, tick).await?;
    let mut collapsed = false;
    let moved = if areas.is_empty() {
        Vec::new()
    } else if by >= 0.0 {
        grown(&areas, by, tick).await?
    } else {
        let mut moved = Vec::new();
        tick.plan(areas.len());
        for area in &areas {
            let left = grown(std::slice::from_ref(area), by, tick).await?;
            collapsed |= left.is_empty();
            moved.extend(left);
            tick.turn().await;
        }
        moved
    };
    let mut segments: Vec<PathSegment> = moved.iter().flat_map(|region| std::iter::once(&region.outer).chain(&region.holes)).flat_map(|ring| geometry::polyline(ring, true)).collect();
    tick.plan(open.len());
    for source in open {
        match geometry::offset(&source, by) {
            Some(line) => segments.extend(polylines(&[line])),
            None => collapsed = true,
        }
        tick.turn().await;
    }
    Ok((segments, collapsed))
}

fn offset(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let by = read_number(input, "distance")?;
    let source = drawing(input, "drawing")?;
    Ok(Box::pin(async move {
        let Outline { leaves, style, name, lossy } = read_outline(source)?;
        tick.turn().await;
        let (mut segments, collapsed) = offset_outline(leaves, by, &tick).await?;
        if segments.is_empty() {
            segments = vec![PathSegment::Move { to: [0.0, 0.0] }, PathSegment::Close];
        }
        let output = store_outline(&segments, (style.as_ref(), name.as_deref(), lossy))?;
        let adjusted = collapsed.then(|| Notice::new("draw.offset.collapsed", &[("distance", by.to_string())], "The offset collapses part of the outline, which was left out.", "Der Versatz lässt einen Teil des Umrisses zusammenfallen, der weggelassen wurde."));
        Ok(with_notices(output, adjusted.as_slice()))
    }))
}

staged_operator!(
    /// 🪄️ Parallel outline at a distance.
    PathOffset, offset
);

fn simplification(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let tolerance = size(input, "tolerance")?;
    let source = drawing(input, "drawing")?;
    Ok(Box::pin(async move {
        let Outline { leaves, style, name, lossy } = read_outline(source)?;
        let flats = flat(&leaves.into_iter().flat_map(|leaf| leaf.segments).collect::<Vec<_>>())?;
        if flats.iter().any(|flat| flat.points.len() > 5000) {
            return Err(refuse("a contour is too detailed to simplify (more than 5000 points)", "eine Kontur ist zum Vereinfachen zu detailliert (mehr als 5000 Punkte)"));
        }
        tick.plan(flats.len());
        let mut kept = Vec::with_capacity(flats.len());
        for source in &flats {
            kept.push(geometry::simplify(source, tolerance));
            tick.turn().await;
        }
        store_outline(&polylines(&kept), (style.as_ref(), name.as_deref(), lossy))
    }))
}

staged_operator!(
    /// 🪶️ Removes points that barely change the outline.
    PathSimplify, simplification
);

fn outline_of(input: &Dictionary) -> Result<(Vec<Flat>, f64), EvalError> {
    let source = drawing(input, "drawing")?;
    let flats: Vec<Flat> = with_kernel(|store| Ok(flat_leaves(store, &source.handle)?.into_iter().filter(|(_, text)| !text).flat_map(|(flats, _)| flats).collect()))?;
    let total = geometry::length(&flats);
    if total > 0.0 && total.is_finite() { Ok((flats, total)) } else { Err(refuse("the drawing has no length", "die Zeichnung hat keine Länge")) }
}

direct_operator!(
    /// 📍️ Point, tangent and length at a fraction of the outline.
    PathAt, |input| {
        let t = read_number(input, "t")?;
        let adjusted = (!(0.0..=1.0).contains(&t)).then(|| Notice::new("draw.path.t-limited", &[("t", t.to_string())], "t was limited to the range 0 to 1.", "t wurde auf den Bereich 0 bis 1 begrenzt."));
        let t = t.clamp(0.0, 1.0);
        let (flats, total) = outline_of(input)?;
        let (at, tangent) = geometry::sample(&flats, total * t).ok_or_else(|| refuse("the drawing has no length", "die Zeichnung hat keine Länge"))?;
        let angle = -tangent[1].atan2(tangent[0]).to_degrees();
        finite(&[at[0], at[1], tangent[0], tangent[1], angle, total * t])?;
        Ok(with_notices(outputs([("point", coordinates("point", at)), ("tangent", coordinates("vector", tangent)), ("direction", number(angle)?), ("length", number(total * t)?)]), adjusted.as_slice()))
    }
);

direct_operator!(
    /// ➗️ Points that divide the outline into equal parts.
    PathDivide, |input| {
        let parts = count(input, "count", 1, 10_000)?;
        let (flats, total) = outline_of(input)?;
        let closed = matches!(flats.as_slice(), [only] if only.closed);
        let stations: Vec<f64> = (0..if closed { parts } else { parts + 1 }).map(|index| total * index as f64 / parts as f64).collect();
        let samples = geometry::samples(&flats, &stations);
        finite(&[total / parts as f64])?;
        finite(samples.iter().flat_map(|sample| [sample.0, sample.1]).flatten().collect::<Vec<_>>().as_slice())?;
        let at = coordinate_list("point", &samples.iter().map(|sample| sample.0).collect::<Vec<_>>())?;
        let tangents = coordinate_list("vector", &samples.iter().map(|sample| sample.1).collect::<Vec<_>>())?;
        Ok(outputs([("points", at), ("tangents", tangents), ("spacing", number(total / parts as f64)?)]))
    }
);
