//! 🔏️ A parent-only paid operation comparison that cannot issue an archive coverage receipt.
use super::{Arc, ArtifactOperationWire, Edit, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, StoreDerived, StoreLog, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_framework_value::ArtifactOwnedValueRetirementFactory;
use semio_framework_value::{FactoryAuthority, FactoryRetirement, RetainedAllocationEffect, RetainedWorkPoll, RetirementDemand, ValueRefusalKind};
use semio_framework_replication_ids::EDIT_MAXIMUM_BYTES;
use semio_os_store_engine_core::lifted_store::RetainedCommittedEditSearch;
use semio_os_store_operation_wire::ArtifactOriginalOperationComparison;
use semio_os_store_replay_operation::native::history::{OriginalHistoryInput, OriginalHistorySource};
use std::ops::{Deref, DerefMut};

#[path = "🏭️factory/🦀️.rs"]
mod factory;
pub use factory::{OwnedParentReplayProbe, ParentReplayBirth, ParentReplayProbeFactory, ParentReplayProbeOwner};

#[path = "transition-candidate.rs"]
mod transition_candidate;
pub use transition_candidate::{TransitionCandidateResult, TransitionReplayCandidate};

/// 🚫️ A completed probe is still refused until an exact archive owner supplies its own evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParentReplayProbeRefusal {
    ArchiveAuthorityUnavailable,
    PayloadMismatch,
    Cancelled,
}

/// 🧵️ Holds one exact input while its candidate edit is loaned, encoded, compared and returned.
pub struct ParentReplayProbe<M: Sync + 'static> {
    search: RetainedCommittedEditSearch,
    key: semio_os_vcs::ArtifactHistoryReadKey,
    index: usize,
    wire: ArtifactOperationWire<M>,
    issuer: Option<Arc<dyn ArtifactOwnedValueRetirementFactory<Edit<M>>>>,
    source: Option<OriginalHistorySource<Edit<M>>>,
    input: OriginalHistoryInput<M>,
    comparison: Option<ArtifactOriginalOperationComparison<M>>,
    factory: Option<FactoryAuthority>,
    phase: u8,
    closing: bool,
    done: bool,
    refusal: Option<ParentReplayProbeRefusal>,
}
fn invalid() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvariantViolated, "parent replay probe owner or revision changed")
}
fn fixed(bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }
}
fn birth_demands<M: Sync + 'static>() -> RetirementDemand {
    fixed(std::mem::size_of::<ParentReplayProbe<M>>() + std::mem::size_of::<Option<RetainedCommittedEditSearch>>() + std::mem::size_of::<semio_os_vcs::ArtifactHistoryReadKey>() + std::mem::size_of::<usize>())
}
fn progress(bytes: usize) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }
}
fn settled(poll: semio_framework_value::OriginalRetirementPoll) -> Result<RetainedCloneStep, ValueError> {
    match poll {
        RetainedWorkPoll::Pending { .. } => Ok(RetainedCloneStep::Progress(Default::default())),
        RetainedWorkPoll::Complete(turn) => turn.result.map_err(|error| error.into_value_error()),
    }
}

impl<P, M, Log> StoreDerived<'_, P, M, Log>
where
    P: semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P> + Sync,
    Log: Deref<Target = StoreLog<P, M>>,
{
    /// 🎟️ Starts only from the same Store's completed parent candidate; no archive authority is implied.
    pub fn admit_parent_replay_probe(
        &self,
        search: &mut Option<RetainedCommittedEditSearch>,
        incoming: &semio_os_spr::MutationEnvelope,
        grant: RetainedCloneGrant,
        fuel: u64,
    ) -> semio_framework_value::RetainedWorkOutcome<(Option<ParentReplayProbe<M>>, RetainedCloneProgress)> {
        let bytes = std::mem::size_of::<ParentReplayProbe<M>>() + std::mem::size_of::<Option<RetainedCommittedEditSearch>>();
        let d = birth_demands::<M>();
        if !retained_clone_grant_admits(grant, d) {
            return semio_framework_value::RetainedWorkOutcome { result: Ok((None, Default::default())), work: 0 };
        }
        let Some(search_ref) = search.as_ref() else { return semio_framework_value::RetainedWorkOutcome { result: Err(invalid()), work: 0 } };
        let Some(wire) = self.log.operation_wire else { return semio_framework_value::RetainedWorkOutcome { result: Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "parent replay probe has no installed operation wire")), work: 0 } };
        if incoming.diff.payload.retained_bytes().len() > EDIT_MAXIMUM_BYTES {
            return semio_framework_value::RetainedWorkOutcome { result: Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "parent replay payload exceeds edit bound")), work: 0 };
        }
        if fuel == 0 {
            return semio_framework_value::RetainedWorkOutcome { result: Ok((None, Default::default())), work: 0 };
        }
        let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - bytes, ..grant };
        let turn = self.log.committed_edit_read_key(search_ref, incoming, self.cursor.generation, child, fuel - 1);
        let Some((key, index)) = (match turn.result {
            Ok((value, _)) => value,
            Err(error) => return semio_framework_value::RetainedWorkOutcome { result: Err(error), work: turn.work },
        }) else {
            return semio_framework_value::RetainedWorkOutcome { result: Ok((None, Default::default())), work: turn.work };
        };
        let owner = ParentReplayProbe {
            search: search.take().expect("quoted search remains retained"),
            key,
            index,
            wire,
            issuer: None,
            source: None,
            input: Default::default(),
            comparison: None,
            factory: None,
            phase: 0,
            closing: false,
            done: false,
            refusal: None,
        };
        semio_framework_value::RetainedWorkOutcome { result: Ok((Some(owner), progress(d.copy_bytes))), work: turn.work + 1 }
    }
}

impl<M: Sync + 'static> ParentReplayProbe<M> {
    /// 📊️ Names the current bounded phase for progress display.
    pub fn phase(&self) -> u8 {
        self.phase
    }
    /// 🚫️ Only terminal refusal is exposed; equality alone never certifies archive coverage.
    pub fn refusal(&self, incoming: &semio_os_spr::MutationEnvelope) -> Option<ParentReplayProbeRefusal> {
        if self.done && self.search.matches(incoming) {
            self.refusal
        } else {
            None
        }
    }
    /// 🪪️ Checks only the retained row address; its original admission owner must remain live.
    pub fn matches(&self, incoming: &semio_os_spr::MutationEnvelope) -> bool {
        self.search.matches(incoming)
    }
    pub fn terminal_is_empty(&self) -> bool {
        self.done && self.issuer.is_none() && self.source.is_none() && self.input.terminal_is_empty() && self.comparison.is_none() && self.factory.is_none()
    }
    /// 🛑️ Cancels further work and preserves all original return obligations.
    pub fn cancel(&mut self) {
        if !self.closing {
            self.refusal.get_or_insert(ParentReplayProbeRefusal::Cancelled);
            self.closing = true;
            if let Some(comparison) = self.comparison.as_mut() {
                comparison.begin_close()
            }
            if let Some(source) = self.source.as_mut() {
                source.begin_close()
            }
        }
    }
    fn valid<P, Log>(&mut self, store: &StoreDerived<'_, P, M, Log>, incoming: &semio_os_spr::MutationEnvelope, grant: RetainedCloneGrant, fuel: u64) -> Result<(), ValueError>
    where
        P: semio_os_spr::StoreState,
        M: semio_os_spr::StoreMutationFor<P>,
        Log: Deref<Target = StoreLog<P, M>>,
    {
        let turn = store.log.advance_committed_edit_search(&mut self.search, incoming, store.cursor.generation, grant, fuel);
        let candidate = turn.result?.0;
        if candidate != Some((self.key.key, self.index)) {
            return Err(invalid());
        }
        Ok(())
    }
    /// 📏️ Quotes the next projection, codec, comparison or physical return.
    pub fn demands<P, Log>(&self, store: &StoreDerived<'_, P, M, Log>, body: usize) -> Result<RetirementDemand, ValueError>
    where
        P: semio_os_spr::StoreState,
        M: semio_os_spr::StoreMutationFor<P>,
        Log: Deref<Target = StoreLog<P, M>>,
    {
        if self.done {
            return Ok(Default::default());
        }
        if self.closing {
            return self.close_demands(store, body);
        }
        let mut d = match self.phase {
            0 => store.history_edit_read_issuer_demands(),
            1 => OriginalHistorySource::<Edit<M>>::constructor_demand(),
            2 => self.source.as_ref().ok_or_else(invalid)?.projection_demands(&store.log.envelope.vcs.edits, body, &self.input, self.index + 1, |edit| &edit.forwards[self.index])?,
            3 => ArtifactOriginalOperationComparison::<M>::birth_demands(),
            4 => self.comparison.as_ref().ok_or_else(invalid)?.demands(body)?,
            _ => return Err(invalid()),
        };
        d.copy_bytes = d.copy_bytes.checked_add(1).ok_or_else(invalid)?;
        Ok(d)
    }
    /// ⏭️ Advances one funded Store loan, codec action or return; failure requires continuing closure.
    pub fn step<P, Log>(&mut self, store: &mut StoreDerived<'_, P, M, Log>, incoming: &semio_os_spr::MutationEnvelope, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError>
    where
        P: semio_os_spr::StoreState,
        M: semio_os_spr::StoreMutationFor<P>,
        Log: DerefMut<Target = StoreLog<P, M>>,
    {
        if !self.search.matches(incoming) {
            if self.done {
                return Err(invalid());
            }
            self.refusal = Some(ParentReplayProbeRefusal::Cancelled);
            self.cancel()
        }
        if self.done {
            return Ok(RetainedCloneStep::Complete(Default::default()));
        }
        if self.closing {
            return self.close_step(store, incoming, effect);
        }
        let grant = effect.grant();
        let result = (|| {
            self.valid(store, incoming, grant, effect.remaining_work_units()?)?;
            let d = self.demands(store, grant.maximum_copy_bytes)?;
            if !retained_clone_grant_admits(grant, d) {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - 1, ..grant };
            let work = effect.remaining_work_units()?;
            if work == 0 {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let before = self.phase;
            let mut p = match self.phase {
                0 => {
                    if !effect.performed(1)? {
                        return Ok(RetainedCloneStep::Progress(Default::default()));
                    }
                    let step = store.admit_history_edit_read_issuer(&mut self.issuer, child)?;
                    if self.issuer.is_some() {
                        self.phase = 1
                    }
                    step.progress()
                }
                1 => {
                    if !effect.performed(1)? {
                        return Ok(RetainedCloneStep::Progress(Default::default()));
                    }
                    let Some((source, p)) = OriginalHistorySource::admit(self.key, self.issuer.as_ref().ok_or_else(invalid)?, child)? else { return Ok(RetainedCloneStep::Progress(Default::default())) };
                    self.source = Some(source);
                    self.phase = 2;
                    p
                }
                2 => {
                    let index = self.index;
                    let turn = self.source.as_mut().ok_or_else(invalid)?.advance(&mut store.log.envelope.vcs.edits, &mut self.input, index + 1, |edit| &edit.forwards[index], &mut effect.nested_within(child, work - 1));
                    let step = turn.result?;
                    if self.input.is_some() {
                        self.phase = 3
                    }
                    step.progress()
                }
                3 => {
                    if !effect.performed(1)? {
                        return Ok(RetainedCloneStep::Progress(Default::default()));
                    }
                    let maximum = EDIT_MAXIMUM_BYTES;
                    let capacity = maximum.saturating_mul(2).saturating_add(1024 * 1024);
                    let Some((comparison, p)) = ArtifactOriginalOperationComparison::admit(self.input.slot(), self.wire, &incoming.diff.payload, maximum, capacity, child)? else { return Ok(RetainedCloneStep::Progress(Default::default())) };
                    self.comparison = Some(comparison);
                    self.phase = 4;
                    p
                }
                4 => {
                    let comparison = self.comparison.as_mut().ok_or_else(invalid)?;
                    let step = comparison.advance(&incoming.diff.payload, &mut effect.nested_within(child, work - 1))?;
                    if let Some(equal) = comparison.result() {
                        self.refusal = Some(if equal { ParentReplayProbeRefusal::ArchiveAuthorityUnavailable } else { ParentReplayProbeRefusal::PayloadMismatch });
                        self.closing = true;
                        comparison.begin_close();
                        self.source.as_mut().ok_or_else(invalid)?.begin_close()
                    }
                    step.progress()
                }
                _ => return Err(invalid()),
            };
            if p != Default::default() || self.phase != before || self.closing {
                if (before == 2 || before == 4) && !effect.performed(1)? {
                    return Err(invalid());
                }
                p.copied_items = p.copied_items.max(1);
                p.copied_bytes = p.copied_bytes.checked_add(1).ok_or_else(invalid)?;
            }
            if !p.fits(grant) {
                return Err(invalid().with_retained_progress(p));
            }
            Ok(RetainedCloneStep::Progress(p))
        })();
        if result.is_err() {
            self.cancel()
        }
        result
    }
    fn close_demands<P, Log>(&self, store: &StoreDerived<'_, P, M, Log>, body: usize) -> Result<RetirementDemand, ValueError>
    where
        P: semio_os_spr::StoreState,
        M: semio_os_spr::StoreMutationFor<P>,
        Log: Deref<Target = StoreLog<P, M>>,
    {
        if let Some(comparison) = self.comparison.as_ref() {
            return if comparison.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<ArtifactOriginalOperationComparison<M>>>())) } else { comparison.close_demands(body) };
        }
        if self.input.occupied() {
            return if self.input.terminal_is_empty() { Ok(fixed(std::mem::size_of::<OriginalHistoryInput<M>>())) } else { self.input.close_demand(body) };
        }
        if let Some(source) = self.source.as_ref() {
            return if source.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<OriginalHistorySource<Edit<M>>>>())) } else { source.close_demands(&store.log.envelope.vcs.edits, body) };
        }
        if self.issuer.is_some() {
            return Ok(fixed(std::mem::size_of::<Arc<dyn ArtifactOwnedValueRetirementFactory<Edit<M>>>>()));
        }
        if let Some(factory) = self.factory.as_ref() {
            return if factory.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<FactoryAuthority>>())) } else { factory.demands(body) };
        }
        Ok(fixed(1))
    }
    fn close_step<P, Log>(&mut self, store: &mut StoreDerived<'_, P, M, Log>, incoming: &semio_os_spr::MutationEnvelope, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError>
    where
        P: semio_os_spr::StoreState,
        M: semio_os_spr::StoreMutationFor<P>,
        Log: DerefMut<Target = StoreLog<P, M>>,
    {
        let grant = effect.grant();
        let d = self.close_demands(store, grant.maximum_copy_bytes)?;
        if !retained_clone_grant_admits(grant, d) {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        if let Some(comparison) = self.comparison.as_mut() {
            if !comparison.terminal_is_empty() {
                return comparison.close_step(effect).map(|step| RetainedCloneStep::Progress(step.progress()));
            }
            if !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            self.comparison = None;
            return Ok(RetainedCloneStep::Progress(progress(d.copy_bytes)));
        }
        if self.input.occupied() {
            if self.input.terminal_is_empty() {
                if !effect.performed(1)? {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                self.input.vacate();
                return Ok(RetainedCloneStep::Progress(progress(d.copy_bytes)));
            }
            return settled(self.input.close_step(effect)).map(|step| RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(source) = self.source.as_mut() {
            if !source.terminal_is_empty() {
                return source.close_step(&mut store.log.envelope.vcs.edits, effect).result.map(|step| RetainedCloneStep::Progress(step.progress()));
            }
            if !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            self.source = None;
            return Ok(RetainedCloneStep::Progress(progress(d.copy_bytes)));
        }
        if let Some(issuer) = self.issuer.take() {
            if !effect.performed(1)? {
                self.issuer = Some(issuer);
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let factory: Arc<dyn FactoryRetirement> = issuer;
            self.factory = Some(FactoryAuthority::new(factory));
            return Ok(RetainedCloneStep::Progress(progress(d.copy_bytes)));
        }
        if let Some(factory) = self.factory.as_mut() {
            if !factory.terminal_is_empty() {
                return settled(factory.step(grant.maximum_copy_bytes, effect)).map(|step| RetainedCloneStep::Progress(step.progress()));
            }
            if !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            self.factory = None;
            return Ok(RetainedCloneStep::Progress(progress(d.copy_bytes)));
        }
        if self.refusal == Some(ParentReplayProbeRefusal::ArchiveAuthorityUnavailable) {
            let work = StoreLog::<P, M>::duplicate_readiness_work();
            if effect.remaining_work_units()? < work.saturating_add(1) {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let turn = store.log.duplicate_readiness(incoming, work);
            if !effect.performed(work)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            if !matches!(turn.result, Ok(Some(true))) {
                self.refusal = Some(ParentReplayProbeRefusal::Cancelled)
            }
        }
        if !effect.performed(1)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        self.refusal.get_or_insert(ParentReplayProbeRefusal::Cancelled);
        self.done = true;
        Ok(RetainedCloneStep::Complete(progress(1)))
    }
}
impl<M: Sync + 'static> Drop for ParentReplayProbe<M> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "parent replay probe requires paid original return")
    }
}
