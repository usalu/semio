//! 📦️ A checked native range packet bound to its mounted operation and window.
use super::{background_settle::{BackgroundCheckout, BackgroundQueryFence}, operation_custody, ActorId, KernelPoolState};
use std::sync::{Mutex, OnceLock};
use crate::parallel_runtime::OriginalRangeOffer;

/// 🔒️ One original-source-validated range attached to a live mounted operation.
pub struct NativeRangePacket { instance: u32, offer: OriginalRangeOffer, witness: operation_custody::OperationWitness }

impl NativeRangePacket {
    /// ↩️ Returns the original offer to its pool-owned refusal path.
    pub(super) fn into_offer(self) -> OriginalRangeOffer { self.offer }
    /// 🎭️ The exact mounted instance.
    pub fn instance(&self) -> u32 { self.instance }
    /// 🎫️ The exact pending request.
    pub fn request_id(&self) -> u64 { self.offer.request_id() }
    /// 🧵️ The guest operation identity.
    pub fn operation(&self) -> u64 { self.offer.operation() }
    /// 🧬️ The guest operation generation.
    pub fn generation(&self) -> u64 { self.offer.generation() }
    /// 📸️ The original document revision.
    pub fn revision(&self) -> [u8; 32] { self.offer.revision() }
    /// 🔗️ The original bounded source address.
    pub fn url(&self) -> &str { self.offer.url() }
    /// 📍️ The byte offset within the source.
    pub fn offset(&self) -> u64 { self.offer.offset() }
    /// 📏️ The requested byte count.
    pub fn length(&self) -> u32 { self.offer.length() }
    /// 🪪️ The original revocable operation and window witness.
    pub fn witness(&self) -> &operation_custody::OperationWitness { &self.witness }
}

impl KernelPoolState {
    /// 📥️ Attaches a validated packet only to its matching live actor and operation.
    pub(super) fn stage_native_range(&self, instance: u32, offer: OriginalRangeOffer) -> Result<NativeRangePacket, OriginalRangeOffer> {
        if self.instances.get(&instance).copied() != Some(ActorId(offer.actor())) { return Err(offer); }
        let Some(witness) = operation_custody::capture_mounted(instance, offer.operation(), offer.generation()) else { return Err(offer) };
        Ok(NativeRangePacket { instance, offer, witness })
    }
}

const NATIVE_RANGE_SLOTS: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq)]
struct RangeKey { instance: u32, activation: u64, actor: u64, operation: u64, generation: u64, request: u64, source_operation: u64, source_generation: u64, source_epoch: u64, sequence: u64 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct RangeTicket { slot: usize, generation: u64 }
#[derive(Clone, Copy, PartialEq, Eq)]
enum RangeSlotPhase { Pending, Leased, Abandoned, AwaitingReturn, Returned, PositiveAwaitingReturn, PositiveReady, PositiveLeased }
struct RangeSlot<T> { key: RangeKey, ticket: RangeTicket, phase: RangeSlotPhase, value: Option<T> }
#[derive(Clone, Copy)]
struct ReturnedSource { instance: u32, activation: u64, actor: u64, source_operation: u64, source_generation: u64, epoch: u64 }
#[derive(Clone, Copy)]
struct RangeWatermark { instance: u32, activation: u64, actor: u64, source_operation: u64, source_generation: u64, epoch: u64 }
struct RangeSlots<T, const N: usize> { slots: [Option<RangeSlot<T>>; N], watermarks: [Option<RangeWatermark>; N], next: u64 }

impl<T, const N: usize> RangeSlots<T, N> {
    fn new() -> Self { Self { slots: std::array::from_fn(|_| None), watermarks: std::array::from_fn(|_| None), next: 0 } }
    fn insert(&mut self, key: RangeKey, value: T) -> Result<RangeTicket, T> {
        if self.slots.iter().flatten().any(|slot| slot.key.instance == key.instance && slot.key.activation == key.activation && slot.key.request == key.request) { return Err(value); }
        if self.slots.iter().flatten().any(|slot| slot.key.instance == key.instance && slot.key.activation == key.activation && slot.key.actor == key.actor && (slot.key.source_operation != key.source_operation || slot.key.source_generation != key.source_generation || slot.key.source_epoch != key.source_epoch || slot.key.sequence >= key.sequence || !matches!(slot.phase, RangeSlotPhase::AwaitingReturn | RangeSlotPhase::PositiveAwaitingReturn))) { return Err(value); }
        let existing = self.watermarks.iter().position(|mark| mark.is_some_and(|mark| mark.instance == key.instance && mark.activation == key.activation && mark.actor == key.actor));
        if let Some(mark) = existing.and_then(|index| self.watermarks[index]) {
            if mark.source_operation != key.source_operation || mark.source_generation != key.source_generation || key.source_epoch <= mark.epoch { return Err(value); }
        }
        let Some(index) = self.slots.iter().position(Option::is_none) else { return Err(value) };
        let Some(mark_index) = existing.or_else(|| self.watermarks.iter().position(Option::is_none)) else { return Err(value) };
        let Some(generation) = self.next.checked_add(1) else { return Err(value) };
        if existing.is_none() { self.watermarks[mark_index] = Some(RangeWatermark { instance: key.instance, activation: key.activation, actor: key.actor, source_operation: key.source_operation, source_generation: key.source_generation, epoch: 0 }); }
        self.next = generation;
        let ticket = RangeTicket { slot: index, generation };
        self.slots[index] = Some(RangeSlot { key, ticket, phase: RangeSlotPhase::Pending, value: Some(value) });
        Ok(ticket)
    }
    fn project_positive(&mut self, exact: RangeKey) -> bool {
        let mut matches = self.slots.iter_mut().flatten().filter(|slot| slot.key == exact);
        let Some(slot) = matches.next() else { return false };
        if matches.next().is_some() || slot.phase != RangeSlotPhase::Pending || slot.value.is_none() { return false; }
        slot.phase = RangeSlotPhase::PositiveAwaitingReturn;
        true
    }
    #[cfg(test)]
    fn test_mark_positive_sent(&mut self, ticket: RangeTicket) -> bool {
        let Some(slot) = self.slots.get_mut(ticket.slot).and_then(Option::as_mut) else { return false };
        if slot.ticket != ticket || slot.phase != RangeSlotPhase::Pending || slot.value.is_none() { return false; }
        slot.phase = RangeSlotPhase::PositiveAwaitingReturn;
        true
    }
    fn has_ready(&self, instance: u32) -> bool {
        self.slots.iter().flatten().any(|slot| slot.key.instance == instance && slot.phase == RangeSlotPhase::PositiveReady)
    }
    fn take_ready(&mut self, instance: u32) -> Option<(RangeTicket, T)> {
        let slot = self.slots.iter_mut().flatten().find(|slot| slot.key.instance == instance && slot.phase == RangeSlotPhase::PositiveReady)?;
        let value = slot.value.take()?;
        slot.phase = RangeSlotPhase::PositiveLeased;
        Some((slot.ticket, value))
    }
    fn is_positive_leased(&self, ticket: RangeTicket) -> bool {
        self.slots.get(ticket.slot).and_then(Option::as_ref).is_some_and(|slot| slot.ticket == ticket && slot.phase == RangeSlotPhase::PositiveLeased && slot.value.is_none())
    }
    fn take_next_abandoned(&mut self) -> Option<(RangeTicket, T)> {
        let slot = self.slots.iter_mut().flatten().find(|slot| slot.phase == RangeSlotPhase::Abandoned)?;
        let value = slot.value.take()?;
        slot.phase = RangeSlotPhase::Leased;
        Some((slot.ticket, value))
    }
    fn mark_awaiting_return(&mut self, ticket: RangeTicket, value: T) -> bool {
        let Some(slot) = self.slots.get_mut(ticket.slot).and_then(Option::as_mut) else { return false };
        if slot.ticket != ticket || slot.phase != RangeSlotPhase::Leased || slot.value.is_some() { return false; }
        slot.value = Some(value);
        slot.phase = RangeSlotPhase::AwaitingReturn;
        true
    }
    fn observe_return(&mut self, returned: ReturnedSource) -> bool {
        let matches = |key: RangeKey| key.instance == returned.instance && key.activation == returned.activation && key.actor == returned.actor && key.source_operation == returned.source_operation && key.source_generation == returned.source_generation && key.source_epoch == returned.epoch;
        let Some(key) = self.slots.iter().flatten().find(|slot| matches!(slot.phase, RangeSlotPhase::AwaitingReturn | RangeSlotPhase::PositiveAwaitingReturn) && matches(slot.key)).map(|slot| slot.key) else { return false };
        if self.slots.iter().flatten().any(|slot| matches(slot.key) && !matches!(slot.phase, RangeSlotPhase::AwaitingReturn | RangeSlotPhase::PositiveAwaitingReturn)) { return false; }
        let Some(mark) = self.watermarks.iter_mut().flatten().find(|mark| mark.instance == key.instance && mark.activation == key.activation && mark.actor == key.actor && mark.source_operation == returned.source_operation && mark.source_generation == returned.source_generation) else { return false };
        if returned.epoch <= mark.epoch { return false; }
        mark.epoch = returned.epoch;
        for slot in self.slots.iter_mut().flatten() {
            if slot.key.instance == key.instance && slot.key.activation == key.activation && matches(slot.key) {
                slot.phase = match slot.phase { RangeSlotPhase::AwaitingReturn => RangeSlotPhase::Returned, RangeSlotPhase::PositiveAwaitingReturn => RangeSlotPhase::PositiveReady, other => other };
            }
        }
        true
    }
    #[cfg(test)]
    fn retire_returned_granted(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
        let Some(index) = self.slots.iter().position(|slot| slot.as_ref().is_some_and(|slot| slot.phase == RangeSlotPhase::Returned)) else { return Ok(None) };
        self.retire_returned_index_granted(index, effect)
    }
    fn retire_returned_index_granted(&mut self, index: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
        if !self.slots.get(index).and_then(Option::as_ref).is_some_and(|slot| slot.phase == RangeSlotPhase::Returned) { return Ok(None); }
        let demand = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<RangeSlot<T>>>(), depth: 1, ..Default::default() };
        let work = demand.step_work();
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(None); }
        self.slots[index] = None;
        Ok(Some(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    fn reclaim_dead_watermarks(&mut self, live: impl Fn(u32, u64) -> bool) {
        let slots = &self.slots;
        for entry in &mut self.watermarks {
            if entry.is_some_and(|mark| !live(mark.instance, mark.activation) && !slots.iter().flatten().any(|slot| slot.key.instance == mark.instance && slot.key.activation == mark.activation && slot.key.actor == mark.actor)) { *entry = None; }
        }
    }
    #[cfg(test)]
    fn take(&mut self, instance: u32) -> Option<(RangeTicket, T)> {
        let slot = self.slots.iter_mut().flatten().find(|slot| slot.key.instance == instance && slot.phase == RangeSlotPhase::Pending)?;
        let value = slot.value.take()?;
        slot.phase = RangeSlotPhase::Leased;
        Some((slot.ticket, value))
    }
    fn return_abandoned(&mut self, ticket: RangeTicket, value: T) -> bool {
        let Some(slot) = self.slots.get_mut(ticket.slot).and_then(Option::as_mut) else { return false };
        if slot.ticket != ticket || slot.value.is_some() { return false; }
        let next = match slot.phase { RangeSlotPhase::Leased => RangeSlotPhase::Abandoned, RangeSlotPhase::PositiveLeased => RangeSlotPhase::Returned, _ => return false };
        slot.value = Some(value);
        slot.phase = next;
        true
    }
}

fn slots() -> &'static Mutex<RangeSlots<NativeRangePacket, NATIVE_RANGE_SLOTS>> {
    static SLOTS: OnceLock<Mutex<RangeSlots<NativeRangePacket, NATIVE_RANGE_SLOTS>>> = OnceLock::new();
    SLOTS.get_or_init(|| Mutex::new(RangeSlots::new()))
}

/// 🪢️ A funded host Source bound to one exact positive lease ticket, not a guest IPC receipt.
pub struct NativeRangeHostSourceWitness {
    ticket: RangeTicket,
    source: semio_framework_value::retained_clone::OriginalSourceTurnIdentity,
}

fn host_binding_matches(
    expected_ticket: RangeTicket,
    current_ticket: RangeTicket,
    registered: Option<semio_framework_value::retained_clone::OriginalSourceTurnIdentity>,
    source: semio_framework_value::retained_clone::OriginalSourceTurnIdentity,
    effect_source: Option<semio_framework_value::retained_clone::OriginalSourceTurnIdentity>,
    positive: bool,
) -> bool {
    expected_ticket == current_ticket && registered == Some(source) && effect_source == Some(source) && positive
}

impl NativeRangeHostSourceWitness {
    /// 🔒️ Checks the exact still-live positive lease and actual host effect on every use.
    pub fn matches(&self, lease: &NativeRangeLease, effect: &semio_framework_value::RetainedAllocationEffect<'_>) -> bool {
        let positive = lease.actor_returned() && lease.fence.ready_for(lease.packet().instance());
        host_binding_matches(self.ticket, lease.ticket, lease.host_source, self.source, effect.work_source_turn(), positive)
    }
}

impl semio_framework_value::retirement::RetireOwned for NativeRangeHostSourceWitness {
    type RetirementCursor = semio_framework_value::retirement::Leaf<Self>;
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::leaf(self) }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(semio_framework_value::retirement::leaf_birth_bytes::<Self>()) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { std::mem::size_of::<Self>() }
}

/// 🪪️ Opaque identity of one non-reused native range lease.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct NativeRangeLeaseIdentity(RangeTicket);

/// 🧷️ One packet and the exact still-held Shell checkout fence, retained together.
pub struct NativeRangeLease {
    ticket: RangeTicket,
    packet: Option<NativeRangePacket>,
    fence: BackgroundQueryFence,
    host_source: Option<semio_framework_value::retained_clone::OriginalSourceTurnIdentity>,
}
impl NativeRangeLease {
    /// 🪪️ Identifies this exact live lease without exposing its ticket.
    pub fn identity(&self) -> NativeRangeLeaseIdentity { NativeRangeLeaseIdentity(self.ticket) }
    /// 📦️ Borrows the checked packet without releasing its source owner.
    pub fn packet(&self) -> &NativeRangePacket { self.packet.as_ref().expect("live range lease") }
    /// 🛑️ A parked source cannot issue another actor query before its paid return is proven.
    pub fn actor_returned(&self) -> bool {
        self.packet().witness().is_live() && slots().lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_positive_leased(self.ticket)
    }
    /// 🚧️ Becomes ready only after the checkout that prepared this lease is returned.
    pub fn fence(&self) -> &BackgroundQueryFence { &self.fence }

    /// 📏️ Quotes the fixed one-time host binding and its resident witness slot.
    pub fn host_source_binding_quote() -> (semio_framework_value::RetirementDemand, u64) {
        let bytes = std::mem::size_of::<Option<NativeRangeHostSourceWitness>>()
            + std::mem::size_of::<Option<semio_framework_value::retained_clone::OriginalSourceTurnIdentity>>();
        let demand = semio_framework_value::RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        (demand, demand.step_work())
    }

    /// 🪢️ Binds one actual host Source to this exact positive lease without claiming guest Source equivalence.
    pub fn bind_host_source(
        &mut self,
        slot: &mut Option<NativeRangeHostSourceWitness>,
        effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
    ) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError};
        if slot.is_some() || self.host_source.is_some() { return Err(ValueError::invariant("native range host binding already occupied")); }
        let source = effect.work_source_turn().ok_or_else(|| ValueError::invariant("native range host binding has no original Source"))?;
        if !self.actor_returned() || !self.fence.ready_for(self.packet().instance()) {
            return Err(ValueError::invariant("native range positive lease is not ready"));
        }
        let (demand, work) = Self::host_source_binding_quote();
        if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(RetainedCloneProgress::default()); }
        self.host_source = Some(source);
        *slot = Some(NativeRangeHostSourceWitness { ticket: self.ticket, source });
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}
impl Drop for NativeRangeLease {
    fn drop(&mut self) {
        if let Some(packet) = self.packet.take() {
            assert!(slots().lock().unwrap_or_else(std::sync::PoisonError::into_inner).return_abandoned(self.ticket, packet), "native range lease lost its fixed slot");
        }
    }
}

/// 📥️ Prepares a queued original packet while holding its exact background checkout.
pub fn prepare_native_range(instance: u32, checkout: &BackgroundCheckout) -> Option<NativeRangeLease> {
    if !slots().lock().unwrap_or_else(std::sync::PoisonError::into_inner).has_ready(instance) { return None; }
    let fence = checkout.query_fence(instance)?;
    let (ticket, packet) = slots().lock().unwrap_or_else(std::sync::PoisonError::into_inner).take_ready(instance)?;
    if !packet.witness().is_live() {
        assert!(slots().lock().unwrap_or_else(std::sync::PoisonError::into_inner).return_abandoned(ticket, packet));
        return None;
    }
    Some(NativeRangeLease { ticket, packet: Some(packet), fence, host_source: None })
}

impl KernelPoolState {
    /// 📦️ Holds a staged offer in one fixed duplicate-protected slot.
    pub(super) fn queue_native_range(&self, instance: u32, offer: OriginalRangeOffer) -> Result<(), OriginalRangeOffer> {
        let packet = self.stage_native_range(instance, offer)?;
        let (source_operation, source_generation, source_epoch, sequence) = packet.offer.source_identity();
        let key = RangeKey { instance, activation: packet.witness().activation_epoch(), actor: packet.offer.actor(), operation: packet.operation(), generation: packet.generation(), request: packet.request_id(), source_operation, source_generation, source_epoch, sequence };
        let mut held = slots().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        held.reclaim_dead_watermarks(operation_custody::activation_live);
        match held.insert(key, packet) { Ok(_) => Ok(()), Err(packet) => Err(packet.into_offer()) }
    }
}

#[cfg(any(test, feature = "testkit"))]
impl KernelPoolState {
    /// 📏️ Quotes fixed pool staging, owner moves, source validation and bounded slot scans.
    pub fn test_native_range_stage_quote() -> (semio_framework_value::RetirementDemand, u64) {
        let bytes = 2 * std::mem::size_of::<Option<OriginalRangeOffer>>()
            + std::mem::size_of::<Option<RangeSlot<NativeRangePacket>>>()
            + std::mem::size_of::<Option<RangeWatermark>>();
        let demand = semio_framework_value::RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        let work = demand.step_work().saturating_add(156 + (NATIVE_RANGE_SLOTS as u64) * 8);
        (demand, work)
    }

    /// 🧪️ Stages the exact prepared range while the runtime retains its original raw owner.
    pub fn stage_test_native_range(
        &self, instance: u32, received: &semio_renderer_wgpu_kernel_protocol::parallel_runtime::RetainedNativeRangeReceive,
        offer: &mut Option<OriginalRangeOffer>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
    ) -> Result<(bool, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, ValueError};
        if offer.is_none() { return Err(ValueError::invariant("native range prepared offer is absent")); }
        let (demand, work) = Self::test_native_range_stage_quote();
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? || !effect.performed(work)? { return Ok((false, Default::default())); }
        if !received.matches_prepared_offer(offer.as_ref().expect("checked resident offer"), effect) {
            return Err(ValueError::invariant("native range prepared offer or Source changed"));
        }
        let owner = offer.take().expect("checked resident offer");
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        match self.queue_native_range(instance, owner) {
            Ok(()) => Ok((true, progress)),
            Err(owner) => { *offer = Some(owner); Ok((false, progress)) }
        }
    }
}

impl KernelPoolState {
    /// 🧾 Projects one settled runtime acknowledgement into its exact live staged range.
    pub(super) fn project_settled_native_range(&self, acknowledgement: &semio_renderer_wgpu_kernel_protocol::parallel_runtime::SettledNativeRangeAcknowledgement) -> bool {
        let mut held = slots().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(key) = self.settled_native_range_key(&held, acknowledgement, RangeSlotPhase::Pending) else { return false; };
        held.project_positive(key)
    }

    fn settled_native_range_key(
        &self, held: &RangeSlots<NativeRangePacket, NATIVE_RANGE_SLOTS>,
        acknowledgement: &semio_renderer_wgpu_kernel_protocol::parallel_runtime::SettledNativeRangeAcknowledgement,
        phase: RangeSlotPhase,
    ) -> Option<RangeKey> {
        self.native_range_ack_key(held, acknowledgement.checkout()?, acknowledgement.request_identity()?, phase)
    }

    fn native_range_ack_key(
        &self, held: &RangeSlots<NativeRangePacket, NATIVE_RANGE_SLOTS>,
        (actor, issued, sequence): (ActorId, semio_framework_actor::RetainedTurnInput, u64),
        (request, operation, generation, revision): (u64, u64, u64, [u8; 32]),
        phase: RangeSlotPhase,
    ) -> Option<RangeKey> {
        let mut candidates = held.slots.iter().flatten().filter(|slot| {
            let key = slot.key;
            let Some(packet) = slot.value.as_ref() else { return false; };
            slot.phase == phase && key.actor == actor.0
                && key.source_operation == issued.operation && key.source_generation == issued.generation
                && key.source_epoch == issued.epoch && key.sequence == sequence
                && key.request == request && key.operation == operation && key.generation == generation
                && packet.revision() == revision && packet.witness().is_live()
                && packet.witness().activation_epoch() == key.activation
                && self.instances.get(&key.instance).copied() == Some(actor)
        });
        let key = candidates.next()?.key;
        candidates.next().is_none().then_some(key)
    }
}

#[cfg(feature = "testkit")]
impl KernelPoolState {
    /// 🧪️ Applies, projects, and returns one exact testkit range by one funded action per call.
    pub fn finish_test_native_range_step(
        &self,
        received: &mut semio_renderer_wgpu_kernel_protocol::parallel_runtime::RetainedNativeRangeReceive,
        settled: &mut Option<semio_renderer_wgpu_kernel_protocol::parallel_runtime::SettledNativeRangeAcknowledgement>,
        returned_wire: &mut Option<Vec<u8>>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::receive_original_retained_work;
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
        use semio_framework_value::retained_clone::retained_clone_grant_admits;

        if returned_wire.is_some() {
            return Err(ValueError::invariant("native test wire return slot is occupied").into());
        }
        let Some(ack) = settled.as_ref() else {
            let prepared = received.acknowledgement().ok_or_else(|| ValueError::invariant("native test range has no prepared acknowledgement"))?;
            let pending = {
                let held = slots().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                self.native_range_ack_key(&held, prepared.checkout(), prepared.request_identity(), RangeSlotPhase::Pending).is_some()
            };
            if !pending { return Err(ValueError::invariant("native test range has no exact staged slot").into()); }
            self.runtime.apply_test_paid_native_range_acknowledgement(received, settled, cx)?;
            return Ok(false);
        };
        let projected = {
            let held = slots().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            self.settled_native_range_key(&held, ack, RangeSlotPhase::PositiveAwaitingReturn).is_some()
        };
        if projected && received.holds_test_fixed_wire() {
            return received.finish_test_fixed_retirement_step(ack, cx);
        }
        let (demand, work) = if projected {
            semio_renderer_wgpu_kernel_protocol::parallel_runtime::RetainedNativeRangeReceive::test_acknowledged_wire_quote()
        } else {
            let bytes = std::mem::size_of::<RangeSlotPhase>();
            let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
            (demand, bytes as u64 + (NATIVE_RANGE_SLOTS * (std::mem::size_of::<RangeKey>() + 32)) as u64)
        };
        let grant = cx.retained_grant();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < work || !retained_clone_grant_admits(grant, demand) {
            return Ok(false);
        }
        let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
            if !ack.matches_source(effect) { return Err(ValueError::invariant("native test acknowledgement Source changed")); }
            let progress = if projected {
                received.take_test_acknowledged_wire_into(ack, returned_wire, effect)?
            } else {
                if !effect.funds(demand, work)? || !effect.performed(work)? {
                    return Ok(RetainedCloneStep::Progress(Default::default()));
                }
                if !self.project_settled_native_range(ack) {
                    return Err(ValueError::invariant("native test range projection no longer matches"));
                }
                RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
            };
            Ok(RetainedCloneStep::Progress(progress))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed })?;
        Ok(returned_wire.is_some())
    }
}

impl KernelPoolState {
    /// ✅️ Records only a scheduler-validated return of the exact original actor Source.
    pub(super) fn observe_native_range_turn_return(&self, actor: ActorId, issued: semio_framework_actor::RetainedTurnInput, receipt: semio_framework_actor::RetainedTurnReceipt) {
        if receipt.validate_for(issued).is_err() { return; }
        let mut held = slots().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut identity = None;
        for slot in held.slots.iter().flatten().filter(|slot| matches!(slot.phase, RangeSlotPhase::AwaitingReturn | RangeSlotPhase::PositiveAwaitingReturn) && slot.key.actor == actor.0 && slot.key.source_operation == issued.operation && slot.key.source_generation == issued.generation && slot.key.source_epoch == issued.epoch) {
            let candidate = (slot.key.instance, slot.key.activation);
            if identity.is_some_and(|existing| existing != candidate) { return; }
            identity = Some(candidate);
        }
        if let Some((instance, activation)) = identity {
            held.observe_return(ReturnedSource { instance, activation, actor: actor.0, source_operation: issued.operation, source_generation: issued.generation, epoch: issued.epoch });
        }
    }
}

impl KernelPoolState {
    /// ♻️ Pays one returned packet's fixed slot release from a host-owned retirement turn.
    pub(super) fn retire_one_returned_range(&self, grant: semio_framework_value::RetainedCloneGrant, fuel: u64, deadline_us: u64, now_us: fn() -> Option<u64>) -> Result<semio_framework_value::RetainedWorkOutcome<Option<semio_framework_value::RetainedCloneProgress>>, semio_framework_value::ValueError> {
        let mut held = slots().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut turn = semio_framework_job::OriginalRetirementPump::new().turn(fuel, deadline_us, now_us, grant)?;
        let Some((result, work)) = turn.with_effect(|effect| {
            let demand = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<RangeSlot<NativeRangePacket>>>(), depth: 1, ..Default::default() };
            let scan_work = (NATIVE_RANGE_SLOTS as u64).saturating_mul(2);
            let total_work = demand.step_work().checked_add(scan_work).ok_or_else(|| semio_framework_value::ValueError::invariant("native range retirement work overflow"))?;
            if effect.grant().maximum_items == 0 || !effect.funds(demand, total_work)? || !effect.performed(scan_work)? { return Ok(None); }
            for index in 0..NATIVE_RANGE_SLOTS {
                let Some(key) = held.slots[index].as_ref().filter(|slot| slot.phase == RangeSlotPhase::Returned).map(|slot| slot.key) else { continue };
                if let Some(result) = operation_custody::with_window_alias_anchor(key.instance, key.activation, key.operation, key.generation, || held.retire_returned_index_granted(index, effect)) { return result; }
            }
            Ok(None)
        })? else { return Ok(semio_framework_value::RetainedWorkOutcome { result: Ok(None), work: 0 }) };
        Ok(semio_framework_value::RetainedWorkOutcome { result, work })
    }
}

struct NativeRangeRefusal { ticket: RangeTicket, packet: Option<NativeRangePacket> }
impl NativeRangeRefusal {
    fn acknowledge(mut self) {
        let packet = self.packet.take().expect("retained range refusal");
        assert!(slots().lock().unwrap_or_else(std::sync::PoisonError::into_inner).mark_awaiting_return(self.ticket, packet));
    }
}
impl Drop for NativeRangeRefusal {
    fn drop(&mut self) {
        if let Some(packet) = self.packet.take() {
            assert!(slots().lock().unwrap_or_else(std::sync::PoisonError::into_inner).return_abandoned(self.ticket, packet));
        }
    }
}

impl KernelPoolState {
    /// ↩️ Returns one abandoned or revoked packet to its actor and retains it if the receipt cannot be sent.
    pub(super) async fn refuse_one_abandoned_range(&self) -> bool {
        let next = {
            let mut held = slots().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            for slot in held.slots.iter_mut().flatten() {
                if slot.phase == RangeSlotPhase::Pending && slot.value.as_ref().is_some_and(|packet| !packet.witness().is_live()) { slot.phase = RangeSlotPhase::Abandoned; }
            }
            held.take_next_abandoned()
        };
        let Some((ticket, packet)) = next else { return false };
        let refusal = NativeRangeRefusal { ticket, packet: Some(packet) };
        if self.runtime.refuse_range_offer(&refusal.packet.as_ref().expect("retained refusal").offer).await.is_err() { return false; }
        refusal.acknowledge();
        true
    }
}

#[cfg(test)]
#[path = "native-range-slots-tests.rs"]
mod tests;
