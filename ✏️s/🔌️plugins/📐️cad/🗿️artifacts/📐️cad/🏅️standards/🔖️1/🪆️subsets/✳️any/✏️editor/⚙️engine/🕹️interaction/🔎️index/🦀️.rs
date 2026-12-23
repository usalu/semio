//! 🔎️ The scene index `scene.snap` and `scene.host` read: built once from a [`CommitScene`] per scene revision and
//! reused by every pointer move, so a move examines only the grid cells around the pointer.
//! @see [`super::attach_scene`]

use super::hosts::{host_axis, local_box, GeometryPoints};
pub use super::hosts::host_span;
use super::scene::{add, operand_kind, rotate, CommitScene, OperandKind, Opening, Point, Wire};
use super::{distance, target_id, vec3_json};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::CadObject;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// 📏️ The snap and host tolerance an effect without `tolerance` uses, metres.
pub const DEFAULT_TOLERANCE: f64 = 0.25;
/// ▦ The spacing of the world grid `scene.snap` falls back to in the app, metres.
pub const GRID_STEP: f64 = 1.0;

const CELL: f64 = 1.0;
const MAXIMUM_CELLS: i64 = 64;
const MAXIMUM_QUERY_CELLS: i64 = 400;
const CACHE_CAPACITY: usize = 8;
const EPSILON: f64 = 1e-9;

/// 🧲️ What a snap landed on, in priority order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SnapKind {
    Endpoint,
    Midpoint,
    Center,
    Edge,
    Grid,
    None,
}

impl SnapKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Endpoint => "endpoint",
            Self::Midpoint => "midpoint",
            Self::Center => "center",
            Self::Edge => "edge",
            Self::Grid => "grid",
            Self::None => "none",
        }
    }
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
    features: Vec<Feature>,
    edges: Vec<Edge>,
    hosts: Vec<Host>,
    curves: Vec<Wire>,
    curve_of: HashMap<String, usize>,
    outlines: HashMap<String, Vec<(Point, Point)>>,
    cells: HashMap<(i64, i64), Vec<Item>>,
    wide: Vec<Item>,
    grid: Option<f64>,
    probes: AtomicUsize,
    measures: Mutex<HashMap<String, Vec<(&'static str, f64)>>>,
    computed: AtomicUsize,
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

impl SceneIndex {
    pub fn build(scene: &CommitScene) -> Self {
        let mut index = Self { grid: Some(GRID_STEP), ..Self::default() };
        let geometry = scene.geometry.as_ref().map(GeometryPoints::new);
        let mut wires = Vec::new();
        for object in scene.objects.iter().filter(|object| object.visible) {
            let owner = u32::try_from(index.ids.len()).unwrap_or(u32::MAX);
            index.ids.push(object.id.clone());
            if operand_kind(object) == OperandKind::Curve {
                let run = scene.curve_pieces(object);
                for edge in run.iter().map(super::wires::exact_edge) {
                    index.feature(SnapKind::Endpoint, edge.start, owner);
                    index.feature(SnapKind::Endpoint, edge.end, owner);
                    index.feature(SnapKind::Midpoint, edge.mid, owner);
                    if let Some(center) = edge.center {
                        index.feature(SnapKind::Center, center, owner);
                    }
                    for pair in edge.samples.windows(2) {
                        index.edge(pair[0], pair[1], owner);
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
                index.edge(*corner, next, owner);
            }
            index.feature(SnapKind::Center, middle(ring[0], ring[2]), owner);
            let (start, end, thickness) = host_axis(scene, object, low, high);
            index.feature(SnapKind::Endpoint, start, owner);
            index.feature(SnapKind::Endpoint, end, owner);
            index.edge(start, end, owner);
            if operand_kind(object) == OperandKind::Solid {
                index.host(Host { id: object.id.clone(), typology: object.typology.clone(), start, end, thickness, height: (high[2] - low[2]) * scale[2].abs(), openings: scene.openings.get(&object.id).cloned().unwrap_or_default() });
            }
        }
        for edge in &index.edges {
            index.outlines.entry(index.ids[edge.owner as usize].clone()).or_default().push((edge.from, edge.to));
        }
        index.with_curves(wires)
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
        if (to.0 - from.0 + 1).saturating_mul(to.1 - from.1 + 1) > MAXIMUM_CELLS {
            self.wide.push(item);
            return;
        }
        for x in from.0..=to.0 {
            for y in from.1..=to.1 {
                self.cells.entry((x, y)).or_default().push(item);
            }
        }
    }

    fn feature(&mut self, kind: SnapKind, point: Point, owner: u32) {
        let item = Item::Point(u32::try_from(self.features.len()).unwrap_or(u32::MAX));
        self.features.push(Feature { kind, point, owner });
        self.insert(item, point, point);
    }

    fn edge(&mut self, from: Point, to: Point, owner: u32) {
        if distance(from, to) <= EPSILON {
            return;
        }
        let item = Item::Edge(u32::try_from(self.edges.len()).unwrap_or(u32::MAX));
        self.edges.push(Edge { from, to, owner });
        self.insert(item, from, to);
    }

    fn host(&mut self, host: Host) {
        if distance(host.start, host.end) <= EPSILON {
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
        if (to.0 - from.0 + 1).saturating_mul(to.1 - from.1 + 1) > MAXIMUM_QUERY_CELLS {
            self.cells.values().for_each(|items| walk(items));
        } else {
            for x in from.0..=to.0 {
                for y in from.1..=to.1 {
                    if let Some(items) = self.cells.get(&(x, y)) {
                        walk(items);
                    }
                }
            }
        }
        self.probes.fetch_add(examined, Ordering::Relaxed);
    }

    /// 🧲️ `{ point, kind, id }`: endpoint before midpoint before centre before edge within `tolerance`, then nearest,
    /// then scene order; else the grid point, else `point` itself.
    pub fn snap(&self, point: Point, tolerance: f64) -> DslValue {
        let mut best: Option<((SnapKind, i64, u32), Point)> = None;
        let mut offer = |kind: SnapKind, candidate: Point, owner: u32| {
            let away = distance(point, candidate);
            if away > tolerance + EPSILON {
                return;
            }
            let key = (kind, (away / EPSILON).round() as i64, owner);
            if best.as_ref().is_none_or(|(known, _)| key < *known) {
                best = Some((key, candidate));
            }
        };
        self.near(point, tolerance, |item| match item {
            Item::Point(at) => {
                let feature = &self.features[at as usize];
                offer(feature.kind, feature.point, feature.owner);
            }
            Item::Edge(at) => {
                let edge = &self.edges[at as usize];
                offer(SnapKind::Edge, closest(point, edge.from, edge.to).0, edge.owner);
            }
            Item::Host(_) => {}
        });
        let (kind, snapped, id) = match best {
            Some(((kind, _, owner), snapped)) => (kind, snapped, self.ids.get(owner as usize).cloned()),
            None => self
                .grid
                .map(|step| [(point[0] / step).round() * step, (point[1] / step).round() * step, point[2]])
                .filter(|grid| distance(point, *grid) <= tolerance + EPSILON)
                .map_or((SnapKind::None, point, None), |grid| (SnapKind::Grid, grid, None)),
        };
        DslValue::object([("point".to_string(), vec3_json(snapped)), ("kind".to_string(), DslValue::String(kind.as_str().into())), ("id".to_string(), id.map_or(DslValue::Null, DslValue::String))])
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

/// 🗃️ The index of the scene revision `key` names, built by `scene` on the first request only.
pub fn scene_index(key: u64, scene: impl FnOnce() -> CommitScene) -> Arc<SceneIndex> {
    static CACHE: OnceLock<Mutex<VecDeque<(u64, Arc<SceneIndex>)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    let known = cache.lock().ok().and_then(|entries| entries.iter().find(|(known, _)| *known == key).map(|(_, index)| Arc::clone(index)));
    known.unwrap_or_else(|| {
        let index = Arc::new(SceneIndex::build(&scene()));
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
pub struct AttachedScene(pub Option<Arc<SceneIndex>>);

impl PartialEq for AttachedScene {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}
