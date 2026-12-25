//! 📐️ Contour geometry shared by the interchange leaves: affine maps, flattening, containment and chaining.
//! Curves stay exact wherever the target format can carry them.

use super::error::{InterchangeError, Refusal};
use crate::schema::snapshot::{Nest2dArcSegment, Nest2dContour, Nest2dCubicSegment, Nest2dLineSegment, Nest2dPoint, Nest2dSegment};
use std::collections::HashMap;
use std::f64::consts::PI;

/// 📏️ Endpoints closer than this many millimetres are the same point.
pub const JOIN_TOLERANCE: f64 = 0.01;
/// 📏️ The chord error in millimetres used when a curve must become a polyline.
pub const FLATTEN_TOLERANCE: f64 = 0.01;

/// ➖️ A straight edge.
pub fn line(to: Nest2dPoint) -> Nest2dSegment {
    Nest2dSegment::Line(Nest2dLineSegment { to })
}

/// 🌙️ A circular edge; a vanishing bulge becomes a line.
pub fn arc(to: Nest2dPoint, bulge: f64) -> Nest2dSegment {
    if bulge.abs() < 1e-12 {
        line(to)
    } else {
        Nest2dSegment::Arc(Nest2dArcSegment { to, bulge })
    }
}

/// 🌀️ A cubic Bezier edge.
pub fn cubic(control1: Nest2dPoint, control2: Nest2dPoint, to: Nest2dPoint) -> Nest2dSegment {
    Nest2dSegment::Cubic(Nest2dCubicSegment { control1, control2, to })
}

/// 📏️ The distance between two points.
pub fn distance(a: Nest2dPoint, b: Nest2dPoint) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// 🧮️ An affine map `(a x + c y + e, b x + d y + f)`, the SVG matrix order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine(pub [f64; 6]);

impl Affine {
    /// 🟰️ The identity map.
    pub const IDENTITY: Self = Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    /// ↔️ A translation.
    pub fn translate(x: f64, y: f64) -> Self {
        Self([1.0, 0.0, 0.0, 1.0, x, y])
    }

    /// 🔍️ A scaling about the origin.
    pub fn scale(x: f64, y: f64) -> Self {
        Self([x, 0.0, 0.0, y, 0.0, 0.0])
    }

    /// 🔄️ A counter-clockwise rotation in degrees about the origin.
    pub fn rotate(degrees: f64) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        Self([cos, sin, -sin, cos, 0.0, 0.0])
    }

    /// 🔗️ This map applied after `inner`.
    pub fn after(&self, inner: &Self) -> Self {
        let [a, b, c, d, e, f] = self.0;
        let [g, h, i, j, k, l] = inner.0;
        Self([a * g + c * h, b * g + d * h, a * i + c * j, b * i + d * j, a * k + c * l + e, b * k + d * l + f])
    }

    /// 📍️ The image of a point.
    pub fn apply(&self, p: Nest2dPoint) -> Nest2dPoint {
        let [a, b, c, d, e, f] = self.0;
        [a * p[0] + c * p[1] + e, b * p[0] + d * p[1] + f]
    }

    /// ⭕️ `Some(mirrored)` when circles stay circles.
    pub fn similarity(&self) -> Option<bool> {
        let [a, b, c, d, _, _] = self.0;
        let (first, second) = (a * a + b * b, c * c + d * d);
        let scale = first.max(second);
        ((first - second).abs() <= 1e-9 * scale && (a * c + b * d).abs() <= 1e-9 * scale).then_some(a * d - b * c < 0.0)
    }
}

/// 🎯️ Center, radius, start angle and signed sweep of a bulge arc.
pub fn arc_parameters(from: Nest2dPoint, to: Nest2dPoint, bulge: f64) -> (Nest2dPoint, f64, f64, f64) {
    let chord = [to[0] - from[0], to[1] - from[1]];
    let offset = (1.0 - bulge * bulge) / (4.0 * bulge);
    let center = [(from[0] + to[0]) / 2.0 - chord[1] * offset, (from[1] + to[1]) / 2.0 + chord[0] * offset];
    let radius = distance(center, from);
    let start = (from[1] - center[1]).atan2(from[0] - center[0]);
    (center, radius, start, 4.0 * bulge.atan())
}

/// 🌀️ Cubics following an elliptical arc given by center, two axis vectors, start parameter and sweep, at most 45 degrees each.
pub fn ellipse_cubics(center: Nest2dPoint, u: Nest2dPoint, v: Nest2dPoint, start: f64, sweep: f64) -> Vec<Nest2dSegment> {
    let pieces = (sweep.abs() / (PI / 4.0) - 1e-9).ceil().max(1.0) as usize;
    let step = sweep / pieces as f64;
    let k = 4.0 / 3.0 * (step / 4.0).tan();
    let point = |t: f64| [center[0] + u[0] * t.cos() + v[0] * t.sin(), center[1] + u[1] * t.cos() + v[1] * t.sin()];
    let tangent = |t: f64| [v[0] * t.cos() - u[0] * t.sin(), v[1] * t.cos() - u[1] * t.sin()];
    (0..pieces)
        .map(|index| {
            let (a, b) = (start + step * index as f64, start + step * (index + 1) as f64);
            let (p, q, s, t) = (point(a), point(b), tangent(a), tangent(b));
            cubic([p[0] + k * s[0], p[1] + k * s[1]], [q[0] - k * t[0], q[1] - k * t[1]], q)
        })
        .collect()
}

/// 🔀️ The image of one edge starting at `from`; arcs turn into cubics when the map is not a similarity.
pub fn map_segment(map: &Affine, from: Nest2dPoint, segment: &Nest2dSegment, out: &mut Vec<Nest2dSegment>) {
    match segment {
        Nest2dSegment::Line(s) => out.push(line(map.apply(s.to))),
        Nest2dSegment::Arc(s) => match map.similarity() {
            Some(mirrored) => out.push(arc(map.apply(s.to), if mirrored { -s.bulge } else { s.bulge })),
            None => {
                let (center, radius, start, sweep) = arc_parameters(from, s.to, s.bulge);
                for piece in ellipse_cubics(center, [radius, 0.0], [0.0, radius], start, sweep) {
                    map_segment(map, from, &piece, out);
                }
            }
        },
        Nest2dSegment::Cubic(s) => out.push(cubic(map.apply(s.control1), map.apply(s.control2), map.apply(s.to))),
    }
}

/// 🔀️ The image of a contour.
pub fn map_contour(map: &Affine, contour: &Nest2dContour) -> Nest2dContour {
    let mut from = contour.start;
    let mut segments = Vec::with_capacity(contour.segments.len());
    for segment in &contour.segments {
        map_segment(map, from, segment, &mut segments);
        from = segment.to();
    }
    Nest2dContour { start: map.apply(contour.start), segments }
}

fn flatten_cubic(p: [Nest2dPoint; 4], tolerance: f64, depth: u32, out: &mut Vec<Nest2dPoint>) {
    let off = |c: Nest2dPoint, t: f64| distance(c, [p[0][0] + (p[3][0] - p[0][0]) * t, p[0][1] + (p[3][1] - p[0][1]) * t]);
    if depth >= 16 || off(p[1], 1.0 / 3.0).max(off(p[2], 2.0 / 3.0)) <= tolerance {
        out.push(p[3]);
        return;
    }
    let mid = |a: Nest2dPoint, b: Nest2dPoint| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let (a, b, c) = (mid(p[0], p[1]), mid(p[1], p[2]), mid(p[2], p[3]));
    let (d, e) = (mid(a, b), mid(b, c));
    let f = mid(d, e);
    flatten_cubic([p[0], a, d, f], tolerance, depth + 1, out);
    flatten_cubic([f, e, c, p[3]], tolerance, depth + 1, out);
}

/// 📉️ The polyline vertices of one edge after `from`, within `tolerance`.
pub fn flatten_segment(from: Nest2dPoint, segment: &Nest2dSegment, tolerance: f64, out: &mut Vec<Nest2dPoint>) {
    match segment {
        Nest2dSegment::Line(s) => out.push(s.to),
        Nest2dSegment::Arc(s) => {
            let (center, radius, start, sweep) = arc_parameters(from, s.to, s.bulge);
            let step = 2.0 * (1.0 - (tolerance / radius).min(1.0)).acos();
            let pieces = (sweep.abs() / step.max(1e-3)).ceil().max(2.0) as usize;
            for index in 1..pieces {
                let t = start + sweep * index as f64 / pieces as f64;
                out.push([center[0] + radius * t.cos(), center[1] + radius * t.sin()]);
            }
            out.push(s.to);
        }
        Nest2dSegment::Cubic(s) => flatten_cubic([from, s.control1, s.control2, s.to], tolerance, 0, out),
    }
}

/// 📉️ The closed polygon of a contour, without the repeated first vertex.
pub fn flatten(contour: &Nest2dContour, tolerance: f64) -> Vec<Nest2dPoint> {
    let mut points = vec![contour.start];
    let mut from = contour.start;
    for segment in &contour.segments {
        flatten_segment(from, segment, tolerance, &mut points);
        from = segment.to();
    }
    if points.len() > 1 && distance(points[0], points[points.len() - 1]) <= 1e-9 {
        points.pop();
    }
    points
}

/// 📦️ `[min x, min y, max x, max y]` of a set of points.
pub fn bounds(points: impl IntoIterator<Item = Nest2dPoint>) -> [f64; 4] {
    points.into_iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])])
}

/// ✂️ The length of the closed outline.
pub fn perimeter(contour: &Nest2dContour) -> f64 {
    let mut from = contour.start;
    let mut length = 0.0;
    for segment in &contour.segments {
        match segment {
            Nest2dSegment::Line(s) => length += distance(from, s.to),
            Nest2dSegment::Arc(s) => {
                let (_, radius, _, sweep) = arc_parameters(from, s.to, s.bulge);
                length += radius * sweep.abs();
            }
            Nest2dSegment::Cubic(_) => {
                let mut points = vec![from];
                flatten_segment(from, segment, 1e-4, &mut points);
                length += points.windows(2).map(|pair| distance(pair[0], pair[1])).sum::<f64>();
            }
        }
        from = segment.to();
    }
    length + distance(from, contour.start)
}

/// 🎯️ Even-odd point in polygon.
pub fn inside(point: Nest2dPoint, polygon: &[Nest2dPoint]) -> bool {
    let mut result = false;
    let mut previous = match polygon.last() {
        Some(last) => *last,
        None => return false,
    };
    for &current in polygon {
        if (current[1] > point[1]) != (previous[1] > point[1]) && point[0] < (previous[0] - current[0]) * (point[1] - current[1]) / (previous[1] - current[1]) + current[0] {
            result = !result;
        }
        previous = current;
    }
    result
}

/// 🪆️ For every polygon the index of its smallest enclosing polygon and its nesting depth.
pub fn nesting(polygons: &[Vec<Nest2dPoint>]) -> Vec<(Option<usize>, usize)> {
    let boxes: Vec<[f64; 4]> = polygons.iter().map(|p| bounds(p.iter().copied())).collect();
    let areas: Vec<f64> = boxes.iter().map(|b| (b[2] - b[0]) * (b[3] - b[1])).collect();
    let contains = |outer: usize, inner: usize| {
        let (o, i) = (boxes[outer], boxes[inner]);
        if i[0] < o[0] - 1e-9 || i[1] < o[1] - 1e-9 || i[2] > o[2] + 1e-9 || i[3] > o[3] + 1e-9 || areas[outer] <= areas[inner] {
            return false;
        }
        let n = polygons[inner].len();
        let votes = (0..n.min(5)).filter(|k| {
            let at = k * n / n.min(5);
            let (a, b) = (polygons[inner][at], polygons[inner][(at + 1) % n]);
            inside([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], &polygons[outer])
        });
        votes.count() * 2 > n.min(5)
    };
    let parents: Vec<Option<usize>> = (0..polygons.len())
        .map(|inner| (0..polygons.len()).filter(|&outer| outer != inner && contains(outer, inner)).min_by(|&a, &b| areas[a].total_cmp(&areas[b])))
        .collect();
    (0..polygons.len())
        .map(|index| {
            let mut depth = 0;
            let mut at = parents[index];
            while let Some(parent) = at {
                depth += 1;
                at = parents[parent];
            }
            (parents[index], depth)
        })
        .collect()
}

/// 🧵️ An open run of edges.
#[derive(Clone, Debug, PartialEq)]
pub struct Chain {
    pub start: Nest2dPoint,
    pub segments: Vec<Nest2dSegment>,
}

impl Chain {
    /// 🏁️ The last point.
    pub fn end(&self) -> Nest2dPoint {
        self.segments.last().map_or(self.start, Nest2dSegment::to)
    }

    /// 🔁️ The same run walked backwards.
    pub fn reversed(&self) -> Self {
        let starts: Vec<Nest2dPoint> = std::iter::once(self.start).chain(self.segments.iter().map(Nest2dSegment::to)).collect();
        let segments = self
            .segments
            .iter()
            .enumerate()
            .rev()
            .map(|(index, segment)| {
                let to = starts[index];
                match segment {
                    Nest2dSegment::Line(_) => line(to),
                    Nest2dSegment::Arc(s) => arc(to, -s.bulge),
                    Nest2dSegment::Cubic(s) => cubic(s.control2, s.control1, to),
                }
            })
            .collect();
        Self { start: self.end(), segments }
    }

    /// ⭕️ The run as a contour; a final straight edge back to the start is left implicit.
    pub fn close(mut self) -> Nest2dContour {
        let start = self.start;
        if let Some(last) = self.segments.last_mut() {
            if distance(last.to(), start) <= JOIN_TOLERANCE {
                match last {
                    Nest2dSegment::Line(_) => {
                        self.segments.pop();
                    }
                    Nest2dSegment::Arc(s) => s.to = start,
                    Nest2dSegment::Cubic(s) => s.to = start,
                }
            }
        }
        Nest2dContour { start, segments: self.segments }
    }
}

fn cell(p: Nest2dPoint) -> (i64, i64) {
    ((p[0] / JOIN_TOLERANCE).floor() as i64, (p[1] / JOIN_TOLERANCE).floor() as i64)
}

/// 🔗️ Joins loose runs end to end into closed contours; a run that cannot be closed is refused.
pub fn join(runs: Vec<Chain>) -> Result<Vec<Nest2dContour>, InterchangeError> {
    let mut index: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (at, run) in runs.iter().enumerate() {
        index.entry(cell(run.start)).or_default().push(at);
        index.entry(cell(run.end())).or_default().push(at);
    }
    let mut used = vec![false; runs.len()];
    let mut contours = Vec::new();
    for first in 0..runs.len() {
        if used[first] {
            continue;
        }
        used[first] = true;
        let mut run = runs[first].clone();
        while distance(run.end(), run.start) > JOIN_TOLERANCE {
            let end = run.end();
            let (x, y) = cell(end);
            let next = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (x + dx, y + dy))).filter_map(|key| index.get(&key)).flatten().copied().find_map(|at| {
                if used[at] {
                    None
                } else if distance(runs[at].start, end) <= JOIN_TOLERANCE {
                    Some((at, runs[at].clone()))
                } else if distance(runs[at].end(), end) <= JOIN_TOLERANCE {
                    Some((at, runs[at].reversed()))
                } else {
                    None
                }
            });
            let Some((at, piece)) = next else {
                return Err(InterchangeError::new(Refusal::OpenContour, format!("{:.3} {:.3}", end[0], end[1])));
            };
            used[at] = true;
            run.segments.extend(piece.segments);
        }
        contours.push(run.close());
    }
    Ok(contours)
}

/// 🔢️ A number as text: shortest round-trip form, never `-0`.
pub fn number(value: f64) -> String {
    if value == 0.0 {
        "0".into()
    } else {
        format!("{value}")
    }
}

/// ✅️ Refuses a number that is not finite.
pub fn finite(value: f64, what: &str) -> Result<f64, InterchangeError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(InterchangeError::new(Refusal::NonFinite, what))
    }
}

/// 🔢️ A finite number from text.
pub fn parse_number(text: &str) -> Result<f64, InterchangeError> {
    let value = text.trim().parse::<f64>().map_err(|_| InterchangeError::new(Refusal::InvalidValue, text.trim()))?;
    finite(value, text.trim())
}
