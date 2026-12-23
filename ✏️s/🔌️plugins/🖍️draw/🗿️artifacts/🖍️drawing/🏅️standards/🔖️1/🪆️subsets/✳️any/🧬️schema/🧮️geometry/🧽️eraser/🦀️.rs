//! 🧽️ Erasing along a trail: the parts of path contours within a radius of the trail are cut away, curves stay curves.

use semio_s_artifact_draw_drawing_model::PathSegment;

/// 🧱️ Samples one segment is probed with at most.
const PROBE_CAPACITY: usize = 256;

type Point = [f64; 2];

fn mix(a: Point, b: Point, t: f64) -> Point { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t] }

/// 🎯️ The de Casteljau value of a Bézier of any degree with every argument chosen freely.
fn blossom(controls: &[Point], arguments: &[f64]) -> Point {
    let mut points = controls.to_vec();
    for (level, &t) in arguments.iter().enumerate() {
        for index in 0..points.len() - 1 - level { points[index] = mix(points[index], points[index + 1], t); }
    }
    points[0]
}

fn part(controls: &[Point], from: f64, to: f64) -> Vec<Point> {
    let degree = controls.len() - 1;
    (0..=degree).map(|index| blossom(controls, &(0..degree).map(|slot| if slot < degree - index { from } else { to }).collect::<Vec<_>>())).collect()
}

/// 🔲️ `[min x, min y, max x, max y]` of `points`.
pub fn bounds(points: &[[f64; 2]]) -> [f64; 4] {
    points.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |all, point| [all[0].min(point[0]), all[1].min(point[1]), all[2].max(point[0]), all[3].max(point[1])])
}

/// 🫙️ Every point and control point of `segments`; their hull contains the curves (arcs already converted).
pub fn control_points(segments: &[PathSegment]) -> Vec<[f64; 2]> {
    segments.iter().flat_map(|segment| match segment {
        PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Arc { to, .. } => vec![*to],
        PathSegment::Quad { ctrl, to } => vec![*ctrl, *to],
        PathSegment::Cubic { ctrl1, ctrl2, to } => vec![*ctrl1, *ctrl2, *to],
        PathSegment::Close => Vec::new(),
    }).collect()
}

/// 🪣️ Whether `point` lies in the even-odd interior of closed `segments`, each curve sampled 16 times.
pub fn encloses(segments: &[PathSegment], point: [f64; 2]) -> bool {
    let mut inside = false;
    for contour in crate::split_path_segments_by_contour(segments) {
        let mut ring: Vec<Point> = Vec::new();
        for segment in &contour {
            let controls = match (ring.last().copied(), segment) {
                (Some(at), PathSegment::Quad { ctrl, to }) => vec![at, *ctrl, *to],
                (Some(at), PathSegment::Cubic { ctrl1, ctrl2, to }) => vec![at, *ctrl1, *ctrl2, *to],
                (_, PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Quad { to, .. } | PathSegment::Cubic { to, .. } | PathSegment::Arc { to, .. }) => { ring.push(*to); continue }
                (_, PathSegment::Close) => continue,
            };
            ring.extend((1..=16).map(|step| blossom(&controls, &vec![f64::from(step) / 16.0; controls.len() - 1])));
        }
        for index in 0..ring.len() {
            let (a, b) = (ring[index], ring[(index + 1) % ring.len()]);
            if (a[1] > point[1]) != (b[1] > point[1]) && point[0] < a[0] + (point[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) { inside = !inside; }
        }
    }
    inside
}

/// 📏️ The distance of `point` to the trail polyline.
pub fn trail_distance(point: [f64; 2], trail: &[[f64; 2]]) -> f64 {
    if trail.len() == 1 { return (point[0] - trail[0][0]).hypot(point[1] - trail[0][1]); }
    trail.windows(2).map(|pair| {
        let (edge, offset) = ([pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]], [point[0] - pair[0][0], point[1] - pair[0][1]]);
        let length = edge[0] * edge[0] + edge[1] * edge[1];
        let at = if length > 0.0 { ((offset[0] * edge[0] + offset[1] * edge[1]) / length).clamp(0.0, 1.0) } else { 0.0 };
        (offset[0] - edge[0] * at).hypot(offset[1] - edge[1] * at)
    }).fold(f64::INFINITY, f64::min)
}

/// ✂️ The parameter intervals of one Bézier that stay outside the erased band.
fn kept(controls: &[Point], trail: &[Point], radius: f64) -> Vec<[f64; 2]> {
    let hull = bounds(controls);
    let near = (0..trail.len().saturating_sub(1).max(1)).map(|index| [trail[index], trail[(index + 1).min(trail.len() - 1)]]).filter(|edge| {
        let edge = bounds(edge);
        edge[0] <= hull[2] + radius && edge[2] >= hull[0] - radius && edge[1] <= hull[3] + radius && edge[3] >= hull[1] - radius
    }).collect::<Vec<_>>();
    if near.is_empty() { return vec![[0.0, 1.0]]; }
    let span: f64 = controls.windows(2).map(|pair| (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1])).sum();
    let probes = ((span / radius * 4.0).ceil() as usize).clamp(8, PROBE_CAPACITY);
    let erased = |t: f64| {
        let point = blossom(controls, &vec![t; controls.len() - 1]);
        near.iter().any(|edge| trail_distance(point, edge) < radius)
    };
    let (mut runs, mut open, mut previous) = (Vec::new(), (!erased(0.0)).then_some(0.0), 0.0);
    for probe in 1..=probes {
        let t = probe as f64 / probes as f64;
        if erased(t) != open.is_none() {
            let (mut low, mut high) = (previous, t);
            for _ in 0..32 {
                let middle = (low + high) / 2.0;
                if erased(middle) == open.is_none() { low = middle; } else { high = middle; }
            }
            match open.take() {
                Some(start) => runs.push([start, low]),
                None => open = Some(high),
            }
        }
        previous = t;
    }
    if let Some(start) = open { runs.push([start, 1.0]); }
    runs
}

fn segment(points: &[Point]) -> PathSegment {
    match points.len() {
        2 => PathSegment::Line { to: points[1] },
        3 => PathSegment::Quad { ctrl: points[1], to: points[2] },
        _ => PathSegment::Cubic { ctrl1: points[1], ctrl2: points[2], to: points[3] },
    }
}

/// 🧽️ Erases the band of `radius` around `trail` from `segments` (arcs already converted to curves). Cut contours come out
/// open, one `move` per surviving piece; `None` when the trail touches nothing.
pub fn erase_contours(segments: &[PathSegment], trail: &[[f64; 2]], radius: f64) -> Option<Vec<PathSegment>> {
    if trail.is_empty() || !(radius > 0.0) { return None; }
    let mut output = Vec::new();
    let mut touched = false;
    for contour in crate::split_path_segments_by_contour(segments) {
        let Some(PathSegment::Move { to: start }) = contour.first() else { output.extend(contour); continue };
        let (start, mut at) = (*start, *start);
        let mut pieces: Vec<Vec<PathSegment>> = Vec::new();
        let (mut joined, mut cut, mut closed) = (false, false, false);
        for item in &contour[1..] {
            let controls = match item {
                PathSegment::Line { to } => vec![at, *to],
                PathSegment::Quad { ctrl, to } => vec![at, *ctrl, *to],
                PathSegment::Cubic { ctrl1, ctrl2, to } => vec![at, *ctrl1, *ctrl2, *to],
                PathSegment::Arc { to, .. } => vec![at, *to],
                PathSegment::Move { .. } => continue,
                PathSegment::Close => { closed = true; vec![at, start] }
            };
            at = controls[controls.len() - 1];
            let runs = kept(&controls, trail, radius);
            cut |= runs != [[0.0, 1.0]];
            for &[from, to] in &runs {
                let piece = part(&controls, from, to);
                if !(joined && from == 0.0) { pieces.push(vec![PathSegment::Move { to: piece[0] }]); }
                pieces.last_mut().expect("a piece is open").push(segment(&piece));
                joined = to == 1.0;
            }
            if runs.last().is_none_or(|run| run[1] < 1.0) { joined = false; }
        }
        if !cut { output.extend(contour); continue; }
        touched = true;
        if closed && joined && pieces.len() > 1 && matches!(pieces[0].first(), Some(PathSegment::Move { to }) if *to == start) {
            let first = pieces.remove(0);
            pieces.last_mut().expect("a second piece").extend(first.into_iter().skip(1));
        }
        output.extend(pieces.into_iter().flatten());
    }
    touched.then_some(output)
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
