//! 〰️ A thick line: a flattened centre line with a half width, caps and joins, questioned directly, at one stored point per
//! vertex and without an outline. Its region is the union of one quad per segment and one piece per join or open end; a
//! question walks those pieces one at a time, so a caller may spread it over turns.

use semio_framework_2d::stroke::{StrokeGeometryCap, StrokeGeometryJoin};

/// 📍️ A position in the plane the line is given in.
pub type Point = [f64; 2];

/// 〰️ The centre line of one contour and how it is stroked.
#[derive(Clone, Copy, Debug)]
pub struct ThickLine<'a> {
    pub points: &'a [Point],
    pub closed: bool,
    pub half: f64,
    pub cap: StrokeGeometryCap,
    pub join: StrokeGeometryJoin,
    pub miter_limit: f64,
}

/// 🧩️ One convex piece of the region: the first `count` corners of a polygon, or a disc.
#[derive(Clone, Copy, Debug)]
pub enum Piece {
    Polygon([Point; 16], usize),
    Disc(Point, f64),
}

fn polygon(corners: &[Point]) -> Piece {
    let mut held = [[0.0; 2]; 16];
    held[..corners.len()].copy_from_slice(corners);
    Piece::Polygon(held, corners.len())
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

fn offset(a: Point, direction: Point, length: f64) -> Point {
    [a[0] + direction[0] * length, a[1] + direction[1] * length]
}

fn unit(a: Point, b: Point) -> Option<Point> {
    let [x, y] = sub(b, a);
    let length = x.hypot(y);
    (length > 1e-12).then(|| [x / length, y / length])
}

fn cross(a: Point, b: Point, c: Point) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn distance_to_segment(p: Point, a: Point, b: Point) -> f64 {
    let [dx, dy] = sub(b, a);
    let squared = dx * dx + dy * dy;
    let t = if squared > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / squared).clamp(0.0, 1.0) } else { 0.0 };
    (p[0] - a[0] - dx * t).hypot(p[1] - a[1] - dy * t)
}

fn segments_meet(a: Point, b: Point, c: Point, d: Point) -> bool {
    let (one, two, three, four) = (cross(a, b, c), cross(a, b, d), cross(c, d, a), cross(c, d, b));
    if one * two < 0.0 && three * four < 0.0 {
        return true;
    }
    distance_to_segment(c, a, b) == 0.0 || distance_to_segment(d, a, b) == 0.0 || distance_to_segment(a, c, d) == 0.0 || distance_to_segment(b, c, d) == 0.0
}

fn convex_contains(corners: &[Point], p: Point) -> bool {
    let (mut left, mut right) = (false, false);
    for (index, &a) in corners.iter().enumerate() {
        let side = cross(a, corners[(index + 1) % corners.len()], p);
        left |= side > 0.0;
        right |= side < 0.0;
    }
    !(left && right) && (left || right)
}

/// 🪢️ Whether `p` lies inside `polygon` by the even-odd rule.
pub fn polygon_contains(polygon: &[Point], p: Point) -> bool {
    let mut inside = false;
    for (index, &a) in polygon.iter().enumerate() {
        let b = polygon[(index + 1) % polygon.len()];
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    inside
}

impl Piece {
    /// 🧭️ The piece under the affine map `matrix`; a disc becomes a sixteen-cornered polygon of its mean radius, within 1 % of the disc, so every mapped piece stays convex.
    pub fn mapped(self, matrix: [f64; 6]) -> Self {
        let at = |p: Point| [matrix[0] * p[0] + matrix[2] * p[1] + matrix[4], matrix[1] * p[0] + matrix[3] * p[1] + matrix[5]];
        match self {
            Self::Polygon(mut corners, count) => {
                corners.iter_mut().take(count).for_each(|corner| *corner = at(*corner));
                Self::Polygon(corners, count)
            }
            Self::Disc(centre, radius) => Self::Polygon(std::array::from_fn(|index| {
                let angle = index as f64 * std::f64::consts::FRAC_PI_8;
                let mean = radius * 2.0 / (1.0 + (std::f64::consts::FRAC_PI_8 / 2.0).cos());
                at([centre[0] + mean * angle.cos(), centre[1] + mean * angle.sin()])
            }), 16),
        }
    }

    /// 📦️ The corners of a polygon piece; a disc has none.
    pub fn corners(&self) -> &[Point] {
        match self {
            Self::Polygon(corners, count) => &corners[..*count],
            Self::Disc(..) => &[],
        }
    }

    /// 🎯️ Whether `p` lies in the piece or within `tolerance` of it.
    pub fn covers(&self, p: Point, tolerance: f64) -> bool {
        match *self {
            Self::Disc(centre, radius) => (p[0] - centre[0]).hypot(p[1] - centre[1]) <= radius + tolerance,
            Self::Polygon(corners, count) => {
                let corners = &corners[..count];
                convex_contains(corners, p) || (0..count).any(|index| distance_to_segment(p, corners[index], corners[(index + 1) % count]) <= tolerance)
            }
        }
    }

    /// 📏️ Whether the piece and the segment from `a` to `b` have a point in common.
    pub fn meets_segment(&self, a: Point, b: Point) -> bool {
        match *self {
            Self::Disc(centre, radius) => distance_to_segment(centre, a, b) <= radius,
            Self::Polygon(corners, count) => {
                let corners = &corners[..count];
                convex_contains(corners, a) || (0..count).any(|index| segments_meet(a, b, corners[index], corners[(index + 1) % count]))
            }
        }
    }

    /// ⬛️ Whether the piece and the axis-aligned rectangle from `min` to `max` have a point in common.
    pub fn meets_rectangle(&self, min: Point, max: Point) -> bool {
        let corners = [min, [max[0], min[1]], max, [min[0], max[1]]];
        match *self {
            Self::Disc(centre, radius) => (centre[0] - centre[0].clamp(min[0], max[0])).hypot(centre[1] - centre[1].clamp(min[1], max[1])) <= radius,
            Self::Polygon(own, count) => own[..count].iter().any(|p| p[0] >= min[0] && p[0] <= max[0] && p[1] >= min[1] && p[1] <= max[1]) || (0..4).any(|edge| self.meets_segment(corners[edge], corners[(edge + 1) % 4])),
        }
    }
}

impl ThickLine<'_> {
    fn loops(&self) -> bool {
        self.closed && self.points.len() > 2
    }

    /// 🔢️ How many piece slots the line has: a segment and a vertex slot for each point. A slot may hold no piece.
    pub fn pieces(&self) -> usize {
        self.points.len() * 2
    }

    /// 📐️ How far the region reaches beyond the centre line at most.
    pub fn reach(&self) -> f64 {
        let miter = if self.join == StrokeGeometryJoin::Miter { self.miter_limit } else { 1.0 };
        let square = if self.cap == StrokeGeometryCap::Square { std::f64::consts::SQRT_2 } else { 1.0 };
        self.half * miter.max(square).max(1.0)
    }

    /// 🧩️ The piece in slot `index`: even slots hold the quad of the segment that starts at a point, odd slots the join or the
    /// open end at that point.
    pub fn piece(&self, index: usize) -> Option<Piece> {
        let (count, vertex) = (self.points.len(), index / 2);
        if vertex >= count || !(self.half > 0.0) {
            return None;
        }
        let at = self.points[vertex];
        if index % 2 == 0 {
            let next = if vertex + 1 < count { Some(self.points[vertex + 1]) } else { self.loops().then(|| self.points[0]) };
            return next.and_then(|next| self.quad(at, next));
        }
        let incoming = self.neighbour(vertex, true).and_then(|previous| unit(previous, at));
        let outgoing = self.neighbour(vertex, false).and_then(|next| unit(at, next));
        match (incoming, outgoing) {
            (Some(incoming), Some(outgoing)) => self.join_at(at, incoming, outgoing),
            (Some(direction), None) => self.end_at(at, direction),
            (None, Some(direction)) => self.end_at(at, [-direction[0], -direction[1]]),
            (None, None) => match self.cap {
                StrokeGeometryCap::Round => Some(Piece::Disc(at, self.half)),
                StrokeGeometryCap::Square => Some(polygon(&[[at[0] - self.half, at[1] - self.half], [at[0] + self.half, at[1] - self.half], [at[0] + self.half, at[1] + self.half], [at[0] - self.half, at[1] + self.half]])),
                StrokeGeometryCap::Butt => None,
            },
        }
    }

    /// 👣️ The nearest point before or after `vertex` that lies elsewhere. An open line ends at its first and last point.
    fn neighbour(&self, vertex: usize, back: bool) -> Option<Point> {
        let count = self.points.len();
        let mut at = vertex;
        for _ in 1..count {
            if !self.loops() && (back && at == 0 || !back && at + 1 == count) {
                return None;
            }
            at = (at + if back { count - 1 } else { 1 }) % count;
            if unit(self.points[vertex], self.points[at]).is_some() {
                return Some(self.points[at]);
            }
        }
        None
    }

    fn quad(&self, a: Point, b: Point) -> Option<Piece> {
        let [x, y] = unit(a, b)?;
        let normal = [-y, x];
        Some(polygon(&[offset(a, normal, self.half), offset(a, normal, -self.half), offset(b, normal, -self.half), offset(b, normal, self.half)]))
    }

    fn end_at(&self, at: Point, outward: Point) -> Option<Piece> {
        match self.cap {
            StrokeGeometryCap::Butt => None,
            StrokeGeometryCap::Round => Some(Piece::Disc(at, self.half)),
            StrokeGeometryCap::Square => self.quad(at, offset(at, outward, self.half)),
        }
    }

    fn join_at(&self, at: Point, incoming: Point, outgoing: Point) -> Option<Piece> {
        let turn = incoming[0] * outgoing[1] - incoming[1] * outgoing[0];
        let ahead = incoming[0] * outgoing[0] + incoming[1] * outgoing[1];
        if turn.abs() <= 1e-12 && ahead > 0.0 {
            return None;
        }
        if self.join == StrokeGeometryJoin::Round {
            return Some(Piece::Disc(at, self.half));
        }
        let side = if turn > 0.0 { 1.0 } else { -1.0 };
        let first = [incoming[1] * side, -incoming[0] * side];
        let second = [outgoing[1] * side, -outgoing[0] * side];
        let (one, two) = (offset(at, first, self.half), offset(at, second, self.half));
        let spread = 1.0 + first[0] * second[0] + first[1] * second[1];
        if self.join == StrokeGeometryJoin::Miter && spread > 1e-12 && (2.0 / spread).sqrt() <= self.miter_limit {
            let tip = offset(at, [first[0] + second[0], first[1] + second[1]], self.half / spread);
            return Some(polygon(&[at, one, tip, two]));
        }
        Some(polygon(&[at, one, two]))
    }

    fn any_piece(&self, question: impl Fn(Piece) -> bool) -> bool {
        (0..self.pieces()).filter_map(|index| self.piece(index)).any(question)
    }

    /// 🎯️ Whether `p` lies on the line or within `tolerance` of it.
    pub fn contains(&self, p: Point, tolerance: f64) -> bool {
        self.any_piece(|piece| piece.covers(p, tolerance))
    }

    /// ⬛️ Whether a frame from `min` to `max` touches the line.
    pub fn meets_rectangle(&self, min: Point, max: Point) -> bool {
        self.any_piece(|piece| piece.meets_rectangle(min, max))
    }

    /// 🪢️ Whether the whole thick line lies inside the lasso `polygon`: its region is connected, so it does when it starts
    /// inside and no side of the lasso meets it.
    pub fn inside(&self, polygon: &[Point]) -> bool {
        let Some(&start) = self.points.first() else { return false };
        polygon.len() > 2 && polygon_contains(polygon, start) && !self.any_piece(|piece| (0..polygon.len()).any(|side| piece.meets_segment(polygon[side], polygon[(side + 1) % polygon.len()])))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
