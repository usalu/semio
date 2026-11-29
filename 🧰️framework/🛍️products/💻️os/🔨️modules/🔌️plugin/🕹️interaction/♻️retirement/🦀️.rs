//! ♻️ Byte-accounted retirement for complete interaction roots and whole-state history mutations.

use crate::mutations::InteractionConfigMutation;
use protocol::{DomainHover, DomainSelection, InteractionState, SelectionMode};
use semio_framework_value::{
    RetirementDemand, ValueError, ValueRefusalKind,
    retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep},
};
use std::mem::ManuallyDrop;
use semio_framework_value::{factory_retire_framed, FactoryProducerReply, FactoryProducerReplyComplete, OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetirementPollExit};
use store::{ArtifactOwnedValueRetirementFactory, ErasedSnapshotRetirement, SnapshotRetirementFactory};
use semio_framework_value::retirement::arc_custody::original::{SharedOriginalRelease, SharedOriginalStorage};

//#region 📦️ReleaseAccounting
/// 🧾️ The one rule for bytes this package releases: a step's receipt carries exactly the heap bytes that step requested and released (`physical == receipt`), once, in the turn that dropped the owner; a release is indivisible, quoted in full by the step that performs it against the grant that funds that step (grants slice copies, never a backing), and a quote is the upper bound of its receipt. Standard map node backing is the framework's one documented unpriced allocation: physical may exceed the receipt there, never undercut it.
/// 🔗️ [`semio_framework_value::retirement::arc_custody::original::SharedOriginalStorage`], [`RetirementDemand`]
pub(crate) fn unshare<T: Send + Sync + 'static>(shared: SharedOriginalStorage<T>) -> (Option<T>, usize) {
    let allocation = SharedOriginalStorage::<T>::allocation_bytes();
    let mut original = match shared.try_owner() { Ok(original) => original, Err(alias) => match alias.retire() { SharedOriginalRelease::Original(original) => original, SharedOriginalRelease::Alias => return (None, 0) } };
    let value = original.take_value();
    let released = if value.is_some() { allocation } else { 0 };
    (value, released)
}

/// 🎟️ Quotes the upper bound of one [`unshare`]: the allocation the last owner releases.
pub(crate) fn unshare_demand<T: Send + Sync + 'static>() -> RetirementDemand { RetirementDemand { release_bytes: SharedOriginalStorage::<T>::allocation_bytes(), depth: 1, ..Default::default() } }
//#endregion 📦️ReleaseAccounting

//#region 📦️OwnedFrontier
#[derive(Default)]
struct RetirementState {
    shared: Option<SharedOriginalStorage<InteractionState>>,
    state: Option<InteractionState>,
    selection: Option<DomainSelection>,
    hover: Option<DomainHover>,
    text: Option<String>,
    bytes: Vec<u8>,
}

/// 🧭️ The single next physical move of the frontier; quote and execution read the same variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Move {
    TruncateBytes,
    ReleaseBytes(usize),
    TextToBytes,
    SelectionId,
    SelectionIdsRelease(usize),
    SelectionGranularity,
    SelectionAnchor,
    SelectionDone,
    HoverId,
    HoverIdsRelease(usize),
    HoverChannel,
    HoverDone,
    Unshare,
    StateSelection,
    StateHover,
    StateMode,
    StateGranularity,
    StateDone,
}

/// ♻️ Fixed-width frontier; payload vectors and strings are detached and drained separately.
struct InteractionRetirement {
    owned: ManuallyDrop<RetirementState>,
}

impl InteractionRetirement {
    fn owned(state: InteractionState) -> Self {
        Self { owned: ManuallyDrop::new(RetirementState { state: Some(state), ..Default::default() }) }
    }
    fn shared(state: SharedOriginalStorage<InteractionState>) -> Self {
        Self { owned: ManuallyDrop::new(RetirementState { shared: Some(state), ..Default::default() }) }
    }

    fn next_move(&self) -> Option<Move> {
        let owned: &RetirementState = &self.owned;
        if !owned.bytes.is_empty() {
            return Some(Move::TruncateBytes);
        }
        if owned.bytes.capacity() != 0 {
            return Some(Move::ReleaseBytes(owned.bytes.capacity()));
        }
        if owned.text.is_some() {
            return Some(Move::TextToBytes);
        }
        if let Some(selection) = owned.selection.as_ref() {
            return Some(if !selection.ids.is_empty() {
                Move::SelectionId
            } else if selection.ids.capacity() != 0 {
                Move::SelectionIdsRelease(selection.ids.capacity() * size_of::<String>())
            } else if selection.granularity.capacity() != 0 {
                Move::SelectionGranularity
            } else if selection.anchor_id.is_some() {
                Move::SelectionAnchor
            } else {
                Move::SelectionDone
            });
        }
        if let Some(hover) = owned.hover.as_ref() {
            return Some(if !hover.ids.is_empty() {
                Move::HoverId
            } else if hover.ids.capacity() != 0 {
                Move::HoverIdsRelease(hover.ids.capacity() * size_of::<String>())
            } else if hover.channel.capacity() != 0 {
                Move::HoverChannel
            } else {
                Move::HoverDone
            });
        }
        if owned.shared.is_some() {
            return Some(Move::Unshare);
        }
        owned.state.as_ref().map(|state| {
            if !state.selection.is_empty() {
                Move::StateSelection
            } else if !state.hover.is_empty() {
                Move::StateHover
            } else if !state.active_mode.is_empty() {
                Move::StateMode
            } else if !state.active_granularity.is_empty() {
                Move::StateGranularity
            } else {
                Move::StateDone
            }
        })
    }

    fn demand_of(movement: Move) -> RetirementDemand {
        let string = size_of::<String>();
        let (copy_bytes, release_bytes) = match movement {
            Move::TruncateBytes => (1, 0),
            Move::ReleaseBytes(bytes) | Move::SelectionIdsRelease(bytes) | Move::HoverIdsRelease(bytes) => (0, bytes),
            Move::TextToBytes | Move::SelectionId | Move::SelectionGranularity | Move::SelectionAnchor | Move::HoverId | Move::HoverChannel => (string, 0),
            Move::StateSelection => (size_of::<(String, DomainSelection)>(), 0),
            Move::StateHover => (size_of::<(String, DomainHover)>(), 0),
            Move::StateMode => (size_of::<(String, SelectionMode)>(), 0),
            Move::StateGranularity => (size_of::<(String, String)>(), 0),
            Move::Unshare => (0, SharedOriginalStorage::<InteractionState>::allocation_bytes()),
            Move::SelectionDone | Move::HoverDone | Move::StateDone => (0, 0),
        };
        RetirementDemand { copy_bytes, release_bytes, depth: 1, ..Default::default() }
    }

    fn demands(&self) -> RetirementDemand {
        self.next_move().map_or_else(Default::default, Self::demand_of)
    }
}

impl ErasedSnapshotRetirement for InteractionRetirement {
 fn native_header_release(&self)->Option<semio_framework_value::RetirementHeaderRelease>{self.terminal_is_empty().then(||unsafe{semio_framework_value::RetirementHeaderRelease::native(self,0,0)})}
 fn close_into<'r>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<semio_framework_value::retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{match self.close_step(body,effect){semio_framework_value::RetainedWorkPoll::Complete(turn)=>Ok(reply.complete(turn.result)),semio_framework_value::RetainedWorkPoll::Pending{..}=>Err(ValueError::invariant("synchronous interaction close left its reply pending"))}}
 fn next_demand(&self,maximum_body_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{let _=maximum_body_bytes;Ok(self.demands())}
 fn next_computational_work(&self,_:usize)->Result<u64,ValueError>{Ok(u64::from(!self.terminal_is_empty()))}

    fn close_step(&mut self, _body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll { let grant = effect.grant(); let result = (|| -> Result<RetainedCloneStep, RetirementPollExit> {
        let idle = RetainedCloneProgress::default();
        let Some(movement) = self.next_move() else {
            return Ok(RetainedCloneStep::Complete(idle));
        };
        let demand = Self::demand_of(movement);
        if grant.maximum_depth < demand.depth {
            return Err(ValueError::literal(ValueRefusalKind::DepthLimit, "interaction retirement exceeds admitted depth").into());
        }
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_release_bytes < demand.release_bytes {
            return Ok(RetainedCloneStep::Progress(idle));
        }
        let owned: &mut RetirementState = &mut self.owned;
        let mut copied_bytes = demand.copy_bytes;
        let mut released_bytes = demand.release_bytes;
        match movement {
            Move::TruncateBytes => {
                copied_bytes = grant.maximum_copy_bytes.min(owned.bytes.len());
                let next = owned.bytes.len() - copied_bytes;
                owned.bytes.truncate(next);
            }
            Move::ReleaseBytes(_) => owned.bytes = Vec::new(),
            Move::TextToBytes => owned.bytes = owned.text.take().expect("quoted text owner").into_bytes(),
            Move::SelectionId => owned.text = owned.selection.as_mut().and_then(|selection| selection.ids.pop()),
            Move::SelectionIdsRelease(_) => owned.selection.as_mut().expect("quoted selection owner").ids = Vec::new(),
            Move::SelectionGranularity => owned.text = owned.selection.as_mut().map(|selection| std::mem::take(&mut selection.granularity)),
            Move::SelectionAnchor => owned.text = owned.selection.as_mut().and_then(|selection| selection.anchor_id.take()),
            Move::SelectionDone => owned.selection = None,
            Move::HoverId => owned.text = owned.hover.as_mut().and_then(|hover| hover.ids.pop()),
            Move::HoverIdsRelease(_) => owned.hover.as_mut().expect("quoted hover owner").ids = Vec::new(),
            Move::HoverChannel => owned.text = owned.hover.as_mut().map(|hover| std::mem::take(&mut hover.channel)),
            Move::HoverDone => owned.hover = None,
            Move::Unshare => (owned.state, released_bytes) = unshare(owned.shared.take().expect("quoted shared owner")),
            Move::StateSelection => {
                let (domain, selection) = owned.state.as_mut().and_then(|state| state.selection.pop_first()).expect("quoted selection entry");
                owned.text = Some(domain);
                owned.selection = Some(selection);
            }
            Move::StateHover => {
                let (domain, hover) = owned.state.as_mut().and_then(|state| state.hover.pop_first()).expect("quoted hover entry");
                owned.text = Some(domain);
                owned.hover = Some(hover);
            }
            Move::StateMode => owned.text = owned.state.as_mut().and_then(|state| state.active_mode.pop_first()).map(|(domain, _)| domain),
            Move::StateGranularity => {
                let (domain, value) = owned.state.as_mut().and_then(|state| state.active_granularity.pop_first()).expect("quoted granularity entry");
                owned.bytes = domain.into_bytes();
                owned.text = Some(value);
            }
            Move::StateDone => owned.state = None,
        }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes, released_bytes, ..idle };
        Ok(if self.terminal_is_empty() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
    })(); RetirementPollExit::settle(effect, result) }

    fn terminal_is_empty(&self) -> bool {
        self.owned.shared.is_none() && self.owned.state.is_none() && self.owned.selection.is_none() && self.owned.hover.is_none() && self.owned.text.is_none() && self.owned.bytes.is_empty() && self.owned.bytes.capacity() == 0
    }

    fn next_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.demands().copy_bytes)
    }

    fn next_capacity_byte_demand(&self, _maximum_body_bytes: usize) -> Result<usize, ValueError> {
        Ok(self.demands().capacity_bytes)
    }

    fn next_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.demands().release_bytes)
    }

    fn next_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.demands().depth)
    }
}

impl Drop for InteractionRetirement {
    fn drop(&mut self) {
        if !self.terminal_is_empty() {
            if !std::thread::panicking() {
                panic!("interaction retirement dropped before exact byte and allocation emptiness");
            }
            return;
        }
        unsafe {
            ManuallyDrop::drop(&mut self.owned);
        }
    }
}
//#endregion 📦️OwnedFrontier

//#region 🏪️StoreOwners
#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct InteractionRetirementFactory;

fn birth_demand() -> RetirementDemand { RetirementDemand { capacity_bytes: size_of::<InteractionRetirement>(), depth: 1, ..Default::default() } }

impl SnapshotRetirementFactory<InteractionState> for InteractionRetirementFactory {
    fn retirement_birth_bytes(&self, _snapshot: &SharedOriginalStorage<InteractionState>) -> usize { size_of::<InteractionRetirement>() }
    fn retire_demands(&self, _snapshot: &SharedOriginalStorage<InteractionState>) -> Result<RetirementDemand, ValueError> { Ok(birth_demand()) }
    fn retire_work_demand(&self, _snapshot: &SharedOriginalStorage<InteractionState>) -> Result<u64, ValueError> { Ok(1) }
    fn retire<'reply>(&self, snapshot: &mut Option<SharedOriginalStorage<InteractionState>>, effect: &mut RetainedAllocationEffect<'_>, reply: FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, OriginalRetirementFailure>) -> FactoryProducerReplyComplete<'reply, OriginalRetirementFailure> { factory_retire_framed(snapshot, effect, reply, InteractionRetirement::shared) }
    fn recover_retire<'reply>(&self, _: &mut Option<SharedOriginalStorage<InteractionState>>, _: &mut RetainedAllocationEffect<'_>, reply: FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, OriginalRetirementFailure>) -> FactoryProducerReplyComplete<'reply, OriginalRetirementFailure> { reply.pending() }
}

impl ArtifactOwnedValueRetirementFactory<InteractionState> for InteractionRetirementFactory {
    fn retire_owned_work_demand(&self, _: &InteractionState) -> Result<u64, ValueError> { Ok(1) }
    fn retirement_birth_bytes(&self, _root: &InteractionState) -> usize { size_of::<InteractionRetirement>() }
    fn retire_owned_demands(&self, _root: &InteractionState) -> Result<RetirementDemand, ValueError> { Ok(birth_demand()) }
    fn retire_owned<'reply>(&self, root: &mut Option<InteractionState>, effect: &mut RetainedAllocationEffect<'_>, reply: FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, OriginalRetirementFailure>) -> FactoryProducerReplyComplete<'reply, OriginalRetirementFailure> { factory_retire_framed(root, effect, reply, InteractionRetirement::owned) }
    fn recover_retire_owned<'reply>(&self, _: &mut Option<InteractionState>, _: &mut RetainedAllocationEffect<'_>, reply: FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, OriginalRetirementFailure>) -> FactoryProducerReplyComplete<'reply, OriginalRetirementFailure> { reply.pending() }
}

impl ArtifactOwnedValueRetirementFactory<InteractionConfigMutation> for InteractionRetirementFactory {
    fn retire_owned_work_demand(&self, _: &InteractionConfigMutation) -> Result<u64, ValueError> { Ok(1) }
    fn retirement_birth_bytes(&self, _mutation: &InteractionConfigMutation) -> usize { size_of::<InteractionRetirement>() }
    fn retire_owned_demands(&self, _mutation: &InteractionConfigMutation) -> Result<RetirementDemand, ValueError> { Ok(birth_demand()) }
    fn retire_owned<'reply>(&self, mutation: &mut Option<InteractionConfigMutation>, effect: &mut RetainedAllocationEffect<'_>, reply: FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, OriginalRetirementFailure>) -> FactoryProducerReplyComplete<'reply, OriginalRetirementFailure> { factory_retire_framed(mutation, effect, reply, |InteractionConfigMutation::SetInteractionState(state)| InteractionRetirement::owned(state.state)) }
    fn recover_retire_owned<'reply>(&self, _: &mut Option<InteractionConfigMutation>, _: &mut RetainedAllocationEffect<'_>, reply: FactoryProducerReply<'reply, dyn ErasedSnapshotRetirement, OriginalRetirementFailure>) -> FactoryProducerReplyComplete<'reply, OriginalRetirementFailure> { reply.pending() }
}

#[doc(hidden)]
pub fn interaction_store_owners(grant: RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<InteractionState, InteractionConfigMutation>, RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<InteractionState, InteractionConfigMutation>> {
    store::os_store::document_store_owners::DocumentStoreOwners::admit_source_constructor(grant, || (InteractionRetirementFactory, InteractionRetirementFactory, InteractionRetirementFactory, store::ArtifactStoreCursorDisposer::<InteractionState, InteractionConfigMutation>::new()))
}

#[doc(hidden)]
pub fn interaction_store_owners_source_demands()->Result<RetirementDemand,ValueError>{
 type Owners=store::os_store::document_store_owners::DocumentStoreOwners<InteractionState,InteractionConfigMutation>;
 type Disposer=store::ArtifactStoreCursorDisposer<InteractionState,InteractionConfigMutation>;
 Ok(RetirementDemand{copy_bytes:0,capacity_bytes:Owners::source_birth_bytes::<InteractionRetirementFactory,InteractionRetirementFactory,InteractionRetirementFactory,Disposer>()?,depth:1,..Default::default()})
}

/// 🎟️ Funds the interaction catalog from its own quoted source and ticket demands.
fn funded_interaction_store_owners() -> Result<store::os_store::document_store_owners::DocumentStoreOwners<InteractionState, InteractionConfigMutation>, ValueError> {
    let capacity = store::os_store::document_store_owners::DocumentStoreOwners::<InteractionState, InteractionConfigMutation>::source_birth_bytes::<InteractionRetirementFactory, InteractionRetirementFactory, InteractionRetirementFactory, store::ArtifactStoreCursorDisposer<InteractionState, InteractionConfigMutation>>()?;
    store::os_store::document_store_owners::complete_unscheduled_catalog(interaction_store_owners(RetainedCloneGrant { maximum_items: 1, maximum_capacity_bytes: capacity, maximum_depth: 1, ..Default::default() }))
}
//#endregion 🏪️StoreOwners

#[cfg(test)]
#[path = "🧪️tests/♻️retirement/🦀️.rs"]
mod tests;
