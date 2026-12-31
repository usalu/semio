//! 📌️ Exact validation of the two layouts affected by taking a preview pose.

use semio_s_plugin_nest_engine::planar::{AuditPairPreparation, AuditPairRetirement, AuditPreparation, Auditor, InstanceId, PlanarPlacement, Violation};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[path = "📥️input/🦀️.rs"]
mod input;
pub use input::{PinAuditInput, PinAuditInputError, PinAuditRows};

#[path = "🛂️validation/🦀️.rs"]
mod validation;
pub use validation::{PinValidation, PinValidationOutcome};

#[path = "🧹️retirement/🦀️.rs"]
mod retirement;
pub use retirement::PinAuditRetirement;

type Rows = std::vec::IntoIter<PlanarPlacement>;
type Seats = AuditPreparation<Arc<Auditor>, Rows>;
type Pairs = AuditPairPreparation<Arc<Auditor>>;

/// 🖼️ Which frozen layout would conflict with the proposed pin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinFrame { Committed, Displayed }

/// ⏳️ The current logical phase of a frozen-frame proof.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PinAuditPhase { Overlay, BaselineSeats, BaselinePairs, BaselineRetire, CandidateSeats, CandidatePairs, CandidateRetire, Compare }

struct Overlay {
    before: Vec<PlanarPlacement>,
    after: Vec<PlanarPlacement>,
    remaining: BTreeMap<InstanceId, PlanarPlacement>,
    indexed: usize,
}

impl Overlay {
    fn new(before: Vec<PlanarPlacement>) -> Self {
        Self { before, after: Vec::new(), remaining: BTreeMap::new(), indexed: 0 }
    }

    fn step(&mut self, adopted: &[PlanarPlacement], changed: &mut BTreeSet<InstanceId>) -> bool {
        if let Some(&row) = adopted.get(self.indexed) {
            self.remaining.insert(row.instance, row);
            changed.insert(row.instance);
            self.indexed += 1;
        } else if let Some(&row) = self.before.get(self.after.len()) {
            self.after.push(self.remaining.remove(&row.instance).unwrap_or(row));
        } else if let Some((_, row)) = self.remaining.pop_first() {
            self.after.push(row);
        } else {
            return true;
        }
        false
    }
}

/// 🛂️ The result of auditing both frozen layouts.
#[derive(Debug, PartialEq)]
pub enum PinAuditVerdict {
    Accepted,
    Refused { frame: PinFrame, violation: Violation },
}

enum LayoutAudit {
    Seats(Seats),
    Pairs(Pairs),
    Retire { audit: AuditPairRetirement<Arc<Auditor>>, result: Vec<Violation>, cursors_done: bool },
}

impl LayoutAudit {
    fn new(auditor: Arc<Auditor>, rows: Vec<PlanarPlacement>) -> Self {
        Self::Seats(auditor.prepare_owned_check(rows.into_iter()))
    }

    fn step(self) -> Result<Vec<Violation>, Self> {
        match self {
            Self::Seats(mut seats) => {
                seats.advance(1);
                match seats.into_prepared() {
                    Ok(prepared) => Err(Self::Pairs(prepared.into_pairs())),
                    Err(seats) => Err(Self::Seats(seats)),
                }
            }
            Self::Pairs(mut pairs) => {
                pairs.advance(1);
                if let Some(result) = pairs.take_violations() {
                    Err(Self::Retire { audit: pairs.into_retirement(), result, cursors_done: false })
                } else {
                    Err(Self::Pairs(pairs))
                }
            }
            Self::Retire { mut audit, result, mut cursors_done } => {
                if !cursors_done {
                    cursors_done = audit.advance_cursors(1).1;
                    Err(Self::Retire { audit, result, cursors_done })
                } else if audit.advance_seats(1).1 { Ok(result) } else { Err(Self::Retire { audit, result, cursors_done }) }
            }
        }
    }
}

enum CompareViolation {
    Match(Violation),
    CheckKeys(Violation, usize),
}

enum Work {
    Next,
    Overlay { frame: PinFrame, layout: Overlay },
    Baseline { frame: PinFrame, after: Vec<PlanarPlacement>, audit: LayoutAudit },
    Candidate { frame: PinFrame, before: Vec<Violation>, audit: LayoutAudit },
    Compare { frame: PinFrame, before: std::vec::IntoIter<Violation>, after: std::vec::IntoIter<Violation>, current: Option<CompareViolation> },
}

/// 🧮️ Checks both layouts in logical work units before a preview pose can be accepted.
pub struct PinAudit {
    auditor: Arc<Auditor>,
    layouts: std::array::IntoIter<(PinFrame, Vec<PlanarPlacement>), 2>,
    adopted: Vec<PlanarPlacement>,
    changed: BTreeSet<InstanceId>,
    work: Option<Work>,
    verdict: Option<PinAuditVerdict>,
}

impl PinAudit {
    /// 🛑️ Stops the proof and retains its state for logical retirement.
    pub fn into_retirement(self) -> PinAuditRetirement { PinAuditRetirement::new(self) }

    /// 🧷️ Captures both frozen layouts and applies exactly the same adopted poses to each.
    pub fn new(auditor: Arc<Auditor>, committed: Vec<PlanarPlacement>, displayed: Vec<PlanarPlacement>, adopted: Vec<PlanarPlacement>) -> Self {
        let empty = adopted.is_empty();
        Self { auditor, layouts: [(PinFrame::Committed, committed), (PinFrame::Displayed, displayed)].into_iter(), adopted, changed: BTreeSet::new(), work: (!empty).then_some(Work::Next), verdict: empty.then_some(PinAuditVerdict::Accepted) }
    }

    /// ⏭️ Advances validation by no more than the supplied logical work budget.
    pub fn advance(&mut self, budget: usize) -> usize {
        let mut spent = 0;
        while spent < budget {
            let Some(work) = self.work.take() else { break };
            spent += 1;
            self.work = self.step(work);
        }
        spent
    }

    /// ✅️ The audit result once the exact comparison has completed.
    pub fn verdict(&self) -> Option<&PinAuditVerdict> { self.verdict.as_ref() }

    /// 🖼️ The frozen frame currently being checked, if one is active.
    pub fn frame(&self) -> Option<PinFrame> {
        self.progress().map(|(frame, _)| frame)
    }

    /// 📊️ The active frame and proof phase, if either frame is being checked.
    pub fn progress(&self) -> Option<(PinFrame, PinAuditPhase)> {
        let value = match self.work.as_ref()? {
            Work::Overlay { frame, .. } => (*frame, PinAuditPhase::Overlay),
            Work::Baseline { frame, audit, .. } => (*frame, match audit { LayoutAudit::Seats(_) => PinAuditPhase::BaselineSeats, LayoutAudit::Pairs(_) => PinAuditPhase::BaselinePairs, LayoutAudit::Retire { .. } => PinAuditPhase::BaselineRetire }),
            Work::Candidate { frame, audit, .. } => (*frame, match audit { LayoutAudit::Seats(_) => PinAuditPhase::CandidateSeats, LayoutAudit::Pairs(_) => PinAuditPhase::CandidatePairs, LayoutAudit::Retire { .. } => PinAuditPhase::CandidateRetire }),
            Work::Compare { frame, .. } => (*frame, PinAuditPhase::Compare),
            Work::Next => return None,
        };
        Some(value)
    }

    /// 📤️ Takes a completed decision together with the task's completed state.
    pub fn into_verdict(self) -> Option<PinAuditVerdict> { self.verdict }

    fn step(&mut self, work: Work) -> Option<Work> {
        match work {
            Work::Next => match self.layouts.next() {
                Some((frame, before)) => Some(Work::Overlay { frame, layout: Overlay::new(before) }),
                None => { self.verdict = Some(PinAuditVerdict::Accepted); None }
            },
            Work::Overlay { frame, mut layout } => {
                if layout.step(&self.adopted, &mut self.changed) {
                    Some(Work::Baseline { frame, after: layout.after, audit: LayoutAudit::new(Arc::clone(&self.auditor), layout.before) })
                } else {
                    Some(Work::Overlay { frame, layout })
                }
            }
            Work::Baseline { frame, after, audit } => Some(match audit.step() {
                Ok(before) => Work::Candidate { frame, before, audit: LayoutAudit::new(Arc::clone(&self.auditor), after) },
                Err(audit) => Work::Baseline { frame, after, audit },
            }),
            Work::Candidate { frame, before, audit } => Some(match audit.step() {
                Ok(after) => Work::Compare { frame, before: before.into_iter(), after: after.into_iter(), current: None },
                Err(audit) => Work::Candidate { frame, before, audit },
            }),
            Work::Compare { frame, mut before, mut after, current } => {
                let current = match current {
                    None => {
                        let Some(violation) = after.next() else { return Some(Work::Next) };
                        Some(CompareViolation::Match(violation))
                    }
                    Some(CompareViolation::Match(violation)) => {
                        let ordering = before.as_slice().first().map(|known| known.kind.cmp(&violation.kind).then_with(|| known.instances.cmp(&violation.instances)));
                        match ordering {
                            Some(std::cmp::Ordering::Less) => { drop(before.next()); Some(CompareViolation::Match(violation)) }
                            Some(std::cmp::Ordering::Equal) => { drop(before.next()); Some(CompareViolation::CheckKeys(violation, 0)) }
                            _ => { self.verdict = Some(PinAuditVerdict::Refused { frame, violation }); return None; }
                        }
                    }
                    Some(CompareViolation::CheckKeys(violation, at)) => {
                        if let Some(instance) = violation.instances.get(at) {
                            if self.changed.contains(instance) {
                                self.verdict = Some(PinAuditVerdict::Refused { frame, violation });
                                return None;
                            }
                            Some(CompareViolation::CheckKeys(violation, at + 1))
                        } else { None }
                    }
                };
                Some(Work::Compare { frame, before, after, current })
            }
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
