//! 🧵️ Owns the exact paged selection throughout one retained canonical frame operation.
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext, close_original_effect_step, receive_original_retained_work};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, retained_clone::{RetainedCloneBinding, RetainedCloneClose, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_layout_layout_clipboard_core::admit_scan_turn;
use semio_s_artifact_layout_layout_clipboard_wire::packet_bytes::PacketBytes;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use crate::{frame_section::FrameSection, selection::PagedSelection};

/// 🔒️ Keeps the selection private so a caller cannot replace it during one operation.
///
/// ```compile_fail
/// use semio_s_artifact_layout_layout_clipboard_job::{frame_job::FrameSelectionJob, selection::PagedSelection};
/// fn replace(job: &mut FrameSelectionJob) { job.selection = Some(PagedSelection::new(false)); }
/// ```
pub struct FrameSelectionJob {
    selection: Option<PagedSelection>,
    section: FrameSection,
    source: Option<RetainedCloneBinding>,
    input: Option<RetainedCloneBinding>,
    owner: Option<OriginalSourceBinding>,
    retirement: RetainedCloneClose,
    closing: bool,
    closed: bool,
}

impl FrameSelectionJob {
    /// 📏️ Quotes fixed job birth and the original owner handoff.
    pub fn birth_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Self>(), depth: 1, ..Default::default() } }
    /// 🌱️ Admits one private Copy or Cut selection and its frame encoder under the caller's grant.
    pub fn admit(cut: bool, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        if !admit_scan_turn(cx, "clipboard-frame-job-birth", Self::birth_demand().copy_bytes)? { return Ok(None); }
        Ok(Some(Self { selection: Some(PagedSelection::new(cut)), section: Default::default(), source: None, input: None, owner: Some(OriginalSourceBinding::borrow(cx)), retirement: Default::default(), closing: false, closed: false }))
    }
    /// ⏭️ Resolves only this job's private selection, then emits its canonical frame section.
    pub fn step<const MAX: usize>(&mut self, source: RetainedCloneRef<'_, LayoutSnapshot>, page: &str, ids: RetainedCloneRef<'_, [String]>, packet: &mut PacketBytes<MAX>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing { return Err(ValueError::invariant("Clipboard frame job is closing").into()); }
        if !self.owner.is_some_and(|owner| owner.matches(cx)) { return Err(ValueError::invariant("Clipboard frame job source changed").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        let grant = cx.retained_grant();
        if self.source.is_none() {
            let Some(demand) = source.binding_demand(&self.source)? else { return Err(ValueError::invariant("Clipboard frame job binding is absent").into()); };
            if cx.fuel_remaining() < source.binding_work_demand(&self.source)? || !retained_clone_grant_admits(grant, demand) { return Ok(false); }
            let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| source.bind(&mut self.source, effect))? else { return Ok(false) };
            receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result: turn.result.map(|progress| RetainedCloneStep::Progress(progress.unwrap_or_default())), work })?;
            return Ok(false);
        }
        if self.input.is_none() {
            let Some(demand) = ids.binding_demand(&self.input)? else { return Err(ValueError::invariant("Clipboard original selection binding is absent").into()); };
            if cx.fuel_remaining() < ids.binding_work_demand(&self.input)? || !retained_clone_grant_admits(grant, demand) { return Ok(false); }
            let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| ids.bind(&mut self.input, effect))? else { return Ok(false) };
            receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result: turn.result.map(|progress| RetainedCloneStep::Progress(progress.unwrap_or_default())), work })?;
            return Ok(false);
        }
        let mut input_checked = false;
        let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| ids.check_binding_paid(&self.input, effect))? else { return Ok(false) };
        let result = turn.result.map(|value| { input_checked = value == Some(true); RetainedCloneStep::Progress(Default::default()) });
        receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result, work })?;
        if !input_checked || cx.should_yield() { return Ok(false); }
        let mut checked = false;
        let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| source.check_binding_paid(&self.source, effect))? else { return Ok(false) };
        let result = turn.result.map(|value| { checked = value == Some(true); RetainedCloneStep::Progress(Default::default()) });
        receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result, work })?;
        if !checked || cx.should_yield() { return Ok(false); }
        let selection = self.selection.as_mut().ok_or_else(|| ValueError::invariant("Clipboard frame selection is absent"))?;
        if !selection.complete() { selection.step(source.get(), page, ids.get(), cx)?; return Ok(false); }
        self.section.step_verified(source, selection, packet, cx)
    }
    /// 🛑 Begins ordered retirement, retaining the exact original selection.
    pub fn begin_close(&mut self) { self.closing = true; self.section.begin_close(); }
    /// 📏️ Quotes the row, selection, source, or final owner retirement frontier.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.section.terminal_is_empty() { return self.section.close_demand(body); }
        if self.selection.is_some() || !self.retirement.is_empty() { return self.retirement.next_owner_demands::<PagedSelection>(self.selection.is_some(), &None, body); }
        if self.input.is_some() { return RetainedCloneBinding::close_demand(&self.input, body); }
        if self.source.is_some() { return RetainedCloneBinding::close_demand(&self.source, body); }
        Ok(if self.closed { RetirementDemand::default() } else { RetirementDemand { copy_bytes: std::mem::size_of::<Option<OriginalSourceBinding>>() + std::mem::size_of::<bool>(), depth: 1, ..Default::default() } })
    }
    /// ♻️ Returns the frame alias before the selection, then the original source binding.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.closing { return Err(ValueError::invariant("Clipboard frame job close was not started").into()); }
        if self.owner.is_some_and(|owner| !owner.matches(cx)) { return Err(ValueError::invariant("Clipboard frame job close source changed").into()); }
        if !self.section.terminal_is_empty() { self.section.close(cx)?; return Ok(false); }
        let body = cx.retained_grant().maximum_copy_bytes;
        if self.selection.is_some() || !self.retirement.is_empty() {
            let demand = self.retirement.next_owner_demands::<PagedSelection>(self.selection.is_some(), &None, body)?;
            close_original_effect_step(cx, demand, |effect| {
                if !self.retirement.is_empty() { return self.retirement.step_granted(body, effect); }
                let turn = self.retirement.begin_granted(&mut self.selection, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            })?; return Ok(false);
        }
        if self.input.is_some() {
            let demand = RetainedCloneBinding::close_demand(&self.input, body)?;
            close_original_effect_step(cx, demand, |effect| RetainedCloneBinding::close_one(&mut self.input, body, effect))?; return Ok(false);
        }
        if self.source.is_some() {
            let demand = RetainedCloneBinding::close_demand(&self.source, body)?;
            close_original_effect_step(cx, demand, |effect| RetainedCloneBinding::close_one(&mut self.source, body, effect))?; return Ok(false);
        }
        if self.closed { return Ok(true); }
        if cx.retirement_should_yield() { return Ok(false); }
        let demand = self.close_demand(body)?;
        if cx.retained_grant().maximum_items == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1); self.owner = None; self.closed = true; Ok(true)
    }
    /// ✅️ Reports that the row, exact selection and original source have all retired.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.closed && self.section.terminal_is_empty() && self.selection.is_none() && self.retirement.is_empty() && self.input.is_none() && self.source.is_none() && self.owner.is_none() }
}

#[cfg(test)]
#[path = "🧪️frame-job.rs"]
mod tests;
