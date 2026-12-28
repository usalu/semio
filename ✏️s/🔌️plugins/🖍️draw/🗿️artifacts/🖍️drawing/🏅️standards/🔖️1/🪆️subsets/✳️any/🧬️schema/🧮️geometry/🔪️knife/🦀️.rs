//! 🔪️ Splits a path along a drawn open polyline and keeps the original curves exact; twin of `🟦️.ts`.
//!
//! Open contours are cut at every crossing. Closed contours form one filled region that is split along the parts of the trail that lead through the fill from boundary to boundary, and along every closed loop the trail draws inside the fill, which cuts out an island; a part that does neither cuts nothing. A region whose contours cross or overlap is not cut: the caller resolves it with a Boolean union first.
use crate::contours::{assemble, contours, Contour};
use semio_s_artifact_draw_drawing_model::{valid_path_segment, PathSegment};
use std::f64::consts::{PI, TAU};

type Point = [f64; 2];

pub const KNIFE_TRAIL_CAPACITY: usize = 1024;
pub const KNIFE_EDGE_CAPACITY: usize = 4096;
pub const KNIFE_CROSSING_CAPACITY: usize = 1024;
pub const KNIFE_SEARCH_CAPACITY: usize = 65_536;
pub const KNIFE_PAIR_CAPACITY: usize = 4_000_000;
pub const KNIFE_WINDING_CAPACITY: usize = 400_000_000;
const FEW_EDGES: usize = 512;
const SAMPLES: usize = 64;
const FLAT_BUDGET: usize = 32_768;
const CAPACITY: &str = "drawing.knife.capacity";
/// ⏱️ The elementary tests one turn aims at; one unit of work may overshoot it by less than [`KNIFE_UNIT_CEILING`].
pub const KNIFE_TURN: usize = 20_000;
pub const KNIFE_UNIT_CEILING: usize = 16_000;
const SCAN: usize = 4_096;
const SEARCH_COST: usize = 64;

/// 🧾️ What a cut answers.
#[derive(Clone, Debug, PartialEq)]
pub enum Cut {
    Unchanged,
    /// 🧩️ Every piece of the path; a filled piece lists its outer contour first and its holes after it.
    Pieces(Vec<Vec<PathSegment>>),
    /// 🪢️ The closed contours cross or overlap: unite them under their fill rule and cut the result.
    NeedsResolving,
}

/// ✂️ At most `limit` of `points`, evenly picked by ordinal with both ends kept.
pub fn bounded<const N: usize>(points: &[[f64; N]], limit: usize) -> Vec<[f64; N]> {
    let limit = limit.max(2);
    if points.len() <= limit { return points.to_vec(); }
    (0..limit).map(|at| points[(at * (points.len() - 1) + (limit - 1) / 2) / (limit - 1)]).collect()
}
const TANGENT_STEP: f64 = 1e-4;

#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
struct Edge {
    from: Point,
    segment: PathSegment,
}

#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
struct Hit {
    ring: usize,
    edge: usize,
    t: f64,
    s: f64,
    point: Point,
}

#[derive(semio_framework_value::RetireOwned)]
struct Half {
    from: usize,
    to: usize,
    edges: Vec<Edge>,
}

fn distance(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn mix(a: Point, b: Point, t: f64) -> Point {
    [a[0] * (1.0 - t) + b[0] * t, a[1] * (1.0 - t) + b[1] * t]
}

fn end(segment: &PathSegment) -> Point {
    match segment {
        PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Quad { to, .. } | PathSegment::Cubic { to, .. } | PathSegment::Arc { to, .. } => *to,
        PathSegment::Close => [0.0, 0.0],
    }
}

fn line(from: Point, to: Point) -> Edge {
    Edge { from, segment: PathSegment::Line { to } }
}

fn box_of(points: &[Point]) -> [f64; 4] {
    points.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |all, point| [all[0].min(point[0]), all[1].min(point[1]), all[2].max(point[0]), all[3].max(point[1])])
}

fn apart(a: [f64; 4], b: [f64; 4], eps: f64) -> bool {
    a[2] + eps < b[0] || b[2] + eps < a[0] || a[3] + eps < b[1] || b[3] + eps < a[1]
}

fn cross(o: Point, a: Point, b: Point) -> f64 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

fn cubic_value(f: [f64; 4], t: f64) -> f64 {
    let u = 1.0 - t;
    u * u * u * f[0] + 3.0 * u * u * t * f[1] + 3.0 * u * t * t * f[2] + t * t * t * f[3]
}

fn cubic_roots(f: [f64; 4], eps: f64) -> Vec<f64> {
    if f.iter().all(|value| value.abs() <= eps) { return Vec::new(); }
    let (a, b, c) = (-f[0] + 3.0 * f[1] - 3.0 * f[2] + f[3], 2.0 * (f[0] - 2.0 * f[1] + f[2]), f[1] - f[0]);
    let mut knots = vec![0.0, 1.0];
    if a.abs() < 1e-12 {
        if b.abs() >= 1e-12 { knots.push(-c / b); }
    } else if b * b - 4.0 * a * c >= 0.0 {
        let root = (b * b - 4.0 * a * c).sqrt();
        knots.extend([(-b + root) / (2.0 * a), (-b - root) / (2.0 * a)]);
    }
    knots.retain(|t| (0.0..=1.0).contains(t));
    knots.sort_by(f64::total_cmp);
    let mut out: Vec<f64> = knots.iter().copied().filter(|&t| cubic_value(f, t).abs() <= eps).collect();
    for pair in knots.windows(2) {
        let (mut low, mut high) = (pair[0], pair[1]);
        let (first, last) = (cubic_value(f, low), cubic_value(f, high));
        if first.abs() <= eps || last.abs() <= eps || first * last > 0.0 { continue; }
        for _ in 0..60 {
            let middle = (low + high) / 2.0;
            if cubic_value(f, middle) * first > 0.0 { low = middle; } else { high = middle; }
        }
        out.push((low + high) / 2.0);
    }
    out
}

impl Edge {
    fn to(&self) -> Point {
        end(&self.segment)
    }

    fn controls(&self) -> Option<[Point; 4]> {
        let (from, to) = (self.from, self.to());
        match self.segment {
            PathSegment::Line { .. } => Some([from, mix(from, to, 1.0 / 3.0), mix(from, to, 2.0 / 3.0), to]),
            PathSegment::Quad { ctrl, .. } => Some([from, mix(from, ctrl, 2.0 / 3.0), mix(to, ctrl, 2.0 / 3.0), to]),
            PathSegment::Cubic { ctrl1, ctrl2, .. } => Some([from, ctrl1, ctrl2, to]),
            _ => None,
        }
    }

    fn arc(&self) -> Option<crate::ArcGeometry> {
        let PathSegment::Arc { rx, ry, rotation, large_arc, sweep, to } = self.segment else { return None };
        crate::arc_geometry(self.from, [rx.abs(), ry.abs()], rotation, large_arc, sweep, to)
    }

    fn point(&self, t: f64) -> Point {
        match self.segment {
            PathSegment::Line { to } => mix(self.from, to, t),
            PathSegment::Arc { to, .. } => self.arc().map_or_else(|| mix(self.from, to, t), |arc| arc.point(t)),
            _ => {
                let Some(points) = self.controls() else { return self.from };
                [0, 1].map(|axis| cubic_value(points.map(|point| point[axis]), t))
            }
        }
    }

    fn flat(&self, samples: usize) -> Vec<Point> {
        let steps = if matches!(self.segment, PathSegment::Line { .. }) { 1 } else { samples };
        (0..=steps).map(|step| self.point(step as f64 / steps as f64)).collect()
    }

    fn bounds(&self) -> [f64; 4] {
        if let Some(points) = self.controls() { return box_of(&points); }
        let Some(arc) = self.arc() else { return box_of(&[self.from, self.to()]) };
        let reach = arc.radii[0].max(arc.radii[1]);
        [arc.center[0] - reach, arc.center[1] - reach, arc.center[0] + reach, arc.center[1] + reach]
    }

    fn reversed(&self) -> Self {
        let to = self.from;
        let segment = match self.segment {
            PathSegment::Quad { ctrl, .. } => PathSegment::Quad { ctrl, to },
            PathSegment::Cubic { ctrl1, ctrl2, .. } => PathSegment::Cubic { ctrl1: ctrl2, ctrl2: ctrl1, to },
            PathSegment::Arc { rx, ry, rotation, large_arc, sweep, .. } => PathSegment::Arc { rx, ry, rotation, large_arc, sweep: !sweep, to },
            _ => PathSegment::Line { to },
        };
        Self { from: self.to(), segment }
    }

    fn slice(&self, t0: f64, t1: f64, from: Point, to: Point) -> Self {
        if t0 <= 0.0 && t1 >= 1.0 { return Self { from, segment: self.with_end(to) }; }
        let segment = match self.segment {
            PathSegment::Quad { ctrl, to: end } => {
                let (a, b) = (mix(self.from, ctrl, t0), mix(ctrl, end, t0));
                PathSegment::Quad { ctrl: mix(a, b, t1), to }
            }
            PathSegment::Cubic { ctrl1, ctrl2, to: end } => {
                let points = [self.from, ctrl1, ctrl2, end];
                let left = crate::split_cubic(points, t1).map_or(points, |halves| halves[0]);
                let part = crate::split_cubic(left, if t1 > 0.0 { t0 / t1 } else { 0.0 }).map_or(left, |halves| halves[1]);
                PathSegment::Cubic { ctrl1: part[1], ctrl2: part[2], to }
            }
            PathSegment::Arc { rotation, sweep, .. } => match self.arc() {
                Some(arc) => PathSegment::Arc { rx: arc.radii[0], ry: arc.radii[1], rotation, large_arc: (arc.sweep * (t1 - t0)).abs() > PI, sweep, to },
                None => PathSegment::Line { to },
            },
            _ => PathSegment::Line { to },
        };
        Self { from, segment }
    }

    fn with_end(&self, to: Point) -> PathSegment {
        match self.segment {
            PathSegment::Quad { ctrl, .. } => PathSegment::Quad { ctrl, to },
            PathSegment::Cubic { ctrl1, ctrl2, .. } => PathSegment::Cubic { ctrl1, ctrl2, to },
            PathSegment::Arc { rx, ry, rotation, large_arc, sweep, .. } => PathSegment::Arc { rx, ry, rotation, large_arc, sweep, to },
            _ => PathSegment::Line { to },
        }
    }

    fn roots(&self, origin: Point, normal: Point, eps: f64) -> Vec<f64> {
        let side = |point: Point| normal[0] * (point[0] - origin[0]) + normal[1] * (point[1] - origin[1]);
        if let Some(points) = self.controls() { return cubic_roots(points.map(side), eps); }
        let Some(arc) = self.arc() else { return cubic_roots(line(self.from, self.to()).controls().map_or([0.0; 4], |points| points.map(side)), eps) };
        let (sin, cos) = arc.rotation.sin_cos();
        let a = arc.radii[0] * (normal[0] * cos + normal[1] * sin);
        let b = arc.radii[1] * (normal[1] * cos - normal[0] * sin);
        let (reach, offset) = (a.hypot(b), side(arc.center));
        if reach == 0.0 || offset.abs() > reach + eps || arc.sweep == 0.0 { return Vec::new(); }
        let (base, half) = (b.atan2(a), (-offset / reach).clamp(-1.0, 1.0).acos());
        let turn = TAU / arc.sweep.abs();
        [base + half, base - half].iter().filter_map(|angle| {
            let t = ((angle - arc.start) * arc.sweep.signum()).rem_euclid(TAU) / arc.sweep.abs();
            if t <= 1.0 + 1e-7 { Some(t.min(1.0)) } else { (t >= turn - 1e-7).then_some(0.0) }
        }).collect()
    }

    /// 🎯️ `(t on this edge, u on the segment a..b)` for every crossing or touch.
    fn hits(&self, a: Point, b: Point, eps: f64) -> Vec<(f64, f64)> {
        let delta = [b[0] - a[0], b[1] - a[1]];
        let length = delta[0].hypot(delta[1]);
        if length <= eps { return Vec::new(); }
        let slack = eps / length;
        self.roots(a, [-delta[1] / length, delta[0] / length], eps).into_iter().filter_map(|t| {
            let point = self.point(t);
            let u = ((point[0] - a[0]) * delta[0] + (point[1] - a[1]) * delta[1]) / (length * length);
            (u >= -slack && u <= 1.0 + slack).then(|| (t, u.clamp(0.0, 1.0)))
        }).collect()
    }

    fn snap(&self, t: f64, eps: f64) -> f64 {
        let point = self.point(t);
        if distance(point, self.from) <= eps { 0.0 } else if distance(point, self.to()) <= eps { 1.0 } else { t }
    }
}

fn edges_of(contour: &Contour) -> Vec<Edge> {
    let mut from = contour.start;
    let mut edges = Vec::with_capacity(contour.edges.len() + 1);
    for segment in &contour.edges {
        edges.push(Edge { from, segment: segment.clone() });
        from = end(segment);
    }
    if contour.closed && from != contour.start { edges.push(line(from, contour.start)); }
    edges
}

fn outline(edges: &[Edge], samples: usize) -> Vec<Point> {
    let mut out = Vec::new();
    for edge in edges {
        let mut flat = edge.flat(samples);
        flat.pop();
        out.append(&mut flat);
    }
    out
}

fn node(nodes: &mut Vec<Point>, point: Point, eps: f64) -> usize {
    nodes.iter().position(|&other| distance(other, point) <= eps * 10.0).unwrap_or_else(|| {
        nodes.push(point);
        nodes.len() - 1
    })
}

fn path_of(edges: &[Edge]) -> Vec<PathSegment> {
    let Some(first) = edges.first() else { return Vec::new() };
    let mut out = vec![PathSegment::Move { to: first.from }];
    out.extend(edges.iter().map(|edge| edge.segment.clone()));
    if matches!(out.last(), Some(PathSegment::Line { to }) if *to == first.from) { out.pop(); }
    out.push(PathSegment::Close);
    out
}

fn cut_open(edges: &[Edge], hits: impl Iterator<Item = (usize, f64)>) -> Option<Vec<Vec<PathSegment>>> {
    let count = edges.len() as f64;
    let mut cuts: Vec<f64> = hits.map(|(index, t)| index as f64 + t).collect();
    cuts.retain(|&at| at > 0.0 && at < count);
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
    if cuts.is_empty() { return None; }
    cuts.insert(0, 0.0);
    cuts.push(count);
    Some(cuts.windows(2).map(|pair| {
        let mut out: Vec<PathSegment> = Vec::new();
        for (index, edge) in edges.iter().enumerate() {
            let (t0, t1) = ((pair[0] - index as f64).max(0.0), (pair[1] - index as f64).min(1.0));
            if t1 - t0 <= 1e-9 { continue; }
            let part = edge.slice(t0, t1, if t0 <= 0.0 { edge.from } else { edge.point(t0) }, if t1 >= 1.0 { edge.to() } else { edge.point(t1) });
            if out.is_empty() { out.push(PathSegment::Move { to: part.from }); }
            out.push(part.segment);
        }
        out
    }).collect())
}

/// 🔎️ One winding and nearness test of two points against flattened rings, taken `SCAN` sides at a time.
#[derive(semio_framework_value::RetireOwned)]
struct Scan {
    points: [Point; 2],
    ring: usize,
    at: usize,
    turns: [i64; 2],
    near: bool,
}

impl Scan {
    fn new(points: [Point; 2]) -> Self {
        Self { points, ring: 0, at: 0, turns: [0, 0], near: false }
    }

    fn step(&mut self, rings: &[Vec<Point>], eps: f64) -> (usize, bool) {
        let Some(ring) = rings.get(self.ring) else { return (1, true) };
        let end = ring.len().min(self.at + SCAN);
        for at in self.at..end {
            let (a, b) = (ring[at], ring[(at + 1) % ring.len()]);
            self.near |= crate::picking::distance(self.points[0], a, b) <= eps;
            for (point, turns) in self.points.iter().zip(&mut self.turns) {
                if (a[1] > point[1]) == (b[1] > point[1]) { continue; }
                if a[0] + (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) > point[0] { *turns += if b[1] > a[1] { 1 } else { -1 }; }
            }
        }
        let cost = (end - self.at) * 2 + 1;
        self.at = end;
        if end == ring.len() {
            self.ring += 1;
            self.at = 0;
        }
        (cost, self.ring == rings.len())
    }

    fn filled(&self, side: usize, even_odd: bool) -> bool {
        if even_odd { self.turns[side] % 2 != 0 } else { self.turns[side] != 0 }
    }
}

#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
struct Event {
    s: f64,
    point: Point,
}

#[derive(semio_framework_value::RetireOwned)]
struct Outer {
    size: f64,
    flat: Vec<Point>,
    segments: Vec<PathSegment>,
}

#[derive(semio_framework_value::RetireOwned)]
struct Hole {
    size: f64,
    probe: Point,
    segments: Vec<PathSegment>,
}

/// 🚦️ The stages of a cut, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum Phase {
    Flatten,
    Cross,
    SelfCross,
    Meet,
    Probe,
    Recross,
    Nodes,
    Chords,
    Prune,
    Split,
    Walk,
    Holes,
    Strands,
    Open,
    Done,
}

/// 🔪️ A resumable cut: [`CutJob::advance`] does about [`KNIFE_TURN`] elementary tests, [`CutJob::finish`] hands out the answer.
#[derive(semio_framework_value::RetireOwned)]
pub struct CutJob {
    even_odd: bool,
    trail: Vec<Point>,
    closed: Vec<PathSegment>,
    loops: Vec<Vec<Edge>>,
    parts: Vec<Vec<PathSegment>>,
    strands: Vec<Vec<Edge>>,
    rings: Vec<Vec<Edge>>,
    samples: usize,
    eps: f64,
    phase: Phase,
    cursor: [usize; 4],
    searches: usize,
    tests: usize,
    winding_work: usize,
    spent: usize,
    hits: Vec<Hit>,
    flats: Vec<Vec<Point>>,
    boxes: Vec<[f64; 4]>,
    flat: Vec<Vec<Point>>,
    boundary: Vec<Vec<Point>>,
    meet: Vec<Vec<f64>>,
    stops: Vec<f64>,
    probes: Vec<f64>,
    sides: Option<[bool; 2]>,
    scan: Option<Scan>,
    events: Vec<Event>,
    nodes: Vec<Point>,
    hit_nodes: Vec<usize>,
    path: Vec<Point>,
    chords: Vec<Half>,
    bridges: Vec<bool>,
    used: Vec<bool>,
    halves: Vec<Half>,
    leaving: Vec<Vec<usize>>,
    taken: Vec<bool>,
    cycle: Vec<usize>,
    cycle_flat: Vec<Point>,
    cycle_area: f64,
    outers: Vec<Outer>,
    holes: Vec<Hole>,
    best: Option<usize>,
    pieces: Vec<Vec<PathSegment>>,
    changed: bool,
    resolve: bool,
    handed: bool,
}

/// 🎯️ One edge against one trail segment at `cursor` `[ring, edge, segment]`; boxes reject first.
fn cross_unit(loops: &[Vec<Edge>], trail: &[Point], eps: f64, cursor: &mut [usize; 4], searches: &mut usize, hits: &mut Vec<Hit>) -> Result<(usize, bool), &'static str> {
    let [ring, index, segment, _] = *cursor;
    let Some(edges) = loops.get(ring) else { return Ok((1, true)) };
    let Some(edge) = edges.get(index) else {
        *cursor = [ring + 1, 0, 0, 0];
        return Ok((1, false));
    };
    if segment + 1 >= trail.len() {
        *cursor = [ring, index + 1, 0, 0];
        return Ok((1, false));
    }
    cursor[2] += 1;
    let (a, b) = (trail[segment], trail[segment + 1]);
    let bounds = edge.bounds();
    if apart(bounds, box_of(&[a, b]), eps) { return Ok((1, false)); }
    let slack = eps * distance(a, b);
    let sides = [[bounds[0], bounds[1]], [bounds[2], bounds[1]], [bounds[2], bounds[3]], [bounds[0], bounds[3]]].map(|corner| cross(a, b, corner));
    if sides.iter().all(|&side| side > slack) || sides.iter().all(|&side| side < -slack) { return Ok((2, false)); }
    *searches += 1;
    if *searches > KNIFE_SEARCH_CAPACITY { return Err(CAPACITY); }
    for (t, u) in edge.hits(a, b, eps) {
        let t = edge.snap(t, eps);
        hits.push(Hit { ring, edge: index, t, s: segment as f64 + u, point: edge.point(t) });
    }
    if hits.len() > KNIFE_CROSSING_CAPACITY { return Err(CAPACITY); }
    Ok((SEARCH_COST, false))
}

impl CutJob {
    /// 🚀️ Admits the path and the trail, both in the same coordinates.
    pub fn new(segments: &[PathSegment], trail: &[Point], even_odd: bool) -> Result<Self, &'static str> {
        if !segments.iter().all(valid_path_segment) { return Err("drawing.path.invalid-path-geometry"); }
        let drawn: Vec<Contour> = contours(segments)?.into_iter().filter(|part| !part.edges.is_empty()).collect();
        let mut trail: Vec<Point> = trail.iter().copied().filter(|point| point.iter().all(|value| value.is_finite())).collect();
        trail.dedup();
        let (closed, open): (Vec<Contour>, Vec<Contour>) = drawn.into_iter().partition(|part| part.closed);
        let loops: Vec<Vec<Edge>> = closed.iter().map(edges_of).collect();
        let strands: Vec<Vec<Edge>> = open.iter().map(edges_of).collect();
        let short = trail.len() < 2;
        if !short && (trail.len() > KNIFE_TRAIL_CAPACITY || loops.iter().chain(&strands).map(Vec::len).sum::<usize>() > KNIFE_EDGE_CAPACITY) { return Err(CAPACITY); }
        let curves = loops.iter().flatten().filter(|edge| !matches!(edge.segment, PathSegment::Line { .. })).count();
        let size = loops.iter().chain(&strands).flatten().map(Edge::bounds).chain([box_of(&trail)]).flat_map(|bounds| bounds).filter(|value| value.is_finite()).fold(1.0_f64, |size, value| size.max(value.abs()));
        Ok(Self {
            even_odd, trail, closed: assemble(&closed), loops, parts: open.iter().map(Contour::segments).collect(), strands, rings: Vec::new(),
            samples: (FLAT_BUDGET / curves.max(1)).clamp(8, SAMPLES), eps: 1e-7 * size, phase: if short { Phase::Done } else { Phase::Flatten }, cursor: [0; 4],
            searches: 0, tests: 0, winding_work: 0, spent: 0, hits: Vec::new(), flats: Vec::new(), boxes: Vec::new(), flat: Vec::new(), boundary: Vec::new(), meet: Vec::new(), stops: Vec::new(), probes: Vec::new(), sides: None, scan: None,
            events: Vec::new(), nodes: Vec::new(), hit_nodes: Vec::new(), path: Vec::new(), chords: Vec::new(), bridges: Vec::new(), used: Vec::new(), halves: Vec::new(), leaving: Vec::new(), taken: Vec::new(), cycle: Vec::new(), cycle_flat: Vec::new(), cycle_area: 0.0, outers: Vec::new(), holes: Vec::new(), best: None,
            pieces: Vec::new(), changed: false, resolve: false, handed: false,
        })
    }

    /// ▶️ Works until about `budget` elementary tests are spent; `true` once the answer is ready.
    pub fn advance(&mut self, budget: usize) -> Result<bool, &'static str> {
        self.spent = 0;
        while self.phase != Phase::Done {
            self.spent += self.unit()?;
            if self.spent >= budget { break; }
        }
        Ok(self.phase == Phase::Done)
    }

    /// 🧾️ The elementary tests the last turn spent.
    pub fn last_turn_cost(&self) -> usize {
        self.spent
    }

    /// 📊️ Finished and total progress units; never goes backwards.
    pub fn progress(&self) -> (usize, usize) {
        let (done, of) = match self.phase {
            Phase::Cross => (self.cursor[0], self.loops.len()),
            Phase::Meet => (self.cursor[0], self.flats.len()),
            Phase::Probe => (self.cursor[0], self.loops.len()),
            Phase::Recross => (self.cursor[0], self.rings.len()),
            Phase::Chords => (self.cursor[0], self.events.len()),
            Phase::Walk => (self.cursor[0], self.halves.len()),
            _ => (0, 1),
        };
        (self.phase as usize * 1000 + (done * 1000 / of.max(1)).min(999), Phase::Done as usize * 1000)
    }

    /// 🏁️ The answer, handed out once after `advance` returned `true`, else `None`.
    pub fn finish(&mut self) -> Option<Cut> {
        (self.phase == Phase::Done && !std::mem::replace(&mut self.handed, true)).then(|| if self.resolve { Cut::NeedsResolving } else if self.changed { Cut::Pieces(std::mem::take(&mut self.pieces)) } else { Cut::Unchanged })
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.cursor = [0; 4];
        self.scan = None;
    }

    fn give_up(&mut self) {
        self.resolve = true;
        self.enter(Phase::Done);
    }

    fn open_strands(&mut self) {
        if !self.changed && !self.closed.is_empty() { self.pieces.push(self.closed.clone()); }
        self.hits.clear();
        self.enter(Phase::Strands);
    }

    fn unit(&mut self) -> Result<usize, &'static str> {
        let eps = self.eps;
        match self.phase {
            Phase::Flatten => {
                let [ring, index, ..] = self.cursor;
                let Some(edges) = self.loops.get(ring) else {
                    self.enter(Phase::Cross);
                    return Ok(1);
                };
                let Some(edge) = edges.get(index) else {
                    self.cursor = [ring + 1, 0, 0, 0];
                    return Ok(1);
                };
                let points = edge.flat(self.samples);
                if index == 0 { self.flat.push(Vec::new()); }
                if let Some(outline) = self.flat.last_mut() { outline.extend_from_slice(&points[..points.len() - 1]); }
                self.boxes.push(box_of(&points));
                let cost = points.len();
                self.flats.push(points);
                self.cursor[1] += 1;
                Ok(cost)
            }
            Phase::Cross => {
                let (cost, done) = cross_unit(&self.loops, &self.trail, eps, &mut self.cursor, &mut self.searches, &mut self.hits)?;
                if done {
                    self.enter(Phase::SelfCross);
                    self.cursor = [0, 2, 0, 0];
                }
                Ok(cost)
            }
            Phase::Meet => self.meet_unit(),
            Phase::Probe => self.probe_unit(),
            Phase::Recross => {
                let (cost, done) = cross_unit(&self.rings, &self.trail, eps, &mut self.cursor, &mut self.searches, &mut self.hits)?;
                if done {
                    self.events.extend(self.hits.iter().map(|hit| Event { s: hit.s, point: hit.point }));
                    self.events.sort_by(|a, b| a.s.total_cmp(&b.s));
                    self.enter(Phase::Nodes);
                }
                Ok(cost)
            }
            Phase::SelfCross => {
                let [first, second, ..] = self.cursor;
                if first + 1 >= self.trail.len() {
                    if self.loops.is_empty() || (self.hits.is_empty() && self.events.is_empty()) {
                        self.open_strands();
                    } else {
                        self.meet = vec![Vec::new(); self.flats.len()];
                        self.enter(Phase::Meet);
                        self.cursor = [0, 0, 0, 2];
                    }
                    return Ok(1);
                }
                if second + 1 >= self.trail.len() {
                    self.cursor = [first + 1, first + 3, 0, 0];
                    return Ok(1);
                }
                self.cursor[1] += 1;
                if apart(box_of(&self.trail[first..first + 2]), box_of(&self.trail[second..second + 2]), eps) { return Ok(1); }
                let edge = line(self.trail[first], self.trail[first + 1]);
                for (t, u) in edge.hits(self.trail[second], self.trail[second + 1], eps) {
                    let point = edge.point(t);
                    self.events.push(Event { s: first as f64 + t, point });
                    self.events.push(Event { s: second as f64 + u, point });
                }
                if self.events.len() > KNIFE_CROSSING_CAPACITY * 2 { return Err(CAPACITY); }
                Ok(SEARCH_COST)
            }
            Phase::Nodes => {
                let Some(hit) = self.hits.get(self.cursor[0]) else {
                    self.enter(Phase::Chords);
                    return Ok(1);
                };
                let at = node(&mut self.nodes, hit.point, eps);
                self.hit_nodes.push(at);
                self.cursor[0] += 1;
                Ok(self.nodes.len())
            }
            Phase::Chords => self.chord_unit(),
            Phase::Prune => Ok(self.prune_unit()),
            Phase::Split => Ok(self.split_unit()),
            Phase::Walk => Ok(self.walk_unit()),
            Phase::Holes => Ok(self.hole_unit()),
            Phase::Strands => {
                let (cost, done) = cross_unit(&self.strands, &self.trail, eps, &mut self.cursor, &mut self.searches, &mut self.hits)?;
                if done { self.enter(Phase::Open); }
                Ok(cost)
            }
            Phase::Open => {
                let at = self.cursor[0];
                let Some(edges) = self.strands.get(at) else {
                    self.enter(Phase::Done);
                    return Ok(1);
                };
                let cost = edges.len() + self.hits.len() + 1;
                match cut_open(edges, self.hits.iter().filter(|hit| hit.ring == at).map(|hit| (hit.edge, hit.t))) {
                    Some(cuts) => {
                        self.changed = true;
                        self.pieces.extend(cuts);
                    }
                    None => self.pieces.push(self.parts[at].clone()),
                }
                self.cursor[0] += 1;
                Ok(cost)
            }
            Phase::Done => Ok(1),
        }
    }

    /// 🪢️ One segment pair of two flattened edges, `cursor` `[first, second, a, b]`.
    fn meet_unit(&mut self) -> Result<usize, &'static str> {
        let eps = self.eps;
        let [first, second, a, b] = self.cursor;
        let count = self.flats.len();
        if first == count {
            self.enter(Phase::Probe);
            return Ok(1);
        }
        if second == count {
            self.cursor = [first + 1, first + 1, 0, 2];
            return Ok(1);
        }
        if a + 1 >= self.flats[first].len() || (a == 0 && apart(self.boxes[first], self.boxes[second], eps)) {
            let next = second + 1;
            self.cursor = [first, next, 0, if first == next { 2 } else { 0 }];
            return Ok(1);
        }
        if b + 1 >= self.flats[second].len() {
            self.cursor = [first, second, a + 1, if first == second { a + 3 } else { 0 }];
            return Ok(1);
        }
        self.cursor[3] += 1;
        self.tests += 1;
        if self.tests > KNIFE_PAIR_CAPACITY { return Err(CAPACITY); }
        let (p, q) = (self.flats[first][a], self.flats[first][a + 1]);
        let (c, d) = (self.flats[second][b], self.flats[second][b + 1]);
        if apart(box_of(&[p, q]), box_of(&[c, d]), eps) { return Ok(1); }
        let (length, other) = (distance(p, q), distance(c, d));
        if length <= eps || other <= eps { return Ok(1); }
        let turn = (q[0] - p[0]) * (d[1] - c[1]) - (q[1] - p[1]) * (d[0] - c[0]);
        if turn.abs() > 1e-9 * length * other {
            let (u, v) = (cross(p, c, d) / turn, cross(c, q, p) / turn);
            let (slack, reach) = (eps / length, eps / other);
            let inside = |position: f64, flat: &[Point], slack: f64| position > slack && position < (flat.len() - 1) as f64 - slack;
            if u >= -slack && u <= 1.0 + slack && v >= -reach && v <= 1.0 + reach {
                if inside(a as f64 + u, &self.flats[first], slack) && inside(b as f64 + v, &self.flats[second], reach) { self.give_up(); }
                self.meet[first].push(a as f64 + u.clamp(0.0, 1.0));
                self.meet[second].push(b as f64 + v.clamp(0.0, 1.0));
            }
        } else if cross(p, q, c).abs() <= eps * length {
            let along = |point: Point| ((point[0] - p[0]) * (q[0] - p[0]) + (point[1] - p[1]) * (q[1] - p[1])) / (length * length);
            let (low, high) = (along(c).min(along(d)), along(c).max(along(d)));
            if (high.min(1.0) - low.max(0.0)) * length > eps * 10.0 { self.give_up(); }
        }
        Ok(2)
    }

    /// 🧭️ Decides which contours bound the fill, `cursor` `[contour, edges loaded in it, probe, edges loaded in all]`; a contour is dropped only when both sides of all its stretches are filled.
    fn probe_unit(&mut self) -> Result<usize, &'static str> {
        let eps = self.eps;
        let [contour, loaded, probe, edge] = self.cursor;
        if let Some(scan) = self.scan.as_mut() {
            let (cost, done) = scan.step(&self.flat, eps);
            self.winding_work += cost;
            if self.winding_work > KNIFE_WINDING_CAPACITY { return Err(CAPACITY); }
            if done {
                let found = [scan.filled(0, self.even_odd), scan.filled(1, self.even_odd)];
                self.scan = None;
                self.cursor[2] += 1;
                if self.sides.is_some_and(|seen| seen != found) { self.give_up(); }
                self.sides = Some(found);
            }
            return Ok(cost);
        }
        let Some(edges) = self.loops.get(contour) else {
            self.hits.clear();
            self.enter(Phase::Recross);
            return Ok(1);
        };
        if probe < self.probes.len() {
            let points = &self.flats[edge - 1];
            let at = self.probes[probe];
            let segment = (at.floor() as usize).min(points.len() - 2);
            let (a, b) = (points[segment], points[segment + 1]);
            let length = distance(a, b);
            if length <= eps || self.stops.iter().any(|&stop| (stop - at).abs() * length < eps * 300.0) {
                self.cursor[2] += 1;
                return Ok(self.stops.len() + 1);
            }
            let middle = mix(a, b, at - segment as f64);
            let normal = [(a[1] - b[1]) / length * eps * 100.0, (b[0] - a[0]) / length * eps * 100.0];
            self.scan = Some(Scan::new([[middle[0] + normal[0], middle[1] + normal[1]], [middle[0] - normal[0], middle[1] - normal[1]]]));
            return Ok(self.stops.len() + 1);
        }
        if loaded < edges.len() {
            let count = self.flats[edge].len() - 1;
            let mut stops = self.meet[edge].clone();
            stops.extend([0.0, count as f64]);
            stops.sort_by(f64::total_cmp);
            stops.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
            let places: &[f64] = if self.flats.len() <= FEW_EDGES { &[0.25, 0.5, 0.75] } else { &[0.5] };
            self.probes = if stops.len() == 2 { places.iter().map(|part| part * count as f64).collect() } else { stops.windows(2).map(|pair| (pair[0] + pair[1]) / 2.0).collect() };
            let cost = stops.len() + 1;
            self.stops = stops;
            self.cursor = [contour, loaded + 1, 0, edge + 1];
            return Ok(cost);
        }
        match self.sides.take() {
            Some([true, false]) => {
                self.rings.push(edges.clone());
                self.boundary.push(self.flat[contour].clone());
            }
            Some([false, true]) => {
                self.rings.push(edges.iter().rev().map(Edge::reversed).collect());
                self.boundary.push(self.flat[contour].clone());
            }
            Some([false, false]) => self.give_up(),
            _ => {}
        }
        let cost = self.flat[contour].len() + 1;
        if self.phase == Phase::Probe {
            self.probes.clear();
            self.cursor = [contour + 1, 0, 0, edge];
        }
        Ok(cost)
    }

    /// 🌉️ Drops the chords that are bridges, one chord per unit at `cursor[0]`: without it the graph of the boundaries and the other chords no longer joins its ends, so it separates nothing.
    fn prune_unit(&mut self) -> usize {
        fn root(parents: &mut [usize], mut at: usize) -> usize {
            while parents[at] != at {
                parents[at] = parents[parents[at]];
                at = parents[at];
            }
            at
        }
        let at = self.cursor[0];
        if let Some(chord) = self.chords.get(at) {
            let mut parents: Vec<usize> = (0..self.nodes.len()).collect();
            let mut firsts = vec![None; self.rings.len()];
            let around = self.hits.iter().zip(&self.hit_nodes).filter_map(|(hit, &node)| match firsts[hit.ring] {
                Some(first) => Some((first, node)),
                None => {
                    firsts[hit.ring] = Some(node);
                    None
                }
            });
            let others = self.chords.iter().enumerate().filter(|(other, _)| *other != at).map(|(_, chord)| (chord.from, chord.to));
            for (a, b) in around.chain(others) {
                let (a, b) = (root(&mut parents, a), root(&mut parents, b));
                parents[a] = b;
            }
            self.bridges.push(root(&mut parents, chord.from) != root(&mut parents, chord.to));
            self.cursor[0] += 1;
            return self.hits.len() + self.chords.len() + self.nodes.len();
        }
        let mut bridges = std::mem::take(&mut self.bridges).into_iter();
        self.chords.retain(|_| !bridges.next().unwrap_or(false));
        if self.chords.is_empty() {
            self.open_strands();
        } else {
            self.changed = true;
            self.used = vec![false; self.nodes.len()];
            for chord in &self.chords {
                self.used[chord.from] = true;
                self.used[chord.to] = true;
            }
            self.enter(Phase::Split);
        }
        self.nodes.len() + 1
    }

    /// ✂️ One stretch of the trail between two events: is it a chord through the fill.
    fn chord_unit(&mut self) -> Result<usize, &'static str> {
        let eps = self.eps;
        let [at, stage, ..] = self.cursor;
        if at + 1 >= self.events.len() {
            self.enter(Phase::Prune);
            return Ok(1);
        }
        let (start, end) = (self.events[at], self.events[at + 1]);
        if let Some(scan) = self.scan.as_mut() {
            let rings = if stage == 0 { &self.boundary } else { &self.flat };
            let (cost, done) = scan.step(rings, eps * 10.0);
            if !done { return Ok(cost); }
            let (near, filled, points) = (scan.near, scan.filled(0, self.even_odd), scan.points);
            self.scan = None;
            if stage == 0 && !near {
                self.cursor[1] = 1;
                self.scan = Some(Scan::new(points));
                return Ok(cost);
            }
            self.cursor = [at + 1, 0, 0, 0];
            if stage == 0 || !filled { return Ok(cost); }
            let (from, to) = (node(&mut self.nodes, start.point, eps), node(&mut self.nodes, end.point, eps));
            let last = self.path.len() - 1;
            self.path[0] = self.nodes[from];
            self.path[last] = self.nodes[to];
            self.chords.push(Half { from, to, edges: self.path.windows(2).map(|part| line(part[0], part[1])).collect() });
            return Ok(cost + self.nodes.len() * 2);
        }
        let mut path = vec![start.point];
        for vertex in self.trail.iter().take(end.s.floor() as usize + 1).skip(start.s.floor() as usize + 1) {
            if distance(*vertex, path[path.len() - 1]) > eps && distance(*vertex, end.point) > eps { path.push(*vertex); }
        }
        path.push(end.point);
        let cost = path.len();
        if path.len() == 2 && distance(start.point, end.point) <= eps * 10.0 {
            self.cursor = [at + 1, 0, 0, 0];
            return Ok(cost);
        }
        let probe = mix(path[0], path[1], 0.5);
        self.path = path;
        self.cursor[1] = 0;
        self.scan = Some(Scan::new([probe, probe]));
        Ok(cost)
    }

    /// 🔨️ Splits one boundary edge at the chord ends on it, `cursor` `[ring, edge]`; after the last one the chords join the graph.
    fn split_unit(&mut self) -> usize {
        let eps = self.eps;
        let [ring, index, ..] = self.cursor;
        let Some(edges) = self.rings.get(ring) else {
            let count = self.chords.len();
            for chord in std::mem::take(&mut self.chords) {
                let back = Half { from: chord.to, to: chord.from, edges: chord.edges.iter().rev().map(Edge::reversed).collect() };
                self.halves.push(chord);
                self.halves.push(back);
            }
            self.leaving = vec![Vec::new(); self.nodes.len()];
            for (at, half) in self.halves.iter().enumerate() { self.leaving[half.from].push(at); }
            self.taken = vec![false; self.halves.len()];
            self.enter(Phase::Walk);
            return count + self.halves.len() + self.nodes.len();
        };
        let Some(edge) = edges.get(index) else {
            self.cursor = [ring + 1, 0, 0, 0];
            return 1;
        };
        let mut cuts: Vec<(f64, usize)> = self.hits.iter().zip(&self.hit_nodes).filter(|(hit, &at)| hit.ring == ring && hit.edge == index && hit.t > 0.0 && hit.t < 1.0 && self.used[at]).map(|(hit, &at)| (hit.t, at)).collect();
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        cuts.dedup_by_key(|cut| cut.1);
        cuts.insert(0, (0.0, node(&mut self.nodes, edge.from, eps)));
        cuts.push((1.0, node(&mut self.nodes, edge.to(), eps)));
        for pair in cuts.windows(2) {
            let ((t0, from), (t1, to)) = (pair[0], pair[1]);
            if from == to && t1 - t0 < 0.5 { continue; }
            self.halves.push(Half { from, to, edges: vec![edge.slice(t0, t1, self.nodes[from], self.nodes[to])] });
        }
        self.cursor[1] += 1;
        self.hits.len() + self.nodes.len() * 2
    }

    /// 🚶️ One step along the face being traced, `cursor[0]` the next unvisited start.
    fn walk_unit(&mut self) -> usize {
        let eps = self.eps;
        let start = self.cursor[0];
        let Some(&current) = self.cycle.last() else {
            if start == self.halves.len() {
                self.enter(Phase::Holes);
            } else if self.taken[start] {
                self.cursor[0] += 1;
            } else {
                self.taken[start] = true;
                self.cycle.push(start);
                return self.trace(start) + 1;
            }
            return 1;
        };
        let heading = |edge: &Edge, t: f64, origin: Point| { let point = edge.point(t); (point[1] - origin[1]).atan2(point[0] - origin[0]) };
        let half = &self.halves[current];
        let next = half.edges.last().and_then(|last| {
            let back = heading(last, 1.0 - TANGENT_STEP, self.nodes[half.to]);
            self.leaving[half.to].iter().copied().filter(|&at| !self.taken[at] || at == start).map(|at| {
                let turn = self.halves[at].edges.first().map_or(0.0, |edge| (back - heading(edge, TANGENT_STEP, self.nodes[self.halves[at].from])).rem_euclid(TAU));
                (if turn < 1e-7 || turn > TAU - 1e-7 { TAU } else { turn }, at)
            }).min_by(|a, b| a.0.total_cmp(&b.0))
        });
        let cost = self.leaving[half.to].len() + 1;
        match next {
            Some((_, at)) if at != start => {
                self.taken[at] = true;
                self.cycle.push(at);
                return cost + self.trace(at);
            }
            Some(_) => {
                let edges: Vec<Edge> = self.cycle.iter().flat_map(|&at| self.halves[at].edges.iter().cloned()).collect();
                let flat = std::mem::take(&mut self.cycle_flat);
                let size = match (flat.last(), flat.first()) {
                    (Some(a), Some(b)) => (self.cycle_area + a[0] * b[1] - b[0] * a[1]) / 2.0,
                    _ => 0.0,
                };
                let done = cost + edges.len();
                self.cycle_area = 0.0;
                if size > eps { self.outers.push(Outer { size, flat, segments: path_of(&edges) }); } else if size < -eps { self.holes.push(Hole { size: -size, probe: edges[0].point(0.5), segments: path_of(&edges) }); }
                self.cycle.clear();
                self.cursor[0] += 1;
                return done;
            }
            None => {
                self.cycle.clear();
                self.cycle_flat.clear();
                self.cycle_area = 0.0;
                self.cursor[0] += 1;
            }
        }
        cost
    }

    /// ➕️ Appends one half edge to the traced outline and its running shoelace sum; returns the points added.
    fn trace(&mut self, half: usize) -> usize {
        let flat = outline(&self.halves[half].edges, self.samples);
        for &point in &flat {
            if let Some(&last) = self.cycle_flat.last() { self.cycle_area += last[0] * point[1] - point[0] * last[1]; }
            self.cycle_flat.push(point);
        }
        flat.len()
    }

    /// 🕳️ Gives each hole to the smallest face around it, `cursor` `[hole, face]`.
    fn hole_unit(&mut self) -> usize {
        let [hole, face, ..] = self.cursor;
        if hole == self.holes.len() {
            self.pieces = std::mem::take(&mut self.outers).into_iter().map(|outer| outer.segments).collect();
            self.open_strands();
            return self.pieces.len() + 1;
        }
        if face == self.outers.len() {
            if let Some(best) = self.best.take() {
                let segments = std::mem::take(&mut self.holes[hole].segments);
                self.outers[best].segments.extend(segments);
            }
            self.cursor = [hole + 1, 0, 0, 0];
            return 1;
        }
        if self.outers[face].size <= self.holes[hole].size * (1.0 + 1e-9) {
            self.cursor[1] += 1;
            return 1;
        }
        let probe = self.holes[hole].probe;
        let scan = self.scan.get_or_insert_with(|| Scan::new([probe, probe]));
        let (cost, done) = scan.step(std::slice::from_ref(&self.outers[face].flat), 0.0);
        if done {
            if scan.turns[0] != 0 && self.best.is_none_or(|best| self.outers[face].size < self.outers[best].size) { self.best = Some(face); }
            self.scan = None;
            self.cursor[1] += 1;
        }
        cost
    }
}

/// 🔪️ Cuts `segments` with `trail`, both in the same coordinates, running a [`CutJob`] to its end.
pub fn cut(segments: &[PathSegment], trail: &[Point], even_odd: bool) -> Result<Cut, &'static str> {
    let mut job = CutJob::new(segments, trail, even_odd)?;
    while !job.advance(KNIFE_TURN)? {}
    Ok(job.finish().unwrap_or(Cut::Unchanged))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
