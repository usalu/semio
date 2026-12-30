//! 🔁️ A source-bound transition candidate; archive authority remains with the caller.
use super::{RetainedCloneProgress, StoreDerived, StoreLog, ValueError};
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueRefusalKind, retained_clone::retained_clone_grant_admits};
use semio_os_store_backbone::{replay_ordinary::ReplayOrdinaryAdmission, replay_source::ReplayFrameInput};
use semio_os_spr::{OriginalWireSourceIdentity, RetainedWireByteSource};
use std::{mem::size_of, ops::Deref};

fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, "transition candidate source, scope or ledger changed") }
fn carry(error: ValueError, prior: RetainedCloneProgress) -> ValueError { let more = error.retained_progress(); error.with_retained_progress(prior.saturating_add(more)) }
fn progress(bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } }
fn demand(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 3, ..Default::default() } }
fn charge(effect: &mut RetainedAllocationEffect<'_>, work: u64, receipt: RetainedCloneProgress) -> Result<(), ValueError> {
    match effect.performed(work) { Ok(true) => Ok(()), Ok(false) => Err(invalid().with_retained_progress(receipt)), Err(error) => Err(carry(error, receipt)) }
}

/// 🧭️ A closed candidate outcome; Exact still needs the strict archive witness and causal readiness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransitionCandidateResult { Exact, Absent, Different, Ambiguous, Cancelled }

/// 🧺️ Retains fixed search coordinates and comparison state, never a row or frame borrow.
pub struct TransitionReplayCandidate {
    source: OriginalWireSourceIdentity,
    admission: usize,
    row: usize,
    issuance: u64,
    authority: usize,
    revision: u64,
    len: usize,
    cursor: semio_os_vcs::ArtifactHistoryReverseCursor,
    key: Option<semio_os_vcs::ArtifactHistoryKey>,
    comparison: Option<semio_os_spr::causal::ScopedTransitionRowComparison>,
    phase: u8,
    outcome: Option<TransitionCandidateResult>,
}
impl TransitionReplayCandidate {
    pub fn birth_demands() -> RetirementDemand { demand(size_of::<Self>() + ReplayOrdinaryAdmission::ready_demands().copy_bytes) }
    pub fn step_demands() -> RetirementDemand { demand(size_of::<Self>() + ReplayOrdinaryAdmission::ready_demands().copy_bytes + semio_os_vcs::ArtifactHistoryReverseCursor::copy_bytes() + size_of::<semio_os_spr::causal::RetainedTransitionRowComparison<'_>>()) }
    pub fn close_demands() -> RetirementDemand { demand(size_of::<Self>()) }
    pub fn ready_to_close(&self) -> bool { self.phase == 2 }
    pub fn cancelled(&self) -> bool { self.outcome == Some(TransitionCandidateResult::Cancelled) }
    /// 🔎️ This candidate is not an archive receipt and is withheld until the fixed owner has closed.
    pub fn result(&self) -> Option<TransitionCandidateResult> { if self.phase == 3 { self.outcome } else { None } }
    /// 🛑️ Cancels without requiring the original witness, keeping fixed state for paid closure.
    pub fn cancel(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let d = demand(size_of::<Self>());
        if self.phase == 3 || self.outcome == Some(TransitionCandidateResult::Cancelled) { return Ok(None) }
        if !retained_clone_grant_admits(effect.grant(), d) || !effect.performed(1)? { return Ok(None) }
        self.outcome = Some(TransitionCandidateResult::Cancelled); self.phase = 2; Ok(Some(progress(d.copy_bytes)))
    }
    /// ♻️ Returns cancelled fixed state without requiring an expired source or ledger.
    pub fn close_cancelled(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let d = demand(size_of::<Self>());
        if self.phase != 2 || self.outcome != Some(TransitionCandidateResult::Cancelled) { return Err(invalid()) }
        if !retained_clone_grant_admits(effect.grant(), d) || !effect.performed(1)? { return Ok(None) }
        self.comparison = None; self.key = None; self.cursor = semio_os_vcs::ArtifactHistoryReverseCursor::new(); self.phase = 3; Ok(Some(progress(d.copy_bytes)))
    }
}

impl<P, M, Log> StoreDerived<'_, P, M, Log>
where P: semio_os_spr::StoreState, M: semio_os_spr::StoreMutationFor<P>, Log: Deref<Target = StoreLog<P, M>> {
    fn transition_scope(&self) -> bool {
        let e = &self.log.envelope;
        e.owner.is_none() && e.open_transaction.is_none() && e.conflicts.is_empty() && e.vcs.edits.group_visibility().is_none() && e.transitions.group_visibility().is_none()
    }
    /// ♻️ Rechecks the original row and ledger before returning fixed state and a provisional result.
    pub fn close_transition_replay_candidate<S: ReplayFrameInput + ?Sized>(&self, owner: &mut TransitionReplayCandidate, admission: &ReplayOrdinaryAdmission, source: &S, document: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if owner.phase != 2 || owner.outcome == Some(TransitionCandidateResult::Cancelled) { return Err(invalid()) }
        let d = TransitionReplayCandidate::birth_demands(); let bound = semio_os_spr::causal::MUTATION_DAG_IDENTIFIER_BYTES;
        let work = 1u64.saturating_add((bound as u64).saturating_mul(2));
        if effect.grant().maximum_items < 2 || !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < admission.ready_work().saturating_add(work) { return Ok(None) }
        let Some((row, loan)) = admission.ready(source, document, effect)? else { return Err(invalid()) };
        if !effect.performed(work).map_err(|error| carry(error, loan))? { return Err(invalid().with_retained_progress(loan)) }
        let ledger = &self.log.envelope.transitions;
        if source.original_source_identity() != owner.source || admission as *const _ as usize != owner.admission || row as *const _ as usize != owner.row || self.cursor.generation != owner.revision || ledger.retained_issuance() != owner.issuance || ledger.authority() != owner.authority || ledger.len() != owner.len || document != self.log.envelope.id || !self.transition_scope() || owner.cursor.validate_source(ledger, owner.revision).is_err() { return Err(invalid().with_retained_progress(loan)) }
        owner.comparison = None; owner.key = None; owner.cursor = semio_os_vcs::ArtifactHistoryReverseCursor::new(); owner.phase = 3;
        Ok(Some(loan.saturating_add(progress(size_of::<TransitionReplayCandidate>()))))
    }
    /// 🎟️ Binds the exact sealed source, admitted row and visible parent ledger; no witness is implied.
    pub fn begin_transition_replay_candidate<S: ReplayFrameInput + ?Sized>(&self, admission: &ReplayOrdinaryAdmission, source: &S, document: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(TransitionReplayCandidate, RetainedCloneProgress)>, ValueError> {
        let d = TransitionReplayCandidate::birth_demands();
        let bound = semio_os_spr::causal::MUTATION_DAG_IDENTIFIER_BYTES;
        let work = 1u64.saturating_add((bound as u64).saturating_mul(3));
        if effect.grant().maximum_items < 2 || !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < admission.ready_work().saturating_add(work) { return Ok(None) }
        let Some((row, loan)) = admission.ready(source, document, effect)? else { return Ok(None) };
        if !effect.performed(work).map_err(|error| carry(error, loan))? { return Err(invalid().with_retained_progress(loan)) }
        let identity = source.original_source_identity();
        if identity.authority.is_none() || document.is_empty() || document.len() > bound || row.mutation_id.0.is_empty() || row.mutation_id.0.len() > bound || document != self.log.envelope.id || !semio_os_spr::is_history_transition(row) || !self.transition_scope() { return Err(invalid().with_retained_progress(loan)) }
        let ledger = &self.log.envelope.transitions;
        let owner = TransitionReplayCandidate { source: identity, admission: admission as *const _ as usize, row: row as *const _ as usize, issuance: ledger.retained_issuance(), authority: ledger.authority(), revision: self.cursor.generation, len: ledger.len(), cursor: semio_os_vcs::ArtifactHistoryReverseCursor::new(), key: None, comparison: None, phase: 0, outcome: None };
        Ok(Some((owner, loan.saturating_add(progress(size_of::<TransitionReplayCandidate>())))))
    }
    /// ⏭️ Scans the complete ledger to uniqueness, then compares one exact row in bounded turns.
    pub fn advance_transition_replay_candidate<S: ReplayFrameInput + ?Sized>(&self, owner: &mut TransitionReplayCandidate, admission: &ReplayOrdinaryAdmission, source: &S, document: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if owner.phase >= 2 { return Err(invalid()) }
        let d = TransitionReplayCandidate::step_demands(); let grant = effect.grant();
        let bound = semio_os_spr::causal::MUTATION_DAG_IDENTIFIER_BYTES;
        let guard = 1u64.saturating_add((bound as u64).saturating_mul(2));
        if grant.maximum_items < 3 || !retained_clone_grant_admits(grant, d) || effect.remaining_work_units()? < admission.ready_work().saturating_add(guard) { return Ok(Default::default()) }
        let Some((row, loan)) = admission.ready(source, document, effect)? else { return Err(invalid()) };
        if !effect.performed(guard).map_err(|error| carry(error, loan))? { return Err(invalid().with_retained_progress(loan)) }
        let ledger = &self.log.envelope.transitions;
        if source.original_source_identity() != owner.source || admission as *const _ as usize != owner.admission || row as *const _ as usize != owner.row || self.cursor.generation != owner.revision || ledger.retained_issuance() != owner.issuance || ledger.authority() != owner.authority || ledger.len() != owner.len || document != self.log.envelope.id || !self.transition_scope() || owner.cursor.validate_source(ledger, owner.revision).is_err() { return Err(invalid().with_retained_progress(loan)) }
        let mut child = grant; child.maximum_items = child.maximum_items.saturating_sub(loan.copied_items + 1); child.maximum_copy_bytes = child.maximum_copy_bytes.saturating_sub(loan.copied_bytes + size_of::<TransitionReplayCandidate>()); child.maximum_depth = child.maximum_depth.saturating_sub(1);
        let mut receipt = loan;
        if owner.phase == 0 {
            let reserve = 1u64.saturating_add(bound as u64); let remaining = effect.remaining_work_units().map_err(|error| carry(error, receipt))?;
            if remaining < reserve { return Ok(receipt) }
            let turn = owner.cursor.advance(ledger, owner.revision, child, remaining - reserve);
            let work = u64::try_from(turn.work).map_err(|_| invalid().with_retained_progress(receipt))?;
            let (entry, p) = match turn.result { Ok(value) => value, Err(error) => { charge(effect, work, receipt)?; return Err(carry(error, receipt)) } };
            receipt = receipt.saturating_add(p); charge(effect, work, receipt)?;
            if work != 0 { receipt = receipt.saturating_add(progress(size_of::<TransitionReplayCandidate>())) }
            if let Some((key, known)) = entry {
                if !effect.performed(reserve).map_err(|error| carry(error, receipt))? { return Err(invalid().with_retained_progress(receipt)) }
                if known.mutation_id.0.len() > bound { return Err(invalid().with_retained_progress(receipt)) }
                if known.mutation_id == row.mutation_id {
                    if owner.key.is_some() { owner.outcome = Some(TransitionCandidateResult::Ambiguous); owner.phase = 2 } else { owner.key = Some(key) }
                }
            }
            if owner.cursor.complete() && owner.phase == 0 { if owner.key.is_some() { owner.phase = 1 } else { owner.outcome = Some(TransitionCandidateResult::Absent); owner.phase = 2 } }
            return Ok(receipt)
        }
        let key = owner.key.ok_or_else(|| invalid().with_retained_progress(receipt))?; let lookup = ledger.retained_key_lookup_work(key).saturating_add(1);
        if effect.remaining_work_units().map_err(|error| carry(error, receipt))? < lookup { return Ok(receipt) }
        if !effect.performed(lookup).map_err(|error| carry(error, receipt))? { return Err(invalid().with_retained_progress(receipt)) }
        let established = ledger.get_key(key).ok_or_else(|| invalid().with_retained_progress(receipt))?;
        if owner.comparison.is_none() { owner.comparison = Some(semio_os_spr::causal::ScopedTransitionRowComparison::new()); return Ok(receipt.saturating_add(progress(size_of::<TransitionReplayCandidate>()))) }
        let compare = owner.comparison.as_mut().ok_or_else(|| invalid().with_retained_progress(receipt))?;
        let turn = compare.advance(row, established, child, effect.remaining_work_units().map_err(|error| carry(error, receipt))?);
        let work = u64::try_from(turn.work).map_err(|_| invalid().with_retained_progress(receipt))?;
        let (result, p) = match turn.result { Ok(value) => value, Err(error) => { charge(effect, work, receipt)?; return Err(carry(error, receipt)) } };
        receipt = receipt.saturating_add(p); charge(effect, work, receipt)?;
        if work != 0 { receipt = receipt.saturating_add(progress(size_of::<TransitionReplayCandidate>())) }
        if let Some(equal) = result { owner.outcome = Some(if equal { TransitionCandidateResult::Exact } else { TransitionCandidateResult::Different }); owner.phase = 2 }
        Ok(receipt)
    }
}
