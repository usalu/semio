//! 🎟️ Exact, caller-funded command page birth.
use super::*;

impl FixedCommandPage {
    /// 📏️ Quotes fixed page backing, initialization, input copy and destination slot.
    pub fn copied_source_demand(length: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
        if length > COMMAND_PAGE_MAXIMUM_BYTES { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "command page exceeds its fixed extent")); }
        Ok(RetirementDemand { copy_bytes: COMMAND_PAGE_MAXIMUM_BYTES + length + size_of::<Option<Self>>(), capacity_bytes: COMMAND_PAGE_MAXIMUM_BYTES, depth: 1, ..Default::default() })
    }

    /// ⏱️ Quotes the initialization and input-copy work of a fixed page birth.
    pub fn copied_source_work(length: usize) -> Result<u64, semio_framework_value::ValueError> {
        Self::copied_source_demand(length)?;
        Ok(1 + COMMAND_PAGE_MAXIMUM_BYTES as u64 + length as u64)
    }

    /// 🌱️ Births one exact fixed-layout page under the caller’s original allocation effect.
    pub fn admit_copied_source_step(output: &mut Option<Self>, input: &[u8], effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome {
        let boundary = effect.performed_boundary();
        let result = Self::admit_copied_source(output, input, effect);
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("command page birth retains its Work receipt") }
    }

    fn admit_copied_source(output: &mut Option<Self>, input: &[u8], effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
        if output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "command page source requires an empty destination")); }
        let demand = Self::copied_source_demand(input.len())?;
        let work = Self::copied_source_work(input.len())?;
        if !effect.funds(demand, work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "command page birth work refused")); }
        let layout = std::alloc::Layout::new::<[u8; COMMAND_PAGE_MAXIMUM_BYTES]>();
        *effect.actual() = Some(0);
        let raw = unsafe { std::alloc::alloc_zeroed(layout) };
        let Some(pointer) = std::ptr::NonNull::new(raw.cast::<[u8; COMMAND_PAGE_MAXIMUM_BYTES]>()) else {
            return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "command page allocation refused"));
        };
        *effect.actual() = Some(layout.size());
        let mut bytes = unsafe { Box::from_raw(pointer.as_ptr()) };
        bytes[..input.len()].copy_from_slice(input);
        *output = Some(Self { bytes, len: input.len() as u16 });
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: layout.size(), ..Default::default() }))
    }

}
