//! ⏱️ Validates and indexes each linear solve input under the caller's work credits.

use super::{Element, InstanceId, Nester, Pin, Priority, Problem, Refusal, finite, length};
use std::collections::BTreeMap;

enum Phase {
    Start,
    Curve,
    Elements,
    Leaves,
    Branches,
    Pins,
    Intervals,
    RetireIndex,
    Failed(Refusal),
    Complete,
}

/// 📏️ Prepares curve, segment and fixed-placement indexes incrementally.
pub struct NesterPreparation {
    problem: Option<Problem>,
    input_pins: std::vec::IntoIter<Pin>,
    phase: Phase,
    next: usize,
    completed: usize,
    total: usize,
    ends: Vec<f64>,
    base: usize,
    tree: Vec<f64>,
    lengths: BTreeMap<InstanceId, f64>,
    fixed: BTreeMap<InstanceId, (f64, usize)>,
    pending_intervals: BTreeMap<(u64, usize), (f64, f64)>,
    occupied: Vec<(f64, f64)>,
}

impl NesterPreparation {
    /// 🧩️ Takes ownership of input rows before validating any geometry.
    pub fn new(problem: Problem, pins: Vec<Pin>) -> Self {
        let segments = problem.curve.len().saturating_sub(1);
        let base = segments.checked_next_power_of_two().unwrap_or(usize::MAX);
        let total = segments.saturating_add(base.saturating_mul(3))
            .saturating_add(problem.elements.len().saturating_mul(2))
            .saturating_add(pins.len().saturating_mul(2))
            .saturating_add(7);
        Self {
            problem: Some(problem),
            input_pins: pins.into_iter(),
            phase: Phase::Start,
            next: 0,
            completed: 0,
            total,
            ends: Vec::new(),
            base: 0,
            tree: Vec::new(),
            lengths: BTreeMap::new(),
            fixed: BTreeMap::new(),
            pending_intervals: BTreeMap::new(),
            occupied: Vec::new(),
        }
    }

    /// ⏭️ Advances at most one element, segment, pin or tree cell per credit.
    pub fn advance(&mut self, credits: usize) -> Result<Option<Nester>, Refusal> {
        if let Phase::Failed(refusal) = self.phase {
            return Err(refusal);
        }
        for _ in 0..credits {
            if matches!(self.phase, Phase::Complete) {
                break;
            }
            let ready = match self.step() {
                Ok(ready) => ready,
                Err(refusal) => {
                    self.phase = Phase::Failed(refusal);
                    return Err(refusal);
                }
            };
            self.completed += 1;
            if ready.is_some() {
                return Ok(ready);
            }
        }
        Ok(None)
    }

    /// 📊️ Returns the completed and total work credits for preparation.
    pub fn progress(&self) -> (usize, usize) {
        (self.completed, self.total)
    }

    /// 🧹️ Retires one owned row per credit.
    pub fn retire(&mut self, credits: usize) -> bool {
        self.phase = Phase::Complete;
        for _ in 0..credits {
            if self.input_pins.next().is_some()
                || self.lengths.pop_first().is_some()
                || self.fixed.pop_first().is_some()
                || self.pending_intervals.pop_first().is_some()
                || self.occupied.pop().is_some()
                || self.ends.pop().is_some()
                || self.tree.pop().is_some()
            {
                continue;
            }
            if let Some(problem) = self.problem.as_mut() {
                if problem.elements.pop().is_some() || problem.curve.pop().is_some() {
                    continue;
                }
                self.problem = None;
            }
            return true;
        }
        false
    }

    fn step(&mut self) -> Result<Option<Nester>, Refusal> {
        let Some(problem) = self.problem.as_ref() else { return Ok(None) };
        match self.phase {
            Phase::Start => {
                if !problem.gap.is_finite() || problem.gap < 0.0 {
                    return Err(Refusal::Gap);
                }
                let segments = problem.curve.len().checked_sub(1).filter(|count| *count > 0).ok_or(Refusal::Curve)?;
                self.base = segments.checked_next_power_of_two().ok_or(Refusal::Curve)?;
                self.tree.try_reserve_exact(self.base.checked_mul(2).ok_or(Refusal::Curve)?).map_err(|_| Refusal::Curve)?;
                self.ends.try_reserve_exact(segments).map_err(|_| Refusal::Curve)?;
                self.phase = Phase::Curve;
            }
            Phase::Curve => {
                if let Some(end) = problem.curve.get(self.next + 1) {
                    let start = problem.curve[self.next];
                    let previous = self.ends.last().copied().unwrap_or_default();
                    let distance = previous + length(start, *end);
                    if !finite(start) || !finite(*end) || !distance.is_finite() || distance <= previous {
                        return Err(Refusal::Curve);
                    }
                    self.ends.push(distance);
                    self.next += 1;
                } else {
                    self.next = 0;
                    self.phase = Phase::Elements;
                }
            }
            Phase::Elements => {
                if let Some(element) = problem.elements.get(self.next) {
                    self.index_element(*element)?;
                    self.next += 1;
                } else {
                    self.phase = Phase::Leaves;
                }
            }
            Phase::Leaves => {
                let index = self.tree.len();
                if index == self.base * 2 {
                    self.next = self.base - 1;
                    self.phase = Phase::Branches;
                } else {
                    let span = match index.checked_sub(self.base) {
                        Some(leaf) if leaf < self.ends.len() => {
                            let prior = leaf.checked_sub(1).map_or(0.0, |previous| self.ends[previous]);
                            self.ends[leaf] - prior
                        }
                        _ => 0.0,
                    };
                    self.tree.push(span);
                }
            }
            Phase::Branches => {
                if self.next == 0 {
                    self.phase = Phase::Pins;
                } else {
                    self.tree[self.next] = self.tree[self.next * 2].max(self.tree[self.next * 2 + 1]);
                    self.next -= 1;
                }
            }
            Phase::Pins => {
                if let Some(pin) = self.input_pins.next() {
                    self.index_pin(pin)?;
                } else {
                    self.phase = Phase::Intervals;
                }
            }
            Phase::Intervals => {
                if let Some((_, (left, right))) = self.pending_intervals.pop_first() {
                    if self.occupied.last().is_some_and(|(_, prior)| prior + problem.gap > left) {
                        return Err(Refusal::Pin);
                    }
                    self.occupied.push((left, right));
                } else {
                    self.phase = Phase::RetireIndex;
                }
            }
            Phase::RetireIndex => {
                if self.lengths.pop_first().is_none() {
                    self.phase = Phase::Complete;
                    return Ok(Some(Nester {
                        problem: self.problem.take().expect("preparation owns its inputs"),
                        ends: std::mem::take(&mut self.ends),
                        tree: std::mem::take(&mut self.tree),
                        base: self.base,
                        cursor: 0.0,
                        next: 0,
                        placed: false,
                        pins: std::mem::take(&mut self.fixed),
                        occupied: std::mem::take(&mut self.occupied),
                        warm: BTreeMap::new(),
                        order: Vec::new(),
                        order_index: BTreeMap::new(),
                        order_next: 0,
                        order_priority: Priority::Input,
                        published: 0,
                    }));
                }
            }
            Phase::Failed(refusal) => return Err(refusal),
            Phase::Complete => return Ok(None),
        }
        Ok(None)
    }

    fn index_element(&mut self, element: Element) -> Result<(), Refusal> {
        let size = length(element.start, element.end);
        if !finite(element.start) || !finite(element.end) || !size.is_finite() || size <= 0.0 {
            return Err(Refusal::Element);
        }
        if self.lengths.insert(element.instance, size).is_some() {
            return Err(Refusal::Duplicate);
        }
        Ok(())
    }

    fn index_pin(&mut self, pin: Pin) -> Result<(), Refusal> {
        let half = self.lengths.get(&pin.instance).ok_or(Refusal::Pin)? / 2.0;
        let index = self.ends.partition_point(|end| *end <= pin.distance);
        let start = index.checked_sub(1).map_or(0.0, |previous| self.ends[previous]);
        if !pin.distance.is_finite()
            || pin.distance - start < half
            || self.ends.get(index).is_none_or(|end| end - pin.distance < half)
            || self.fixed.insert(pin.instance, (pin.distance, index)).is_some()
        {
            return Err(Refusal::Pin);
        }
        let left = pin.distance - half;
        let right = pin.distance + half;
        self.pending_intervals.insert((left.max(0.0).to_bits(), self.fixed.len()), (left, right));
        Ok(())
    }
}
