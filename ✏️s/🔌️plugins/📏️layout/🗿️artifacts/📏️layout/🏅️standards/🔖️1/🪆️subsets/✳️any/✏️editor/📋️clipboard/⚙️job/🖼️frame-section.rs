//! 🖼️ Streams selected original frames into the caller's canonical Clipboard packet.
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext, close_original_effect_step, receive_original_retained_work};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{RetainedCloneBinding, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_layout_layout_clipboard_core::admit_scan_turn;
use semio_s_artifact_layout_layout_clipboard_wire::{packet_bytes::PacketBytes, row_wire::BorrowedRowEncoder};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use crate::{frame_row::bind_frame, selection::PagedSelection};

/// 🧵️ Retains one selected frame and bounded scratch until its original row is fully emitted.
pub struct FrameSection {
    row: BorrowedRowEncoder,
    source: Option<RetainedCloneBinding>,
    owner: Option<OriginalSourceBinding>,
    page: Option<usize>,
    count: Option<usize>,
    position: usize,
    frame: Option<usize>,
    comma_offset: usize,
    comma_done: bool,
    comma_credit: bool,
    scratch: [u8; 256],
    scratch_len: usize,
    scratch_offset: usize,
    row_done: bool,
    row_credit: bool,
    complete: bool,
    closing: bool,
    closed: bool,
}

impl Default for FrameSection {
    fn default() -> Self { Self { row: Default::default(), source: None, owner: None, page: None, count: None, position: 0, frame: None, comma_offset: 0, comma_done: false, comma_credit: false, scratch: [0; 256], scratch_len: 0, scratch_offset: 0, row_done: false, row_credit: false, complete: false, closing: false, closed: false } }
}

impl FrameSection {
    fn credit(cx: &mut StepContext<'_>, stage: &'static str) -> Result<bool, OriginalTurnFailure> {
        Ok(admit_scan_turn(cx, stage, 4 * std::mem::size_of::<Option<usize>>() + 6 * std::mem::size_of::<usize>() + 8)? )
    }
    /// ⏭️ Appends one original frame slice, comma, or state transition into the existing packet.
    pub(super) fn step<const MAX: usize>(&mut self, source: RetainedCloneRef<'_, LayoutSnapshot>, selection: &PagedSelection, packet: &mut PacketBytes<MAX>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.step_inner(source, selection, packet, false, cx)
    }
    pub(super) fn step_verified<const MAX: usize>(&mut self, source: RetainedCloneRef<'_, LayoutSnapshot>, selection: &PagedSelection, packet: &mut PacketBytes<MAX>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.step_inner(source, selection, packet, true, cx)
    }
    fn step_inner<const MAX: usize>(&mut self, source: RetainedCloneRef<'_, LayoutSnapshot>, selection: &PagedSelection, packet: &mut PacketBytes<MAX>, verified: bool, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing { return Err(ValueError::invariant("Clipboard frame section is closing").into()); }
        if !selection.complete() { return Err(ValueError::invariant("Clipboard frame selection is incomplete").into()); }
        if !selection.matches_source(cx) { return Err(ValueError::invariant("Clipboard frame selection source changed").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        if self.owner.is_none() {
            if !Self::credit(cx, "clipboard-frame-owner")? { return Ok(false); }
            self.owner = Some(OriginalSourceBinding::borrow(cx)); return Ok(false);
        }
        if !self.owner.is_some_and(|owner| owner.matches(cx)) { return Err(ValueError::invariant("Clipboard frame job source changed").into()); }
        if self.source.is_none() {
            let grant = cx.retained_grant();
            let Some(demand) = source.binding_demand(&self.source)? else { return Err(ValueError::invariant("Clipboard source binding is absent").into()); };
            if cx.fuel_remaining() < source.binding_work_demand(&self.source)? || !retained_clone_grant_admits(grant, demand) { return Ok(false); }
            let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| source.bind(&mut self.source, effect))? else { return Ok(false) };
            receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result: turn.result.map(|progress| RetainedCloneStep::Progress(progress.unwrap_or_default())), work })?;
            return Ok(false);
        }
        if !verified {
            let grant = cx.retained_grant(); let mut checked = false;
            let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| source.check_binding_paid(&self.source, effect))? else { return Ok(false) };
            let result = turn.result.map(|value| { checked = value == Some(true); RetainedCloneStep::Progress(Default::default()) });
            receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result, work })?;
            if !checked || cx.should_yield() { return Ok(false); }
        }
        let page = selection.page().ok_or_else(|| ValueError::invariant("Clipboard frame page is absent"))?;
        let count = selection.len();
        if self.count.is_none() {
            if !Self::credit(cx, "clipboard-frame-section-start")? { return Ok(false); }
            self.page = Some(page); self.count = Some(count); return Ok(false);
        }
        if self.page != Some(page) || self.count != Some(count) { return Err(ValueError::invariant("Clipboard frame selection changed").into()); }
        if self.complete { return Ok(true); }
        if self.frame.is_none() {
            if self.position == count {
                if !Self::credit(cx, "clipboard-frame-section-complete")? { return Ok(false); }
                self.complete = true; return Ok(true);
            }
            selection.read(self.position, &mut self.frame, cx)?; return Ok(false);
        }
        if self.position > 0 && !self.comma_done {
            if !self.comma_credit {
                if !Self::credit(cx, "clipboard-frame-comma-credit")? { return Ok(false); }
                self.comma_credit = true; return Ok(false);
            }
            if packet.append(b",", &mut self.comma_offset, cx)? { self.comma_done = true; self.comma_credit = false; }
            return Ok(false);
        }
        if self.scratch_offset < self.scratch_len {
            packet.append(&self.scratch[..self.scratch_len], &mut self.scratch_offset, cx)?; return Ok(false);
        }
        if self.scratch_len != 0 {
            if !Self::credit(cx, "clipboard-frame-scratch-clear")? { return Ok(false); }
            self.scratch_len = 0; self.scratch_offset = 0; return Ok(false);
        }
        if self.row_done {
            if !self.row.is_empty() { return Err(ValueError::invariant("Clipboard frame row is still borrowed").into()); }
            if !Self::credit(cx, "clipboard-frame-next")? { return Ok(false); }
            self.position += 1; self.frame = None; self.row_done = false; self.comma_done = false; self.comma_offset = 0; return Ok(false);
        }
        if self.row.is_empty() { bind_frame(source, page, self.frame.unwrap(), &mut self.row, cx)?; return Ok(false); }
        if !self.row_credit {
            if !Self::credit(cx, "clipboard-frame-row-credit")? { return Ok(false); }
            self.row_credit = true; return Ok(false);
        }
        let part = self.row.advance(&mut self.scratch, cx)?;
        if part.written > self.scratch.len() { return Err(ValueError::invariant("Clipboard frame scratch overflow").into()); }
        if part.written != 0 || part.done { self.scratch_len = part.written; self.scratch_offset = 0; self.row_done = part.done; self.row_credit = false; }
        Ok(false)
    }
    /// 🛑 Begins closing the current original row before the source can retire.
    pub fn begin_close(&mut self) { self.closing = true; self.row.begin_close(); }
    #[cfg(test)]
    pub(super) fn row_active(&self) -> bool { !self.row.is_empty() }
    /// 📏️ Quotes the original row's next close or the final metadata release.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.row.is_empty() { return self.row.close_demand(body); }
        if self.source.is_some() { return RetainedCloneBinding::close_demand(&self.source, body); }
        Ok(if self.closed { RetirementDemand::default() } else { RetirementDemand { copy_bytes: std::mem::size_of::<bool>() + std::mem::size_of::<Option<OriginalSourceBinding>>(), depth: 1, ..Default::default() } })
    }
    /// ♻️ Returns the borrowed row before marking this fixed owner closed.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.closing { return Err(ValueError::invariant("Clipboard frame close was not started").into()); }
        if self.owner.is_some_and(|owner| !owner.matches(cx)) { return Err(ValueError::invariant("Clipboard frame close source changed").into()); }
        if !self.row.is_empty() { self.row.close(cx)?; return Ok(false); }
        if self.source.is_some() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = RetainedCloneBinding::close_demand(&self.source, body)?;
            close_original_effect_step(cx, demand, |effect| RetainedCloneBinding::close_one(&mut self.source, body, effect))?;
            return Ok(false);
        }
        if self.closed { return Ok(true); }
        if cx.retirement_should_yield() { return Ok(false); }
        let demand = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
        if cx.retained_grant().maximum_items == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1); self.owner = None; self.closed = true; Ok(true)
    }
    /// ✅️ Reports whether all borrowed-row custody has been returned.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.closed && self.row.is_empty() && self.source.is_none() && self.owner.is_none() }
}

#[cfg(test)]
#[path = "🧪️frame-section.rs"]
mod tests;
