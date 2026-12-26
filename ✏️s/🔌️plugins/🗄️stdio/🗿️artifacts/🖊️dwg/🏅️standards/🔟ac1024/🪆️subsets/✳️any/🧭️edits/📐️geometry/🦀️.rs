//! 📐️ Plane geometry of the CAD operations: vectors, line/arc pieces in bulge form, their intersections and affine maps.

use std::f64::consts::{PI, TAU};

/// 🎚️ Distance below which two points coincide.
pub const EPSILON: f64 = 1e-9;

pub type Point = [f64; 2];

pub fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}
pub fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}
pub fn scale(a: Point, factor: f64) -> Point {
    [a[0] * factor, a[1] * factor]
}
pub fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
pub fn cross(a: Point, b: Point) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
pub fn length(a: Point) -> f64 {
    a[0].hypot(a[1])
}
pub fn distance(a: Point, b: Point) -> f64 {
    length(sub(a, b))
}
pub fn unit(a: Point) -> Option<Point> {
    let size = length(a);
    (size > EPSILON).then(|| scale(a, 1.0 / size))
}
/// ↪️ `a` turned a quarter turn counter-clockwise.
pub fn left(a: Point) -> Point {
    [-a[1], a[0]]
}
pub fn angle(a: Point) -> f64 {
    a[1].atan2(a[0])
}
pub fn polar(center: Point, radius: f64, at: f64) -> Point {
    [center[0] + radius * at.cos(), center[1] + radius * at.sin()]
}
/// 🔄️ `value` in `[0, 2π)`.
pub fn turn(value: f64) -> f64 {
    let wrapped = value.rem_euclid(TAU);
    if TAU - wrapped < 1e-12 {
        0.0
    } else {
        wrapped
    }
}
/// 🧭️ The counter-clockwise sweep from `start` to `end`, a full turn when they coincide.
pub fn sweep(start: f64, end: f64) -> f64 {
    let value = turn(end - start);
    if value < 1e-12 {
        TAU
    } else {
        value
    }
}

/// 〰️ A straight (`bulge == 0`) or circular piece from `a` to `b` with its drawn width at both ends; the bulge is `tan(sweep / 4)`, positive counter-clockwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub a: Point,
    pub b: Point,
    pub bulge: f64,
    pub width: [f64; 2],
}

impl Piece {
    pub fn line(a: Point, b: Point) -> Self {
        Self { a, b, bulge: 0.0, width: [0.0; 2] }
    }

    /// 🌙️ The arc of `radius` around `center` from `start` over the signed `sweep`.
    pub fn arc(center: Point, radius: f64, start: f64, sweep: f64) -> Self {
        Self { a: polar(center, radius, start), b: polar(center, radius, start + sweep), bulge: (sweep / 4.0).tan(), width: [0.0; 2] }
    }

    pub fn is_arc(&self) -> bool {
        self.bulge.abs() > 1e-12 && distance(self.a, self.b) > EPSILON
    }

    /// ⭕️ Center, radius, start angle and signed sweep of an arc piece.
    pub fn circle(&self) -> Option<(Point, f64, f64, f64)> {
        if !self.is_arc() {
            return None;
        }
        let chord = sub(self.b, self.a);
        let offset = (1.0 - self.bulge * self.bulge) / (4.0 * self.bulge);
        let center = add(scale(add(self.a, self.b), 0.5), scale(left(chord), offset));
        Some((center, distance(center, self.a), angle(sub(self.a, center)), 4.0 * self.bulge.atan()))
    }

    pub fn point(&self, t: f64) -> Point {
        match self.circle() {
            Some((center, radius, start, swept)) => polar(center, radius, start + swept * t),
            None => add(self.a, scale(sub(self.b, self.a), t)),
        }
    }

    /// 📍️ The parameter of the point of the carrier line or circle closest to `p`; for arcs outside `[0, 1]` it is the nearer extension.
    pub fn parameter(&self, p: Point) -> f64 {
        match self.circle() {
            Some((center, _, start, swept)) => {
                let around = turn((angle(sub(p, center)) - start) * swept.signum());
                let size = swept.abs();
                if around > size && TAU - around < around - size {
                    (around - TAU) / size
                } else {
                    around / size
                }
            }
            None => {
                let along = sub(self.b, self.a);
                let size = dot(along, along);
                if size <= EPSILON * EPSILON {
                    0.0
                } else {
                    dot(sub(p, self.a), along) / size
                }
            }
        }
    }

    /// ✂️ The part between the parameters `from` and `to`.
    pub fn part(&self, from: f64, to: f64) -> Self {
        let bulge = match self.circle() {
            Some((_, _, _, swept)) => (swept * (to - from) / 4.0).tan(),
            None => 0.0,
        };
        let [start, end] = self.width;
        Self { a: self.point(from), b: self.point(to), bulge, width: [from, to].map(|at| start + (end - start) * at.clamp(0.0, 1.0)) }
    }

    pub fn reversed(&self) -> Self {
        Self { a: self.b, b: self.a, bulge: -self.bulge, width: [self.width[1], self.width[0]] }
    }

    /// 🧲️ Unit direction of travel at `t`.
    pub fn tangent(&self, t: f64) -> Option<Point> {
        match self.circle() {
            Some((center, _, _, swept)) => unit(sub(self.point(t), center)).map(|radial| scale(left(radial), swept.signum())),
            None => unit(sub(self.b, self.a)),
        }
    }
}

/// ❌️ Where the infinite carriers (lines and full circles) of two pieces meet.
pub fn carrier_intersections(first: &Piece, second: &Piece) -> Vec<Point> {
    match (first.circle(), second.circle()) {
        (None, None) => {
            let (r, s) = (sub(first.b, first.a), sub(second.b, second.a));
            let denominator = cross(r, s);
            if denominator.abs() <= EPSILON * length(r) * length(s) {
                return Vec::new();
            }
            vec![add(first.a, scale(r, cross(sub(second.a, first.a), s) / denominator))]
        }
        (None, Some((center, radius, _, _))) => line_circle(first.a, first.b, center, radius),
        (Some((center, radius, _, _)), None) => line_circle(second.a, second.b, center, radius),
        (Some((c1, r1, _, _)), Some((c2, r2, _, _))) => circle_circle(c1, r1, c2, r2),
    }
}

/// ❌️ Where the infinite line through `a` and `b` meets a circle.
pub fn line_circle(a: Point, b: Point, center: Point, radius: f64) -> Vec<Point> {
    let Some(direction) = unit(sub(b, a)) else { return Vec::new() };
    let foot = add(a, scale(direction, dot(sub(center, a), direction)));
    let gap = radius * radius - dot(sub(foot, center), sub(foot, center));
    let tolerance = EPSILON * radius.max(1.0);
    if gap < -tolerance {
        Vec::new()
    } else if gap <= tolerance {
        vec![foot]
    } else {
        let half = gap.sqrt();
        vec![add(foot, scale(direction, -half)), add(foot, scale(direction, half))]
    }
}

/// ❌️ Where two circles meet.
pub fn circle_circle(c1: Point, r1: f64, c2: Point, r2: f64) -> Vec<Point> {
    let between = distance(c1, c2);
    let tolerance = EPSILON * r1.max(r2).max(1.0);
    if between <= tolerance || between > r1 + r2 + tolerance || between < (r1 - r2).abs() - tolerance {
        return Vec::new();
    }
    let along = (r1 * r1 - r2 * r2 + between * between) / (2.0 * between);
    let height = (r1 * r1 - along * along).max(0.0).sqrt();
    let direction = scale(sub(c2, c1), 1.0 / between);
    let base = add(c1, scale(direction, along));
    if height <= tolerance {
        vec![base]
    } else {
        vec![add(base, scale(left(direction), height)), add(base, scale(left(direction), -height))]
    }
}

/// ❌️ Where two finite pieces meet.
pub fn intersections(first: &Piece, second: &Piece) -> Vec<Point> {
    let within = |piece: &Piece, point: Point| {
        let slack = 1e-9;
        (-slack..=1.0 + slack).contains(&piece.parameter(point))
    };
    carrier_intersections(first, second).into_iter().filter(|point| within(first, *point) && within(second, *point)).collect()
}

/// 🔍️ The parameter in `[0, 1]` of the point of the piece nearest to `p`, and its distance.
pub fn nearest(piece: &Piece, p: Point) -> (f64, f64) {
    let t = piece.parameter(p).clamp(0.0, 1.0);
    (t, distance(piece.point(t), p))
}

/// 🔢️ An affine plane map `[x, y] -> [a x + b y + tx, c x + d y + ty]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub tx: f64,
    pub ty: f64,
}

impl Affine {
    pub const IDENTITY: Self = Self { a: 1.0, b: 0.0, c: 0.0, d: 1.0, tx: 0.0, ty: 0.0 };

    pub fn translation(delta: Point) -> Self {
        Self { tx: delta[0], ty: delta[1], ..Self::IDENTITY }
    }

    fn about(center: Point, a: f64, b: f64, c: f64, d: f64) -> Self {
        Self { a, b, c, d, tx: center[0] - a * center[0] - b * center[1], ty: center[1] - c * center[0] - d * center[1] }
    }

    pub fn rotation(center: Point, by: f64) -> Self {
        let (sin, cos) = by.sin_cos();
        Self::about(center, cos, -sin, sin, cos)
    }

    pub fn scaling(center: Point, x: f64, y: f64) -> Self {
        Self::about(center, x, 0.0, 0.0, y)
    }

    /// 🪞️ The reflection across the line through `start` and `end`.
    pub fn mirror(start: Point, end: Point) -> Option<Self> {
        let axis = unit(sub(end, start))?;
        let (c, s) = (axis[0] * axis[0] - axis[1] * axis[1], 2.0 * axis[0] * axis[1]);
        Some(Self::about(start, c, s, s, -c))
    }

    pub fn point(&self, p: Point) -> Point {
        add(self.vector(p), [self.tx, self.ty])
    }

    pub fn vector(&self, p: Point) -> Point {
        [self.a * p[0] + self.b * p[1], self.c * p[0] + self.d * p[1]]
    }

    pub fn determinant(&self) -> f64 {
        self.a * self.d - self.b * self.c
    }

    /// 📏️ The uniform factor of a similarity, `None` when the map shears or scales unequally.
    pub fn similarity(&self) -> Option<f64> {
        let (x, y) = ([self.a, self.c], [self.b, self.d]);
        let (first, second) = (length(x), length(y));
        ((first - second).abs() <= 1e-9 * first.max(1.0) && dot(x, y).abs() <= 1e-9 * (first * second).max(1.0)).then_some(first)
    }

    pub fn direction(&self, at: f64) -> f64 {
        angle(self.vector([at.cos(), at.sin()]))
    }

    /// 🪟️ The same map expressed in an object coordinate system whose x axis points the other way (extrusion −Z).
    pub fn flipped(&self) -> Self {
        Self { a: self.a, b: -self.b, c: -self.c, d: self.d, tx: -self.tx, ty: self.ty }
    }
}

/// ⭕️ The circle through three points.
pub fn circle_through(a: Point, b: Point, c: Point) -> Option<(Point, f64)> {
    let (u, v) = (sub(b, a), sub(c, a));
    let determinant = 2.0 * cross(u, v);
    if determinant.abs() <= EPSILON * length(u) * length(v) {
        return None;
    }
    let (uu, vv) = (dot(u, u), dot(v, v));
    let center = [a[0] + (v[1] * uu - u[1] * vv) / determinant, a[1] + (u[0] * vv - v[0] * uu) / determinant];
    Some((center, distance(center, a)))
}

pub const HALF_TURN: f64 = PI;
