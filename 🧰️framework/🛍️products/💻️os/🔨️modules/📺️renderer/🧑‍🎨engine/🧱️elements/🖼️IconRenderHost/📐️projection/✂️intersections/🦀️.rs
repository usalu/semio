//! ✂️ Segments where triangle surfaces pass through or stand on each other, found in bounded steps.

use std::fmt;

/// 📍 World position of a triangle vertex or segment endpoint.
pub type Point = [f64; 3];

const WORK_PER_STEP: usize = 4096;
const NARROW_WORK: usize = 8;
const RELATIVE_TOLERANCE: f64 = 1e-7;
/// 📏️ Noise floor in `f32` roundings of the largest coordinate: model vertices carry `f32` precision, whatever precision places them.
const ULP_TOLERANCE: f64 = 4.0 * f32::EPSILON as f64;
/// 🧭️ Edge lengths beyond which a coordinate counts as a translation, which adds no noise to the distances inside a model.
const ULP_REACH: f64 = 256.0;
const MORTON_CELLS: f64 = 65535.0;

/// 🧷 One contact between two triangles; `bodies` and `triangles` are ordered by body, then geometry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IntersectionSegment {
    pub points: [Point; 2],
    pub bodies: [u32; 2],
    pub triangles: [u32; 2],
}

/// 🚦 Progress of one bounded step.
#[derive(Clone, Debug, PartialEq)]
pub enum IntersectionStep {
    Pending,
    Segments(Vec<IntersectionSegment>),
    Finished,
}

/// 🚧 Refusal of input or work beyond the configured limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntersectionError {
    TriangleLimit,
    WorkLimit,
    SegmentLimit,
    Sealed,
}

impl fmt::Display for IntersectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::TriangleLimit => "surface intersection triangle limit exceeded",
            Self::WorkLimit => "surface intersection work limit exceeded",
            Self::SegmentLimit => "surface intersection segment limit exceeded",
            Self::Sealed => "surface intersection input is sealed once stepping starts",
        })
    }
}

impl std::error::Error for IntersectionError {}

/// 📏 Upper bounds on retained triangles, broad and narrow phase work and emitted segments.
#[derive(Clone, Copy, Debug)]
pub struct IntersectionLimits {
    pub triangles: usize,
    pub work: u64,
    pub segments: usize,
}

impl Default for IntersectionLimits {
    fn default() -> Self { Self { triangles: 2_000_000, work: 500_000_000, segments: 1_000_000 } }
}

#[derive(Clone, Copy)]
struct Face {
    points: [Point; 3],
    body: u32,
    index: u32,
    longest: f64,
    magnitude: f64,
    code: u64,
}

impl Face {
    fn tolerance(longest: f64, magnitude: f64) -> f64 { (RELATIVE_TOLERANCE * longest).max(ULP_TOLERANCE * magnitude.min(ULP_REACH * longest)) }

    fn bounds(&self) -> Bounds {
        let pad = Self::tolerance(self.longest, self.magnitude);
        let mut bounds = [self.points[0], self.points[0]];
        for point in &self.points[1..] {
            for axis in 0..3 {
                bounds[0][axis] = bounds[0][axis].min(point[axis]);
                bounds[1][axis] = bounds[1][axis].max(point[axis]);
            }
        }
        [bounds[0].map(|value| value - pad), bounds[1].map(|value| value + pad)]
    }

    fn key(&self, other: &Self) -> std::cmp::Ordering {
        self.body.cmp(&other.body)
            .then_with(|| self.points.iter().flatten().zip(other.points.iter().flatten()).map(|(a, b)| a.total_cmp(b)).find(|order| order.is_ne()).unwrap_or(std::cmp::Ordering::Equal))
            .then(self.index.cmp(&other.index))
    }
}

type Bounds = [Point; 2];

fn overlaps(a: &Bounds, b: &Bounds) -> bool { (0..3).all(|axis| a[0][axis] <= b[1][axis] && b[0][axis] <= a[1][axis]) }

fn union(a: Bounds, b: Bounds) -> Bounds {
    [std::array::from_fn(|axis| a[0][axis].min(b[0][axis])), std::array::from_fn(|axis| a[1][axis].max(b[1][axis]))]
}

fn subtract(a: Point, b: Point) -> Point { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }

fn dot(a: Point, b: Point) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }

fn cross(a: Point, b: Point) -> Point { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }

fn length(a: Point) -> f64 { dot(a, a).sqrt() }

fn unit(a: Point) -> Option<Point> {
    let size = length(a);
    (size > 0.0 && size.is_finite()).then(|| a.map(|value| value / size))
}

fn distances(points: &[Point; 3], origin: Point, normal: Point, tolerance: f64) -> Option<[f64; 3]> {
    let result = points.map(|point| {
        let distance = dot(normal, subtract(point, origin));
        if distance.abs() <= tolerance { 0.0 } else { distance }
    });
    let separated = result.iter().all(|&value| value > 0.0) || result.iter().all(|&value| value < 0.0);
    let coplanar = result.iter().all(|&value| value == 0.0);
    (!separated && !coplanar).then_some(result)
}

fn section(points: &[Point; 3], distances: [f64; 3]) -> Option<[Point; 2]> {
    let mut found = [[0.0; 3]; 3];
    let mut count = 0;
    for side in 0..3 {
        let next = (side + 1) % 3;
        let (a, b) = (distances[side], distances[next]);
        if a == 0.0 {
            found[count] = points[side];
            count += 1;
        }
        if (a < 0.0 && b > 0.0) || (a > 0.0 && b < 0.0) {
            let t = a / (a - b);
            found[count] = std::array::from_fn(|axis| points[side][axis] + t * (points[next][axis] - points[side][axis]));
            count += 1;
        }
    }
    (count == 2).then(|| [found[0], found[1]])
}

fn contact(first: &Face, second: &Face) -> Option<[Point; 2]> {
    let tolerance = Face::tolerance(first.longest.min(second.longest), first.magnitude.max(second.magnitude));
    let shared = first.points.iter().filter(|&&a| second.points.iter().any(|&b| length(subtract(a, b)) <= tolerance)).count();
    if shared >= 2 { return None; }
    let origin = first.points[0];
    let a = first.points.map(|point| subtract(point, origin));
    let b = second.points.map(|point| subtract(point, origin));
    let normal_a = unit(cross(subtract(a[1], a[0]), subtract(a[2], a[0])))?;
    let normal_b = unit(cross(subtract(b[1], b[0]), subtract(b[2], b[0])))?;
    let side_b = distances(&b, a[0], normal_a, tolerance)?;
    let side_a = distances(&a, b[0], normal_b, tolerance)?;
    let direction = unit(cross(normal_a, normal_b))?;
    let ordered = |mut segment: [Point; 2]| {
        if dot(segment[0], direction) > dot(segment[1], direction) { segment.swap(0, 1); }
        segment
    };
    let one = ordered(section(&a, side_a)?);
    let two = ordered(section(&b, side_b)?);
    let start = if dot(two[0], direction) > dot(one[0], direction) { two[0] } else { one[0] };
    let end = if dot(two[1], direction) < dot(one[1], direction) { two[1] } else { one[1] };
    if dot(subtract(end, start), direction) <= tolerance { return None; }
    let mut points = [start, end].map(|point| std::array::from_fn(|axis| point[axis] + origin[axis]));
    if points[0].iter().zip(&points[1]).map(|(a, b)| a.total_cmp(b)).find(|order| order.is_ne())? == std::cmp::Ordering::Greater { points.swap(0, 1); }
    Some(points)
}

fn spread(value: u64) -> u64 {
    (0..10).fold(0, |code, bit| code | ((value >> bit) & 1) << (3 * bit))
}

fn morton(cell: [u64; 3]) -> u64 {
    let part = |shift: u32| spread(cell[0] >> shift & 1023) | spread(cell[1] >> shift & 1023) << 1 | spread(cell[2] >> shift & 1023) << 2;
    part(6) << 18 | part(0) & 0x3ffff
}

enum Phase {
    Code { next: usize },
    Sort { width: usize, left: usize, i: usize, j: usize },
    Tree,
    Query { stack: Vec<(usize, usize, usize)> },
    Finished,
    Failed(IntersectionError),
}

/// 🕸️ Finds surface contacts through a Morton-ordered bounding volume hierarchy.
pub struct Intersections {
    limits: IntersectionLimits,
    faces: Vec<Face>,
    order: Vec<u32>,
    merged: Vec<u32>,
    levels: Vec<Vec<Bounds>>,
    low: Point,
    high: Point,
    inserted: usize,
    work: u64,
    emitted: usize,
    phase: Phase,
}

impl Default for Intersections {
    fn default() -> Self { Self::new() }
}

impl Intersections {
    /// 🌱 Starts an empty kernel with the default limits.
    pub fn new() -> Self { Self::with_limits(IntersectionLimits::default()) }

    /// 🎚️ Starts an empty kernel with explicit limits.
    pub fn with_limits(limits: IntersectionLimits) -> Self {
        Self { limits, faces: Vec::new(), order: Vec::new(), merged: Vec::new(), levels: Vec::new(), low: [f64::INFINITY; 3], high: [f64::NEG_INFINITY; 3], inserted: 0, work: 0, emitted: 0, phase: Phase::Code { next: 0 } }
    }

    /// ➕ Adds a world triangle; its index counts every call, while degenerate or non-finite triangles never touch anything.
    pub fn insert(&mut self, mut points: [Point; 3], body: u32) -> Result<(), IntersectionError> {
        if !matches!(self.phase, Phase::Code { next: 0 }) { return Err(IntersectionError::Sealed); }
        if self.inserted >= self.limits.triangles { return Err(IntersectionError::TriangleLimit); }
        let index = self.inserted as u32;
        self.inserted += 1;
        if points.iter().flatten().any(|value| !value.is_finite()) { return Ok(()); }
        points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])).then(a[2].total_cmp(&b[2])));
        let edges = [subtract(points[1], points[0]), subtract(points[2], points[0]), subtract(points[2], points[1])];
        let longest = edges.iter().map(|&edge| length(edge)).fold(0.0, f64::max);
        let magnitude = points.iter().flatten().fold(0.0_f64, |max, value| max.max(value.abs()));
        let height = length(cross(edges[0], edges[1])) / longest;
        if !height.is_finite() || height <= Face::tolerance(longest, magnitude) { return Ok(()); }
        for axis in 0..3 {
            let centre = (points[0][axis] + points[1][axis] + points[2][axis]) / 3.0;
            self.low[axis] = self.low[axis].min(centre);
            self.high[axis] = self.high[axis].max(centre);
        }
        self.faces.push(Face { points, body, index, longest, magnitude, code: 0 });
        Ok(())
    }

    /// ⏳ Advances preparation or the pair search by one bounded amount of work.
    pub fn step(&mut self) -> Result<IntersectionStep, IntersectionError> {
        match std::mem::replace(&mut self.phase, Phase::Finished) {
            Phase::Code { next } => self.code(next),
            Phase::Sort { width, left, i, j } => self.sort(width, left, i, j),
            Phase::Tree => self.tree(),
            Phase::Query { stack } => return self.query(stack),
            Phase::Finished => return Ok(IntersectionStep::Finished),
            Phase::Failed(error) => {
                self.phase = Phase::Failed(error);
                return Err(error);
            }
        }
        Ok(IntersectionStep::Pending)
    }

    /// 🧹 Releases one retained buffer per call and returns true once empty.
    pub fn close_step(&mut self) -> bool {
        self.phase = Phase::Finished;
        if self.levels.pop().is_some() { return false; }
        for buffer in [&mut self.order, &mut self.merged] {
            if buffer.capacity() > 0 {
                *buffer = Vec::new();
                return false;
            }
        }
        self.faces = Vec::new();
        true
    }

    fn code(&mut self, next: usize) {
        let extent = (0..3).map(|axis| self.high[axis] - self.low[axis]).fold(0.0, f64::max);
        let scale = if extent > 0.0 { MORTON_CELLS / extent } else { 0.0 };
        let end = self.faces.len().min(next + WORK_PER_STEP);
        for position in next..end {
            let face = &mut self.faces[position];
            face.code = morton(std::array::from_fn(|axis| {
                let centre = (face.points[0][axis] + face.points[1][axis] + face.points[2][axis]) / 3.0;
                ((centre - self.low[axis]) * scale).clamp(0.0, MORTON_CELLS) as u64
            }));
            self.order.push(position as u32);
        }
        self.phase = if end < self.faces.len() {
            Phase::Code { next: end }
        } else {
            self.merged = Vec::with_capacity(end);
            Phase::Sort { width: 1, left: 0, i: 0, j: 1 }
        };
    }

    fn sort(&mut self, mut width: usize, mut left: usize, mut i: usize, mut j: usize) {
        let count = self.order.len();
        for _ in 0..WORK_PER_STEP {
            if width >= count {
                self.levels.push(Vec::with_capacity(count));
                self.phase = Phase::Tree;
                return;
            }
            let middle = count.min(left + width);
            let right = count.min(left + 2 * width);
            if i < middle || j < right {
                let take_left = i < middle && (j >= right || {
                    let (a, b) = (&self.faces[self.order[i] as usize], &self.faces[self.order[j] as usize]);
                    a.code.cmp(&b.code).then_with(|| a.key(b)).is_le()
                });
                let cursor = if take_left { &mut i } else { &mut j };
                self.merged.push(self.order[*cursor]);
                *cursor += 1;
            } else {
                left = right;
                if left >= count {
                    std::mem::swap(&mut self.order, &mut self.merged);
                    self.merged.clear();
                    width *= 2;
                    left = 0;
                }
                i = left;
                j = count.min(left + width);
            }
        }
        self.phase = Phase::Sort { width, left, i, j };
    }

    fn tree(&mut self) {
        for _ in 0..WORK_PER_STEP {
            let top = self.levels.len() - 1;
            let filled = self.levels[top].len();
            let wanted = if top == 0 { self.order.len() } else { self.levels[top - 1].len().div_ceil(2) };
            if filled < wanted {
                let bounds = if top == 0 {
                    self.faces[self.order[filled] as usize].bounds()
                } else {
                    let below = &self.levels[top - 1];
                    below.get(2 * filled + 1).map_or(below[2 * filled], |&other| union(below[2 * filled], other))
                };
                self.levels[top].push(bounds);
            } else if wanted > 1 {
                self.levels.push(Vec::with_capacity(wanted.div_ceil(2)));
            } else {
                self.merged = Vec::new();
                self.phase = Phase::Query { stack: if self.faces.len() > 1 { vec![(self.levels.len() - 1, 0, 0)] } else { Vec::new() } };
                return;
            }
        }
        self.phase = Phase::Tree;
    }

    /// 👯️ Descends the tree against itself: each pair of nodes on a level is split into the pairs of their children, so every pair of faces is met once.
    fn query(&mut self, mut stack: Vec<(usize, usize, usize)>) -> Result<IntersectionStep, IntersectionError> {
        let mut segments = Vec::new();
        let mut work = 0;
        while work < WORK_PER_STEP {
            let Some((level, left, right)) = stack.pop() else { break };
            work += 1;
            if left != right && !overlaps(&self.levels[level][left], &self.levels[level][right]) { continue; }
            if level > 0 {
                let children = self.levels[level - 1].len();
                for i in (2 * left..=2 * left + 1).rev().filter(|&i| i < children) {
                    let from = if left == right { i } else { 2 * right };
                    for j in (from..=2 * right + 1).rev().filter(|&j| j < children && (level > 1 || i != j)) {
                        stack.push((level - 1, i, j));
                    }
                }
                continue;
            }
            work += NARROW_WORK;
            let mut first = &self.faces[self.order[left] as usize];
            let mut second = &self.faces[self.order[right] as usize];
            if first.key(second).is_gt() { std::mem::swap(&mut first, &mut second); }
            if let Some(points) = contact(first, second) {
                if self.emitted >= self.limits.segments { return self.fail(IntersectionError::SegmentLimit); }
                self.emitted += 1;
                segments.push(IntersectionSegment { points, bodies: [first.body, second.body], triangles: [first.index, second.index] });
            }
        }
        self.work += work as u64;
        if self.work > self.limits.work { return self.fail(IntersectionError::WorkLimit); }
        let done = stack.is_empty();
        if !done { self.phase = Phase::Query { stack }; }
        Ok(match (segments.is_empty(), done) {
            (false, _) => IntersectionStep::Segments(segments),
            (true, true) => IntersectionStep::Finished,
            (true, false) => IntersectionStep::Pending,
        })
    }

    fn fail(&mut self, error: IntersectionError) -> Result<IntersectionStep, IntersectionError> {
        self.phase = Phase::Failed(error);
        Err(error)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
