//! 📌 Paid stable allocation for the original numeric array preview.

use super::{NumericPreview, OriginalTurnFailure, OriginalWorksheetRead, RetirementDemand, StepContext, ValueError, XlsxSnapshot, Arc, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, receive_original_retained_work, size_of};
use semio_framework_value::ValueRefusalKind;
use semio_plugin::retained_command::__job::OriginalSourceBinding;
use std::alloc::{alloc, dealloc, Layout};

/// 📌 Keeps the preview at one address while singleton and revision proofs refer to it.
pub struct StableNumericPreview {
    binding: OriginalSourceBinding,
    lease: (usize, u16, u64),
    snapshot: usize,
    preview: Option<Box<NumericPreview>>,
    settled: bool,
}

impl Drop for StableNumericPreview {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.preview.is_none(), "stable numeric preview needs paid handback"); }
}

impl StableNumericPreview {
    /// 📏 Quotes one fixed allocation and movement of the original preview.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<Option<NumericPreview>>() + size_of::<NumericPreview>() + size_of::<bool>(), capacity_bytes: size_of::<NumericPreview>(), depth: 1, ..Default::default() }
    }

    /// 📌 Moves the original preview into stable storage before issuing any pointer-bound witness.
    pub fn receive(read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, input: &mut Option<NumericPreview>, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let preview = input.as_ref().ok_or_else(|| ValueError::invariant("numeric preview absent"))?;
        preview.original_creation_preview(read, generation, revision, owner, cx)?;
        if output.is_some() { return Err(ValueError::invariant("stable preview slot occupied").into()); }
        let lease = read.lease().ok_or_else(|| ValueError::invariant("stable preview lease absent"))?;
        let binding = OriginalSourceBinding::borrow(cx);
        let snapshot = std::ptr::from_ref(read.snapshot()) as usize;
        let demand = Self::birth_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            input.as_ref().expect("preview checked").original_creation_preview(read, generation, revision, owner, cx)?;
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            if effect.actual().is_some() { return Err(ValueError::invariant("stable preview allocation marker occupied").with_retained_progress(progress)); }
            *effect.actual() = Some(0);
            let layout = Layout::new::<NumericPreview>();
            let pointer = unsafe { alloc(layout) }.cast::<NumericPreview>();
            if pointer.is_null() { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "stable preview allocation refused").with_retained_progress(progress)); }
            *effect.actual() = Some(layout.size());
            unsafe { pointer.write(input.take().expect("preview checked")); }
            let preview = unsafe { Box::from_raw(pointer) };
            *output = Some(Self { binding, lease, snapshot, preview: Some(preview), settled: false });
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: layout.size(), ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(value) = output.as_mut() { value.settled = true; }
        Ok(output.is_some())
    }

    /// 🔎 Borrows the stable preview after its paid admission settled.
    pub fn get(&self) -> Option<&NumericPreview> { self.settled.then(|| self.preview.as_deref()).flatten() }

    /// ✏️ Mutably borrows the same stable preview before or after proof work.
    pub fn get_mut(&mut self) -> Option<&mut NumericPreview> { if self.settled { self.preview.as_deref_mut() } else { None } }

    /// 📉 Quotes return of the original preview and its stable allocation.
    pub fn handback_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<Option<NumericPreview>>() + size_of::<NumericPreview>(), release_bytes: size_of::<NumericPreview>(), depth: 1, ..Default::default() }
    }

    /// ♻️ Returns the preview after all pointer-bound children have retired.
    pub fn handback(input: &mut Option<Self>, read: &OriginalWorksheetRead, output: &mut Option<NumericPreview>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value) = input.as_ref() else { return Ok(true) };
        if !cx.original_retirement_active() || !value.binding.matches(cx) || !read.matches_turn(cx) || !read.has_read() || read.lease() != Some(value.lease) || std::ptr::from_ref(read.snapshot()) as usize != value.snapshot || value.preview.is_none() || output.is_some() {
            return Err(ValueError::invariant("stable preview handback source changed").into());
        }
        let demand = Self::handback_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mut value = input.take().expect("stable preview checked");
            let pointer = Box::into_raw(value.preview.take().expect("preview checked"));
            *output = Some(unsafe { pointer.read() });
            unsafe { dealloc(pointer.cast(), Layout::new::<NumericPreview>()); }
            drop(value);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(input.is_none())
    }
}
