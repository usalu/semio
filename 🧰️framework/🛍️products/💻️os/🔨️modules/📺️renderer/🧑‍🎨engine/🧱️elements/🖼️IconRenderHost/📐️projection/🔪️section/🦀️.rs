//! 🔪️ Cuts world triangles with a plane, see https://en.wikipedia.org/wiki/Cross_section_(geometry).
//!
//! The half space the normal points to is removed. The result is the limit of a cut just beyond the plane: a vertex on
//! the plane is kept, a face in the plane stays a surface, and a body standing on the plane is cut with its footprint.
//! Contours are welded per body; the area of a body is the even-odd area of its closed contours, given both as loops
//! and as trapezoids. Contours that do not close give lines only; where two faces of a body meet inside its area there is no line. The result does not depend on the order of the triangles.
//! The React twin is `host-ports/✂️section-cut`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

/// 📍️ A world position or direction.
pub type Point = [f64; 3];
/// 📌️ A position on the y-down sheet.
pub type Point2 = [f64; 2];

const BUDGET: usize = 1024;
const RELATIVE_TOLERANCE: f64 = 1e-6;
const POSITION_NOISE: f64 = 1.0 / (1u64 << 22) as f64;
const NOISE_REACH: f64 = 4096.0;
/// 🔍️ Up to this many contour ends a body is welded by scanning instead of hashing.
const SCANNED: usize = 64;

/// 🗡️ The cutting plane in world space; the normal needs no unit length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub origin: Point,
    pub normal: Point,
}

fn subtract(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Point, b: Point) -> Point {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn length(a: Point) -> f64 {
    dot(a, a).sqrt()
}

fn unit(a: Point) -> Point {
    let size = length(a);
    [a[0] / size, a[1] / size, a[2] / size]
}

/// 🧭️ A finite nonzero direction normalized without overflow or underflow.
pub fn normalize_normal(normal: Point) -> Option<Point> {
    if !normal.iter().all(|value| value.is_finite()) {
        return None;
    }
    let scale = normal.iter().fold(0.0_f64, |largest, value| largest.max(value.abs()));
    if scale == 0.0 {
        return None;
    }
    let scaled = normal.map(|value| value / scale);
    Some(unit(scaled))
}

fn mix(a: Point, b: Point, t: f64) -> Point {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

pub(crate) fn compare(a: &Point, b: &Point) -> std::cmp::Ordering {
    a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])).then(a[2].total_cmp(&b[2]))
}

/// 🧭️ The unit normal of a plane and an orthonormal basis in it.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub origin: Point,
    pub normal: Point,
    pub u: Point,
    pub v: Point,
}

impl Frame {
    /// 🏗️ `None` for a plane without a finite origin or a usable normal.
    pub fn new(plane: Plane) -> Option<Self> {
        if !plane.origin.iter().all(|value| value.is_finite()) {
            return None;
        }
        let normal = normalize_normal(plane.normal)?;
        let helper = if normal[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
        let u = unit(cross(helper, normal));
        Some(Self { origin: plane.origin, normal, u, v: cross(normal, u) })
    }

    /// 📐️ Signed distance from the plane, positive on the removed side.
    pub fn distance(&self, point: Point) -> f64 {
        dot(self.normal, subtract(point, self.origin))
    }

    /// 🪚️ The kept part of a segment; a segment in the plane is kept whole.
    pub fn clip_segment(&self, tolerance: f64, a: Point, b: Point) -> Option<[Point; 2]> {
        let (x, y) = (self.distance(a), self.distance(b));
        match (x > tolerance, y > tolerance) {
            (true, true) => None,
            (false, false) => Some([a, b]),
            (true, false) => {
                let point = mix(b, a, y.min(0.0) / (y.min(0.0) - x));
                (length(subtract(point, b)) > tolerance).then_some([point, b])
            }
            (false, true) => {
                let point = mix(a, b, x.min(0.0) / (x.min(0.0) - y));
                (length(subtract(point, a)) > tolerance).then_some([a, point])
            }
        }
    }
}

/// 🧱️ The cut face of one body; `face` is its first crossed source triangle. `open` are the lines that bound no loop.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub body: u32,
    pub face: usize,
    pub lines: Vec<[Point; 2]>,
    pub open: Vec<[Point; 2]>,
    pub loops: Vec<Vec<Point>>,
    pub triangles: Vec<[Point; 3]>,
}

/// 🗿️ What a cut leaves: per kept triangle its source, barycentric weights, corners and whether its source was crossed,
/// and the cut faces by ascending body.
#[derive(Clone, Debug, Default)]
pub struct Section {
    pub tolerance: f64,
    pub sources: Vec<usize>,
    pub weights: Vec<[[f64; 3]; 3]>,
    pub corners: Vec<[Point; 3]>,
    pub crossed: Vec<bool>,
    pub bodies: Vec<Body>,
}

#[derive(Default)]
struct Raw {
    face: usize,
    segments: Vec<[Point; 2]>,
}

struct Side {
    from: f64,
    to: f64,
    a: Point,
    b: Point,
    height: f64,
}

impl Side {
    fn at(&self, value: f64) -> Point {
        mix(self.a, self.b, ((value - self.from) / (self.to - self.from)).clamp(0.0, 1.0))
    }
}

/// 🎯️ The middle of a line two faces of a body share; without a line where it lies in the area.
struct Seam {
    line: [Point; 2],
    at: f64,
    height: f64,
}

/// 🪜️ The even-odd area of closed contours as triangles, slab by slab along `u`, and the seams that lie in it.
struct Trapezoids {
    body: Body,
    seams: Vec<Seam>,
    asked: usize,
    inside: Vec<[Point; 2]>,
    sides: Vec<Side>,
    stops: Vec<f64>,
    active: Vec<usize>,
    next: usize,
    slab: usize,
}

enum Phase {
    Bounds { index: usize, low: Point, high: Point, reach: f64 },
    Clip { face: usize },
    Assemble,
    Fill(Trapezoids),
    Done,
}

/// 🗜️ One cancellable cut; dropping it cancels.
pub struct SectionCut {
    frame: Frame,
    triangles: Vec<[Point; 3]>,
    bodies: Vec<u32>,
    cuts: BTreeMap<u32, Raw>,
    section: Section,
    phase: Phase,
}

impl SectionCut {
    /// 🏁️ `bodies` holds one identity per triangle; `None` for an unusable plane or unequal lengths.
    pub fn new(plane: Plane, triangles: Vec<[Point; 3]>, bodies: Vec<u32>) -> Option<Self> {
        let frame = Frame::new(plane)?;
        (triangles.len() == bodies.len()).then(|| Self { frame, triangles, bodies, cuts: BTreeMap::new(), section: Section::default(), phase: Phase::Bounds { index: 0, low: [f64::INFINITY; 3], high: [f64::NEG_INFINITY; 3], reach: 0.0 } })
    }

    /// 👣️ Advances about a thousand triangles, one body or a thousand slab sides; `true` when the cut is complete.
    pub fn step(&mut self) -> bool {
        match std::mem::replace(&mut self.phase, Phase::Done) {
            Phase::Bounds { mut index, mut low, mut high, mut reach } => {
                let end = self.triangles.len().min(index + BUDGET);
                for triangle in &self.triangles[index..end] {
                    for point in triangle {
                        for axis in 0..3 {
                            low[axis] = low[axis].min(point[axis]);
                            high[axis] = high[axis].max(point[axis]);
                            reach = reach.max(point[axis].abs());
                        }
                    }
                }
                index = end;
                if index < self.triangles.len() {
                    self.phase = Phase::Bounds { index, low, high, reach };
                } else {
                    let diagonal = if self.triangles.is_empty() { 0.0 } else { length(subtract(high, low)) };
                    self.section.tolerance = (RELATIVE_TOLERANCE * diagonal).max(POSITION_NOISE * reach.min(NOISE_REACH)).max(1e-12);
                    self.phase = Phase::Clip { face: 0 };
                }
                false
            }
            Phase::Clip { face } => {
                let end = self.triangles.len().min(face + BUDGET);
                for index in face..end {
                    self.clip(index);
                }
                self.phase = if end < self.triangles.len() { Phase::Clip { face: end } } else { Phase::Assemble };
                false
            }
            Phase::Assemble => {
                let Some((body, raw)) = self.cuts.pop_first() else {
                    return true;
                };
                self.phase = Phase::Fill(assemble(&self.frame, self.section.tolerance, body, raw));
                false
            }
            Phase::Fill(mut fill) => {
                if fill.step(&self.frame, self.section.tolerance) {
                    if !fill.body.lines.is_empty() {
                        self.section.bodies.push(fill.body);
                    }
                    self.phase = Phase::Assemble;
                } else {
                    self.phase = Phase::Fill(fill);
                }
                false
            }
            Phase::Done => true,
        }
    }

    /// 📊️ Source triangles clipped so far and in all.
    pub fn progress(&self) -> (usize, usize) {
        let done = match self.phase {
            Phase::Bounds { .. } => 0,
            Phase::Clip { face } => face,
            _ => self.triangles.len(),
        };
        (done, self.triangles.len())
    }

    /// 🎁️ The result of a completed cut.
    pub fn finish(mut self) -> Section {
        while !self.step() {}
        self.section
    }

    fn clip(&mut self, face: usize) {
        let points = self.triangles[face];
        let tolerance = self.section.tolerance;
        let distances = points.map(|point| self.frame.distance(point));
        let above = distances.iter().filter(|&&distance| distance > tolerance).count();
        if above == 3 {
            return;
        }
        let section = &mut self.section;
        if above == 0 {
            section.sources.push(face);
            section.weights.push([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
            section.corners.push(points);
            section.crossed.push(false);
            return;
        }
        let mut polygon = [([0.0; 3], [0.0; 3]); 4];
        let mut vertices = 0;
        let mut ends = [[0.0; 3]; 3];
        let mut found = 0;
        for index in 0..3 {
            let next = (index + 1) % 3;
            let keeps = distances[index] <= tolerance;
            if keeps {
                let mut weight = [0.0; 3];
                weight[index] = 1.0;
                polygon[vertices] = (points[index], weight);
                vertices += 1;
            }
            if keeps == (distances[next] <= tolerance) {
                continue;
            }
            let (below, over) = if keeps { (index, next) } else { (next, index) };
            let depth = distances[below].min(0.0);
            let t = depth / (depth - distances[over]);
            let point = mix(points[below], points[over], t);
            ends[found] = point;
            found += 1;
            if t > 0.0 {
                let mut weight = [0.0; 3];
                weight[below] = 1.0 - t;
                weight[over] = t;
                polygon[vertices] = (point, weight);
                vertices += 1;
            }
        }
        for index in 1..vertices.saturating_sub(1) {
            let (a, b, c) = (polygon[0], polygon[index], polygon[index + 1]);
            if !(length(cross(subtract(b.0, a.0), subtract(c.0, a.0))) > tolerance * tolerance) {
                continue;
            }
            section.sources.push(face);
            section.weights.push([a.1, b.1, c.1]);
            section.corners.push([a.0, b.0, c.0]);
            section.crossed.push(true);
        }
        if found == 2 && length(subtract(ends[0], ends[1])) > tolerance {
            self.cuts.entry(self.bodies[face]).or_insert_with(|| Raw { face, segments: Vec::new() }).segments.push([ends[0], ends[1]]);
        }
    }
}

/// 🏃️ Runs a cut to its result.
pub fn cut(plane: Plane, triangles: Vec<[Point; 3]>, bodies: Vec<u32>) -> Option<Section> {
    SectionCut::new(plane, triangles, bodies).map(SectionCut::finish)
}

/// 🧵️ Welds the contour segments of one body and keeps the closed ones as loops.
fn assemble(frame: &Frame, tolerance: f64, body: u32, raw: Raw) -> Trapezoids {
    let weld = 4.0 * tolerance;
    let ends: Vec<Point> = raw.segments.iter().flatten().copied().collect();
    let mut order: Vec<usize> = (0..ends.len()).collect();
    order.sort_by(|&a, &b| compare(&ends[a], &ends[b]));
    let mut vertices: Vec<Point> = Vec::new();
    let mut ids = vec![0usize; ends.len()];
    let mut cells: Option<HashMap<(i64, i64), Vec<usize>>> = (ends.len() > SCANNED).then(HashMap::new);
    let near = |a: Point, b: Point| dot(subtract(a, b), subtract(a, b)) <= weld * weld;
    for index in order {
        let point = ends[index];
        let found = match &mut cells {
            Some(cells) => {
                let (x, y) = ((dot(point, frame.u) / weld).floor() as i64, (dot(point, frame.v) / weld).floor() as i64);
                let found = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (dx, dy))).find_map(|(dx, dy)| cells.get(&(x + dx, y + dy))?.iter().copied().find(|&known| near(vertices[known], point)));
                if found.is_none() {
                    cells.entry((x, y)).or_default().push(vertices.len());
                }
                found
            }
            None => vertices.iter().position(|&known| near(known, point)),
        };
        ids[index] = found.unwrap_or_else(|| {
            vertices.push(point);
            vertices.len() - 1
        });
    }
    let mut uses: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for pair in ids.chunks_exact(2) {
        if pair[0] != pair[1] {
            *uses.entry((pair[0].min(pair[1]), pair[0].max(pair[1]))).or_default() += 1;
        }
    }
    let lines = uses.keys().map(|&(a, b)| [vertices[a], vertices[b]]).collect();
    let mut neighbours = vec![BTreeSet::new(); vertices.len()];
    for (&(a, b), _) in uses.iter().filter(|(_, count)| *count % 2 == 1) {
        neighbours[a].insert(b);
        neighbours[b].insert(a);
    }
    let unlink = |neighbours: &mut Vec<BTreeSet<usize>>, a: usize, b: usize| {
        neighbours[a].remove(&b);
        neighbours[b].remove(&a);
    };
    for vertex in 0..vertices.len() {
        let mut at = vertex;
        while neighbours[at].len() == 1 {
            let next = *neighbours[at].first().expect("one neighbour");
            unlink(&mut neighbours, at, next);
            at = next;
        }
    }
    let mut visited = vec![false; vertices.len()];
    for start in 0..vertices.len() {
        if visited[start] {
            continue;
        }
        let mut component = vec![start];
        visited[start] = true;
        let mut odd = false;
        let mut index = 0;
        while index < component.len() {
            let around = &neighbours[component[index]];
            odd |= around.len() % 2 == 1;
            for &next in around {
                if !visited[next] {
                    visited[next] = true;
                    component.push(next);
                }
            }
            index += 1;
        }
        if odd {
            for vertex in component {
                for next in neighbours[vertex].clone() {
                    unlink(&mut neighbours, vertex, next);
                }
            }
        }
    }
    let mut seams: Vec<Seam> = uses.iter().filter(|(_, count)| *count % 2 == 0).map(|(&(a, b), _)| {
        let middle = mix(vertices[a], vertices[b], 0.5);
        Seam { line: [vertices[a], vertices[b]], at: dot(middle, frame.u), height: dot(middle, frame.v) }
    }).collect();
    seams.sort_by(|p, q| p.at.total_cmp(&q.at));
    let open = uses.keys().filter(|&&(a, b)| !neighbours[a].contains(&b)).map(|&(a, b)| [vertices[a], vertices[b]]).collect();
    let mut sides = Vec::new();
    for (a, around) in neighbours.iter().enumerate() {
        for &b in around.iter().filter(|&&b| a < b) {
            let (x, y) = (dot(vertices[a], frame.u), dot(vertices[b], frame.u));
            let (from, to, a, b) = if x <= y { (x, y, vertices[a], vertices[b]) } else { (y, x, vertices[b], vertices[a]) };
            sides.push(Side { from, to, a, b, height: 0.0 });
        }
    }
    sides.sort_by(|p, q| p.from.total_cmp(&q.from).then_with(|| compare(&p.a, &q.a)).then_with(|| compare(&p.b, &q.b)));
    let mut values: Vec<f64> = sides.iter().flat_map(|side| [side.from, side.to]).collect();
    values.sort_by(f64::total_cmp);
    let mut stops: Vec<f64> = Vec::new();
    for value in values {
        if stops.last().is_none_or(|last| value - last > tolerance) {
            stops.push(value);
        }
    }
    let mut loops = Vec::new();
    let mut emit = |ring: &[usize]| {
        let ring = straightened(ring.iter().map(|&id| vertices[id]).collect(), weld);
        if ring.len() > 2 {
            loops.push(ring);
        }
    };
    for start in 0..vertices.len() {
        while !neighbours[start].is_empty() {
            let mut path = vec![start];
            let mut place = HashMap::from([(start, 0usize)]);
            let mut at = start;
            while let Some(&next) = neighbours[at].first() {
                unlink(&mut neighbours, at, next);
                match place.get(&next) {
                    None => {
                        place.insert(next, path.len());
                        path.push(next);
                    }
                    Some(&seen) => {
                        emit(&path[seen..]);
                        for gone in path.drain(seen + 1..) {
                            place.remove(&gone);
                        }
                    }
                }
                at = next;
            }
        }
    }
    Trapezoids { body: Body { body, face: raw.face, lines, open, loops, triangles: Vec::new() }, seams, asked: 0, inside: Vec::new(), sides, stops, active: Vec::new(), next: 0, slab: 0 }
}

/// 📏️ Drops the vertices a closed loop passes straight through.
pub(crate) fn straightened(ring: Vec<Point>, tolerance: f64) -> Vec<Point> {
    let straight = |a: Point, b: Point, c: Point| {
        let along = subtract(c, a);
        length(cross(subtract(b, a), along)) <= tolerance * length(along) && dot(subtract(b, a), subtract(c, b)) >= 0.0
    };
    let mut kept: Vec<Point> = Vec::with_capacity(ring.len());
    for point in ring {
        while kept.len() > 1 && straight(kept[kept.len() - 2], kept[kept.len() - 1], point) {
            kept.pop();
        }
        kept.push(point);
    }
    while kept.len() > 2 && straight(kept[kept.len() - 2], kept[kept.len() - 1], kept[0]) {
        kept.pop();
    }
    let mut first = 0;
    while kept.len() - first > 2 && straight(kept[kept.len() - 1], kept[first], kept[first + 1]) {
        first += 1;
    }
    kept.split_off(first)
}

impl Trapezoids {
    fn step(&mut self, frame: &Frame, tolerance: f64) -> bool {
        let mut work = 0;
        while self.slab + 1 < self.stops.len() {
            if work >= BUDGET {
                return false;
            }
            let (left, right) = (self.stops[self.slab], self.stops[self.slab + 1]);
            let middle = (left + right) / 2.0;
            while self.next < self.sides.len() && self.sides[self.next].from < middle {
                self.active.push(self.next);
                self.next += 1;
            }
            let sides = &mut self.sides;
            self.active.retain(|&side| sides[side].to > middle);
            work += self.fill(frame, tolerance, left, right);
            self.slab += 1;
        }
        if !self.inside.is_empty() {
            self.inside.sort_by(|a, b| compare(&a[0], &b[0]).then_with(|| compare(&a[1], &b[1])));
            let inside = std::mem::take(&mut self.inside);
            let outside = |line: &[Point; 2]| inside.binary_search_by(|seam| compare(&seam[0], &line[0]).then_with(|| compare(&seam[1], &line[1]))).is_err();
            self.body.lines.retain(outside);
            self.body.open.retain(outside);
        }
        true
    }

    fn fill(&mut self, frame: &Frame, tolerance: f64, left: f64, right: f64) -> usize {
        let middle = (left + right) / 2.0;
        let sides = &mut self.sides;
        for &side in &self.active {
            sides[side].height = dot(sides[side].at(middle), frame.v);
        }
        self.active.sort_by(|&p, &q| sides[p].height.total_cmp(&sides[q].height));
        let mut work = self.active.len() + 1;
        if let Some(split) = self.crossing(frame, tolerance, [left, middle, right]) {
            return work + self.fill(frame, tolerance, left, split) + self.fill(frame, tolerance, split, right);
        }
        while let Some(seam) = self.seams.get(self.asked).filter(|seam| seam.at < right) {
            if seam.at >= left && self.active.iter().filter(|&&side| dot(self.sides[side].at(seam.at), frame.v) < seam.height).count() % 2 == 1 {
                self.inside.push(seam.line);
            }
            work += self.active.len();
            self.asked += 1;
        }
        for pair in self.active.chunks_exact(2) {
            let (low, top) = (&self.sides[pair[0]], &self.sides[pair[1]]);
            let (a, b, c, d) = (low.at(left), low.at(right), top.at(right), top.at(left));
            for triangle in [[a, b, c], [a, c, d]] {
                if length(cross(subtract(triangle[1], triangle[0]), subtract(triangle[2], triangle[0]))) > tolerance * tolerance {
                    self.body.triangles.push(triangle);
                }
            }
        }
        work
    }

    /// ✖️ Where two neighbours of a slab, ordered at its middle, change places inside it.
    fn crossing(&self, frame: &Frame, tolerance: f64, [left, middle, right]: [f64; 3]) -> Option<f64> {
        self.active.windows(2).find_map(|pair| {
            let (low, top) = (&self.sides[pair[0]], &self.sides[pair[1]]);
            let gap = top.height - low.height;
            [left, right].into_iter().find_map(|end| {
                let other = dot(top.at(end), frame.v) - dot(low.at(end), frame.v);
                let value = middle + (end - middle) * gap / (gap - other);
                (other < -tolerance && value - left > tolerance && right - value > tolerance).then_some(value)
            })
        })
    }
}

/// 📏️ The separate pieces of an even-odd area whose contours do not cross, in the order of their outer contours: the loops of
/// an outer contour and its holes, and the piece's width: the shorter side of the rectangle with its area and the length
/// of its contours, or the root of its area where no rectangle has both.
pub fn pieces(loops: &[Vec<Point2>]) -> Vec<(Vec<usize>, f64)> {
    fn edges(ring: &[Point2]) -> impl Iterator<Item = (Point2, Point2)> + '_ {
        (0..ring.len()).map(|at| (ring[at], ring[(at + 1) % ring.len()]))
    }
    let boxes: Vec<[f64; 4]> = loops.iter().map(|ring| ring.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])])).collect();
    let holds = |ring: usize, [x, y]: Point2| {
        let [left, top, right, bottom] = boxes[ring];
        x >= left && x <= right && y >= top && y <= bottom && edges(&loops[ring]).filter(|(a, b)| (a[1] > y) != (b[1] > y) && x < a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1])).count() % 2 == 1
    };
    let around: Vec<Vec<usize>> = loops.iter().enumerate().map(|(index, ring)| {
        if ring.len() < 3 {
            return Vec::new();
        }
        let probe = [(ring[0][0] + ring[1][0]) * 0.5, (ring[0][1] + ring[1][1]) * 0.5];
        (0..loops.len()).filter(|&other| other != index && holds(other, probe)).collect()
    }).collect();
    let mut members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for index in (0..loops.len()).filter(|&index| loops[index].len() > 2) {
        let depth = around[index].len();
        let outer = if depth % 2 == 0 { index } else { around[index].iter().copied().find(|&other| around[other].len() + 1 == depth).unwrap_or(index) };
        members.entry(outer).or_default().push(index);
    }
    members.into_iter().map(|(outer, rings)| {
        let (mut area, mut length) = (0.0, 0.0);
        for &ring in &rings {
            let twice: f64 = edges(&loops[ring]).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum();
            area += if ring == outer { 0.5 } else { -0.5 } * twice.abs();
            length += edges(&loops[ring]).map(|(a, b)| (b[0] - a[0]).hypot(b[1] - a[1])).sum::<f64>();
        }
        let (area, rest) = (f64::max(area, 0.0), length * length - 16.0 * area);
        (rings, if rest >= 0.0 { (length - rest.sqrt()) / 4.0 } else { area.sqrt() })
    }).collect()
}

/// ▨️ Parallel lines `spacing` apart, counter-clockwise by `degrees` on a y-down sheet and anchored at its origin, clipped
/// to the even-odd area of closed loops and to `bounds` (minimum x, minimum y, maximum x, maximum y).
pub struct Hatching {
    loops: Vec<Vec<Point2>>,
    spacing: f64,
    direction: Point2,
    across: Point2,
    bounds: [f64; 4],
    range: [i64; 2],
    crossings: BTreeMap<i64, Vec<f64>>,
    at: usize,
    segments: Vec<[Point2; 2]>,
}

impl Hatching {
    /// 🖊️ A spacing that is not positive gives no lines.
    pub fn new(loops: Vec<Vec<Point2>>, spacing: f64, degrees: f64, bounds: [f64; 4]) -> Self {
        let (sine, cosine) = degrees.to_radians().sin_cos();
        let across = [sine, cosine];
        let [left, top, right, bottom] = bounds;
        let window = [[left, top], [right, top], [left, bottom], [right, bottom]].map(|p| p[0] * across[0] + p[1] * across[1]);
        let range = if spacing > 0.0 { [(window.into_iter().fold(f64::INFINITY, f64::min) / spacing).ceil() as i64, (window.into_iter().fold(f64::NEG_INFINITY, f64::max) / spacing).floor() as i64] } else { [1, 0] };
        Self { loops, spacing, direction: [cosine, -sine], across, bounds, range, crossings: BTreeMap::new(), at: 0, segments: Vec::new() }
    }

    /// 👟️ Advances one loop or one line; `true` when all lines are clipped.
    pub fn step(&mut self) -> bool {
        if let Some(ring) = self.loops.get(self.at) {
            let offset = |p: Point2| p[0] * self.across[0] + p[1] * self.across[1];
            let along = |p: Point2| p[0] * self.direction[0] + p[1] * self.direction[1];
            for index in 0..ring.len() {
                let (a, b) = (ring[index], ring[(index + 1) % ring.len()]);
                let (x, y) = (offset(a), offset(b));
                if x == y {
                    continue;
                }
                let high = x.max(y);
                let mut line = self.range[0].max((x.min(y) / self.spacing).ceil() as i64);
                while line <= self.range[1] && (line as f64) * self.spacing < high {
                    let t = (line as f64 * self.spacing - x) / (y - x);
                    self.crossings.entry(line).or_default().push(along(a) + (along(b) - along(a)) * t);
                    line += 1;
                }
            }
            self.at += 1;
            return false;
        }
        let Some((line, mut values)) = self.crossings.pop_first() else {
            return true;
        };
        values.sort_by(f64::total_cmp);
        let base = [self.across[0] * line as f64 * self.spacing, self.across[1] * line as f64 * self.spacing];
        let [left, top, right, bottom] = self.bounds;
        let (mut enter, mut leave) = (f64::NEG_INFINITY, f64::INFINITY);
        for (axis, from, to) in [(0, left, right), (1, top, bottom)] {
            let speed: f64 = self.direction[axis];
            if speed.abs() < 1e-12 {
                if base[axis] < from || base[axis] > to {
                    leave = f64::NEG_INFINITY;
                }
                continue;
            }
            let (a, b) = ((from - base[axis]) / speed, (to - base[axis]) / speed);
            enter = enter.max(a.min(b));
            leave = leave.min(a.max(b));
        }
        let point = |t: f64| [base[0] + self.direction[0] * t, base[1] + self.direction[1] * t];
        for pair in values.chunks_exact(2) {
            let (from, to) = (pair[0].max(enter), pair[1].min(leave));
            if to - from > 1e-9 {
                self.segments.push([point(from), point(to)]);
            }
        }
        false
    }

    /// 🎀️ All hatch segments, by line and then along it.
    pub fn finish(mut self) -> Vec<[Point2; 2]> {
        while !self.step() {}
        self.segments
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🔪️section/🦀️.rs"]
mod tests;
