/// 🚦 Reports one nonblocking movement of an original funded source buffer.
pub enum BinarySourceMailboxStep {
    Busy,
    Empty,
    Full,
    Cancelled,
    Pending,
    Fault,
    Moved(RetainedCloneProgress),
}

/// 📬 Keeps one original source storage owner until the receiver or cancellation drains it.
pub struct BinarySourceStorageMailbox {
    slot: semio_framework_value::retirement::controlled::RetainedOwnerGate<Option<BinarySourceStorage>>,
    cancelled: std::sync::atomic::AtomicBool,
}

impl BinarySourceStorageMailbox {
    pub const fn new() -> Self { Self { slot: semio_framework_value::retirement::controlled::RetainedOwnerGate::new(None), cancelled: std::sync::atomic::AtomicBool::new(false) } }
    pub fn cancel(&self) { self.cancelled.store(true, std::sync::atomic::Ordering::Release); }
    pub fn terminal_is_empty(&mut self) -> bool { self.slot.get_mut().is_none() }
    pub fn try_terminal_is_empty(&self) -> Option<bool> { self.slot.try_lock().ok().map(|slot| slot.is_none()) }
    pub fn next_move_demand() -> semio_framework_value::RetirementDemand { semio_framework_value::RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<BinarySourceStorage>>(), depth: 1, ..Default::default() } }

    pub fn try_publish(&self, source: &mut Option<BinarySourceStorage>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> BinarySourceMailboxStep {
        let Ok(mut slot) = self.slot.try_lock() else { return BinarySourceMailboxStep::Busy };
        if self.cancelled.load(std::sync::atomic::Ordering::Acquire) { return BinarySourceMailboxStep::Cancelled }
        if slot.is_some() { return BinarySourceMailboxStep::Full }
        let Some(original) = source.as_ref() else { return BinarySourceMailboxStep::Empty };
        if original.funded_bytes == 0 || original.funded_bytes != original.buffer.capacity() { return BinarySourceMailboxStep::Fault }
        if effect.work_source_turn() != Some(original.request.dispatch.0) { return BinarySourceMailboxStep::Fault }
        let demand = Self::next_move_demand();
        if effect.grant().maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units().unwrap_or(0) == 0 { return BinarySourceMailboxStep::Pending }
        if !matches!(effect.performed(1), Ok(true)) { return BinarySourceMailboxStep::Fault }
        *slot = source.take();
        BinarySourceMailboxStep::Moved(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    pub fn try_take(&self, destination: &mut Option<BinarySourceStorage>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> BinarySourceMailboxStep {
        let Ok(mut slot) = self.slot.try_lock() else { return BinarySourceMailboxStep::Busy };
        if destination.is_some() { return BinarySourceMailboxStep::Full }
        let Some(original) = slot.as_ref() else { return BinarySourceMailboxStep::Empty };
        if effect.work_source_turn() != Some(original.request.dispatch.0) { return BinarySourceMailboxStep::Fault }
        let demand = Self::next_move_demand();
        if effect.grant().maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units().unwrap_or(0) == 0 { return BinarySourceMailboxStep::Pending }
        if !matches!(effect.performed(1), Ok(true)) { return BinarySourceMailboxStep::Fault }
        *destination = slot.take();
        BinarySourceMailboxStep::Moved(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    #[cfg(test)]
    pub fn test_lock(&self) -> impl Drop + '_ { self.slot.try_lock().expect("test mailbox idle") }
}

impl Drop for BinarySourceStorageMailbox {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.slot.get_mut().is_none(), "binary source mailbox dropped before draining"); }
}
