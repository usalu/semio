//! 🪄️ The width tool apart from the document: what a press takes hold of and where a drag puts it; all points are layer
//! coordinates, mapped from the view by the one shared conversion before they arrive. Twin of `🟦️.ts`.
use semio_s_artifact_draw_drawing_geometry::width_profile::{add_width_stop, locate, move_width_stop, position_on, resize_width_stop, width_handles, WidthStop};
use semio_s_artifact_draw_drawing_model::PathSegment;

type Point = [f64; 2];
const MAX_DEPTH: u32 = 12;

/// 〰️ One flattened subpath.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct Contour {
    pub points: Vec<Point>,
    pub closed: bool,
}

/// ✊️ What of a stop a drag holds: its place on the path, or the width on one side.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub enum WidthPart { Position, Left, Right }

/// 🤲️ A press on a contour: the stops as the drag starts from them, one of which may have just been added.
#[derive(Clone, Debug, PartialEq)]
pub struct WidthHold {
    pub contour: usize,
    pub index: usize,
    pub part: WidthPart,
    pub stops: Vec<WidthStop>,
}

fn span(a: Point, b: Point) -> f64 { (b[0] - a[0]).hypot(b[1] - a[1]) }

fn to_chord(p: Point, a: Point, b: Point) -> f64 {
    let (x, y) = (b[0] - a[0], b[1] - a[1]);
    let square = x * x + y * y;
    let t = if square > 0.0 { (((p[0] - a[0]) * x + (p[1] - a[1]) * y) / square).clamp(0.0, 1.0) } else { 0.0 };
    span(p, [a[0] + x * t, a[1] + y * t])
}

fn refine(curve: [Point; 4], depth: u32, tolerance: f64, out: &mut Vec<Point>) {
    let [a, b, c, d] = curve;
    if depth >= MAX_DEPTH || to_chord(b, a, d).max(to_chord(c, a, d)) <= tolerance { out.push(d); return; }
    let mid = |p: Point, q: Point| [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
    let (ab, bc, cd) = (mid(a, b), mid(b, c), mid(c, d));
    let (abc, bcd) = (mid(ab, bc), mid(bc, cd));
    let center = mid(abc, bcd);
    refine([a, ab, abc, center], depth + 1, tolerance, out);
    refine([center, bcd, cd, d], depth + 1, tolerance, out);
}

/// 📏️ One subpath within `tolerance` of its curves; a closed one does not repeat its first point.
pub fn flatten_contour(segments: &[PathSegment], tolerance: f64) -> Contour {
    let tolerance = if tolerance > 0.0 && tolerance.is_finite() { tolerance } else { 0.1 };
    let mut contour = Contour { points: Vec::new(), closed: false };
    let mut pen = [0.0; 2];
    for segment in semio_s_artifact_draw_drawing_geometry::flatten_curve_segments(segments) {
        match segment {
            PathSegment::Move { to } | PathSegment::Line { to } => { contour.points.push(to); pen = to; }
            PathSegment::Quad { ctrl, to } => {
                let lift = |end: Point| [end[0] + (ctrl[0] - end[0]) * 2.0 / 3.0, end[1] + (ctrl[1] - end[1]) * 2.0 / 3.0];
                refine([pen, lift(pen), lift(to), to], 0, tolerance, &mut contour.points);
                pen = to;
            }
            PathSegment::Cubic { ctrl1, ctrl2, to } => { refine([pen, ctrl1, ctrl2, to], 0, tolerance, &mut contour.points); pen = to; }
            PathSegment::Close => contour.closed = true,
            PathSegment::Arc { .. } => {}
        }
    }
    if contour.closed && contour.points.len() > 1 && span(contour.points[0], contour.points[contour.points.len() - 1]) <= 1e-9 { contour.points.pop(); }
    contour
}

/// 🎯️ The handle or the place on a contour under `point`, within `reach`. Handles win over the path, and the dot on the
/// path wins over a tip lying on it. A press on the bare path adds a stop and holds the pressed side.
pub fn width_hold(contours: &[Contour], width: f64, stops: &[WidthStop], point: Point, reach: f64) -> Option<WidthHold> {
    let mut best: Option<(f64, usize, usize, WidthPart)> = None;
    for (contour, shape) in contours.iter().enumerate() {
        for (index, handles) in width_handles(&shape.points, shape.closed, width, stops).into_iter().enumerate() {
            for (handle, part) in handles.into_iter().zip([WidthPart::Position, WidthPart::Left, WidthPart::Right]) {
                let distance = span(handle, point);
                if distance <= reach && best.is_none_or(|(old, ..)| distance < old) { best = Some((distance, contour, index, part)); }
            }
        }
    }
    if let Some((_, contour, index, part)) = best { return Some(WidthHold { contour, index, part, stops: stops.to_vec() }); }
    let (contour, found) = contours.iter().enumerate().filter_map(|(index, shape)| Some((index, locate(&shape.points, shape.closed, point)?))).min_by(|a, b| a.1.distance.total_cmp(&b.1.distance))?;
    if found.distance > reach { return None; }
    let (stops, index) = add_width_stop(stops, found.at)?;
    Some(WidthHold { contour, index, part: if found.side < 0.0 { WidthPart::Left } else { WidthPart::Right }, stops })
}

/// ↔️ The stops the drag writes, or `None` while they equal the authored ones. `moved` is false until the pointer passes
/// the drag threshold; `single_side` (Alt) leaves the other side alone.
pub fn width_drag(contours: &[Contour], width: f64, hold: &WidthHold, authored: &[WidthStop], point: Point, moved: bool, single_side: bool) -> Option<Vec<WidthStop>> {
    let changed = |stops: Vec<WidthStop>| (stops != authored).then_some(stops);
    let shape = contours.get(hold.contour)?;
    let stop = *hold.stops.get(hold.index)?;
    if !moved || !point.iter().all(|value| value.is_finite()) { return changed(hold.stops.clone()); }
    if hold.part == WidthPart::Position {
        let found = locate(&shape.points, shape.closed, point)?;
        return changed(move_width_stop(&hold.stops, hold.index, found.at));
    }
    let (anchor, direction) = position_on(&shape.points, shape.closed, stop.at)?;
    let across = (direction[0] * (point[1] - anchor[1]) - direction[1] * (point[0] - anchor[0])).abs();
    let factor = if width > 0.0 { across / (width / 2.0) } else { return None };
    let left = if !single_side || hold.part == WidthPart::Left { factor } else { stop.left };
    let right = if !single_side || hold.part == WidthPart::Right { factor } else { stop.right };
    changed(resize_width_stop(&hold.stops, hold.index, left, right))
}

/// ⏱️ The grab preparation: one subpath flattened per turn, then [`width_hold`].
#[derive(semio_framework_value::RetireOwned)]
pub struct WidthPreparation {
    subpaths: Vec<Vec<PathSegment>>,
    contours: Vec<Contour>,
    tolerance: f64,
}

impl WidthPreparation {
    pub fn new(segments: &[PathSegment], tolerance: f64) -> Self {
        let mut subpaths: Vec<Vec<PathSegment>> = Vec::new();
        for segment in segments {
            if matches!(segment, PathSegment::Move { .. }) { subpaths.push(Vec::new()); }
            if let Some(last) = subpaths.last_mut() { last.push(segment.clone()); }
        }
        Self { subpaths, contours: Vec::new(), tolerance }
    }

    /// ▶️ Flattens one subpath; `true` once all are done.
    pub fn advance(&mut self) -> bool {
        if let Some(next) = self.subpaths.get(self.contours.len()) { self.contours.push(flatten_contour(next, self.tolerance)); }
        self.contours.len() == self.subpaths.len()
    }

    pub fn progress(&self) -> (usize, usize) { (self.contours.len(), self.subpaths.len()) }

    pub fn finish(self) -> Vec<Contour> { self.contours }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
