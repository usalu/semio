//! 🗺️ Exact, merged and seam-free visible fill regions of projected triangles.
//!
//! Boundary segments are clipped, snapped to a 1/1024 px grid and snap rounded through hot pixels.
//! Every face of that arrangement takes the paint of the nearest surface at one interior point, and
//! faces of equal paint are merged. Every edge at which the visible paint changes must be a boundary.

use std::collections::{HashMap, HashSet};

const SCALE: f64 = 1024.0;
const MAX_DIMENSION: u32 = 32_768;
const STEP_WORK: usize = 4_096;
const LEVELS: [usize; 3] = [256, 32, 4];
const DEPTH_TOLERANCE: f64 = 1e-9;
const SURFACE_CELLS: usize = 64;
const NONE: u32 = u32::MAX;

type Pixel = [i64; 2];

/// 🧩️ One edge-connected area of one paint; the first loop is its outline, further loops are holes.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub layer: u32,
    pub paint: u32,
    pub loops: Vec<Vec<[f64; 2]>>,
}

/// ⏳️ Outcome of one bounded step.
#[derive(Debug, PartialEq)]
pub enum RegionStep {
    Pending,
    Finished(Vec<Region>),
}

#[derive(Clone, Copy)]
struct Grid {
    half: [f64; 2],
    count: usize,
}

impl Grid {
    fn column(self, value: f64, axis: usize) -> usize {
        let position = (value + self.half[axis]) / (2.0 * self.half[axis]) * self.count as f64;
        (position.max(0.0) as usize).min(self.count - 1)
    }

    fn low(self, column: usize, axis: usize) -> f64 {
        column as f64 * 2.0 * self.half[axis] / self.count as f64 - self.half[axis]
    }

    fn cover(self, a: Pixel, b: Pixel, out: &mut Vec<usize>) {
        out.clear();
        let [a, b] = [a, b].map(|point| point.map(|value| value as f64));
        let [left, right] = [a[0].min(b[0]), a[0].max(b[0])];
        for column in self.column(left - 1.0, 0)..=self.column(right + 1.0, 0) {
            let range = if a[0] == b[0] {
                [a[1], b[1]]
            } else {
                [self.low(column, 0) - 1.0, self.low(column + 1, 0) + 1.0].map(|x| a[1] + (x.clamp(left, right) - a[0]) * (b[1] - a[1]) / (b[0] - a[0]))
            };
            for row in self.column(range[0].min(range[1]) - 1.0, 1)..=self.column(range[0].max(range[1]) + 1.0, 1) {
                out.push(row * self.count + column);
            }
        }
    }
}

struct Surface {
    points: [[f64; 2]; 3],
    depths: [f64; 3],
    area: f64,
    paint: u32,
}

impl Surface {
    fn depth(&self, at: [f64; 2]) -> Option<f64> {
        let mut depth = 0.0;
        for corner in 0..3 {
            let [a, b] = [self.points[(corner + 1) % 3], self.points[(corner + 2) % 3]];
            let weight = ((b[0] - a[0]) * (at[1] - a[1]) - (b[1] - a[1]) * (at[0] - a[0])) * self.area.signum();
            if weight < -1e-6 * ((b[0] - a[0]).abs() + (b[1] - a[1]).abs()) {
                return None;
            }
            depth += weight * self.depths[corner];
        }
        Some(depth / self.area.abs())
    }
}

#[derive(Default)]
struct SurfaceIndex {
    surfaces: Vec<Surface>,
    levels: [Vec<Vec<u32>>; 3],
}

impl SurfaceIndex {
    fn insert(&mut self, half: [f64; 2], points: [[f64; 3]; 3], paint: u32) {
        if !points.iter().flatten().all(|value| value.is_finite()) {
            return;
        }
        let snapped = points.map(|point| [0, 1].map(|axis| (point[axis] * SCALE + 0.5).floor()));
        let area = (snapped[1][0] - snapped[0][0]) * (snapped[2][1] - snapped[0][1]) - (snapped[1][1] - snapped[0][1]) * (snapped[2][0] - snapped[0][0]);
        let min = [0, 1].map(|axis| snapped.iter().map(|point| point[axis]).fold(f64::INFINITY, f64::min));
        let max = [0, 1].map(|axis| snapped.iter().map(|point| point[axis]).fold(f64::NEG_INFINITY, f64::max));
        if area == 0.0 || (0..2).any(|axis| max[axis] < -half[axis] || min[axis] > half[axis]) {
            return;
        }
        let id = self.surfaces.len() as u32;
        self.surfaces.push(Surface { points: snapped, depths: points.map(|point| point[2]), area, paint });
        for (level, count) in LEVELS.into_iter().enumerate() {
            let grid = Grid { half, count };
            let columns = [0, 1].map(|axis| [grid.column(min[axis], axis), grid.column(max[axis], axis)]);
            if level + 1 < LEVELS.len() && columns.iter().map(|[from, to]| to - from + 1).product::<usize>() > SURFACE_CELLS {
                continue;
            }
            if self.levels[level].is_empty() {
                self.levels[level] = vec![Vec::new(); count * count];
            }
            for row in columns[1][0]..=columns[1][1] {
                for column in columns[0][0]..=columns[0][1] {
                    self.levels[level][row * count + column].push(id);
                }
            }
            return;
        }
    }

    fn hits(&self, half: [f64; 2], at: [f64; 2], mut visit: impl FnMut(f64, u32)) -> usize {
        let mut work = 0;
        for (level, count) in LEVELS.into_iter().enumerate() {
            let grid = Grid { half, count };
            let Some(cell) = self.levels[level].get(grid.column(at[1], 1) * count + grid.column(at[0], 0)) else { continue };
            work += cell.len();
            for &id in cell {
                let surface = &self.surfaces[id as usize];
                if let Some(depth) = surface.depth(at) {
                    visit(depth, surface.paint);
                }
            }
        }
        work
    }

    fn close_step(&mut self) -> bool {
        for level in &mut self.levels {
            if !level.is_empty() {
                level.truncate(level.len().saturating_sub(STEP_WORK / 16));
                return false;
            }
        }
        self.surfaces.truncate(self.surfaces.len().saturating_sub(STEP_WORK));
        self.surfaces.is_empty()
    }
}

struct Cycle {
    start: u32,
    area: i128,
    leftmost: u32,
    sample: u32,
    parent: u32,
    label: u32,
}

#[derive(Clone, Copy)]
enum Phase {
    Cross(usize),
    Route(usize),
    Star(usize),
    Trace(usize),
    Nest(usize),
    Label(usize),
    Keep(usize),
    Join(u32, usize),
    Outline(u32, usize),
    Done,
}

/// 🧱️ Incremental builder of the visible fill regions of one drawing.
pub struct Regions {
    half: [i64; 2],
    opaque: SurfaceIndex,
    translucent: SurfaceIndex,
    segments: Vec<[Pixel; 2]>,
    phase: Phase,
    grid: Grid,
    segment_cells: Vec<Vec<u32>>,
    stamps: Vec<usize>,
    cover: Vec<usize>,
    vertices: Vec<Pixel>,
    vertex_ids: HashMap<Pixel, u32>,
    vertex_cells: Vec<Vec<u32>>,
    edges: Vec<[u32; 2]>,
    edge_ids: HashSet<[u32; 2]>,
    edge_cells: Vec<Vec<u32>>,
    stars: Vec<Vec<u32>>,
    positions: Vec<u32>,
    cycle_of: Vec<u32>,
    cycles: Vec<Cycle>,
    walking: Option<u32>,
    labels: Vec<(Option<u32>, Vec<u32>)>,
    label_ids: HashMap<(Option<u32>, Vec<u32>), u32>,
    neighbours: Vec<(u32, [u32; 2])>,
    layers: usize,
    components: Vec<u32>,
    visited: Vec<bool>,
    loops: HashMap<u32, Vec<Vec<Pixel>>>,
    regions: Vec<(u32, u32, Vec<Vec<Pixel>>)>,
}

impl Regions {
    pub fn new(dimensions: (u32, u32)) -> Self {
        assert!(dimensions.0 <= MAX_DIMENSION && dimensions.1 <= MAX_DIMENSION, "viewport exceeds the exact snap grid");
        let half = [i64::from(dimensions.0) * 512, i64::from(dimensions.1) * 512];
        let mut regions = Self {
            half,
            opaque: SurfaceIndex::default(),
            translucent: SurfaceIndex::default(),
            segments: Vec::new(),
            phase: if half[0] > 0 && half[1] > 0 { Phase::Cross(0) } else { Phase::Done },
            grid: Grid { half: half.map(|value| value as f64), count: 1 },
            segment_cells: Vec::new(),
            stamps: Vec::new(),
            cover: Vec::new(),
            vertices: Vec::new(),
            vertex_ids: HashMap::new(),
            vertex_cells: Vec::new(),
            edges: Vec::new(),
            edge_ids: HashSet::new(),
            edge_cells: Vec::new(),
            stars: Vec::new(),
            positions: Vec::new(),
            cycle_of: Vec::new(),
            cycles: Vec::new(),
            walking: None,
            labels: vec![(None, Vec::new())],
            label_ids: HashMap::from([((None, Vec::new()), 0)]),
            neighbours: Vec::new(),
            layers: 1,
            components: Vec::new(),
            visited: Vec::new(),
            loops: HashMap::new(),
            regions: Vec::new(),
        };
        let [x, y] = half;
        let corners = [[-x, -y], [x, -y], [x, y], [-x, y]];
        regions.segments.extend((0..4).map(|corner| [corners[corner], corners[(corner + 1) % 4]]));
        regions
    }

    /// 🧊️ Adds an opaque triangle in centred pixels with depth; smaller depth is nearer.
    pub fn add_surface(&mut self, points: [[f64; 3]; 3], paint: u32) {
        self.opaque.insert(self.grid.half, points, paint);
    }

    /// 🫧️ Adds a transparent triangle; it forms layers above the opaque regions.
    pub fn add_translucent(&mut self, points: [[f64; 3]; 3], paint: u32) {
        self.translucent.insert(self.grid.half, points, paint);
    }

    /// ✂️ Adds a segment at which the visible paint may change.
    pub fn add_boundary(&mut self, points: [[f64; 3]; 2]) {
        assert!(matches!(self.phase, Phase::Cross(0) | Phase::Done), "boundaries precede the first step");
        if !points.iter().all(|point| point[0].is_finite() && point[1].is_finite()) {
            return;
        }
        let [from, to] = points.map(|point| [point[0] * SCALE, point[1] * SCALE]);
        let mut range = [0.0f64, 1.0];
        for axis in 0..2 {
            let delta = to[axis] - from[axis];
            let limit = self.half[axis] as f64;
            if delta == 0.0 {
                if from[axis].abs() > limit {
                    return;
                }
                continue;
            }
            let [a, b] = [(-limit - from[axis]) / delta, (limit - from[axis]) / delta];
            range = [range[0].max(a.min(b)), range[1].min(a.max(b))];
        }
        if range[0] > range[1] {
            return;
        }
        let ends = range.map(|t| [0, 1].map(|axis| ((from[axis] + t * (to[axis] - from[axis]) + 0.5).floor() as i64).clamp(-self.half[axis], self.half[axis])));
        if ends[0] != ends[1] {
            self.segments.push(ends);
        }
    }

    /// 📊️ Coarse completed share between zero and one.
    pub fn progress(&self) -> f64 {
        let share = |index: usize, total: usize| index as f64 / total.max(1) as f64;
        let (stage, within) = match self.phase {
            Phase::Cross(index) => (0, share(index, self.segments.len())),
            Phase::Route(index) => (1, share(index, self.segments.len())),
            Phase::Star(index) => (2, share(index, self.vertices.len())),
            Phase::Trace(index) => (3, share(index, 2 * self.edges.len())),
            Phase::Nest(index) => (4, share(index, self.cycles.len())),
            Phase::Label(index) => (5, share(index, self.cycles.len())),
            Phase::Keep(index) => (6, share(index, self.edges.len())),
            Phase::Join(layer, index) => (7, share(layer as usize * 3 * self.edges.len() + index, self.layers * 3 * self.edges.len())),
            Phase::Outline(layer, index) => (7, share((layer as usize * 3 + 1) * self.edges.len() + index, self.layers * 3 * self.edges.len())),
            Phase::Done => return 1.0,
        };
        (stage as f64 + within) / 8.0
    }

    /// 🪜️ Advances by a bounded amount of work and hands out the regions once.
    pub fn step(&mut self) -> RegionStep {
        let mut work = 0;
        while work < STEP_WORK {
            work += match self.phase {
                Phase::Cross(index) => self.cross(index),
                Phase::Route(index) => self.route(index),
                Phase::Star(index) => self.star(index),
                Phase::Trace(index) => self.trace(index),
                Phase::Nest(index) => self.nest(index),
                Phase::Label(index) => self.label(index),
                Phase::Keep(index) => self.keep(index),
                Phase::Join(layer, index) => self.join(layer, index),
                Phase::Outline(layer, index) => self.outline(layer, index),
                Phase::Done => return RegionStep::Finished(self.finish()),
            };
        }
        RegionStep::Pending
    }

    fn vertex(&mut self, at: Pixel) -> u32 {
        if let Some(&id) = self.vertex_ids.get(&at) {
            return id;
        }
        let id = self.vertices.len() as u32;
        self.vertices.push(at);
        self.vertex_ids.insert(at, id);
        let cell = self.grid.column(at[1] as f64, 1) * self.grid.count + self.grid.column(at[0] as f64, 0);
        self.vertex_cells[cell].push(id);
        id
    }

    fn cross(&mut self, index: usize) -> usize {
        if index == 0 {
            self.grid.count = (self.segments.len() as f64).sqrt().ceil().clamp(1.0, 512.0) as usize;
            let cells = self.grid.count * self.grid.count;
            self.segment_cells = vec![Vec::new(); cells];
            self.vertex_cells = vec![Vec::new(); cells];
            self.edge_cells = vec![Vec::new(); cells];
            self.stamps = vec![usize::MAX; self.segments.len()];
        }
        let Some(&[a, b]) = self.segments.get(index) else {
            self.phase = Phase::Route(0);
            return 1;
        };
        self.vertex(a);
        self.vertex(b);
        let mut cover = std::mem::take(&mut self.cover);
        self.grid.cover(a, b, &mut cover);
        let mut work = cover.len();
        for &cell in &cover {
            for position in 0..self.segment_cells[cell].len() {
                let other = self.segment_cells[cell][position] as usize;
                work += 1;
                if std::mem::replace(&mut self.stamps[other], index) == index {
                    continue;
                }
                if let Some(pixel) = crossing([a, b], self.segments[other]) {
                    self.vertex(pixel);
                }
            }
            self.segment_cells[cell].push(index as u32);
        }
        self.cover = cover;
        self.phase = Phase::Cross(index + 1);
        work
    }

    fn route(&mut self, index: usize) -> usize {
        let Some(&[a, b]) = self.segments.get(index) else {
            self.stars = vec![Vec::new(); self.vertices.len()];
            for half in 0..2 * self.edges.len() {
                let tail = self.tail(half as u32);
                self.stars[tail].push(half as u32);
            }
            self.positions = vec![0; 2 * self.edges.len()];
            self.cycle_of = vec![NONE; 2 * self.edges.len()];
            self.phase = Phase::Star(0);
            return self.edges.len();
        };
        let mut cover = std::mem::take(&mut self.cover);
        self.grid.cover(a, b, &mut cover);
        let mut work = cover.len();
        let toward = [(b[0] - a[0]).signum(), (b[1] - a[1]).signum()];
        let mut touched = Vec::new();
        for &cell in &cover {
            work += self.vertex_cells[cell].len();
            touched.extend(self.vertex_cells[cell].iter().copied().filter(|&id| touches([a, b], self.vertices[id as usize])));
        }
        touched.sort_unstable_by_key(|&id| toward[0] * self.vertices[id as usize][0] + toward[1] * self.vertices[id as usize][1]);
        for pair in touched.windows(2) {
            let edge = [pair[0].min(pair[1]), pair[0].max(pair[1])];
            if !self.edge_ids.insert(edge) {
                continue;
            }
            let id = self.edges.len() as u32;
            self.edges.push(edge);
            self.grid.cover(self.vertices[edge[0] as usize], self.vertices[edge[1] as usize], &mut cover);
            work += cover.len();
            for &cell in &cover {
                self.edge_cells[cell].push(id);
            }
        }
        self.cover = cover;
        self.phase = Phase::Route(index + 1);
        work
    }

    fn tail(&self, half: u32) -> usize {
        self.edges[(half / 2) as usize][(half % 2) as usize] as usize
    }

    fn ends(&self, half: u32) -> [Pixel; 2] {
        [self.vertices[self.tail(half)], self.vertices[self.tail(half ^ 1)]]
    }

    fn next(&self, half: u32) -> u32 {
        let star = &self.stars[self.tail(half ^ 1)];
        star[(self.positions[(half ^ 1) as usize] as usize + star.len() - 1) % star.len()]
    }

    fn star(&mut self, index: usize) -> usize {
        if index == self.stars.len() {
            self.phase = Phase::Trace(0);
            return 1;
        }
        let mut star = std::mem::take(&mut self.stars[index]);
        let origin = self.vertices[index];
        let direction = |half: u32| {
            let end = self.vertices[self.tail(half ^ 1)];
            [end[0] - origin[0], end[1] - origin[1]]
        };
        star.sort_unstable_by(|&a, &b| {
            let [u, v] = [direction(a), direction(b)];
            let lower = |d: Pixel| d[1] < 0 || (d[1] == 0 && d[0] < 0);
            lower(u).cmp(&lower(v)).then_with(|| (v[0] * u[1]).cmp(&(u[0] * v[1])))
        });
        for (position, &half) in star.iter().enumerate() {
            self.positions[half as usize] = position as u32;
        }
        let work = star.len() + 1;
        self.stars[index] = star;
        self.phase = Phase::Star(index + 1);
        work
    }

    fn trace(&mut self, index: usize) -> usize {
        let mut half = match self.walking {
            Some(half) => half,
            None if index == self.cycle_of.len() => {
                self.phase = Phase::Nest(0);
                return 1;
            }
            None if self.cycle_of[index] != NONE => {
                self.phase = Phase::Trace(index + 1);
                return 1;
            }
            None => {
                let leftmost = self.tail(index as u32) as u32;
                self.cycles.push(Cycle { start: index as u32, area: 0, leftmost, sample: NONE, parent: NONE, label: 0 });
                index as u32
            }
        };
        let id = self.cycles.len() - 1;
        let origin = self.vertices[self.tail(self.cycles[id].start)];
        for work in 1..=STEP_WORK {
            self.cycle_of[half as usize] = id as u32;
            let [a, b] = self.ends(half);
            let area = i128::from((a[0] - origin[0]) * (b[1] - origin[1]) - (a[1] - origin[1]) * (b[0] - origin[0]));
            let tail = self.tail(half) as u32;
            let better = a[1] != b[1] && (self.cycles[id].sample == NONE || self.rank(half) > self.rank(self.cycles[id].sample));
            let leftmost = a < self.vertices[self.cycles[id].leftmost as usize];
            let cycle = &mut self.cycles[id];
            cycle.area += area;
            if better {
                cycle.sample = half;
            }
            if leftmost {
                cycle.leftmost = tail;
            }
            half = self.next(half);
            if half == self.cycles[id].start {
                self.walking = None;
                self.phase = Phase::Trace(index + 1);
                return work;
            }
        }
        self.walking = Some(half);
        STEP_WORK
    }

    fn rank(&self, half: u32) -> (i64, std::cmp::Reverse<[Pixel; 2]>) {
        let [a, b] = self.ends(half);
        ((b[0] - a[0]).pow(2) + (b[1] - a[1]).pow(2), std::cmp::Reverse([a, b]))
    }

    fn nest(&mut self, index: usize) -> usize {
        let Some(cycle) = self.cycles.get(index) else {
            self.phase = Phase::Label(0);
            return 1;
        };
        self.phase = Phase::Nest(index + 1);
        if cycle.area > 0 {
            return 1;
        }
        let at = self.vertices[cycle.leftmost as usize];
        let row = self.grid.column(at[1] as f64, 1) * self.grid.count;
        let mut best: Option<(i128, i128, i128, u32)> = None;
        let mut work = 1;
        for column in (0..=self.grid.column(at[0] as f64, 0)).rev() {
            for &edge in &self.edge_cells[row + column] {
                work += 1;
                let mut half = 2 * edge;
                let [mut a, mut b] = self.ends(half);
                if a[1] > b[1] {
                    (a, b) = (b, a);
                } else {
                    half ^= 1;
                }
                if a[1] > at[1] || b[1] <= at[1] {
                    continue;
                }
                let [dx, dy] = [b[0] - a[0], b[1] - a[1]];
                if (at[1] - a[1]) * dx >= (at[0] - a[0]) * dy {
                    continue;
                }
                let x = i128::from(a[0]) * i128::from(dy) + i128::from(at[1] - a[1]) * i128::from(dx);
                let right_of_best = best.is_none_or(|(other, height, slope, _)| {
                    (x * height).cmp(&(other * i128::from(dy))).then_with(|| (i128::from(dx) * height).cmp(&(slope * i128::from(dy)))).is_gt()
                });
                if right_of_best {
                    best = Some((x, i128::from(dy), i128::from(dx), half));
                }
            }
            if best.is_some_and(|(x, height, _, _)| x as f64 / height as f64 >= self.grid.low(column, 0)) {
                break;
            }
        }
        if let Some((_, _, _, half)) = best {
            self.cycles[index].parent = self.cycle_of[half as usize];
        }
        work
    }

    fn face(&mut self, cycle: u32) -> Option<u32> {
        let mut root = cycle;
        while root != NONE && self.cycles[root as usize].area <= 0 {
            root = self.cycles[root as usize].parent;
        }
        let mut at = cycle;
        while at != NONE && self.cycles[at as usize].area <= 0 {
            at = std::mem::replace(&mut self.cycles[at as usize].parent, root);
        }
        (root != NONE).then_some(root)
    }

    fn label(&mut self, index: usize) -> usize {
        let Some(cycle) = self.cycles.get(index) else {
            self.neighbours = vec![(0, [NONE; 2]); self.vertices.len()];
            self.phase = Phase::Keep(0);
            return 1;
        };
        self.phase = Phase::Label(index + 1);
        if cycle.area <= 0 {
            return 1;
        }
        let sample = cycle.sample;
        let [a, b] = self.ends(sample).map(|point| point.map(|value| value as f64));
        let middle = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        let side = if b[1] > a[1] { -1.0 } else { 1.0 };
        let row = self.grid.column(middle[1], 1) * self.grid.count;
        let mut nearest = f64::INFINITY;
        let mut column = self.grid.column(middle[0], 0);
        let mut work = 1;
        loop {
            for &edge in &self.edge_cells[row + column] {
                work += 1;
                if edge == sample / 2 {
                    continue;
                }
                let [c, d] = self.ends(2 * edge).map(|point| point.map(|value| value as f64));
                if middle[1] < c[1].min(d[1]) || middle[1] > c[1].max(d[1]) {
                    continue;
                }
                let hits = if c[1] == d[1] { [c[0], d[0]] } else { [c[0] + (middle[1] - c[1]) * (d[0] - c[0]) / (d[1] - c[1]); 2] };
                for x in hits {
                    let distance = side * (x - middle[0]);
                    if distance > 1e-8 {
                        nearest = nearest.min(distance);
                    }
                }
            }
            let reached = if side > 0.0 { self.grid.low(column + 1, 0) - middle[0] } else { middle[0] - self.grid.low(column, 0) };
            if nearest <= reached || (side > 0.0 && column + 1 == self.grid.count) || (side < 0.0 && column == 0) {
                break;
            }
            column = if side > 0.0 { column + 1 } else { column - 1 };
        }
        if nearest.is_finite() {
            let (label, tested) = self.paint([middle[0] + side * nearest * 0.5, middle[1]]);
            work += tested;
            let next = self.labels.len() as u32;
            let id = *self.label_ids.entry(label.clone()).or_insert(next);
            if id == next {
                self.labels.push(label);
            }
            self.cycles[index].label = id;
        }
        work
    }

    fn paint(&self, at: [f64; 2]) -> ((Option<u32>, Vec<u32>), usize) {
        let mut hits = Vec::new();
        let mut nearest = f64::INFINITY;
        let mut work = self.opaque.hits(self.grid.half, at, |depth, paint| {
            nearest = nearest.min(depth);
            hits.push((depth, paint));
        });
        let limit = nearest + DEPTH_TOLERANCE * nearest.abs().max(1.0);
        let opaque = hits.iter().filter(|hit| hit.0 <= limit).map(|hit| hit.1).min();
        let mut sheets = Vec::new();
        work += self.translucent.hits(self.grid.half, at, |depth, paint| {
            if opaque.is_none() || depth <= limit {
                sheets.push((depth, paint));
            }
        });
        sheets.sort_unstable_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.total_cmp(&b.0)));
        sheets.dedup_by(|a, b| a.1 == b.1 && (a.0 - b.0).abs() <= DEPTH_TOLERANCE * b.0.abs().max(1.0));
        sheets.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        ((opaque, sheets.into_iter().map(|sheet| sheet.1).collect()), work)
    }

    fn label_of(&mut self, half: u32) -> (u32, u32) {
        match self.face(self.cycle_of[half as usize]) {
            Some(face) => (face, self.cycles[face as usize].label),
            None => (NONE, 0),
        }
    }

    fn key(&mut self, half: u32, layer: u32) -> (u32, Option<u32>) {
        let (face, label) = self.label_of(half);
        let (opaque, sheets) = &self.labels[label as usize];
        (face, if layer == 0 { *opaque } else { sheets.get(layer as usize - 1).copied() })
    }

    fn keep(&mut self, index: usize) -> usize {
        if index == self.edges.len() {
            self.layers = 1 + self.labels.iter().map(|label| label.1.len()).max().unwrap_or(0);
            self.start_layer(0);
            return self.cycles.len();
        }
        if self.label_of(2 * index as u32).1 != self.label_of(2 * index as u32 + 1).1 {
            let [u, v] = self.edges[index];
            for (from, to) in [(u, v), (v, u)] {
                let (degree, ends) = &mut self.neighbours[from as usize];
                if *degree < 2 {
                    ends[*degree as usize] = to;
                }
                *degree += 1;
            }
        }
        self.phase = Phase::Keep(index + 1);
        1
    }

    fn start_layer(&mut self, layer: u32) {
        self.components = (0..self.cycles.len() as u32).collect();
        self.visited = vec![false; 2 * self.edges.len()];
        self.phase = Phase::Join(layer, 0);
    }

    fn root(&mut self, mut face: u32) -> u32 {
        while self.components[face as usize] != face {
            let up = self.components[self.components[face as usize] as usize];
            self.components[face as usize] = up;
            face = up;
        }
        face
    }

    fn join(&mut self, layer: u32, index: usize) -> usize {
        if index == self.edges.len() {
            self.phase = Phase::Outline(layer, 0);
            return 1;
        }
        let [left, right] = [0, 1].map(|side| self.key(2 * index as u32 + side, layer));
        if left.1.is_some() && left.1 == right.1 {
            let [a, b] = [self.root(left.0), self.root(right.0)];
            self.components[a.max(b) as usize] = a.min(b);
        }
        self.phase = Phase::Join(layer, index + 1);
        1
    }

    fn outline(&mut self, layer: u32, index: usize) -> usize {
        if index == self.visited.len() {
            self.publish(layer);
            if (layer as usize + 1) < self.layers {
                self.start_layer(layer + 1);
            } else {
                self.phase = Phase::Done;
            }
            return self.regions.len() + 1;
        }
        self.phase = Phase::Outline(layer, index + 1);
        let (face, paint) = self.key(index as u32, layer);
        if self.visited[index] || paint.is_none() || self.key(index as u32 ^ 1, layer).1 == paint {
            return 1;
        }
        let mut walk = Vec::new();
        let mut half = index as u32;
        let mut work = 1;
        loop {
            self.visited[half as usize] = true;
            walk.push(self.tail(half) as u32);
            let mut next = self.next(half);
            while self.key(next ^ 1, layer).1 == paint {
                next = self.next(next ^ 1);
                work += 1;
            }
            half = next;
            work += 1;
            if half == index as u32 {
                break;
            }
        }
        let component = self.root(face);
        let mut stack: Vec<u32> = Vec::new();
        let mut seen = HashMap::new();
        for vertex in walk.into_iter().chain([NONE]) {
            let vertex = if vertex == NONE { stack[0] } else { vertex };
            if let Some(&start) = seen.get(&vertex) {
                let part: Vec<u32> = stack.drain(start + 1..).collect();
                for inner in &part {
                    seen.remove(inner);
                }
                self.close_loop(component, std::iter::once(vertex).chain(part));
            } else {
                seen.insert(vertex, stack.len());
                stack.push(vertex);
            }
        }
        work
    }

    fn close_loop(&mut self, component: u32, vertices: impl Iterator<Item = u32>) {
        let mut points: Vec<Pixel> = vertices
            .filter(|&vertex| {
                let (degree, ends) = self.neighbours[vertex as usize];
                if degree != 2 {
                    return true;
                }
                let at = self.vertices[vertex as usize];
                let [a, b] = ends.map(|end| [self.vertices[end as usize][0] - at[0], self.vertices[end as usize][1] - at[1]]);
                a[0] * b[1] != a[1] * b[0]
            })
            .map(|vertex| self.vertices[vertex as usize])
            .collect();
        if points.len() < 3 {
            return;
        }
        let first = (0..points.len()).min_by_key(|&index| points[index]).expect("loop vertex");
        points.rotate_left(first);
        self.loops.entry(component).or_default().push(points);
    }

    fn publish(&mut self, layer: u32) {
        for (component, mut loops) in std::mem::take(&mut self.loops) {
            loops.sort_by_cached_key(|points| (area(points) < 0, points.clone()));
            let label = &self.labels[self.cycles[component as usize].label as usize];
            let paint = if layer == 0 { label.0 } else { label.1.get(layer as usize - 1).copied() };
            self.regions.push((layer, paint.expect("painted component"), loops));
        }
    }

    fn finish(&mut self) -> Vec<Region> {
        let mut regions = std::mem::take(&mut self.regions);
        regions.sort_unstable();
        regions
            .into_iter()
            .map(|(layer, paint, loops)| Region {
                layer,
                paint,
                loops: loops.into_iter().map(|points| points.into_iter().map(|point| point.map(|value| value as f64 / SCALE)).collect()).collect(),
            })
            .collect()
    }

    /// 🧹️ Releases retained geometry in bounded parts, also after cancellation.
    pub fn close_step(&mut self) -> bool {
        self.phase = Phase::Done;
        if !self.opaque.close_step() || !self.translucent.close_step() {
            return false;
        }
        macro_rules! retire {
            ($($field:ident),*) => {$(
                if !self.$field.is_empty() {
                    self.$field.truncate(self.$field.len().saturating_sub(STEP_WORK));
                    return false;
                }
            )*};
        }
        retire!(segment_cells, vertex_cells, edge_cells, stars, segments, stamps, cover, vertices, edges, positions, cycle_of, cycles, neighbours, components, visited, regions);
        self.vertex_ids = HashMap::new();
        self.edge_ids = HashSet::new();
        self.loops = HashMap::new();
        true
    }

    pub fn is_empty(&self) -> bool {
        self.segments.is_empty() && self.opaque.surfaces.is_empty() && self.translucent.surfaces.is_empty() && self.regions.is_empty()
    }
}

fn area(points: &[Pixel]) -> i128 {
    let origin = points[0];
    (0..points.len())
        .map(|index| {
            let [a, b] = [points[index], points[(index + 1) % points.len()]];
            i128::from((a[0] - origin[0]) * (b[1] - origin[1]) - (a[1] - origin[1]) * (b[0] - origin[0]))
        })
        .sum()
}

/// 🔀️ Hot pixel of a proper crossing; touching and overlapping ends are hot pixels already.
fn crossing([a, b]: [Pixel; 2], [c, d]: [Pixel; 2]) -> Option<Pixel> {
    let cross = |u: Pixel, v: Pixel, p: Pixel| (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0]);
    let [first, second] = [cross(c, d, a), cross(c, d, b)];
    if first.signum() * second.signum() >= 0 || cross(a, b, c).signum() * cross(a, b, d).signum() >= 0 {
        return None;
    }
    let mut numerator = i128::from(first);
    let mut denominator = i128::from(first) - i128::from(second);
    if denominator < 0 {
        (numerator, denominator) = (-numerator, -denominator);
    }
    Some([0, 1].map(|axis| {
        let exact = i128::from(a[axis]) * denominator + numerator * i128::from(b[axis] - a[axis]);
        (2 * exact + denominator).div_euclid(2 * denominator) as i64
    }))
}

/// 🔥️ Whether a segment meets the half-open unit square around a grid point.
fn touches([a, b]: [Pixel; 2], pixel: Pixel) -> bool {
    let mut low = (0, 1, false);
    let mut high = (1, 1, false);
    for axis in 0..2 {
        let from = 2 * a[axis];
        let delta = 2 * (b[axis] - a[axis]);
        let [min, max] = [2 * pixel[axis] - 1, 2 * pixel[axis] + 1];
        if delta == 0 {
            if from < min || from >= max {
                return false;
            }
            continue;
        }
        let (enter, leave, length) = if delta > 0 { (min - from, max - from, delta) } else { (from - max, from - min, -delta) };
        let [enter_open, leave_open] = [delta < 0, delta > 0];
        let later = (enter * low.1).cmp(&(low.0 * length));
        if later.is_gt() || (later.is_eq() && enter_open) {
            low = (enter, length, enter_open);
        }
        let sooner = (leave * high.1).cmp(&(high.0 * length));
        if sooner.is_lt() || (sooner.is_eq() && leave_open) {
            high = (leave, length, leave_open);
        }
    }
    let order = (low.0 * high.1).cmp(&(high.0 * low.1));
    order.is_lt() || (order.is_eq() && !low.2 && !high.2)
}

#[cfg(test)]
#[path = "../🧪️tests/🗺️regions/🦀️.rs"]
mod tests;
