//! 💾 One-item replacement of overlap backing without changing logical lengths.
use super::{ArrayOverlapSweep, Node, OverlapStorage};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_s_artifact_stdio_xlsx_base_scratch_growth::{ScratchGrowth, ScratchGrowthFailure, WorksheetScratchFailure};
use std::cmp::Reverse;

struct Backing<T> { target: usize, growth: Option<ScratchGrowth<T>>, old: Option<Vec<T>> }

/// 🧷 Retains a replacement and superseded backing until their paid disposition.
pub struct OverlapGrowth { kind: OverlapStorage, nodes: Option<Backing<Node>>, expires: Option<Backing<Reverse<(u32, usize)>>>, installed: bool }

fn convert<T>(turn: RetainedWorkOutcome<T, ScratchGrowthFailure>) -> RetainedWorkOutcome<T, ValueError> {
    RetainedWorkOutcome { result: turn.result.map_err(|failure| {
        let (error, progress) = WorksheetScratchFailure::Growth(failure).into_value_and_progress();
        error.with_retained_progress(progress)
    }), work: turn.work }
}

impl OverlapGrowth {
    /// 📥 Selects the exact capacity currently requested by the resident sweep.
    pub fn new(sweep: &ArrayOverlapSweep, kind: OverlapStorage) -> Result<Self, ValueError> {
        if sweep.next_storage() != Some(kind) { return Err(ValueError::invariant("overlap growth request changed")); }
        Ok(match kind {
            OverlapStorage::Nodes(n) => Self { kind, nodes: Some(Backing { target: n, growth: None, old: None }), expires: None, installed: false },
            OverlapStorage::Expires(n) => Self { kind, nodes: None, expires: Some(Backing { target: n, growth: None, old: None }), installed: false },
        })
    }

    /// 📏 Reports the next actual allocation, copy, swap or old-backing release.
    pub fn demand(&self, sweep: &ArrayOverlapSweep) -> Result<RetirementDemand, ValueError> {
        let mut demand = match (&self.nodes, &self.expires) {
            (Some(backing), None) => backing_demand(backing, &sweep.nodes)?,
            (None, Some(backing)) => backing_demand(backing, &sweep.expires)?,
            _ => return Err(ValueError::invariant("overlap growth owner is invalid")),
        };
        if self.ready_to_install(sweep) { demand.copy_bytes = demand.copy_bytes.checked_add(std::mem::size_of::<bool>()).ok_or_else(|| ValueError::invariant("overlap growth quote overflow"))?; }
        Ok(demand)
    }

    fn ready_to_install(&self, sweep: &ArrayOverlapSweep) -> bool {
        match (&self.nodes, &self.expires) {
            (Some(backing), None) => backing_ready_to_install(backing, &sweep.nodes),
            (None, Some(backing)) => backing_ready_to_install(backing, &sweep.expires),
            _ => false,
        }
    }

    /// ⏭ Performs one paid growth action, leaving the original buffer intact until swap.
    pub fn advance(&mut self, sweep: &mut ArrayOverlapSweep, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        let demand = match self.demand(sweep) { Ok(demand) => demand, Err(error) => return RetainedWorkOutcome { result: Err(error), work: 0 } };
        if effect.grant().maximum_copy_bytes < demand.copy_bytes { return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 }; }
        let installing = self.ready_to_install(sweep);
        let mut turn = match (&mut self.nodes, &mut self.expires) {
            (Some(backing), None) => advance_backing(backing, &mut sweep.nodes, effect),
            (None, Some(backing)) => advance_backing(backing, &mut sweep.expires, effect),
            _ => RetainedWorkOutcome { result: Err(ValueError::invariant("overlap growth owner is invalid")), work: 0 },
        };
        if installing && turn.work > 0 && turn.result.is_ok() {
            self.installed = true;
            if let Ok(RetainedCloneStep::Complete(progress) | RetainedCloneStep::Progress(progress)) = &mut turn.result { progress.copied_bytes += std::mem::size_of::<bool>(); }
        }
        turn
    }

    /// 📉 Quotes cancellation of replacement or retirement of a superseded original.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        match (&self.nodes, &self.expires) {
            (Some(backing), None) => backing_close_demand(backing),
            (None, Some(backing)) => backing_close_demand(backing),
            _ => Err(ValueError::invariant("overlap growth owner is invalid")),
        }
    }

    /// ♻️ Returns one owned backing during original retirement.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        match (&mut self.nodes, &mut self.expires) {
            (Some(backing), None) => close_backing(backing, effect),
            (None, Some(backing)) => close_backing(backing, effect),
            _ => RetainedWorkOutcome { result: Err(ValueError::invariant("overlap growth owner is invalid")), work: 0 },
        }
    }

    pub fn kind(&self) -> OverlapStorage { self.kind }
    pub fn is_complete(&self) -> bool { self.installed && self.terminal_is_empty() }
    pub fn terminal_is_empty(&self) -> bool {
        match (&self.nodes, &self.expires) {
            (Some(backing), None) => backing_empty(backing),
            (None, Some(backing)) => backing_empty(backing),
            _ => false,
        }
    }
}

fn backing_empty<T: Copy + Default>(backing: &Backing<T>) -> bool {
    backing.old.is_none() && backing.growth.as_ref().is_none_or(|growth| growth.retained_bytes() == 0)
}

fn backing_ready_to_install<T: Copy + Default>(backing: &Backing<T>, source: &Vec<T>) -> bool {
    backing.old.is_none() && backing.growth.as_ref().is_some_and(|growth| !growth.is_cancel_only() && growth.retained_bytes() != 0 && growth.initialized() == source.len())
}

fn backing_demand<T: Copy + Default>(backing: &Backing<T>, source: &Vec<T>) -> Result<RetirementDemand, ValueError> {
    let Some(growth) = backing.growth.as_ref() else { return ScratchGrowth::<T>::allocation_demand(source, backing.target).map_err(scratch_error); };
    if backing.old.is_some() { return ScratchGrowth::<T>::retire_original_demand(&backing.old).map_err(scratch_error); }
    if growth.is_cancel_only() { return Err(ValueError::invariant("overlap growth requires cancellation")); }
    if growth.retained_bytes() == 0 { return Ok(RetirementDemand::default()); }
    if growth.initialized() < source.len() { return growth.advance_existing_demand(source).map_err(scratch_error); }
    growth.finish_existing_demand(source, &backing.old).map_err(scratch_error)
}

fn advance_backing<T: Copy + Default>(backing: &mut Backing<T>, source: &mut Vec<T>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
    if backing.growth.is_none() { return convert(ScratchGrowth::allocate_funded(source, backing.target, &mut backing.growth, effect)); }
    if backing.old.is_some() { return convert(ScratchGrowth::<T>::retire_original_funded(&mut backing.old, effect)); }
    let growth = backing.growth.as_mut().expect("growth checked");
    if growth.retained_bytes() == 0 { return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: 0 }; }
    if growth.initialized() < source.len() { return convert(growth.advance_existing_funded(source, effect)); }
    convert(growth.finish_existing_funded(source, &mut backing.old, effect))
}

fn backing_close_demand<T: Copy + Default>(backing: &Backing<T>) -> Result<RetirementDemand, ValueError> {
    if backing.old.is_some() { return ScratchGrowth::<T>::retire_original_demand(&backing.old).map_err(scratch_error); }
    Ok(backing.growth.as_ref().map_or_else(RetirementDemand::default, ScratchGrowth::cancel_demand))
}

fn close_backing<T: Copy + Default>(backing: &mut Backing<T>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
    if backing.old.is_some() { return convert(ScratchGrowth::<T>::retire_original_funded(&mut backing.old, effect)); }
    match backing.growth.as_mut() {
        Some(growth) => convert(growth.cancel_funded(effect)),
        None => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: 0 },
    }
}

fn scratch_error(failure: ScratchGrowthFailure) -> ValueError {
    let (error, progress) = WorksheetScratchFailure::Growth(failure).into_value_and_progress();
    error.with_retained_progress(progress)
}
