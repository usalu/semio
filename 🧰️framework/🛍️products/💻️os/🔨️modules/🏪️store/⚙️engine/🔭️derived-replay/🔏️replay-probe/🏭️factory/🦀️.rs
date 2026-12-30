//! 🏭️ Installs the paid parent probe for mutation types with an immutable projection.
use super::{ParentReplayProbe, ParentReplayProbeRefusal, RetainedCommittedEditSearch, StoreDerived, StoreLog, birth_demands};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_os_spr::{MutationEnvelope, StoreMutationFor, StoreState};
use std::mem::size_of;

type Read<'a, P, M> = StoreDerived<'a, P, M, &'a StoreLog<P, M>>;
type Write<'a, P, M> = StoreDerived<'a, P, M, &'a mut StoreLog<P, M>>;

/// 🔌️ A mounted owner can drive and release the probe without imposing Sync on every app.
pub trait ParentReplayProbeOwner<P: StoreState, M: StoreMutationFor<P>>: Send {
    fn phase(&self) -> u8;
    fn refusal(&self, incoming: &MutationEnvelope) -> Option<ParentReplayProbeRefusal>;
    fn cancel(&mut self);
    fn terminal_is_empty(&self) -> bool;
    fn release_bytes(&self) -> usize;
    fn demands(&self, store: &Read<'_, P, M>, body: usize) -> Result<RetirementDemand, ValueError>;
    fn step(&mut self, store: &mut Write<'_, P, M>, incoming: &MutationEnvelope, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError>;
}

impl<P: StoreState, M: StoreMutationFor<P> + Send + Sync> ParentReplayProbeOwner<P, M> for ParentReplayProbe<M> {
    fn phase(&self) -> u8 { self.phase() }
    fn refusal(&self, incoming: &MutationEnvelope) -> Option<ParentReplayProbeRefusal> { self.refusal(incoming) }
    fn cancel(&mut self) { self.cancel() }
    fn terminal_is_empty(&self) -> bool { self.terminal_is_empty() }
    fn release_bytes(&self) -> usize { size_of::<Self>() }
    fn demands(&self, store: &Read<'_, P, M>, body: usize) -> Result<RetirementDemand, ValueError> { self.demands(store, body) }
    fn step(&mut self, store: &mut Write<'_, P, M>, incoming: &MutationEnvelope, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> { self.step(store, incoming, effect) }
}

pub type OwnedParentReplayProbe<P, M> = Box<dyn ParentReplayProbeOwner<P, M>>;
pub type ParentReplayBirth<P, M> = RetainedWorkOutcome<(Option<OwnedParentReplayProbe<P, M>>, RetainedCloneProgress)>;

type Admit<P, M> = fn(&Read<'_, P, M>, &mut Option<RetainedCommittedEditSearch>, &MutationEnvelope, RetainedCloneGrant, u64) -> ParentReplayBirth<P, M>;

/// 🎟️ The concrete app selects this factory at the mutation type's Sync boundary.
pub struct ParentReplayProbeFactory<P: StoreState, M: StoreMutationFor<P>> {
    demands: RetirementDemand,
    admit: Admit<P, M>,
}

impl<P: StoreState, M: StoreMutationFor<P>> ParentReplayProbeFactory<P, M> {
    pub fn native() -> Self where M: Send + Sync {
        Self { demands: factory_demands::<P, M>(), admit: admit::<P, M> }
    }

    pub fn birth_demands(&self) -> RetirementDemand { self.demands }

    pub fn admit(&self, store: &Read<'_, P, M>, search: &mut Option<RetainedCommittedEditSearch>, incoming: &MutationEnvelope, grant: RetainedCloneGrant, fuel: u64) -> ParentReplayBirth<P, M> {
        (self.admit)(store, search, incoming, grant, fuel)
    }
}

fn placement_bytes<P: StoreState, M: StoreMutationFor<P> + Sync>() -> usize {
    size_of::<ParentReplayProbe<M>>() + size_of::<Option<OwnedParentReplayProbe<P, M>>>()
}

fn factory_demands<P: StoreState, M: StoreMutationFor<P> + Sync>() -> RetirementDemand {
    let mut demands = birth_demands::<M>();
    demands.copy_bytes += placement_bytes::<P, M>();
    demands.capacity_bytes = size_of::<ParentReplayProbe<M>>();
    demands
}

fn admit<P: StoreState, M: StoreMutationFor<P> + Send + Sync>(store: &Read<'_, P, M>, search: &mut Option<RetainedCommittedEditSearch>, incoming: &MutationEnvelope, grant: RetainedCloneGrant, fuel: u64) -> ParentReplayBirth<P, M> {
    let demand = factory_demands::<P, M>();
    if fuel == 0 || !retained_clone_grant_admits(grant, demand) {
        return RetainedWorkOutcome { result: Ok((None, Default::default())), work: 0 };
    }
    let placement = placement_bytes::<P, M>();
    let child = RetainedCloneGrant {
        maximum_copy_bytes: grant.maximum_copy_bytes - placement,
        maximum_capacity_bytes: grant.maximum_capacity_bytes - demand.capacity_bytes,
        ..grant
    };
    let outcome = store.admit_parent_replay_probe(search, incoming, child, fuel - 1);
    let work = outcome.work;
    match outcome.result {
        Ok((Some(probe), mut progress)) => {
            progress.copied_bytes += placement;
            progress.retained_capacity_bytes += demand.capacity_bytes;
            RetainedWorkOutcome { result: Ok((Some(Box::new(probe)), progress)), work: work + 1 }
        }
        Ok((None, progress)) => RetainedWorkOutcome { result: Ok((None, progress)), work },
        Err(error) => RetainedWorkOutcome { result: Err(error), work },
    }
}
