//! 🕸️ View-independent edge adjacency of one mesh for creases, boundaries and silhouettes.
//!
//! An edge of the topology is a stretch of a mesh edge together with every face that touches it there: faces that share
//! it, faces whose side lies on the same line (T-junctions, coincident layers) and coplanar faces that pass over it.
//! A stretch that faces of one plane cover on both sides is flat and never a line. Only edges whose own faces all lie in
//! one half plane search for such faces, so a closed manifold mesh costs no more than its adjacency.
//!
//! Tolerances grow with the size of an edge and its distance from the lowest corner of the mesh, never with the absolute
//! coordinates, so that a translated mesh gives the same lines.

use std::borrow::Borrow;
use std::collections::BTreeMap;

use super::hash::Map;

type Point = [f32; 3];
type Vector = [f64; 3];

const ANGLE_ROUNDING: f64 = 1e-12;
/// 📏️ Allowed deviation from a line or a plane, relative to the length of an edge and its offset inside the mesh; a few `f32` roundings.
const RELATIVE_TOLERANCE: f64 = 4e-7;
/// 🌫️ Rounding noise of positions baked to `f32`, in the largest coordinate, up to the edge lengths beyond which a coordinate is a mere translation.
const POSITION_NOISE: f64 = 2.0 * f32::EPSILON as f64;
const NOISE_REACH: f64 = 4096.0;
/// 🔲️ Cells per axis of the coarse map that tells which faces can reach an edge that looks for them.
const REACH_CELLS: usize = 32;

/// 👁️ Where a contour is seen from, in the space of the added positions and normals.
#[derive(Clone, Copy, Debug)]
pub enum View {
    /// 🧭️ Parallel projection: the vector that points from the surface towards the viewer.
    Direction(Vector),
    /// 📍️ Perspective projection: the eye position.
    Eye(Vector),
}

/// 🪶️ Which lines answer a silhouette query.
#[derive(Clone, Copy, Debug)]
pub enum Silhouettes<'a> {
    /// 📐️ Mesh edges whose faces fold onto the same side.
    Edges { facing: &'a [f64] },
    /// 🌊️ Zero crossings of the interpolated vertex normals, with mesh edges where a face has no normals or an edge is hard.
    Interpolated { facing: &'a [f64], view: View },
}

#[derive(Clone, Copy)]
struct Face {
    corners: [u32; 3],
    normal: Vector,
    normals: Option<[Point; 3]>,
    edges: [u32; 3],
}

/// 🧩️ What the faces of one edge add up to: the cosine of its sharpest fold, whether it is flat and how many half planes meet.
#[derive(Clone, Copy, PartialEq)]
struct Shape {
    bend: f64,
    flat: bool,
    halves: usize,
}

/// 📏️ One stretch of a mesh edge; `ends` names the welded vertices of a whole edge, `sides` counts the faces that have a side on it, listed first.
struct Stretch {
    points: [Point; 2],
    ends: Option<[u32; 2]>,
    sides: usize,
    bend: f64,
    flat: bool,
    entries: Vec<u32>,
}

/// 🔍️ What the queries read of one edge stretch.
#[derive(Clone, Copy)]
struct Edge<'a> {
    points: [Point; 2],
    ends: Option<[u32; 2]>,
    sides: usize,
    bend: f64,
    flat: bool,
    entries: &'a [u32],
}

/// 🗺️ The box around the edges that look for faces, and which of its coarse cells they run through.
struct Reach {
    low: Vector,
    high: Vector,
    step: Vector,
    cells: Vec<bool>,
    tolerance: f64,
    measured: usize,
    marked: usize,
}

impl Default for Reach {
    fn default() -> Self {
        Self { low: [f64::INFINITY; 3], high: [f64::NEG_INFINITY; 3], step: [0.0; 3], cells: vec![false; REACH_CELLS * REACH_CELLS * REACH_CELLS], tolerance: 0.0, measured: 0, marked: 0 }
    }
}

impl Reach {
    /// 🔳️ The coarse cells that the box around two points touches, widened by the tolerance.
    fn span(&self, a: Vector, b: Vector) -> [[usize; 3]; 2] {
        let cell = |value: f64, axis: usize| (((value - self.low[axis]) / self.step[axis]).floor().max(0.0) as usize).min(REACH_CELLS - 1);
        [std::array::from_fn(|axis| cell(a[axis].min(b[axis]) - self.tolerance, axis)), std::array::from_fn(|axis| cell(a[axis].max(b[axis]) + self.tolerance, axis))]
    }
}

fn reach_cells([from, to]: [[usize; 3]; 2]) -> impl Iterator<Item = usize> {
    (from[0]..=to[0]).flat_map(move |x| (from[1]..=to[1]).flat_map(move |y| (from[2]..=to[2]).map(move |z| (x * REACH_CELLS + y) * REACH_CELLS + z)))
}

/// ⏸️ One edge that is being tried against the faces near it.
struct Pending {
    faces: Vec<u32>,
    examined: usize,
    covers: Vec<Cover>,
}

/// 🪢️ One face on the line of an edge, over the lengths `range`; `side` names its own edge there, none where it passes over.
struct Cover {
    range: [f64; 2],
    face: u32,
    forward: bool,
    side: Option<u32>,
    halves: [(Vector, f64); 2],
}

/// 🗃️ Faces by the cells of the grid whose spacing fits their size.
#[derive(Default)]
struct FaceGrid {
    cells: Map<(i32, [i64; 3]), Vec<u32>>,
    levels: BTreeMap<i32, Vec<u32>>,
    keys: Vec<(i32, [i64; 3])>,
}

/// 🧱️ Collects triangles; every call does a constant amount of work apart from table growth.
#[derive(Default)]
pub struct MeshTopologyBuilder {
    welded: Map<[u32; 3], u32>,
    lookup: Map<[u32; 2], u32>,
    positions: Vec<Point>,
    faces: Vec<Face>,
    edges: Vec<[u32; 2]>,
    incidences: Vec<[u32; 2]>,
    start: Vec<u32>,
    cursor: Vec<u32>,
    incident: Vec<u32>,
    counted: usize,
    summed: usize,
    filled: usize,
    low: Option<Vector>,
    shapes: Vec<Shape>,
    open: Vec<u32>,
    reach: Reach,
    grid: FaceGrid,
    indexed: usize,
    emitted: usize,
    pending: Option<Pending>,
    order: Vec<i32>,
    pieces: Vec<Stretch>,
    close_row: Vec<u32>,
    closing: bool,
}

impl MeshTopologyBuilder {
    /// 📦️ Reserves the tables for a mesh of known size so that no call has to grow them.
    pub fn with_capacity(triangles: usize) -> Self {
        Self {
            welded: Map::with_capacity_and_hasher(triangles, Default::default()),
            lookup: Map::with_capacity_and_hasher(triangles.saturating_mul(2), Default::default()),
            positions: Vec::with_capacity(triangles),
            faces: Vec::with_capacity(triangles),
            edges: Vec::with_capacity(triangles.saturating_mul(2)),
            incidences: Vec::with_capacity(triangles.saturating_mul(3)),
            ..Self::default()
        }
    }

    /// 🔺️ Adds one triangle with optional vertex normals and returns its face index; a degenerate triangle keeps its index and joins no edge.
    pub fn add(&mut self, points: [Point; 3], normals: Option<[Point; 3]>) -> u32 {
        assert!(!self.closing, "topology builder is closing");
        let face = self.faces.len() as u32;
        let corners = points.map(|point| {
            let point = point.map(|value| if value == 0.0 { 0.0 } else { value });
            *self.welded.entry(point.map(f32::to_bits)).or_insert_with(|| {
                self.positions.push(point);
                let low = self.low.get_or_insert([f64::INFINITY; 3]);
                *low = std::array::from_fn(|axis| low[axis].min(f64::from(point[axis])));
                self.positions.len() as u32 - 1
            })
        });
        let [a, b, c] = corners.map(|corner| self.positions[corner as usize].map(f64::from));
        let u: Vector = std::array::from_fn(|axis| b[axis] - a[axis]);
        let v: Vector = std::array::from_fn(|axis| c[axis] - a[axis]);
        let normal = unit([u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]);
        self.faces.push(Face { corners, normal: normal.unwrap_or_default(), normals, edges: [0; 3] });
        if normal.is_some() {
            for side in 0..3 {
                let [from, to] = [corners[side], corners[(side + 1) % 3]];
                let forward = precedes(self.positions[from as usize], self.positions[to as usize]);
                let ends = if forward { [from, to] } else { [to, from] };
                let edge = *self.lookup.entry(ends).or_insert_with(|| {
                    self.edges.push(ends);
                    self.edges.len() as u32 - 1
                });
                self.faces[face as usize].edges[side] = edge;
                self.incidences.push([edge, face * 2 + u32::from(forward)]);
            }
        }
        face
    }

    /// ⏳️ Builds the topology in at most `budget` units of well under a microsecond and hands it out once complete.
    pub fn step(&mut self, budget: usize) -> Option<MeshTopology> {
        if self.closing { return None; }
        let mut budget = budget.max(1);
        if self.start.is_empty() {
            self.start = vec![0; self.edges.len() + 1];
        }
        while budget > 0 && self.counted < self.incidences.len() {
            self.start[self.incidences[self.counted][0] as usize + 1] += 1;
            self.counted += 1;
            budget -= 1;
        }
        while budget > 0 && self.summed < self.edges.len() {
            self.cursor.push(self.start[self.summed]);
            self.start[self.summed + 1] += self.start[self.summed];
            self.summed += 1;
            budget -= 1;
        }
        if self.incident.is_empty() {
            self.incident = vec![0; self.incidences.len()];
        }
        while budget > 0 && self.filled < self.incidences.len() {
            let [edge, entry] = self.incidences[self.filled];
            self.incident[self.cursor[edge as usize] as usize] = entry;
            self.cursor[edge as usize] += 1;
            self.filled += 1;
            budget -= 1;
        }
        while budget > 0 && self.shapes.len() < self.edges.len() {
            let edge = self.shapes.len();
            let shape = self.shape(edge);
            if shape.halves == 1 {
                self.open.push(edge as u32);
            }
            self.shapes.push(shape);
            budget = budget.saturating_sub((self.start[edge + 1] - self.start[edge]).max(1) as usize);
        }
        if budget > 0 && !self.open.is_empty() {
            self.cut(&mut budget);
        }
        if budget == 0 {
            return None;
        }
        let built = std::mem::take(self);
        let order = (!built.open.is_empty()).then_some(built.order);
        Some(MeshTopology { positions: built.positions, faces: built.faces, edges: built.edges, start: built.start, incident: built.incident, shapes: built.shapes, order, pieces: built.pieces })
    }

    /// 🧹️ Cancels construction and releases one bounded group of owned entries.
    pub fn close_step(&mut self) -> bool {
        self.closing = true;
        if !self.close_row.is_empty() { self.close_row.truncate(self.close_row.len().saturating_sub(4096)); return false; }
        if let Some(key) = self.grid.keys.pop() {
            self.close_row = self.grid.cells.remove(&key).unwrap_or_default();
            return false;
        }
        if let Some((_, row)) = self.grid.levels.pop_first() { self.close_row = row; return false; }
        if let Some(pending) = self.pending.as_mut() {
            if !pending.faces.is_empty() { pending.faces.truncate(pending.faces.len().saturating_sub(4096)); return false; }
            if !pending.covers.is_empty() { pending.covers.truncate(pending.covers.len().saturating_sub(4096)); return false; }
            self.pending = None;
            return false;
        }
        if let Some(piece) = self.pieces.last_mut() {
            if !piece.entries.is_empty() { piece.entries.truncate(piece.entries.len().saturating_sub(4096)); } else { self.pieces.pop(); }
            return false;
        }
        if let Some(point) = self.positions.pop() { self.welded.remove(&point.map(f32::to_bits)); return false; }
        if let Some(edge) = self.edges.pop() { self.lookup.remove(&edge); return false; }
        macro_rules! trim {
            ($field:ident) => { if !self.$field.is_empty() { self.$field.truncate(self.$field.len().saturating_sub(4096)); return false; } };
        }
        trim!(faces); trim!(incidences); trim!(start); trim!(cursor); trim!(incident); trim!(shapes); trim!(open); trim!(order);
        if !self.reach.cells.is_empty() { self.reach.cells.truncate(self.reach.cells.len().saturating_sub(4096)); return false; }
        true
    }

    /// ✂️ Cuts the edges whose own faces all lie in one half plane where other faces reach them.
    fn cut(&mut self, budget: &mut usize) {
        while *budget > 0 && self.reach.measured < self.open.len() {
            let edge = self.open[self.reach.measured] as usize;
            let tolerance = self.line(edge).3;
            self.reach.tolerance = self.reach.tolerance.max(tolerance);
            for vertex in self.edges[edge] {
                let point = self.positions[vertex as usize].map(f64::from);
                self.reach.low = std::array::from_fn(|axis| self.reach.low[axis].min(point[axis] - tolerance));
                self.reach.high = std::array::from_fn(|axis| self.reach.high[axis].max(point[axis] + tolerance));
            }
            self.reach.measured += 1;
            *budget -= 1;
        }
        self.reach.step = std::array::from_fn(|axis| Some((self.reach.high[axis] - self.reach.low[axis]) / REACH_CELLS as f64).filter(|step| *step > 0.0).unwrap_or(1.0));
        while *budget > 0 && self.reach.marked < self.open.len() {
            let [a, b] = self.edges[self.open[self.reach.marked] as usize].map(|vertex| self.positions[vertex as usize].map(f64::from));
            let pieces = (0..3).map(|axis| ((b[axis] - a[axis]).abs() / self.reach.step[axis]).ceil()).fold(1.0, f64::max) as usize;
            for piece in 0..pieces {
                let [from, to] = [piece, piece + 1].map(|end| std::array::from_fn(|axis| a[axis] + (b[axis] - a[axis]) * end as f64 / pieces as f64));
                for cell in reach_cells(self.reach.span(from, to)) {
                    self.reach.cells[cell] = true;
                }
            }
            self.reach.marked += 1;
            *budget = budget.saturating_sub(2 * pieces);
        }
        let smallest = self.reach.tolerance.log2().ceil() as i32;
        while *budget > 0 && self.indexed < self.faces.len() {
            let units = self.index(self.indexed, smallest);
            self.indexed += 1;
            *budget = budget.saturating_sub(units);
        }
        while *budget > 0 && self.emitted < self.edges.len() {
            if self.shapes[self.emitted].halves != 1 {
                self.order.push(self.emitted as i32);
                self.emitted += 1;
                *budget -= 1;
                continue;
            }
            let (origin, along, length, tolerance) = self.line(self.emitted);
            let mut pending = match self.pending.take() {
                Some(pending) => pending,
                None => {
                    let faces = self.near(origin, along, length, tolerance);
                    *budget = budget.saturating_sub(1 + faces.len() / 8);
                    Pending { faces, examined: 0, covers: Vec::new() }
                }
            };
            while *budget > 0 && pending.examined < pending.faces.len() {
                self.cover(pending.faces[pending.examined], origin, along, length, tolerance, &mut pending.covers);
                pending.examined += 1;
                *budget = budget.saturating_sub(2);
            }
            if pending.examined < pending.faces.len() {
                self.pending = Some(pending);
                return;
            }
            let units = self.emit(self.emitted, pending.covers);
            self.emitted += 1;
            *budget = budget.saturating_sub(units);
        }
    }

    fn corners(&self, face: usize) -> [Vector; 3] {
        self.faces[face].corners.map(|corner| self.positions[corner as usize].map(f64::from))
    }

    /// 📐️ Start, direction, length and tolerance of the line of an edge.
    fn line(&self, edge: usize) -> (Vector, Vector, f64, f64) {
        let [a, b] = self.edges[edge].map(|vertex| self.positions[vertex as usize].map(f64::from));
        let along = sub(b, a);
        let length = dot(along, along).sqrt();
        let low = self.low.unwrap_or_default();
        let size = (0..3).fold(length, |size, axis| size.max(a[axis] - low[axis]).max(b[axis] - low[axis]));
        let magnitude = a.into_iter().chain(b).fold(0.0, |most: f64, value| most.max(value.abs()));
        (a, unit(along).unwrap_or_default(), length, (RELATIVE_TOLERANCE * size).max(POSITION_NOISE * magnitude.min(NOISE_REACH * length)))
    }

    fn shape(&self, edge: usize) -> Shape {
        let (origin, along, _, tolerance) = self.line(edge);
        let ends = self.edges[edge];
        let entries = &self.incident[self.start[edge] as usize..self.start[edge + 1] as usize];
        let halves = entries.iter().filter_map(|entry| {
            let corners = self.faces[(entry / 2) as usize].corners;
            let apex = corners.into_iter().find(|corner| !ends.contains(corner))?;
            let off = across(self.positions[apex as usize].map(f64::from), origin, along);
            unit(off).map(|direction| (direction, dot(off, off).sqrt()))
        });
        fold(halves, entries.len(), tolerance)
    }

    /// 🗃️ Puts a face into the grid if it can reach an edge that looks for faces, and returns the units that took.
    fn index(&mut self, face: usize, smallest: i32) -> usize {
        if self.faces[face].normal == [0.0; 3] {
            return 1;
        }
        let corners = self.corners(face);
        let low: Vector = std::array::from_fn(|axis| corners.iter().map(|corner| corner[axis]).fold(f64::INFINITY, f64::min));
        let high: Vector = std::array::from_fn(|axis| corners.iter().map(|corner| corner[axis]).fold(f64::NEG_INFINITY, f64::max));
        if (0..3).any(|axis| low[axis] > self.reach.high[axis] + self.reach.tolerance || high[axis] < self.reach.low[axis] - self.reach.tolerance) {
            return 1;
        }
        let [from, to] = self.reach.span(low, high);
        if (0..3).map(|axis| to[axis] - from[axis] + 1).product::<usize>() <= 64 && !reach_cells([from, to]).any(|cell| self.reach.cells[cell]) {
            return 2;
        }
        let level = ((0..3).map(|axis| high[axis] - low[axis]).fold(0.0, f64::max).log2().ceil() as i32).max(smallest);
        for cell in cells(low, high, level) {
            let key = (level, cell);
            let (cells, keys) = (&mut self.grid.cells, &mut self.grid.keys);
            cells.entry(key).or_insert_with(|| { keys.push(key); Vec::new() }).push(face as u32);
        }
        self.grid.levels.entry(level).or_default().push(face as u32);
        8
    }

    /// 🔎️ The faces near a segment: per level the cells along it, or the whole level where that is less work.
    fn near(&self, origin: Vector, along: Vector, length: f64, tolerance: f64) -> Vec<u32> {
        let mut found = Vec::new();
        for (&level, members) in &self.grid.levels {
            let pieces = (length / 2f64.powi(level)).ceil().max(1.0);
            if pieces * 8.0 > members.len() as f64 {
                found.extend_from_slice(members);
                continue;
            }
            for piece in 0..pieces as usize {
                let ends = [piece, piece + 1].map(|end| std::array::from_fn::<_, 3, _>(|axis| origin[axis] + along[axis] * length * end as f64 / pieces));
                let low = std::array::from_fn(|axis| ends[0][axis].min(ends[1][axis]) - tolerance);
                let high = std::array::from_fn(|axis| ends[0][axis].max(ends[1][axis]) + tolerance);
                for cell in cells(low, high, level) {
                    found.extend_from_slice(self.grid.cells.get(&(level, cell)).map_or(&[][..], Vec::as_slice));
                }
            }
        }
        found.sort_unstable();
        found.dedup();
        found
    }

    /// 🪢️ Where a face lies on the line of an edge: with one of its sides, or passing over it in the same plane.
    fn cover(&self, face: u32, origin: Vector, along: Vector, length: f64, tolerance: f64, covers: &mut Vec<Cover>) {
        let corners = self.corners(face as usize);
        let at = corners.map(|corner| dot(sub(corner, origin), along));
        let off = corners.map(|corner| across(corner, origin, along));
        let on = off.map(|value| dot(value, value).sqrt() <= tolerance);
        for side in 0..3 {
            let (next, apex) = ((side + 1) % 3, (side + 2) % 3);
            if !on[side] || !on[next] || on[apex] {
                continue;
            }
            let range = [at[side].min(at[next]).max(0.0), at[side].max(at[next]).min(length)];
            if range[1] - range[0] > tolerance {
                let half = (unit(off[apex]).unwrap_or_default(), dot(off[apex], off[apex]).sqrt());
                covers.push(Cover { range, face, forward: at[next] > at[side], side: Some(self.faces[face as usize].edges[side]), halves: [half; 2] });
            }
            return;
        }
        let normal = self.faces[face as usize].normal;
        let end: Vector = std::array::from_fn(|axis| origin[axis] + along[axis] * length);
        if dot(normal, sub(origin, corners[0])).abs() > tolerance || dot(normal, sub(end, corners[0])).abs() > tolerance {
            return;
        }
        let mut range = [0.0, length];
        let mut walls = [(0.0, 0.0); 3];
        for side in 0..3 {
            let Some(inward) = unit(cross(normal, sub(corners[(side + 1) % 3], corners[side]))) else { return };
            let (from, rate) = (dot(inward, sub(origin, corners[side])), dot(inward, along));
            walls[side] = (from, rate);
            if rate.abs() * length <= tolerance {
                if from <= tolerance {
                    return;
                }
            } else if rate > 0.0 {
                range[0] = f64::max(range[0], -from / rate);
            } else {
                range[1] = f64::min(range[1], -from / rate);
            }
        }
        let middle = (range[0] + range[1]) * 0.5;
        if range[1] - range[0] > tolerance && walls.iter().all(|(from, rate)| from + rate * middle > tolerance) {
            if let Some(direction) = unit(cross(normal, along)) {
                covers.push(Cover { range, face, forward: true, side: None, halves: [(direction, length), (direction.map(|value| -value), length)] });
            }
        }
    }

    /// 🧷️ Appends the stretches of one edge that looks for faces, and returns the units that took.
    fn emit(&mut self, edge: usize, mut covers: Vec<Cover>) -> usize {
        let ends = self.edges[edge];
        let points = ends.map(|vertex| self.positions[vertex as usize]);
        let (origin, along, length, tolerance) = self.line(edge);
        covers.sort_by_key(|cover| cover.side.is_none());
        let mut breaks: Vec<f64> = covers.iter().flat_map(|cover| cover.range).filter(|at| *at > tolerance && *at < length - tolerance).collect();
        breaks.sort_by(f64::total_cmp);
        breaks.dedup_by(|next, kept| *next - *kept <= tolerance);
        breaks.insert(0, 0.0);
        breaks.push(length);
        let mut pieces: Vec<([f64; 2], Shape, usize, Vec<u32>)> = Vec::new();
        for window in breaks.windows(2) {
            let middle = (window[0] + window[1]) * 0.5;
            let active: Vec<&Cover> = covers.iter().filter(|cover| cover.range[0] <= middle && middle <= cover.range[1]).collect();
            let entries: Vec<u32> = active.iter().map(|cover| cover.face * 2 + u32::from(cover.forward)).collect();
            let shape = fold(active.iter().flat_map(|cover| cover.halves), entries.len(), tolerance);
            let elsewhere = active.iter().filter_map(|cover| cover.side).any(|side| {
                let other = self.shapes[side as usize];
                side as usize != edge && if other.halves == 1 { (side as usize) < edge } else { !other.flat && shape.halves <= other.halves }
            });
            if elsewhere {
                continue;
            }
            match pieces.last_mut() {
                Some((range, last, _, faces)) if range[1] == window[0] && *last == shape && *faces == entries => range[1] = window[1],
                _ => pieces.push(([window[0], window[1]], shape, active.iter().filter(|cover| cover.side.is_some()).count(), entries)),
            }
        }
        let units = 1 + covers.len() * breaks.len();
        for (range, shape, sides, entries) in pieces {
            let whole = range == [0.0, length];
            let at = |value: f64| -> Point {
                if value == 0.0 {
                    points[0]
                } else if value == length {
                    points[1]
                } else {
                    std::array::from_fn(|axis| (origin[axis] + along[axis] * value) as f32)
                }
            };
            self.order.push(!(self.pieces.len() as i32));
            self.pieces.push(Stretch { points: range.map(at), ends: whole.then_some(ends), sides, bend: shape.bend, flat: shape.flat, entries });
        }
        units
    }
}

/// 🕸️ The edge stretches of a mesh welded by exact position, each with its faces in flat arrays. Where stretches differ
/// from mesh edges, `order` holds an edge, or the complement of an index into `pieces`.
pub struct MeshTopology {
    positions: Vec<Point>,
    faces: Vec<Face>,
    edges: Vec<[u32; 2]>,
    start: Vec<u32>,
    incident: Vec<u32>,
    shapes: Vec<Shape>,
    order: Option<Vec<i32>>,
    pieces: Vec<Stretch>,
}

/// 🔺️ Indexed triangle rings and their original face indices, ready for polygon-source attributes.
#[cfg_attr(feature = "solid-source", derive(semio_framework_value_derive::RetireOwned))]
pub struct TrianglePolygonInput {
    pub vertices: Vec<Point>,
    pub faces: Vec<Vec<u32>>,
    pub source_faces: Vec<u32>,
}

#[cfg(feature = "solid-source")]
#[path = "🎟️funded.rs"]
mod funded;
#[cfg(feature = "solid-source")]
pub use funded::{FundedSolidStep, FundedSolidTopology, FundedTriangleInput, FundedTriangleStep};

/// 🪜️ Outcome of one triangle input preparation step.
pub enum TriangleInputStep { Working, Done(TrianglePolygonInput), Invalid, Cancelled }

/// 🧵️ Copies one closed, consistently oriented triangle topology without losing face provenance.
/// This checks edge incidence and degeneracy; the Boolean kernel must still certify the solid geometry.
pub struct TriangleInput<T: Borrow<MeshTopology>> {
    topology: T,
    output: TrianglePolygonInput,
    cursor: usize,
    phase: u8,
    cancelled: bool,
}

impl<T: Borrow<MeshTopology>> TriangleInput<T> {
    /// 🌱️ Starts preparation without traversing the mesh.
    pub fn new(topology: T) -> Self {
        Self { topology, output: TrianglePolygonInput { vertices: Vec::new(), faces: Vec::new(), source_faces: Vec::new() }, cursor: 0, phase: 0, cancelled: false }
    }

    /// 📈️ Reports checked and copied entries, including the three phase transitions.
    pub fn progress(&self) -> (usize, usize) {
        let mesh = self.topology.borrow();
        let total = mesh.edges.len().saturating_add(mesh.faces.len()).saturating_add(mesh.positions.len()).saturating_add(3);
        let done = match self.phase {
            0 => self.cursor,
            1 => mesh.edges.len().saturating_add(1).saturating_add(self.cursor),
            2 => mesh.edges.len().saturating_add(mesh.faces.len()).saturating_add(2).saturating_add(self.cursor),
            _ => total,
        };
        (done, total)
    }

    /// 🛑️ Prevents publication.
    pub fn cancel(&mut self) { self.cancelled = true; }

    /// 🪜️ Checks or copies one edge, face, or vertex.
    pub fn step(&mut self) -> TriangleInputStep {
        if self.cancelled { return TriangleInputStep::Cancelled; }
        let mesh = self.topology.borrow();
        match self.phase {
            0 => {
                if mesh.faces.is_empty() || mesh.faces.len() > u32::MAX as usize || mesh.positions.len() > u32::MAX as usize { return TriangleInputStep::Invalid; }
                if self.cursor < mesh.edges.len() {
                    let entries = &mesh.incident[mesh.start[self.cursor] as usize..mesh.start[self.cursor + 1] as usize];
                    if entries.len() != 2 || entries[0] / 2 == entries[1] / 2 || entries[0] % 2 == entries[1] % 2 { return TriangleInputStep::Invalid; }
                    self.cursor += 1;
                } else { self.phase = 1; self.cursor = 0; }
            }
            1 => {
                if let Some(face) = mesh.faces.get(self.cursor) {
                    if face.normal == [0.0; 3] { return TriangleInputStep::Invalid; }
                    self.output.faces.push(face.corners.to_vec());
                    self.output.source_faces.push(self.cursor as u32);
                    self.cursor += 1;
                } else { self.phase = 2; self.cursor = 0; }
            }
            2 => {
                if let Some(point) = mesh.positions.get(self.cursor) {
                    if point.iter().any(|value| !value.is_finite()) { return TriangleInputStep::Invalid; }
                    self.output.vertices.push(*point);
                    self.cursor += 1;
                } else {
                    self.phase = 3;
                    return TriangleInputStep::Done(std::mem::replace(&mut self.output, TrianglePolygonInput { vertices: Vec::new(), faces: Vec::new(), source_faces: Vec::new() }));
                }
            }
            _ => return TriangleInputStep::Invalid,
        }
        TriangleInputStep::Working
    }
}

impl TrianglePolygonInput {
    /// 🧹️ Retires one bounded portion of an unpublished polygon input.
    pub fn close_step(&mut self) -> bool {
        if self.faces.pop().is_some() { return false; }
        if !self.source_faces.is_empty() { self.source_faces.truncate(self.source_faces.len().saturating_sub(4096)); return false; }
        if !self.vertices.is_empty() { self.vertices.truncate(self.vertices.len().saturating_sub(4096)); return false; }
        true
    }
}

impl TriangleInput<MeshTopology> {
    /// 🧹️ Cancels and retires one bounded portion of owned input preparation.
    pub fn close_step(&mut self) -> bool {
        self.cancel();
        if !self.output.close_step() { return false; }
        self.topology.close_step()
    }
}

impl MeshTopology {
    /// 🧹️ Retires one bounded portion of a completed topology.
    pub fn close_step(&mut self) -> bool {
        if let Some(piece) = self.pieces.last_mut() {
            if !piece.entries.is_empty() { piece.entries.truncate(piece.entries.len().saturating_sub(4096)); } else { self.pieces.pop(); }
            return false;
        }
        macro_rules! trim {
            ($field:ident) => { if !self.$field.is_empty() { self.$field.truncate(self.$field.len().saturating_sub(4096)); return false; } };
        }
        trim!(positions); trim!(faces); trim!(edges); trim!(start); trim!(incident); trim!(shapes);
        if let Some(order) = self.order.as_mut() {
            if !order.is_empty() { order.truncate(order.len().saturating_sub(4096)); return false; }
            self.order = None;
        }
        true
    }

    pub fn faces(&self) -> usize {
        self.faces.len()
    }

    pub fn edges(&self) -> usize {
        self.order.as_ref().map_or(self.edges.len(), Vec::len)
    }

    /// 📍️ The end points of an edge stretch, the lexicographically smaller one first.
    pub fn points(&self, edge: usize) -> [Point; 2] {
        self.edge(edge).points
    }

    /// 👥️ The faces that touch an edge stretch.
    pub fn edge_faces(&self, edge: usize) -> impl ExactSizeIterator<Item = u32> + '_ {
        self.edge(edge).entries.iter().map(|entry| entry / 2)
    }

    /// 🧭️ The unit normal of a face by winding, zero for a degenerate one.
    pub fn normal(&self, face: usize) -> Vector {
        self.faces[face].normal
    }

    fn edge(&self, edge: usize) -> Edge<'_> {
        let at = self.order.as_ref().map_or(edge as i32, |order| order[edge]);
        if at < 0 {
            let piece = &self.pieces[!at as usize];
            return Edge { points: piece.points, ends: piece.ends, sides: piece.sides, bend: piece.bend, flat: piece.flat, entries: &piece.entries };
        }
        let at = at as usize;
        let ends = self.edges[at];
        let entries = &self.incident[self.start[at] as usize..self.start[at + 1] as usize];
        Edge { points: ends.map(|vertex| self.positions[vertex as usize]), ends: Some(ends), sides: entries.len(), bend: self.shapes[at].bend, flat: self.shapes[at].flat, entries }
    }

    pub fn is_boundary(&self, edge: usize) -> bool {
        self.edge(edge).entries.len() == 1
    }

    /// ⛰️ Whether two faces of an edge meet at more than `angle` degrees, independent of their winding.
    pub fn is_crease(&self, edge: usize, angle: f64) -> bool {
        angle < 180.0 && self.edge(edge).bend < angle.max(0.0).to_radians().cos() - ANGLE_ROUNDING
    }

    /// 🪶️ Whether two faces of an edge project onto the same side of it; `facing` holds one signed screen area or view dot product per face, not finite for a face that is not seen at all.
    pub fn is_silhouette(&self, edge: usize, facing: &[f64]) -> bool {
        let mut seen = [false; 2];
        let edge = self.edge(edge);
        !edge.flat && edge.entries[..edge.sides].iter().any(|entry| {
            let Some(value) = facing.get((entry / 2) as usize).filter(|value| value.is_finite()) else { return false };
            let side = usize::from((*value > 0.0) != (entry % 2 == 1));
            std::mem::replace(&mut seen[side], true)
        })
    }

    /// 🔪️ Whether the faces of an edge disagree about a vertex normal or lack one.
    pub fn is_hard(&self, edge: usize) -> bool {
        let edge = self.edge(edge);
        let Some(ends) = edge.ends else { return true };
        let normals = |entry: u32| {
            let face = &self.faces[(entry / 2) as usize];
            let normals = face.normals?;
            let [a, b] = ends.map(|end| face.corners.iter().position(|corner| *corner == end));
            Some([normals[a?], normals[b?]])
        };
        let mut entries = edge.entries.iter().map(|entry| normals(*entry));
        let Some(Some(first)) = entries.next() else { return true };
        entries.any(|other| other != Some(first))
    }

    /// 🌊️ The segment of a face on which the interpolated vertex normal is perpendicular to the view; faces that share both normals of an edge share the crossing bit for bit.
    pub fn contour(&self, face: usize, view: View) -> Option<[Point; 2]> {
        let face = &self.faces[face];
        let normals = face.normals?;
        if face.normal == [0.0; 3] {
            return None;
        }
        let points = face.corners.map(|corner| self.positions[corner as usize]);
        let values: [f64; 3] = std::array::from_fn(|corner| {
            let towards = match view {
                View::Direction(direction) => direction,
                View::Eye(eye) => std::array::from_fn(|axis| eye[axis] - f64::from(points[corner][axis])),
            };
            dot(normals[corner].map(f64::from), towards)
        });
        let mut crossings = [None; 2];
        let mut found = 0;
        for side in 0..3 {
            let next = (side + 1) % 3;
            if (values[side] > 0.0) == (values[next] > 0.0) {
                continue;
            }
            let [from, to] = if precedes(points[side], points[next]) { [side, next] } else { [next, side] };
            let at = values[from] / (values[from] - values[to]);
            crossings[found.min(1)] = Some(std::array::from_fn(|axis| (f64::from(points[from][axis]) + at * (f64::from(points[to][axis]) - f64::from(points[from][axis]))) as f32));
            found += 1;
        }
        match crossings {
            [Some(a), Some(b)] if a != b => Some([a, b]),
            _ => None,
        }
    }

    pub fn boundaries(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.edges()).filter(|edge| self.is_boundary(*edge))
    }

    pub fn creases(&self, angle: f64) -> impl Iterator<Item = usize> + '_ {
        (0..self.edges()).filter(move |edge| self.is_crease(*edge, angle))
    }

    /// 🪶️ Silhouette segments, linear in faces and edges.
    pub fn silhouettes<'a>(&'a self, mode: Silhouettes<'a>) -> impl Iterator<Item = [Point; 2]> + 'a {
        let (facing, view) = match mode {
            Silhouettes::Edges { facing } => (facing, None),
            Silhouettes::Interpolated { facing, view } => (facing, Some(view)),
        };
        let contours = view.into_iter().flat_map(move |view| (0..self.faces()).filter_map(move |face| self.contour(face, view)));
        let edges = (0..self.edges()).filter(move |edge| (view.is_none() || self.is_hard(*edge)) && self.is_silhouette(*edge, facing)).map(|edge| self.points(edge));
        contours.chain(edges)
    }
}

fn precedes(a: Point, b: Point) -> bool {
    a.partial_cmp(&b) == Some(std::cmp::Ordering::Less)
}

fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: Vector, b: Vector) -> Vector {
    std::array::from_fn(|axis| a[axis] - b[axis])
}

fn cross(a: Vector, b: Vector) -> Vector {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// ↔️ The part of a point's offset from a line that is perpendicular to it.
fn across(point: Vector, origin: Vector, along: Vector) -> Vector {
    let offset = sub(point, origin);
    let at = dot(offset, along);
    std::array::from_fn(|axis| offset[axis] - along[axis] * at)
}

fn cells(low: Vector, high: Vector, level: i32) -> impl Iterator<Item = [i64; 3]> {
    let size = 2f64.powi(level);
    let low = low.map(|value| (value / size).floor() as i64);
    let high = high.map(|value| (value / size).floor() as i64);
    (low[0]..=high[0]).flat_map(move |x| (low[1]..=high[1]).flat_map(move |y| (low[2]..=high[2]).map(move |z| [x, y, z])))
}

/// 🪭️ Merges the half planes around a line: equal and opposite ones are told apart by how far the nearer face would miss the other.
fn fold(halves: impl Iterator<Item = (Vector, f64)>, faces: usize, tolerance: f64) -> Shape {
    let mut unique: Vec<(Vector, f64)> = Vec::new();
    for (direction, height) in halves {
        let same = unique.iter().any(|(other, reach)| {
            let gap = sub(direction, *other);
            dot(gap, gap).sqrt() * height.min(*reach) <= tolerance
        });
        if !same {
            unique.push((direction, height));
        }
    }
    let opposite = |(a, h): (Vector, f64), (b, k): (Vector, f64)| {
        let sum: Vector = std::array::from_fn(|axis| a[axis] + b[axis]);
        dot(sum, sum).sqrt() * h.min(k) <= tolerance
    };
    let flat = unique.len() == 2 && opposite(unique[0], unique[1]);
    let mut bend = if unique.len() == 1 && faces > 1 { -1.0 } else { 1.0 };
    for (index, a) in unique.iter().enumerate() {
        for b in &unique[index + 1..] {
            if !opposite(*a, *b) {
                bend = f64::min(bend, -dot(a.0, b.0));
            }
        }
    }
    Shape { bend, flat, halves: unique.len() }
}

fn unit(value: Vector) -> Option<Vector> {
    let length = dot(value, value).sqrt();
    (length.is_finite() && length > 0.0).then(|| value.map(|part| part / length))
}

#[cfg(test)]
#[path = "../🧪️tests/🕸️topology/🦀️.rs"]
mod tests;
