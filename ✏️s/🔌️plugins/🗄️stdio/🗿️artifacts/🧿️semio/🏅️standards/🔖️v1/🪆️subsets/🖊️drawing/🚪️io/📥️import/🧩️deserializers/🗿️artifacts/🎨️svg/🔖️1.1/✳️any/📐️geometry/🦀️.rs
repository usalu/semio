//! 📐️ Affine maps and path geometry of the SVG import.
//! @see <https://www.w3.org/TR/SVG11/implnote.html#ArcImplementationNotes>

use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioPoint3, SemioQuaternion, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::PathSegment;

/// ✖️ `[a, b, c, d, e, f]` as in SVG `matrix()`.
pub type Matrix = [f64; 6];
/// 🔲️ `[min x, min y, max x, max y]`.
pub type Bounds = [f64; 4];

pub const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// ✖️ `m ∘ n`: `n` is applied first.
pub fn multiply(m: Matrix, n: Matrix) -> Matrix {
    [m[0] * n[0] + m[2] * n[1], m[1] * n[0] + m[3] * n[1], m[0] * n[2] + m[2] * n[3], m[1] * n[2] + m[3] * n[3], m[0] * n[4] + m[2] * n[5] + m[4], m[1] * n[4] + m[3] * n[5] + m[5]]
}

pub fn invert(m: Matrix) -> Option<Matrix> {
    let det = m[0] * m[3] - m[1] * m[2];
    (det.abs() > 1e-12).then(|| [m[3] / det, -m[1] / det, -m[2] / det, m[0] / det, (m[2] * m[5] - m[3] * m[4]) / det, (m[1] * m[4] - m[0] * m[5]) / det])
}

pub fn apply(m: Matrix, p: SemioPoint2) -> SemioPoint2 {
    SemioPoint2 { x: m[0] * p.x + m[2] * p.y + m[4], y: m[1] * p.x + m[3] * p.y + m[5] }
}

/// 📏️ The mean length scale of the linear part.
pub fn mean_scale(m: Matrix) -> f64 {
    (m[0] * m[3] - m[1] * m[2]).abs().sqrt()
}

/// 🟰️ Whether the map scales all directions alike.
pub fn is_similarity(m: Matrix) -> bool {
    let (x, y) = (m[0].hypot(m[1]), m[2].hypot(m[3]));
    (x - y).abs() <= 1e-9 * x.max(y) && (m[0] * m[2] + m[1] * m[3]).abs() <= 1e-9 * x * y
}

/// 🧭️ The map as translation, rotation and axis scale; `None` where it skews or collapses.
pub fn decompose(m: Matrix) -> Option<SemioTransform> {
    let (sx, column) = (m[0].hypot(m[1]), m[2].hypot(m[3]));
    if sx <= 1e-12 || (m[0] * m[2] + m[1] * m[3]).abs() > 1e-9 * sx * column {
        return None;
    }
    let theta = m[1].atan2(m[0]);
    Some(SemioTransform { translation: SemioPoint3 { x: m[4], y: m[5], z: 0.0 }, rotation: SemioQuaternion { x: 0.0, y: 0.0, z: (theta / 2.0).sin(), w: (theta / 2.0).cos() }, scale: SemioPoint3 { x: sx, y: (m[0] * m[3] - m[1] * m[2]) / sx, z: 1.0 } })
}

pub fn matrix_of(t: &SemioTransform) -> Matrix {
    let (sin, cos) = (2.0 * t.rotation.z.atan2(t.rotation.w)).sin_cos();
    [cos * t.scale.x, sin * t.scale.x, -sin * t.scale.y, cos * t.scale.y, t.translation.x, t.translation.y]
}

fn point(x: f64, y: f64) -> SemioPoint2 {
    SemioPoint2 { x, y }
}

/// ⭕️ A circle or ellipse as two true elliptical arcs.
pub fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64) -> Vec<PathSegment> {
    vec![
        PathSegment::MoveTo { to: point(cx + rx, cy) },
        PathSegment::ArcTo { rx, ry, x_rotation: 0.0, large_arc: true, sweep: true, to: point(cx - rx, cy) },
        PathSegment::ArcTo { rx, ry, x_rotation: 0.0, large_arc: true, sweep: true, to: point(cx + rx, cy) },
        PathSegment::Close,
    ]
}

/// 🔲️ A rectangle, its corners rounded where both radii are positive.
pub fn rectangle(x: f64, y: f64, width: f64, height: f64, rx: f64, ry: f64) -> Vec<PathSegment> {
    let (right, bottom) = (x + width, y + height);
    let (rx, ry) = (rx.min(width / 2.0), ry.min(height / 2.0));
    if !(rx > 0.0 && ry > 0.0) {
        return vec![PathSegment::MoveTo { to: point(x, y) }, PathSegment::LineTo { to: point(right, y) }, PathSegment::LineTo { to: point(right, bottom) }, PathSegment::LineTo { to: point(x, bottom) }, PathSegment::Close];
    }
    let corner = |to: SemioPoint2| PathSegment::ArcTo { rx, ry, x_rotation: 0.0, large_arc: false, sweep: true, to };
    vec![
        PathSegment::MoveTo { to: point(x + rx, y) },
        PathSegment::LineTo { to: point(right - rx, y) },
        corner(point(right, y + ry)),
        PathSegment::LineTo { to: point(right, bottom - ry) },
        corner(point(right - rx, bottom)),
        PathSegment::LineTo { to: point(x + rx, bottom) },
        corner(point(x, bottom - ry)),
        PathSegment::LineTo { to: point(x, y + ry) },
        corner(point(x + rx, y)),
        PathSegment::Close,
    ]
}

/// 🌙️ One elliptical arc as cubic pieces of at most a quarter turn.
fn arc_cubics(from: SemioPoint2, rx: f64, ry: f64, degrees: f64, large: bool, sweep: bool, to: SemioPoint2, out: &mut Vec<PathSegment>) {
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx == 0.0 || ry == 0.0 || (from.x == to.x && from.y == to.y) {
        out.push(PathSegment::LineTo { to });
        return;
    }
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (dx, dy) = ((from.x - to.x) / 2.0, (from.y - to.y) / 2.0);
    let (x, y) = (cos * dx + sin * dy, -sin * dx + cos * dy);
    let lambda = (x / rx).powi(2) + (y / ry).powi(2);
    if lambda > 1.0 {
        rx *= lambda.sqrt();
        ry *= lambda.sqrt();
    }
    let below = (rx * y).powi(2) + (ry * x).powi(2);
    let factor = (((rx * ry).powi(2) - below) / below).max(0.0).sqrt() * if large == sweep { -1.0 } else { 1.0 };
    let (cxp, cyp) = (factor * rx * y / ry, -factor * ry * x / rx);
    let (cx, cy) = (cos * cxp - sin * cyp + (from.x + to.x) / 2.0, sin * cxp + cos * cyp + (from.y + to.y) / 2.0);
    let start = ((y - cyp) / ry).atan2((x - cxp) / rx);
    let mut delta = ((-y - cyp) / ry).atan2((-x - cxp) / rx) - start;
    if sweep && delta < 0.0 {
        delta += std::f64::consts::TAU;
    } else if !sweep && delta > 0.0 {
        delta -= std::f64::consts::TAU;
    }
    let pieces = (delta.abs() / std::f64::consts::FRAC_PI_2).ceil().max(1.0) as usize;
    let step = delta / pieces as f64;
    let handle = 4.0 / 3.0 * (step / 4.0).tan();
    let at = |angle: f64| point(cx + rx * angle.cos() * cos - ry * angle.sin() * sin, cy + rx * angle.cos() * sin + ry * angle.sin() * cos);
    let slope = |angle: f64| (-rx * angle.sin() * cos - ry * angle.cos() * sin, -rx * angle.sin() * sin + ry * angle.cos() * cos);
    for piece in 0..pieces {
        let (a, b) = (start + step * piece as f64, start + step * (piece + 1) as f64);
        let (p, q, ta, tb) = (at(a), if piece + 1 == pieces { to } else { at(b) }, slope(a), slope(b));
        out.push(PathSegment::CubicTo { c1: point(p.x + handle * ta.0, p.y + handle * ta.1), c2: point(q.x - handle * tb.0, q.y - handle * tb.1), to: q });
    }
}

/// 🛤️ The path without elliptical arcs.
pub fn without_arcs(segments: &[PathSegment]) -> Vec<PathSegment> {
    let mut out = Vec::with_capacity(segments.len());
    let (mut at, mut start) = (point(0.0, 0.0), point(0.0, 0.0));
    for segment in segments {
        match *segment {
            PathSegment::ArcTo { rx, ry, x_rotation, large_arc, sweep, to } => arc_cubics(at, rx, ry, x_rotation, large_arc, sweep, to, &mut out),
            _ => out.push(segment.clone()),
        }
        match *segment {
            PathSegment::MoveTo { to } => (at, start) = (to, to),
            PathSegment::LineTo { to } | PathSegment::QuadTo { to, .. } | PathSegment::CubicTo { to, .. } | PathSegment::ArcTo { to, .. } => at = to,
            PathSegment::Close => at = start,
        }
    }
    out
}

/// 🔀️ The path mapped by `m`; arcs become cubic pieces.
pub fn transform(segments: &[PathSegment], m: Matrix) -> Vec<PathSegment> {
    if m == IDENTITY {
        return segments.to_vec();
    }
    without_arcs(segments)
        .into_iter()
        .map(|segment| match segment {
            PathSegment::MoveTo { to } => PathSegment::MoveTo { to: apply(m, to) },
            PathSegment::LineTo { to } => PathSegment::LineTo { to: apply(m, to) },
            PathSegment::QuadTo { c, to } => PathSegment::QuadTo { c: apply(m, c), to: apply(m, to) },
            PathSegment::CubicTo { c1, c2, to } => PathSegment::CubicTo { c1: apply(m, c1), c2: apply(m, c2), to: apply(m, to) },
            other => other,
        })
        .collect()
}

pub fn unite(a: Option<Bounds>, b: Option<Bounds>) -> Option<Bounds> {
    match (a, b) {
        (Some(a), Some(b)) => Some([a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]),
        (a, b) => a.or(b),
    }
}

fn include(bounds: &mut Option<Bounds>, p: SemioPoint2) {
    *bounds = unite(*bounds, Some([p.x, p.y, p.x, p.y]));
}

fn roots(a: f64, b: f64, c: f64) -> [Option<f64>; 2] {
    if a.abs() < 1e-12 {
        return [(b.abs() > 1e-12).then(|| -c / b), None];
    }
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        return [None, None];
    }
    [Some((-b + disc.sqrt()) / (2.0 * a)), Some((-b - disc.sqrt()) / (2.0 * a))]
}

fn cubic_at(p: [SemioPoint2; 4], t: f64) -> SemioPoint2 {
    let u = 1.0 - t;
    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    point((0..4).map(|i| w[i] * p[i].x).sum(), (0..4).map(|i| w[i] * p[i].y).sum())
}

fn include_cubic(bounds: &mut Option<Bounds>, p: [SemioPoint2; 4]) {
    include(bounds, p[0]);
    include(bounds, p[3]);
    for [a, b, c, d] in [p.map(|p| p.x), p.map(|p| p.y)] {
        for t in roots(3.0 * (-a + 3.0 * b - 3.0 * c + d), 6.0 * (a - 2.0 * b + c), 3.0 * (b - a)).into_iter().flatten().filter(|t| *t > 0.0 && *t < 1.0) {
            include(bounds, cubic_at(p, t));
        }
    }
}

/// 🔲️ The tight bounding box of the drawn geometry.
pub fn bounds(segments: &[PathSegment]) -> Option<Bounds> {
    let mut found = None;
    let (mut at, mut start) = (point(0.0, 0.0), point(0.0, 0.0));
    for segment in without_arcs(segments) {
        match segment {
            PathSegment::MoveTo { to } => {
                include(&mut found, to);
                (at, start) = (to, to);
            }
            PathSegment::LineTo { to } => {
                include(&mut found, to);
                at = to;
            }
            PathSegment::QuadTo { c, to } => {
                let third = |end: SemioPoint2| point(end.x + 2.0 / 3.0 * (c.x - end.x), end.y + 2.0 / 3.0 * (c.y - end.y));
                include_cubic(&mut found, [at, third(at), third(to), to]);
                at = to;
            }
            PathSegment::CubicTo { c1, c2, to } => {
                include_cubic(&mut found, [at, c1, c2, to]);
                at = to;
            }
            _ => at = start,
        }
    }
    found
}

/// 🧮️ Twice the signed area of the polygon through the segment ends.
pub fn signed_area(segments: &[PathSegment]) -> f64 {
    let points: Vec<SemioPoint2> = without_arcs(segments).iter().filter_map(end).collect();
    (0..points.len()).map(|i| (points[i], points[(i + 1) % points.len()])).map(|(a, b)| a.x * b.y - b.x * a.y).sum()
}

fn end(segment: &PathSegment) -> Option<SemioPoint2> {
    match *segment {
        PathSegment::MoveTo { to } | PathSegment::LineTo { to } | PathSegment::QuadTo { to, .. } | PathSegment::CubicTo { to, .. } | PathSegment::ArcTo { to, .. } => Some(to),
        PathSegment::Close => None,
    }
}

/// ▭️ The box of a path that is one axis-parallel rectangle.
pub fn as_rectangle(segments: &[PathSegment]) -> Option<Bounds> {
    let lines = segments.iter().enumerate().all(|(i, segment)| matches!((i, segment), (0, PathSegment::MoveTo { .. }) | (1.., PathSegment::LineTo { .. } | PathSegment::Close)));
    let mut corners: Vec<SemioPoint2> = segments.iter().filter_map(end).collect();
    if corners.len() == 5 && corners[0] == corners[4] {
        corners.pop();
    }
    let parallel = corners.len() == 4 && (0..4).all(|i| (corners[i].x == corners[(i + 1) % 4].x) != (corners[i].y == corners[(i + 1) % 4].y));
    (lines && parallel).then(|| bounds(segments)).flatten()
}
