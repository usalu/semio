//! 〰️ Exact plane curve primitives (segment, elliptical arc, cubic), their queries, and the NURBS decomposition.
//! [NURBS blossoming](https://en.wikipedia.org/wiki/Blossom_(functional))

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::scene::math::*;

/// 〰️ A parametrised piece over `t ∈ [0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    Segment(P, P),
    /// `center + u·cos a + v·sin a` with `a = start + sweep·t`; circles, arcs and ellipses under any affine map.
    Conic { center: P, u: P, v: P, start: f64, sweep: f64 },
    Cubic([P; 4]),
}

const GAUSS: [(f64, f64); 8] = [
    (-0.960_289_856_497_536_3, 0.101_228_536_290_376_26),
    (-0.796_666_477_413_626_7, 0.222_381_034_453_374_48),
    (-0.525_532_409_916_329, 0.313_706_645_877_887_3),
    (-0.183_434_642_495_649_8, 0.362_683_783_378_362),
    (0.183_434_642_495_649_8, 0.362_683_783_378_362),
    (0.525_532_409_916_329, 0.313_706_645_877_887_3),
    (0.796_666_477_413_626_7, 0.222_381_034_453_374_48),
    (0.960_289_856_497_536_3, 0.101_228_536_290_376_26),
];

impl Curve {
    pub fn point(&self, t: f64) -> P {
        match *self {
            Curve::Segment(a, b) => lerp(a, b, t),
            Curve::Conic { center, u, v, start, sweep } => {
                let (s, c) = (start + sweep * t).sin_cos();
                [center[0] + u[0] * c + v[0] * s, center[1] + u[1] * c + v[1] * s]
            }
            Curve::Cubic([a, b, c, d]) => {
                let (ab, bc, cd) = (lerp(a, b, t), lerp(b, c, t), lerp(c, d, t));
                lerp(lerp(ab, bc, t), lerp(bc, cd, t), t)
            }
        }
    }

    pub fn derivative(&self, t: f64) -> P {
        match *self {
            Curve::Segment(a, b) => sub(b, a),
            Curve::Conic { u, v, start, sweep, .. } => {
                let (s, c) = (start + sweep * t).sin_cos();
                mul([v[0] * c - u[0] * s, v[1] * c - u[1] * s], sweep)
            }
            Curve::Cubic([a, b, c, d]) => {
                let m = 1.0 - t;
                add(add(mul(sub(b, a), 3.0 * m * m), mul(sub(c, b), 6.0 * m * t)), mul(sub(d, c), 3.0 * t * t))
            }
        }
    }

    pub fn start(&self) -> P {
        self.point(0.0)
    }
    pub fn end(&self) -> P {
        self.point(1.0)
    }

    pub fn is_full(&self) -> bool {
        matches!(*self, Curve::Conic { sweep, .. } if sweep.abs() >= TAU - 1e-9)
    }

    /// 🧭️ The parameter of the conic angle `angle`, when the arc covers it.
    pub fn parameter_of(&self, angle: f64) -> Option<f64> {
        let Curve::Conic { start, sweep, .. } = *self else { return None };
        if sweep == 0.0 {
            return None;
        }
        let turned = ((angle - start) * sweep.signum()).rem_euclid(TAU);
        let turned = if turned > TAU - 1e-9 { 0.0 } else { turned };
        (turned <= sweep.abs() + 1e-9).then(|| (turned / sweep.abs()).min(1.0))
    }

    pub fn bounds(&self) -> Rect {
        let mut rect = EMPTY;
        include(&mut rect, self.start());
        include(&mut rect, self.end());
        match *self {
            Curve::Segment(..) => {}
            Curve::Conic { u, v, .. } => {
                for axis in 0..2 {
                    let angle = v[axis].atan2(u[axis]);
                    for candidate in [angle, angle + std::f64::consts::PI] {
                        if let Some(t) = self.parameter_of(candidate) {
                            include(&mut rect, self.point(t));
                        }
                    }
                }
            }
            Curve::Cubic([a, b, c, d]) => {
                for axis in 0..2 {
                    let (i, j, k) = (b[axis] - a[axis], c[axis] - b[axis], d[axis] - c[axis]);
                    for t in roots(i - 2.0 * j + k, 2.0 * (j - i), i).into_iter().flatten() {
                        if t > 0.0 && t < 1.0 {
                            include(&mut rect, self.point(t));
                        }
                    }
                }
            }
        }
        rect
    }

    pub fn length(&self) -> f64 {
        match *self {
            Curve::Segment(a, b) => distance(a, b),
            _ => {
                let pieces = 8;
                (0..pieces)
                    .map(|piece| {
                        let (from, half) = (piece as f64 / pieces as f64, 0.5 / pieces as f64);
                        GAUSS.iter().map(|(node, weight)| weight * length(self.derivative(from + half * (1.0 + node)))).sum::<f64>() * half
                    })
                    .sum()
            }
        }
    }

    /// 📐️ This piece's share of `½∮(x·dy − y·dx)` about `about`.
    pub fn area(&self, about: P) -> f64 {
        match *self {
            Curve::Segment(a, b) => 0.5 * cross(sub(a, about), sub(b, about)),
            Curve::Conic { center, u, v, sweep, .. } => 0.5 * (cross(sub(center, about), sub(self.end(), self.start())) + cross(u, v) * sweep),
            Curve::Cubic(_) => GAUSS.iter().map(|(node, weight)| weight * cross(sub(self.point(0.5 + 0.5 * node), about), self.derivative(0.5 + 0.5 * node))).sum::<f64>() * 0.25,
        }
    }

    /// 🎯️ `(distance, parameter)` of the closest point.
    pub fn nearest(&self, target: P) -> (f64, f64) {
        if let Curve::Segment(a, b) = *self {
            let d = sub(b, a);
            let t = if dot(d, d) > 0.0 { (dot(sub(target, a), d) / dot(d, d)).clamp(0.0, 1.0) } else { 0.0 };
            return (distance(lerp(a, b, t), target), t);
        }
        const SAMPLES: usize = 32;
        let at = |t: f64| distance(self.point(t), target);
        let best = (0..=SAMPLES).map(|i| i as f64 / SAMPLES as f64).min_by(|a, b| at(*a).total_cmp(&at(*b))).unwrap_or_default();
        let (mut low, mut high) = ((best - 1.0 / SAMPLES as f64).max(0.0), (best + 1.0 / SAMPLES as f64).min(1.0));
        for _ in 0..48 {
            let third = (high - low) / 3.0;
            if at(low + third) < at(high - third) {
                high -= third;
            } else {
                low += third;
            }
        }
        let t = 0.5 * (low + high);
        if at(t) <= at(best) { (at(t), t) } else { (at(best), best) }
    }

    /// ⟂️ Parameters where the line from `from` meets the curve at right angles (`tangent`: touches it).
    pub fn feet(&self, from: P, tangent: bool) -> Vec<f64> {
        if let Curve::Segment(a, b) = *self {
            let d = sub(b, a);
            if tangent || dot(d, d) == 0.0 {
                return Vec::new();
            }
            let t = dot(sub(from, a), d) / dot(d, d);
            return if (0.0..=1.0).contains(&t) { vec![t] } else { Vec::new() };
        }
        let value = |t: f64| {
            let (to, d) = (sub(self.point(t), from), self.derivative(t));
            if tangent { cross(to, d) } else { dot(to, d) }
        };
        const SAMPLES: usize = 64;
        let mut found = Vec::new();
        for i in 0..SAMPLES {
            let (mut low, mut high) = (i as f64 / SAMPLES as f64, (i + 1) as f64 / SAMPLES as f64);
            let (mut a, b) = (value(low), value(high));
            if a == 0.0 {
                found.push(low);
                continue;
            }
            if a * b >= 0.0 {
                continue;
            }
            for _ in 0..52 {
                let middle = 0.5 * (low + high);
                let m = value(middle);
                if a * m <= 0.0 {
                    high = middle;
                } else {
                    (low, a) = (middle, m);
                }
            }
            found.push(0.5 * (low + high));
        }
        found
    }

    /// ✂️ The piece over `[from, to]`.
    pub fn slice(&self, from: f64, to: f64) -> Curve {
        match *self {
            Curve::Segment(a, b) => Curve::Segment(lerp(a, b, from), lerp(a, b, to)),
            Curve::Conic { center, u, v, start, sweep } => Curve::Conic { center, u, v, start: start + sweep * from, sweep: sweep * (to - from) },
            Curve::Cubic(_) => {
                let third = (to - from) / 3.0;
                let (a, d) = (self.point(from), self.point(to));
                Curve::Cubic([a, add(a, mul(self.derivative(from), third)), sub(d, mul(self.derivative(to), third)), d])
            }
        }
    }

    pub fn reversed(&self) -> Curve {
        match *self {
            Curve::Segment(a, b) => Curve::Segment(b, a),
            Curve::Conic { center, u, v, start, sweep } => Curve::Conic { center, u, v, start: start + sweep, sweep: -sweep },
            Curve::Cubic([a, b, c, d]) => Curve::Cubic([d, c, b, a]),
        }
    }

    /// 🧱️ Cubic Bézier form: exact for cubics, at most a quarter turn per piece for conics.
    pub fn cubics(&self, out: &mut Vec<[P; 4]>) {
        match *self {
            Curve::Segment(a, b) => out.push([a, lerp(a, b, 1.0 / 3.0), lerp(a, b, 2.0 / 3.0), b]),
            Curve::Cubic(points) => out.push(points),
            Curve::Conic { sweep, .. } => {
                let pieces = (sweep.abs() / FRAC_PI_2 - 1e-9).ceil().max(1.0) as usize;
                let step = sweep / pieces as f64;
                let k = 4.0 / 3.0 * (step / 4.0).tan();
                for piece in 0..pieces {
                    let (from, to) = (piece as f64 / pieces as f64, (piece + 1) as f64 / pieces as f64);
                    let (a, d) = (self.point(from), self.point(to));
                    let scale = if sweep == 0.0 { 0.0 } else { k / sweep };
                    out.push([a, add(a, mul(self.derivative(from), scale)), sub(d, mul(self.derivative(to), scale)), d]);
                }
            }
        }
    }

    /// 📏️ Polyline approximation including both ends.
    pub fn flatten(&self, pieces: usize, out: &mut Vec<P>) {
        match self {
            Curve::Segment(a, b) => out.extend([*a, *b]),
            _ => out.extend((0..=pieces).map(|i| self.point(i as f64 / pieces as f64))),
        }
    }
}

fn roots(a: f64, b: f64, c: f64) -> [Option<f64>; 2] {
    if a.abs() <= 1e-14 * (b.abs() + c.abs()) {
        return [(b != 0.0).then(|| -c / b), None];
    }
    let discriminant = b * b - 4.0 * a * c;
    if discriminant < 0.0 {
        return [None, None];
    }
    let q = -0.5 * (b + discriminant.sqrt().copysign(b));
    [Some(q / a), (q != 0.0).then(|| c / q)]
}

/// ✖️ Intersection points of two curves; only those within `reach` of `near` matter.
pub fn intersections(a: &Curve, b: &Curve, near: P, reach: f64) -> Vec<P> {
    match (a, b) {
        (Curve::Segment(p, q), Curve::Segment(r, s)) => {
            let (d, e) = (sub(*q, *p), sub(*s, *r));
            let denominator = cross(d, e);
            if denominator.abs() <= 1e-12 * length(d) * length(e) {
                return Vec::new();
            }
            let (t, u) = (cross(sub(*r, *p), e) / denominator, cross(sub(*r, *p), d) / denominator);
            if (-1e-9..=1.0 + 1e-9).contains(&t) && (-1e-9..=1.0 + 1e-9).contains(&u) { vec![add(*p, mul(d, t))] } else { Vec::new() }
        }
        (Curve::Segment(p, q), conic @ Curve::Conic { center, u, v, .. }) | (conic @ Curve::Conic { center, u, v, .. }, Curve::Segment(p, q)) => {
            let determinant = cross(*u, *v);
            if determinant == 0.0 {
                return Vec::new();
            }
            let local = |point: P| {
                let d = sub(point, *center);
                [cross(d, *v) / determinant, cross(*u, d) / determinant]
            };
            let (from, to) = (local(*p), local(*q));
            let d = sub(to, from);
            roots(dot(d, d), 2.0 * dot(from, d), dot(from, from) - 1.0)
                .into_iter()
                .flatten()
                .filter(|t| (-1e-9..=1.0 + 1e-9).contains(t))
                .filter(|t| {
                    let at = lerp(from, to, *t);
                    conic.parameter_of(at[1].atan2(at[0])).is_some()
                })
                .map(|t| lerp(*p, *q, t))
                .collect()
        }
        _ => {
            const PIECES: usize = 64;
            let window = [near[0] - 2.0 * reach, near[1] - 2.0 * reach, near[0] + 2.0 * reach, near[1] + 2.0 * reach];
            let pieces = |curve: &Curve| {
                let count = if matches!(curve, Curve::Segment(..)) { 1 } else { PIECES };
                (0..count)
                    .map(|i| (i as f64 / count as f64, (i + 1) as f64 / count as f64))
                    .filter(|(from, to)| {
                        let mut rect = EMPTY;
                        include(&mut rect, curve.point(*from));
                        include(&mut rect, curve.point(*to));
                        overlaps(grow(rect, reach), window)
                    })
                    .collect::<Vec<_>>()
            };
            let (first, second) = (pieces(a), pieces(b));
            let mut found: Vec<P> = Vec::new();
            for &(a0, a1) in &first {
                for &(b0, b1) in &second {
                    let (p, q, r, s) = (a.point(a0), a.point(a1), b.point(b0), b.point(b1));
                    let (d, e) = (sub(q, p), sub(s, r));
                    let denominator = cross(d, e);
                    if denominator == 0.0 {
                        continue;
                    }
                    let (t, u) = (cross(sub(r, p), e) / denominator, cross(sub(r, p), d) / denominator);
                    if !(-0.05..=1.05).contains(&t) || !(-0.05..=1.05).contains(&u) {
                        continue;
                    }
                    let (mut x, mut y) = (a0 + (a1 - a0) * t, b0 + (b1 - b0) * u);
                    for _ in 0..16 {
                        let gap = sub(b.point(y), a.point(x));
                        let (da, db) = (a.derivative(x), b.derivative(y));
                        let det = cross(da, db);
                        if det == 0.0 {
                            break;
                        }
                        x += cross(gap, db) / det;
                        y += cross(gap, da) / det;
                    }
                    let at = a.point(x);
                    if (-1e-9..=1.0 + 1e-9).contains(&x) && (-1e-9..=1.0 + 1e-9).contains(&y) && distance(at, b.point(y)) <= 1e-6 * (1.0 + reach) && found.iter().all(|other| distance(*other, at) > 1e-6 * (1.0 + reach)) {
                        found.push(at);
                    }
                }
            }
            found
        }
    }
}

/// 🌀️ Circular arc of the polyline bulge (tangent of a quarter of the included angle) from `from` to `to`.
pub fn bulge_arc(from: P, to: P, bulge: f64) -> Curve {
    let chord = distance(from, to);
    if bulge == 0.0 || chord == 0.0 || !bulge.is_finite() {
        return Curve::Segment(from, to);
    }
    let sweep = 4.0 * bulge.atan();
    let offset = chord / 2.0 / (sweep / 2.0).tan();
    let center = add(lerp(from, to, 0.5), mul(left(unit(sub(to, from))), offset));
    let radius = distance(center, from);
    let start = (from[1] - center[1]).atan2(from[0] - center[0]);
    Curve::Conic { center, u: [radius, 0.0], v: [0.0, radius], start, sweep }
}

/// 🧵️ A NURBS curve in homogeneous coordinates `[x·w, y·w, z·w, w]`.
pub struct Nurbs {
    pub degree: usize,
    pub knots: Vec<f64>,
    pub points: Vec<[f64; 4]>,
}

impl Nurbs {
    /// 🏗️ From stored control points, knots and weights; periodic knot vectors wrap, unusable ones become clamped uniform.
    pub fn new(degree: usize, controls: &[[f64; 3]], knots: &[f64], weights: &[f64], closed: bool) -> Option<Self> {
        let mut points: Vec<[f64; 4]> = controls
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let w = weights.get(i).copied().filter(|w| *w > 0.0 && w.is_finite()).unwrap_or(1.0);
                [p[0] * w, p[1] * w, p[2] * w, w]
            })
            .collect();
        if points.len() < 2 {
            return None;
        }
        let degree = degree.clamp(1, points.len() - 1);
        let monotone = knots.windows(2).all(|pair| pair[0] <= pair[1]);
        let knots = if monotone && knots.len() == points.len() + degree + 1 {
            knots.to_vec()
        } else if monotone && closed && knots.len() == points.len() + 2 * degree + 1 {
            points.extend_from_within(0..degree);
            knots.to_vec()
        } else {
            let spans = points.len() - degree;
            (0..points.len() + degree + 1).map(|i| (i.saturating_sub(degree)).min(spans) as f64).collect()
        };
        Some(Self { degree, knots, points })
    }

    fn blossom(&self, span: usize, parameters: &[f64]) -> [f64; 4] {
        let p = self.degree;
        let mut d: Vec<[f64; 4]> = self.points[span - p..=span].to_vec();
        for r in 1..=p {
            for j in (r..=p).rev() {
                let (low, high) = (self.knots[j + span - p], self.knots[j + 1 + span - r]);
                let alpha = if high > low { (parameters[r - 1] - low) / (high - low) } else { 0.0 };
                d[j] = std::array::from_fn(|axis| (1.0 - alpha) * d[j - 1][axis] + alpha * d[j][axis]);
            }
        }
        d[p]
    }

    /// 🧱️ The homogeneous Bézier control polygon of every non-empty knot span.
    pub fn beziers(&self) -> Vec<Vec<[f64; 4]>> {
        (self.degree..self.points.len())
            .filter(|&span| self.knots[span + 1] > self.knots[span])
            .map(|span| {
                (0..=self.degree)
                    .map(|i| {
                        let parameters: Vec<f64> = (0..self.degree).map(|j| if j < self.degree - i { self.knots[span] } else { self.knots[span + 1] }).collect();
                        self.blossom(span, &parameters)
                    })
                    .collect()
            })
            .collect()
    }
}

/// 📍️ De Casteljau position and derivative of a homogeneous Bézier polygon, projected.
fn rational(polygon: &[[f64; 4]], t: f64) -> (P3, P3) {
    let mut row = polygon.to_vec();
    let degree = row.len() - 1;
    for level in 1..degree {
        for i in 0..=degree - level {
            row[i] = std::array::from_fn(|axis| (1.0 - t) * row[i][axis] + t * row[i + 1][axis]);
        }
    }
    let value: [f64; 4] = std::array::from_fn(|axis| (1.0 - t) * row[0][axis] + t * row[1][axis]);
    let slope: [f64; 4] = std::array::from_fn(|axis| degree as f64 * (row[1][axis] - row[0][axis]));
    let point: P3 = std::array::from_fn(|axis| value[axis] / value[3]);
    (point, std::array::from_fn(|axis| (slope[axis] - point[axis] * slope[3]) / value[3]))
}

/// 🧵️ Cubic pieces (in the spline's own coordinates) of one homogeneous Bézier span.
pub fn cubic_spans(polygon: &[[f64; 4]], out: &mut Vec<[P3; 4]>) {
    let degree = polygon.len() - 1;
    let flat = polygon.iter().all(|p| (p[3] - polygon[0][3]).abs() <= 1e-12 * polygon[0][3].abs());
    let cartesian = |i: usize| -> P3 { std::array::from_fn(|axis| polygon[i][axis] / polygon[i][3]) };
    let mix = |a: P3, b: P3, t: f64| -> P3 { std::array::from_fn(|axis| a[axis] + (b[axis] - a[axis]) * t) };
    if flat && degree <= 3 {
        let (a, d) = (cartesian(0), cartesian(degree));
        out.push(match degree {
            1 => [a, mix(a, d, 1.0 / 3.0), mix(a, d, 2.0 / 3.0), d],
            2 => [a, mix(a, cartesian(1), 2.0 / 3.0), mix(d, cartesian(1), 2.0 / 3.0), d],
            _ => [a, cartesian(1), cartesian(2), d],
        });
        return;
    }
    let size = (1..=degree).map(|i| (0..3).map(|axis| (cartesian(i)[axis] - cartesian(i - 1)[axis]).abs()).sum::<f64>()).sum::<f64>();
    fit(polygon, 0.0, 1.0, 2e-6 * size, 0, out);
}

fn fit(polygon: &[[f64; 4]], from: f64, to: f64, tolerance: f64, depth: u8, out: &mut Vec<[P3; 4]>) {
    let ((a, da), (d, dd)) = (rational(polygon, from), rational(polygon, to));
    let third = (to - from) / 3.0;
    let cubic: [P3; 4] = [a, std::array::from_fn(|axis| a[axis] + da[axis] * third), std::array::from_fn(|axis| d[axis] - dd[axis] * third), d];
    let close = [0.25, 0.5, 0.75].iter().all(|&s| {
        let (exact, _) = rational(polygon, from + (to - from) * s);
        let m = 1.0 - s;
        (0..3).map(|axis| (m * m * m * cubic[0][axis] + 3.0 * m * m * s * cubic[1][axis] + 3.0 * m * s * s * cubic[2][axis] + s * s * s * cubic[3][axis] - exact[axis]).abs()).sum::<f64>() <= tolerance
    });
    if close || depth >= 10 {
        out.push(cubic);
        return;
    }
    let middle = 0.5 * (from + to);
    fit(polygon, from, middle, tolerance, depth + 1, out);
    fit(polygon, middle, to, tolerance, depth + 1, out);
}
