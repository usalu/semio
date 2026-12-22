//! 📐️ Projected depth planes and bounded line classification for SVG export.

use std::{cmp::Ordering, collections::{BTreeMap, VecDeque}};

type Point = [f32; 3];
type Line = [Point; 2];

const DEPTH_TOLERANCE: f64 = 64.0 * f64::EPSILON;
const PARAMETER_TOLERANCE: f64 = 1e-12;
const FINEST_LEVEL: u32 = 9;
const FINEST_CELL: f64 = 2.0;
const CELL_PADDING: f64 = 1e-7;
const STEP_TRIANGLES: usize = 32;
const NONE: u32 = u32::MAX;
const OUTLINE_OFFSET: f64 = 0.25;
const OUTLINE_MINIMUM: f64 = 2.0;
const FAR_DEPTH: f64 = 1.0;

#[derive(Clone, Copy)]
struct Bounds {
    min: [f64; 2],
    max: [f64; 2],
}

impl Bounds {
    fn points(points: &[[f64; 3]]) -> Self {
        Self {
            min: [0, 1].map(|axis| points.iter().map(|point| point[axis]).fold(f64::INFINITY, f64::min)),
            max: [0, 1].map(|axis| points.iter().map(|point| point[axis]).fold(f64::NEG_INFINITY, f64::max)),
        }
    }

    fn overlaps(self, other: Self) -> bool {
        (0..2).all(|axis| self.min[axis] <= other.max[axis] && other.min[axis] <= self.max[axis])
    }
}

struct Occluder {
    points: [[f64; 3]; 3],
    bounds: Bounds,
    area: f64,
    near: f64,
    conditioning: f64,
}

impl Occluder {
    fn new(points: [[f64; 3]; 3]) -> Option<Self> {
        let bounds = Bounds::points(&points);
        let area = cross(points[0], points[1], points[2]);
        let near = points.iter().map(|point| point[2]).fold(f64::INFINITY, f64::min);
        let far = points.iter().map(|point| point[2]).fold(f64::NEG_INFINITY, f64::max);
        let extent = (bounds.max[0] - bounds.min[0]).max(bounds.max[1] - bounds.min[1]);
        let magnitude = bounds.min.into_iter().chain(bounds.max).map(f64::abs).fold(extent, f64::max);
        let conditioning = (far - near) * extent * magnitude / area.abs();
        (area.is_finite() && area != 0.0 && conditioning.is_finite()).then_some(Self { points, bounds, area, near, conditioning })
    }

    fn hidden_interval(&self, line: &ProjectedLine) -> Option<[f64; 2]> {
        if !self.bounds.overlaps(line.bounds) {
            return None;
        }
        let weights = line.points.map(|point| {
            [0, 1, 2].map(|index| cross(self.points[(index + 1) % 3], self.points[(index + 2) % 3], point) / self.area)
        });
        let mut interval = [0.0, 1.0];
        for index in 0..3 {
            intersect_positive(&mut interval, [weights[0][index], weights[1][index]])?;
        }
        let mut magnitude = 1.0_f64;
        let nearer_than_edge = [0, 1].map(|endpoint| {
            let depths: [f64; 3] = std::array::from_fn(|corner| weights[endpoint][corner] * self.points[corner][2]);
            magnitude = magnitude.max(line.points[endpoint][2].abs() + depths.iter().map(|depth| depth.abs()).sum::<f64>());
            line.points[endpoint][2] - depths.iter().sum::<f64>()
        });
        let max_gap = interval.map(|t| nearer_than_edge[0] + t * (nearer_than_edge[1] - nearer_than_edge[0])).into_iter().fold(f64::NEG_INFINITY, f64::max);
        if max_gap <= DEPTH_TOLERANCE * (magnitude + self.conditioning) {
            return None;
        }
        intersect_positive(&mut interval, nearer_than_edge)?;
        Some(interval)
    }
}

fn cross(a: [f64; 3], b: [f64; 3], point: [f64; 3]) -> f64 {
    (b[0] - a[0]) * (point[1] - a[1]) - (b[1] - a[1]) * (point[0] - a[0])
}

fn intersect_positive(interval: &mut [f64; 2], values: [f64; 2]) -> Option<()> {
    match values.map(|value| value < 0.0) {
        [true, true] => return None,
        [true, false] => interval[0] = interval[0].max(values[0] / (values[0] - values[1])),
        [false, true] => interval[1] = interval[1].min(values[0] / (values[0] - values[1])),
        [false, false] => {}
    }
    (interval[1] - interval[0] > PARAMETER_TOLERANCE).then_some(())
}

/// 🗂️ One resolution of the screen grid: per cell a chain of occluder references and the nearest depth among them.
struct Level {
    head: Vec<u32>,
    near: Vec<f64>,
}

/// 🗺️ Occluding faces in a hierarchy of screen grids; a face is referenced from at most four cells of the finest level that holds it so.
pub struct Occluders {
    minimum: [f64; 2],
    scale: [f64; 2],
    finest: u32,
    triangles: Vec<Occluder>,
    references: Vec<[u32; 2]>,
    levels: Vec<Option<Level>>,
}

impl Occluders {
    pub fn new(dimensions: (u32, u32)) -> Self {
        let size = [dimensions.0.max(1) as f64, dimensions.1.max(1) as f64];
        let finest = ((size[0].max(size[1]) / FINEST_CELL).log2().floor() as u32).clamp(1, FINEST_LEVEL);
        Self {
            minimum: size.map(|value| value * -0.5),
            scale: size.map(|value| f64::from(1u32 << finest) / value),
            finest,
            triangles: Vec::new(),
            references: Vec::new(),
            levels: (0..=finest).map(|_| None).collect(),
        }
    }

    pub fn insert(&mut self, points: [Point; 3]) {
        self.insert_precise(points.map(|point| point.map(f64::from)));
    }

    /// 🎯️ Adds an occluding face without reducing projected depth precision.
    pub fn insert_precise(&mut self, points: [[f64; 3]; 3]) {
        let Some(triangle) = Occluder::new(points) else { return };
        let Some(index) = u32::try_from(self.triangles.len()).ok().filter(|_| self.references.len() < NONE as usize - 4) else { return };
        let columns = self.cells(triangle.bounds, 0, self.finest);
        let rows = self.cells(triangle.bounds, 1, self.finest);
        let mut shift = 0;
        while shift < self.finest && ((columns[1] >> shift) - (columns[0] >> shift) > 1 || (rows[1] >> shift) - (rows[0] >> shift) > 1) {
            shift += 1;
        }
        let level = self.finest - shift;
        let side = 1usize << level;
        let grid = self.levels[level as usize].get_or_insert_with(|| Level { head: vec![NONE; side * side], near: vec![f64::INFINITY; side * side] });
        for row in rows[0] >> shift..=rows[1] >> shift {
            for column in columns[0] >> shift..=columns[1] >> shift {
                let cell = row * side + column;
                self.references.push([index, grid.head[cell]]);
                grid.head[cell] = self.references.len() as u32 - 1;
                grid.near[cell] = grid.near[cell].min(triangle.near);
            }
        }
        self.triangles.push(triangle);
    }

    fn unit(&self, value: f64, axis: usize) -> f64 {
        (value - self.minimum[axis]) * self.scale[axis]
    }

    fn cells(&self, bounds: Bounds, axis: usize, level: u32) -> [usize; 2] {
        let shrink = f64::from(1u32 << (self.finest - level));
        let last = (1i64 << level) - 1;
        [self.unit(bounds.min[axis], axis) - CELL_PADDING, self.unit(bounds.max[axis], axis) + CELL_PADDING].map(|value| ((value / shrink).floor() as i64).clamp(0, last) as usize)
    }

    pub fn line(&self, points: Line) -> ProjectedLine {
        self.line_precise(points.map(|point| point.map(f64::from)))
    }

    /// 🧭️ Starts a classification using double-precision projected coordinates.
    pub fn line_precise(&self, points: [[f64; 3]; 2]) -> ProjectedLine {
        ProjectedLine {
            points,
            bounds: Bounds::points(&points),
            far: points[0][2].max(points[1][2]),
            walk: Some(Walk { reference: NONE, ..Walk::default() }),
            events: BTreeMap::from([(Parameter(1.0), 0)]),
            start: 0.0,
            covering: 0,
        }
    }

    fn column_rows(&self, line: &ProjectedLine, level: u32, column: usize) -> [usize; 2] {
        let shrink = f64::from(1u32 << (self.finest - level));
        let [from, to] = line.points.map(|point| [0, 1].map(|axis| self.unit(point[axis], axis) / shrink));
        let last = (1i64 << level) - 1;
        let (left, right) = (from[0].min(to[0]), from[0].max(to[0]));
        let low = if column == 0 { left } else { left.max(column as f64 - CELL_PADDING) };
        let high = if column as i64 == last { right } else { right.min((column + 1) as f64 + CELL_PADDING) };
        let run = to[0] - from[0];
        let ends = if run.abs() > CELL_PADDING {
            [low, high].map(|x| from[1] + ((x - from[0]) / run).clamp(0.0, 1.0) * (to[1] - from[1]))
        } else {
            [from[1], to[1]]
        };
        [ends[0].min(ends[1]) - CELL_PADDING, ends[0].max(ends[1]) + CELL_PADDING].map(|value| (value.floor() as i64).clamp(0, last) as usize)
    }

    /// 👣️ Moves the walk to its next cell and returns false after the last cell of the last level.
    fn advance(&self, line: &ProjectedLine, walk: &mut Walk) -> bool {
        if walk.entered && walk.row < walk.rows[1] {
            walk.row += 1;
        } else if walk.entered && walk.column < walk.columns[1] {
            walk.previous = Some(walk.rows);
            walk.column += 1;
            walk.rows = self.column_rows(line, walk.level, walk.column);
            walk.row = walk.rows[0];
        } else {
            let from = if walk.entered { walk.level + 1 } else { 0 };
            let Some(level) = (from..=self.finest).find(|level| self.levels.get(*level as usize).is_some_and(Option::is_some)) else { return false };
            walk.entered = true;
            walk.level = level;
            walk.columns = self.cells(line.bounds, 0, level);
            walk.column = walk.columns[0];
            walk.previous = None;
            walk.rows = self.column_rows(line, level, walk.column);
            walk.row = walk.rows[0];
        }
        let cell = (walk.row << walk.level) + walk.column;
        walk.reference = match self.levels.get(walk.level as usize).and_then(Option::as_ref) {
            Some(grid) if grid.near[cell] < line.far => grid.head[cell],
            _ => NONE,
        };
        true
    }

    /// 🔎️ Tests the referenced face unless an earlier cell of this walk already held it.
    fn visit(&self, line: &ProjectedLine, walk: &Walk, triangle: &Occluder) -> Option<[f64; 2]> {
        if triangle.near >= line.far {
            return None;
        }
        let rows = self.cells(triangle.bounds, 1, walk.level);
        if walk.row > walk.rows[0] && walk.row > rows[0] {
            return None;
        }
        if walk.previous.is_some_and(|previous| previous[0] <= rows[1] && rows[0] <= previous[1]) && walk.column > self.cells(triangle.bounds, 0, walk.level)[0] {
            return None;
        }
        triangle.hidden_interval(line)
    }

    pub fn scan_step(&self, line: &mut ProjectedLine) -> bool {
        let Some(mut walk) = line.walk.take() else { return true };
        for _ in 0..STEP_TRIANGLES {
            if let Some(&[index, next]) = self.references.get(walk.reference as usize) {
                walk.reference = next;
                let Some(triangle) = self.triangles.get(index as usize) else { continue };
                if let Some([start, end]) = self.visit(line, &walk, triangle) {
                    *line.events.entry(Parameter(start)).or_default() += 1;
                    *line.events.entry(Parameter(end)).or_default() -= 1;
                }
            } else if !self.advance(line, &mut walk) {
                return true;
            }
        }
        line.walk = Some(walk);
        false
    }

    /// 🖍️ Starts splitting a visible span into the parts bordering the background and the rest.
    pub fn outline(&self, points: Line) -> OutlineScan {
        let [from, to] = points.map(|point| point.map(f64::from));
        let delta = [to[0] - from[0], to[1] - from[1]];
        let length = delta[0].hypot(delta[1]);
        let sides = if length > 0.0 {
            let normal = [-delta[1] / length * OUTLINE_OFFSET, delta[0] / length * OUTLINE_OFFSET];
            [1.0, -1.0].map(|side| self.line_precise([from, to].map(|point| [point[0] + side * normal[0], point[1] + side * normal[1], FAR_DEPTH]))).into_iter().collect()
        } else {
            VecDeque::new()
        };
        OutlineScan { points, length, sides, events: BTreeMap::new(), covering: 0, open: None, cursor: 0.0, ready: VecDeque::new(), complete: false }
    }

    pub fn close_step(&mut self) -> bool {
        if !self.triangles.is_empty() || !self.references.is_empty() {
            self.triangles.truncate(self.triangles.len().saturating_sub(STEP_TRIANGLES));
            self.references.truncate(self.references.len().saturating_sub(STEP_TRIANGLES));
        } else if let Some(level) = self.levels.iter_mut().find(|level| level.is_some()) {
            *level = None;
        }
        self.is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty() && self.references.is_empty() && self.levels.iter().all(Option::is_none)
    }
}

/// 👣️ Position of one line in the screen grids: columns ascend, rows ascend inside a column.
#[derive(Default)]
struct Walk {
    entered: bool,
    level: u32,
    column: usize,
    columns: [usize; 2],
    row: usize,
    rows: [usize; 2],
    previous: Option<[usize; 2]>,
    reference: u32,
}

#[derive(Clone, Copy, PartialEq)]
struct Parameter(f64);

impl Eq for Parameter {}

impl Ord for Parameter {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.partial_cmp(&other.0).expect("finite clipping parameter")
    }
}

impl PartialOrd for Parameter {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub struct ProjectedLine {
    points: [[f64; 3]; 2],
    bounds: Bounds,
    far: f64,
    walk: Option<Walk>,
    events: BTreeMap<Parameter, i64>,
    start: f64,
    covering: i64,
}

pub enum LineStep {
    Pending,
    Segment { points: Line, hidden: bool },
    Complete,
}

impl ProjectedLine {
    fn interval_step(&mut self) -> Option<([f64; 2], bool)> {
        let (Parameter(end), delta) = self.events.pop_first()?;
        let hidden = self.covering > 0;
        self.covering += delta;
        if end != 1.0 && hidden == (self.covering > 0) {
            return None;
        }
        let start = std::mem::replace(&mut self.start, end);
        (end - start > PARAMETER_TOLERANCE).then_some(([start, end], hidden))
    }

    pub fn next(&mut self, occluders: &Occluders) -> LineStep {
        if !occluders.scan_step(self) {
            return LineStep::Pending;
        }
        for _ in 0..STEP_TRIANGLES {
            if self.events.is_empty() {
                return LineStep::Complete;
            }
            if let Some((interval, hidden)) = self.interval_step() {
                let points = interval.map(|t| {
                    std::array::from_fn(|axis| (self.points[0][axis] + t * (self.points[1][axis] - self.points[0][axis])) as f32)
                });
                return LineStep::Segment { points, hidden };
            }
        }
        LineStep::Pending
    }

    pub fn close_step(&mut self) -> bool {
        for _ in 0..STEP_TRIANGLES {
            if self.events.pop_first().is_none() {
                return true;
            }
        }
        false
    }
}

/// 🖍️ Incremental two-sided background test of one visible span.
pub struct OutlineScan {
    points: Line,
    length: f64,
    sides: VecDeque<ProjectedLine>,
    events: BTreeMap<Parameter, i64>,
    covering: i64,
    open: Option<[f64; 2]>,
    cursor: f64,
    ready: VecDeque<([f64; 2], bool)>,
    complete: bool,
}

pub enum OutlineStep {
    Pending,
    Segment { points: Line, outline: bool },
    Complete,
}

impl OutlineScan {
    pub fn next(&mut self, occluders: &Occluders) -> OutlineStep {
        if let Some((interval, outline)) = self.ready.pop_front() {
            let points = interval.map(|t| {
                std::array::from_fn(|axis| (f64::from(self.points[0][axis]) + t * (f64::from(self.points[1][axis]) - f64::from(self.points[0][axis]))) as f32)
            });
            return OutlineStep::Segment { points, outline };
        }
        if let Some(side) = self.sides.front_mut() {
            if occluders.scan_step(side) {
                for _ in 0..STEP_TRIANGLES {
                    if side.events.is_empty() {
                        self.sides.pop_front();
                        break;
                    }
                    if let Some(([start, end], false)) = side.interval_step() {
                        *self.events.entry(Parameter(start)).or_default() += 1;
                        *self.events.entry(Parameter(end)).or_default() -= 1;
                    }
                }
            }
            return OutlineStep::Pending;
        }
        for _ in 0..STEP_TRIANGLES {
            let Some((Parameter(at), delta)) = self.events.pop_first() else { break };
            let before = self.covering;
            self.covering += delta;
            if before == 0 && self.covering > 0 {
                match self.open {
                    Some([_, end]) if at - end <= PARAMETER_TOLERANCE => {}
                    _ => {
                        self.publish_open();
                        self.open = Some([at, at]);
                    }
                }
            } else if self.covering == 0 {
                if let Some(open) = self.open.as_mut() {
                    open[1] = at;
                }
            }
            if !self.ready.is_empty() {
                return OutlineStep::Pending;
            }
        }
        if !self.events.is_empty() {
            return OutlineStep::Pending;
        }
        if !self.complete {
            self.complete = true;
            self.publish_open();
            if 1.0 - self.cursor > PARAMETER_TOLERANCE {
                self.ready.push_back(([self.cursor, 1.0], false));
            }
            return OutlineStep::Pending;
        }
        OutlineStep::Complete
    }

    fn publish_open(&mut self) {
        let Some([start, end]) = self.open.take() else { return };
        let whole = start <= PARAMETER_TOLERANCE && end >= 1.0 - PARAMETER_TOLERANCE;
        if !whole && (end - start) * self.length < OUTLINE_MINIMUM {
            return;
        }
        if start - self.cursor > PARAMETER_TOLERANCE {
            self.ready.push_back(([self.cursor, start], false));
        }
        self.ready.push_back(([start, end], true));
        self.cursor = end;
    }

    pub fn close_step(&mut self) -> bool {
        if let Some(side) = self.sides.front_mut() {
            if side.close_step() {
                self.sides.pop_front();
            }
            return false;
        }
        for _ in 0..STEP_TRIANGLES {
            if self.events.pop_first().is_none() {
                self.ready.clear();
                return true;
            }
        }
        false
    }
}
