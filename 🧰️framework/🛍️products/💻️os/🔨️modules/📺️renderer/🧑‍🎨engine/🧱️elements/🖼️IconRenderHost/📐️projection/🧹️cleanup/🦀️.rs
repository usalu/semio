//! 🧹️ Bounded cleanup of classified projected segments into deterministic polylines.

use std::{cmp::{Ordering, Reverse}, collections::BinaryHeap};

use super::hash::Map;

const SCALE: f64 = 1024.0;
const COORDINATE_LIMIT: f64 = 1_048_576.0;
const WELD: i64 = 2;
const WELD_SQUARED: f64 = 4.0;
const SIMPLIFY: f64 = 1.415;
const SMOOTH_COSINE: f64 = -0.866_025_403_784_438_6;
const HIGH_DEGREE: usize = 64;
const BUDGET: usize = 2048;
const NONE: u32 = u32::MAX;
const PHASES: f64 = 24.0;

type Point = [i64; 2];

/// 🥇️ Line class in falling priority: a later class keeps only what no earlier class covers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    Section,
    #[default]
    Outline,
    Visible,
    Hidden,
}

/// 🎛️ Sizes in projected pixels below which runs heal and isolated fragments vanish.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    pub healing_length: f64,
    /// 🫧️ Diagonal of the bounding box below which connected lines are one dot that says nothing, however long they wind.
    pub minimum_extent: f64,
    /// 👻️ Whether hidden lines are drawn; otherwise only those near enough to heal other lines are cleaned.
    pub hidden: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { healing_length: 0.0, minimum_extent: 0.0, hidden: true }
    }
}

/// 〰️ One cleaned chain; a closed chain does not repeat its first point.
#[derive(Clone, Debug, PartialEq)]
pub struct Polyline {
    pub class: Class,
    pub source: u32,
    pub points: Vec<[f64; 2]>,
    pub closed: bool,
}

/// 👣️ Result of one bounded unit of cleanup work.
#[derive(Debug, PartialEq)]
pub enum Step {
    Pending,
    Polyline(Polyline),
    Complete,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Phase {
    #[default]
    Collect,
    SortPoints,
    Weld,
    Touch,
    Cull,
    GridCount,
    GridPrefix,
    GridFill,
    Split,
    SortPieces,
    Unique,
    Union,
    Measure,
    Compact,
    Degree,
    Prefix,
    Fill,
    PairCarriers,
    Heal,
    PairChains,
    Chain,
    SortChains,
    Emit,
    Done,
}

#[derive(Default)]
struct Sorter<T> {
    spare: Vec<T>,
    width: usize,
    chunk: usize,
    left: usize,
    right: usize,
    low: usize,
}

impl<T: Copy> Sorter<T> {
    fn step(&mut self, data: &mut Vec<T>, compare: impl Fn(&T, &T) -> Ordering) -> bool {
        let length = data.len();
        if self.chunk < length {
            let end = (self.chunk + BUDGET).min(length);
            data[self.chunk..end].sort_unstable_by(&compare);
            self.chunk = end;
            self.width = BUDGET;
            return false;
        }
        if self.width == 0 || self.width >= length {
            *self = Self { spare: Vec::new(), width: 0, chunk: 0, left: 0, right: 0, low: 0 };
            return true;
        }
        for _ in 0..BUDGET * 2 {
            let middle = (self.low + self.width).min(length);
            let high = (self.low + 2 * self.width).min(length);
            if self.spare.len() == self.low {
                self.left = self.low;
                self.right = middle;
            }
            let take_left = self.left < middle && (self.right >= high || compare(&data[self.left], &data[self.right]) != Ordering::Greater);
            let index = if take_left { &mut self.left } else { &mut self.right };
            self.spare.push(data[*index]);
            *index += 1;
            if self.spare.len() == high {
                self.low = high;
                if high == length {
                    std::mem::swap(data, &mut self.spare);
                    self.spare.clear();
                    self.low = 0;
                    self.width *= 2;
                    break;
                }
            }
        }
        false
    }
}

#[derive(Default)]
struct Csr {
    starts: Vec<u32>,
    items: Vec<u32>,
    total: u32,
}

impl Csr {
    fn new(keys: usize, items: usize) -> Self {
        Self { starts: vec![0; keys + 1], items: vec![0; items], total: 0 }
    }

    fn count(&mut self, key: usize) { self.starts[key] += 1; }

    fn prefix(&mut self, key: usize) {
        self.total += self.starts[key];
        self.starts[key] = self.total;
    }

    fn fill(&mut self, key: usize, item: u32) {
        self.starts[key] -= 1;
        self.items[self.starts[key] as usize] = item;
    }

    fn of(&self, key: usize) -> &[u32] { &self.items[self.starts[key] as usize..self.starts[key + 1] as usize] }
}

#[derive(Clone, Copy, Default)]
struct Edge {
    ends: [u32; 2],
    class: Class,
    source: u32,
}

#[derive(Default)]
struct Walk {
    scan: usize,
    cycles: bool,
    cursor: u32,
    start: u32,
    closed: bool,
    visited: Vec<bool>,
    halves: Vec<u32>,
}

impl Walk {
    fn new(edges: usize) -> Self {
        Self { cursor: NONE, start: NONE, visited: vec![false; edges], ..Self::default() }
    }

    fn step(&mut self, partner: &[u32]) -> Option<bool> {
        for _ in 0..BUDGET {
            if self.cursor != NONE {
                let half = self.cursor;
                self.visited[half as usize >> 1] = true;
                self.halves.push(half);
                let next = partner[half as usize ^ 1];
                self.cursor = if next == NONE || self.visited[next as usize >> 1] { NONE } else { next };
                if self.cursor == NONE {
                    self.closed = next == self.start;
                    return Some(true);
                }
                continue;
            }
            if self.scan == partner.len() {
                if self.cycles {
                    return None;
                }
                self.cycles = true;
                self.scan = 0;
                continue;
            }
            let half = self.scan;
            self.scan += 1;
            if !self.visited[half >> 1] && (self.cycles || partner[half] == NONE) {
                self.cursor = half as u32;
                self.start = half as u32;
                self.halves.clear();
            }
        }
        Some(false)
    }
}

#[derive(Default)]
struct Chain {
    class: Class,
    source: u32,
    points: Vec<Point>,
    closed: bool,
}

/// 🧼️ Turns classified segment soup into merged, healed and chained polylines in bounded steps.
///
/// Endpoints snap to a 1/1024 px grid and endpoints at most two cells apart weld. A segment passes through
/// every welded vertex within two cells of its carrier line, so overlaps become identical edges.
#[derive(Default)]
pub struct Cleanup {
    options: Options,
    phase: Phase,
    cursor: usize,
    tags: Vec<(Class, u32)>,
    entries: Vec<(Point, u32)>,
    entry_sort: Sorter<(Point, u32)>,
    ends: Vec<u32>,
    /// 🤏️ Vertices at which a line ends that is not hidden.
    touched: Vec<bool>,
    vertices: Vec<Point>,
    welded: Map<Point, Vec<u32>>,
    last: Option<(Point, u32)>,
    bounds: [Point; 2],
    cell: i64,
    columns: i64,
    grid: Csr,
    pieces: Vec<Edge>,
    piece_sort: Sorter<Edge>,
    hits: Vec<(f64, u32)>,
    edges: Vec<Edge>,
    parents: Vec<u32>,
    /// 📦️ Lowest and highest corner of every vertex, then of everything connected to its root.
    boxes: Vec<[Point; 2]>,
    adjacency: Csr,
    partner: Vec<u32>,
    walk: Walk,
    chains: Vec<Chain>,
    order: Vec<u32>,
    order_sort: Sorter<u32>,
}

impl Cleanup {
    pub fn new(options: Options) -> Self {
        Self { options, ..Self::default() }
    }

    /// 📥️ Adds one segment; rejects degenerate, non-finite or out-of-range input and input after the first step.
    pub fn insert(&mut self, points: [[f64; 2]; 2], class: Class, source: u32) -> bool {
        if self.phase != Phase::Collect || points.iter().flatten().any(|value| value.is_nan() || value.abs() > COORDINATE_LIMIT) {
            return false;
        }
        let [a, b] = points.map(|point| point.map(|value| (value * SCALE + 0.5).floor() as i64));
        if a == b {
            return false;
        }
        let slot = self.entries.len() as u32;
        self.entries.push((a, slot));
        self.entries.push((b, slot + 1));
        self.tags.push((class, source));
        true
    }

    /// ⏳️ Completed fraction of the pipeline, monotone across steps.
    pub fn progress(&self) -> f64 {
        self.phase as usize as f64 / (PHASES - 1.0)
    }

    /// 👟️ Performs one bounded unit of work.
    pub fn step(&mut self) -> Step {
        match self.phase {
            Phase::Collect => {
                self.ends = vec![0; self.entries.len()];
                self.advance();
            }
            Phase::SortPoints => {
                if self.entry_sort.step(&mut self.entries, Ord::cmp) {
                    self.advance();
                }
            }
            Phase::Weld => self.weld(),
            Phase::Touch => self.each(self.culled(), |owner, segment| {
                if owner.tags[segment].0 != Class::Hidden {
                    for end in 2 * segment..2 * segment + 2 {
                        let vertex = owner.ends[end] as usize;
                        owner.touched[vertex] = true;
                    }
                }
            }),
            Phase::Cull => self.each(self.culled(), Self::cull),
            Phase::GridCount => self.each(self.vertices.len(), |owner, vertex| {
                let key = owner.key(owner.vertices[vertex]);
                owner.grid.count(key);
            }),
            Phase::GridPrefix => self.each(self.grid.starts.len(), |owner, key| owner.grid.prefix(key)),
            Phase::GridFill => self.each(self.vertices.len(), |owner, vertex| {
                let key = owner.key(owner.vertices[vertex]);
                owner.grid.fill(key, vertex as u32);
            }),
            Phase::Split => self.split(),
            Phase::SortPieces => {
                if self.piece_sort.step(&mut self.pieces, |a, b| (a.ends, a.class, a.source).cmp(&(b.ends, b.class, b.source))) {
                    self.advance();
                }
            }
            Phase::Unique => {
                self.each(self.pieces.len(), |owner, index| {
                    let piece = owner.pieces[index];
                    if owner.edges.last().is_none_or(|edge| edge.ends != piece.ends) {
                        owner.edges.push(piece);
                    }
                });
                if self.phase != Phase::Unique {
                    self.parents = (0..self.vertices.len() as u32).collect();
                    self.boxes = self.vertices.iter().map(|&vertex| [vertex; 2]).collect();
                }
            }
            Phase::Union => self.each(self.edges.len(), |owner, index| {
                let [a, b] = owner.edges[index].ends.map(|vertex| owner.root(vertex));
                owner.parents[a.max(b) as usize] = a.min(b);
            }),
            Phase::Measure => {
                self.each(self.vertices.len(), |owner, vertex| {
                    let root = owner.root(vertex as u32) as usize;
                    owner.enclose(root, vertex);
                });
                if self.phase != Phase::Measure {
                    self.pieces.clear();
                }
            }
            Phase::Compact => {
                self.each(self.edges.len(), |owner, index| {
                    let edge = owner.edges[index];
                    let root = owner.root(edge.ends[0]) as usize;
                    if owner.extent(root) >= owner.options.minimum_extent {
                        owner.pieces.push(edge);
                    }
                });
                if self.phase != Phase::Compact {
                    self.edges = std::mem::take(&mut self.pieces);
                    self.adjacency = Csr::new(self.vertices.len(), self.edges.len() * 2);
                }
            }
            Phase::Degree => self.each(self.edges.len() * 2, |owner, half| {
                let vertex = owner.vertex(half as u32);
                owner.adjacency.count(vertex);
            }),
            Phase::Prefix => self.each(self.adjacency.starts.len(), |owner, key| owner.adjacency.prefix(key)),
            Phase::Fill => {
                self.each(self.edges.len() * 2, |owner, index| {
                    let half = (owner.edges.len() * 2 - 1 - index) as u32;
                    let vertex = owner.vertex(half);
                    owner.adjacency.fill(vertex, half);
                });
                if self.phase != Phase::Fill {
                    self.partner = vec![NONE; self.edges.len() * 2];
                }
            }
            Phase::PairCarriers => {
                self.each(self.vertices.len(), |owner, vertex| {
                    let halves = owner.adjacency.of(vertex).to_vec();
                    owner.pair(&halves, SMOOTH_COSINE);
                });
                if self.phase != Phase::PairCarriers {
                    self.walk = Walk::new(self.edges.len());
                }
            }
            Phase::Heal => match self.walk.step(&self.partner) {
                Some(true) => self.heal(),
                Some(false) => {}
                None => {
                    self.partner.fill(NONE);
                    self.advance();
                }
            },
            Phase::PairChains => {
                self.each(self.vertices.len(), |owner, vertex| {
                    let mut halves = owner.adjacency.of(vertex).to_vec();
                    let group = |half: &u32| {
                        let edge = owner.edges[*half as usize >> 1];
                        (edge.class, edge.source)
                    };
                    halves.sort_by_key(group);
                    let groups: Vec<Vec<u32>> = halves.chunk_by(|a, b| group(a) == group(b)).map(<[u32]>::to_vec).collect();
                    for group in groups {
                        owner.pair(&group, f64::INFINITY);
                    }
                });
                if self.phase != Phase::PairChains {
                    self.walk = Walk::new(self.edges.len());
                }
            }
            Phase::Chain => match self.walk.step(&self.partner) {
                Some(true) => self.chain(),
                Some(false) => {}
                None => {
                    self.order = (0..self.chains.len() as u32).collect();
                    self.advance();
                }
            },
            Phase::SortChains => {
                let chains = &self.chains;
                if self.order_sort.step(&mut self.order, |a, b| {
                    let [a, b] = [a, b].map(|&index| &chains[index as usize]);
                    (a.class, a.source, &a.points, a.closed).cmp(&(b.class, b.source, &b.points, b.closed))
                }) {
                    self.advance();
                }
            }
            Phase::Emit => {
                if let Some(&index) = self.order.get(self.cursor) {
                    self.cursor += 1;
                    let chain = std::mem::take(&mut self.chains[index as usize]);
                    return Step::Polyline(Polyline {
                        class: chain.class,
                        source: chain.source,
                        points: chain.points.iter().map(|point| point.map(|value| value as f64 / SCALE)).collect(),
                        closed: chain.closed,
                    });
                }
                self.advance();
            }
            Phase::Done => return Step::Complete,
        }
        Step::Pending
    }

    /// 🚪️ Releases retained storage in bounded steps; returns true once empty. Also cancels unfinished work.
    pub fn close_step(&mut self) -> bool {
        self.phase = Phase::Done;
        if !self.chains.is_empty() {
            self.chains.truncate(self.chains.len().saturating_sub(BUDGET));
            return false;
        }
        if !self.welded.is_empty() {
            let keys: Vec<Point> = self.welded.keys().take(BUDGET).copied().collect();
            for key in keys {
                self.welded.remove(&key);
            }
            return false;
        }
        macro_rules! release {
            ($($field:expr),*) => {
                $(if $field.capacity() != 0 {
                    $field = Default::default();
                    return false;
                })*
            };
        }
        release!(self.welded, self.chains, self.tags, self.entries, self.entry_sort.spare, self.ends, self.touched, self.vertices, self.grid.starts, self.grid.items);
        release!(self.pieces, self.piece_sort.spare, self.hits, self.edges, self.parents, self.boxes, self.adjacency.starts, self.adjacency.items);
        release!(self.partner, self.walk.visited, self.walk.halves, self.order, self.order_sort.spare);
        true
    }

    fn advance(&mut self) {
        self.cursor = 0;
        self.phase = match self.phase {
            Phase::Collect => Phase::SortPoints,
            Phase::SortPoints => Phase::Weld,
            Phase::Weld => Phase::Touch,
            Phase::Touch => Phase::Cull,
            Phase::Cull => Phase::GridCount,
            Phase::GridCount => Phase::GridPrefix,
            Phase::GridPrefix => Phase::GridFill,
            Phase::GridFill => Phase::Split,
            Phase::Split => Phase::SortPieces,
            Phase::SortPieces => Phase::Unique,
            Phase::Unique => Phase::Union,
            Phase::Union => Phase::Measure,
            Phase::Measure => Phase::Compact,
            Phase::Compact => Phase::Degree,
            Phase::Degree => Phase::Prefix,
            Phase::Prefix => Phase::Fill,
            Phase::Fill => Phase::PairCarriers,
            Phase::PairCarriers => Phase::Heal,
            Phase::Heal => Phase::PairChains,
            Phase::PairChains => Phase::Chain,
            Phase::Chain => Phase::SortChains,
            Phase::SortChains => Phase::Emit,
            Phase::Emit | Phase::Done => Phase::Done,
        };
    }

    fn each(&mut self, length: usize, mut work: impl FnMut(&mut Self, usize)) {
        let end = (self.cursor + BUDGET).min(length);
        for index in self.cursor..end {
            work(self, index);
        }
        self.cursor = end;
        if end == length {
            self.advance();
        }
    }

    fn weld(&mut self) {
        self.each(self.entries.len(), |owner, index| {
            let (point, slot) = owner.entries[index];
            if let Some((previous, vertex)) = owner.last {
                if previous == point {
                    owner.ends[slot as usize] = vertex;
                    return;
                }
            }
            let mut found = NONE;
            for x in (point[0] - WELD) >> 2..=(point[0] + WELD) >> 2 {
                for y in (point[1] - WELD) >> 2..=(point[1] + WELD) >> 2 {
                    for &vertex in owner.welded.get(&[x, y]).into_iter().flatten() {
                        if vertex < found && squared(sub(owner.vertices[vertex as usize], point)) <= WELD_SQUARED {
                            found = vertex;
                        }
                    }
                }
            }
            if found == NONE {
                found = owner.vertices.len() as u32;
                owner.vertices.push(point);
                owner.welded.entry(point.map(|value| value >> 2)).or_default().push(found);
                if found == 0 {
                    owner.bounds = [point; 2];
                }
                let [low, high] = owner.bounds;
                owner.bounds = [[low[0].min(point[0]), low[1].min(point[1])], [high[0].max(point[0]), high[1].max(point[1])]];
            }
            owner.last = Some((point, found));
            owner.ends[slot as usize] = found;
        });
        if self.phase != Phase::Weld {
            self.touched = vec![false; self.vertices.len()];
            let count = self.vertices.len().max(1) as i64;
            let extent = [0, 1].map(|axis| (self.bounds[1][axis] - self.bounds[0][axis]).max(0) + 1);
            self.cell = (((extent[0] as f64 * extent[1] as f64) / count as f64).sqrt().ceil() as i64).max(64);
            while (extent[0] / self.cell + 1) * (extent[1] / self.cell + 1) > 4 * count + 1024 {
                self.cell *= 2;
            }
            self.columns = extent[0] / self.cell + 1;
            self.grid = Csr::new((self.columns * (extent[1] / self.cell + 1)) as usize, self.vertices.len());
        }
    }

    /// 🪓️ How many segments take part in the search for hidden ones that no other line needs.
    fn culled(&self) -> usize {
        if self.options.hidden { 0 } else { self.tags.len() }
    }

    /// ✂️ Collapses a hidden segment that neither meets another line nor is short enough to lie in a gap to heal.
    fn cull(&mut self, segment: usize) {
        let ends = [self.ends[2 * segment], self.ends[2 * segment + 1]];
        if self.tags[segment].0 != Class::Hidden || ends.iter().any(|&end| self.touched[end as usize]) {
            return;
        }
        let [a, b] = ends.map(|end| self.vertices[end as usize]);
        if squared(sub(b, a)).sqrt() >= self.options.healing_length * SCALE {
            self.ends[2 * segment + 1] = ends[0];
        }
    }

    fn key(&self, point: Point) -> usize {
        let [x, y] = [0, 1].map(|axis| (point[axis] - self.bounds[0][axis]) / self.cell);
        (y * self.columns + x) as usize
    }

    fn split(&mut self) {
        let mut work = 0;
        while work < BUDGET && self.cursor < self.tags.len() {
            let ends = [self.ends[2 * self.cursor], self.ends[2 * self.cursor + 1]];
            let (class, source) = self.tags[self.cursor];
            self.cursor += 1;
            work += 1;
            if ends[0] == ends[1] {
                continue;
            }
            let [a, b] = ends.map(|vertex| self.vertices[vertex as usize]);
            let direction = sub(b, a);
            let square = squared(direction);
            let limit = WELD_SQUARED * square;
            let major = usize::from((b[1] - a[1]).abs() > (b[0] - a[0]).abs());
            let minor = 1 - major;
            let (from, to) = if a[major] <= b[major] { (a, b) } else { (b, a) };
            let slope = (to[minor] - from[minor]) as f64 / (to[major] - from[major]) as f64;
            let origin = self.bounds[0];
            let size = [self.columns, (self.grid.starts.len() as i64 - 1) / self.columns];
            let cell_of = |value: i64, axis: usize| (value - origin[axis]).div_euclid(self.cell).clamp(0, size[axis] - 1);
            self.hits.clear();
            for column in cell_of(from[major] - WELD, major)..=cell_of(to[major] + WELD, major) {
                let low = (origin[major] + column * self.cell - WELD).max(from[major]);
                let high = (origin[major] + (column + 1) * self.cell + WELD).min(to[major]);
                let at = [low, high].map(|value| from[minor] as f64 + slope * (value - from[major]) as f64);
                let first = cell_of(at[0].min(at[1]).floor() as i64 - 2 * WELD, minor);
                let last = cell_of(at[0].max(at[1]).ceil() as i64 + 2 * WELD, minor);
                for row in first..=last {
                    let (x, y) = if major == 0 { (column, row) } else { (row, column) };
                    for &vertex in self.grid.of((y * self.columns + x) as usize) {
                        work += 1;
                        if vertex == ends[0] || vertex == ends[1] {
                            continue;
                        }
                        let offset = sub(self.vertices[vertex as usize], a);
                        let along = dot(offset, direction);
                        let across = cross(direction, offset);
                        if along > 0.0 && along < square && across * across <= limit {
                            self.hits.push((along, vertex));
                        }
                    }
                    work += 1;
                }
            }
            self.hits.sort_unstable_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
            let mut previous = ends[0];
            for index in 0..=self.hits.len() {
                let next = self.hits.get(index).map_or(ends[1], |hit| hit.1);
                self.pieces.push(Edge { ends: [previous.min(next), previous.max(next)], class, source });
                previous = next;
            }
        }
        if self.cursor == self.tags.len() {
            self.advance();
        }
    }

    fn root(&mut self, mut vertex: u32) -> u32 {
        while self.parents[vertex as usize] != vertex {
            self.parents[vertex as usize] = self.parents[self.parents[vertex as usize] as usize];
            vertex = self.parents[vertex as usize];
        }
        vertex
    }

    fn enclose(&mut self, root: usize, vertex: usize) {
        let [low, high] = self.boxes[vertex];
        let into = &mut self.boxes[root];
        *into = [[into[0][0].min(low[0]), into[0][1].min(low[1])], [into[1][0].max(high[0]), into[1][1].max(high[1])]];
    }

    fn extent(&self, root: usize) -> f64 {
        let [low, high] = self.boxes[root];
        squared(sub(high, low)).sqrt() / SCALE
    }

    fn length(&self, edge: Edge) -> f64 {
        let [a, b] = edge.ends.map(|vertex| self.vertices[vertex as usize]);
        squared(sub(b, a)).sqrt() / SCALE
    }

    fn vertex(&self, half: u32) -> usize {
        self.edges[half as usize >> 1].ends[half as usize & 1] as usize
    }

    fn direction(&self, half: u32) -> Point {
        sub(self.vertices[self.vertex(half ^ 1)], self.vertices[self.vertex(half)])
    }

    fn pair(&mut self, halves: &[u32], limit: f64) {
        if halves.len() < 2 {
            return;
        }
        let directions: Vec<Point> = halves.iter().map(|&half| self.direction(half)).collect();
        let score = |i: usize, j: usize| dot(directions[i], directions[j]) / (squared(directions[i]) * squared(directions[j])).sqrt();
        let mut candidates = Vec::new();
        if halves.len() <= HIGH_DEGREE {
            for i in 0..halves.len() {
                for j in i + 1..halves.len() {
                    candidates.push((score(i, j), i, j));
                }
            }
        } else {
            let mut around: Vec<usize> = (0..halves.len()).collect();
            around.sort_by(|&i, &j| turn(directions[i]).total_cmp(&turn(directions[j])).then(i.cmp(&j)));
            let half = around.len() / 2;
            for index in 0..half {
                let (i, j) = (around[index], around[index + half]);
                candidates.push((score(i, j), i.min(j), i.max(j)));
            }
        }
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        for (score, i, j) in candidates {
            let (a, b) = (halves[i] as usize, halves[j] as usize);
            if score <= limit && self.partner[a] == NONE && self.partner[b] == NONE {
                self.partner[a] = halves[j];
                self.partner[b] = halves[i];
            }
        }
    }

    fn heal(&mut self) {
        let halves = &self.walk.halves;
        let count = halves.len();
        let mut runs: Vec<Run> = Vec::new();
        for (index, &half) in halves.iter().enumerate() {
            let edge = self.edges[half as usize >> 1];
            let length = self.length(edge);
            match runs.last_mut() {
                Some(run) if run.class == edge.class => {
                    run.count += 1;
                    run.length += length;
                }
                _ => runs.push(Run { class: edge.class, length, start: index, count: 1, previous: NONE, next: NONE, version: 0 }),
            }
        }
        if self.walk.closed && runs.len() > 1 && runs[0].class == runs[runs.len() - 1].class {
            let tail = runs.pop().expect("more than one run");
            runs[0].start = tail.start;
            runs[0].count += tail.count;
            runs[0].length += tail.length;
        }
        let total = runs.len();
        if total < 2 {
            return;
        }
        let healing = self.options.healing_length;
        let mut queue = BinaryHeap::new();
        for (index, run) in runs.iter_mut().enumerate() {
            run.previous = if index > 0 { index as u32 - 1 } else if self.walk.closed { total as u32 - 1 } else { NONE };
            run.next = if index + 1 < total { index as u32 + 1 } else if self.walk.closed { 0 } else { NONE };
            if run.length < healing {
                queue.push(Reverse((run.length.to_bits(), Reverse(run.class), index, 0)));
            }
        }
        while let Some(Reverse((_, _, index, version))) = queue.pop() {
            let run = runs[index];
            if run.version != version || run.previous == NONE || run.next == NONE {
                continue;
            }
            let (before, after) = (run.previous as usize, run.next as usize);
            let class = runs[before].class;
            if runs[after].class != class || class == run.class {
                continue;
            }
            for offset in 0..run.count {
                self.edges[self.walk.halves[(run.start + offset) % count] as usize >> 1].class = class;
            }
            runs[index].version = NONE;
            runs[before].count += run.count;
            runs[before].length += run.length;
            if after == before {
                runs[before].previous = NONE;
                runs[before].next = NONE;
            } else {
                let tail = runs[after];
                runs[after].version = NONE;
                runs[before].count += tail.count;
                runs[before].length += tail.length;
                runs[before].next = if tail.next == before as u32 { NONE } else { tail.next };
                if tail.next == before as u32 {
                    runs[before].previous = NONE;
                } else if tail.next != NONE {
                    runs[tail.next as usize].previous = before as u32;
                }
            }
            runs[before].version += 1;
            if runs[before].length < healing {
                queue.push(Reverse((runs[before].length.to_bits(), Reverse(class), before, runs[before].version)));
            }
        }
    }

    fn chain(&mut self) {
        let halves = &self.walk.halves;
        let edge = self.edges[halves[0] as usize >> 1];
        let mut points: Vec<Point> = halves.iter().map(|&half| self.vertices[self.vertex(half)]).collect();
        let closed = self.walk.closed;
        if closed {
            let low = *points.iter().min().expect("chain has a vertex");
            let anchor = (0..points.len())
                .max_by(|&i, &j| squared(sub(points[i], low)).total_cmp(&squared(sub(points[j], low))).then_with(|| points[j].cmp(&points[i])))
                .expect("chain has a vertex");
            points.rotate_left(anchor);
            points.push(points[0]);
        } else {
            points.push(self.vertices[self.vertex(halves[halves.len() - 1] ^ 1)]);
        }
        let mut points = simplify(&points);
        if closed {
            points.pop();
            points = canonical_loop(&points);
        } else if points.iter().rev().lt(points.iter()) {
            points.reverse();
        }
        self.chains.push(Chain { class: edge.class, source: edge.source, points, closed });
    }
}

#[derive(Clone, Copy)]
struct Run {
    class: Class,
    length: f64,
    start: usize,
    count: usize,
    previous: u32,
    next: u32,
    version: u32,
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

fn dot(a: Point, b: Point) -> f64 {
    a[0] as f64 * b[0] as f64 + a[1] as f64 * b[1] as f64
}

fn cross(a: Point, b: Point) -> f64 {
    a[0] as f64 * b[1] as f64 - a[1] as f64 * b[0] as f64
}

fn squared(a: Point) -> f64 {
    dot(a, a)
}

fn turn(direction: Point) -> f64 {
    let ratio = direction[0] as f64 / (direction[0].abs() + direction[1].abs()) as f64;
    if direction[1] >= 0 { 1.0 - ratio } else { 3.0 + ratio }
}

fn simplify(points: &[Point]) -> Vec<Point> {
    let mut kept = vec![points[0]];
    let mut anchor = points[0];
    let mut window: Option<[[f64; 2]; 2]> = None;
    let mut previous = [0, 0];
    for index in 1..points.len() {
        let mut offset = sub(points[index], anchor);
        if let Some([low, high]) = window {
            let [x, y] = offset.map(|value| value as f64);
            let inside = low[0] * y - low[1] * x >= 0.0 && x * high[1] - y * high[0] >= 0.0;
            if !(inside && squared(offset) > squared(previous) && dot(offset, previous) > 0.0) {
                anchor = points[index - 1];
                kept.push(anchor);
                window = None;
                offset = sub(points[index], anchor);
            }
        }
        let distance = squared(offset);
        if distance > SIMPLIFY * SIMPLIFY {
            let [x, y] = offset.map(|value| value as f64);
            let reach = (distance - SIMPLIFY * SIMPLIFY).sqrt();
            let bounds = [[x * reach + y * SIMPLIFY, y * reach - x * SIMPLIFY], [x * reach - y * SIMPLIFY, y * reach + x * SIMPLIFY]];
            window = Some(match window {
                None => bounds,
                Some([low, high]) => [
                    if low[0] * bounds[0][1] - low[1] * bounds[0][0] > 0.0 { bounds[0] } else { low },
                    if high[0] * bounds[1][1] - high[1] * bounds[1][0] < 0.0 { bounds[1] } else { high },
                ],
            });
        }
        previous = offset;
    }
    kept.push(points[points.len() - 1]);
    kept
}

fn canonical_loop(points: &[Point]) -> Vec<Point> {
    let low = *points.iter().min().expect("loop has a vertex");
    let count = points.len();
    let mut best: Option<(usize, usize)> = None;
    let at = |(start, step): (usize, usize), offset: usize| points[(start + offset * step) % count];
    for start in (0..count).filter(|&index| points[index] == low) {
        for step in [1, count - 1] {
            let candidate = (start, step);
            if best.is_none_or(|best| (1..count).map(|offset| at(candidate, offset)).lt((1..count).map(|offset| at(best, offset)))) {
                best = Some(candidate);
            }
        }
    }
    let best = best.expect("loop has a lowest vertex");
    (0..count).map(|offset| at(best, offset)).collect()
}

#[cfg(test)]
#[path = "../🧪️tests/🧹️cleanup/🦀️.rs"]
mod tests;
