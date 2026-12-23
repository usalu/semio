//! 🖊️ Pen drafting geometry: 45° constraint, handle pulling, anchor chains as path segments and continuing an open path.
use crate::editing::{edit_path, NodeMode, PathEdit, PathPoint, PathPointRef};
use semio_s_artifact_draw_drawing_model::PathSegment;

/// 📍️ One drafted anchor with its incoming and outgoing control points; a control point equal to the anchor is absent.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PenAnchor {
    pub point: [f64; 2],
    pub incoming: [f64; 2],
    pub outgoing: [f64; 2],
}

impl PenAnchor {
    /// ◽️ An anchor without handles.
    pub fn corner(point: [f64; 2]) -> Self {
        Self { point, incoming: point, outgoing: point }
    }
}

/// 🎚️ Which handles a press-drag on an anchor shapes: a newly placed anchor, the anchor that closes the path, or the
/// endpoint an existing path is continued from (whose incoming curve already exists).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PenPull {
    #[default]
    Place,
    Close,
    Continue,
}

/// 📐️ `to` turned about `origin` onto the nearest multiple of 45°, keeping its distance.
pub fn constrain_angle(origin: [f64; 2], to: [f64; 2]) -> [f64; 2] {
    let (dx, dy) = (to[0] - origin[0], to[1] - origin[1]);
    let step = std::f64::consts::FRAC_PI_4;
    let angle = (dy.atan2(dx) / step + 0.5).floor() * step;
    let length = dx.hypot(dy);
    [origin[0] + length * angle.cos(), origin[1] + length * angle.sin()]
}

/// 🤏️ The anchor after its handle is dragged to `pointer`: the pair stays mirrored through the anchor; `broken` moves
/// only the dragged side and keeps the other.
pub fn pull_handles(anchor: PenAnchor, pointer: [f64; 2], pull: PenPull, broken: bool) -> PenAnchor {
    let mirrored = [2.0 * anchor.point[0] - pointer[0], 2.0 * anchor.point[1] - pointer[1]];
    match pull {
        PenPull::Place => PenAnchor { outgoing: pointer, incoming: if broken { anchor.incoming } else { mirrored }, ..anchor },
        PenPull::Close => PenAnchor { incoming: mirrored, outgoing: if broken { anchor.outgoing } else { pointer }, ..anchor },
        PenPull::Continue => PenAnchor { outgoing: pointer, ..anchor },
    }
}

/// 〰️ The segment from `from` to `to`: a line when neither side has a handle, else a cubic.
pub fn pen_segment(from: PenAnchor, to: PenAnchor) -> PathSegment {
    if from.outgoing == from.point && to.incoming == to.point {
        PathSegment::Line { to: to.point }
    } else {
        PathSegment::Cubic { ctrl1: from.outgoing, ctrl2: to.incoming, to: to.point }
    }
}

/// 🧵️ The path a chain of anchors draws; `closed` returns to the first anchor and closes the contour.
pub fn pen_segments(anchors: &[PenAnchor], closed: bool) -> Vec<PathSegment> {
    let Some(first) = anchors.first() else { return Vec::new() };
    let mut segments = vec![PathSegment::Move { to: first.point }];
    segments.extend(anchors.windows(2).map(|pair| pen_segment(pair[0], pair[1])));
    if closed {
        segments.push(pen_segment(anchors[anchors.len() - 1], *first));
        segments.push(PathSegment::Close);
    }
    segments
}

fn end_point(segment: &PathSegment) -> Option<[f64; 2]> {
    match segment {
        PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Quad { to, .. } | PathSegment::Cubic { to, .. } | PathSegment::Arc { to, .. } => Some(*to),
        PathSegment::Close => None,
    }
}

/// 🔚️ The start and end of a path the pen can continue: exactly one open contour with at least one drawn segment.
pub fn open_path_ends<'a>(segments: impl IntoIterator<Item = &'a PathSegment>) -> Option<[[f64; 2]; 2]> {
    let mut segments = segments.into_iter();
    let PathSegment::Move { to: start } = segments.next()? else { return None };
    let mut end = None;
    for segment in segments {
        if matches!(segment, PathSegment::Move { .. } | PathSegment::Close) {
            return None;
        }
        end = end_point(segment);
    }
    end.map(|end| [*start, end])
}

/// ➕️ An open path grown by `anchors` (path-local; the first one is the endpoint drafting started on). `from_start`
/// reverses the path first; `closed` means the last anchor is the other endpoint and closes the contour.
pub fn continue_path(source: &[PathSegment], from_start: bool, anchors: &[PenAnchor], closed: bool) -> Result<Vec<PathSegment>, &'static str> {
    if open_path_ends(source).is_none() || anchors.len() < 2 {
        return Err("drawing.path.continue-single");
    }
    let mut segments = if from_start { edit_path(source, &PathEdit::Reverse)? } else { source.to_vec() };
    let [start, end] = open_path_ends(&segments).ok_or("drawing.path.continue-single")?;
    let mut chain = anchors.to_vec();
    let lift = [end[0] - chain[0].point[0], end[1] - chain[0].point[1]];
    chain[0] = PenAnchor { point: end, incoming: end, outgoing: [chain[0].outgoing[0] + lift[0], chain[0].outgoing[1] + lift[1]] };
    if closed {
        let last = chain.len() - 1;
        let drift = [start[0] - chain[last].point[0], start[1] - chain[last].point[1]];
        chain[last] = PenAnchor { point: start, incoming: [chain[last].incoming[0] + drift[0], chain[last].incoming[1] + drift[1]], outgoing: start };
    }
    segments.extend(chain.windows(2).map(|pair| pen_segment(pair[0], pair[1])));
    if closed {
        segments.push(PathSegment::Close);
    }
    Ok(segments)
}

/// 🎯️ The part of a drawn path under the pen: the anchor ending segment `index`, or the point at parameter `t` of
/// segment `index`; `at` is that position in the space the path was given in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PenTarget {
    Anchor { index: usize, at: [f64; 2] },
    Segment { index: usize, t: f64, at: [f64; 2] },
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

const IDENTITY: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
const BLOCK: usize = 64;

fn placed([a, b, c, d, e, f]: [f64; 6], [x, y]: [f64; 2]) -> [f64; 2] {
    [a * x + c * y + e, b * x + d * y + f]
}

/// 📍️ The point at parameter `t` of the edge `segment` draws from `from`; a `close` segment draws the line to `to`.
fn edge_point(from: [f64; 2], segment: &PathSegment, to: [f64; 2], t: f64) -> [f64; 2] {
    let mix = |a: [f64; 2], b: [f64; 2]| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    match *segment {
        PathSegment::Quad { ctrl, .. } => mix(mix(from, ctrl), mix(ctrl, to)),
        PathSegment::Cubic { ctrl1, ctrl2, .. } => {
            let middle = mix(ctrl1, ctrl2);
            mix(mix(mix(from, ctrl1), middle), mix(middle, mix(ctrl2, to)))
        }
        PathSegment::Arc { rx, ry, rotation, large_arc, sweep, .. } => crate::arc_geometry(from, [rx, ry], rotation, large_arc, sweep, to).map_or_else(|| mix(from, to), |arc| arc.point(t)),
        _ => mix(from, to),
    }
}

/// 🗂️ One indexed segment: its world box, its path and place in it, and the local ends of the edge it draws.
#[derive(Clone, Copy, Debug)]
struct PenEntry {
    bounds: [f64; 4],
    path: usize,
    index: usize,
    from: [f64; 2],
    to: [f64; 2],
}

#[derive(Clone, Debug)]
struct PenIndexPath {
    matrix: [f64; 6],
    segments: Vec<PathSegment>,
    start: [f64; 2],
    cursor: [f64; 2],
}

/// 🗺️ Any number of paths in one lookup: segments are added one at a time, so a host bounds the work of each pointer
/// event, and a query tests one box per block of segments before it looks at segments.
#[derive(Clone, Debug, Default)]
pub struct PenIndex {
    paths: Vec<PenIndexPath>,
    entries: Vec<PenEntry>,
    blocks: Vec<[f64; 4]>,
}

fn grown(bounds: [f64; 4], [x, y]: [f64; 2]) -> [f64; 4] {
    [bounds[0].min(x), bounds[1].min(y), bounds[2].max(x), bounds[3].max(y)]
}

fn reaches([x0, y0, x1, y1]: [f64; 4], [x, y]: [f64; 2], tolerance: f64) -> bool {
    x >= x0 - tolerance && x <= x1 + tolerance && y >= y0 - tolerance && y <= y1 + tolerance
}

impl PenIndex {
    /// 🌱️ Starts the next path, placed in the world by `matrix`; answers its ordinal.
    pub fn open_path(&mut self, matrix: [f64; 6]) -> usize {
        self.paths.push(PenIndexPath { matrix, segments: Vec::new(), start: [0.0; 2], cursor: [0.0; 2] });
        self.paths.len() - 1
    }

    /// ➕️ Indexes the next segment of the last opened path.
    pub fn push(&mut self, segment: PathSegment) {
        let Some(path) = self.paths.len().checked_sub(1) else { return };
        let owner = &mut self.paths[path];
        let index = owner.segments.len();
        let (from, to) = match (&segment, end_point(&segment)) {
            (PathSegment::Move { .. }, Some(to)) => {
                owner.start = to;
                (to, to)
            }
            (_, Some(to)) => (owner.cursor, to),
            (_, None) => (owner.cursor, owner.start),
        };
        owner.cursor = to;
        let mut hull = vec![from, to];
        match segment {
            PathSegment::Quad { ctrl, .. } => hull.push(ctrl),
            PathSegment::Cubic { ctrl1, ctrl2, .. } => hull.extend([ctrl1, ctrl2]),
            PathSegment::Arc { rx, ry, rotation, large_arc, sweep, .. } => {
                if let Some(arc) = crate::arc_geometry(from, [rx, ry], rotation, large_arc, sweep, to) {
                    let radius = arc.radii[0].max(arc.radii[1]);
                    for side in [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]] {
                        hull.push([arc.center[0] + side[0] * radius, arc.center[1] + side[1] * radius]);
                    }
                }
            }
            _ => {}
        }
        let matrix = owner.matrix;
        owner.segments.push(segment);
        let bounds = hull.into_iter().map(|point| placed(matrix, point)).fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], grown);
        if self.entries.len() % BLOCK == 0 {
            self.blocks.push(bounds);
        } else if let Some(block) = self.blocks.last_mut() {
            *block = grown(grown(*block, [bounds[0], bounds[1]]), [bounds[2], bounds[3]]);
        }
        self.entries.push(PenEntry { bounds, path, index, from, to });
    }

    fn near(&self, point: [f64; 2], tolerance: f64) -> impl Iterator<Item = &PenEntry> {
        self.blocks.iter().enumerate().filter(move |(_, block)| reaches(**block, point, tolerance)).flat_map(move |(at, _)| self.entries[at * BLOCK..].iter().take(BLOCK)).filter(move |entry| reaches(entry.bounds, point, tolerance))
    }

    /// 🔎️ The anchor within `tolerance` of `point`, else the nearest edge within it, with its path.
    pub fn nearest(&self, point: [f64; 2], tolerance: f64) -> Option<(usize, PenTarget)> {
        let mut best: Option<(f64, usize, PenTarget)> = None;
        for entry in self.near(point, tolerance) {
            let owner = &self.paths[entry.path];
            if matches!(owner.segments[entry.index], PathSegment::Close) {
                continue;
            }
            let at = placed(owner.matrix, entry.to);
            let away = distance(at, point);
            if away <= tolerance && best.is_none_or(|(nearest, ..)| away < nearest) {
                best = Some((away, entry.path, PenTarget::Anchor { index: entry.index, at }));
            }
        }
        if best.is_none() {
            for entry in self.near(point, tolerance) {
                let owner = &self.paths[entry.path];
                let segment = &owner.segments[entry.index];
                if matches!(segment, PathSegment::Move { .. }) || entry.from == entry.to && matches!(segment, PathSegment::Close) {
                    continue;
                }
                let eval = |t: f64| placed(owner.matrix, edge_point(entry.from, segment, entry.to, t));
                let (t, at) = nearest_parameter(eval, point);
                let away = distance(at, point);
                if away <= tolerance && t > 0.0 && t < 1.0 && best.is_none_or(|(nearest, ..)| away < nearest) {
                    best = Some((away, entry.path, PenTarget::Segment { index: entry.index, t, at }));
                }
            }
        }
        best.map(|(_, path, target)| (path, target))
    }

    /// 🔚️ The open path with an end within `tolerance` of `point`: its ordinal, whether that end is its start, and both
    /// ends in the world, the hit one first.
    pub fn open_end(&self, point: [f64; 2], tolerance: f64) -> Option<(usize, bool, [[f64; 2]; 2])> {
        self.near(point, tolerance).filter(|entry| distance(placed(self.paths[entry.path].matrix, entry.to), point) <= tolerance).find_map(|entry| {
            let owner = &self.paths[entry.path];
            let [start, end] = open_path_ends(owner.segments.iter())?.map(|end| placed(owner.matrix, end));
            if distance(end, point) <= tolerance {
                Some((entry.path, false, [end, start]))
            } else {
                (distance(start, point) <= tolerance).then_some((entry.path, true, [start, end]))
            }
        })
    }
}

fn nearest_parameter(eval: impl Fn(f64) -> [f64; 2], point: [f64; 2]) -> (f64, [f64; 2]) {
    let away = |t: f64| distance(eval(t), point);
    let coarse = (0..=64).map(|step| f64::from(step) / 64.0).min_by(|a, b| away(*a).total_cmp(&away(*b))).unwrap_or(0.0);
    let (mut low, mut high) = ((coarse - 1.0 / 64.0).max(0.0), (coarse + 1.0 / 64.0).min(1.0));
    for _ in 0..48 {
        let third = (high - low) / 3.0;
        if away(low + third) <= away(high - third) {
            high -= third;
        } else {
            low += third;
        }
    }
    let t = (low + high) / 2.0;
    (t, eval(t))
}

/// 🔎️ The anchor or edge of one path under `point`.
pub fn pen_target(segments: &[PathSegment], point: [f64; 2], tolerance: f64) -> Option<PenTarget> {
    let mut index = PenIndex::default();
    index.open_path(IDENTITY);
    segments.iter().for_each(|segment| index.push(segment.clone()));
    index.nearest(point, tolerance).map(|(_, target)| target)
}

/// ✂️ Splits the implicit edge of the `close` segment at `index`: a line to the split point goes before it.
fn split_close(segments: &[PathSegment], index: usize, t: f64) -> Option<Vec<PathSegment>> {
    let from = end_point(segments.get(index.checked_sub(1)?)?)?;
    let to = segments[..index].iter().rev().find_map(|segment| match segment {
        PathSegment::Move { to } => Some(*to),
        _ => None,
    })?;
    let mut edited = segments.to_vec();
    edited.insert(index, PathSegment::Line { to: [from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t] });
    Some(edited)
}

/// 🔁️ The segments entering and leaving the anchor at `index` within its contour.
fn neighbours(segments: &[PathSegment], index: usize) -> (Option<usize>, Option<usize>) {
    let start = segments[..=index].iter().rposition(|segment| matches!(segment, PathSegment::Move { .. })).unwrap_or(0);
    let end = segments[start + 1..].iter().position(|segment| matches!(segment, PathSegment::Move { .. })).map_or(segments.len(), |offset| start + 1 + offset);
    let closed = matches!(segments[end - 1], PathSegment::Close);
    let last = if closed { end.saturating_sub(2) } else { end - 1 };
    let returns = closed && last > start && end_point(&segments[last]) == end_point(&segments[start]);
    let incoming = if index > start { Some(index) } else { returns.then_some(last) };
    let outgoing = if index < last { Some(index + 1) } else { (returns && index == last).then_some(start + 1) };
    (incoming, outgoing)
}

fn anchor_edit(segments: &[PathSegment], index: usize, convert: bool) -> Option<Vec<PathSegment>> {
    let anchor = end_point(segments.get(index)?)?;
    let (incoming, outgoing) = neighbours(segments, index);
    if !convert {
        let mut points = vec![PathPointRef { index, point: PathPoint::Anchor }];
        if let (Some(incoming), PathSegment::Move { .. }) = (incoming, &segments[index]) {
            points.push(PathPointRef { index: incoming, point: PathPoint::Anchor });
        }
        let edited = edit_path(segments, &PathEdit::DeletePoints { points }).ok()?;
        return (edited.len() > 1).then_some(edited);
    }
    let bent_in = incoming.is_some_and(|index| matches!(segments[index], PathSegment::Cubic { ctrl2: ctrl, .. } | PathSegment::Quad { ctrl, .. } if ctrl != anchor));
    let bent_out = outgoing.is_some_and(|index| matches!(segments[index], PathSegment::Cubic { ctrl1: ctrl, .. } | PathSegment::Quad { ctrl, .. } if ctrl != anchor));
    let mut source = segments.to_vec();
    let mode = if bent_in || bent_out {
        NodeMode::Corner
    } else {
        let third = |other: [f64; 2]| [anchor[0] + (other[0] - anchor[0]) / 3.0, anchor[1] + (other[1] - anchor[1]) / 3.0];
        let previous = incoming.and_then(|index| index.checked_sub(1)).and_then(|index| end_point(&segments[index]));
        let next = outgoing.and_then(|index| end_point(&segments[index]));
        if let (Some(index), Some(previous)) = (incoming, previous) {
            if let PathSegment::Cubic { ctrl2, .. } = &mut source[index] {
                *ctrl2 = third(previous);
            }
        }
        if let (Some(index), Some(next)) = (outgoing, next) {
            if let PathSegment::Cubic { ctrl1, .. } = &mut source[index] {
                *ctrl1 = third(next);
            }
        }
        NodeMode::Smooth
    };
    edit_path(&source, &PathEdit::Node { index, mode }).ok()
}

/// ✒️ What a pen press on `target` does to the path: a segment gains an anchor, an anchor is removed, or with `convert`
/// turns from smooth into a corner and back. `None` when the path would vanish or the edit does not apply.
pub fn pen_path_edit(segments: &[PathSegment], target: PenTarget, convert: bool) -> Option<Vec<PathSegment>> {
    match target {
        PenTarget::Segment { index, t, .. } if matches!(segments.get(index), Some(PathSegment::Close)) => split_close(segments, index, t),
        PenTarget::Segment { index, t, .. } => edit_path(segments, &PathEdit::Split { index, t }).ok(),
        PenTarget::Anchor { index, .. } => anchor_edit(segments, index, convert),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
