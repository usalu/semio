//! 📏️ Incremental placement of rigid linear elements along a directed target polyline.

use std::collections::{BTreeMap, BTreeSet};
use semio_s_plugin_nest_foundation::InstanceId;

/// 📍️ A point in the document plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point { pub x: f64, pub y: f64 }

/// 📏️ One physical straight element in its source coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Element { pub instance: InstanceId, pub start: Point, pub end: Point }

/// 🧩️ A directed curve, ordered elements and the arc-distance gap between them.
#[derive(Clone, Debug, PartialEq)]
pub struct Problem { pub curve: Vec<Point>, pub elements: Vec<Element>, pub gap: f64 }

/// 📌️ A fixed arc-distance midpoint for one element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pin { pub instance: InstanceId, pub distance: f64 }

/// 🧭️ A rigid transform whose rotation is in radians and translation is in document coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement { pub instance: InstanceId, pub distance: f64, pub center: Point, pub angle: f64, pub translation: Point }

/// ♻️ A previously accepted placement that can be held if its transform still fits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WarmPlacement { pub instance: InstanceId, pub distance: f64, pub angle: f64, pub translation: Point }

/// 🚫️ Invalid geometry, spacing or duplicate identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal { Curve, Element, Gap, Duplicate, Pin }

/// 🔄️ A single incremental result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step { Placed(Placement), Unplaced(InstanceId), Done }

/// 🔢️ Stable processing order for elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority { Input, LongestFirst, ShortestFirst }

/// 🪺️ An incremental, deterministic linear nester.
pub struct Nester { problem: Problem, ends: Vec<f64>, tree: Vec<f64>, base: usize, cursor: f64, next: usize, placed: bool, pins: BTreeMap<InstanceId, (f64, usize)>, occupied: Vec<(f64, f64)>, warm: BTreeMap<InstanceId, (WarmPlacement, usize)>, order: Vec<usize>, order_index: BTreeMap<(u64, usize), ()>, order_next: usize, order_priority: Priority, published: usize }

fn finite(p: Point) -> bool { p.x.is_finite() && p.y.is_finite() }
fn length(a: Point, b: Point) -> f64 { (b.x - a.x).hypot(b.y - a.y) }

/// 🧵️ A validated target polyline prepared for repeated arc-distance lookups.
pub struct PreparedCurve { curve: Vec<Point>, ends: Vec<f64> }

fn prepare_ends(curve: &[Point]) -> Result<Vec<f64>, Refusal> {
    if curve.len() < 2 || curve.iter().any(|p| !finite(*p)) { return Err(Refusal::Curve); }
    let mut ends = Vec::with_capacity(curve.len() - 1);
    let mut end = 0.0;
    for points in curve.windows(2) {
        let next = end + length(points[0], points[1]);
        if !next.is_finite() || next <= end { return Err(Refusal::Curve); }
        ends.push(next);
        end = next;
    }
    Ok(ends)
}

fn pose(curve: &[Point], ends: &[f64], element: Element, distance: f64, index: usize) -> Option<Placement> {
    let offset = if index == 0 { 0.0 } else { ends[index - 1] };
    let a = curve[index];
    let b = curve[index + 1];
    let t = ((distance - offset) / (ends[index] - offset)).clamp(0.0, 1.0);
    let center = Point { x: a.x + t * (b.x - a.x), y: a.y + t * (b.y - a.y) };
    let angle = (b.y - a.y).atan2(b.x - a.x) - (element.end.y - element.start.y).atan2(element.end.x - element.start.x);
    let (sin, cos) = angle.sin_cos();
    let source = Point { x: element.start.x / 2.0 + element.end.x / 2.0, y: element.start.y / 2.0 + element.end.y / 2.0 };
    let translation = Point { x: center.x - (cos * source.x - sin * source.y), y: center.y - (sin * source.x + cos * source.y) };
    if !finite(center) || !finite(translation) { return None; }
    Some(Placement { instance: element.instance, distance, center, angle, translation })
}

impl PreparedCurve {
    /// 🆕️ Validates the curve once for logarithmic placement lookups.
    pub fn new(curve: Vec<Point>) -> Result<Self, Refusal> {
        let ends = prepare_ends(&curve)?;
        Ok(Self { curve, ends })
    }

    /// 📍️ Projects an element whose full length fits within the target run.
    pub fn placement(&self, element: Element, distance: f64) -> Result<Placement, Refusal> {
        let size = length(element.start, element.end);
        if !finite(element.start) || !finite(element.end) || !size.is_finite() || size <= 0.0 { return Err(Refusal::Element); }
        if !distance.is_finite() { return Err(Refusal::Pin); }
        let index = self.ends.partition_point(|end| *end <= distance);
        let offset = if index == 0 { 0.0 } else { self.ends[index - 1] };
        let half = size / 2.0;
        if index == self.ends.len() || distance - offset < half || self.ends[index] - distance < half { return Err(Refusal::Pin); }
        pose(&self.curve, &self.ends, element, distance, index).ok_or(Refusal::Element)
    }
}

/// ⏱️ Incremental admission of compatible warm placements after pin validation.
pub struct NesterWarmPreparation<I: Iterator<Item = WarmPlacement>> {
    nester: Option<Nester>,
    elements: BTreeMap<InstanceId, (usize, Element)>,
    occupied: BTreeMap<u64, f64>,
    warm: I,
    processed: usize,
    index_next: usize,
    index_total: usize,
    occupancy_total: Option<usize>,
}

impl<I: Iterator<Item = WarmPlacement>> NesterWarmPreparation<I> {
    /// 🧹️ Retires one owned row per credit; backing allocations release when the owner is dropped.
    pub fn retire(&mut self, credits: usize) -> bool {
        for _ in 0..credits {
            if self.warm.next().is_some() || self.elements.pop_first().is_some() || self.occupied.pop_first().is_some() { continue; }
            if let Some(nester) = self.nester.as_mut() {
                if nester.retire(1) { self.nester = None; }
                continue;
            }
            return true;
        }
        false
    }

    /// 📊️ Number of index rows and warm placements inspected.
    pub fn progress(&self) -> usize { self.processed }

    /// 🔢️ Number of element and occupied interval rows in the initial index.
    pub fn index_total(&self) -> usize { self.index_total }

    /// 📊️ Intervals transferred and total after warm input is exhausted.
    pub fn occupancy_progress(&self) -> Option<(usize, usize)> { self.occupancy_total.map(|total| (total - self.occupied.len(), total)) }

    /// ⏭️ Admits one warm row, transfers one interval or makes one transition per credit.
    pub fn advance(&mut self, credits: usize) -> Option<Nester> {
        for _ in 0..credits {
            if self.index_next < self.index_total {
                let nester = self.nester.as_ref()?;
                if let Some(&element) = nester.problem.elements.get(self.index_next) {
                    self.elements.insert(element.instance, (self.index_next, element));
                } else {
                    let (left, right) = nester.occupied[self.index_next - nester.problem.elements.len()];
                    self.occupied.insert(left.max(0.0).to_bits(), right);
                }
                self.index_next += 1;
                self.processed += 1;
                continue;
            }
            if self.occupancy_total.is_some() {
                if let Some((left, right)) = self.occupied.pop_first() {
                    self.nester.as_mut()?.occupied.push((f64::from_bits(left), right));
                    continue;
                }
                return self.nester.take();
            }
            let Some(seed) = self.warm.next() else {
                self.nester.as_mut()?.occupied.clear();
                self.occupancy_total = Some(self.occupied.len());
                continue;
            };
            self.processed += 1;
            let nester = self.nester.as_mut()?;
            let Some(&(authored_index, element)) = self.elements.get(&seed.instance) else { continue };
            if nester.pins.contains_key(&seed.instance) || !seed.distance.is_finite() { continue; }
            let half = length(element.start, element.end) / 2.0;
            let index = nester.ends.partition_point(|end| *end <= seed.distance);
            let offset = if index == 0 { 0.0 } else { nester.ends[index - 1] };
            if seed.distance - offset < half || nester.ends.get(index).is_none_or(|end| end - seed.distance < half) { continue; }
            let left = seed.distance - half;
            let right = seed.distance + half;
            let at = left.max(0.0).to_bits();
            let gap = nester.problem.gap;
            if self.occupied.range(..at).next_back().is_some_and(|(_, end)| *end + gap > left)
                || self.occupied.range(at..).next().is_some_and(|(start, _)| right + gap > f64::from_bits(*start)) { continue; }
            let Some(projected) = pose(&nester.problem.curve, &nester.ends, element, seed.distance, index) else { continue };
            let near = |a: f64, b: f64| a.is_finite() && b.is_finite() && (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0);
            if !near(seed.angle, projected.angle) || !near(seed.translation.x, projected.translation.x) || !near(seed.translation.y, projected.translation.y) { continue; }
            self.occupied.insert(at, right);
            nester.pins.insert(seed.instance, (seed.distance, index));
            nester.warm.insert(seed.instance, (seed, authored_index));
        }
        None
    }
}

impl Nester {
    /// 🧹️ Retires one owned row per credit; backing allocations release when the owner is dropped.
    pub fn retire(&mut self, credits: usize) -> bool {
        for _ in 0..credits {
            if self.problem.curve.pop().is_some() || self.problem.elements.pop().is_some() || self.ends.pop().is_some() || self.tree.pop().is_some() || self.pins.pop_first().is_some() || self.occupied.pop().is_some() || self.warm.pop_first().is_some() || self.order.pop().is_some() || self.order_index.pop_first().is_some() { continue; }
            return true;
        }
        false
    }

    /// 🆕️ Validates the problem and prepares incremental placement.
    pub fn new(problem: Problem) -> Result<Self, Refusal> {
        Self::with_pins(problem, Vec::new())
    }

    /// 📌️ Validates fixed placements and reserves their intervals before solving.
    pub fn with_pins(problem: Problem, pins: Vec<Pin>) -> Result<Self, Refusal> {
        if !problem.gap.is_finite() || problem.gap < 0.0 { return Err(Refusal::Gap); }
        let ends = prepare_ends(&problem.curve)?;
        let mut ids = BTreeSet::new();
        for element in &problem.elements {
            let size = length(element.start, element.end);
            if !finite(element.start) || !finite(element.end) || !size.is_finite() || size <= 0.0 { return Err(Refusal::Element); }
            if !ids.insert(element.instance) { return Err(Refusal::Duplicate); }
        }
        let base = ends.len().next_power_of_two();
        let mut tree = vec![0.0_f64; base * 2];
        let mut offset = 0.0;
        for (index, &end) in ends.iter().enumerate() {
            tree[base + index] = end - offset;
            offset = end;
        }
        for index in (1..base).rev() { tree[index] = tree[index * 2].max(tree[index * 2 + 1]); }
        let elements: BTreeMap<_, _> = problem.elements.iter().map(|e| (e.instance, e)).collect();
        let mut fixed = BTreeMap::new();
        let mut occupied = Vec::new();
        for pin in pins {
            let element = elements.get(&pin.instance).ok_or(Refusal::Pin)?;
            let size = length(element.start, element.end);
            let half = size / 2.0;
            let index = ends.partition_point(|value| *value <= pin.distance);
            let offset = if index == 0 { 0.0 } else { ends[index - 1] };
            if !pin.distance.is_finite() || pin.distance - offset < half || index == ends.len() || ends[index] - pin.distance < half || fixed.insert(pin.instance, (pin.distance, index)).is_some() {
                return Err(Refusal::Pin);
            }
            occupied.push((pin.distance - half, pin.distance + half));
        }
        occupied.sort_by(|a, b| a.0.total_cmp(&b.0));
        if occupied.windows(2).any(|p| p[0].1 + problem.gap > p[1].0) { return Err(Refusal::Pin); }
        Ok(Self { problem, ends, tree, base, cursor: 0.0, next: 0, placed: false, pins: fixed, occupied, warm: BTreeMap::new(), order: Vec::new(), order_index: BTreeMap::new(), order_next: 0, order_priority: Priority::Input, published: 0 })
    }

    /// 🌱️ Starts warm admission after synchronous pin and index setup.
    pub fn prepare_warm<I: Iterator<Item = WarmPlacement>>(problem: Problem, pins: Vec<Pin>, warm: I) -> Result<NesterWarmPreparation<I>, Refusal> {
        let nester = Self::with_pins(problem, pins)?;
        let index_total = nester.problem.elements.len().saturating_add(nester.occupied.len());
        Ok(NesterWarmPreparation { nester: Some(nester), elements: BTreeMap::new(), occupied: BTreeMap::new(), warm, processed: 0, index_next: 0, index_total, occupancy_total: None })
    }

    /// 🔒️ Keeps compatible accepted transforms fixed alongside the authored pins.
    pub fn with_pins_and_warm(problem: Problem, pins: Vec<Pin>, warm: &[WarmPlacement]) -> Result<Self, Refusal> {
        if warm.is_empty() { return Self::with_pins(problem, pins); }
        let mut preparation = Self::prepare_warm(problem, pins, warm.iter().copied())?;
        loop { if let Some(nester) = preparation.advance(usize::MAX) { return Ok(nester); } }
    }

    /// 📌️ Accepted placements held while the remaining elements are solved.
    pub fn warm_placements(&self) -> impl Iterator<Item = &WarmPlacement> {
        self.warm.values().map(|(placement, _)| placement)
    }

    /// 🔎️ Authored position of a retained warm placement.
    pub fn warm_authored_index(&self, instance: InstanceId) -> Option<usize> { self.warm.get(&instance).map(|(_, index)| *index) }

    /// 🔢️ Number of retained warm placements, including processed entries.
    pub fn warm_placement_count(&self) -> usize { self.warm.len() }

    /// 📌️ Each accepted warm placement and whether its authored element remains unprocessed.
    pub fn warm_placement_states(&self) -> impl Iterator<Item = (&WarmPlacement, bool)> {
        self.warm.values().map(|(placement, index)| (placement, *index >= self.published))
    }

    /// 🔎️ Returns the first warm row after an optional identity without scanning previous rows.
    pub fn warm_placement_after(&self, after: Option<InstanceId>) -> Option<(&WarmPlacement, bool)> {
        use std::ops::Bound::{Excluded, Unbounded};
        let entry = match after { Some(id) => self.warm.range((Excluded(id), Unbounded)).next(), None => self.warm.iter().next() }?;
        Some((&entry.1.0, entry.1.1 >= self.published))
    }

    fn first_fit(&self, node: usize, low: usize, high: usize, from: usize, size: f64) -> Option<usize> {
        if high <= from || self.tree[node] < size { return None; }
        if high - low == 1 { return Some(low); }
        let middle = (low + high) / 2;
        self.first_fit(node * 2, low, middle, from, size).or_else(|| self.first_fit(node * 2 + 1, middle, high, from, size))
    }

    fn first_open_run(&self, size: f64) -> Option<(usize, f64)> {
        let mut start = if self.placed { self.cursor + self.problem.gap } else { 0.0 };
        loop {
            let mut index = self.ends.partition_point(|end| *end <= start);
            if size > self.ends.get(index)? - start {
                index = self.first_fit(1, 0, self.base, index + 1, size)?;
                start = self.ends[index - 1];
            }
            let first = self.occupied.partition_point(|&(_, end)| end + self.problem.gap <= start);
            let conflict = self.occupied.get(first).filter(|&&(a, b)| start < b + self.problem.gap && start + size + self.problem.gap > a);
            match conflict {
                Some(&(_, end)) => start = end + self.problem.gap,
                None => return Some((index, start)),
            }
        }
    }

    /// 🔢️ Starts stable ordering before processing any element.
    pub fn start_order(&mut self, priority: Priority) { assert_eq!(self.next, 0); self.order_priority = priority; }

    /// ⏱️ Builds or transfers at most one ordering row per credit.
    pub fn advance_order(&mut self, credits: usize) -> bool {
        if self.order_priority == Priority::Input { return true; }
        for _ in 0..credits {
            if let Some(element) = self.problem.elements.get(self.order_next) {
                let size = length(element.start, element.end).to_bits();
                let key = if self.order_priority == Priority::LongestFirst { !size } else { size };
                self.order_index.insert((key, self.order_next), ());
                self.order_next += 1;
            } else if let Some(((_, index), ())) = self.order_index.pop_first() { self.order.push(index); }
            else { return true; }
        }
        self.order_next == self.problem.elements.len() && self.order_index.is_empty()
    }

    /// 📊️ Published authored prefix used to expose retained warm placements.
    pub fn publish_prefix(&mut self, prefix: usize) { self.published = prefix; }

    /// ⏭️ Places one element and returns its authored index.
    pub fn advance_indexed(&mut self) -> (usize, Step) {
        let authored = if self.order_priority == Priority::Input { self.next } else { match self.order.get(self.next) { Some(&index) => index, None => return (self.next, Step::Done) } };
        (authored, self.advance_element(authored))
    }

    /// ⏭️ Places or rejects one element; the caller can interrupt between steps.
    pub fn advance(&mut self) -> Step {
        let (index, step) = self.advance_indexed();
        if self.order_priority == Priority::Input && step != Step::Done { self.published = index + 1; }
        step
    }

    fn advance_element(&mut self, authored: usize) -> Step {
        let Some(element) = self.problem.elements.get(authored).copied() else { return Step::Done };
        self.next += 1;
        let size = length(element.start, element.end);
        let (index, distance, next_cursor) = match self.pins.get(&element.instance) {
            Some(&(distance, index)) => (index, distance, None),
            None => {
                let Some((index, start)) = self.first_open_run(size) else { return Step::Unplaced(element.instance) };
                (index, start + size / 2.0, Some(start + size))
            }
        };
        let Some(mut placement) = pose(&self.problem.curve, &self.ends, element, distance, index) else { return Step::Unplaced(element.instance) };
        if let Some((seed, _)) = self.warm.get(&element.instance) {
            placement.angle = seed.angle;
            placement.translation = seed.translation;
        }
        if let Some(cursor) = next_cursor { self.cursor = cursor; self.placed = true; }
        Step::Placed(placement)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
