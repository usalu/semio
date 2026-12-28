//! 🎟️ One original command transfers directly into a fixed-layout batch.
use super::*;

impl CommandBatch {
    /// 📏️ Quotes the exact one-command slot, source handoff and completed batch home.
    pub fn single_source_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: size_of::<Option<PagedCommand>>() + size_of::<CommandBatchEntry>() + size_of::<Option<Self>>(), capacity_bytes: size_of::<CommandBatchEntry>(), depth: 1, ..Default::default() }
    }

    /// 📥️ Transfers one original command into a batch without copying its page backing.
    pub fn admit_single_source_step(generation: u64, instance: u32, seq: u64, input: &mut Option<PagedCommand>, output: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome {
        let boundary = effect.performed_boundary();
        let result = Self::admit_single_source(generation, instance, seq, input, output, effect);
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("single command batch retains its Work receipt") }
    }

    fn admit_single_source(generation: u64, instance: u32, seq: u64, input: &mut Option<PagedCommand>, output: &mut Option<Self>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
        if output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "single command batch requires an empty destination")); }
        let command = input.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "single command batch source is absent"))?;
        let page_count = u32::try_from(command.pages.len()).map_err(|_| ValueError::literal(ValueRefusalKind::OwnershipLimit, "single command page count is not representable"))?;
        if page_count == 0 || command.pages.len() > command_maximum_pages(command.kind) || command.byte_len > command_maximum_bytes(command.kind) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "single command exceeds its batch authority"));
        }
        let demand = Self::single_source_demand();
        if !effect.funds(demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "single command batch work refused")); }
        let layout = std::alloc::Layout::new::<CommandBatchEntry>();
        *effect.actual() = Some(0);
        let raw = unsafe { std::alloc::alloc(layout) }.cast::<CommandBatchEntry>();
        let Some(pointer) = std::ptr::NonNull::new(raw) else { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "single command batch allocation refused")); };
        *effect.actual() = Some(layout.size());
        let command = input.take().expect("checked command remains present");
        let entry = CommandBatchEntry { instance, seq, kind: command.kind, metadata: command.metadata, item_count: command.item_count, page_count, remaining_pages: page_count };
        unsafe { pointer.as_ptr().write(entry); }
        let slots = unsafe { Vec::from_raw_parts(pointer.as_ptr(), 1, 1) };
        *output = Some(Self { generation, commands: slots.into(), pages: command.pages, bytes: command.byte_len });
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: layout.size(), ..Default::default() }))
    }
}
