//! 🎯️ Incremental package document selection over caller-owned normalized path bytes.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};

const EXCLUDED: &[u8] = b"__MACOSX/";
const MAX_FILES: usize = 4096;

/// 🧭️ A candidate is scanned before an optional bytewise tie comparison.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RootPolicyPhase { #[default] Idle, Scan, Compare, Closed }
/// 🗳️ The caller can skip, retain the new winner, or compare the candidate to the current winner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RootCandidateDecision { Skipped, Selected, Compare }
/// 🎯️ Holds only fixed metadata; the caller owns immutable path bytes and pays every source read.
#[derive(Default)]
pub struct PackageRootPolicy {
    phase: RootPolicyPhase, next: usize, best: Option<usize>, best_depth: usize, best_len: usize,
    candidate: usize, depth: usize, len: usize, excluded_prefix: bool, suffix: [u8; 5], compared: usize,
}
fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn admit(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<bool, ValueError> {
    Ok(effect.grant().maximum_items != 0 && effect.funds(demand, 1)?)
}
fn pay(effect: &mut RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
    if effect.performed(1)? { Ok(()) } else { Err(invalid("root policy exceeded original Work")) }
}
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
impl PackageRootPolicy {
    pub fn phase(&self) -> RootPolicyPhase { self.phase }
    pub fn best(&self) -> Option<usize> { self.best }
    /// 📐️ Quotes one bounded source-independent byte, comparison, or fixed metadata action.
    pub fn action_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 6 * std::mem::size_of::<usize>() + 8, depth: 1, ..Default::default() } }
    /// 🪪️ Begins the next stable package ordinal; source ownership remains with the caller.
    pub fn begin(&mut self, ordinal: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.phase != RootPolicyPhase::Idle || ordinal != self.next || ordinal >= MAX_FILES { return Err(invalid("root candidate is out of order")); }
        let demand = Self::action_demand(); if !admit(effect, demand)? { return Ok(None); }
        pay(effect)?; self.candidate = ordinal; self.depth = 0; self.len = 0; self.excluded_prefix = true; self.suffix = [0; 5]; self.phase = RootPolicyPhase::Scan;
        Ok(Some(progress(demand)))
    }
    /// 🔤️ Scans one normalized UTF-8 byte; the source read has its own original receipt.
    pub fn push(&mut self, byte: u8, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.phase != RootPolicyPhase::Scan { return Err(invalid("root candidate is not being scanned")); }
        let next_len = self.len.checked_add(1).ok_or_else(|| invalid("root path length overflow"))?;
        let next_depth = self.depth.checked_add(usize::from(byte == b'/')).ok_or_else(|| invalid("root path depth overflow"))?;
        let demand = Self::action_demand(); if !admit(effect, demand)? { return Ok(None); }
        pay(effect)?; if self.len < EXCLUDED.len() && byte != EXCLUDED[self.len] { self.excluded_prefix = false; }
        self.suffix.copy_within(1.., 0); self.suffix[4] = byte.to_ascii_lowercase(); self.len = next_len; self.depth = next_depth;
        Ok(Some(progress(demand)))
    }
    /// 🗳️ Applies extension, excluded-root and depth rules before requesting a lexical tie comparison.
    pub fn end(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, RootCandidateDecision)>, ValueError> {
        if self.phase != RootPolicyPhase::Scan { return Err(invalid("root candidate is not being scanned")); }
        let demand = Self::action_demand(); if !admit(effect, demand)? { return Ok(None); }
        pay(effect)?;
        let excluded = self.len >= EXCLUDED.len() && self.excluded_prefix;
        let eligible = self.len >= 5 && self.suffix == *b".gltf" || self.len >= 4 && &self.suffix[1..] == b".glb";
        let decision = if excluded || !eligible || self.best.is_some() && self.depth > self.best_depth {
            self.next += 1; self.phase = RootPolicyPhase::Idle; RootCandidateDecision::Skipped
        } else if self.best.is_none() || self.depth < self.best_depth {
            self.best = Some(self.candidate); self.best_depth = self.depth; self.best_len = self.len;
            self.next += 1; self.phase = RootPolicyPhase::Idle; RootCandidateDecision::Selected
        } else { self.compared = 0; self.phase = RootPolicyPhase::Compare; RootCandidateDecision::Compare };
        Ok(Some((progress(demand), decision)))
    }
    /// ⚖️ Compares one byte pair of the same immutable candidate and winner, with `None` at their exact ends.
    pub fn compare(&mut self, candidate: Option<u8>, best: Option<u8>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, bool)>, ValueError> {
        if self.phase != RootPolicyPhase::Compare || self.best.is_none() { return Err(invalid("root comparison is not active")); }
        if candidate.is_some() != (self.compared < self.len) || best.is_some() != (self.compared < self.best_len) { return Err(invalid("root comparison source length changed")); }
        let demand = Self::action_demand(); if !admit(effect, demand)? { return Ok(None); }
        pay(effect)?; let ordering = candidate.cmp(&best);
        if ordering != std::cmp::Ordering::Equal || candidate.is_none() {
            if ordering == std::cmp::Ordering::Less { self.best = Some(self.candidate); self.best_depth = self.depth; self.best_len = self.len; }
            self.next += 1; self.phase = RootPolicyPhase::Idle; return Ok(Some((progress(demand), true)));
        }
        self.compared += 1; Ok(Some((progress(demand), false)))
    }
    /// 🧮️ Quotes the original candidate page read and one lexical comparison.
    pub fn candidate_comparison_demand(
        &self, candidate: &super::intake::PackagePathScratch, best: Option<u8>,
    ) -> Result<(RetirementDemand, u64, usize), ValueError> {
        if self.phase != RootPolicyPhase::Compare || candidate.len() != self.len || best.is_some() != (self.compared < self.best_len) {
            return Err(invalid("root comparison source length changed"));
        }
        let action = Self::action_demand();
        if self.compared == candidate.len() { return Ok((action, 1, 1)); }
        let (read, work) = candidate.read_demand(self.compared)?;
        let demand = RetirementDemand {
            copy_bytes: action.copy_bytes.checked_add(read.copy_bytes).ok_or_else(|| invalid("root comparison copy overflow"))?,
            depth: action.depth.max(read.depth),
            ..Default::default()
        };
        Ok((demand, work.checked_add(1).ok_or_else(|| invalid("root comparison work overflow"))?, 2))
    }

    /// 🎯️ Compares a retained candidate byte with the streamed winner byte.
    pub fn compare_candidate_scratch(&mut self, candidate: &super::intake::PackagePathScratch, best: Option<u8>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, bool)>, ValueError> {
        let (demand, work, items) = self.candidate_comparison_demand(candidate, best)?;
        if effect.grant().maximum_items < items || !effect.funds(demand, work)? { return Ok(None); }
        let (prefix, byte) = if self.compared < candidate.len() {
            let (progress, byte) = candidate.read(self.compared, effect)?.ok_or_else(|| invalid("funded scratch read was denied"))?;
            (progress, Some(byte))
        } else {
            (RetainedCloneProgress::default(), None)
        };
        let (progress, done) = self.compare(byte, best, effect).map_err(|error| {
            let receipt = prefix.saturating_add(error.retained_progress());
            error.with_retained_progress(receipt)
        })?.ok_or_else(|| invalid("funded comparison was denied").with_retained_progress(prefix))?;
        Ok(Some((prefix.checked_add(progress)?, done)))
    }
    /// 📐️ Quotes disposal of the fixed policy frame after completion or cancellation.
    pub fn close_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Self>(), depth: 1, ..Default::default() } }
    /// ♻️ Closes the fixed frame without retaining any source or allocation.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.phase == RootPolicyPhase::Closed { return Err(invalid("root policy is already closed")); }
        let demand = Self::close_demand(); if !admit(effect, demand)? { return Ok(None); }
        pay(effect)?; *self = Self::default(); self.phase = RootPolicyPhase::Closed; Ok(Some(progress(demand)))
    }
}

#[path = "selector.rs"]
pub(super) mod selector;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
