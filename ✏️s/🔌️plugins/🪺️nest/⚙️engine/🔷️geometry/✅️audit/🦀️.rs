//! 🔶️ Independent indexed material regions and resumable exact conflict traversal.

use crate::problem::{Contour, Edge, Point};
use semio_s_plugin_nest_foundation::{trig, ViolationKind};

/// 🤏️ Rounding allowance on every distance.
pub const EPSILON: f64 = 2e-8;
type Ring = Vec<Point>;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
mod flatten_bounds_tests {
    use super::*;

    #[test]
    fn staged_bounds_match_finished_ring() {
        let contours = [
            Contour::polygon(&[[0., 0.]]),
            Contour::polygon(&[[0., 0.], [3., 0.], [1., 2.], [-5e-10, -5e-10]]),
            Contour::rectangle(3., 2.),
            Contour::circle([2., 4.], 3.),
        ];
        for contour in contours {
            for budget in [1, 3, 32] {
                let mut cursor = AuditFlattenCursor::new(contour.start, 0.01);
                while !cursor.advance(&contour, budget).1 {}
                let (ring, bounds) = cursor.into_ring_with_bounds().ok().unwrap();
                assert_eq!(bounds, AuditBounds::of(std::slice::from_ref(&ring)));
            }
        }
    }

    #[test]
    fn staged_region_matches_batch_and_retires() {
        let outer = vec![[0., 0.], [3., 0.], [3., 2.], [2., 1.], [1., 2.], [0., 2.]];
        let hole = vec![[1., 0.5], [2., 0.5], [2., 0.7], [1., 0.7]];
        for rings in [vec![], vec![vec![]], vec![vec![[2., 3.]]], vec![outer.clone()], vec![outer, vec![], hole]] {
            let bounds = AuditBounds::of(&rings);
            let expected = AuditRegion::new(rings.clone());
            for budget in [1, 2, 7, 100] {
                let mut cursor = AuditRegionPreparation::new(rings.clone(), bounds);
                assert_eq!(cursor.advance(0), (0, false));
                loop {
                    let (spent, done) = cursor.advance(budget);
                    assert!(spent <= budget);
                    if done { break; }
                }
                let actual = cursor.into_region().ok().unwrap();
                assert_eq!(actual.rings(), expected.rings());
                assert_eq!(actual.bounds(), expected.bounds());
                assert_eq!(actual.indexed_edges(), expected.indexed_edges());
                assert_eq!(actual.probes(), expected.probes());
            }
            for steps in [0, 3, 10, 30] {
                let mut cursor = AuditRegionPreparation::new(rings.clone(), bounds);
                cursor.advance(steps);
                while cursor.retire_one() {}
                assert!(cursor.rings.is_empty() && cursor.levels.is_empty() && cursor.hits.is_empty() && cursor.indexed.is_empty() && cursor.probes.is_empty());
            }
        }
    }

    #[test]
    fn staged_sort_preserves_total_order_and_stability() {
        let inputs = [vec![], vec![0.], vec![f64::NAN, -0., 0., f64::NEG_INFINITY, 2., f64::from_bits(0xfff8000000000001), 2., f64::INFINITY]];
        for values in inputs {
            let rows: Vec<_> = values.into_iter().enumerate().map(|(i, value)| (value, i)).collect();
            let mut expected = rows.clone();
            expected.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut sorter = StableSort::new(rows);
            while !sorter.advance(|a, b| a.0.total_cmp(&b.0)) {}
            assert_eq!(sorter.source.iter().map(|(v, i)| (v.to_bits(), i)).collect::<Vec<_>>(), expected.iter().map(|(v, i)| (v.to_bits(), i)).collect::<Vec<_>>());
        }
        for n in 0..128 {
            let rows: Vec<_> = (0..n).map(|i| (((i * 37 + n * 11) % 17) as f64, i)).collect();
            let mut expected = rows.clone();
            expected.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut sorter = StableSort::new(rows);
            while !sorter.advance(|a, b| a.0.total_cmp(&b.0)) {}
            assert_eq!(sorter.source, expected);
        }
    }
}

enum AuditCurve {
    Arc { to: Point, centre: Point, half: f64, spoke: Point },
    Quadratic { from: Point, control: Point, to: Point },
    Cubic { from: Point, first: Point, second: Point, to: Point },
}

/// 🪡️ Retained independent audit flattening of one immutable contour.
pub struct AuditFlattenCursor {
    fine: f64,
    ring: Vec<Point>,
    bounds: AuditBounds,
    from: Point,
    edge: usize,
    curve: Option<AuditCurve>,
    sample: usize,
    count: usize,
    done: bool,
}

impl AuditFlattenCursor {
    /// 🧹️ Retires one accumulated point; the cursor must not be resumed afterward.
    pub fn retire_one(&mut self) -> bool { self.ring.pop().is_some() }

    /// 🌱️ Starts an audit contour using the auditor's finer tolerance.
    pub fn new(start: Point, tolerance: f64) -> Self {
        Self { fine: tolerance / 10.0, ring: vec![start], bounds: AuditBounds::empty(), from: start, edge: 0, curve: None, sample: 0, count: 0, done: false }
    }

    fn push(&mut self, point: Point) {
        if self.ring.last().is_none_or(|last| !((point[0] - last[0]).abs() <= 1e-9 && (point[1] - last[1]).abs() <= 1e-9)) {
            if let Some(&last) = self.ring.last() { self.bounds.add(last); }
            self.ring.push(point);
        }
    }

    /// ⏱️ Emits at most one sample or performs one transition per unit; keep the contour unchanged.
    pub fn advance(&mut self, contour: &Contour, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget && !self.done {
            if let Some(curve) = &self.curve {
                let i = self.sample;
                let count = self.count;
                let point = match *curve {
                    AuditCurve::Arc { centre, half, spoke, .. } if i < count => {
                        let (s, c) = trig::sin_cos(2.0 * half * i as f64 / count as f64);
                        [centre[0] + spoke[0] * c - spoke[1] * s, centre[1] + spoke[0] * s + spoke[1] * c]
                    }
                    AuditCurve::Arc { to, .. } => to,
                    AuditCurve::Quadratic { from, control, to } => {
                        let t = i as f64 / count as f64;
                        [0, 1].map(|k| (1.0 - t) * ((1.0 - t) * from[k] + t * control[k]) + t * ((1.0 - t) * control[k] + t * to[k]))
                    }
                    AuditCurve::Cubic { from, first, second, to } => {
                        let t = i as f64 / count as f64;
                        let u = 1.0 - t;
                        [0, 1].map(|k| u * u * u * from[k] + 3.0 * u * u * t * first[k] + 3.0 * u * t * t * second[k] + t * t * t * to[k])
                    }
                };
                self.push(point);
                if i == count {
                    self.from = contour.edges[self.edge].to();
                    self.edge += 1;
                    self.curve = None;
                } else { self.sample += 1; }
            } else if let Some(edge) = contour.edges.get(self.edge).copied() {
                let pieces = |length: f64| ((length / self.fine.sqrt()).ceil() as usize).clamp(8, 2048);
                match edge {
                    Edge::Line { to } | Edge::Arc { to, bulge: 0.0 } => { self.push(to); self.from = to; self.edge += 1; }
                    Edge::Arc { to, bulge } => {
                        let chord = [to[0] - self.from[0], to[1] - self.from[1]];
                        let length = chord[0].hypot(chord[1]);
                        let half = 2.0 * trig::atan2(bulge, 1.0);
                        let (sine, cosine) = trig::sin_cos(half);
                        let radius = length / (2.0 * sine);
                        let centre = [(self.from[0] + to[0]) * 0.5 - chord[1] / length * radius * cosine, (self.from[1] + to[1]) * 0.5 + chord[0] / length * radius * cosine];
                        self.count = pieces((radius * half).abs() * 2.0);
                        self.curve = Some(AuditCurve::Arc { to, centre, half, spoke: [self.from[0] - centre[0], self.from[1] - centre[1]] });
                        self.sample = 1;
                    }
                    Edge::Quadratic { control, to } => {
                        self.count = pieces((control[0] - self.from[0]).hypot(control[1] - self.from[1]) + (to[0] - control[0]).hypot(to[1] - control[1]));
                        self.curve = Some(AuditCurve::Quadratic { from: self.from, control, to });
                        self.sample = 1;
                    }
                    Edge::Cubic { first, second, to } => {
                        self.count = pieces((first[0] - self.from[0]).hypot(first[1] - self.from[1]) + (second[0] - first[0]).hypot(second[1] - first[1]) + (to[0] - second[0]).hypot(to[1] - second[1]));
                        self.curve = Some(AuditCurve::Cubic { from: self.from, first, second, to });
                        self.sample = 1;
                    }
                }
            } else {
                if self.ring.len() > 1 && (self.ring[0][0] - self.ring[self.ring.len() - 1][0]).abs() <= 1e-9 && (self.ring[0][1] - self.ring[self.ring.len() - 1][1]).abs() <= 1e-9 { self.ring.pop(); }
                if let Some(&last) = self.ring.last() { self.bounds.add(last); }
                self.done = true;
            }
            spent += 1;
        }
        (spent, self.done)
    }

    /// 📤️ Returns the completed ring or the unfinished cursor.
    pub fn into_ring(self) -> Result<Vec<Point>, Self> {
        if self.done { Ok(self.ring) } else { Err(self) }
    }

    /// 📦️ Returns the completed ring and its exact bounds or the unfinished cursor.
    pub fn into_ring_with_bounds(self) -> Result<(Vec<Point>, AuditBounds), Self> {
        if self.done { Ok((self.ring, self.bounds)) } else { Err(self) }
    }
}

/// ▫️ Bounds used to enumerate potential pairs on a single sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AuditBounds {
    pub low: Point,
    pub high: Point,
}

type Bounds = AuditBounds;

impl Bounds {
    fn empty() -> Self { Self { low: [f64::INFINITY; 2], high: [f64::NEG_INFINITY; 2] } }

    fn add(&mut self, point: Point) {
        for axis in 0..2 {
            self.low[axis] = self.low[axis].min(point[axis]);
            self.high[axis] = self.high[axis].max(point[axis]);
        }
    }

    /// 📐️ Finds the enclosing bounds of the supplied rings.
    pub fn of(rings: &[Vec<Point>]) -> Self {
        let mut bounds = Self::empty();
        for point in rings.iter().flatten() {
            bounds.add(*point);
        }
        bounds
    }

    /// ↔️ Whether the bounds are separated by more than `gap` on an axis.
    pub fn apart(&self, other: &Self, gap: f64) -> bool {
        (0..2).any(|axis| self.low[axis] > other.high[axis] + gap || other.low[axis] > self.high[axis] + gap)
    }
}

/// 🔶️ Prepared even-odd material rings used by the independent auditor.
pub struct AuditRegion {
    rings: Vec<Ring>,
    bounds: Bounds,
    edges: Vec<(Point, Point)>,
    /// 📍️ Points strictly inside the material, used when boundaries merely touch.
    probes: Vec<Point>,
}

type Region = AuditRegion;

struct StableSort<T> {
    source: Vec<T>,
    target: Vec<T>,
    width: usize,
    start: usize,
    left: usize,
    right: usize,
}

impl<T: Copy> StableSort<T> {
    fn new(source: Vec<T>) -> Self {
        let target = Vec::with_capacity(source.len());
        Self { source, target, width: 1, start: 0, left: 0, right: 1 }
    }

    fn advance(&mut self, compare: impl Fn(&T, &T) -> std::cmp::Ordering) -> bool {
        let n = self.source.len();
        if self.width >= n { return true; }
        if self.start >= n {
            std::mem::swap(&mut self.source, &mut self.target);
            self.target.clear();
            self.width = self.width.saturating_mul(2);
            self.start = 0;
            self.left = 0;
            self.right = self.width.min(n);
            return self.width >= n;
        }
        let mid = self.start.saturating_add(self.width).min(n);
        let end = mid.saturating_add(self.width).min(n);
        if self.left == mid && self.right == end {
            self.start = end;
            self.left = end;
            self.right = end.saturating_add(self.width).min(n);
        } else if self.right == end || (self.left < mid && !compare(&self.source[self.left], &self.source[self.right]).is_gt()) {
            self.target.push(self.source[self.left]);
            self.left += 1;
        } else {
            self.target.push(self.source[self.right]);
            self.right += 1;
        }
        false
    }

    fn retire_one(&mut self) -> bool { self.source.pop().is_some() || self.target.pop().is_some() }
}

enum RegionPreparationStage { Levels, SortLevels, DedupLevels, Band, Hits, SortHits, Interior, Edges, SortEdges, Done }

/// 🏗️ Retained preparation of independently flattened material rings.
pub struct AuditRegionPreparation {
    rings: Vec<Ring>,
    ring: usize,
    bounds: AuditBounds,
    levels: Vec<f64>,
    hits: Vec<f64>,
    indexed: Vec<(Point, Point)>,
    probes: Vec<Point>,
    level_sort: Option<StableSort<f64>>,
    hit_sort: Option<StableSort<f64>>,
    edge_sort: Option<StableSort<(Point, Point)>>,
    index: usize,
    kept: usize,
    band: Option<(f64, f64)>,
    stage: RegionPreparationStage,
}

impl AuditRegionPreparation {
    /// 🌱️ Takes finished rings and their previously computed bounds.
    pub fn new(rings: Vec<Vec<Point>>, bounds: AuditBounds) -> Self {
        Self { rings, ring: 0, bounds, levels: Vec::new(), hits: Vec::new(), indexed: Vec::new(), probes: Vec::new(), level_sort: None, hit_sort: None, edge_sort: None, index: 0, kept: 0, band: None, stage: RegionPreparationStage::Levels }
    }

    /// 🧹️ Retires one retained entry; the preparation must not be resumed afterward.
    pub fn retire_one(&mut self) -> bool {
        if let Some(ring) = self.rings.last_mut() {
            if ring.pop().is_none() { self.rings.pop(); }
            return true;
        }
        self.levels.pop().is_some() || self.hits.pop().is_some() || self.indexed.pop().is_some() || self.probes.pop().is_some() || self.level_sort.as_mut().is_some_and(|s| s.retire_one()) || self.hit_sort.as_mut().is_some_and(|s| s.retire_one()) || self.edge_sort.as_mut().is_some_and(|s| s.retire_one())
    }

    /// ⏱️ Advances at most `budget` entries, merge outputs or transitions.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget && !matches!(self.stage, RegionPreparationStage::Done) {
            let scans_rings = matches!(self.stage, RegionPreparationStage::Levels | RegionPreparationStage::Hits | RegionPreparationStage::Edges);
            if scans_rings && self.rings.get(self.ring).is_some_and(|ring| self.index == ring.len()) {
                self.ring += 1;
                self.index = 0;
                spent += 1;
                continue;
            }
            match self.stage {
                RegionPreparationStage::Levels if self.ring < self.rings.len() => { self.levels.push(self.rings[self.ring][self.index][1]); self.index += 1; }
                RegionPreparationStage::Levels => { self.level_sort = Some(StableSort::new(std::mem::take(&mut self.levels))); self.stage = RegionPreparationStage::SortLevels; }
                RegionPreparationStage::SortLevels => {
                    if self.level_sort.as_mut().unwrap().advance(f64::total_cmp) {
                        self.levels = self.level_sort.take().unwrap().source;
                        self.index = 0;
                        self.kept = 0;
                        self.stage = RegionPreparationStage::DedupLevels;
                    }
                }
                RegionPreparationStage::DedupLevels if self.index < self.levels.len() => {
                    let value = self.levels[self.index];
                    if self.kept == 0 || !((value - self.levels[self.kept - 1]).abs() < 1e-6) {
                        self.levels[self.kept] = value;
                        self.kept += 1;
                    }
                    self.index += 1;
                }
                RegionPreparationStage::DedupLevels => { self.levels.truncate(self.kept); self.index = 0; self.stage = RegionPreparationStage::Band; }
                RegionPreparationStage::Band if self.index + 1 < self.levels.len() => {
                    let band = (self.levels[self.index], self.levels[self.index + 1]);
                    if self.band.is_none_or(|old| (band.1 - band.0).total_cmp(&(old.1 - old.0)).is_ge()) { self.band = Some(band); }
                    self.index += 1;
                }
                RegionPreparationStage::Band => { self.ring = 0; self.index = 0; self.stage = RegionPreparationStage::Hits; }
                RegionPreparationStage::Hits if self.ring < self.rings.len() => {
                    if let Some((low, high)) = self.band {
                        let y = (low + high) * 0.5;
                        let ring = &self.rings[self.ring];
                        let a = ring[self.index];
                        let b = ring[(self.index + 1) % ring.len()];
                        if (a[1] <= y && y < b[1]) || (b[1] <= y && y < a[1]) { self.hits.push(a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1])); }
                    }
                    self.index += 1;
                }
                RegionPreparationStage::Hits => { self.hit_sort = Some(StableSort::new(std::mem::take(&mut self.hits))); self.stage = RegionPreparationStage::SortHits; }
                RegionPreparationStage::SortHits => {
                    if self.hit_sort.as_mut().unwrap().advance(f64::total_cmp) {
                        self.hits = self.hit_sort.take().unwrap().source;
                        self.index = 0;
                        self.stage = RegionPreparationStage::Interior;
                    }
                }
                RegionPreparationStage::Interior if self.index + 1 < self.hits.len() => {
                    let (low, high) = self.band.unwrap();
                    self.probes.push([(self.hits[self.index] + self.hits[self.index + 1]) * 0.5, (low + high) * 0.5]);
                    self.index += 2;
                }
                RegionPreparationStage::Interior => { self.ring = 0; self.index = 0; self.stage = RegionPreparationStage::Edges; }
                RegionPreparationStage::Edges if self.ring < self.rings.len() => {
                    let ring = &self.rings[self.ring];
                    let a = ring[self.index];
                    let b = ring[(self.index + 1) % ring.len()];
                    self.probes.push(a);
                    self.probes.push([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
                    self.indexed.push((a, b));
                    self.index += 1;
                }
                RegionPreparationStage::Edges => { self.edge_sort = Some(StableSort::new(std::mem::take(&mut self.indexed))); self.stage = RegionPreparationStage::SortEdges; }
                RegionPreparationStage::SortEdges => {
                    if self.edge_sort.as_mut().unwrap().advance(|(a, b), (c, d)| a[1].min(b[1]).total_cmp(&c[1].min(d[1]))) {
                        self.indexed = self.edge_sort.take().unwrap().source;
                        self.stage = RegionPreparationStage::Done;
                    }
                }
                RegionPreparationStage::Done => unreachable!(),
            }
            spent += 1;
        }
        (spent, matches!(self.stage, RegionPreparationStage::Done))
    }

    /// 📤️ Transfers a completed region, retaining unfinished preparation otherwise.
    pub fn into_region(self) -> Result<AuditRegion, Self> {
        if !matches!(self.stage, RegionPreparationStage::Done) { return Err(self); }
        Ok(AuditRegion { rings: self.rings, bounds: self.bounds, edges: self.indexed, probes: self.probes })
    }
}

/// 📊️ Outcome of an exact material-pair traversal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuditConflictResult { Pending, Clear, Conflict(ViolationKind) }

#[derive(Clone, Copy)]
enum ConflictStage { Bounds, Crossings, FirstProbes, SecondProbes, Spacing, Done }

#[derive(Clone, Copy)]
enum ProbeStage { Start, Parity, Boundary }

/// 🧭️ Internal-state cursor for immutable audit regions supplied by the caller.
pub struct ConflictTraversal {
    gap: f64,
    stage: ConflictStage,
    probe_stage: ProbeStage,
    outer: usize,
    inner: usize,
    end: usize,
    lower: f64,
    ready: bool,
    parity: bool,
    result: AuditConflictResult,
}

impl ConflictTraversal {
    /// 🌱️ Starts an exact conflict traversal with the requested separation.
    pub fn new(gap: f64) -> Self {
        Self { gap, stage: ConflictStage::Bounds, probe_stage: ProbeStage::Start, outer: 0, inner: 0, end: 0, lower: 0.0, ready: false, parity: false, result: AuditConflictResult::Pending }
    }

    fn complete(&mut self, result: AuditConflictResult) {
        self.stage = ConflictStage::Done;
        self.result = result;
    }

    /// ⏱️ Advances against the same immutable regions by at most `budget` logical units.
    pub fn advance(&mut self, first: &AuditRegion, second: &AuditRegion, budget: usize) -> (usize, AuditConflictResult) {
        let mut spent = 0;
        while spent < budget && matches!(self.result, AuditConflictResult::Pending) {
            match self.stage {
                ConflictStage::Bounds => {
                    if first.bounds.apart(&second.bounds, self.gap) { self.complete(AuditConflictResult::Clear); } else { self.stage = ConflictStage::Crossings; }
                }
                ConflictStage::Crossings | ConflictStage::Spacing => {
                    let spacing = matches!(self.stage, ConflictStage::Spacing);
                    if self.outer == first.edges.len() {
                        if spacing { self.complete(AuditConflictResult::Clear); } else { self.stage = ConflictStage::FirstProbes; self.outer = 0; }
                    } else if !self.ready {
                        let (a, b) = first.edges[self.outer];
                        let margin = if spacing { self.gap } else { 0.0 };
                        self.lower = a[1].min(b[1]) - margin;
                        let high = a[1].max(b[1]) + margin;
                        self.end = second.edges.partition_point(|(c, d)| c[1].min(d[1]) <= high);
                        self.inner = 0;
                        self.ready = true;
                    } else if self.inner < self.end {
                        let (a, b) = first.edges[self.outer];
                        let (c, d) = second.edges[self.inner];
                        self.inner += 1;
                        if c[1].max(d[1]) >= self.lower {
                            if !spacing && crosses(a, b, c, d) {
                                self.complete(AuditConflictResult::Conflict(ViolationKind::Overlap));
                            } else if spacing && distance_to_segment(a, c, d).min(distance_to_segment(b, c, d)).min(distance_to_segment(c, a, b)).min(distance_to_segment(d, a, b)) < self.gap - EPSILON {
                                self.complete(AuditConflictResult::Conflict(ViolationKind::Spacing));
                            }
                        }
                    } else {
                        self.outer += 1;
                        self.ready = false;
                    }
                }
                ConflictStage::FirstProbes | ConflictStage::SecondProbes => {
                    let forward = matches!(self.stage, ConflictStage::FirstProbes);
                    let (source, target) = if forward { (first, second) } else { (second, first) };
                    if self.outer == source.probes.len() {
                        self.outer = 0;
                        self.probe_stage = ProbeStage::Start;
                        if forward { self.stage = ConflictStage::SecondProbes; }
                        else if self.gap > 0.0 { self.stage = ConflictStage::Spacing; }
                        else { self.complete(AuditConflictResult::Clear); }
                    } else {
                        let p = source.probes[self.outer];
                        match self.probe_stage {
                            ProbeStage::Start => {
                                self.end = target.edges.partition_point(|(a, b)| a[1].min(b[1]) <= p[1]);
                                self.inner = 0;
                                self.parity = false;
                                self.probe_stage = ProbeStage::Parity;
                            }
                            ProbeStage::Parity if self.inner < self.end => {
                                let (a, b) = target.edges[self.inner];
                                self.inner += 1;
                                if a[1].max(b[1]) >= p[1] && ((a[1] <= p[1] && p[1] < b[1]) || (b[1] <= p[1] && p[1] < a[1])) && a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) > p[0] { self.parity = !self.parity; }
                            }
                            ProbeStage::Parity => {
                                if self.parity {
                                    self.end = target.edges.partition_point(|(a, b)| a[1].min(b[1]) <= p[1] + EPSILON);
                                    self.inner = 0;
                                    self.probe_stage = ProbeStage::Boundary;
                                } else {
                                    self.outer += 1;
                                    self.probe_stage = ProbeStage::Start;
                                }
                            }
                            ProbeStage::Boundary if self.inner < self.end => {
                                let (a, b) = target.edges[self.inner];
                                self.inner += 1;
                                if a[1].max(b[1]) >= p[1] - EPSILON && !(distance_to_segment(p, a, b) > EPSILON) {
                                    self.outer += 1;
                                    self.probe_stage = ProbeStage::Start;
                                }
                            }
                            ProbeStage::Boundary => self.complete(AuditConflictResult::Conflict(ViolationKind::Overlap)),
                        }
                    }
                }
                ConflictStage::Done => unreachable!("completed traversal has a result"),
            }
            spent += 1;
        }
        (spent, self.result)
    }
}

/// 💥️ Exact material conflict traversal borrowing two immutable prepared regions.
pub struct AuditConflictCursor<'a> {
    first: &'a AuditRegion,
    second: &'a AuditRegion,
    traversal: ConflictTraversal,
}

#[derive(Clone, Copy)]
enum BorderStage { Crossings, Parity, Boundary, Margin, Done }

/// 🗺️ Retained irregular-sheet containment and margin traversal.
pub struct AuditBorderTraversal {
    margin: f64,
    play: f64,
    stage: BorderStage,
    outer: usize,
    inner: usize,
    parity: bool,
    result: Option<bool>,
}

impl AuditBorderTraversal {
    /// 🌱️ Starts an outside-stock check for a prepared region and an immutable border ring.
    pub fn new(margin: f64, play: f64) -> Self {
        Self { margin, play, stage: BorderStage::Crossings, outer: 0, inner: 0, parity: false, result: None }
    }

    /// ⏱️ Examines at most `budget` edge pairs, probe edges or transitions; keep both inputs unchanged.
    pub fn advance(&mut self, region: &AuditRegion, border: &[Point], budget: usize) -> (usize, Option<bool>) {
        let mut spent = 0;
        while spent < budget && self.result.is_none() {
            match self.stage {
                BorderStage::Crossings | BorderStage::Margin => {
                    let margin = matches!(self.stage, BorderStage::Margin);
                    if self.outer == region.edges.len() {
                        if margin { self.stage = BorderStage::Done; self.result = Some(false); }
                        else { self.stage = BorderStage::Parity; self.outer = 0; self.inner = 0; }
                    } else if self.inner == border.len() {
                        self.outer += 1;
                        self.inner = 0;
                    } else {
                        let (a, b) = region.edges[self.outer];
                        let c = border[self.inner];
                        let d = border[(self.inner + 1) % border.len()];
                        self.inner += 1;
                        let outside = if margin { distance_to_segment(a, c, d).min(distance_to_segment(c, a, b)) < self.margin - self.play } else { crosses(a, b, c, d) };
                        if outside { self.stage = BorderStage::Done; self.result = Some(true); }
                    }
                }
                BorderStage::Parity => {
                    if self.outer == region.probes.len() {
                        if self.margin > 0.0 { self.stage = BorderStage::Margin; self.outer = 0; self.inner = 0; }
                        else { self.stage = BorderStage::Done; self.result = Some(false); }
                    } else if self.inner == border.len() {
                        self.inner = 0;
                        if self.parity { self.outer += 1; self.parity = false; } else { self.stage = BorderStage::Boundary; }
                    } else {
                        let p = region.probes[self.outer];
                        let a = border[self.inner];
                        let b = border[(self.inner + 1) % border.len()];
                        self.inner += 1;
                        if ((a[1] <= p[1] && p[1] < b[1]) || (b[1] <= p[1] && p[1] < a[1])) && a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) > p[0] { self.parity = !self.parity; }
                    }
                }
                BorderStage::Boundary => {
                    if self.inner == border.len() {
                        self.stage = BorderStage::Done;
                        self.result = Some(true);
                    } else {
                        let p = region.probes[self.outer];
                        let a = border[self.inner];
                        let b = border[(self.inner + 1) % border.len()];
                        self.inner += 1;
                        if !(distance_to_segment(p, a, b) > self.play) {
                            self.outer += 1;
                            self.inner = 0;
                            self.stage = BorderStage::Parity;
                        }
                    }
                }
                BorderStage::Done => unreachable!("completed traversal has a result"),
            }
            spent += 1;
        }
        (spent, self.result)
    }
}

impl AuditConflictCursor<'_> {
    /// ⏱️ Examines at most `budget` indexed edges, probes or transitions.
    pub fn advance(&mut self, budget: usize) -> (usize, AuditConflictResult) {
        self.traversal.advance(self.first, self.second, budget)
    }
}

/// 🔗️ Traverses the closed edges of a set of rings.
pub fn edges(rings: &[Vec<Point>]) -> impl Iterator<Item = (Point, Point)> + '_ {
    rings.iter().flat_map(|ring| (0..ring.len()).map(move |i| (ring[i], ring[(i + 1) % ring.len()])))
}

/// 📏️ Computes the closest distance from a point to a segment.
pub fn distance_to_segment(p: Point, a: Point, b: Point) -> f64 {
    let along = [b[0] - a[0], b[1] - a[1]];
    let squared = along[0] * along[0] + along[1] * along[1];
    let t = if squared == 0.0 { 0.0 } else { (((p[0] - a[0]) * along[0] + (p[1] - a[1]) * along[1]) / squared).max(0.0).min(1.0) };
    (p[0] - (a[0] + t * along[0])).hypot(p[1] - (a[1] + t * along[1]))
}

fn orientation(a: Point, b: Point, c: Point) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// ✂️ Whether two segments strictly cross under the audit tolerance.
pub fn crosses(a: Point, b: Point, c: Point, d: Point) -> bool {
    let strictly = |x: f64, y: f64| (x > 0.0 && y < 0.0) || (x < 0.0 && y > 0.0);
    let along = |p: Point, q: Point, r: Point| orientation(p, q, r).abs() <= EPSILON * (q[0] - p[0]).hypot(q[1] - p[1]);
    strictly(orientation(a, b, c), orientation(a, b, d)) && strictly(orientation(c, d, a), orientation(c, d, b)) && !along(a, b, c) && !along(a, b, d) && !along(c, d, a) && !along(c, d, b)
}

/// 🎯️ Whether a point has odd crossing parity in the supplied rings.
pub fn inside(rings: &[Vec<Point>], p: Point) -> bool {
    edges(rings).filter(|(a, b)| (a[1] <= p[1] && p[1] < b[1]) || (b[1] <= p[1] && p[1] < a[1])).filter(|(a, b)| a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) > p[0]).count() % 2 == 1
}

impl Region {
    /// 🧹️ Retires one point, ring, indexed edge or probe. The region must not be used for checks afterward.
    pub fn retire_one(&mut self) -> bool {
        if let Some(ring) = self.rings.last_mut() {
            if ring.pop().is_some() { return true; }
            self.rings.pop();
            return true;
        }
        self.edges.pop().is_some() || self.probes.pop().is_some()
    }

    /// ✅️ Whether the region's logical geometry entries have been retired.
    pub fn retired(&self) -> bool { self.rings.is_empty() && self.edges.is_empty() && self.probes.is_empty() }

    /// ▫️ Bounds enclosing the material rings.
    pub fn bounds(&self) -> AuditBounds { self.bounds }

    /// 🔗️ Material rings in their input order.
    pub fn rings(&self) -> &[Vec<Point>] { &self.rings }

    /// 📐️ Indexed edges in the auditor's sorted order.
    pub fn indexed_edges(&self) -> &[(Point, Point)] { &self.edges }

    /// 📍️ Probe points used to detect containment.
    pub fn probes(&self) -> &[Point] { &self.probes }

    /// 🏗️ Builds an indexed even-odd region from valid finite rings; preparation is synchronous.
    pub fn new(rings: Vec<Vec<Point>>) -> Self {
        let bounds = Bounds::of(&rings);
        let mut levels: Vec<f64> = rings.iter().flatten().map(|p| p[1]).collect();
        levels.sort_by(f64::total_cmp);
        levels.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        let widest = levels.windows(2).max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])));
        let mut probes = Vec::new();
        if let Some(band) = widest {
            let y = (band[0] + band[1]) * 0.5;
            let mut hits: Vec<f64> = edges(&rings).filter(|(a, b)| (a[1] <= y && y < b[1]) || (b[1] <= y && y < a[1])).map(|(a, b)| a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1])).collect();
            hits.sort_by(f64::total_cmp);
            probes.extend(hits.chunks_exact(2).map(|pair| [(pair[0] + pair[1]) * 0.5, y]));
        }
        probes.extend(edges(&rings).flat_map(|(a, b)| [a, [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]]));
        let mut indexed: Vec<_> = edges(&rings).collect();
        indexed.sort_by(|(a, b), (c, d)| a[1].min(b[1]).total_cmp(&c[1].min(d[1])));
        Self { rings, bounds, edges: indexed, probes }
    }

    /// 💥️ Whether the materials share area, or come closer than `gap` when it is positive.
    pub fn conflicts(&self, other: &Self, gap: f64) -> Option<ViolationKind> {
        let mut cursor = self.conflict_cursor(other, gap);
        loop {
            match cursor.advance(usize::MAX).1 {
                AuditConflictResult::Pending => {}
                AuditConflictResult::Clear => return None,
                AuditConflictResult::Conflict(kind) => return Some(kind),
            }
        }
    }

    /// 🌱️ Starts an exact conflict traversal; region construction and indexing are synchronous.
    pub fn conflict_cursor<'a>(&'a self, other: &'a Self, gap: f64) -> AuditConflictCursor<'a> {
        AuditConflictCursor { first: self, second: other, traversal: ConflictTraversal::new(gap) }
    }

}


/// 🧹️ Retained broad-phase sweep; constructing it still scans and sorts all supplied bounds.
pub struct AuditSweepCursor {
    bounds: Vec<AuditBounds>,
    gap: f64,
    axis: usize,
    order: Vec<usize>,
    active: Vec<usize>,
    row: usize,
    scan: usize,
    kept: usize,
}

/// 🧹️ A stopped sweep retained while its logical entries are retired.
pub struct AuditSweepRetirement { cursor: AuditSweepCursor }

impl AuditSweepRetirement {
    /// ⏱️ Retires up to `budget` bounds or indices; vector capacities remain owned.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget {
            if self.cursor.bounds.pop().is_none() && self.cursor.order.pop().is_none() && self.cursor.active.pop().is_none() { break; }
            spent += 1;
        }
        (spent, self.cursor.bounds.is_empty() && self.cursor.order.is_empty() && self.cursor.active.is_empty())
    }
}

impl AuditSweepCursor {
    /// 🛑️ Stops the sweep and retains its buffers for logical retirement.
    pub fn into_retirement(self) -> AuditSweepRetirement { AuditSweepRetirement { cursor: self } }

    /// 🌱️ Chooses the same sweep axis and ordering as the batch auditor.
    pub fn new(bounds: Vec<AuditBounds>, gap: f64) -> Self {
        let spread = |axis: usize| {
            let (low, high, width) = bounds.iter().fold((f64::INFINITY, f64::NEG_INFINITY, 0.0_f64), |(low, high, width), row| {
                (low.min(row.low[axis]), high.max(row.high[axis]), width.max(row.high[axis] - row.low[axis]))
            });
            (high - low) / (width + gap).max(EPSILON)
        };
        let axis = usize::from(spread(1) > spread(0));
        let mut order: Vec<_> = (0..bounds.len()).collect();
        order.sort_unstable_by(|&a, &b| bounds[a].low[axis].total_cmp(&bounds[b].low[axis]));
        Self { bounds, gap, axis, order, active: Vec::new(), row: 0, scan: 0, kept: 0 }
    }

    /// ▫️ Returns the bounds owned by this cursor in their original order.
    pub fn bounds(&self) -> &[AuditBounds] { &self.bounds }

    /// ⏱️ Examines at most `budget` active entries or completed rows, visiting eligible pairs in sweep order.
    pub fn advance(&mut self, budget: usize, mut visit: impl FnMut(usize, usize)) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget && self.row < self.order.len() {
            let index = self.order[self.row];
            if self.scan < self.active.len() {
                let other = self.active[self.scan];
                self.scan += 1;
                let current = &self.bounds[index];
                if current.low[self.axis] <= self.bounds[other].high[self.axis] + self.gap {
                    self.active[self.kept] = other;
                    self.kept += 1;
                    if !current.apart(&self.bounds[other], self.gap) { visit(other, index); }
                }
            } else {
                self.active.truncate(self.kept);
                self.active.push(index);
                self.row += 1;
                self.scan = 0;
                self.kept = 0;
            }
            spent += 1;
        }
        (spent, self.row == self.order.len())
    }
}


enum CutState {
    Scan,
    Left(Vec<Bounds>),
    Right,
}

struct CutFrame {
    boxes: Vec<Bounds>,
    axis: usize,
    cut: usize,
    scan: usize,
    before: Vec<Bounds>,
    after: Vec<Bounds>,
    state: CutState,
}

impl CutFrame {
    fn new(boxes: Vec<Bounds>) -> Self {
        Self { boxes, axis: 0, cut: 0, scan: 0, before: Vec::new(), after: Vec::new(), state: CutState::Scan }
    }
}

/// 🪚️ Retained guillotine separation over one sheet's bounding boxes.
pub struct AuditGuillotineCursor {
    stack: Vec<CutFrame>,
    returned: Option<bool>,
    result: Option<bool>,
}

/// 🧹️ A stopped guillotine traversal retained while its frame entries are retired.
pub struct AuditGuillotineRetirement { cursor: AuditGuillotineCursor }

impl AuditGuillotineRetirement {
    /// ⏱️ Retires up to `budget` bounds or frames; vector capacities remain owned.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget {
            let Some(frame) = self.cursor.stack.last_mut() else { break; };
            let pending = match &mut frame.state { CutState::Left(after) => after.pop().is_some(), _ => false };
            if !pending && frame.boxes.pop().is_none() && frame.before.pop().is_none() && frame.after.pop().is_none() { self.cursor.stack.pop(); }
            spent += 1;
        }
        (spent, self.cursor.stack.is_empty())
    }
}

impl AuditGuillotineCursor {
    /// 🛑️ Stops the traversal and retains its frames for logical retirement.
    pub fn into_retirement(self) -> AuditGuillotineRetirement { AuditGuillotineRetirement { cursor: self } }

    /// 🌱️ Starts the existing first-valid-cut traversal without copying the input boxes.
    pub fn new(boxes: Vec<AuditBounds>) -> Self {
        Self { stack: vec![CutFrame::new(boxes)], returned: None, result: None }
    }

    /// ⏱️ Examines at most `budget` boxes or traversal transitions, returning a result once complete.
    pub fn advance(&mut self, budget: usize) -> (usize, Option<bool>) {
        let mut spent = 0;
        while spent < budget && self.result.is_none() {
            if let Some(value) = self.returned.take() {
                if let Some(parent) = self.stack.last_mut() {
                    match std::mem::replace(&mut parent.state, CutState::Scan) {
                        CutState::Left(after) if value => {
                            parent.state = CutState::Right;
                            self.stack.push(CutFrame::new(after));
                        }
                        CutState::Left(_) => { self.stack.pop(); self.returned = Some(false); }
                        CutState::Right => { self.stack.pop(); self.returned = Some(value); }
                        CutState::Scan => unreachable!("a completed child has a waiting parent"),
                    }
                } else {
                    self.result = Some(value);
                }
            } else {
                let frame = self.stack.last_mut().expect("an unfinished traversal has a frame");
                if frame.boxes.len() < 2 {
                    self.stack.pop();
                    self.returned = Some(true);
                } else if frame.axis == 2 {
                    self.stack.pop();
                    self.returned = Some(false);
                } else if frame.cut == frame.boxes.len() {
                    frame.axis += 1;
                    frame.cut = 0;
                } else if frame.scan < frame.boxes.len() {
                    let row = frame.boxes[frame.scan];
                    let cut = frame.boxes[frame.cut].high[frame.axis];
                    if row.high[frame.axis] <= cut + 1e-6 { frame.before.push(row); }
                    if row.low[frame.axis] >= cut - 1e-6 { frame.after.push(row); }
                    frame.scan += 1;
                } else if !frame.before.is_empty() && !frame.after.is_empty() && frame.before.len() + frame.after.len() == frame.boxes.len() {
                    let before = std::mem::take(&mut frame.before);
                    let after = std::mem::take(&mut frame.after);
                    frame.state = CutState::Left(after);
                    self.stack.push(CutFrame::new(before));
                } else {
                    frame.cut += 1;
                    frame.scan = 0;
                    frame.before.clear();
                    frame.after.clear();
                }
            }
            spent += 1;
        }
        (spent, self.result)
    }
}

