//! ⏱️ Resumable volume subset prioritization with stable queue order.

use std::collections::BTreeSet;

const BINS: usize = 2048;
const CANDIDATES: usize = u128::BITS as usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase { Present, Candidates, Dynamic, Best, Chosen, Partition, Complete }

/// 🔢️ A bounded-step calculation; callbacks must read the same immutable input until completion.
#[derive(Debug)]
pub struct PriorityWork<T> {
    queue: Vec<T>, limit: f64, remaining: f64, present_len: usize, present_at: usize,
    candidates: Vec<(T, f64)>, scan_at: usize, states: Vec<Option<(f64, u128)>>,
    item: usize, bin_at: usize, highest: usize, mask: u128, chosen_at: usize,
    chosen: BTreeSet<T>, partition_at: usize, selected_pass: bool, output: Vec<T>,
    phase: Phase, units: u64,
}

impl<T: Copy + Ord> PriorityWork<T> {
    /// 🌱️ Retains the original queue, including when there is no volume limit.
    pub fn new(limit: Option<f64>, present_len: usize, queue: Vec<T>) -> Self {
        let count = queue.len();
        Self { queue, limit: limit.unwrap_or(0.0), remaining: 0.0, present_len, present_at: 0,
            candidates: Vec::new(), scan_at: count, states: Vec::new(), item: 0, bin_at: 0, highest: 0,
            mask: 0, chosen_at: 0, chosen: BTreeSet::new(), partition_at: 0, selected_pass: false,
            output: Vec::new(), phase: if limit.is_some() { Phase::Present } else { Phase::Complete }, units: 0 }
    }

    /// ⏱️ Advances at most `budget` individual checks against the retained immutable input.
    pub fn advance(&mut self, budget: usize, mut present_volume: impl FnMut(usize) -> f64, mut volume: impl FnMut(T) -> f64) -> usize {
        let mut used = 0;
        while used < budget && self.phase != Phase::Complete {
            match self.phase {
                Phase::Present => {
                    if self.present_at < self.present_len { self.remaining += present_volume(self.present_at); self.present_at += 1; }
                    else { self.remaining = self.limit - self.remaining; self.phase = if self.remaining <= 0.0 { Phase::Complete } else { Phase::Candidates }; }
                }
                Phase::Candidates => {
                    if self.scan_at > 0 && self.candidates.len() < CANDIDATES {
                        self.scan_at -= 1;
                        let id = self.queue[self.scan_at]; let value = volume(id);
                        if value > 0.0 && value - self.remaining <= self.limit * (16.0 * f64::EPSILON) { self.candidates.push((id, value)); }
                    } else if self.candidates.is_empty() { self.phase = Phase::Complete; }
                    else { self.states = vec![None; BINS + 1]; self.states[0] = Some((0.0, 0)); self.bin_at = 1; self.phase = Phase::Dynamic; }
                }
                Phase::Dynamic => {
                    if self.bin_at > 0 {
                        self.bin_at -= 1;
                        if let Some((sum, mask)) = self.states[self.bin_at] {
                            let next = sum + self.candidates[self.item].1;
                            if next - self.remaining <= self.limit * (16.0 * f64::EPSILON) {
                                let slot = ((next / self.remaining * BINS as f64).round() as usize).min(BINS);
                                if self.states[slot].is_none_or(|(old, _)| next > old) {
                                    self.states[slot] = Some((next, mask | (1u128 << self.item))); self.highest = self.highest.max(slot);
                                }
                            }
                        }
                    } else if self.states[BINS].is_some_and(|(sum, _)| (self.remaining - sum).abs() <= self.limit * (16.0 * f64::EPSILON)) || self.item + 1 == self.candidates.len() {
                        self.bin_at = BINS + 1; self.phase = Phase::Best;
                    } else { self.item += 1; self.bin_at = self.highest + 1; }
                }
                Phase::Best => {
                    if self.bin_at == 0 { self.phase = Phase::Complete; }
                    else { self.bin_at -= 1; if let Some((_, mask)) = self.states[self.bin_at] { self.mask = mask; self.phase = Phase::Chosen; } }
                }
                Phase::Chosen => {
                    if self.chosen_at < self.candidates.len() {
                        if self.mask & (1u128 << self.chosen_at) != 0 { self.chosen.insert(self.candidates[self.chosen_at].0); }
                        self.chosen_at += 1;
                    } else { self.output = Vec::with_capacity(self.queue.len()); self.phase = Phase::Partition; }
                }
                Phase::Partition => {
                    if self.partition_at < self.queue.len() {
                        let id = self.queue[self.partition_at]; self.partition_at += 1;
                        if self.chosen.contains(&id) == self.selected_pass { self.output.push(id); }
                    } else if !self.selected_pass { self.selected_pass = true; self.partition_at = 0; }
                    else { self.phase = Phase::Complete; }
                }
                Phase::Complete => break,
            }
            used += 1; self.units = self.units.saturating_add(1);
        }
        used
    }

    /// 📊️ Conservative total of all checks for a progress display.
    pub fn maximum_units(&self) -> u64 {
        if self.phase == Phase::Complete && self.units == 0 { return 0; }
        (self.present_len as u64).saturating_add(1).saturating_add(self.queue.len() as u64).saturating_add(1)
            .saturating_add((CANDIDATES * (BINS + 2) + BINS + 1 + CANDIDATES + 1) as u64)
            .saturating_add((self.queue.len() as u64).saturating_add(1).saturating_mul(2))
    }

    /// ✅️ Whether the stable output can be consumed.
    pub fn is_complete(&self) -> bool { self.phase == Phase::Complete }
    /// 📊️ Individual bounded checks completed so far.
    pub fn completed_units(&self) -> u64 { self.units }
    /// 🛑️ Cancels and returns the untouched input queue.
    pub fn cancel(self) -> Vec<T> { self.queue }
    /// 🏁️ Returns the completed queue, or the unfinished owner for further work.
    pub fn finish(self) -> Result<Vec<T>, Self> {
        if !self.is_complete() { return Err(self); }
        if self.output.len() == self.queue.len() { Ok(self.output) } else { Ok(self.queue) }
    }
}

/// 🧮️ Runs the original stable priority synchronously for existing search and retarget paths.
pub fn prioritize_sync<T: Copy + Ord>(limit: Option<f64>, present: impl Iterator<Item = f64>, queue: &mut [T], mut volume: impl FnMut(T) -> f64) {
    let Some(limit) = limit else { return };
    let remaining = limit - present.sum::<f64>();
    if remaining <= 0.0 { return; }
    let candidates: Vec<_> = queue.iter().rev().copied().filter_map(|id| {
        let value = volume(id);
        (value > 0.0 && value - remaining <= limit * (16.0 * f64::EPSILON)).then_some((id, value))
    }).take(CANDIDATES).collect();
    if candidates.is_empty() { return; }
    let mut states = vec![None; BINS + 1]; states[0] = Some((0.0, 0u128)); let mut highest = 0;
    for (index, &(_, value)) in candidates.iter().enumerate() {
        for bin in (0..=highest).rev() {
            let Some((sum, mask)) = states[bin] else { continue };
            let next = sum + value;
            if next - remaining <= limit * (16.0 * f64::EPSILON) {
                let slot = ((next / remaining * BINS as f64).round() as usize).min(BINS);
                if states[slot].is_none_or(|(old, _)| next > old) { states[slot] = Some((next, mask | (1 << index))); highest = highest.max(slot); }
            }
        }
        if states[BINS].is_some_and(|(sum, _)| (remaining - sum).abs() <= limit * (16.0 * f64::EPSILON)) { break; }
    }
    let Some((_, mask)) = states.into_iter().rev().flatten().next() else { return };
    let chosen: BTreeSet<_> = candidates.iter().enumerate().filter_map(|(i, &(id, _))| (mask & (1 << i) != 0).then_some(id)).collect();
    queue.sort_by_key(|id| chosen.contains(id));
}

#[cfg(test)]
#[path = "../🧪️tests/🦀️.rs"]
mod tests;
