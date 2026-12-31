//! 🧹️ Logical seat retirement while preserving other audit ownership.

use super::{AuditGuillotineRetirement, AuditPairPreparation, AuditPreparation, AuditPrepared, AuditSweepRetirement, InstanceId, PlanarPlacement, Seat, Violation};
use std::collections::BTreeMap;

fn retire_tree(seats: &mut BTreeMap<InstanceId, Seat>) -> bool {
    let Some(mut seat) = seats.last_entry() else { return false; };
    if !seat.get_mut().region.retire_one() { seat.remove(); }
    true
}

/// 🧹️ An unfinished seat preparation retained while its seat geometry is retired.
pub struct AuditPreparationRetirement<A, I: Iterator<Item = PlanarPlacement>> {
    preparation: AuditPreparation<A, I>,
    input_done: bool,
}

/// 🧹️ Prepared seats retained while their geometry is retired.
pub struct AuditPreparedRetirement<A> {
    prepared: AuditPrepared<A>,
}

/// 🧹️ A stopped pair audit retained while its seat geometry is retired.
pub struct AuditPairRetirement<A> {
    preparation: AuditPairPreparation<A>,
    sweep: Option<AuditSweepRetirement>,
    cut: Option<AuditGuillotineRetirement>,
    sweep_done: bool,
    cut_done: bool,
}

impl<A, I: Iterator<Item = PlanarPlacement>> AuditPreparation<A, I> {
    /// 🛑️ Stops the preparation and retains it for seat retirement.
    pub fn into_retirement(self) -> AuditPreparationRetirement<A, I> { AuditPreparationRetirement { preparation: self, input_done: false } }
}

impl<A> AuditPrepared<A> {
    /// 🛑️ Stops the prepared audit and retains it for seat retirement.
    pub fn into_retirement(self) -> AuditPreparedRetirement<A> { AuditPreparedRetirement { prepared: self } }
}

impl<A> AuditPairPreparation<A> {
    /// 📤️ Moves a completed result out once while retaining all other audit ownership.
    pub fn take_violations(&mut self) -> Option<Vec<Violation>> {
        if !self.done || self.result_taken { return None; }
        self.result_taken = true;
        Some(std::mem::take(&mut self.violations))
    }

    /// 🛑️ Stops the pair audit and retains it for seat retirement.
    pub fn into_retirement(mut self) -> AuditPairRetirement<A> {
        let sweep = self.sheet.as_mut().and_then(|sheet| sheet.cursor.take()).map(|cursor| cursor.into_retirement());
        let cut = self.sheet.as_mut().and_then(|sheet| sheet.cut.take()).map(|cursor| cursor.into_retirement());
        AuditPairRetirement { preparation: self, sweep_done: sweep.is_none(), cut_done: cut.is_none(), sweep, cut }
    }
}

impl<A, I: Iterator<Item = PlanarPlacement>> AuditPreparationRetirement<A, I> {
    /// ⏱️ Retires up to `budget` unexamined placement rows; iterator storage remains owned.
    pub fn advance_input(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget && !self.input_done {
            if self.preparation.layout.next().is_some() { spent += 1; } else { self.input_done = true; }
        }
        (spent, self.input_done)
    }

    /// ⏱️ Retires up to `budget` current or completed seat entries; iterator and auditor remain owned.
    pub fn advance_seats(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget {
            if let Some((region, _)) = &mut self.preparation.current {
                if !region.retire_one() { self.preparation.current = None; }
            } else if !retire_tree(&mut self.preparation.seats) { break; }
            spent += 1;
        }
        (spent, self.preparation.current.is_none() && self.preparation.seats.is_empty())
    }
}

impl<A> AuditPreparedRetirement<A> {
    /// ⏱️ Retires up to `budget` seat entries; auditor and other ownership remain retained.
    pub fn advance_seats(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget && retire_tree(&mut self.prepared.seats) { spent += 1; }
        (spent, self.prepared.seats.is_empty())
    }
}

impl<A> AuditPairRetirement<A> {
    /// ⏱️ Retires up to `budget` sweep or guillotine entries; their emptied buffers remain owned.
    pub fn advance_cursors(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget && (!self.sweep_done || !self.cut_done) {
            let (used, done) = if !self.sweep_done { self.sweep.as_mut().unwrap().advance(1) } else { self.cut.as_mut().unwrap().advance(1) };
            if !self.sweep_done { self.sweep_done = done; } else { self.cut_done = done; }
            spent += used.max(1);
        }
        (spent, self.sweep_done && self.cut_done)
    }

    /// ⏱️ Retires up to `budget` seat entries; auditor, auxiliary structures and allocations remain owned.
    pub fn advance_seats(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget {
            if let Some(seat) = self.preparation.seats.last_mut() {
                if !seat.region.retire_one() { self.preparation.seats.pop(); }
            } else if !retire_tree(&mut self.preparation.pending) { break; }
            spent += 1;
        }
        (spent, self.preparation.seats.is_empty() && self.preparation.pending.is_empty())
    }
}
