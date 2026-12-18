//! 📌️ Fixed original-owner pins for a mounted surface store.
use super::*;
use semio_framework_value::retirement::{RetireOwned, RetirementCursor, RetirementStep};
use semio_framework_value::retained_clone::{OriginalEffectReply, OriginalEffectReplyComplete};
use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect};

const PIN_CAPACITY: usize = 128;
#[derive(Clone, Copy, PartialEq, Eq)]
struct PinRecord { source: usize, identity: Identity, owner: usize, turn: semio_framework_job::OriginalSourceTurnIdentity, operation: u64, generation: u64, epoch: u64 }
struct PinRegistry { slots: [Option<PinRecord>; PIN_CAPACITY], epochs: [u64; PIN_CAPACITY] }
static PINS: std::sync::Mutex<PinRegistry> = std::sync::Mutex::new(PinRegistry { slots: [None; PIN_CAPACITY], epochs: [0; PIN_CAPACITY] });

/// 📌️ A paid scalar pin; the original mounted shell retains the store itself.
pub struct Fem3dSurfaceStorePin { slot: usize, record: PinRecord, returned: bool }

pub(super) fn surface_store_pinned(source: usize, identity: Identity) -> bool {
    match PINS.try_lock() { Ok(pins) => pins.slots.iter().flatten().any(|entry| entry.source == source && entry.identity == identity), Err(_) => true }
}

pub(super) fn admit_surface_pin(source: usize, identity: Identity, output: &mut Option<Fem3dSurfaceStorePin>, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    if source == 0 || output.is_some() { return Err(ValueError::invariant("surface store pin target invalid").into()); }
    let parent = cx.original_source_parent()?;
    parent.validate_borrowed_context(cx)?;
    let owner = parent.source_identity()?;
    let turn = cx.original_source_turn_identity().ok_or_else(|| ValueError::invariant("surface store pin Source turn missing"))?;
    let bytes = size_of::<Option<Fem3dSurfaceStorePin>>() + size_of::<Option<PinRecord>>() + size_of::<u64>();
    let grant = cx.retained_grant();
    if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
    let mut pins = match PINS.try_lock() { Ok(pins) => pins, Err(std::sync::TryLockError::WouldBlock) => return Ok(false), Err(_) => return Err(ValueError::invariant("surface store pin registry poisoned").into()) };
    let Some(slot) = pins.slots.iter().enumerate().find_map(|(slot, entry)| (entry.is_none() && pins.epochs[slot] != u64::MAX).then_some(slot)) else { return Err(ValueError::invariant("surface store pin capacity exhausted").into()) };
    let epoch = pins.epochs[slot] + 1;
    let record = PinRecord { source, identity, owner, turn, operation: cx.operation().0, generation: cx.generation().0, epoch };
    pins.epochs[slot] = epoch;
    pins.slots[slot] = Some(record);
    *output = Some(Fem3dSurfaceStorePin { slot, record, returned: false });
    drop(pins);
    cx.consume_fuel(1);
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
    Ok(true)
}

impl Fem3dSurfaceStorePin {
    fn return_with_grant(&mut self, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.returned { return Ok(Some(Default::default())); }
        let bytes = size_of::<Option<PinRecord>>() + size_of::<bool>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(None); }
        let mut pins = match PINS.try_lock() { Ok(pins) => pins, Err(std::sync::TryLockError::WouldBlock) => return Ok(None), Err(_) => return Err(ValueError::invariant("surface store pin registry poisoned")) };
        if pins.slots.get(self.slot).copied().flatten() != Some(self.record) { return Err(ValueError::invariant("surface store pin identity changed")); }
        pins.slots[self.slot] = None;
        self.returned = true;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }
    /// 📤️ Returns the pin only through the Source that originally admitted it.
    pub fn return_on_original(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let parent = cx.original_source_parent()?;
        parent.validate_borrowed_context(cx)?;
        if parent.source_identity()? != self.record.owner || cx.original_source_turn_identity().is_none_or(|turn| turn.issuer() != self.record.turn.issuer()) || cx.operation().0 != self.record.operation || cx.generation().0 != self.record.generation { return Err(ValueError::invariant("surface store pin Source changed").into()); }
        if self.returned { return Ok(true); }
        cx.with_original_retirement(|cx| {
            if cx.retirement_should_yield() { return Ok(false); }
            let Some(progress) = self.return_with_grant(cx.retained_grant())? else { return Ok(false) };
            if progress != RetainedCloneProgress::default() { cx.consume_fuel(1); cx.consume_retained(progress)?; }
            Ok(self.returned)
        })
    }
}
impl Drop for Fem3dSurfaceStorePin {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.returned, "surface store pin dropped before original return"); }
}
impl RetireOwned for Fem3dSurfaceStorePin {
    type RetirementCursor = Self;
    fn retirement_seed(self) -> Self { self }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<Self>()) }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { size_of::<Self>() }
}
impl RetirementCursor for Fem3dSurfaceStorePin {
    fn next_demand(&self, _body: usize) -> Result<RetirementDemand, ValueError> { Ok(if self.returned { Default::default() } else { RetirementDemand { copy_bytes: size_of::<Option<PinRecord>>() + size_of::<bool>(), depth: 1, ..Default::default() } }) }
    fn close_into<'r>(&mut self, _body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetirementStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetirementStep, OriginalRetirementFailure>, ValueError> {
        if self.returned { return Ok(reply.complete(Ok(RetirementStep::Complete(0)))); }
        if effect.work_source_turn().is_none_or(|turn| turn.issuer() != self.record.turn.issuer()) { return Err(ValueError::invariant("surface store pin original Source changed")); }
        let grant = effect.grant(); let demand = self.next_demand(0)?;
        if effect.maximum_work_units() == 0 || grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes { return Ok(reply.complete(Ok(RetirementStep::BudgetExhausted))); }
        let step = match effect.performed(1) {
            Ok(true) => match self.return_with_grant(grant) {
                Ok(Some(progress)) => RetirementStep::Progress(progress, 1),
                Ok(None) => RetirementStep::Pending(1),
                Err(error) => RetirementStep::Failure(error.into(), 1),
            },
            Ok(false) => RetirementStep::Failure(ValueError::invariant("surface pin return exceeded its work grant").into(), 1),
            Err(error) => RetirementStep::Failure(error.into(), 1),
        };
        Ok(reply.complete(Ok(step)))
    }
    fn recover_close_into<'r>(&mut self, _body: usize, _: &mut RetainedAllocationEffect<'_>, _: OriginalEffectReply<'r, RetirementStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetirementStep, OriginalRetirementFailure>, ValueError> { Err(ValueError::invariant("surface pin return has no unrecorded callback")) }
    fn terminal_is_empty(&self) -> bool { self.returned }
    fn terminal_release_bytes(&self) -> Option<usize> { self.returned.then_some(size_of::<Self>()) }
}
