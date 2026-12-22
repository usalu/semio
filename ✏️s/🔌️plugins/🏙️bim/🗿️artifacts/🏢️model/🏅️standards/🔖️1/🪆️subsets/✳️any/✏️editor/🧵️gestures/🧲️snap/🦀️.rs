//! 🧲️ Snapping of the authoring tools: the model point a pointer means, drawn from the wall endpoints and axis midpoints, the column positions, the beam, slab and roof corners, the
//! grid lines with their intersections and the orthogonal directions from the last point of a chain. Candidates compete by kind (a corner beats a midpoint beats a grid line ...)
//! inside a pixel tolerance expressed in metres; nothing within reach leaves the pointer free.
//!
//! The candidates of a storey are not rebuilt per pointer move: a [`SnapIndex`] holds every endpoint, midpoint, corner and intersection once, in a uniform grid of the framework (`SpatialGrid`), together with the
//! segments whose nearest point is a candidate too. A [`SnapCache`] keeps the index per storey until the model changes and a move queries only the cells around the pointer. Winners are chosen by
//! `(kind, distance, generation order)`, which is exactly the choice of the brute-force enumeration that the tests keep as their oracle.
//!
//! Beyond the axes the index holds the wall faces, the edges of the openings, the lines that extend a straight element past its ends and the walls of the storey below; the foot of the
//! perpendicular from the anchor of a chain is found on the segments near the pointer. Every kind but the free pointer can be switched off.

use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan;
use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{angle, axis_ends, dist, from_point2, polar, pt, P};
use semio_s_artifact_bim_model_formula::standards::v1::subsets::any::schema::authored::plan::segment_of;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::offsets_of;
use semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::placement::width_of;
use semio_framework_geometry::bulge::{intersect, BulgeSeg, Extent, SegHit};
use semio_framework_geometry::spatial_grid::{QueryCost, SpatialGrid};
use semio_framework_geometry::Rect;
use std::hash::{Hash, Hasher};
use std::f64::consts::FRAC_PI_4;
use value_derive::{FromValue, ToValue};

/// 🧲️ What a snapped point sits on, ranked from the strongest to the weakest.
#[derive(semio_framework_value::RetireOwned, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, ToValue, FromValue, semio_framework_value::RetainedClone)]
pub enum SnapKind {
    Endpoint,
    Intersection,
    Midpoint,
    Opening,
    Perpendicular,
    Grid,
    Edge,
    Face,
    Underlay,
    Extension,
    Orthogonal,
    Free,
}

impl SnapKind {
    /// 🎚️ Every kind an author can switch off.
    pub const SWITCHABLE: [SnapKind; 11] = [SnapKind::Endpoint, SnapKind::Intersection, SnapKind::Midpoint, SnapKind::Opening, SnapKind::Perpendicular, SnapKind::Grid, SnapKind::Edge, SnapKind::Face, SnapKind::Underlay, SnapKind::Extension, SnapKind::Orthogonal];

    /// 🎚️ The bit of this kind in the mask of switched off kinds.
    pub const fn bit(self) -> u16 {
        1 << self as u16
    }

    /// 🔤️ The lowercase name of the kind, as the marks and the toggle command carry it.
    pub fn key(self) -> String {
        format!("{self:?}").to_lowercase()
    }

    pub fn of_key(key: &str) -> Option<Self> {
        Self::SWITCHABLE.into_iter().find(|kind| kind.key() == key)
    }
}

/// 🧲️ The point a pointer snapped to, its kind and the element it came from (empty when free).
#[derive(Clone, Debug, PartialEq)]
pub struct SnapHit {
    pub point: P,
    pub kind: SnapKind,
    pub source: String,
}

/// 🧲️ What a snap may use: the storey whose elements count, the reach in metres, the last point of a chain (the origin of orthogonal directions), whether the direction is locked
/// to the nearest orthogonal one, the elements that must not snap to themselves and extra candidate corners.
#[derive(Clone, Debug, Default)]
pub struct SnapRequest<'a> {
    pub storey: Option<&'a str>,
    pub tolerance: f64,
    pub anchor: Option<P>,
    pub lock_orthogonal: bool,
    pub exclude: &'a [String],
    pub extra: &'a [P],
    pub off: u16,
}


const NONE: u32 = u32::MAX;
const LAST_OF_ELEMENT: u32 = u32::MAX;
const REACH_SLACK: f64 = 1e-5;
const SLOTS: usize = 4;
/// 📏️ How far past its ends the line of a straight element still snaps, in metres.
pub const EXTENSION: f64 = 5.0;
/// 📏️ How far from its ends a segment's parameter counts as inside it.
const INSIDE: f64 = 1e-6;

/// 🧮️ The place of a candidate in the generation order (extras, the elements, the grid lines, the intersections), which breaks ties between equally near candidates of one kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Seq(u8, u32, u32, u32);

#[derive(Clone, Copy, Debug)]
enum Source {
    Name(u32),
    Pair(u32, u32),
}

#[derive(Clone, Copy, Debug)]
struct Anchor {
    point: P,
    kind: SnapKind,
    seq: Seq,
    source: Source,
    owners: [u32; 2],
}

#[derive(Clone, Copy, Debug)]
struct Edge {
    segment: BulgeSeg,
    name: u32,
    kind: SnapKind,
    seq: Seq,
    owner: u32,
}

struct Row {
    id: Box<str>,
    corners: Vec<P>,
    segment: Option<BulgeSeg>,
    faces: Vec<BulgeSeg>,
    openings: Vec<P>,
    below: bool,
}

struct Carrier {
    segment: BulgeSeg,
    unbounded: bool,
    name: u32,
    owner: u32,
}

fn rows_of(snapshot: &ModelSnapshot, storey: &str) -> Vec<Row> {
    let mut rows = Vec::new();
    for (id, wall) in snapshot.walls.iter().filter(|(_, wall)| wall.storey == storey) {
        let (start, end) = axis_ends(&wall.axis);
        let axis = segment_of(&wall.axis);
        let offsets = offsets_of(snapshot, wall);
        let faces: Vec<BulgeSeg> = [offsets.left, -offsets.right].into_iter().filter_map(|distance| axis.offset(distance)).collect();
        let length = axis.length();
        let mut openings = Vec::new();
        for (_, opening) in snapshot.openings.iter().filter(|(_, opening)| opening.host == *id) {
            let Some(width) = width_of(snapshot, opening) else { continue };
            for edge in [opening.offset - width / 2.0, opening.offset + width / 2.0] {
                let on_axis = axis.point_at_length(edge.clamp(0.0, length));
                openings.push([on_axis.x, on_axis.y]);
                let tangent = axis.tangent_at_length(edge.clamp(0.0, length));
                openings.extend([offsets.left, -offsets.right].map(|distance| [on_axis.x - tangent.y * distance, on_axis.y + tangent.x * distance]));
            }
        }
        rows.push(Row { id: id.as_str().into(), corners: vec![start, end], segment: Some(axis), faces, openings, below: false });
    }
    let mut push = |id: &String, corners: Vec<P>, segment: Option<BulgeSeg>| rows.push(Row { id: id.as_str().into(), corners, segment, faces: Vec::new(), openings: Vec::new(), below: false });
    for (id, wall) in snapshot.curtain_walls.iter().filter(|(_, wall)| wall.storey == storey) {
        let (start, end) = axis_ends(&wall.axis);
        push(id, vec![start, end], Some(segment_of(&wall.axis)));
    }
    for (id, column) in snapshot.columns.iter().filter(|(_, column)| column.storey == storey) {
        push(id, vec![from_point2(column.position)], None);
    }
    for (id, beam) in snapshot.beams.iter().filter(|(_, beam)| beam.storey == storey) {
        let (start, end) = axis_ends(&beam.axis);
        push(id, vec![start, end], Some(segment_of(&beam.axis)));
    }
    for (id, slab) in snapshot.slabs.iter().filter(|(_, slab)| slab.storey == storey) {
        push(id, slab.boundary.iter().map(|vertex| from_point2(vertex.point)).collect(), None);
    }
    for (id, roof) in snapshot.roofs.iter().filter(|(_, roof)| roof.storey == storey) {
        push(id, roof.footprint.iter().map(|vertex| from_point2(vertex.point)).collect(), None);
    }
    for (id, stair) in snapshot.stairs.iter().filter(|(_, stair)| stair.storey == storey) {
        push(id, vec![from_point2(stair.start)], None);
    }
    if let Some(below) = below_of(snapshot, storey) {
        for (id, wall) in snapshot.walls.iter().filter(|(_, wall)| wall.storey == below) {
            let (start, end) = axis_ends(&wall.axis);
            rows.push(Row { id: id.as_str().into(), corners: vec![start, end], segment: Some(segment_of(&wall.axis)), faces: Vec::new(), openings: Vec::new(), below: true });
        }
        for (id, column) in snapshot.columns.iter().filter(|(_, column)| column.storey == below) {
            rows.push(Row { id: id.as_str().into(), corners: vec![from_point2(column.position)], segment: None, faces: Vec::new(), openings: Vec::new(), below: true });
        }
    }
    rows
}

/// 🪜️ The storey directly under `storey` in its building.
fn below_of<'a>(snapshot: &'a ModelSnapshot, storey: &str) -> Option<&'a str> {
    let own = snapshot.storeys.get(storey)?;
    snapshot.storeys.iter().filter(|(_, row)| row.building == own.building && row.level < own.level).max_by_key(|(_, row)| row.level).map(|(id, _)| id.as_str())
}

fn grids_of(snapshot: &ModelSnapshot, storey: &str) -> Vec<(Box<str>, BulgeSeg)> {
    let Some(building) = snapshot.storeys.get(storey).map(|row| row.building.as_str()) else { return Vec::new() };
    snapshot.grids.iter().filter(|(_, grid)| grid.building == building).map(|(id, grid)| (id.as_str().into(), BulgeSeg::line(pt(from_point2(grid.start)), pt(from_point2(grid.end))))).collect()
}

fn fingerprint(rows: &[Row], grids: &[(Box<str>, BulgeSeg)]) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    let mut put = |point: P| (point[0].to_bits(), point[1].to_bits()).hash(&mut hasher);
    let mut ids = Vec::with_capacity(rows.len() + grids.len());
    for row in rows {
        ids.push(&*row.id);
        row.corners.iter().for_each(|corner| put(*corner));
        row.openings.iter().for_each(|point| put(*point));
        put([row.below as u8 as f64, row.faces.len() as f64]);
        row.faces.iter().for_each(|face| put([face.start.x, face.start.y]));
        if let Some(segment) = row.segment {
            put([segment.bulge, 0.0]);
        }
    }
    for (id, segment) in grids {
        ids.push(&**id);
        put([segment.start.x, segment.start.y]);
        put([segment.end.x, segment.end.y]);
    }
    ids.hash(&mut hasher);
    hasher.finish()
}

fn rect_of(segment: &BulgeSeg) -> Rect {
    segment.bounds()
}

/// 🗂️ The snap candidates of one storey, built once per model: the points (endpoints, corners, midpoints and every intersection of two carriers) and the segments whose nearest point to the pointer is a candidate, each in a spatial grid.
pub struct SnapIndex {
    names: Vec<Box<str>>,
    elements: u32,
    points: Vec<Anchor>,
    point_grid: SpatialGrid,
    edges: Vec<Edge>,
    edge_grid: SpatialGrid,
    runs: Vec<Edge>,
    run_grid: SpatialGrid,
}

struct Best<'a> {
    anchor: Option<&'a Anchor>,
    edge: Option<(P, &'a Edge)>,
    point: P,
    kind: SnapKind,
    distance: f64,
    seq: Seq,
}

impl SnapIndex {
    /// 🏗️ Builds the index of `storey` of `snapshot`.
    pub fn of(snapshot: &ModelSnapshot, storey: &str) -> Self {
        Self::from_rows(&rows_of(snapshot, storey), &grids_of(snapshot, storey))
    }

    fn from_rows(rows: &[Row], grids: &[(Box<str>, BulgeSeg)]) -> Self {
        let mut names: Vec<Box<str>> = rows.iter().map(|row| row.id.clone()).chain(grids.iter().map(|(id, _)| id.clone())).collect();
        names.shrink_to_fit();
        let elements = rows.len() as u32;
        let mut points = Vec::new();
        let mut edges = Vec::new();
        let mut carriers: Vec<Carrier> = grids.iter().enumerate().map(|(index, (_, segment))| Carrier { segment: *segment, unbounded: true, name: elements + index as u32, owner: NONE }).collect();
        for (index, (_, segment)) in grids.iter().enumerate() {
            let name = elements + index as u32;
            let seq = |local: u32| Seq(2, index as u32, local, 0);
            for (local, end) in [segment.start, segment.end].into_iter().enumerate() {
                points.push(Anchor { point: [end.x, end.y], kind: SnapKind::Endpoint, seq: seq(local as u32), source: Source::Name(name), owners: [NONE, NONE] });
            }
            edges.push(Edge { segment: *segment, name, kind: SnapKind::Grid, seq: seq(2), owner: NONE });
        }
        let mut runs = Vec::new();
        for (index, row) in rows.iter().enumerate() {
            let owner = index as u32;
            let seq = |local: u32| Seq(1, owner, local, 0);
            let (corner_kind, edge_kind) = if row.below { (SnapKind::Underlay, SnapKind::Underlay) } else { (SnapKind::Endpoint, SnapKind::Edge) };
            for (local, corner) in row.corners.iter().enumerate() {
                points.push(Anchor { point: *corner, kind: corner_kind, seq: seq(local as u32), source: Source::Name(owner), owners: [owner, NONE] });
            }
            for (local, point) in row.openings.iter().enumerate() {
                points.push(Anchor { point: *point, kind: SnapKind::Opening, seq: Seq(1, owner, local as u32, 1), source: Source::Name(owner), owners: [owner, NONE] });
            }
            for (local, face) in row.faces.iter().enumerate() {
                for (end, point) in [face.start, face.end].into_iter().enumerate() {
                    points.push(Anchor { point: [point.x, point.y], kind: SnapKind::Face, seq: Seq(1, owner, local as u32, 2 + end as u32), source: Source::Name(owner), owners: [owner, NONE] });
                }
                edges.push(Edge { segment: *face, name: owner, kind: SnapKind::Face, seq: Seq(1, owner, local as u32, 4), owner });
            }
            if row.below {
                if let Some(segment) = row.segment {
                    edges.push(Edge { segment, name: owner, kind: edge_kind, seq: seq(LAST_OF_ELEMENT), owner });
                }
                continue;
            }
            if let Some(segment) = row.segment {
                if segment.is_line() {
                    runs.push(Edge { segment, name: owner, kind: SnapKind::Extension, seq: seq(LAST_OF_ELEMENT), owner });
                }
                let middle = segment.point_at(0.5);
                points.push(Anchor { point: [middle.x, middle.y], kind: SnapKind::Midpoint, seq: seq(LAST_OF_ELEMENT - 1), source: Source::Name(owner), owners: [owner, NONE] });
                edges.push(Edge { segment, name: owner, kind: edge_kind, seq: seq(LAST_OF_ELEMENT), owner });
                carriers.push(Carrier { segment, unbounded: false, name: owner, owner });
            }
        }
        Self::intersect_into(&carriers, &mut points);
        let point_grid = SpatialGrid::build(points.iter().map(|anchor| Rect::new(anchor.point[0], anchor.point[1], anchor.point[0], anchor.point[1])).collect(), None);
        let edge_grid = SpatialGrid::build(edges.iter().map(|edge| rect_of(&edge.segment)).collect(), None);
        let run_grid = SpatialGrid::build(runs.iter().map(|run| rect_of(&run.segment).inflate(EXTENSION, EXTENSION)).collect(), None);
        Self { names, elements, points, point_grid, edges, edge_grid, runs, run_grid }
    }

    fn intersect_into(carriers: &[Carrier], points: &mut Vec<Anchor>) {
        let reach = |carrier: &Carrier| rect_of(&carrier.segment).inflate(REACH_SLACK, REACH_SLACK);
        let first_bounded = carriers.iter().position(|carrier| !carrier.unbounded).unwrap_or(carriers.len());
        let bounded_grid = SpatialGrid::build(carriers[first_bounded..].iter().map(reach).collect(), None);
        let mut cross = |left_index: usize, right_index: usize, points: &mut Vec<Anchor>| {
            let (left, right) = (&carriers[left_index], &carriers[right_index]);
            let extent = if left.unbounded || right.unbounded { Extent::Unbounded } else { Extent::Bounded };
            let inside = |hit: &SegHit| (left.unbounded || (-1e-9..=1.0 + 1e-9).contains(&hit.ta)) && (right.unbounded || (-1e-9..=1.0 + 1e-9).contains(&hit.tb));
            for (order, hit) in intersect(&left.segment, &right.segment, extent).into_iter().filter(inside).enumerate() {
                points.push(Anchor { point: [hit.point.x, hit.point.y], kind: SnapKind::Intersection, seq: Seq(3, left_index as u32, right_index as u32, order as u32), source: Source::Pair(left.name, right.name), owners: [left.owner, right.owner] });
            }
        };
        for left_index in 0..carriers.len() {
            if carriers[left_index].unbounded {
                for right_index in left_index + 1..carriers.len() {
                    cross(left_index, right_index, points);
                }
                continue;
            }
            let mut partners = Vec::new();
            bounded_grid.query(reach(&carriers[left_index]), |item| partners.push(first_bounded + item as usize));
            partners.retain(|right_index| *right_index > left_index);
            partners.sort_unstable();
            for right_index in partners {
                cross(left_index, right_index, points);
            }
        }
    }

    /// 🔢️ The number of candidate points and segments the index holds.
    pub fn len(&self) -> usize {
        self.points.len() + self.edges.len() + self.runs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn excluded(&self, owners: &[u32], exclude: &[String]) -> bool {
        !exclude.is_empty() && owners.iter().any(|owner| *owner < self.elements && exclude.iter().any(|id| id.as_str() == &*self.names[*owner as usize]))
    }

    fn best<'a>(&'a self, reference: P, tolerance: f64, request: &SnapRequest<'_>) -> (Option<Best<'a>>, QueryCost) {
        let (exclude, off) = (request.exclude, request.off);
        let on = |kind: SnapKind| off & kind.bit() == 0;
        let window = Rect::new(reference[0] - tolerance, reference[1] - tolerance, reference[0] + tolerance, reference[1] + tolerance);
        let mut best: Option<Best<'a>> = None;
        let better = |best: &Option<Best<'_>>, kind: SnapKind, distance: f64, seq: Seq| best.as_ref().is_none_or(|held| kind.cmp(&held.kind).then(distance.total_cmp(&held.distance)).then(seq.cmp(&held.seq)).is_lt());
        let mut cost = self.point_grid.query(window, |index| {
            let anchor = &self.points[index as usize];
            let distance = dist(anchor.point, reference);
            if distance <= tolerance && on(anchor.kind) && better(&best, anchor.kind, distance, anchor.seq) && !self.excluded(&anchor.owners, exclude) {
                best = Some(Best { anchor: Some(anchor), edge: None, point: anchor.point, kind: anchor.kind, distance, seq: anchor.seq });
            }
        });
        let edge_cost = self.edge_grid.query(window, |index| {
            let edge = &self.edges[index as usize];
            let closest = edge.segment.closest(pt(reference)).point;
            let point = [closest.x, closest.y];
            let distance = dist(point, reference);
            if distance <= tolerance && on(edge.kind) && better(&best, edge.kind, distance, edge.seq) && !self.excluded(&[edge.owner], exclude) {
                best = Some(Best { anchor: None, edge: Some((point, edge)), point, kind: edge.kind, distance, seq: edge.seq });
            }
            let Some(anchor) = request.anchor.filter(|_| on(SnapKind::Perpendicular) && matches!(edge.kind, SnapKind::Edge | SnapKind::Grid)) else { return };
            let foot = edge.segment.closest(pt(anchor));
            let point = [foot.point.x, foot.point.y];
            let distance = dist(point, reference);
            if foot.t > INSIDE && foot.t < 1.0 - INSIDE && distance <= tolerance && dist(point, anchor) > tolerance && better(&best, SnapKind::Perpendicular, distance, edge.seq) && !self.excluded(&[edge.owner], exclude) {
                best = Some(Best { anchor: None, edge: Some((point, edge)), point, kind: SnapKind::Perpendicular, distance, seq: edge.seq });
            }
        });
        let run_cost = self.run_grid.query(window, |index| {
            let run = &self.runs[index as usize];
            let (start, end) = (run.segment.start, run.segment.end);
            let (dx, dy) = (end.x - start.x, end.y - start.y);
            let length = dx.hypot(dy);
            if length <= INSIDE || !on(SnapKind::Extension) {
                return;
            }
            let along = ((reference[0] - start.x) * dx + (reference[1] - start.y) * dy) / length;
            let past = if along < 0.0 { -along } else { along - length };
            let point = [start.x + dx / length * along, start.y + dy / length * along];
            let distance = dist(point, reference);
            if past > tolerance && past <= EXTENSION && distance <= tolerance && better(&best, run.kind, distance, run.seq) && !self.excluded(&[run.owner], exclude) {
                best = Some(Best { anchor: None, edge: Some((point, run)), point, kind: run.kind, distance, seq: run.seq });
            }
        });
        cost.visited += edge_cost.visited + run_cost.visited;
        cost.reported += edge_cost.reported + run_cost.reported;
        (best, cost)
    }

    fn hit_of(&self, best: &Best<'_>) -> SnapHit {
        let source = match (best.anchor.map(|anchor| anchor.source), best.edge) {
            (Some(Source::Name(index)), _) => self.names[index as usize].to_string(),
            (Some(Source::Pair(left, right)), _) => format!("{}+{}", self.names[left as usize], self.names[right as usize]),
            (_, Some((_, edge))) => self.names[edge.name as usize].to_string(),
            _ => String::new(),
        };
        SnapHit { point: best.point, kind: best.kind, source }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stamp {
    Supplied(u64),
    Derived(u64),
}

struct Slot {
    storey: String,
    stamp: Stamp,
    index: SnapIndex,
}

/// 🧊️ The snap indices a gesture keeps between pointer moves, one per storey, rebuilt only when the model they were built from changed.
#[derive(Default)]
pub struct SnapCache {
    slots: Vec<Slot>,
    cost: QueryCost,
}

impl SnapCache {
    /// 🧲️ [`snap`] through the cached index of the request's storey. `identity` names the model cheaply (a revision counter of the session); without it the geometry of the storey is read and compared (linear, never quadratic).
    pub fn snap(&mut self, snapshot: &ModelSnapshot, identity: Option<u64>, raw: P, request: &SnapRequest<'_>) -> SnapHit {
        let index = request.storey.map(|storey| self.index(snapshot, identity, storey));
        let (hit, cost) = snap_in(index, raw, request);
        self.cost = cost;
        hit
    }

    /// 📏️ What the last [`snap`](Self::snap) visited: the cost of a move, independent of the size of the storey.
    pub fn last_cost(&self) -> QueryCost {
        self.cost
    }

    fn index(&mut self, snapshot: &ModelSnapshot, identity: Option<u64>, storey: &str) -> &SnapIndex {
        let position = self.slots.iter().position(|slot| slot.storey == storey);
        let (stamp, read) = match identity {
            Some(identity) => (Stamp::Supplied(identity), None),
            None => {
                let (rows, grids) = (rows_of(snapshot, storey), grids_of(snapshot, storey));
                (Stamp::Derived(fingerprint(&rows, &grids)), Some((rows, grids)))
            }
        };
        if let Some(at) = position.filter(|at| self.slots[*at].stamp == stamp) {
            return &self.slots[at].index;
        }
        let index = match read {
            Some((rows, grids)) => SnapIndex::from_rows(&rows, &grids),
            None => SnapIndex::of(snapshot, storey),
        };
        let slot = Slot { storey: storey.to_string(), stamp, index };
        let at = match position {
            Some(at) => {
                self.slots[at] = slot;
                at
            }
            None => {
                if self.slots.len() >= SLOTS {
                    self.slots.remove(0);
                }
                self.slots.push(slot);
                self.slots.len() - 1
            }
        };
        &self.slots[at].index
    }
}

fn snap_in(index: Option<&SnapIndex>, raw: P, request: &SnapRequest<'_>) -> (SnapHit, QueryCost) {
    let orthogonals = request.off & SnapKind::Orthogonal.bit() == 0;
    let locked = request.anchor.and_then(|anchor| orthogonal(anchor, raw, request.tolerance, true)).filter(|_| request.lock_orthogonal);
    let reference = locked.as_ref().map_or(raw, |hit| hit.point);
    let extra = request.extra.iter().filter(|_| request.off & SnapKind::Endpoint.bit() == 0).enumerate().map(|(order, point)| (dist(*point, reference), order, *point)).filter(|(distance, ..)| *distance <= request.tolerance).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let (found, cost) = index.map_or((None, QueryCost::default()), |index| index.best(reference, request.tolerance, request));
    let best = match (extra, found.as_ref().map(|best| (best.kind, best.distance))) {
        (Some((distance, _, _)), found) if found.is_none_or(|(kind, nearest)| SnapKind::Endpoint < kind || (SnapKind::Endpoint == kind && distance <= nearest)) => extra.map(|(_, _, point)| SnapHit { point, kind: SnapKind::Endpoint, source: String::new() }),
        _ => found.as_ref().and_then(|best| index.map(|index| index.hit_of(best))),
    };
    if let Some(best) = best {
        if locked.is_none() || best.kind <= SnapKind::Intersection {
            return (best, cost);
        }
    }
    if let Some(hit) = locked {
        return (hit, cost);
    }
    (request.anchor.filter(|_| orthogonals).and_then(|anchor| orthogonal(anchor, raw, request.tolerance, false)).unwrap_or(SnapHit { point: raw, kind: SnapKind::Free, source: String::new() }), cost)
}

fn orthogonal(anchor: P, raw: P, tolerance: f64, locked: bool) -> Option<SnapHit> {
    let length = dist(anchor, raw);
    if length < tolerance {
        return None;
    }
    let step = (angle(anchor, raw) / FRAC_PI_4).round() as i64;
    let point = match step.rem_euclid(4) {
        0 => [raw[0], anchor[1]],
        2 => [anchor[0], raw[1]],
        _ => polar(anchor, step as f64 * FRAC_PI_4, (raw[0] - anchor[0]) * (step as f64 * FRAC_PI_4).cos() + (raw[1] - anchor[1]) * (step as f64 * FRAC_PI_4).sin()),
    };
    (locked || dist(point, raw) <= tolerance).then(|| SnapHit { point, kind: SnapKind::Orthogonal, source: String::new() })
}

/// 🧲️ The point `raw` snaps to under `request`: the strongest candidate within reach (nearest among equals, the earlier generated first), else the orthogonal direction from the anchor, else `raw` itself. Builds the index of the storey
/// for this one call; a gesture that snaps again and again goes through its [`SnapCache`].
pub fn snap(snapshot: &ModelSnapshot, raw: P, request: &SnapRequest<'_>) -> SnapHit {
    let index = request.storey.map(|storey| SnapIndex::of(snapshot, storey));
    snap_in(index.as_ref(), raw, request).0
}
