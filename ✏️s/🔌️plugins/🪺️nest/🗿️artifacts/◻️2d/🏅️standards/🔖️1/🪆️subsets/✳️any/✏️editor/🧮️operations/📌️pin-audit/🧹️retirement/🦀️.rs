//! 🧹️ Logical cancellation of a retained two-frame pin audit.

use super::{Auditor, CompareViolation, LayoutAudit, Overlay, PinAudit, PinAuditVerdict, PlanarPlacement, Rows, Violation, Work};
use semio_s_plugin_nest_engine::planar::{AuditPairRetirement, AuditPreparationRetirement};
use std::sync::Arc;

enum Engine {
    Seats(AuditPreparationRetirement<Arc<Auditor>, Rows>),
    Pairs(AuditPairRetirement<Arc<Auditor>>),
}

struct RetiringEngine {
    engine: Engine,
    input_done: bool,
    cursors_done: bool,
    seats_done: bool,
}

impl RetiringEngine {
    fn complete(&self) -> bool { self.input_done && self.cursors_done && self.seats_done }

    fn new(audit: LayoutAudit) -> (Self, Vec<Violation>) {
        match audit {
            LayoutAudit::Seats(seats) => (Self { engine: Engine::Seats(seats.into_retirement()), input_done: false, cursors_done: true, seats_done: false }, Vec::new()),
            LayoutAudit::Pairs(pairs) => (Self { engine: Engine::Pairs(pairs.into_retirement()), input_done: true, cursors_done: false, seats_done: false }, Vec::new()),
            LayoutAudit::Retire { audit, result, cursors_done } => (Self { engine: Engine::Pairs(audit), input_done: true, cursors_done, seats_done: false }, result),
        }
    }

    fn step(&mut self) {
        if !self.input_done {
            if let Engine::Seats(audit) = &mut self.engine { self.input_done = audit.advance_input(1).1; }
        } else if !self.cursors_done {
            if let Engine::Pairs(audit) = &mut self.engine { self.cursors_done = audit.advance_cursors(1).1; }
        } else if !self.seats_done {
            self.seats_done = match &mut self.engine { Engine::Seats(audit) => audit.advance_seats(1).1, Engine::Pairs(audit) => audit.advance_seats(1).1 };
        }
    }
}

enum RetiringWork {
    Overlay(Overlay),
    Audit { engine: RetiringEngine, rows: Vec<PlanarPlacement>, before: Vec<Violation>, result: Vec<Violation>, current: Option<Violation> },
    Compare { before: std::vec::IntoIter<Violation>, after: std::vec::IntoIter<Violation>, current: Option<Violation> },
}

impl RetiringWork {
    fn new(work: Work) -> Option<Self> {
        match work {
            Work::Next => None,
            Work::Overlay { layout, .. } => Some(Self::Overlay(layout)),
            Work::Baseline { after, audit, .. } => {
                let (engine, result) = RetiringEngine::new(audit);
                Some(Self::Audit { engine, rows: after, before: Vec::new(), result, current: None })
            }
            Work::Candidate { before, audit, .. } => {
                let (engine, result) = RetiringEngine::new(audit);
                Some(Self::Audit { engine, rows: Vec::new(), before, result, current: None })
            }
            Work::Compare { before, after, current, .. } => {
                let current = current.map(|value| match value { CompareViolation::Match(v) | CompareViolation::CheckKeys(v, _) => v });
                Some(Self::Compare { before, after, current })
            }
        }
    }
}

fn retire_violation(current: &mut Option<Violation>) -> bool {
    let Some(violation) = current else { return false; };
    if violation.instances.pop().is_none() { *current = None; }
    true
}

/// 🧹️ A stopped pin audit retaining all remaining ownership during logical retirement.
pub struct PinAuditRetirement {
    audit: PinAudit,
    work: Option<RetiringWork>,
    frame: Option<Vec<PlanarPlacement>>,
    engine: Option<RetiringEngine>,
    done: bool,
}

impl PinAuditRetirement {
    pub(super) fn new(mut audit: PinAudit) -> Self {
        let work = audit.work.take().and_then(RetiringWork::new);
        Self { audit, work, frame: None, engine: None, done: false }
    }

    fn retire_work(&mut self, work: RetiringWork) -> Option<RetiringWork> {
        match work {
            RetiringWork::Overlay(mut layout) => {
                if layout.before.pop().is_some() || layout.after.pop().is_some() || layout.remaining.pop_first().is_some() { Some(RetiringWork::Overlay(layout)) } else { None }
            }
            RetiringWork::Audit { mut engine, mut rows, mut before, mut result, mut current } => {
                if !engine.complete() {
                    engine.step();
                    Some(RetiringWork::Audit { engine, rows, before, result, current })
                } else if retire_violation(&mut current) {
                    Some(RetiringWork::Audit { engine, rows, before, result, current })
                } else if let Some(violation) = before.pop().or_else(|| result.pop()) {
                    current = Some(violation);
                    Some(RetiringWork::Audit { engine, rows, before, result, current })
                } else if rows.pop().is_some() {
                    Some(RetiringWork::Audit { engine, rows, before, result, current })
                } else {
                    self.engine = Some(engine);
                    None
                }
            }
            RetiringWork::Compare { mut before, mut after, mut current } => {
                if retire_violation(&mut current) {
                    Some(RetiringWork::Compare { before, after, current })
                } else if let Some(violation) = before.next().or_else(|| after.next()) {
                    current = Some(violation);
                    Some(RetiringWork::Compare { before, after, current })
                } else { None }
            }
        }
    }

    /// ⏱️ Retires up to `budget` exposed rows, keys, seats or cursor entries; other ownership remains retained.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget && !self.done {
            if let Some(work) = self.work.take() {
                self.work = self.retire_work(work);
            } else if let Some(rows) = &mut self.frame {
                if rows.pop().is_none() { self.frame = None; }
            } else if let Some((_, rows)) = self.audit.layouts.next() {
                self.frame = Some(rows);
            } else if self.audit.adopted.pop().is_some() || self.audit.changed.pop_first().is_some() {
            } else if let Some(verdict) = &mut self.audit.verdict {
                match verdict {
                    PinAuditVerdict::Accepted => self.audit.verdict = None,
                    PinAuditVerdict::Refused { violation, .. } => if violation.instances.pop().is_none() { self.audit.verdict = None; },
                }
            } else {
                self.done = true;
                break;
            }
            spent += 1;
        }
        (spent, self.done)
    }
}
