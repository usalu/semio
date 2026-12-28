//! 🔘️ Live corners: a path and a sparse radius list give the rounded outline, and the list follows path edits; twin of `🟦️.ts`. The byte
//! bounds ([`ROUNDING_STEP_BYTES`], [`RoundingJob::start_bytes`], [`RoundingJob::next_bytes`]) are Rust only: TypeScript
//! jobs book no bytes.
use crate::editing::{edit_path, PathEdit, PathPoint};
use semio_s_artifact_draw_drawing_model::PathSegment;
use std::collections::{BTreeMap, BTreeSet};

type Point = [f64; 2];
type Curve = [Point; 4];

const SAME: f64 = 1e-9;
const STRAIGHT: f64 = 1e-6;
const ADOPT: f64 = 1e-6;
const SAMPLES: usize = 64;

/// 🔘️ One rounded anchor, named by the ordinal of the segment ending there; the start of a contour is its move.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct Corner {
    pub index: usize,
    pub radius: f64,
}

/// 🟢️ The outline to draw and the radius each corner actually got after clamping.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct Rounding {
    pub segments: Vec<PathSegment>,
    pub applied: Vec<Corner>,
}

/// ✅️ A persisted list: not empty, ordinals strictly ascending and below `segments`, radii finite and not negative.
pub fn validate_corners(segments: usize, corners: &[Corner]) -> Result<(), &'static str> {
    if corners.is_empty() { return Err("drawing.document.path-corners-must-ascend-within-the-segments"); }
    if !corners.iter().all(|corner| corner.index < segments) || !corners.windows(2).all(|pair| pair[0].index < pair[1].index) { return Err("drawing.document.path-corners-must-ascend-within-the-segments"); }
    if !corners.iter().all(|corner| corner.radius.is_finite() && corner.radius >= 0.0) { return Err("drawing.document.path-corner-radii-must-be-finite-and-non-negative"); }
    Ok(())
}

#[derive(semio_framework_value::RetireOwned)]
struct Edge {
    ordinal: usize,
    segment: PathSegment,
    pieces: Vec<Curve>,
    lengths: Vec<f64>,
    straight: bool,
}

#[derive(semio_framework_value::RetireOwned)]
struct Shape {
    start: Point,
    start_ordinal: usize,
    closed: bool,
    closing: bool,
    edges: Vec<Edge>,
    aliases: Vec<Alias>,
}

#[derive(semio_framework_value::RetireOwned)]
struct Alias {
    ordinal: usize,
    vertex: usize,
}

#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
struct Fit {
    radius: f64,
    before: f64,
    after: f64,
    into: f64,
    out: f64,
    center: Point,
    turn: f64,
}

fn span(a: Point, b: Point) -> f64 { (b[0] - a[0]).hypot(b[1] - a[1]) }
fn lerp(a: Point, b: Point, t: f64) -> Point { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t] }
fn straight(a: Point, b: Point) -> Curve { [a, lerp(a, b, 1.0 / 3.0), lerp(a, b, 2.0 / 3.0), b] }

fn point(curve: &Curve, t: f64) -> Point {
    let u = 1.0 - t;
    std::array::from_fn(|k| u * u * u * curve[0][k] + 3.0 * u * u * t * curve[1][k] + 3.0 * u * t * t * curve[2][k] + t * t * t * curve[3][k])
}

fn end(segment: &PathSegment) -> Option<Point> {
    match segment {
        PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Quad { to, .. } | PathSegment::Cubic { to, .. } | PathSegment::Arc { to, .. } => Some(*to),
        PathSegment::Close => None,
    }
}

impl Edge {
    fn new(ordinal: usize, from: Point, segment: PathSegment) -> Self {
        let mut pen = from;
        let mut pieces = Vec::new();
        for part in crate::flatten_curve_segments(&[PathSegment::Move { to: from }, segment.clone()]).into_iter().skip(1) {
            match part {
                PathSegment::Line { to } => { pieces.push(straight(pen, to)); pen = to; }
                PathSegment::Quad { ctrl, to } => { pieces.push([pen, lerp(pen, ctrl, 2.0 / 3.0), lerp(to, ctrl, 2.0 / 3.0), to]); pen = to; }
                PathSegment::Cubic { ctrl1, ctrl2, to } => { pieces.push([pen, ctrl1, ctrl2, to]); pen = to; }
                _ => {}
            }
        }
        let straight = matches!(segment, PathSegment::Line { .. });
        Self { ordinal, segment, pieces, lengths: Vec::new(), straight }
    }

    /// 📏️ Builds the arc-length table that [`Edge::length`] and [`Edge::distance`] read.
    fn sample(&mut self) {
        self.lengths = Vec::with_capacity(SAMPLES * self.pieces.len() + 1);
        self.lengths.push(0.0);
        for curve in &self.pieces {
            let mut last = curve[0];
            for step in 1..=SAMPLES {
                let next = point(curve, step as f64 / SAMPLES as f64);
                self.lengths.push(self.lengths[self.lengths.len() - 1] + span(last, next));
                last = next;
            }
        }
    }

    fn extent(&self) -> f64 {
        self.pieces.iter().flatten().map(|&p| span(self.pieces[0][0], p)).fold(0.0, f64::max)
    }

    fn top(&self) -> f64 { self.pieces.len() as f64 }
    fn length(&self) -> f64 { self.lengths[self.lengths.len() - 1] }
    fn piece(&self, u: f64) -> (&Curve, f64) {
        let index = (u.max(0.0) as usize).min(self.pieces.len() - 1);
        (&self.pieces[index], (u - index as f64).clamp(0.0, 1.0))
    }
    fn at(&self, u: f64) -> Point { let (curve, t) = self.piece(u); point(curve, t) }

    fn tangent(&self, u: f64) -> Point {
        let (c, t) = self.piece(u);
        let v = 1.0 - t;
        let mut d: Point = std::array::from_fn(|k| v * v * (c[1][k] - c[0][k]) + 2.0 * v * t * (c[2][k] - c[1][k]) + t * t * (c[3][k] - c[2][k]));
        if d[0].hypot(d[1]) <= SAME {
            let (a, b) = if t < 0.5 { (point(c, t), point(c, t + 1e-4)) } else { (point(c, t - 1e-4), point(c, t)) };
            d = [b[0] - a[0], b[1] - a[1]];
        }
        if d[0].hypot(d[1]) <= SAME { d = [c[3][0] - c[0][0], c[3][1] - c[0][1]]; }
        let length = d[0].hypot(d[1]);
        if length > 0.0 { [d[0] / length, d[1] / length] } else { [1.0, 0.0] }
    }

    fn distance(&self, u: f64) -> f64 {
        let x = u.clamp(0.0, self.top()) * SAMPLES as f64;
        let index = (x as usize).min(self.lengths.len() - 2);
        self.lengths[index] + (self.lengths[index + 1] - self.lengths[index]) * (x - index as f64)
    }

    fn shifted(&self, u: f64, offset: f64) -> Point {
        let (p, t) = (self.at(u), self.tangent(u));
        [p[0] - t[1] * offset, p[1] + t[0] * offset]
    }

    fn trimmed(&self, from: f64, to: f64) -> Vec<Curve> {
        self.pieces.iter().enumerate().filter_map(|(index, curve)| {
            let (a, b) = ((from - index as f64).max(0.0), (to - index as f64).min(1.0));
            if b - a <= SAME { return None; }
            let head = crate::split_cubic(*curve, b)?[0];
            Some(crate::split_cubic(head, a / b)?[1])
        }).collect()
    }
}

fn shapes(segments: &[PathSegment]) -> Option<Vec<Shape>> {
    let mut output = skeleton(segments)?;
    output.iter_mut().flat_map(|shape| &mut shape.edges).for_each(Edge::sample);
    Some(output)
}

/// 🦴️ [`shapes`] before any edge is sampled.
fn skeleton(segments: &[PathSegment]) -> Option<Vec<Shape>> {
    if !segments.iter().all(semio_s_artifact_draw_drawing_model::valid_path_segment) { return None; }
    let mut ordinal = 0;
    let mut output = Vec::new();
    for contour in crate::contours::contours(segments).ok()? {
        let start_ordinal = ordinal;
        let mut pen = contour.start;
        let mut edges: Vec<Edge> = Vec::new();
        let mut aliases = vec![Alias { ordinal: start_ordinal, vertex: 0 }];
        for (offset, segment) in contour.edges.iter().enumerate() {
            let own = start_ordinal + 1 + offset;
            let edge = Edge::new(own, pen, segment.clone());
            pen = end(segment).unwrap_or(pen);
            if !edge.pieces.is_empty() && edge.extent() > SAME { edges.push(edge); }
            aliases.push(Alias { ordinal: own, vertex: edges.len() });
        }
        ordinal = start_ordinal + 1 + contour.edges.len() + usize::from(contour.closed);
        let mut closing = false;
        if contour.closed {
            if span(pen, contour.start) > SAME {
                edges.push(Edge::new(ordinal - 1, pen, PathSegment::Line { to: contour.start }));
                closing = true;
            }
            aliases.push(Alias { ordinal: ordinal - 1, vertex: 0 });
            let count = edges.len().max(1);
            for alias in &mut aliases { alias.vertex %= count; }
        }
        output.push(Shape { start: contour.start, start_ordinal, closed: contour.closed, closing, edges, aliases });
    }
    Some(output)
}

impl Shape {
    fn name(&self, vertex: usize) -> usize {
        if vertex == 0 || self.edges.is_empty() { self.start_ordinal } else { self.edges[vertex - 1].ordinal }
    }
}

fn canonical(shapes: &[Shape], index: usize) -> Option<usize> {
    shapes.iter().find_map(|shape| shape.aliases.iter().find(|alias| alias.ordinal == index).map(|alias| shape.name(alias.vertex)))
}

/// 🔀️ The incoming and outgoing edge of a vertex that has a corner to round, with the signed turn.
fn turn(shape: &Shape, vertex: usize) -> Option<(usize, usize, f64)> {
    let count = shape.edges.len();
    if vertex >= count || (!shape.closed && vertex == 0) { return None; }
    let (a, b) = ((vertex + count - 1) % count, vertex);
    let (into, out) = (shape.edges[a].tangent(shape.edges[a].top()), shape.edges[b].tangent(0.0));
    let (cross, dot) = (into[0] * out[1] - into[1] * out[0], into[0] * out[0] + into[1] * out[1]);
    if (cross.abs() < STRAIGHT && dot > 0.0) || dot < -1.0 + STRAIGHT { return None; }
    Some((a, b, cross.atan2(dot)))
}

fn bounds(points: &[Point]) -> [Point; 2] {
    points.iter().fold([[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]], |[low, high], p| [[low[0].min(p[0]), low[1].min(p[1])], [high[0].max(p[0]), high[1].max(p[1])]])
}

fn apart(a: [Point; 2], b: [Point; 2]) -> bool {
    (0..2).any(|k| a[0][k] > b[1][k] + 1e-7 || b[0][k] > a[1][k] + 1e-7)
}

fn crossing(a: Point, b: Point, c: Point, d: Point) -> Option<(f64, f64)> {
    if apart(bounds(&[a, b]), bounds(&[c, d])) { return None; }
    let (r, s) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
    let denominator = r[0] * s[1] - r[1] * s[0];
    if denominator.abs() < 1e-15 { return None; }
    let q = [c[0] - a[0], c[1] - a[1]];
    let (t, u) = ((q[0] * s[1] - q[1] * s[0]) / denominator, (q[0] * r[1] - q[1] * r[0]) / denominator);
    ((-1e-9..=1.0 + 1e-9).contains(&t) && (-1e-9..=1.0 + 1e-9).contains(&u)).then_some((t, u))
}

/// 🎯️ The parameters and center of the circle of `radius` tangent to both edges that lies closest to the corner.
fn tangent_circle(a: &Edge, b: &Edge, radius: f64, turn: f64) -> Option<(f64, f64, Point)> {
    let offset = radius * turn.signum();
    if a.straight && b.straight {
        let trim = radius * (turn.abs() / 2.0).tan();
        if trim > a.length() + 1e-7 || trim > b.length() + 1e-7 { return None; }
        let (u, v) = ((1.0 - trim / a.length()).max(0.0), (trim / b.length()).min(1.0));
        return Some((u, v, a.shifted(u, offset)));
    }
    let first: Vec<Point> = (0..=SAMPLES).map(|i| a.shifted(a.top() * (1.0 - i as f64 / SAMPLES as f64), offset)).collect();
    let second: Vec<Point> = (0..=SAMPLES).map(|j| b.shifted(b.top() * j as f64 / SAMPLES as f64, offset)).collect();
    let (near_first, near_second) = (bounds(&first), bounds(&second));
    if apart(near_first, near_second) { return None; }
    let reaches: Vec<bool> = first.windows(2).map(|pair| !apart(bounds(pair), near_second)).collect();
    let gap = |u: f64, v: f64| { let (p, q) = (a.shifted(u, offset), b.shifted(v, offset)); [p[0] - q[0], p[1] - q[1]] };
    let refine = |mut u: f64, mut v: f64| -> Option<(f64, f64)> {
        let scale = radius.max(1.0);
        for _ in 0..24 {
            let now = gap(u, v);
            let error = now[0].hypot(now[1]);
            if error <= 1e-9 * scale { break; }
            let (h, k) = (if u + 1e-7 > a.top() { -1e-7 } else { 1e-7 }, if v + 1e-7 > b.top() { -1e-7 } else { 1e-7 });
            let (du, dv) = (gap(u + h, v), gap(u, v + k));
            let (j00, j10, j01, j11) = ((du[0] - now[0]) / h, (du[1] - now[1]) / h, (dv[0] - now[0]) / k, (dv[1] - now[1]) / k);
            let determinant = j00 * j11 - j01 * j10;
            if determinant.abs() < 1e-12 { break; }
            let step = ((now[0] * j11 - j01 * now[1]) / determinant, (j00 * now[1] - now[0] * j10) / determinant);
            let Some(next) = (0..7).map(|halvings| 0.5_f64.powi(halvings)).map(|share| ((u - step.0 * share).clamp(0.0, a.top()), (v - step.1 * share).clamp(0.0, b.top()))).find(|&(x, y)| { let after = gap(x, y); after[0].hypot(after[1]) < error }) else { break };
            (u, v) = next;
        }
        let last = gap(u, v);
        (last[0].hypot(last[1]) <= 1e-6 * scale).then_some((u, v))
    };
    let (u, v) = (0..2 * SAMPLES - 1).find_map(|sum: usize| {
        (sum.saturating_sub(SAMPLES - 1)..=sum.min(SAMPLES - 1)).find_map(|i| {
            let j = sum - i;
            if !reaches[i] { return None; }
            let (t, s) = crossing(first[i], first[i + 1], second[j], second[j + 1])?;
            refine(a.top() * (1.0 - (i as f64 + t) / SAMPLES as f64), b.top() * (j as f64 + s) / SAMPLES as f64)
        })
    })?;
    Some((u, v, a.shifted(u, offset)))
}

/// 📏️ The largest radius up to `radius` whose tangent points stay within the two trim limits.
fn fit(a: &Edge, b: &Edge, radius: f64, turn: f64, limits: (f64, f64)) -> Option<Fit> {
    let attempt = |radius: f64| -> Option<Fit> {
        let (into, out, center) = tangent_circle(a, b, radius, turn)?;
        let (before, after) = (a.length() - a.distance(into), b.distance(out));
        (before <= limits.0 + 1e-7 && after <= limits.1 + 1e-7).then_some(Fit { radius, before, after, into, out, center, turn })
    };
    if a.straight && b.straight {
        return attempt(radius.min(limits.0.min(limits.1) / (turn.abs() / 2.0).tan()));
    }
    attempt(radius).or_else(|| {
        let (mut low, mut high, mut best) = (0.0, radius, None);
        for _ in 0..32 {
            let middle = (low + high) / 2.0;
            match attempt(middle) { Some(found) => { best = Some(found); low = middle; } None => high = middle }
        }
        best
    })
}

fn share(own: f64, other: f64, length: f64) -> f64 {
    if own + other <= length { own } else { own.min((length - other).max(length / 2.0)) }
}

fn arc(fit: &Fit, from: Point, to: Point) -> Vec<PathSegment> {
    let c = fit.center;
    let start = (from[1] - c[1]).atan2(from[0] - c[0]);
    let radius = fit.radius;
    let mut sweep = (to[1] - c[1]).atan2(to[0] - c[0]) - start;
    if fit.turn > 0.0 { sweep = sweep.rem_euclid(std::f64::consts::TAU); } else { sweep = -(-sweep).rem_euclid(std::f64::consts::TAU); }
    let count = (sweep.abs() / std::f64::consts::FRAC_PI_2 - 1e-6).ceil().max(1.0) as usize;
    let delta = sweep / count as f64;
    let handle = 4.0 / 3.0 * (delta / 4.0).tan() * radius;
    (0..count).map(|step| {
        let (a, b) = (start + delta * step as f64, start + delta * (step + 1) as f64);
        let p = [c[0] + radius * a.cos(), c[1] + radius * a.sin()];
        let q = if step + 1 == count { to } else { [c[0] + radius * b.cos(), c[1] + radius * b.sin()] };
        PathSegment::Cubic { ctrl1: [p[0] - a.sin() * handle, p[1] + a.cos() * handle], ctrl2: [q[0] + b.sin() * handle, q[1] - b.cos() * handle], to: q }
    }).collect()
}

fn found(fits: &[Pending], vertex: usize) -> Option<&Fit> {
    fits.binary_search_by_key(&vertex, |pending| pending.vertex).ok().map(|at| &fits[at].fit)
}

fn outline(shape: &Shape, fits: &[Pending]) -> Vec<PathSegment> {
    let count = shape.edges.len();
    let mut output = vec![PathSegment::Move { to: found(fits, 0).map_or(shape.start, |fit| shape.edges[0].at(fit.out)) }];
    for (index, edge) in shape.edges.iter().enumerate() {
        let from = found(fits, index).map_or(0.0, |fit| fit.out);
        let vertex = if shape.closed { (index + 1) % count } else { index + 1 };
        let corner = found(fits, vertex);
        let to = corner.map_or(edge.top(), |fit| fit.into);
        let untouched = from == 0.0 && to == edge.top();
        let implicit = shape.closing && index + 1 == count;
        if implicit && corner.is_none() {
        } else if untouched && !implicit {
            output.push(edge.segment.clone());
        } else if edge.distance(to) - edge.distance(from) > 1e-7 {
            if edge.straight || implicit {
                output.push(PathSegment::Line { to: edge.at(to) });
            } else {
                output.extend(edge.trimmed(from, to).into_iter().map(|curve| PathSegment::Cubic { ctrl1: curve[1], ctrl2: curve[2], to: curve[3] }));
            }
        }
        if let Some(fit) = corner {
            output.extend(arc(fit, edge.at(to), shape.edges[vertex].at(fit.out)));
        }
    }
    if shape.closed { output.push(PathSegment::Close); }
    output
}

fn vertex_points(shape: &Shape, vertex: usize) -> [Point; 3] {
    let count = shape.edges.len();
    let at = |k: usize| if k < count { shape.edges[k].at(0.0) } else { shape.edges[count - 1].at(shape.edges[count - 1].top()) };
    let step = |k: usize| if shape.closed { k % count } else { k.min(count) };
    [at(vertex), at(step(vertex + count - 1)), at(step(vertex + 1))]
}

/// 🧬️ The radii for a path assembled from parts of other paths: each corner of `piece` takes the radius of a source
/// corner on the same anchor. Each source corner serves once, best neighbours first. Each source comes with the matrix that
/// places it in the coordinates of `piece`; radii scale by the root of its determinant.
pub fn adopt_corners(sources: &[(&[PathSegment], &[Corner], [f64; 6])], piece: &[PathSegment]) -> Vec<Corner> {
    let mut donors: Vec<([Point; 3], f64)> = Vec::new();
    for (segments, corners, m) in sources {
        let place = |p: Point| [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]];
        let scale = (m[0] * m[3] - m[1] * m[2]).abs().sqrt();
        let Some(shapes) = shapes(segments) else { continue };
        for corner in corners.iter() {
            let Some(index) = canonical(&shapes, corner.index) else { continue };
            for shape in &shapes {
                donors.extend((0..shape.edges.len()).filter(|&vertex| shape.name(vertex) == index).map(|vertex| (vertex_points(shape, vertex).map(place), corner.radius * scale)));
            }
        }
    }
    let mut matches: Vec<(usize, usize, usize)> = Vec::new();
    for shape in shapes(piece).unwrap_or_default() {
        for vertex in (0..shape.edges.len()).filter(|&vertex| turn(&shape, vertex).is_some()) {
            let [anchor, before, after] = vertex_points(&shape, vertex);
            for (donor, (points, _)) in donors.iter().enumerate().filter(|(_, (points, _))| span(points[0], anchor) <= ADOPT) {
                let shared = points[1..].iter().filter(|&&p| span(p, before) <= ADOPT || span(p, after) <= ADOPT).count();
                matches.push((2 - shared.min(2), shape.name(vertex), donor));
            }
        }
    }
    matches.sort_unstable();
    let mut used = vec![false; donors.len()];
    let mut output = BTreeMap::new();
    for (_, index, donor) in matches {
        if !used[donor] && !output.contains_key(&index) {
            used[donor] = true;
            output.insert(index, donors[donor].1);
        }
    }
    output.into_iter().map(|(index, radius)| Corner { index, radius }).collect()
}

/// 📍️ The anchors that can be rounded: two edges meet there at an angle.
pub fn corner_vertices(segments: &[PathSegment]) -> Vec<usize> {
    shapes(segments).unwrap_or_default().iter().flat_map(|shape| (0..shape.edges.len()).filter(|&vertex| turn(shape, vertex).is_some()).map(|vertex| shape.name(vertex)).collect::<Vec<_>>()).collect()
}

/// ⏳️ One fitted corner of the contour in work.
#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
struct Pending {
    vertex: usize,
    a: usize,
    b: usize,
    fit: Fit,
}

/// 🧱️ The most bytes one sampled edge or one corner fit allocates: at most 4 pieces of 64 samples each.
pub const ROUNDING_STEP_BYTES: usize = 4096;

/// ⏱️ [`round_corners`] as bounded turns: first one edge is sampled per step, then a corner is fitted once against its
/// whole edges and once against its share of them.
#[derive(semio_framework_value::RetireOwned)]
pub struct RoundingJob {
    segments: Vec<PathSegment>,
    shapes: Vec<Shape>,
    wanted: Vec<Corner>,
    shape: usize,
    cursor: usize,
    second: bool,
    first: Vec<Pending>,
    fitted: Vec<Pending>,
    result: Rounding,
    done: usize,
    total: usize,
    sampling: [usize; 2],
}

impl RoundingJob {
    /// 🚀️ Nothing to round, or an invalid path, gives a finished job holding the path as authored.
    pub fn new(segments: &[PathSegment], corners: &[Corner]) -> Self {
        let mut shapes = skeleton(segments).unwrap_or_default();
        let wanted: BTreeMap<usize, f64> = corners.iter().filter(|corner| corner.radius.is_finite() && corner.radius > 0.0).filter_map(|corner| canonical(&shapes, corner.index).map(|index| (index, corner.radius))).collect();
        if wanted.is_empty() { shapes.clear(); }
        let total = 2 * shapes.iter().map(|shape| (0..shape.edges.len()).filter(|&vertex| turn(shape, vertex).is_some() && wanted.contains_key(&shape.name(vertex))).count()).sum::<usize>();
        let result = Rounding { segments: if shapes.is_empty() { segments.to_vec() } else { Vec::with_capacity(segments.len()) }, applied: Vec::new() };
        let wanted = wanted.into_iter().map(|(index, radius)| Corner { index, radius }).collect();
        Self { segments: segments.to_vec(), shapes, wanted, shape: 0, cursor: 0, second: false, first: Vec::new(), fitted: Vec::new(), result, done: 0, total, sampling: [0, 0] }
    }

    /// 🧮️ An upper bound of the bytes [`RoundingJob::new`] allocates: per segment one edge of up to 4 pieces and its copies.
    pub fn start_bytes(segments: usize) -> usize { segments.saturating_mul(512) }

    pub fn is_sampled(&self) -> bool { self.sampling[0] >= self.shapes.len() }

    /// 📏️ Samples up to `edges` edges; `true` once all are.
    pub fn sample(&mut self, edges: usize) -> bool {
        let mut budget = edges;
        while let Some(shape) = self.shapes.get_mut(self.sampling[0]) {
            if let Some(edge) = shape.edges.get_mut(self.sampling[1]) {
                if budget == 0 { return false; }
                budget -= 1;
                edge.sample();
                self.sampling[1] += 1;
            } else {
                self.sampling = [self.sampling[0] + 1, 0];
            }
        }
        true
    }

    /// 🧮️ An upper bound of the bytes the next `sample(1)` or `advance(1)` allocates; emitting a contour is one linear pass.
    pub fn next_bytes(&self) -> usize {
        let emitting = self.shapes.get(self.shape).filter(|_| self.is_sampled() && self.second && self.cursor >= self.first.len());
        ROUNDING_STEP_BYTES + emitting.map_or(0, |shape| (self.result.segments.len() + 2 * shape.edges.len() + 8 * self.fitted.len() + 4) * 2 * std::mem::size_of::<PathSegment>())
    }

    /// ▶️ Fits up to `corners` corners; `true` once the outline is complete.
    pub fn advance(&mut self, corners: usize) -> bool {
        self.sample(usize::MAX);
        let mut budget = corners;
        while let Some(shape) = self.shapes.get(self.shape) {
            let count = shape.edges.len();
            if !self.second {
                if self.cursor >= count { self.second = true; self.cursor = 0; continue; }
                let vertex = self.cursor;
                let radius = self.wanted.binary_search_by_key(&shape.name(vertex), |corner| corner.index).ok().map(|at| self.wanted[at].radius);
                if let (Some((a, b, angle)), Some(radius)) = (turn(shape, vertex), radius) {
                    if budget == 0 { return false; }
                    budget -= 1;
                    self.done += 1;
                    if let Some(fit) = fit(&shape.edges[a], &shape.edges[b], radius, angle, (shape.edges[a].length(), shape.edges[b].length())) {
                        self.first.push(Pending { vertex, a, b, fit });
                    } else {
                        self.total -= 1;
                    }
                }
                self.cursor += 1;
            } else if let Some(&Pending { vertex, a, b, fit: wish }) = self.first.get(self.cursor) {
                if budget == 0 { return false; }
                budget -= 1;
                self.done += 1;
                self.cursor += 1;
                let previous = found(&self.first, a).map_or(0.0, |other| other.after);
                let following = found(&self.first, (b + 1) % count).filter(|_| shape.closed || b + 1 < count).map_or(0.0, |other| other.before);
                let limits = (share(wish.before, previous, shape.edges[a].length()), share(wish.after, following, shape.edges[b].length()));
                if let Some(fit) = fit(&shape.edges[a], &shape.edges[b], wish.radius, wish.turn, limits).filter(|fit| fit.radius > SAME) {
                    self.fitted.push(Pending { vertex, a, b, fit });
                }
            } else {
                let next = self.shapes.get(self.shape + 1).map_or(self.segments.len(), |following| following.start_ordinal);
                if self.fitted.is_empty() {
                    self.result.segments.extend_from_slice(&self.segments[shape.start_ordinal..next]);
                } else {
                    self.result.applied.extend(self.fitted.iter().map(|pending| Corner { index: shape.name(pending.vertex), radius: pending.fit.radius }));
                    self.result.segments.extend(outline(shape, &self.fitted));
                }
                self.first.clear();
                self.fitted.clear();
                (self.shape, self.cursor, self.second) = (self.shape + 1, 0, false);
            }
        }
        true
    }

    /// 📊️ Corner fits done and to do.
    pub fn progress(&self) -> (usize, usize) { (self.done, self.total) }

    /// 📤️ The outline, after finishing whatever is left.
    pub fn finish(mut self) -> Rounding {
        while !self.advance(64) {}
        self.result.applied.sort_by_key(|corner| corner.index);
        self.result
    }
}

/// 🔘️ The rounded outline. Contours without an applied corner and invalid paths come back as authored.
pub fn round_corners(segments: &[PathSegment], corners: &[Corner]) -> Rounding {
    RoundingJob::new(segments, corners).finish()
}

fn ranges(segments: &[PathSegment]) -> Vec<(usize, usize, bool)> {
    let mut at = 0;
    crate::contours::contours(segments).unwrap_or_default().iter().map(|contour| {
        let start = at;
        at += 1 + contour.edges.len() + usize::from(contour.closed);
        (start, at, contour.closed)
    }).collect()
}

/// 🏷️ For every segment of the edited path, the source ordinal whose corner it now carries.
fn labels(before: &[PathSegment], after: &[PathSegment], edit: &PathEdit) -> Vec<Option<usize>> {
    let contours = ranges(before);
    let identity: Vec<Option<usize>> = (0..before.len()).map(Some).collect();
    let range = |index: usize| contours.iter().copied().find(|&(start, end, _)| index >= start && index < end);
    let mut output = identity.clone();
    match edit {
        PathEdit::Split { index, .. } => output.insert(*index, None),
        PathEdit::Convert { index, .. } => { output.splice(*index..*index, std::iter::repeat_n(None, after.len().saturating_sub(before.len()))); }
        PathEdit::Delete { index } => {
            let Some((start, end, closed)) = range(*index) else { return output };
            if matches!(before[*index], PathSegment::Move { .. }) && !before.get(index + 1).is_some_and(|next| !matches!(next, PathSegment::Move { .. } | PathSegment::Close)) { output.drain(start..end); } else { output.remove(*index); }
            if closed && end - start == 3 { output.remove(start + 1); }
        }
        PathEdit::DeletePoints { points } => {
            let removed: BTreeSet<usize> = points.iter().filter(|point| point.point == PathPoint::Anchor).map(|point| point.index).collect();
            output.clear();
            for &(start, end, closed) in &contours {
                let kept: Vec<usize> = (start..end - usize::from(closed)).filter(|index| !removed.contains(index)).collect();
                output.extend(kept.iter().copied().map(Some));
                if closed && kept.len() > 1 { output.push(Some(end - 1)); }
            }
        }
        PathEdit::Reverse => {
            output.clear();
            for &(start, end, closed) in &contours {
                let last = end - if closed { 2 } else { 1 };
                output.extend((start..=last).rev().map(Some));
                if closed { output.push(Some(end - 1)); }
            }
        }
        PathEdit::Close { index } => if let Some((_, end, false)) = range(*index) { output.insert(end, None); },
        PathEdit::Open { index } => if let Some((_, end, true)) = range(*index) { output.remove(end - 1); },
        PathEdit::Node { .. } | PathEdit::Nodes { .. } => {
            output.clear();
            for (&(start, end, closed), &(from, to, _)) in contours.iter().zip(&ranges(after)) {
                output.extend((start..end - usize::from(closed)).map(Some));
                output.extend(std::iter::repeat_n(None, (to - from).saturating_sub(end - start)));
                if closed { output.push(Some(end - 1)); }
            }
        }
        PathEdit::Join { index, other } => {
            let (Some(a), Some(b)) = (range(*index), range(*other)) else { return output };
            if a == b { output.insert(a.1, None); return output; }
            let oriented = |(start, end, _): (usize, usize, bool), reversed: bool| -> Vec<Option<usize>> {
                let mut list: Vec<Option<usize>> = (start..end).map(Some).collect();
                if reversed { list.reverse(); }
                list
            };
            let mut joined = oriented(a, *index == a.0);
            if let Some(last) = joined.last_mut() { *last = None; }
            joined.extend(std::iter::repeat_n(None, after.len().saturating_sub(before.len().saturating_sub(1))));
            joined.extend(oriented(b, *other != b.0).into_iter().skip(1));
            output.clear();
            for &(start, end, _) in &contours {
                if start == a.0.min(b.0) { output.append(&mut joined); }
                if start != a.0 && start != b.0 { output.extend((start..end).map(Some)); }
            }
        }
        PathEdit::Cut { index, t } => {
            let split = *t < 1.0;
            let source = if split { edit_path(before, &PathEdit::Split { index: *index, t: *t }).unwrap_or_else(|_| before.to_vec()) } else { before.to_vec() };
            let mut names = identity;
            if split { names.insert(*index, None); }
            output = cut_labels(&source, &names, *index);
        }
        PathEdit::Translate { .. } | PathEdit::Position { .. } | PathEdit::Coordinate { .. } => {}
    }
    output
}

fn cut_labels(source: &[PathSegment], names: &[Option<usize>], anchor: usize) -> Vec<Option<usize>> {
    let (mut kept, mut extra) = (Vec::new(), Vec::new());
    for (contour, (start, end, closed)) in crate::contours::contours(source).unwrap_or_default().iter().zip(ranges(source)) {
        let count = contour.edges.len();
        if anchor < start || anchor > start + count { kept.extend_from_slice(&names[start..end]); continue; }
        let mut edges: Vec<Option<usize>> = names[start + 1..start + 1 + count].to_vec();
        if closed {
            if contour.tail() != contour.start { edges.push(names[start]); } else if let Some(last) = edges.last_mut() { *last = names[start]; }
        }
        let total = edges.len();
        let piece = |from: usize, length: usize| -> Vec<Option<usize>> { std::iter::once(None).chain((0..length).map(|step| if step + 1 < length { edges[(from + step) % total] } else { None })).collect() };
        let local = anchor - start;
        if closed {
            kept.extend(piece(local % total, total));
        } else {
            kept.extend(piece(0, local));
            extra.extend(piece(local, total - local));
        }
    }
    kept.extend(extra);
    kept
}

/// 🧳️ Carries the radius list through a path edit; corners whose anchor disappears or becomes an end of a cut or join are
/// dropped. The answer is strictly ascending and in range of the edited path.
pub fn remap(before: &[PathSegment], corners: &[Corner], edit: &PathEdit) -> Result<Vec<Corner>, &'static str> {
    let after = edit_path(before, edit)?;
    let (Some(source), Some(target)) = (shapes(before), shapes(&after)) else { return Ok(Vec::new()) };
    let labels = labels(before, &after, edit);
    let mut output = BTreeMap::new();
    for corner in corners {
        let Some(index) = canonical(&source, corner.index) else { continue };
        let Some(position) = labels.iter().position(|label| *label == Some(index)) else { continue };
        if let Some(index) = canonical(&target, position) { output.entry(index).or_insert(corner.radius); }
    }
    Ok(output.into_iter().map(|(index, radius)| Corner { index, radius }).collect())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
