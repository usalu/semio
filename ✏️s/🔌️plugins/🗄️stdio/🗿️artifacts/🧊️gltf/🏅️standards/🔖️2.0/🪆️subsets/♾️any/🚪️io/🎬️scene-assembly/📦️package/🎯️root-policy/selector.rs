//! 📚️ Selects a package root while retaining the original indexed snapshot.

use super::{invalid, PackageRootPolicy, RootCandidateDecision};
use super::super::intake::{PackagePathScratch, PackageSnapshotInput};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::{RetainedAllocationEffect, OriginalRetirementFailure, RetainedCloneProgress, RetainedWorkPoll, RetirementDemand, ValueError};
use std::mem::size_of;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Name { Candidate, RetainedCandidate, Winner }

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Phase {
    #[default]
    Empty,
    BeginCandidate,
    BeginName(Name),
    ReadName(Name),
    ApplyByte(Name, Option<u8>),
    FinishName(Name),
    ScoreCandidate,
    RewindScratch,
    CancelName,
    ClosePolicy,
    CloseScratch,
    Ready,
    Released,
}

const FRAME_COPY: usize = size_of::<Phase>() + size_of::<usize>() + size_of::<Option<usize>>() + size_of::<bool>();
const RETIRE_BODY: usize = 4096;

/// 🗂️ Holds a transferred package throughout selection and returns the same indexed pages after retirement.
pub(crate) struct PackageRootSelection {
    input: ControlledRetirement<PackageSnapshotInput>,
    scratch: ControlledRetirement<PackagePathScratch>,
    policy: PackageRootPolicy,
    phase: Phase,
    ordinal: usize,
    winner: Option<usize>,
    cancelled: bool,
}

impl Default for PackageRootSelection {
    fn default() -> Self {
        Self {
            input: ControlledRetirement::empty(),
            scratch: ControlledRetirement::empty(),
            policy: PackageRootPolicy::default(),
            phase: Phase::Empty,
            ordinal: 0,
            winner: None,
            cancelled: false,
        }
    }
}

fn action<T>(
    effect: &mut RetainedAllocationEffect<'_>,
    base: RetirementDemand,
    work: u64,
    items: usize,
    run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, T)>, ValueError>,
) -> Result<Option<(RetainedCloneProgress, T)>, ValueError> {
    let demand = RetirementDemand {
        copy_bytes: base.copy_bytes.checked_add(FRAME_COPY).ok_or_else(|| invalid("root selection copy overflow"))?,
        depth: base.depth.max(1),
        ..base
    };
    let work = work.checked_add(1).ok_or_else(|| invalid("root selection work overflow"))?;
    if effect.grant().maximum_items < items + 1 || !effect.funds(demand, work)? { return Ok(None); }
    if !effect.performed(1)? { return Err(invalid("root selection frame exceeded Work")); }
    let frame = RetainedCloneProgress { copied_items: 1, copied_bytes: FRAME_COPY, ..Default::default() };
    let Some((progress, result)) = run(effect).map_err(|error| {
        let spent = frame.saturating_add(error.retained_progress());
        error.with_retained_progress(spent)
    })? else {
        return Err(invalid("funded root selection action was denied").with_retained_progress(frame));
    };
    Ok(Some((frame.checked_add(progress)?, result)))
}

fn transition(effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
    Ok(action(effect, RetirementDemand::default(), 0, 0, |_| Ok(Some((RetainedCloneProgress::default(), ()))))?
        .map(|(progress, ())| progress))
}

fn unit(result: Result<Option<RetainedCloneProgress>, ValueError>) -> Result<Option<(RetainedCloneProgress, ())>, ValueError> {
    Ok(result?.map(|progress| (progress, ())))
}

impl PackageRootSelection {
    /// 📥️ Moves the original package into the selector after funding the fixed receiver.
    pub(crate) fn receive(&mut self, input: &mut Option<PackageSnapshotInput>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.phase != Phase::Empty || !input.as_ref().is_some_and(PackageSnapshotInput::path_cursors_idle) {
            return Err(invalid("root selection input is unavailable"));
        }
        let target = self.input.original_slot_mut().ok_or_else(|| invalid("root selection receiver is unavailable"))?;
        let scratch = self.scratch.original_slot_mut().ok_or_else(|| invalid("root scratch receiver is unavailable"))?;
        let copy_bytes = 2 * size_of::<Option<PackageSnapshotInput>>() + size_of::<Self>();
        let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
        let Some((progress, ())) = action(effect, demand, 1, 1, |effect| {
            if !effect.performed(1)? { return Err(invalid("root selection transfer exceeded Work")); }
            *target = input.take();
            *scratch = Some(PackagePathScratch::default());
            Ok(Some((super::progress(demand), ())))
        })? else { return Ok(None); };
        self.phase = Phase::BeginCandidate;
        Ok(Some(progress))
    }

    pub(crate) fn awaiting_input(&self) -> bool { self.phase == Phase::Empty }
    pub(crate) fn has_input(&self) -> bool { self.input.original().is_some() }
    pub(crate) fn needs_cancel(&self) -> bool { self.has_input() && !self.cancelled }
    pub(crate) fn ready(&self) -> bool { self.phase == Phase::Ready }
    pub(crate) fn released_winner(&self) -> Option<Option<usize>> { (self.phase == Phase::Released).then_some(self.winner) }

    pub(crate) fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.needs_cancel() { return Ok(RetirementDemand { copy_bytes: FRAME_COPY, depth: 1, ..Default::default() }); }
        let base = match self.phase {
            Phase::CancelName => PackageSnapshotInput::name_frame_demand(),
            Phase::ClosePolicy => PackageRootPolicy::close_demand(),
            Phase::CloseScratch if !self.scratch.terminal_is_empty() => return self.scratch.selected_demand(body),
            Phase::CloseScratch => RetirementDemand::default(),
            Phase::Ready => RetirementDemand { copy_bytes: 2 * size_of::<Option<PackageSnapshotInput>>(), depth: 1, ..Default::default() },
            _ => return Err(invalid("root selection has no close frontier")),
        };
        let copy_bytes = base.copy_bytes.checked_add(FRAME_COPY).ok_or_else(|| invalid("root selection close overflow"))?;
        Ok(RetirementDemand { copy_bytes, depth: base.depth.max(1), ..base })
    }

    /// 🧾️ Lends the scratch close to a caller holding the original retirement authority.
    pub(crate) fn scratch_retirement(&mut self) -> Option<&mut ControlledRetirement<PackagePathScratch>> {
        (self.phase == Phase::CloseScratch && !self.scratch.terminal_is_empty()).then_some(&mut self.scratch)
    }

    #[cfg(test)]
    pub(crate) fn has_pending_name_byte(&self) -> bool { matches!(self.phase, Phase::ApplyByte(_, Some(_))) }

    #[cfg(test)]
    pub(crate) fn has_pending_winner_byte(&self) -> bool { matches!(self.phase, Phase::ApplyByte(Name::Winner, Some(_))) }

    /// 📍️ Advances one original name read, policy action, or retirement turn.
    pub(crate) fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, OriginalRetirementFailure> {
        let (progress, next) = match self.phase {
            Phase::BeginCandidate => {
                let input = self.input.original().ok_or_else(|| invalid("root selection input disappeared"))?;
                if self.ordinal == input.member_count() {
                    let Some(progress) = transition(effect)? else { return Ok(None); };
                    self.winner = self.policy.best();
                    (progress, Phase::ClosePolicy)
                } else {
                    let Some((progress, ())) = action(effect, PackageRootPolicy::action_demand(), 1, 1, |effect| unit(self.policy.begin(self.ordinal, effect)))? else { return Ok(None); };
                    (progress, Phase::BeginName(Name::Candidate))
                }
            }
            Phase::BeginName(name) => {
                let ordinal = if name == Name::Winner { self.policy.best().ok_or_else(|| invalid("root winner disappeared"))? } else { self.ordinal };
                let input = self.input.original_mut().ok_or_else(|| invalid("root selection input disappeared"))?;
                let Some((progress, ())) = action(effect, PackageSnapshotInput::name_frame_demand(), 1, 1, |effect| unit(input.begin_name(ordinal, effect)))? else { return Ok(None); };
                (progress, Phase::ReadName(name))
            }
            Phase::ReadName(name) => {
                let input = self.input.original_mut().ok_or_else(|| invalid("root selection input disappeared"))?;
                if input.name_done() {
                    let Some(progress) = transition(effect)? else { return Ok(None); };
                    let phase = if name == Name::Winner { Phase::ApplyByte(name, None) } else { Phase::FinishName(name) };
                    (progress, phase)
                } else {
                    let (demand, work) = input.name_demand()?.ok_or_else(|| invalid("root name has no selected action"))?;
                    let Some((progress, byte)) = action(effect, demand, work, 1, |effect| input.advance_name(effect))? else { return Ok(None); };
                    let phase = byte.map_or(Phase::ReadName(name), |byte| Phase::ApplyByte(name, Some(byte)));
                    (progress, phase)
                }
            }
            Phase::ApplyByte(Name::Candidate, Some(byte)) => {
                let Some((progress, ())) = action(effect, PackageRootPolicy::action_demand(), 1, 1, |effect| unit(self.policy.push(byte, effect)))? else { return Ok(None); };
                (progress, Phase::ReadName(Name::Candidate))
            }
            Phase::ApplyByte(Name::RetainedCandidate, Some(byte)) => {
                let scratch = self.scratch.original_mut().ok_or_else(|| invalid("root scratch disappeared"))?;
                if scratch.needs_backing() {
                    let progress = scratch.reserve(effect)?;
                    return Ok((progress != RetainedCloneProgress::default()).then_some(progress));
                }
                let (demand, work) = scratch.append_demand()?.ok_or_else(|| invalid("root scratch has no append action"))?;
                let mut pending = Some(byte);
                let Some((progress, ())) = action(effect, demand, work, 1, |effect| {
                    let progress = scratch.append(&mut pending, effect)?;
                    Ok(pending.is_none().then_some((progress, ())))
                })? else { return Ok(None); };
                (progress, Phase::ReadName(Name::RetainedCandidate))
            }
            Phase::ApplyByte(Name::Winner, byte) => {
                let scratch = self.scratch.original().ok_or_else(|| invalid("root scratch disappeared"))?;
                let (demand, work, items) = self.policy.candidate_comparison_demand(scratch, byte)?;
                let Some((progress, done)) = action(effect, demand, work, items, |effect| self.policy.compare_candidate_scratch(scratch, byte, effect))? else { return Ok(None); };
                (progress, if done { Phase::FinishName(Name::Winner) } else { Phase::ReadName(Name::Winner) })
            }
            Phase::FinishName(_) | Phase::CancelName => {
                let name = match self.phase { Phase::FinishName(name) => Some(name), _ => None };
                let input = self.input.original_mut().ok_or_else(|| invalid("root selection input disappeared"))?;
                let complete = input.name_done();
                let Some((progress, ())) = action(effect, PackageSnapshotInput::name_frame_demand(), 1, 1, |effect| {
                    unit(if complete { input.finish_name(effect) } else { input.cancel_name(effect) })
                })? else { return Ok(None); };
                let phase = match name {
                    Some(Name::Candidate) => Phase::ScoreCandidate,
                    Some(Name::RetainedCandidate) => Phase::BeginName(Name::Winner),
                    Some(Name::Winner) => Phase::RewindScratch,
                    None => Phase::ClosePolicy,
                };
                (progress, phase)
            }
            Phase::ScoreCandidate => {
                let Some((progress, decision)) = action(effect, PackageRootPolicy::action_demand(), 1, 1, |effect| self.policy.end(effect))? else { return Ok(None); };
                if decision == RootCandidateDecision::Compare {
                    (progress, Phase::BeginName(Name::RetainedCandidate))
                } else {
                    self.ordinal += 1;
                    (progress, Phase::BeginCandidate)
                }
            }
            Phase::RewindScratch => {
                let scratch = self.scratch.original_mut().ok_or_else(|| invalid("root scratch disappeared"))?;
                if !scratch.is_empty() { return Ok(scratch.rewind(effect)?); }
                let Some(progress) = transition(effect)? else { return Ok(None); };
                self.ordinal += 1;
                (progress, Phase::BeginCandidate)
            }
            Phase::ClosePolicy => {
                let Some((progress, ())) = action(effect, PackageRootPolicy::close_demand(), 1, 1, |effect| unit(self.policy.close(effect)))? else { return Ok(None); };
                (progress, Phase::CloseScratch)
            }
            Phase::CloseScratch => {
                if !self.scratch.terminal_is_empty() {
                    return match self.scratch.step(RETIRE_BODY, effect) {
                        RetainedWorkPoll::Pending { .. } => Ok(None),
                        RetainedWorkPoll::Complete(turn) => Ok(Some(turn.result?.progress())),
                    };
                }
                let Some(progress) = transition(effect)? else { return Ok(None); };
                (progress, Phase::Ready)
            }
            Phase::Ready => return Ok(None),
            _ => return Err(invalid("root selection has no next action").into()),
        };
        self.phase = next;
        Ok(Some(progress))
    }

    /// ⏹️ Requests paid cancellation, discarding any unconsumed source byte.
    pub(crate) fn cancel(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.cancelled { return Ok(None); }
        let next = match self.phase {
            Phase::ReadName(_) | Phase::ApplyByte(_, _) | Phase::FinishName(_) => Phase::CancelName,
            Phase::BeginCandidate | Phase::BeginName(_) | Phase::ScoreCandidate | Phase::RewindScratch => Phase::ClosePolicy,
            Phase::CancelName | Phase::ClosePolicy | Phase::CloseScratch | Phase::Ready => self.phase,
            Phase::Empty | Phase::Released => return Err(invalid("root selection has no original input")),
        };
        let Some(progress) = transition(effect)? else { return Ok(None); };
        self.winner = None;
        self.cancelled = true;
        self.phase = next;
        Ok(Some(progress))
    }

    /// 📤️ Restores the same original indexed package after all selection owners close.
    pub(crate) fn take(&mut self, output: &mut Option<PackageSnapshotInput>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(RetainedCloneProgress, Option<usize>)>, ValueError> {
        if !self.ready() || output.is_some() { return Err(invalid("root selection output is unavailable")); }
        let source = self.input.original_slot_mut().filter(|slot| slot.is_some())
            .ok_or_else(|| invalid("root selection original is unavailable"))?;
        let demand = RetirementDemand { copy_bytes: 2 * size_of::<Option<PackageSnapshotInput>>(), depth: 1, ..Default::default() };
        let Some((progress, winner)) = action(effect, demand, 1, 1, |effect| {
            if !effect.performed(1)? { return Err(invalid("root selection return exceeded Work")); }
            *output = source.take();
            Ok(Some((super::progress(demand), self.winner)))
        })? else { return Ok(None); };
        self.phase = Phase::Released;
        Ok(Some((progress, winner)))
    }
}
