//! 🧷 Paid custody of genuine borrowed-source traversal owners.
use super::{sheet_cells::SheetCellWork, sheet_target::WorksheetTarget, workbook_inventory::WorkbookInventoryContinuation, StepContext, ValueError};

pub(crate) trait ScopeBacker {
    fn scope_current(&self, cx: &StepContext<'_>) -> Result<(), ValueError>;
    fn scope_retirement(&self, cx: &StepContext<'_>) -> Result<(), ValueError>;
}
impl ScopeBacker for WorkbookInventoryContinuation<'_> {
    fn scope_current(&self, cx: &StepContext<'_>) -> Result<(), ValueError> { self.current(cx) }
    fn scope_retirement(&self, cx: &StepContext<'_>) -> Result<(), ValueError> { self.retirement_read(cx) }
}
impl ScopeBacker for WorksheetTarget<'_, '_> {
    fn scope_current(&self, cx: &StepContext<'_>) -> Result<(), ValueError> { self.target(cx)?.map(|_| ()).ok_or_else(fault) }
    fn scope_retirement(&self, cx: &StepContext<'_>) -> Result<(), ValueError> { self.retirement_read(cx) }
}
impl ScopeBacker for SheetCellWork<'_, '_, '_> {
    fn scope_current(&self, cx: &StepContext<'_>) -> Result<(), ValueError> { self.cell(cx)?.map(|_| ()).ok_or_else(fault) }
    fn scope_retirement(&self, cx: &StepContext<'_>) -> Result<(), ValueError> { self.retirement_read(cx) }
}
pub(super) fn fault() -> ValueError { ValueError::invariant("scope owner has no held original target") }

macro_rules! define_scope {
    ($name:ident < $($lifetime:lifetime),+ >, $backer:ty) => {
        /// 📦 Holds a genuine traversal owner until its paid Original handback.
        pub struct $name<$($lifetime),+> {
            inner: Option<$backer>,
            binding: semio_plugin::retained_command::__job::OriginalSourceBinding,
            settled: bool,
        }
        impl<$($lifetime),+> Drop for $name<$($lifetime),+> {
            fn drop(&mut self) { assert!(std::thread::panicking() || self.inner.is_none(), "original scope requires paid handback"); }
        }
        impl<$($lifetime),+> $name<$($lifetime),+> {
            /// 📏 Quotes movement of the exact original traversal owner.
            pub fn demand() -> super::RetirementDemand { super::RetirementDemand { copy_bytes: 2 * super::size_of::<Option<$backer>>() + super::size_of::<Option<Self>>() + super::size_of::<bool>(), depth: 1, ..Default::default() } }
            /// 🎟️ Moves the checked original owner only on its funded source turn.
            pub fn receive(input: &mut Option<$backer>, output: &mut Option<Self>, cx: &mut super::StepContext<'_>) -> Result<bool, super::OriginalTurnFailure> {
                use super::scope_owner::ScopeBacker;
                cx.original_source_parent()?.validate_borrowed_context(cx)?;
                let value = input.as_ref().ok_or_else(super::scope_owner::fault)?;
                value.scope_current(cx)?;
                if output.is_some() { return Err(super::scope_owner::fault().into()); }
                let binding = semio_plugin::retained_command::__job::OriginalSourceBinding::borrow(cx);
                let demand = Self::demand();
                if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
                let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<super::RetainedCloneStep, super::ValueError> {
                    if !effect.performed(1)? { return Ok(super::RetainedCloneStep::Progress(Default::default())); }
                    let mark = super::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                    input.as_ref().ok_or_else(super::scope_owner::fault)?.scope_current(cx).map_err(|error| error.with_retained_progress(mark))?;
                    *output = Some(Self { inner: input.take(), binding, settled: false });
                    Ok(super::RetainedCloneStep::Complete(mark))
                })? else { return Ok(false); };
                super::receive_original_retained_work(cx, super::RetainedWorkOutcome { result, work })?;
                if let Some(value) = output.as_mut() { value.settled = true; }
                Ok(output.is_some())
            }
            /// 🔎 Borrows the same live owner without copying its source.
            pub fn get(&self, cx: &super::StepContext<'_>) -> Result<&$backer, super::ValueError> {
                use super::scope_owner::ScopeBacker;
                if !self.settled || !self.binding.matches(cx) { return Err(super::scope_owner::fault()); }
                let value = self.inner.as_ref().ok_or_else(super::scope_owner::fault)?;
                value.scope_current(cx)?;
                Ok(value)
            }
            /// 🔄 Mutably borrows the same live traversal owner.
            pub fn get_mut(&mut self, cx: &super::StepContext<'_>) -> Result<&mut $backer, super::ValueError> {
                self.get(cx)?;
                self.inner.as_mut().ok_or_else(super::scope_owner::fault)
            }
            /// ♻️ Returns the exact owner to an empty caller slot on its Original retirement turn.
            pub fn close(output: &mut Option<Self>, returned: &mut Option<$backer>, cx: &mut super::StepContext<'_>) -> Result<bool, super::OriginalTurnFailure> {
                use super::scope_owner::ScopeBacker;
                cx.original_source_parent()?.validate_borrowed_context(cx)?;
                let Some(value) = output.as_ref() else { return Ok(true); };
                if returned.is_some() || !cx.original_retirement_active() || !value.binding.matches(cx) { return Err(super::scope_owner::fault().into()); }
                value.inner.as_ref().ok_or_else(super::scope_owner::fault)?.scope_retirement(cx)?;
                let demand = Self::demand();
                if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
                let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<super::RetainedCloneStep, super::ValueError> {
                    if !effect.performed(1)? { return Ok(super::RetainedCloneStep::Progress(Default::default())); }
                    let mut value = output.take().expect("scope checked");
                    *returned = value.inner.take();
                    Ok(super::RetainedCloneStep::Complete(super::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
                })? else { return Ok(false); };
                super::receive_original_retained_work(cx, super::RetainedWorkOutcome { result, work })?;
                Ok(output.is_none())
            }
        }
    };
}
pub(crate) use define_scope;
