//! 🧩️ Incremental fixed-page initialization against a live issued source.
use super::*;
use std::mem::{ManuallyDrop, MaybeUninit};

/// 🧱️ The page allocation stores issued source coordinates and borrows the live original on each turn.
pub struct PartialFixedCommandPage {
    source_identity: (u64, usize, usize, usize),
    source_len: usize,
    bytes: ManuallyDrop<Option<Box<[MaybeUninit<u8>; COMMAND_PAGE_MAXIMUM_BYTES]>>>,
    initialized: usize,
}

impl PartialFixedCommandPage {
    /// 📏️ Quotes the exact original fixed allocation and partial owner home.
    pub fn birth_demand(length: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
        if length > COMMAND_PAGE_MAXIMUM_BYTES { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "command page exceeds its fixed extent")); }
        Ok(RetirementDemand { copy_bytes: size_of::<Option<Self>>(), capacity_bytes: COMMAND_PAGE_MAXIMUM_BYTES, depth: 1, ..Default::default() })
    }

    /// 🌱️ Allocates the exact page without initializing or copying its payload.
    pub fn birth_step(source: semio_framework_value::RetainedCloneRef<'_, [u8]>, output: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome {
        let boundary = effect.performed_boundary();
        let result = Self::birth(source, output, effect);
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("partial page birth retains its Work receipt") }
    }

    fn birth(source: semio_framework_value::RetainedCloneRef<'_, [u8]>, output: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
        if output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "partial page requires an empty destination")); }
        let demand = Self::birth_demand(source.get().len())?;
        if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "partial page allocation work refused")); }
        let layout = std::alloc::Layout::new::<[MaybeUninit<u8>; COMMAND_PAGE_MAXIMUM_BYTES]>();
        *effect.actual() = Some(0);
        let raw = unsafe { std::alloc::alloc(layout) }.cast::<[MaybeUninit<u8>; COMMAND_PAGE_MAXIMUM_BYTES]>();
        let Some(pointer) = std::ptr::NonNull::new(raw) else { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "partial page allocation refused")); };
        *effect.actual() = Some(layout.size());
        let bytes = unsafe { Box::from_raw(pointer.as_ptr()) };
        *output = Some(Self { source_identity: source.reference_identity(), source_len: source.get().len(), bytes: ManuallyDrop::new(Some(bytes)), initialized: 0 });
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: layout.size(), ..Default::default() }))
    }

    /// 📍️ Reports the initialized physical prefix without exposing uninitialized bytes.
    pub fn initialized(&self) -> usize { self.initialized }

    /// 🪪️ Observes the same retained allocation without reading uninitialized storage.
    pub fn backing_identity(&self) -> Option<*const u8> { self.bytes.as_ref().map(|bytes| bytes.as_ptr().cast::<u8>()) }

    /// ✍️ Initializes at most the funded prefix, including zero padding after the source.
    pub fn fill_step(&mut self, source: semio_framework_value::RetainedCloneRef<'_, [u8]>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome {
        let boundary = effect.performed_boundary();
        let result = self.fill(source, effect);
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("partial page fill retains its Work receipt") }
    }

    fn fill(&mut self, source: semio_framework_value::RetainedCloneRef<'_, [u8]>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
        if self.bytes.is_none() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "partial page is closed")); }
        if effect.grant().maximum_items == 0 || effect.grant().maximum_depth == 0 || effect.remaining_work_units()? < 5 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(5)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "partial page source check work refused")); }
        if source.reference_identity() != self.source_identity || source.get().len() != self.source_len { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "partial page original source changed")); }
        let source = source.get();
        if self.initialized == COMMAND_PAGE_MAXIMUM_BYTES { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let metadata = size_of::<usize>();
        let count = (COMMAND_PAGE_MAXIMUM_BYTES - self.initialized)
            .min(255)
            .min(grant.maximum_copy_bytes.saturating_sub(metadata))
            .min(usize::try_from(effect.remaining_work_units()?.saturating_sub(1)).unwrap_or(usize::MAX));
        if count == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1 + count as u64)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "partial page fill work refused")); }
        let start = self.initialized;
        let end = start + count;
        let copied_end = end.min(source.len());
        let bytes = self.bytes.as_mut().expect("checked page allocation remains retained");
        if start < copied_end {
            for (slot, value) in bytes[start..copied_end].iter_mut().zip(&source[start..copied_end]) { slot.write(*value); }
        }
        let zero_start = start.max(source.len());
        if zero_start < end { for slot in &mut bytes[zero_start..end] { slot.write(0); } }
        self.initialized = end;
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: metadata + count, ..Default::default() };
        Ok(if end == COMMAND_PAGE_MAXIMUM_BYTES { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
    }

    /// 📏️ Quotes the page-owner handoff once every physical byte is initialized.
    pub fn finish_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<Option<FixedCommandPage>>() + size_of::<FixedCommandPage>(), depth: 1, ..Default::default() }
    }

    /// 🧾️ Transfers the original initialized allocation into its fixed page owner.
    pub fn finish_step(source: semio_framework_value::RetainedCloneRef<'_, [u8]>, input: &mut Option<Self>, output: &mut Option<FixedCommandPage>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome {
        let boundary = effect.performed_boundary();
        let result = Self::finish(source, input, output, effect);
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("partial page finish retains its Work receipt") }
    }

    fn finish(source: semio_framework_value::RetainedCloneRef<'_, [u8]>, input: &mut Option<Self>, output: &mut Option<FixedCommandPage>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
        let partial = input.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "partial page source is absent"))?;
        if effect.grant().maximum_items == 0 || effect.grant().maximum_depth == 0 || effect.remaining_work_units()? < 6 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(5)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "partial page source check work refused")); }
        if source.reference_identity() != partial.source_identity || source.get().len() != partial.source_len { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "partial page original source changed")); }
        if output.is_some() || partial.bytes.is_none() || partial.initialized != COMMAND_PAGE_MAXIMUM_BYTES { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "partial page is not ready for handoff")); }
        let demand = Self::finish_demand();
        if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "partial page handoff work refused")); }
        let mut partial = input.take().expect("checked partial page remains present");
        let length = partial.source_len;
        let bytes = partial.bytes.take().expect("checked original allocation remains present");
        let bytes = unsafe { Box::from_raw(Box::into_raw(bytes).cast::<[u8; COMMAND_PAGE_MAXIMUM_BYTES]>()) };
        *output = Some(FixedCommandPage { bytes, len: length as u16 });
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 📏️ Quotes cancellation of the original partially initialized page.
    pub fn close_demand(&self) -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: if self.bytes.is_some() { size_of::<Option<Box<[MaybeUninit<u8>; COMMAND_PAGE_MAXIMUM_BYTES]>>>() } else { 0 }, release_bytes: if self.bytes.is_some() { COMMAND_PAGE_MAXIMUM_BYTES } else { 0 }, depth: 1, ..Default::default() }
    }

    /// 🧹️ Retires the exact page backing at any initialized prefix.
    pub fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome {
        let boundary = effect.performed_boundary();
        let result = self.close(effect);
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("partial page close retains its Work receipt") }
    }

    fn close(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
        if self.bytes.is_none() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = self.close_demand();
        if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "partial page close work refused")); }
        drop(self.bytes.take());
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
    }
}

impl Drop for PartialFixedCommandPage {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.bytes.is_none(), "partial command page requires funded finish or close"); }
}
