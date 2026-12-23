//! 🧩️ Unites the cut faces of touching or overlapping bodies, see https://en.wikipedia.org/wiki/Boolean_operations_on_polygons.
//!
//! Corners of different bodies that lie within the section tolerance become one, then the arrangement of all contours is
//! labelled and only borders between covered and open areas remain. Corners of the input keep their exact position.
//! The React twin is `host-ports/🧩️section-union`.

use std::collections::BTreeMap;

use super::{
    hash::Map,
    regions::{RegionStep, Regions},
    section::{compare, dot, straightened, Body, Frame, Point},
};

/// 🏝️ One connected area; the first loop is its outline, further loops are holes.
pub type Area = Vec<Vec<Point>>;

/// 📏️ Section tolerances per unit of the snap grid, and grid units per pixel of the region kernel.
const UNIT: f64 = 2.0;
const SCALE: f64 = 1024.0;
const WELD: i64 = 2;
const BUDGET: usize = 1024;

struct Reach {
    index: usize,
    low: [f64; 2],
    high: [f64; 2],
}

/// 🫂️ Groups faces of equal keys whose boxes in the plane touch, in bounded steps; groups and their members ascend.
pub struct Touching {
    keys: Vec<u32>,
    boxes: Vec<Reach>,
    parents: Vec<usize>,
    active: Map<u32, Vec<usize>>,
    next: usize,
}

impl Touching {
    pub fn new<'a>(frame: &Frame, tolerance: f64, faces: impl Iterator<Item = (&'a Body, u32)>) -> Self {
        let reach = UNIT * tolerance;
        let (mut keys, mut boxes) = (Vec::new(), Vec::new());
        for (index, (body, key)) in faces.enumerate() {
            keys.push(key);
            if !body.loops.is_empty() {
                let [low, high] = extent(frame, body.loops.iter().flatten());
                boxes.push(Reach { index, low: low.map(|value| value - reach), high: high.map(|value| value + reach) });
            }
        }
        boxes.sort_by(|a, b| a.low[0].total_cmp(&b.low[0]).then(a.index.cmp(&b.index)));
        Self { parents: (0..keys.len()).collect(), keys, boxes, active: Map::default(), next: 0 }
    }

    fn root(&mut self, mut index: usize) -> usize {
        while self.parents[index] != index {
            self.parents[index] = self.parents[self.parents[index]];
            index = self.parents[index];
        }
        index
    }

    /// 👣️ Compares some boxes; the groups once all are compared.
    pub fn step(&mut self) -> Option<Vec<Vec<usize>>> {
        let mut work = 0;
        while work < BUDGET {
            let Some(reach) = self.boxes.get(self.next) else {
                let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
                for index in 0..self.keys.len() {
                    let first = self.root(index);
                    groups.entry(first).or_default().push(index);
                }
                return Some(groups.into_values().collect());
            };
            let (index, low, high) = (reach.index, reach.low, reach.high);
            let mut open = self.active.remove(&self.keys[index]).unwrap_or_default();
            open.retain(|&other| self.boxes[other].high[0] >= low[0]);
            work += open.len() + 1;
            for &other in &open {
                if self.boxes[other].low[1] <= high[1] && self.boxes[other].high[1] >= low[1] {
                    let [a, b] = [self.root(self.boxes[other].index), self.root(index)];
                    self.parents[a.max(b)] = a.min(b);
                }
            }
            open.push(self.next);
            self.active.insert(self.keys[index], open);
            self.next += 1;
        }
        None
    }
}

enum Phase {
    Weld(usize),
    Bound(usize, usize),
    Cover(usize),
    Arrange,
}

/// 🤝️ The areas that at least one of the faces covers, found in bounded steps; the area of a face is the even-odd area of its loops.
pub struct SectionUnion {
    frame: Frame,
    unit: f64,
    middle: [f64; 2],
    corners: Vec<Point>,
    ends: Vec<usize>,
    triangles: Vec<[Point; 3]>,
    grid: Vec<[i64; 2]>,
    order: Vec<usize>,
    welded: Vec<usize>,
    cells: Map<[i64; 2], Vec<usize>>,
    kept: Map<[i64; 2], Point>,
    regions: Regions,
    phase: Phase,
}

impl SectionUnion {
    pub fn new<'a>(frame: Frame, tolerance: f64, faces: impl Iterator<Item = &'a Body>) -> Self {
        let unit = UNIT * tolerance;
        let (mut corners, mut ends, mut triangles) = (Vec::new(), Vec::new(), Vec::new());
        for body in faces {
            for ring in &body.loops {
                corners.extend_from_slice(ring);
                ends.push(corners.len());
            }
            triangles.extend_from_slice(&body.triangles);
        }
        let [low, high] = extent(&frame, corners.iter());
        let middle = [0, 1].map(|axis| if corners.is_empty() { 0.0 } else { (low[axis] + high[axis]) / 2.0 });
        let grid: Vec<[i64; 2]> = corners.iter().map(|&point| snap(&frame, middle, unit, point)).collect();
        let mut order: Vec<usize> = (0..corners.len()).collect();
        order.sort_by(|&a, &b| grid[a].cmp(&grid[b]).then_with(|| compare(&corners[a], &corners[b])));
        let size = [0, 1].map(|axis| if corners.is_empty() { 0 } else { (((high[axis] - low[axis]) / 2.0 / unit + 4.0) / (SCALE / 2.0)).ceil() as u32 });
        Self { frame, unit, middle, welded: vec![0; corners.len()], corners, ends, triangles, grid, order, cells: Map::default(), kept: Map::default(), regions: Regions::new((size[0], size[1])), phase: Phase::Weld(0) }
    }

    /// 👟️ Advances about a thousand corners or triangles; the areas once complete.
    pub fn step(&mut self) -> Option<Vec<Area>> {
        match self.phase {
            Phase::Weld(from) => {
                let end = self.order.len().min(from + BUDGET);
                (from..end).for_each(|rank| self.weld(rank));
                self.phase = if end < self.order.len() { Phase::Weld(end) } else { Phase::Bound(0, 0) };
            }
            Phase::Bound(ring, first) => {
                let (mut ring, mut first, mut work) = (ring, first, 0);
                while work < BUDGET {
                    let Some(&end) = self.ends.get(ring) else {
                        self.phase = Phase::Cover(0);
                        return None;
                    };
                    for index in first..end {
                        let next = if index + 1 < end { index + 1 } else { first };
                        let points = [index, next].map(|corner| pixel(self.grid[self.welded[corner]]));
                        self.regions.add_boundary(points, true);
                    }
                    work += end - first;
                    first = end;
                    ring += 1;
                }
                self.phase = Phase::Bound(ring, first);
            }
            Phase::Cover(from) => {
                let end = self.triangles.len().min(from + BUDGET);
                for triangle in &self.triangles[from..end] {
                    self.regions.add_surface(triangle.map(|point| pixel(snap(&self.frame, self.middle, self.unit, point))), 0);
                }
                self.phase = if end < self.triangles.len() { Phase::Cover(end) } else { Phase::Arrange };
            }
            Phase::Arrange => {
                if let RegionStep::Finished(regions) = self.regions.step() {
                    return Some(regions.into_iter().filter_map(|region| self.area(region.loops)).collect());
                }
            }
        }
        None
    }

    fn weld(&mut self, rank: usize) {
        let index = self.order[rank];
        let [x, y] = self.grid[index];
        let mut found: Option<usize> = None;
        for column in (x - WELD) >> 2..=(x + WELD) >> 2 {
            for row in (y - WELD) >> 2..=(y + WELD) >> 2 {
                for &known in self.cells.get(&[column, row]).into_iter().flatten() {
                    let [u, v] = self.grid[self.order[known]];
                    if found.is_none_or(|found| known < found) && (u - x).pow(2) + (v - y).pow(2) <= WELD * WELD {
                        found = Some(known);
                    }
                }
            }
        }
        let kept = found.unwrap_or_else(|| {
            self.cells.entry([x >> 2, y >> 2]).or_default().push(rank);
            self.kept.insert([x, y], self.corners[index]);
            rank
        });
        self.welded[index] = self.order[kept];
    }

    fn area(&self, loops: Vec<Vec<[f64; 2]>>) -> Option<Area> {
        if sliver(&loops[0]) {
            return None;
        }
        let world = |[x, y]: [f64; 2]| {
            let at = [x * SCALE, y * SCALE];
            self.kept.get(&at.map(|value| value as i64)).copied().unwrap_or_else(|| self.raised([0, 1].map(|axis| self.middle[axis] + at[axis] * self.unit)))
        };
        let wide: Area = loops.iter().filter(|ring| !sliver(ring)).map(|ring| straightened(ring.iter().map(|&point| world(point)).collect(), 2.0 * self.unit)).filter(|ring| ring.len() > 2).collect();
        (!wide.is_empty()).then_some(wide)
    }

    /// 📌️ The point of the plane at two coordinates of its basis.
    fn raised(&self, [x, y]: [f64; 2]) -> Point {
        let Frame { origin, normal, u, v } = self.frame;
        let height = dot(normal, origin);
        std::array::from_fn(|axis| u[axis] * x + v[axis] * y + normal[axis] * height)
    }
}

fn extent<'a>(frame: &Frame, points: impl Iterator<Item = &'a Point>) -> [[f64; 2]; 2] {
    points.fold([[f64::INFINITY; 2], [f64::NEG_INFINITY; 2]], |[low, high], &point| {
        let at = [dot(point, frame.u), dot(point, frame.v)];
        [[low[0].min(at[0]), low[1].min(at[1])], [high[0].max(at[0]), high[1].max(at[1])]]
    })
}

fn snap(frame: &Frame, middle: [f64; 2], unit: f64, point: Point) -> [i64; 2] {
    let at = [dot(point, frame.u), dot(point, frame.v)];
    [0, 1].map(|axis| ((at[axis] - middle[axis]) / unit + 0.5).floor() as i64)
}

fn pixel([x, y]: [i64; 2]) -> [f64; 3] {
    [x as f64 / SCALE, y as f64 / SCALE, 0.0]
}

/// 🪡️ Whether a loop is nowhere wider than the welding distance on average: the seam of two contours, not an area.
fn sliver(ring: &[[f64; 2]]) -> bool {
    let [x, y] = ring[0];
    let (mut area, mut length) = (0.0, 0.0);
    for index in 0..ring.len() {
        let (a, b) = (ring[index], ring[(index + 1) % ring.len()]);
        area += (a[0] - x) * (b[1] - y) - (a[1] - y) * (b[0] - x);
        length += (b[0] - a[0]).hypot(b[1] - a[1]);
    }
    area.abs() * SCALE <= 2.0 * length
}

#[cfg(test)]
#[path = "../🧪️tests/🧩️union/🦀️.rs"]
mod tests;
