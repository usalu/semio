//! 🧺️ Owns fixed native range slots and their exact Source return and retirement state.

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RangeKey { pub instance: u32, pub activation: u64, pub actor: u64, pub operation: u64, pub generation: u64, pub request: u64, pub source_operation: u64, pub source_generation: u64, pub source_epoch: u64, pub sequence: u64 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RangeTicket { slot: usize, generation: u64 }

#[cfg(any(test, feature = "testkit"))]
impl RangeTicket {
    /// 🧫️ Constructs a test ticket with a chosen slot and generation.
    pub fn fixture(slot: usize, generation: u64) -> Self { Self { slot, generation } }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RangeSlotPhase { Pending, Leased, Abandoned, AwaitingReturn, Returned, PositiveAwaitingReturn, PositiveReady, PositiveLeased }
struct RangeSlot<T> { key: RangeKey, ticket: RangeTicket, phase: RangeSlotPhase, value: Option<T> }
#[derive(Clone, Copy)]
pub struct ReturnedSource { pub instance: u32, pub activation: u64, pub actor: u64, pub source_operation: u64, pub source_generation: u64, pub epoch: u64 }
#[derive(Clone, Copy)]
struct RangeWatermark { instance: u32, activation: u64, actor: u64, source_operation: u64, source_generation: u64, epoch: u64 }
pub struct RangeSlots<T, const N: usize> { slots: [Option<RangeSlot<T>>; N], watermarks: [Option<RangeWatermark>; N], next: u64 }

impl<T, const N: usize> RangeSlots<T, N> {
    pub fn new() -> Self { Self { slots: std::array::from_fn(|_| None), watermarks: std::array::from_fn(|_| None), next: 0 } }
    pub fn insert(&mut self, key: RangeKey, value: T) -> Result<RangeTicket, T> {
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
    pub fn project_positive(&mut self, exact: RangeKey) -> bool {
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
    pub fn has_ready(&self, instance: u32) -> bool {
        self.slots.iter().flatten().any(|slot| slot.key.instance == instance && slot.phase == RangeSlotPhase::PositiveReady)
    }
    pub fn take_ready(&mut self, instance: u32) -> Option<(RangeTicket, T)> {
        let slot = self.slots.iter_mut().flatten().find(|slot| slot.key.instance == instance && slot.phase == RangeSlotPhase::PositiveReady)?;
        let value = slot.value.take()?;
        slot.phase = RangeSlotPhase::PositiveLeased;
        Some((slot.ticket, value))
    }
    pub fn is_positive_leased(&self, ticket: RangeTicket) -> bool {
        self.slots.get(ticket.slot).and_then(Option::as_ref).is_some_and(|slot| slot.ticket == ticket && slot.phase == RangeSlotPhase::PositiveLeased && slot.value.is_none())
    }
    pub fn take_next_abandoned(&mut self) -> Option<(RangeTicket, T)> {
        let slot = self.slots.iter_mut().flatten().find(|slot| slot.phase == RangeSlotPhase::Abandoned)?;
        let value = slot.value.take()?;
        slot.phase = RangeSlotPhase::Leased;
        Some((slot.ticket, value))
    }
    pub fn mark_awaiting_return(&mut self, ticket: RangeTicket, value: T) -> bool {
        let Some(slot) = self.slots.get_mut(ticket.slot).and_then(Option::as_mut) else { return false };
        if slot.ticket != ticket || slot.phase != RangeSlotPhase::Leased || slot.value.is_some() { return false; }
        slot.value = Some(value);
        slot.phase = RangeSlotPhase::AwaitingReturn;
        true
    }
    pub fn observe_return(&mut self, returned: ReturnedSource) -> bool {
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
    pub fn retire_returned_index_granted(&mut self, index: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
        if !self.slots.get(index).and_then(Option::as_ref).is_some_and(|slot| slot.phase == RangeSlotPhase::Returned) { return Ok(None); }
        let demand = self.retirement_demand();
        let work = demand.step_work();
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(None); }
        self.slots[index] = None;
        Ok(Some(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    pub fn reclaim_dead_watermarks(&mut self, live: impl Fn(u32, u64) -> bool) {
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
    pub fn return_abandoned(&mut self, ticket: RangeTicket, value: T) -> bool {
        let Some(slot) = self.slots.get_mut(ticket.slot).and_then(Option::as_mut) else { return false };
        if slot.ticket != ticket || slot.value.is_some() { return false; }
        let next = match slot.phase { RangeSlotPhase::Leased => RangeSlotPhase::Abandoned, RangeSlotPhase::PositiveLeased => RangeSlotPhase::Returned, _ => return false };
        slot.value = Some(value);
        slot.phase = next;
        true
    }
}

impl<T, const N: usize> Default for RangeSlots<T, N> {
    fn default() -> Self { Self::new() }
}

impl<T, const N: usize> RangeSlots<T, N> {
    /// \u{1f4e6}\uFE0F Borrows occupied slots at the requested phase in fixed slot order.
    pub fn values_in(&self, phase: RangeSlotPhase) -> impl Iterator<Item = (RangeKey, &T)> {
        self.slots.iter().flatten().filter_map(move |slot| {
            (slot.phase == phase).then_some((slot.key, slot.value.as_ref()?))
        })
    }

    /// \u21AA\uFE0F Identifies packets waiting for exact Source return in fixed slot order.
    pub fn returning_keys(&self) -> impl Iterator<Item = RangeKey> + '_ {
        self.slots.iter().flatten().filter_map(|slot| {
            matches!(slot.phase, RangeSlotPhase::AwaitingReturn | RangeSlotPhase::PositiveAwaitingReturn).then_some(slot.key)
        })
    }

    /// \u{1f9fe}\uFE0F Identifies the exact packet awaiting paid retirement at a slot.
    pub fn returned_key(&self, index: usize) -> Option<RangeKey> {
        self.slots.get(index)?.as_ref().filter(|slot| slot.phase == RangeSlotPhase::Returned).map(|slot| slot.key)
    }

    /// \u{1f4cf}\uFE0F Quotes the fixed storage of a single retirement slot.
    pub fn retirement_demand(&self) -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand {
            copy_bytes: std::mem::size_of::<Option<RangeSlot<T>>>(),
            depth: 1,
            ..Default::default()
        }
    }

    /// \u{1f6ab}\uFE0F Marks revoked pending packets for eventual return to the original source.
    pub fn abandon_revoked(&mut self, revoked: impl Fn(&T) -> bool) {
        for slot in self.slots.iter_mut().flatten() {
            if slot.phase == RangeSlotPhase::Pending && slot.value.as_ref().is_some_and(&revoked) {
                slot.phase = RangeSlotPhase::Abandoned;
            }
        }
    }
}

#[cfg(test)]
#[path = "range-slots-tests.rs"]
mod tests;
