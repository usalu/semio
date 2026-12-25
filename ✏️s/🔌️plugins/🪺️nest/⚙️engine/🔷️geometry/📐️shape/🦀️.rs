//! 📐️ Polygon maths: flattening, orientation, distances, inscribed circles and the two-level edge
//! hierarchy the collision engine walks.

use crate::problem::{Contour, Edge, Point};
use semio_s_plugin_nest_foundation::trig;

/// ▫️ Axis aligned box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: Point,
    pub max: Point,
}

impl Aabb {
    /// 🕳️ The box containing nothing.
    pub const EMPTY: Self = Self { min: [f64::INFINITY; 2], max: [f64::NEG_INFINITY; 2] };

    /// ➕️ Grows to include a point.
    pub fn add(&mut self, p: Point) {
        self.min = [self.min[0].min(p[0]), self.min[1].min(p[1])];
        self.max = [self.max[0].max(p[0]), self.max[1].max(p[1])];
    }

    /// 🧱️ Box of a point list.
    pub fn of(points: &[Point]) -> Self {
        points.iter().fold(Self::EMPTY, |mut b, &p| {
            b.add(p);
            b
        })
    }

    /// ➡️ Translated box.
    #[inline]
    pub fn at(&self, t: Point) -> Self {
        Self { min: [self.min[0] + t[0], self.min[1] + t[1]], max: [self.max[0] + t[0], self.max[1] + t[1]] }
    }

    /// ↔️ Whether the boxes are closer than `gap` on both axes.
    #[inline]
    pub fn near(&self, other: &Self, gap: f64) -> bool {
        self.min[0] < other.max[0] + gap && other.min[0] < self.max[0] + gap && self.min[1] < other.max[1] + gap && other.min[1] < self.max[1] + gap
    }

    /// 📏️ Extent along x.
    #[inline]
    pub fn width(&self) -> f64 {
        self.max[0] - self.min[0]
    }

    /// 📏️ Extent along y.
    #[inline]
    pub fn height(&self) -> f64 {
        self.max[1] - self.min[1]
    }
}

fn push_unique(out: &mut Vec<Point>, p: Point) {
    if out.last().is_none_or(|&q| (q[0] - p[0]).abs() > 1e-9 || (q[1] - p[1]).abs() > 1e-9) {
        out.push(p);
    }
}

fn steps(estimate: f64) -> usize {
    (estimate.ceil() as usize).clamp(1, 256)
}

/// 🪡️ Flattens a contour to a polygon whose chords stay within `tolerance`; returns whether any edge was curved.
pub fn flatten(contour: &Contour, tolerance: f64) -> (Vec<Point>, bool) {
    let tolerance = tolerance.max(1e-4);
    let mut out = vec![contour.start];
    let mut from = contour.start;
    let mut curved = false;
    for edge in &contour.edges {
        match *edge {
            Edge::Line { to } => push_unique(&mut out, to),
            Edge::Arc { to, bulge } => {
                let chord = [to[0] - from[0], to[1] - from[1]];
                let length = (chord[0] * chord[0] + chord[1] * chord[1]).sqrt();
                if bulge.abs() < 1e-9 || length < 1e-12 {
                    push_unique(&mut out, to);
                } else {
                    curved = true;
                    let radius = length * (1.0 + bulge * bulge) / (4.0 * bulge.abs());
                    let offset = length * (1.0 - bulge * bulge) / (4.0 * bulge);
                    let centre = [(from[0] + to[0]) * 0.5 - chord[1] / length * offset, (from[1] + to[1]) * 0.5 + chord[0] / length * offset];
                    let sweep = 4.0 * trig::atan2(bulge, 1.0);
                    let step = 2.0 * (2.0 * tolerance.min(radius) / radius).sqrt();
                    let count = steps(sweep.abs() / step).max(steps(sweep.abs() * 4.0 / std::f64::consts::PI));
                    let start = trig::atan2(from[1] - centre[1], from[0] - centre[0]);
                    for i in 1..count {
                        let (s, c) = trig::sin_cos(start + sweep * i as f64 / count as f64);
                        push_unique(&mut out, [centre[0] + radius * c, centre[1] + radius * s]);
                    }
                    push_unique(&mut out, to);
                }
            }
            Edge::Quadratic { control, to } => {
                curved = true;
                let dd = ((from[0] - 2.0 * control[0] + to[0]).powi(2) + (from[1] - 2.0 * control[1] + to[1]).powi(2)).sqrt();
                let count = steps((dd / (4.0 * tolerance)).sqrt());
                for i in 1..=count {
                    let t = i as f64 / count as f64;
                    let u = 1.0 - t;
                    push_unique(&mut out, [u * u * from[0] + 2.0 * u * t * control[0] + t * t * to[0], u * u * from[1] + 2.0 * u * t * control[1] + t * t * to[1]]);
                }
            }
            Edge::Cubic { first, second, to } => {
                curved = true;
                let bend = |a: Point, b: Point, c: Point| ((a[0] - 2.0 * b[0] + c[0]).powi(2) + (a[1] - 2.0 * b[1] + c[1]).powi(2)).sqrt();
                let count = steps((3.0 * bend(from, first, second).max(bend(first, second, to)) / (4.0 * tolerance)).sqrt());
                for i in 1..=count {
                    let t = i as f64 / count as f64;
                    let u = 1.0 - t;
                    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                    push_unique(&mut out, [w[0] * from[0] + w[1] * first[0] + w[2] * second[0] + w[3] * to[0], w[0] * from[1] + w[1] * first[1] + w[2] * second[1] + w[3] * to[1]]);
                }
            }
        }
        from = edge.to();
    }
    while out.len() > 1 && (out[0][0] - out[out.len() - 1][0]).abs() <= 1e-9 && (out[0][1] - out[out.len() - 1][1]).abs() <= 1e-9 {
        out.pop();
    }
    (out, curved)
}

/// 🧮️ Twice the signed area (positive counter-clockwise), halved.
pub fn signed_area(ring: &[Point]) -> f64 {
    let n = ring.len();
    (0..n).map(|i| ring[i][0] * ring[(i + 1) % n][1] - ring[(i + 1) % n][0] * ring[i][1]).sum::<f64>() * 0.5
}

/// 📏️ Boundary length.
pub fn perimeter(ring: &[Point]) -> f64 {
    let n = ring.len();
    (0..n).map(|i| ((ring[(i + 1) % n][0] - ring[i][0]).powi(2) + (ring[(i + 1) % n][1] - ring[i][1]).powi(2)).sqrt()).sum()
}

#[inline]
fn point_segment_squared(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
    let (x, y) = (p[0] - a[0] - t * dx, p[1] - a[1] - t * dy);
    x * x + y * y
}

#[inline]
fn side(a: Point, b: Point, p: Point) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

/// ✂️ Whether segment `ab` comes closer than `gap` (> 0) to segment `cd`.
#[inline]
pub fn segments_near(a: Point, b: Point, c: Point, d: Point, gap: f64) -> bool {
    if a[0].min(b[0]) >= c[0].max(d[0]) + gap || c[0].min(d[0]) >= a[0].max(b[0]) + gap || a[1].min(b[1]) >= c[1].max(d[1]) + gap || c[1].min(d[1]) >= a[1].max(b[1]) + gap {
        return false;
    }
    let (s1, s2, s3, s4) = (side(a, b, c), side(a, b, d), side(c, d, a), side(c, d, b));
    if s1 * s2 < 0.0 && s3 * s4 < 0.0 {
        return true;
    }
    let squared = gap * gap;
    point_segment_squared(a, c, d) < squared || point_segment_squared(b, c, d) < squared || point_segment_squared(c, a, b) < squared || point_segment_squared(d, a, b) < squared
}

/// 🪢️ Edges per hierarchy leaf.
const LEAF: usize = 8;

/// 🕸️ Rings (outer first, counter-clockwise; holes clockwise) with per-run edge boxes.
#[derive(Clone, Debug, Default)]
pub struct Polygon {
    pub from: Vec<Point>,
    pub to: Vec<Point>,
    pub leaves: Vec<Aabb>,
    pub bounds: Option<Aabb>,
}

impl Polygon {
    /// 🏗️ Builds the hierarchy over closed rings.
    pub fn new(rings: &[Vec<Point>]) -> Self {
        let mut polygon = Self::default();
        for ring in rings {
            for i in 0..ring.len() {
                polygon.from.push(ring[i]);
                polygon.to.push(ring[(i + 1) % ring.len()]);
            }
        }
        polygon.index();
        polygon
    }

    fn index(&mut self) {
        self.leaves.clear();
        let mut all = Aabb::EMPTY;
        for chunk in 0..self.from.len().div_ceil(LEAF) {
            let mut leaf = Aabb::EMPTY;
            for i in chunk * LEAF..((chunk + 1) * LEAF).min(self.from.len()) {
                leaf.add(self.from[i]);
                leaf.add(self.to[i]);
            }
            all.add(leaf.min);
            all.add(leaf.max);
            self.leaves.push(leaf);
        }
        self.bounds = (!self.from.is_empty()).then_some(all);
    }

    /// 🔁️ Every point passed through `map`.
    pub fn mapped(&self, map: impl Fn(Point) -> Point) -> Self {
        let mut out = Self { from: self.from.iter().map(|&p| map(p)).collect(), to: self.to.iter().map(|&p| map(p)).collect(), leaves: Vec::new(), bounds: None };
        out.index();
        out
    }

    /// ▫️ Overall box (empty when there are no edges).
    #[inline]
    pub fn aabb(&self) -> Aabb {
        self.bounds.unwrap_or(Aabb::EMPTY)
    }

    /// 🎯️ Even-odd containment of a point over all rings.
    #[inline]
    pub fn contains(&self, p: Point) -> bool {
        let mut inside = false;
        for (chunk, leaf) in self.leaves.iter().enumerate() {
            if p[1] < leaf.min[1] || p[1] > leaf.max[1] || p[0] > leaf.max[0] {
                continue;
            }
            for i in chunk * LEAF..((chunk + 1) * LEAF).min(self.from.len()) {
                let (a, b) = (self.from[i], self.to[i]);
                if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                    inside = !inside;
                }
            }
        }
        inside
    }

    /// 📏️ Distance from a point to the nearest edge.
    pub fn distance(&self, p: Point) -> f64 {
        (0..self.from.len()).map(|i| point_segment_squared(p, self.from[i], self.to[i])).fold(f64::INFINITY, f64::min).sqrt()
    }

    /// ✂️ Whether any edge of `self` comes closer than `gap` to any edge of `other` translated by `shift`.
    #[inline]
    pub fn edges_near(&self, other: &Self, shift: Point, gap: f64) -> bool {
        let theirs_all = other.aabb().at(shift);
        for (i, leaf) in self.leaves.iter().enumerate() {
            if !leaf.near(&theirs_all, gap) {
                continue;
            }
            for (j, other_leaf) in other.leaves.iter().enumerate() {
                if !leaf.near(&other_leaf.at(shift), gap) {
                    continue;
                }
                let window = other_leaf.at(shift);
                for a in i * LEAF..((i + 1) * LEAF).min(self.from.len()) {
                    let (p, q) = (self.from[a], self.to[a]);
                    if p[0].min(q[0]) >= window.max[0] + gap || window.min[0] >= p[0].max(q[0]) + gap || p[1].min(q[1]) >= window.max[1] + gap || window.min[1] >= p[1].max(q[1]) + gap {
                        continue;
                    }
                    for b in j * LEAF..((j + 1) * LEAF).min(other.from.len()) {
                        let c = [other.from[b][0] + shift[0], other.from[b][1] + shift[1]];
                        let d = [other.to[b][0] + shift[0], other.to[b][1] + shift[1]];
                        if segments_near(p, q, c, d, gap) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
}

/// ⚪️ A disc.
#[derive(Clone, Copy, Debug)]
pub struct Circle {
    pub centre: Point,
    pub radius: f64,
}

/// 🫧️ Largest inscribed discs, greedily, covering the material of the polygon.
pub fn poles(polygon: &Polygon, limit: usize) -> Vec<Circle> {
    const RESOLUTION: usize = 40;
    let bounds = polygon.aabb();
    let cell = [bounds.width() / RESOLUTION as f64, bounds.height() / RESOLUTION as f64];
    let mut samples = Vec::new();
    for row in 0..RESOLUTION {
        for column in 0..RESOLUTION {
            let p = [bounds.min[0] + (column as f64 + 0.5) * cell[0], bounds.min[1] + (row as f64 + 0.5) * cell[1]];
            if polygon.contains(p) {
                samples.push(Circle { centre: p, radius: polygon.distance(p) });
            }
        }
    }
    let mut chosen: Vec<Circle> = Vec::new();
    let total = samples.len();
    while chosen.len() < limit && !samples.is_empty() {
        let mut best = samples[0];
        for &s in &samples {
            if s.radius > best.radius {
                best = s;
            }
        }
        chosen.push(best);
        samples.retain(|s| (s.centre[0] - best.centre[0]).powi(2) + (s.centre[1] - best.centre[1]).powi(2) > best.radius * best.radius);
        if samples.len() * 50 < total {
            break;
        }
    }
    chosen
}
