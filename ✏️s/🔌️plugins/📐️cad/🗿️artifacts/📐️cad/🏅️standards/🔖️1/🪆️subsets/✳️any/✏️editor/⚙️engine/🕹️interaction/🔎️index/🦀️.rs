//! 🔎️ The scene index `scene.snap` and `scene.host` read: built once from a [`CommitScene`] per scene revision and
//! reused by every pointer move, so a move examines only the grid cells around the pointer.
//! @see [`super::attach_scene`]

use super::hosts::{host_axis, local_box, GeometryPoints};
pub use super::hosts::host_span;
use super::edge_blends::{EdgeBlend, RefusedBlend};
use super::scene::{add, operand_kind, rotate, CommitScene, OperandKind, Opening, Point, Wire};
use super::{distance, target_id, vec3_json};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::CadObject;
use std::collections::{HashMap, HashSet, VecDeque};
use std::f64::consts::{PI, TAU};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// 📏️ The snap and host tolerance an effect without `tolerance` uses, metres.
pub const DEFAULT_TOLERANCE: f64 = 0.25;
/// ▦ The spacing of the world grid `scene.snap` falls back to in the app, metres.
pub const GRID_STEP: f64 = 1.0;

const CELL: f64 = 1.0;
const MAXIMUM_CELLS: i64 = 64;
/// ▦ How many fine cells a coarse cell spans along each side; items too long for the fine grid live in the coarse one.
const COARSE: i64 = 16;
const MAXIMUM_QUERY_CELLS: i64 = 400;
const CACHE_CAPACITY: usize = 8;
/// 🎨️ How many analysed edge picks one scene revision remembers.
const BLEND_CAPACITY: usize = 32;
const EPSILON: f64 = 1e-9;
/// 📏️ How far apart two curves may pass and still cross, metres.
const REACH: f64 = 1e-6;
const REACH_ANGLE: f64 = 1e-9;
/// ❌️ The most curves near the pointer that are crossed pairwise, the closest first.
const MAXIMUM_CROSSED: usize = 32;

/// 🧲️ What a snap landed on, in priority order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SnapKind {
    Endpoint,
    Intersection,
    Midpoint,
    Center,
    Quadrant,
    Perpendicular,
    Tangent,
    Edge,
    Nearest,
    Grid,
    None,
}

impl SnapKind {
    /// 🧲️ Every kind that can be switched off, in priority order.
    pub const TOGGLED: [Self; 10] = [Self::Endpoint, Self::Intersection, Self::Midpoint, Self::Center, Self::Quadrant, Self::Perpendicular, Self::Tangent, Self::Edge, Self::Nearest, Self::Grid];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Endpoint => "endpoint",
            Self::Intersection => "intersection",
            Self::Midpoint => "midpoint",
            Self::Center => "center",
            Self::Quadrant => "quadrant",
            Self::Perpendicular => "perpendicular",
            Self::Tangent => "tangent",
            Self::Edge => "edge",
            Self::Nearest => "nearest",
            Self::Grid => "grid",
            Self::None => "none",
        }
    }
}

/// 🚫️ How a window snaps: the kinds it switched off (by default none) and its grid step in millimetres (0: the index's own).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SnapOff(u16, u32);

impl SnapOff {
    pub fn from_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Self {
        Self(names.into_iter().filter_map(|name| SnapKind::TOGGLED.into_iter().find(|kind| kind.as_str() == name)).fold(0, |off, kind| off | 1 << kind as u16), 0)
    }

    /// ▦ The same choice snapping to a grid of `metres`.
    pub fn with_grid_step(mut self, metres: f64) -> Self {
        self.1 = (metres * 1000.0).round().clamp(0.0, f64::from(u32::MAX)) as u32;
        self
    }

    pub fn allows(self, kind: SnapKind) -> bool {
        self.0 & (1 << kind as u16) == 0
    }
}

/// 🌙️ A circular arc: `start` and `side` are the unit directions at angle 0 and a quarter turn, `sweep` the angle covered.
#[derive(Clone, Copy, Debug)]
struct Arc3 {
    center: Point,
    normal: Point,
    start: Point,
    side: Point,
    radius: f64,
    sweep: f64,
}

fn minus(a: Point, b: Point) -> Point {
    std::array::from_fn(|axis| a[axis] - b[axis])
}

fn along(a: Point, direction: Point, factor: f64) -> Point {
    std::array::from_fn(|axis| a[axis] + direction[axis] * factor)
}

fn inner(a: Point, b: Point) -> f64 {
    (0..3).map(|axis| a[axis] * b[axis]).sum()
}

fn crossed(a: Point, b: Point) -> Point {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn normalised(a: Point) -> Option<Point> {
    let length = inner(a, a).sqrt();
    (length > EPSILON).then(|| a.map(|side| side / length))
}

impl Arc3 {
    fn new(center: Point, normal: Point, from: Point, sweep: f64) -> Option<Self> {
        let normal = normalised(normal)?;
        let arm = minus(from, center);
        let radius = inner(arm, arm).sqrt();
        let start = normalised(arm)?;
        Some(Self { center, normal, start, side: crossed(normal, start), radius, sweep })
    }

    fn at(&self, angle: f64) -> Point {
        along(along(self.center, self.start, self.radius * angle.cos()), self.side, self.radius * angle.sin())
    }

    fn angle(&self, point: Point) -> f64 {
        let arm = minus(point, self.center);
        inner(arm, self.side).atan2(inner(arm, self.start)).rem_euclid(TAU)
    }

    fn covers(&self, angle: f64) -> bool {
        let angle = angle.rem_euclid(TAU);
        angle <= self.sweep + REACH_ANGLE || angle >= TAU - REACH_ANGLE
    }

    fn closest(&self, point: Point) -> Point {
        let angle = self.angle(point);
        if self.covers(angle) {
            return self.at(angle);
        }
        self.at(if angle - self.sweep < TAU - angle { self.sweep } else { 0.0 })
    }

    /// ⊥️ The points where the line from `from` meets the arc at a right angle.
    fn feet(&self, from: Point) -> impl Iterator<Item = Point> + '_ {
        let arm = minus(from, self.center);
        let flat = inner(arm, self.side).hypot(inner(arm, self.start));
        let angle = self.angle(from);
        [angle, angle + PI].into_iter().filter(move |angle| flat > EPSILON && self.covers(*angle)).map(move |angle| self.at(angle))
    }

    /// 📐️ The points where a line from `from` touches the arc.
    fn touches(&self, from: Point) -> impl Iterator<Item = Point> + '_ {
        let arm = minus(from, self.center);
        let flat = inner(arm, self.side).hypot(inner(arm, self.start));
        let angle = self.angle(from);
        let spread = (self.radius / flat).clamp(-1.0, 1.0).acos();
        [angle + spread, angle - spread].into_iter().filter(move |angle| flat > self.radius + REACH && self.covers(*angle)).map(move |angle| self.at(angle))
    }

    fn holds(&self, point: Point) -> bool {
        let arm = minus(point, self.center);
        inner(arm, self.normal).abs() <= REACH && (inner(arm, arm).sqrt() - self.radius).abs() <= REACH && self.covers(self.angle(point))
    }

    /// ❌️ Where the segment `from`–`to` meets the arc.
    fn cuts_segment(&self, from: Point, to: Point) -> Vec<Point> {
        let Some(direction) = normalised(minus(to, from)) else { return Vec::new() };
        let length = distance(from, to);
        let offset = minus(from, self.center);
        let tilt = inner(direction, self.normal);
        let stops = if tilt.abs() > REACH {
            vec![-inner(offset, self.normal) / tilt]
        } else {
            let middle = -inner(offset, direction);
            let nearest = along(offset, direction, middle);
            let spare = self.radius * self.radius - inner(nearest, nearest);
            if spare < -REACH * self.radius {
                return Vec::new();
            }
            let half = spare.max(0.0).sqrt();
            vec![middle - half, middle + half]
        };
        stops.into_iter().filter(|stop| *stop >= -REACH && *stop <= length + REACH).map(|stop| along(from, direction, stop)).filter(|point| self.holds(*point)).collect()
    }

    /// ❌️ Where two arcs of one plane meet.
    fn cuts_arc(&self, other: &Self) -> Vec<Point> {
        let apart = minus(other.center, self.center);
        let tilted = crossed(self.normal, other.normal);
        if inner(tilted, tilted).sqrt() > REACH || inner(apart, self.normal).abs() > REACH {
            return Vec::new();
        }
        let gap = inner(apart, apart).sqrt();
        let Some(toward) = normalised(apart) else { return Vec::new() };
        let foot = (gap * gap + self.radius * self.radius - other.radius * other.radius) / (2.0 * gap);
        let spare = self.radius * self.radius - foot * foot;
        if spare < -REACH * self.radius {
            return Vec::new();
        }
        let side = crossed(self.normal, toward);
        let height = spare.max(0.0).sqrt();
        [height, -height].into_iter().map(|height| along(along(self.center, toward, foot), side, height)).filter(|point| self.holds(*point) && other.holds(*point)).collect()
    }

    /// 🧭️ The points at quarter turns from the world x axis (from y where x is the normal) that the arc covers.
    fn quadrants(&self) -> impl Iterator<Item = Point> + '_ {
        let flat = |axis: Point| normalised(along(axis, self.normal, -inner(axis, self.normal)));
        let first = flat([1.0, 0.0, 0.0]).or_else(|| flat([0.0, 1.0, 0.0]));
        first.into_iter().flat_map(move |first| {
            let second = crossed(self.normal, first);
            [(first, 1.0), (second, 1.0), (first, -1.0), (second, -1.0)].into_iter().map(move |(axis, sign)| along(self.center, axis, sign * self.radius))
        }).filter(move |point| self.covers(self.angle(*point)))
    }
}

/// ❌️ The point two segments share, if they cross or meet.
fn crossing(a: (Point, Point), b: (Point, Point)) -> Option<Point> {
    let (u, v, w) = (minus(a.1, a.0), minus(b.1, b.0), minus(a.0, b.0));
    let (uu, uv, vv, uw, vw) = (inner(u, u), inner(u, v), inner(v, v), inner(u, w), inner(v, w));
    let denominator = uu * vv - uv * uv;
    if denominator <= EPSILON * uu * vv {
        return None;
    }
    let s = (uv * vw - vv * uw) / denominator;
    let t = (uu * vw - uv * uw) / denominator;
    let (slack_s, slack_t) = (REACH / uu.sqrt(), REACH / vv.sqrt());
    if s < -slack_s || s > 1.0 + slack_s || t < -slack_t || t > 1.0 + slack_t {
        return None;
    }
    let on_a = along(a.0, u, s);
    (distance(on_a, along(b.0, v, t)) <= REACH).then_some(on_a)
}

#[derive(Clone, Copy, Debug)]
enum Item {
    Point(u32),
    Edge(u32),
    Host(u32),
}

#[derive(Clone, Debug)]
struct Feature {
    kind: SnapKind,
    point: Point,
    owner: u32,
}

#[derive(Clone, Debug)]
struct Edge {
    from: Point,
    to: Point,
    owner: u32,
    shape: Shape,
}

/// 〰️ What an indexed segment stands for: itself, a chord of an arc, or a chord of a free curve.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    Straight,
    Arc(u32),
    Free,
}

/// 🧱️ An object a door, window or other hosted element can sit in, in its centre-line form.
#[derive(Clone, Debug)]
pub struct Host {
    pub id: String,
    pub typology: String,
    pub start: Point,
    pub end: Point,
    pub thickness: f64,
    pub height: f64,
    /// 🕳️ The openings the host element records.
    pub openings: Vec<Opening>,
}

/// 📏️ Plan distance from `point` to the rectangle of a host: its axis widened by half its thickness.
fn footprint_gap(point: Point, host: &Host) -> f64 {
    let length = (host.end[0] - host.start[0]).hypot(host.end[1] - host.start[1]);
    let (cos, sin) = ((host.end[0] - host.start[0]) / length, (host.end[1] - host.start[1]) / length);
    let (x, y) = (point[0] - host.start[0], point[1] - host.start[1]);
    let along = x * cos + y * sin;
    let across = (y * cos - x * sin).abs() - host.thickness / 2.0;
    f64::max(0.0, f64::max(-along, along - length)).hypot(across.max(0.0))
}

/// 🪜️ Ranks hosts by their base: `Below` takes the highest at or under it, else the lowest over it; `Above` only those at or over it, lowest first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HostLevel {
    Below(f64),
    Above(f64),
}

/// 🔎️ A spatial hash over the snap features and hosts of one scene revision.
#[derive(Debug, Default)]
pub struct SceneIndex {
    half_width: f64,
    ids: Vec<String>,
    kinds: Vec<OperandKind>,
    features: Vec<Feature>,
    edges: Vec<Edge>,
    arcs: Vec<Arc3>,
    hosts: Vec<Host>,
    curves: Vec<Wire>,
    curve_of: HashMap<String, usize>,
    outlines: HashMap<String, Vec<(Point, Point)>>,
    cells: HashMap<(i64, i64), Vec<Item>>,
    coarse: HashMap<(i64, i64), Vec<Item>>,
    wide: Vec<Item>,
    grid: Option<f64>,
    probes: AtomicUsize,
    measures: Mutex<HashMap<String, Vec<(&'static str, f64)>>>,
    computed: AtomicUsize,
    blends: Mutex<VecDeque<(String, Arc<Result<EdgeBlend, RefusedBlend>>)>>,
    revision: u64,
}

fn cell_of(value: f64) -> i64 {
    (value / CELL).floor().clamp(-1.0e9, 1.0e9) as i64
}

fn closest(point: Point, from: Point, to: Point) -> (Point, f64) {
    let direction: Point = std::array::from_fn(|axis| to[axis] - from[axis]);
    let squared: f64 = direction.iter().map(|side| side * side).sum();
    let t = if squared <= EPSILON * EPSILON { 0.0 } else { ((0..3).map(|axis| (point[axis] - from[axis]) * direction[axis]).sum::<f64>() / squared).clamp(0.0, 1.0) };
    (std::array::from_fn(|axis| from[axis] + direction[axis] * t), t)
}

fn snap_record(point: Point, kind: SnapKind, id: Option<String>) -> DslValue {
    DslValue::object([("point".to_string(), vec3_json(point)), ("kind".to_string(), DslValue::String(kind.as_str().into())), ("id".to_string(), id.map_or(DslValue::Null, DslValue::String))])
}

/// 🕊️ The answer of a snap that is turned off: the point itself.
pub(super) fn unsnapped(point: Point) -> DslValue {
    snap_record(point, SnapKind::None, None)
}

impl SceneIndex {
    pub fn build(scene: &CommitScene) -> Self {
        let mut index = Self { grid: Some(GRID_STEP), ..Self::default() };
        let geometry = scene.geometry.as_ref().map(GeometryPoints::new);
        let mut wires = Vec::new();
        for object in scene.objects.iter().filter(|object| object.visible) {
            let owner = u32::try_from(index.ids.len()).unwrap_or(u32::MAX);
            index.ids.push(object.id.clone());
            index.kinds.push(operand_kind(object));
            if operand_kind(object) == OperandKind::Curve {
                let run = scene.curve_pieces(object);
                for edge in run.iter().map(super::wires::exact_edge) {
                    index.feature(SnapKind::Endpoint, edge.start, owner);
                    index.feature(SnapKind::Endpoint, edge.end, owner);
                    index.feature(SnapKind::Midpoint, edge.mid, owner);
                    if let Some(center) = edge.center {
                        index.feature(SnapKind::Center, center, owner);
                    }
                    let arc = edge.center.zip(edge.turn).and_then(|(center, (normal, sweep))| Arc3::new(center, normal, edge.start, sweep));
                    let shape = match arc {
                        Some(arc) => index.arc(arc, owner),
                        None if edge.samples.len() > 2 => Shape::Free,
                        None => Shape::Straight,
                    };
                    for pair in edge.samples.windows(2) {
                        index.edge(pair[0], pair[1], owner, shape);
                    }
                }
                wires.extend(super::wires::wire_from(&object.id, &run));
                continue;
            }
            let Some((low, high)) = local_box(object, scene.geometry.as_ref(), geometry.as_ref()) else { continue };
            let scale = object.scale.unwrap_or([1.0; 3]);
            let orientation = object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]);
            let place = |x: f64, y: f64| add(object.origin, rotate(orientation, [x * scale[0], y * scale[1], low[2] * scale[2]]));
            let ring = [place(low[0], low[1]), place(high[0], low[1]), place(high[0], high[1]), place(low[0], high[1])];
            for (at, corner) in ring.iter().enumerate() {
                let next = ring[(at + 1) % ring.len()];
                index.feature(SnapKind::Endpoint, *corner, owner);
                index.feature(SnapKind::Midpoint, middle(*corner, next), owner);
                index.edge(*corner, next, owner, Shape::Straight);
            }
            index.feature(SnapKind::Center, middle(ring[0], ring[2]), owner);
            let (start, end, thickness) = host_axis(scene, object, low, high);
            index.feature(SnapKind::Endpoint, start, owner);
            index.feature(SnapKind::Endpoint, end, owner);
            index.edge(start, end, owner, Shape::Straight);
            if operand_kind(object) == OperandKind::Solid {
                index.host(Host { id: object.id.clone(), typology: object.typology.clone(), start, end, thickness, height: (high[2] - low[2]) * scale[2].abs(), openings: scene.openings.get(&object.id).cloned().unwrap_or_default() });
            }
        }
        for edge in &index.edges {
            index.outlines.entry(index.ids[edge.owner as usize].clone()).or_default().push((edge.from, edge.to));
        }
        index.with_curves(wires)
    }

    /// 🔢️ The scene revision this index was built for; 0 where none is known.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// ▦ The same index with the world grid `scene.snap` falls back to, or without one.
    pub fn with_grid(mut self, grid: Option<f64>) -> Self {
        self.grid = grid.filter(|step| *step > 0.0);
        self
    }

    /// 〰️ The same index with these whole curves for `scene.wires`.
    pub fn with_curves(mut self, curves: impl IntoIterator<Item = Wire>) -> Self {
        self.curves = curves.into_iter().filter(|wire| wire.points.len() >= 2).collect();
        self.curve_of = self.curves.iter().enumerate().flat_map(|(at, wire)| wire.ids.iter().map(move |id| (id.clone(), at))).collect();
        self
    }

    /// 〰️ The distinct connected wires of the selected curves as `{ id, edges, closed, length, start, end }`, in
    /// selection order, joining ends within 1e-6; a chain lists its edges in walking order from a free end, a branched
    /// one keeps selection order and has no ends. `null` unless `selection` is a list.
    pub fn wires(&self, selection: &DslValue) -> DslValue {
        let Some(targets) = selection.as_array() else { return DslValue::Null };
        let mut ids: Vec<String> = Vec::new();
        let mut picked: Vec<&Wire> = Vec::new();
        let mut seen: HashSet<usize> = HashSet::new();
        for id in targets.iter().filter_map(target_id) {
            if let Some(&at) = self.curve_of.get(&id) {
                if seen.insert(at) {
                    ids.push(id);
                    picked.push(&self.curves[at]);
                }
            }
        }
        let mut vertices: Vec<Point> = Vec::new();
        let mut joints: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
        let ends: Vec<[usize; 2]> = picked
            .iter()
            .map(|wire| {
                let points = &wire.points;
                [points[0], points[points.len() - 1]].map(|point| joint(&mut vertices, &mut joints, point))
            })
            .collect();
        let mut at_vertex: Vec<Vec<usize>> = vec![Vec::new(); vertices.len()];
        for (edge, pair) in ends.iter().enumerate() {
            pair.iter().for_each(|vertex| at_vertex[*vertex].push(edge));
        }
        let mut grouped = vec![false; ids.len()];
        let mut rows = Vec::new();
        for first in 0..ids.len() {
            if grouped[first] {
                continue;
            }
            grouped[first] = true;
            let mut group = vec![first];
            let mut next = 0;
            while next < group.len() {
                for vertex in ends[group[next]] {
                    for &edge in &at_vertex[vertex] {
                        if !grouped[edge] {
                            grouped[edge] = true;
                            group.push(edge);
                        }
                    }
                }
                next += 1;
            }
            group.sort_unstable();
            let degree = |vertex: usize| at_vertex[vertex].len();
            let closed = group.iter().all(|&edge| ends[edge].iter().all(|&vertex| degree(vertex) == 2));
            let simple = group.iter().all(|&edge| ends[edge].iter().all(|&vertex| degree(vertex) <= 2));
            let length: f64 = group.iter().map(|&edge| picked[edge].length).sum();
            let (mut edges, mut start, mut end) = (group.iter().map(|&edge| (edge, false)).collect::<Vec<_>>(), DslValue::Null, DslValue::Null);
            if simple {
                let mut at = group.iter().flat_map(|&edge| ends[edge]).find(|&vertex| degree(vertex) == 1).unwrap_or(ends[first][0]);
                start = vec3_json(vertices[at]);
                edges.clear();
                let mut walked: HashSet<usize> = HashSet::new();
                while let Some(&edge) = at_vertex[at].iter().find(|&&edge| !walked.contains(&edge)) {
                    walked.insert(edge);
                    edges.push((edge, ends[edge][0] != at));
                    at = if ends[edge][0] == at { ends[edge][1] } else { ends[edge][0] };
                }
                end = vec3_json(vertices[at]);
            }
            rows.push(DslValue::object([
                ("id".to_string(), DslValue::String(ids[first].clone())),
                ("edges".to_string(), DslValue::Array(edges.iter().flat_map(|&(edge, reversed)| {
                    let mut bars = picked[edge].ids.clone();
                    if reversed {
                        bars.reverse();
                    }
                    bars.into_iter().map(DslValue::String)
                }).collect())),
                ("closed".to_string(), DslValue::Bool(closed)),
                ("length".to_string(), DslValue::float(length)),
                ("start".to_string(), start),
                ("end".to_string(), end),
            ]));
        }
        DslValue::Array(rows)
    }

    /// 🎯️ Every indexed object with what it is to a pick, in scene order.
    pub fn operands(&self) -> impl Iterator<Item = (&str, OperandKind)> {
        self.ids.iter().map(String::as_str).zip(self.kinds.iter().copied())
    }

    /// ✨️ The line segments that trace the object `id`, for highlighting it.
    pub fn outline(&self, id: &str) -> &[(Point, Point)] {
        self.outlines.get(id).map_or(&[], Vec::as_slice)
    }

    /// 📐️ The measures of `id` in this scene revision, computed on first request only.
    pub fn measured(&self, id: &str, compute: impl FnOnce() -> Vec<(&'static str, f64)>) -> Vec<(&'static str, f64)> {
        if let Some(known) = self.measures.lock().ok().and_then(|measures| measures.get(id).cloned()) {
            return known;
        }
        let measured = compute();
        self.computed.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut measures) = self.measures.lock() {
            measures.insert(id.to_string(), measured.clone());
        }
        measured
    }

    /// 🎨️ The analysis of the edge picks `key` names, if this scene revision holds it.
    pub fn blend(&self, key: &str) -> Option<Arc<Result<EdgeBlend, RefusedBlend>>> {
        self.blends.lock().ok()?.iter().find(|(known, _)| known == key).map(|(_, blend)| Arc::clone(blend))
    }

    /// 🎨️ Analyses the edge picks `key` names, unless this scene revision already did.
    pub fn prepare_blend(&self, key: String, compute: impl FnOnce() -> Result<EdgeBlend, RefusedBlend>) {
        if self.blend(&key).is_some() {
            return;
        }
        let blend = Arc::new(compute());
        if let Ok(mut blends) = self.blends.lock() {
            if blends.len() >= BLEND_CAPACITY {
                blends.pop_front();
            }
            blends.push_back((key, blend));
        }
    }

    /// 🔢️ How many objects had their measures computed.
    pub fn computed(&self) -> usize {
        self.computed.load(Ordering::Relaxed)
    }

    /// 🔢️ How many candidates all queries so far examined; a pointer move must not grow this with the scene.
    pub fn probes(&self) -> usize {
        self.probes.load(Ordering::Relaxed)
    }

    fn insert(&mut self, item: Item, a: Point, b: Point) {
        let from = (cell_of(a[0].min(b[0])), cell_of(a[1].min(b[1])));
        let to = (cell_of(a[0].max(b[0])), cell_of(a[1].max(b[1])));
        let span = |from: (i64, i64), to: (i64, i64)| (to.0 - from.0 + 1).saturating_mul(to.1 - from.1 + 1);
        let coarse = |cell: (i64, i64)| (cell.0.div_euclid(COARSE), cell.1.div_euclid(COARSE));
        let (cells, from, to) = if span(from, to) <= MAXIMUM_CELLS {
            (&mut self.cells, from, to)
        } else if span(coarse(from), coarse(to)) <= MAXIMUM_CELLS {
            (&mut self.coarse, coarse(from), coarse(to))
        } else {
            self.wide.push(item);
            return;
        };
        for x in from.0..=to.0 {
            for y in from.1..=to.1 {
                cells.entry((x, y)).or_default().push(item);
            }
        }
    }

    fn feature(&mut self, kind: SnapKind, point: Point, owner: u32) {
        let item = Item::Point(u32::try_from(self.features.len()).unwrap_or(u32::MAX));
        self.features.push(Feature { kind, point, owner });
        self.insert(item, point, point);
    }

    /// 🌙️ Records an arc, whose chords locate it, and its quadrant points.
    fn arc(&mut self, arc: Arc3, owner: u32) -> Shape {
        let at = u32::try_from(self.arcs.len()).unwrap_or(u32::MAX);
        for point in arc.quadrants().collect::<Vec<_>>() {
            self.feature(SnapKind::Quadrant, point, owner);
        }
        self.arcs.push(arc);
        Shape::Arc(at)
    }

    fn edge(&mut self, from: Point, to: Point, owner: u32, shape: Shape) {
        if distance(from, to) <= EPSILON {
            return;
        }
        let item = Item::Edge(u32::try_from(self.edges.len()).unwrap_or(u32::MAX));
        self.edges.push(Edge { from, to, owner, shape });
        self.insert(item, from, to);
    }

    fn host(&mut self, host: Host) {
        if (host.end[0] - host.start[0]).hypot(host.end[1] - host.start[1]) <= EPSILON {
            return;
        }
        let item = Item::Host(u32::try_from(self.hosts.len()).unwrap_or(u32::MAX));
        let (start, end) = (host.start, host.end);
        self.half_width = self.half_width.max(host.thickness / 2.0);
        self.hosts.push(host);
        self.insert(item, start, end);
    }

    fn near(&self, point: Point, radius: f64, mut visit: impl FnMut(Item)) {
        let from = (cell_of(point[0] - radius), cell_of(point[1] - radius));
        let to = (cell_of(point[0] + radius), cell_of(point[1] + radius));
        let mut examined = 0;
        let mut walk = |items: &[Item]| {
            examined += items.len();
            items.iter().for_each(|item| visit(*item));
        };
        walk(&self.wide);
        let coarse = |cell: (i64, i64)| (cell.0.div_euclid(COARSE), cell.1.div_euclid(COARSE));
        for (cells, from, to) in [(&self.cells, from, to), (&self.coarse, coarse(from), coarse(to))] {
            if (to.0 - from.0 + 1).saturating_mul(to.1 - from.1 + 1) > MAXIMUM_QUERY_CELLS {
                cells.values().for_each(|items| walk(items));
            } else {
                for x in from.0..=to.0 {
                    for y in from.1..=to.1 {
                        if let Some(items) = cells.get(&(x, y)) {
                            walk(items);
                        }
                    }
                }
            }
        }
        self.probes.fetch_add(examined, Ordering::Relaxed);
    }

    /// 🧲️ [`Self::snap_from`] with every kind on and no point to drop a perpendicular or a tangent from.
    pub fn snap(&self, point: Point, tolerance: f64) -> DslValue {
        self.snap_from(point, tolerance, None, SnapOff::default())
    }

    /// 🧲️ `{ point, kind, id }`: within `tolerance` the first kind in [`SnapKind`] order that `off` leaves on, then
    /// nearest, then scene order; else the grid point, else `point` itself. `from` is where the segment being drawn
    /// starts, for perpendicular and tangent.
    pub fn snap_from(&self, point: Point, tolerance: f64, from: Option<Point>, off: SnapOff) -> DslValue {
        let mut best: Option<((SnapKind, i64, u32), Point)> = None;
        let mut offer = |kind: SnapKind, candidate: Point, owner: u32| {
            let away = distance(point, candidate);
            if !off.allows(kind) || away > tolerance + EPSILON {
                return;
            }
            let key = (kind, (away / EPSILON).round() as i64, owner);
            if best.as_ref().is_none_or(|(known, _)| key < *known) {
                best = Some((key, candidate));
            }
        };
        let mut straight: Vec<(f64, u32)> = Vec::new();
        let mut chords: Vec<(u32, u32)> = Vec::new();
        self.near(point, tolerance, |item| match item {
            Item::Point(at) => {
                let feature = &self.features[at as usize];
                offer(feature.kind, feature.point, feature.owner);
            }
            Item::Edge(at) => {
                let edge = &self.edges[at as usize];
                if let Shape::Arc(arc) = edge.shape {
                    chords.push((arc, edge.owner));
                    return;
                }
                let on = closest(point, edge.from, edge.to).0;
                offer(if edge.shape == Shape::Free { SnapKind::Nearest } else { SnapKind::Edge }, on, edge.owner);
                if edge.shape == Shape::Straight {
                    let away = distance(point, on);
                    if away <= tolerance + EPSILON {
                        straight.push((away, at));
                    }
                }
            }
            Item::Host(_) => {}
        });
        straight.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        straight.dedup_by_key(|(_, at)| *at);
        straight.truncate(MAXIMUM_CROSSED);
        chords.sort_unstable();
        chords.dedup();
        let mut arcs: Vec<(f64, &Arc3, u32)> = chords.into_iter().map(|(at, owner)| (&self.arcs[at as usize], owner)).map(|(arc, owner)| (distance(point, arc.closest(point)), arc, owner)).filter(|(away, ..)| *away <= tolerance + EPSILON).collect();
        arcs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.2.cmp(&b.2)));
        arcs.truncate(MAXIMUM_CROSSED);
        for (_, arc, owner) in &arcs {
            offer(SnapKind::Nearest, arc.closest(point), *owner);
            if let Some(from) = from {
                arc.feet(from).for_each(|foot| offer(SnapKind::Perpendicular, foot, *owner));
                arc.touches(from).for_each(|touch| offer(SnapKind::Tangent, touch, *owner));
            }
        }
        if let Some(from) = from {
            for &(_, at) in &straight {
                let edge = &self.edges[at as usize];
                let (foot, parameter) = closest(from, edge.from, edge.to);
                if parameter > 0.0 && parameter < 1.0 && distance(from, foot) > REACH {
                    offer(SnapKind::Perpendicular, foot, edge.owner);
                }
            }
        }
        if off.allows(SnapKind::Intersection) {
            let segment = |at: u32| (self.edges[at as usize].from, self.edges[at as usize].to);
            for (index, &(_, at)) in straight.iter().enumerate() {
                let owner = self.edges[at as usize].owner;
                for &(_, other) in &straight[index + 1..] {
                    if let Some(cut) = crossing(segment(at), segment(other)) {
                        offer(SnapKind::Intersection, cut, owner.min(self.edges[other as usize].owner));
                    }
                }
                for (_, arc, arc_owner) in &arcs {
                    let (start, end) = segment(at);
                    arc.cuts_segment(start, end).into_iter().for_each(|cut| offer(SnapKind::Intersection, cut, owner.min(*arc_owner)));
                }
            }
            for (index, (_, arc, owner)) in arcs.iter().enumerate() {
                for (_, other, other_owner) in &arcs[index + 1..] {
                    arc.cuts_arc(other).into_iter().for_each(|cut| offer(SnapKind::Intersection, cut, *owner.min(other_owner)));
                }
            }
        }
        let (kind, snapped, id) = match best {
            Some(((kind, _, owner), snapped)) => (kind, snapped, self.ids.get(owner as usize).cloned()),
            None => self
                .grid
                .filter(|_| off.allows(SnapKind::Grid))
                .map(|own| if off.1 == 0 { own } else { f64::from(off.1) / 1000.0 })
                .map(|step| [(point[0] / step).round() * step, (point[1] / step).round() * step, point[2]])
                .filter(|grid| distance(point, *grid) <= tolerance + EPSILON)
                .map_or((SnapKind::None, point, None), |grid| (SnapKind::Grid, grid, None)),
        };
        snap_record(snapped, kind, id)
    }

    /// 🧱️ The nearest host of `typologies` whose axis is within `tolerance` of `point` in plan, or `null`.
    pub fn host_at(&self, point: Point, typologies: &[String], tolerance: f64) -> DslValue {
        self.host_ranked(point, typologies, tolerance, false, None)
    }

    /// 🪜️ [`Self::host_at`] measuring to the plan rectangle of a host with `footprint` and ranking by `level`.
    pub fn host_ranked(&self, point: Point, typologies: &[String], tolerance: f64, footprint: bool, level: Option<HostLevel>) -> DslValue {
        let mut best: Option<((bool, i64, i64, u32), Point, f64)> = None;
        let quantum = |value: f64| (value / EPSILON).round() as i64;
        let visit = |item: Item| {
            let Item::Host(at) = item else { return };
            let host = &self.hosts[at as usize];
            if !typologies.iter().any(|typology| *typology == host.typology) {
                return;
            }
            let (on_axis, parameter) = closest([point[0], point[1], host.start[2]], host.start, host.end);
            let away = if footprint { footprint_gap(point, host) } else { (point[0] - on_axis[0]).hypot(point[1] - on_axis[1]) };
            if away > tolerance + EPSILON {
                return;
            }
            let base = host.start[2];
            let (over, rank) = match level {
                None => (false, 0),
                Some(HostLevel::Above(height)) if base < height - EPSILON => return,
                Some(HostLevel::Above(_)) => (false, quantum(base)),
                Some(HostLevel::Below(height)) if base > height + EPSILON => (true, quantum(base)),
                Some(HostLevel::Below(_)) => (false, quantum(-base)),
            };
            let key = (over, rank, quantum(away), at);
            if best.as_ref().is_none_or(|(known, ..)| key < *known) {
                best = Some((key, on_axis, parameter));
            }
        };
        self.near(point, if footprint { tolerance + self.half_width } else { tolerance }, visit);
        let Some(((.., at), on_axis, parameter)) = best else { return DslValue::Null };
        let host = &self.hosts[at as usize];
        let length = (host.end[0] - host.start[0]).hypot(host.end[1] - host.start[1]);
        DslValue::object([
            ("id".to_string(), DslValue::String(host.id.clone())),
            ("typology".to_string(), DslValue::String(host.typology.clone())),
            ("start".to_string(), vec3_json(host.start)),
            ("end".to_string(), vec3_json(host.end)),
            ("thickness".to_string(), DslValue::float(host.thickness)),
            ("height".to_string(), DslValue::float(host.height)),
            ("base".to_string(), DslValue::float(host.start[2])),
            ("parameter".to_string(), DslValue::float(parameter)),
            ("point".to_string(), vec3_json(on_axis)),
            ("yaw".to_string(), DslValue::float((host.end[1] - host.start[1]).atan2(host.end[0] - host.start[0]))),
            ("openings".to_string(), DslValue::Array(host.openings.iter().map(|opening| opening.scaled(length, host.height)).collect())),
        ])
    }
}

/// 🔩️ The vertex `point` joins, adding one when none is within 1e-6.
fn joint(vertices: &mut Vec<Point>, joints: &mut HashMap<(i64, i64, i64), Vec<usize>>, point: Point) -> usize {
    const REACH: f64 = 1e-6;
    let cell = point.map(|side| (side / REACH).floor() as i64);
    for offset in 0..27 {
        let key = (cell[0].saturating_add(offset % 3 - 1), cell[1].saturating_add(offset / 3 % 3 - 1), cell[2].saturating_add(offset / 9 - 1));
        if let Some(&found) = joints.get(&key).and_then(|known| known.iter().find(|&&vertex| distance(vertices[vertex], point) <= REACH)) {
            return found;
        }
    }
    vertices.push(point);
    joints.entry((cell[0], cell[1], cell[2])).or_default().push(vertices.len() - 1);
    vertices.len() - 1
}

fn middle(a: Point, b: Point) -> Point {
    std::array::from_fn(|axis| (a[axis] + b[axis]) * 0.5)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

/// 🗃️ The index of the scene revision `key` names, built by `scene` on the first request only.
pub fn scene_index<S: std::borrow::Borrow<CommitScene>>(key: u64, scene: impl FnOnce() -> S) -> Arc<SceneIndex> {
    static CACHE: OnceLock<Mutex<VecDeque<(u64, Arc<SceneIndex>)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    let known = cache.lock().ok().and_then(|entries| entries.iter().find(|(known, _)| *known == key).map(|(_, index)| Arc::clone(index)));
    known.unwrap_or_else(|| {
        let index = Arc::new(SceneIndex { revision: key, ..SceneIndex::build(scene().borrow()) });
        if let Ok(mut entries) = cache.lock() {
            if entries.len() >= CACHE_CAPACITY {
                entries.pop_front();
            }
            entries.push_back((key, Arc::clone(&index)));
        }
        index
    })
}

/// 🧷️ The index a session reads, held beside its persisted state: never serialised, never part of its identity.
#[derive(Clone, Debug, Default)]
pub struct AttachedScene(pub Option<Arc<SceneIndex>>, pub SnapOff);

impl PartialEq for AttachedScene {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}
