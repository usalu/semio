//! ↔️ Analytic path offset: every curve piece is sampled until both it and its offset lie within the tolerance, so the edge
//! count follows the wanted precision and not the distance over the curvature radius. Closed contours are first resolved by
//! the Boolean kernel under the fill rule, so crossing and overlapping contours offset as the area they paint.
use semio_framework_2d::booleans::{BooleanFillRule, BooleanOperand, BooleanOperation};
use semio_s_artifact_draw_drawing_geometry::flatten_curve_segments;
use semio_s_artifact_draw_drawing_model::stroke::StrokeJoin;
use semio_s_artifact_draw_drawing_model::PathSegment;
use std::collections::BTreeMap;

type Point = [f64; 2];

const MITER_LIMIT: f64 = 4.0;
const MAX_DEPTH: u32 = 12;
const MAX_ARC_STEPS: f64 = 4096.0;
const SAME: f64 = 1e-9;
const STRAIGHT: f64 = 1e-6;
const ALIGNED: f64 = 0.7;

#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
struct Piece {
    points: [Point; 4],
    line: bool,
}

#[derive(Clone, Copy, Debug, semio_framework_value::RetireOwned)]
struct Sample {
    p: Point,
    t: Point,
}

#[derive(Debug, semio_framework_value::RetireOwned)]
struct Contour {
    pieces: Vec<Piece>,
    samples: Vec<Sample>,
}

fn lerp(a: Point, b: Point, t: f64) -> Point { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t] }
fn span(a: Point, b: Point) -> f64 { (b[0] - a[0]).hypot(b[1] - a[1]) }
fn unit(a: Point, b: Point) -> Option<Point> {
    let length = span(a, b);
    (length > SAME).then(|| [(b[0] - a[0]) / length, (b[1] - a[1]) / length])
}
fn reach(p: Point, t: Point, h: f64) -> Point { [p[0] - t[1] * h, p[1] + t[0] * h] }

fn to_segment(point: Point, a: Point, b: Point) -> f64 {
    let (x, y) = (b[0] - a[0], b[1] - a[1]);
    let square = x * x + y * y;
    let along = if square > 0.0 { (((point[0] - a[0]) * x + (point[1] - a[1]) * y) / square).clamp(0.0, 1.0) } else { 0.0 };
    span([a[0] + x * along, a[1] + y * along], point)
}

impl Piece {
    fn straight(a: Point, b: Point) -> Self { Self { points: [a, lerp(a, b, 1.0 / 3.0), lerp(a, b, 2.0 / 3.0), b], line: true } }

    fn at(&self, t: f64) -> Point {
        let [a, b, c, d] = self.points;
        let u = 1.0 - t;
        std::array::from_fn(|axis| u * u * u * a[axis] + 3.0 * u * u * t * b[axis] + 3.0 * u * t * t * c[axis] + t * t * t * d[axis])
    }

    fn tangent(&self, t: f64) -> Point {
        let [a, b, c, d] = self.points;
        let u = 1.0 - t;
        let rate: Point = std::array::from_fn(|axis| 3.0 * (u * u * (b[axis] - a[axis]) + 2.0 * u * t * (c[axis] - b[axis]) + t * t * (d[axis] - c[axis])));
        let inward = if t < 0.5 { unit(self.at(t), self.at(t + 1e-4)) } else { unit(self.at(t - 1e-4), self.at(t)) };
        unit([0.0, 0.0], rate).or(inward).or_else(|| unit(a, d)).unwrap_or([1.0, 0.0])
    }

    fn entry(&self, t: f64) -> Sample { Sample { p: self.at(t), t: self.tangent(t) } }

    fn split(&self, (from, a): (f64, Sample), (to, b): (f64, Sample), depth: u32, distance: f64, tolerance: f64, out: &mut Vec<Sample>) {
        let flat = depth >= MAX_DEPTH || [0.25, 0.5, 0.75].into_iter().all(|share| {
            let inner = self.entry(from + (to - from) * share);
            to_segment(inner.p, a.p, b.p) <= tolerance && [distance, -distance].into_iter().all(|h| to_segment(reach(inner.p, inner.t, h), reach(a.p, a.t, h), reach(b.p, b.t, h)) <= tolerance)
        });
        if flat { out.push(b); return; }
        let middle = (from + to) / 2.0;
        let m = self.entry(middle);
        self.split((from, a), (middle, m), depth + 1, distance, tolerance, out);
        self.split((middle, m), (to, b), depth + 1, distance, tolerance, out);
    }

    fn sample(&self, distance: f64, tolerance: f64, out: &mut Vec<Sample>) {
        if self.line {
            if let Some(t) = unit(self.points[0], self.points[3]) { out.extend([Sample { p: self.points[0], t }, Sample { p: self.points[3], t }]); }
            return;
        }
        out.push(self.entry(0.0));
        for part in 0..4 {
            let (from, to) = (f64::from(part) / 4.0, f64::from(part + 1) / 4.0);
            self.split((from, self.entry(from)), (to, self.entry(to)), 0, distance, tolerance, out);
        }
    }
}

fn contours_of(segments: &[PathSegment], closed: bool) -> Vec<Contour> {
    let mut contours = Vec::new();
    let mut pieces: Vec<Piece> = Vec::new();
    let (mut pen, mut start) = ([0.0; 2], [0.0; 2]);
    let flush = |pieces: &mut Vec<Piece>, pen: Point, start: Point, contours: &mut Vec<Contour>| {
        if pieces.is_empty() { return; }
        if closed && span(pen, start) > SAME { pieces.push(Piece::straight(pen, start)); }
        contours.push(Contour { pieces: std::mem::take(pieces), samples: Vec::new() });
    };
    for segment in flatten_curve_segments(segments) {
        match segment {
            PathSegment::Move { to } => { flush(&mut pieces, pen, start, &mut contours); (pen, start) = (to, to); }
            PathSegment::Close => { if span(pen, start) > SAME { pieces.push(Piece::straight(pen, start)); } pen = start; }
            PathSegment::Line { to } | PathSegment::Arc { to, .. } => { pieces.push(Piece::straight(pen, to)); pen = to; }
            PathSegment::Quad { ctrl, to } => { pieces.push(Piece { points: [pen, lerp(pen, ctrl, 2.0 / 3.0), lerp(to, ctrl, 2.0 / 3.0), to], line: false }); pen = to; }
            PathSegment::Cubic { ctrl1, ctrl2, to } => { pieces.push(Piece { points: [pen, ctrl1, ctrl2, to], line: false }); pen = to; }
        }
    }
    flush(&mut pieces, pen, start, &mut contours);
    contours
}

fn winding(contours: &[Contour], point: Point) -> i64 {
    let mut total = 0;
    for contour in contours {
        for (index, entry) in contour.samples.iter().enumerate() {
            let (a, b) = (entry.p, contour.samples[(index + 1) % contour.samples.len()].p);
            let side = (b[0] - a[0]) * (point[1] - a[1]) - (point[0] - a[0]) * (b[1] - a[1]);
            if a[1] <= point[1] && b[1] > point[1] && side > 0.0 { total += 1; } else if a[1] > point[1] && b[1] <= point[1] && side < 0.0 { total -= 1; }
        }
    }
    total
}

fn outlines(contours: &[Contour]) -> Vec<Vec<Point>> {
    contours.iter().map(|contour| {
        let mut points: Vec<Point> = contour.samples.iter().map(|entry| entry.p).collect();
        points.dedup_by(|a, b| span(*a, *b) <= SAME);
        points
    }).filter(|points| points.len() > 2).collect()
}

fn cell(p: Point) -> (i64, i64) { ((p[0] * 1e6).round() as i64, (p[1] * 1e6).round() as i64) }

/// 🧶️ Gives every vertex of a resolved ring the true curve tangents of the sample it came from; crossings keep their chords.
fn tangents(rings: &[Vec<Point>], contours: &[Contour]) -> Vec<Contour> {
    let mut known: BTreeMap<(i64, i64), Vec<Point>> = BTreeMap::new();
    for entry in contours.iter().flat_map(|contour| &contour.samples) {
        known.entry(cell(entry.p)).or_default().push(entry.t);
    }
    let along = |p: Point, chord: Point| {
        let (mut best, mut score) = (chord, ALIGNED);
        for t in known.get(&cell(p)).into_iter().flatten() {
            let dot = t[0] * chord[0] + t[1] * chord[1];
            if dot.abs() > score {
                score = dot.abs();
                best = if dot < 0.0 { [-t[0], -t[1]] } else { *t };
            }
        }
        best
    };
    rings.iter().map(|ring| {
        let points: Vec<Point> = ring.iter().enumerate().filter(|(index, p)| span(**p, ring[(index + 1) % ring.len()]) > SAME).map(|(_, p)| *p).collect();
        let count = points.len();
        let samples = (0..count).flat_map(|index| {
            let p = points[index];
            let into = unit(points[(index + count - 1) % count], p).unwrap_or([1.0, 0.0]);
            let out = unit(p, points[(index + 1) % count]).unwrap_or([1.0, 0.0]);
            [Sample { p, t: along(p, into) }, Sample { p, t: along(p, out) }]
        }).collect::<Vec<_>>();
        Contour { pieces: Vec::new(), samples }
    }).filter(|contour| contour.samples.len() > 4).collect()
}

fn reversed(samples: &[Sample]) -> Vec<Sample> {
    samples.iter().rev().map(|entry| Sample { p: entry.p, t: [-entry.t[0], -entry.t[1]] }).collect()
}

/// 🧭️ The contour walked with the filled side on its left, or nothing when fill lies on both sides of it.
fn oriented(contours: &[Contour], samples: &[Sample], even_odd: bool) -> Option<Vec<Sample>> {
    let filled = |point: Point| { let turns = winding(contours, point); if even_odd { turns % 2 != 0 } else { turns != 0 } };
    let edges: Vec<(Point, Point, Point)> = samples.iter().enumerate().filter_map(|(index, entry)| {
        let next = samples[(index + 1) % samples.len()].p;
        unit(entry.p, next).map(|along| (entry.p, next, along))
    }).collect();
    let attempts = edges.len().min(32);
    for attempt in 0..attempts {
        let (a, b, along) = edges[attempt * edges.len() / attempts];
        let middle = lerp(a, b, 0.5);
        let step = 1e-6;
        let on_left = filled([middle[0] - along[1] * step, middle[1] + along[0] * step]);
        let on_right = filled([middle[0] + along[1] * step, middle[1] - along[0] * step]);
        if on_left != on_right { return Some(if on_left { samples.to_vec() } else { reversed(samples) }); }
    }
    None
}

/// 🧵️ The raw offset of one walk `distance` to its right: true normals along curves, a join across every gap and a fold
/// through the corner point wherever the two sides overlap.
fn ring(samples: &[Sample], distance: f64, join: StrokeJoin, tolerance: f64) -> Vec<Point> {
    let mut corners: Vec<(Point, Point, Point)> = Vec::new();
    for entry in samples {
        match corners.last_mut() {
            Some(last) if span(last.0, entry.p) <= SAME => last.2 = entry.t,
            _ => corners.push((entry.p, entry.t, entry.t)),
        }
    }
    if corners.len() > 1 && span(corners[0].0, corners[corners.len() - 1].0) <= SAME {
        let last = corners.pop().expect("more than one corner");
        corners[0].1 = last.1;
    }
    let h = -distance;
    let mut points = Vec::new();
    for (p, into, out) in corners {
        let (a, b) = (reach(p, into, h), reach(p, out, h));
        let (cross, dot) = (into[0] * out[1] - into[1] * out[0], into[0] * out[0] + into[1] * out[1]);
        let reversal = dot < -1.0 + STRAIGHT;
        if cross.abs() < STRAIGHT && dot > 0.0 {
            points.push(a);
        } else if !reversal && cross * distance < 0.0 {
            points.extend([a, p, b]);
        } else if join == StrokeJoin::Round {
            let sweep = if reversal { std::f64::consts::PI * distance.signum() } else { cross.atan2(dot) };
            let (start, radius) = ((a[1] - p[1]).atan2(a[0] - p[0]), distance.abs());
            let steps = (sweep.abs() / (2.0 * (1.0 - tolerance / radius).max(-1.0).acos())).ceil().clamp(1.0, MAX_ARC_STEPS) as u32;
            points.extend((0..=steps).map(|step| { let angle = start + sweep * f64::from(step) / f64::from(steps); [p[0] + radius * angle.cos(), p[1] + radius * angle.sin()] }));
        } else if join == StrokeJoin::Miter && !reversal && (2.0 / (1.0 + dot)).sqrt() <= MITER_LIMIT {
            points.extend([a, [p[0] - (into[1] + out[1]) * h / (1.0 + dot), p[1] + (into[0] + out[0]) * h / (1.0 + dot)], b]);
        } else {
            points.extend([a, b]);
        }
    }
    points
}

/// ⏱️ One curve piece or one contour per call. A closed path asks once for [`OffsetBuilder::resolution`], the Boolean that
/// cleans its area, and takes it back through [`OffsetBuilder::accept`]; [`OffsetBuilder::plan`] unites the raw rings.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct OffsetBuilder {
    contours: Vec<Contour>,
    rings: Vec<Vec<Point>>,
    contour: usize,
    piece: usize,
    walked: usize,
    boundary: Option<Vec<Contour>>,
    distance: f64,
    join: StrokeJoin,
    even_odd: bool,
    closed: bool,
    tolerance: f64,
}

impl OffsetBuilder {
    pub(super) fn new(segments: &[PathSegment], even_odd: bool, closed: bool, distance: f64, join: StrokeJoin, tolerance: f64) -> Self {
        Self { contours: contours_of(segments, closed), rings: Vec::new(), contour: 0, piece: 0, walked: 0, boundary: None, distance, join, even_odd, closed, tolerance }
    }

    /// ▶️ `true` once every piece is sampled and every contour walked.
    pub(super) fn advance(&mut self) -> bool {
        if let Some(contour) = self.contours.get_mut(self.contour) {
            contour.pieces[self.piece].sample(self.distance.abs(), self.tolerance, &mut contour.samples);
            self.piece += 1;
            if self.piece >= contour.pieces.len() { self.contour += 1; self.piece = 0; }
            return false;
        }
        if self.closed && self.boundary.is_none() { return false; }
        let walked = self.boundary.as_ref().unwrap_or(&self.contours);
        let Some(next) = walked.get(self.walked) else { return true };
        self.walked += 1;
        if next.samples.is_empty() { return false; }
        let walk = if self.closed { oriented(walked, &next.samples, true) } else { Some(next.samples.iter().copied().chain(reversed(&next.samples)).collect()) };
        if let Some(walk) = walk {
            let distance = if self.closed { self.distance } else { self.distance.abs() };
            self.rings.push(ring(&walk, distance, self.join, self.tolerance));
        }
        false
    }

    fn rule(&self) -> BooleanFillRule { if self.even_odd { BooleanFillRule::Evenodd } else { BooleanFillRule::Nonzero } }

    /// 🫧️ The union that resolves the sampled closed contours under their fill rule, once, when sampling is done.
    pub(super) fn resolution(&self) -> Option<(BooleanOperation, Vec<BooleanOperand>)> {
        if !self.closed || self.boundary.is_some() || self.contour < self.contours.len() { return None; }
        Some((BooleanOperation::Union, vec![BooleanOperand { contours: outlines(&self.contours), fill_rule: self.rule() }, BooleanOperand { contours: Vec::new(), fill_rule: BooleanFillRule::Nonzero }]))
    }

    pub(super) fn accept(&mut self, rings: &[Vec<Point>]) {
        self.boundary = Some(tangents(rings, &self.contours));
    }

    pub(super) fn plan(&self) -> (BooleanOperation, Vec<BooleanOperand>) {
        let operand = |contours: Vec<Vec<Point>>, fill_rule: BooleanFillRule| BooleanOperand { contours, fill_rule };
        if !self.closed {
            return (BooleanOperation::Union, vec![operand(self.rings.clone(), BooleanFillRule::Nonzero), operand(Vec::new(), BooleanFillRule::Nonzero)]);
        }
        let fill = outlines(self.boundary.as_deref().unwrap_or_default());
        let rule = BooleanFillRule::Evenodd;
        if self.distance > 0.0 {
            return (BooleanOperation::Union, vec![operand(fill, rule), operand(self.rings.clone(), BooleanFillRule::Nonzero)]);
        }
        let (mut low, mut high) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for point in fill.iter().chain(&self.rings).flatten() {
            for axis in 0..2 { low[axis] = low[axis].min(point[axis]); high[axis] = high[axis].max(point[axis]); }
        }
        let margin = 2.0 * self.distance.abs() + 1.0;
        let mut inverse = vec![vec![[low[0] - margin, low[1] - margin], [high[0] + margin, low[1] - margin], [high[0] + margin, high[1] + margin], [low[0] - margin, high[1] + margin]]];
        inverse.extend(self.rings.iter().map(|points| points.iter().rev().copied().collect::<Vec<_>>()));
        (BooleanOperation::Difference, vec![operand(fill, rule), operand(inverse, BooleanFillRule::Nonzero)])
    }

    /// 🚧️ An outward offset of a path with any extent covers something: an empty result is a fault, never an answer.
    pub(super) fn keeps_area(&self) -> bool {
        (!self.closed || self.distance > 0.0) && self.contours.iter().any(|contour| !contour.samples.is_empty())
    }

    /// 🧹️ Drops result rings left by a contour that inverted: a true offset boundary keeps the distance from the input.
    pub(super) fn trim(&self, rings: Vec<Vec<Point>>) -> Vec<Vec<Point>> {
        if !self.closed { return rings; }
        let least = self.distance.abs() - 4.0 * self.tolerance;
        let distance_to = |point: Point| self.boundary.iter().flatten().flat_map(|contour| contour.samples.iter().enumerate().map(move |(index, entry)| to_segment(point, entry.p, contour.samples[(index + 1) % contour.samples.len()].p))).fold(f64::INFINITY, f64::min);
        rings.into_iter().filter(|points| {
            let probes = points.len().min(8);
            (0..probes).any(|probe| distance_to(points[probe * points.len() / probes]) >= least)
        }).collect()
    }
}
