//! 📐️ Projected depth planes and bounded line classification for SVG export.

use std::{cell::{Cell, OnceCell}, collections::VecDeque};

type Point = [f32; 3];
type Line = [Point; 2];

/// 📏️ Relative depth gap below which a line lies on a face: model vertices carry `f32` precision, so coplanar sources differ by that much.
const DEPTH_TOLERANCE: f64 = 1.0 / 268_435_456.0;
const PARAMETER_TOLERANCE: f64 = 1e-12;
const FINEST_LEVEL: u32 = 9;
const FINEST_CELL: f64 = 2.0;
const CELL_PADDING: f64 = 1e-7;
const STEP_TRIANGLES: usize = 64;
const NONE: u32 = u32::MAX;
/// 🧮️ Cells a face may take at its level: long thin faces then lie in small cells along their length instead of a few large ones.
const FACE_CELLS: f64 = 16.0;
/// 🛟️ References kept free so that the cells of one more face always fit.
const REFERENCE_ROOM: usize = 1024;
/// 🎭️ Faces remembered from the last hidden line.
const VEIL_FACES: usize = 8;
/// 🪜️ Share by which a stored depth bound stays below the computed one, above the rounding of single precision.
const DEPTH_SLACK: f64 = 1.0 / 4_194_304.0;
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
        let mut weights = [[0.0; 3]; 2];
        let mut interval = [0.0, 1.0];
        for index in 0..3 {
            let values = line.points.map(|point| cross(self.points[(index + 1) % 3], self.points[(index + 2) % 3], point) / self.area);
            intersect_positive(&mut interval, values)?;
            weights[0][index] = values[0];
            weights[1][index] = values[1];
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

/// 📎️ A face inside one cell with the depth it does not undercut there.
#[derive(Clone, Copy)]
struct Held {
    near: f32,
    face: u32,
}

/// 🗂️ One resolution of the screen grid: per cell a chain of occluder references and the nearest depth among them.
struct Level {
    head: Vec<u32>,
    near: Vec<f32>,
    sorted: Vec<OnceCell<Box<[Held]>>>,
}

/// 🗺️ Occluding faces in a hierarchy of screen grids; a face is referenced from the few cells its outline covers on the
/// finest level that holds it so.
pub struct Occluders {
    minimum: [f64; 2],
    scale: [f64; 2],
    finest: u32,
    triangles: Vec<Occluder>,
    references: Vec<(Held, u32)>,
    levels: Vec<Option<Level>>,
    /// 🖃️ The last line that tested each face.
    stamps: Vec<Cell<u32>>,
    stamp: Cell<u32>,
    /// 🫥️ Faces that together hid the last hidden line; its neighbours mostly hide behind the same ones.
    veil: Cell<[u32; VEIL_FACES]>,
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
            stamps: Vec::new(),
            stamp: Cell::new(0),
            veil: Cell::new([NONE; VEIL_FACES]),
        }
    }

    pub fn insert(&mut self, points: [Point; 3]) {
        self.insert_precise(points.map(|point| point.map(f64::from)));
    }

    /// 🎯️ Adds an occluding face without reducing projected depth precision.
    pub fn insert_precise(&mut self, points: [[f64; 3]; 3]) {
        let Some(triangle) = Occluder::new(points) else { return };
        let Some(face) = u32::try_from(self.triangles.len()).ok().filter(|_| self.references.len() < NONE as usize - REFERENCE_ROOM) else { return };
        let spread = (triangle.bounds.max[0] - triangle.bounds.min[0]) * self.scale[0] + (triangle.bounds.max[1] - triangle.bounds.min[1]) * self.scale[1];
        let covered = triangle.area.abs() * 0.5 * self.scale[0] * self.scale[1];
        let mut shift = 0;
        while shift < self.finest && (covered / f64::from(1u32 << shift) + spread) / f64::from(1u32 << shift) + 1.0 > FACE_CELLS {
            shift += 1;
        }
        self.lay(&triangle, face, shift);
        self.triangles.push(triangle);
        self.stamps.push(Cell::new(0));
    }

    /// 🧇️ References a face from every cell it covers on the level `shift` above the finest, column by column.
    fn lay(&mut self, triangle: &Occluder, face: u32, shift: u32) {
        let level = self.finest - shift;
        let shrink = f64::from(1u32 << shift);
        let side = 1usize << level;
        let last = side - 1;
        let corners = triangle.points.map(|point| [0, 1].map(|axis| self.unit(point[axis], axis) / shrink));
        let [[ax, ay], [bx, by], [cx, cy]] = corners;
        let [az, bz, cz] = triangle.points.map(|point| point[2]);
        let slack = DEPTH_SLACK * (1.0 + triangle.conditioning);
        let turn = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
        let slope = [((bz - az) * (cy - ay) - (cz - az) * (by - ay)) / turn, ((cz - az) * (bx - ax) - (bz - az) * (cx - ax)) / turn];
        let offset = slope.map(|value| if value < 0.0 { 1.0 + CELL_PADDING } else { -CELL_PADDING });
        let grid = self.levels[level as usize].get_or_insert_with(|| Level { head: vec![NONE; side * side], near: vec![f32::INFINITY; side * side], sorted: std::iter::repeat_with(OnceCell::new).take(side * side).collect() });
        for column in cell(ax.min(bx).min(cx) - CELL_PADDING, level)..=cell(ax.max(bx).max(cx) + CELL_PADDING, level) {
            let low = if column == 0 { f64::NEG_INFINITY } else { column as f64 - CELL_PADDING };
            let high = if column == last { f64::INFINITY } else { (column + 1) as f64 + CELL_PADDING };
            let [mut from, mut to] = [f64::INFINITY, f64::NEG_INFINITY];
            for corner in 0..3 {
                let [p, q] = [corners[corner], corners[(corner + 1) % 3]];
                if p[0].max(q[0]) < low || p[0].min(q[0]) > high {
                    continue;
                }
                for value in within(p, q, [low, high]) {
                    from = from.min(value);
                    to = to.max(value);
                }
            }
            if from > to {
                continue;
            }
            for row in cell(from - CELL_PADDING, level)..=cell(to + CELL_PADDING, level) {
                let inner = column > 0 && column < last && row > 0 && row < last;
                let bound = if inner { az + slope[0] * (column as f64 + offset[0] - ax) + slope[1] * (row as f64 + offset[1] - ay) } else { triangle.near };
                let near = (bound.max(triangle.near) - slack) as f32;
                let place = row * side + column;
                self.references.push((Held { near, face }, grid.head[place]));
                grid.head[place] = self.references.len() as u32 - 1;
                grid.near[place] = grid.near[place].min(near);
                grid.sorted[place].take();
            }
        }
    }

    fn unit(&self, value: f64, axis: usize) -> f64 {
        (value - self.minimum[axis]) * self.scale[axis]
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
            walk: Some(Walk::default()),
            covered: Vec::new(),
            found: [NONE; VEIL_FACES],
            start: 0.0,
            span: 0,
        }
    }

    /// 👣️ Moves the walk to its next cell and returns false after the last cell of the last level.
    fn advance(&self, line: &ProjectedLine, walk: &mut Walk) -> bool {
        if walk.entered && walk.row < walk.rows[1] {
            walk.row += 1;
        } else {
            if walk.entered && walk.column < walk.columns[1] {
                walk.column += 1;
            } else {
                let from = if walk.entered { walk.level + 1 } else { 0 };
                let Some(level) = (from..=self.finest).find(|level| self.levels.get(*level as usize).is_some_and(Option::is_some)) else { return false };
                walk.enter(line.points.map(|point| [0, 1].map(|axis| self.unit(point[axis], axis) / f64::from(1u32 << (self.finest - level)))), level);
            }
            let last = (1usize << walk.level) - 1;
            let [from, to] = walk.ends;
            let low = if walk.column == 0 { f64::NEG_INFINITY } else { walk.column as f64 - CELL_PADDING };
            let high = if walk.column == last { f64::INFINITY } else { (walk.column + 1) as f64 + CELL_PADDING };
            let [a, b] = within(from, to, [low, high]);
            walk.rows = [cell(a.min(b) - CELL_PADDING, walk.level), cell(a.max(b) + CELL_PADDING, walk.level)];
            walk.row = walk.rows[0];
        }
        walk.position = 0;
        walk.range = walk.stretch();
        let fall = line.points[1][2] - line.points[0][2];
        walk.far = line.far.min(line.points[0][2] + walk.range[usize::from(fall > 0.0)] * fall);
        true
    }

    /// 🗂️ Faces of the cell under the walk, nearest first; empty when even the nearest lies behind the line there, or when
    /// the line is already hidden inside the cell.
    fn faces(&self, line: &ProjectedLine, walk: &Walk) -> &[Held] {
        let place = (walk.row << walk.level) + walk.column;
        let Some(grid) = self.levels.get(walk.level as usize).and_then(Option::as_ref).filter(|grid| walk.entered && f64::from(grid.near[place]) < walk.far && !line.hides(walk.range)) else { return &[] };
        grid.sorted[place].get_or_init(|| {
            let mut faces = Vec::new();
            let mut reference = grid.head[place];
            while let Some(&(held, next)) = self.references.get(reference as usize) {
                faces.push(held);
                reference = next;
            }
            faces.sort_unstable_by(|a, b| a.near.total_cmp(&b.near).then(a.face.cmp(&b.face)));
            faces.into_boxed_slice()
        })
    }

    /// 🔎️ Tests a face unless this line met it before; true once the whole line is hidden.
    fn visit(&self, line: &mut ProjectedLine, stamp: u32, face: u32) -> bool {
        if self.stamps[face as usize].replace(stamp) == stamp {
            return false;
        }
        let triangle = &self.triangles[face as usize];
        if triangle.near >= line.far {
            return false;
        }
        let Some(interval) = triangle.hidden_interval(line) else { return false };
        if let Some(free) = line.found.iter_mut().find(|found| **found == NONE) {
            *free = face;
        }
        line.cover(interval)
    }

    /// 🙈️ Tries the faces that hid the last hidden line.
    fn unveil(&self, line: &mut ProjectedLine, walk: &mut Walk) -> bool {
        self.stamp.set(self.stamp.get() + 1);
        walk.stamp = self.stamp.get();
        self.veil.get().into_iter().take_while(|&face| face != NONE).any(|face| self.visit(line, walk.stamp, face))
    }

    pub fn scan_step(&self, line: &mut ProjectedLine) -> bool {
        let Some(mut walk) = line.walk.take() else { return true };
        if !walk.entered && self.unveil(line, &mut walk) {
            return true;
        }
        let mut faces = self.faces(line, &walk);
        for _ in 0..STEP_TRIANGLES {
            if let Some(held) = faces.get(walk.position).filter(|held| f64::from(held.near) < walk.far) {
                walk.position += 1;
                if self.visit(line, walk.stamp, held.face) {
                    self.veil.set(line.found);
                    return true;
                }
                if line.hides(walk.range) {
                    faces = &[];
                }
            } else if self.advance(line, &mut walk) {
                faces = self.faces(line, &walk);
            } else {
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
        OutlineScan { points, length, sides, uncovered: Vec::new(), ready: VecDeque::new(), complete: false }
    }

    /// 🧹️ Releases the faces, then one level at a time.
    pub fn close_step(&mut self) -> bool {
        if !self.triangles.is_empty() || !self.references.is_empty() {
            self.triangles = Vec::new();
            self.references = Vec::new();
            self.stamps = Vec::new();
            self.veil.set([NONE; VEIL_FACES]);
        } else if let Some(level) = self.levels.iter_mut().find(|level| level.is_some()) {
            *level = None;
        }
        self.is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.triangles.is_empty() && self.references.is_empty() && self.levels.iter().all(Option::is_none)
    }
}

fn cell(value: f64, level: u32) -> usize {
    (value.floor() as i64).clamp(0, (1 << level) - 1) as usize
}

/// 📏️ The heights at which a segment enters and leaves the vertical strip between two abscissae.
fn within(p: [f64; 2], q: [f64; 2], [low, high]: [f64; 2]) -> [f64; 2] {
    let run = q[0] - p[0];
    if run.abs() <= CELL_PADDING {
        return [p[1], q[1]];
    }
    let (left, right) = (p[0].min(q[0]), p[0].max(q[0]));
    [low.max(left), high.min(right)].map(|x| p[1] + ((x - p[0]) / run).clamp(0.0, 1.0) * (q[1] - p[1]))
}

/// 👣️ Position of one line in the screen grids: columns ascend, rows ascend inside a column.
#[derive(Default)]
struct Walk {
    entered: bool,
    level: u32,
    ends: [[f64; 2]; 2],
    steep: usize,
    column: usize,
    columns: [usize; 2],
    row: usize,
    rows: [usize; 2],
    position: usize,
    stamp: u32,
    /// 🩹️ The share of the line inside the cell and the farthest depth it reaches there.
    range: [f64; 2],
    far: f64,
}

impl Walk {
    fn enter(&mut self, ends: [[f64; 2]; 2], level: u32) {
        let [from, to] = ends;
        self.entered = true;
        self.level = level;
        self.ends = ends;
        self.steep = usize::from((to[1] - from[1]).abs() > (to[0] - from[0]).abs());
        self.columns = [cell(from[0].min(to[0]) - CELL_PADDING, level), cell(from[0].max(to[0]) + CELL_PADDING, level)];
        self.column = self.columns[0];
    }

    /// ✂️ The parameters at which the line crosses the cell along its longer axis.
    fn stretch(&self) -> [f64; 2] {
        let origin = self.ends[0][self.steep];
        let along = self.ends[1][self.steep] - origin;
        if along.abs() <= 1.0 {
            return [0.0, 1.0];
        }
        let place = [self.column, self.row][self.steep];
        let last = (1usize << self.level) - 1;
        let first = if place == 0 { None } else { Some((place as f64 - CELL_PADDING - origin) / along) };
        let second = if place == last { None } else { Some(((place + 1) as f64 + CELL_PADDING - origin) / along) };
        let [enter, leave] = if along > 0.0 { [first, second] } else { [second, first] };
        [enter.unwrap_or(0.0).max(0.0), leave.unwrap_or(1.0).min(1.0)]
    }
}

pub struct ProjectedLine {
    points: [[f64; 3]; 2],
    bounds: Bounds,
    far: f64,
    walk: Option<Walk>,
    covered: Vec<[f64; 2]>,
    found: [u32; VEIL_FACES],
    start: f64,
    span: usize,
}

pub enum LineStep {
    Pending,
    Segment { points: Line, hidden: bool },
    Complete,
}

impl ProjectedLine {
    /// 🌑️ Merges one hidden interval into the disjoint covered runs and tells whether the whole line is hidden, after which no further face matters.
    fn cover(&mut self, [mut start, mut end]: [f64; 2]) -> bool {
        let from = self.covered.partition_point(|run| run[1] < start - PARAMETER_TOLERANCE);
        let to = from + self.covered[from..].partition_point(|run| run[0] <= end + PARAMETER_TOLERANCE);
        if to > from {
            start = start.min(self.covered[from][0]);
            end = end.max(self.covered[to - 1][1]);
        }
        self.covered.splice(from..to, [[start, end]]);
        start == 0.0 && end == 1.0
    }

    /// 🙈️ Whether one hidden run holds the whole range.
    fn hides(&self, [enter, leave]: [f64; 2]) -> bool {
        self.covered.iter().take_while(|run| run[0] <= enter).any(|run| run[1] >= leave)
    }

    /// 🎞️ The next span of the scanned line; visible and hidden spans alternate.
    fn next_span(&mut self) -> Option<([f64; 2], bool)> {
        while self.start < 1.0 {
            let hidden = self.span % 2 == 1;
            let end = self.covered.get(self.span / 2).map_or(1.0, |run| run[usize::from(hidden)]);
            let start = std::mem::replace(&mut self.start, end);
            self.span += 1;
            if end - start > PARAMETER_TOLERANCE {
                return Some(([start, end], hidden));
            }
        }
        None
    }

    pub fn next(&mut self, occluders: &Occluders) -> LineStep {
        if !occluders.scan_step(self) {
            return LineStep::Pending;
        }
        let Some((interval, hidden)) = self.next_span() else { return LineStep::Complete };
        let points = interval.map(|t| std::array::from_fn(|axis| (self.points[0][axis] + t * (self.points[1][axis] - self.points[0][axis])) as f32));
        LineStep::Segment { points, hidden }
    }

    pub fn close_step(&mut self) -> bool {
        self.covered = Vec::new();
        self.walk = None;
        true
    }
}

/// 🖍️ Incremental two-sided background test of one visible span.
pub struct OutlineScan {
    points: Line,
    length: f64,
    sides: VecDeque<ProjectedLine>,
    uncovered: Vec<[f64; 2]>,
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
                while let Some((interval, hidden)) = side.next_span() {
                    if !hidden {
                        self.uncovered.push(interval);
                    }
                }
                self.sides.pop_front();
            }
            return OutlineStep::Pending;
        }
        if !self.complete {
            self.complete = true;
            self.publish();
            return OutlineStep::Pending;
        }
        OutlineStep::Complete
    }

    /// 🪢️ Unites the parts that border the background on either side; what is too short to stand out joins the rest.
    fn publish(&mut self) {
        self.uncovered.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
        let mut outline: Vec<[f64; 2]> = Vec::new();
        for &[start, end] in &self.uncovered {
            match outline.last_mut() {
                Some(last) if start - last[1] <= PARAMETER_TOLERANCE => last[1] = last[1].max(end),
                _ => outline.push([start, end]),
            }
        }
        outline.retain(|&[start, end]| start <= PARAMETER_TOLERANCE && end >= 1.0 - PARAMETER_TOLERANCE || (end - start) * self.length >= OUTLINE_MINIMUM);
        let mut cursor = 0.0;
        for [start, end] in outline {
            if start - cursor > PARAMETER_TOLERANCE {
                self.ready.push_back(([cursor, start], false));
            }
            self.ready.push_back(([start, end], true));
            cursor = end;
        }
        if 1.0 - cursor > PARAMETER_TOLERANCE {
            self.ready.push_back(([cursor, 1.0], false));
        }
    }

    pub fn close_step(&mut self) -> bool {
        if let Some(side) = self.sides.front_mut() {
            if side.close_step() {
                self.sides.pop_front();
            }
            return false;
        }
        self.uncovered = Vec::new();
        self.ready.clear();
        true
    }
}
