//! 📐️ Affine and path geometry of the drawing kernel: exact Bézier forms of arcs and quads, affine mapping of path segments and tight bounds. See [`super`].

use super::*;
use semio_framework_2d::{PathSegment, Vec2};

// #region 🔖️Geometry
/// 📦️ Axis-aligned box `[min_x, min_y, max_x, max_y]`.
pub(super) type Bounds = [f64; 4];

/// ↔️ The point `t` of the way from `a` to `b`.
fn lerp(a: Vec2, b: Vec2, t: f64) -> Vec2 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// 🌙️ Appends one elliptical arc as cubics of at most a quarter turn (https://www.w3.org/TR/SVG11/implnote.html#ArcImplementationNotes).
fn push_arc(out: &mut Vec<PathSegment>, from: Vec2, rx: f64, ry: f64, rotation: f64, large_arc: bool, sweep: bool, to: Vec2) {
    if from == to {
        return;
    }
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx == 0.0 || ry == 0.0 {
        out.push(PathSegment::Line { to });
        return;
    }
    let (sin, cos) = (rotation % 360.0).to_radians().sin_cos();
    let (dx, dy) = ((from[0] - to[0]) / 2.0, (from[1] - to[1]) / 2.0);
    let (x, y) = (cos * dx + sin * dy, -sin * dx + cos * dy);
    let mut norm = (x / rx).hypot(y / ry);
    if norm > 1.0 {
        rx *= norm;
        ry *= norm;
        norm = 1.0;
    }
    if norm == 0.0 || !norm.is_finite() {
        out.push(PathSegment::Line { to });
        return;
    }
    let root = if large_arc == sweep { -1.0 } else { 1.0 } * (1.0 - norm * norm).max(0.0).sqrt();
    let (cx, cy) = (rx * (y / ry / norm) * root, -ry * (x / rx / norm) * root);
    let center = [cos * cx - sin * cy + (from[0] + to[0]) / 2.0, sin * cx + cos * cy + (from[1] + to[1]) / 2.0];
    let (u, v) = ([(x - cx) / rx, (y - cy) / ry], [(-x - cx) / rx, (-y - cy) / ry]);
    let start = u[1].atan2(u[0]);
    let mut delta = (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]);
    if !sweep && delta > 0.0 {
        delta -= std::f64::consts::TAU;
    } else if sweep && delta < 0.0 {
        delta += std::f64::consts::TAU;
    }
    let pieces = (delta.abs() / std::f64::consts::FRAC_PI_2 - 1e-9).ceil().max(1.0);
    let step = delta / pieces;
    let kappa = 4.0 / 3.0 * (step / 4.0).tan();
    let point = |x: f64, y: f64| [center[0] + rx * cos * x - ry * sin * y, center[1] + rx * sin * x + ry * cos * y];
    for piece in 0..pieces as usize {
        let (s0, c0) = (start + step * piece as f64).sin_cos();
        let (s1, c1) = (start + step * (piece + 1) as f64).sin_cos();
        let end = if piece + 1 == pieces as usize { to } else { point(c1, s1) };
        out.push(PathSegment::Cubic { ctrl1: point(c0 - kappa * s0, s0 + kappa * c0), ctrl2: point(c1 + kappa * s1, s1 - kappa * c1), to: end });
    }
}

/// ✒️ Rewrites a path into moves, lines, cubics and closes only.
pub(super) fn cubic_segments(segments: &[PathSegment]) -> Vec<PathSegment> {
    let mut out = Vec::with_capacity(segments.len());
    let (mut pen, mut start) = ([0.0; 2], [0.0; 2]);
    for segment in segments {
        match *segment {
            PathSegment::Move { to } => {
                out.push(segment.clone());
                (pen, start) = (to, to);
            }
            PathSegment::Line { to } | PathSegment::Cubic { to, .. } => {
                out.push(segment.clone());
                pen = to;
            }
            PathSegment::Quad { ctrl, to } => {
                out.push(PathSegment::Cubic { ctrl1: lerp(pen, ctrl, 2.0 / 3.0), ctrl2: lerp(to, ctrl, 2.0 / 3.0), to });
                pen = to;
            }
            PathSegment::Arc { rx, ry, rotation, large_arc, sweep, to } => {
                push_arc(&mut out, pen, rx, ry, rotation, large_arc, sweep, to);
                pen = to;
            }
            PathSegment::Close => {
                out.push(segment.clone());
                pen = start;
            }
        }
    }
    out
}

/// 🗺️ Maps a path through an affine transform, turning arcs into cubics when the transform is not the identity.
pub(super) fn transform_segments(segments: &[PathSegment], transform: Affine2D) -> Vec<PathSegment> {
    if transform == Affine2D::identity() {
        return segments.to_vec();
    }
    let map = |point| transform.transform_point(point);
    let arcs = segments.iter().any(|segment| matches!(segment, PathSegment::Arc { .. }));
    let lowered = if arcs { std::borrow::Cow::Owned(cubic_segments(segments)) } else { std::borrow::Cow::Borrowed(segments) };
    lowered
        .iter()
        .map(|segment| match segment.clone() {
            PathSegment::Move { to } => PathSegment::Move { to: map(to) },
            PathSegment::Line { to } => PathSegment::Line { to: map(to) },
            PathSegment::Quad { ctrl, to } => PathSegment::Quad { ctrl: map(ctrl), to: map(to) },
            PathSegment::Cubic { ctrl1, ctrl2, to } => PathSegment::Cubic { ctrl1: map(ctrl1), ctrl2: map(ctrl2), to: map(to) },
            _ => segment.clone(),
        })
        .collect()
}

/// ➕️ Grows `bounds` to hold `point`.
pub(super) fn include(bounds: &mut Bounds, point: Vec2) {
    bounds[0] = bounds[0].min(point[0]);
    bounds[1] = bounds[1].min(point[1]);
    bounds[2] = bounds[2].max(point[0]);
    bounds[3] = bounds[3].max(point[1]);
}

/// 🏔️ Grows `bounds` by the interior extrema of one cubic Bézier.
fn include_cubic_extrema(bounds: &mut Bounds, p: [Vec2; 4]) {
    for axis in 0..2 {
        let [p0, p1, p2, p3] = p.map(|point| point[axis]);
        let (a, b, c) = (-p0 + 3.0 * p1 - 3.0 * p2 + p3, 2.0 * (p0 - 2.0 * p1 + p2), p1 - p0);
        let roots = if a.abs() < 1e-12 {
            [(b != 0.0).then(|| -c / b), None]
        } else {
            let root = (b * b - 4.0 * a * c).sqrt();
            [Some((-b + root) / (2.0 * a)), Some((-b - root) / (2.0 * a))]
        };
        for t in roots.into_iter().flatten().filter(|t| *t > 0.0 && *t < 1.0) {
            let (q0, q1, q2) = (lerp(p[0], p[1], t), lerp(p[1], p[2], t), lerp(p[2], p[3], t));
            include(bounds, lerp(lerp(q0, q1, t), lerp(q1, q2, t), t));
        }
    }
}

/// 📏️ Grows `bounds` by the tight extent of a transformed path.
pub(super) fn include_segments(bounds: &mut Bounds, segments: &[PathSegment], transform: Affine2D) {
    let mut pen = [0.0; 2];
    for segment in cubic_segments(segments) {
        match segment {
            PathSegment::Move { to } | PathSegment::Line { to } => {
                pen = transform.transform_point(to);
                include(bounds, pen);
            }
            PathSegment::Cubic { ctrl1, ctrl2, to } => {
                let points = [pen, transform.transform_point(ctrl1), transform.transform_point(ctrl2), transform.transform_point(to)];
                include(bounds, points[3]);
                include_cubic_extrema(bounds, points);
                pen = points[3];
            }
            _ => {}
        }
    }
}
// #endregion 🔖️Geometry
