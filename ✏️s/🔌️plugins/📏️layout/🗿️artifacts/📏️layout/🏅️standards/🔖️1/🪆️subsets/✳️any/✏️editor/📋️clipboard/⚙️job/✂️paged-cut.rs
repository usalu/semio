//! ✂️ Stages one atomic Cut as independently admitted canonical mutation pages.
use super::{ChunkedText, LayoutMutation, LayoutSnapshot, DeleteFrame, OriginalTurnFailure, StepContext, InteractiveJobCloseStep, RetirementDemand, ValueError, ValueRefusalKind, admit_scan_turn};
use semio_framework_job::{OriginalConstructionAdmission, OriginalConstructionDemand, OriginalConstructionStatus, admit_original_construction_resumable_step, close_original_effect_step, receive_original_retained_work};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, retained_clone::{RetainedCloneBinding, RetainedCloneClose, RetainedCloneRef, retained_clone_grant_admits}};
use semio_os_kernel::os_store::one_item_publication::ArtifactMutationPages;
use super::selection::PagedSelection;

pub type Pages = ArtifactMutationPages<LayoutMutation>;

/// ✂️ Retains each selected deletion in canonical pages until atomic effect handoff.
#[derive(Default)]
pub struct PagedCut {
    pages: Option<Pages>,
    source: Option<RetainedCloneBinding>,
    admission: OriginalConstructionAdmission,
    retirement: RetainedCloneClose,
    remaining: Option<(Option<Pages>, Option<String>, Option<String>)>,
    page_text: ChunkedText,
    frame_text: ChunkedText,
    page_id: Option<String>,
    frame_id: Option<String>,
    current: Option<usize>,
    expected: Option<usize>,
    index: usize,
    allocation_ready: bool,
    allocation_credit: bool,
    index_credit: bool,
    page_credit: bool,
    frame_credit: bool,
    page_closing: bool,
    frame_closing: bool,
    taken: bool,
    closing: bool,
}

impl PagedCut {
    fn allocate(&mut self, count: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if count == 0 || count > semio_s_artifact_layout_layout_clipboard_core::MAX_ITEMS { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard Cut selection exceeds capacity").into()); }
        let capacity_bytes = Pages::directory_demand(count).capacity_bytes;
        let demand = OriginalConstructionDemand { items: 1, copy_bytes: std::mem::size_of::<Pages>(), capacity_bytes, release_bytes: 0, depth: 1 };
        match admit_original_construction_resumable_step(cx, &mut self.pages, &mut self.admission, demand, 1, |_, actual| {
            *actual = Some(0);
            let result = Pages::new(count).map(|pages| {
                let bytes = pages.directory_bytes(); *actual = Some(bytes);
                (pages, RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Pages>(), retained_capacity_bytes: bytes, ..Default::default() })
            });
            RetainedWorkOutcome { result, work: 1 }
        })? {
            OriginalConstructionStatus::Ready => Ok(true),
            OriginalConstructionStatus::Pending => Ok(false),
            OriginalConstructionStatus::Failed => Err(ValueError::invariant("Clipboard Cut page directory failed; original cause remains retained").into()),
        }
    }
    fn bind_source(&mut self, source: RetainedCloneRef<'_, LayoutSnapshot>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let grant = cx.retained_grant();
        if self.source.is_none() {
            let Some(demand) = source.binding_demand(&self.source)? else { return Err(ValueError::invariant("Clipboard Cut source binding is absent").into()); };
            if cx.fuel_remaining() < source.binding_work_demand(&self.source)? || !retained_clone_grant_admits(grant, demand) { return Ok(false); }
            let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| source.bind(&mut self.source, effect))? else { return Ok(false) };
            receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result: turn.result.map(|progress| RetainedCloneStep::Progress(progress.unwrap_or_default())), work })?;
            return Ok(false);
        }
        let mut checked = false;
        let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| source.check_binding_paid(&self.source, effect))? else { return Ok(false) };
        let result = turn.result.map(|value| { checked = value == Some(true); RetainedCloneStep::Progress(Default::default()) });
        receive_original_retained_work(cx, RetainedWorkOutcome::<_, ValueError> { result, work })?;
        Ok(checked)
    }
    /// ⏭️ Resolves and stages one original selected frame under its own work grant.
    pub fn step(&mut self, source: RetainedCloneRef<'_, LayoutSnapshot>, selection: &PagedSelection, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || self.taken { return Err(ValueError::invariant("Clipboard Cut is closed").into()); }
        if !selection.complete() || !selection.matches_source(cx) { return Err(ValueError::invariant("Clipboard Cut selection source changed").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        if !self.bind_source(source, cx)? || cx.should_yield() { return Ok(false); }
        let document = source.get();
        let page_index = selection.page().ok_or_else(|| ValueError::invariant("Clipboard Cut page is absent"))?;
        let count = selection.len();
        if self.expected.is_none() {
            if count == 0 || count > semio_s_artifact_layout_layout_clipboard_core::MAX_ITEMS { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard Cut selection exceeds capacity").into()); }
            if !admit_scan_turn(cx, "clipboard-cut-count", std::mem::size_of::<Option<usize>>() + std::mem::size_of::<bool>())? { return Ok(false); }
            self.expected = Some(count); return Ok(false);
        }
        if self.expected != Some(count) { return Err(ValueError::invariant("Clipboard Cut selection changed").into()); }
        if !self.allocation_ready {
            if !self.allocation_credit {
                if !admit_scan_turn(cx, "clipboard-cut-directory-credit", 2 * std::mem::size_of::<bool>())? { return Ok(false); }
                self.allocation_credit = true; return Ok(false);
            }
            if self.allocate(count, cx)? { self.allocation_ready = true; self.allocation_credit = false; }
            return Ok(false);
        }
        if self.index == count { return Ok(true); }
        if self.current.is_none() {
            if !self.index_credit {
                if !admit_scan_turn(cx, "clipboard-cut-index-credit", std::mem::size_of::<Option<usize>>() + std::mem::size_of::<bool>())? { return Ok(false); }
                self.index_credit = true; return Ok(false);
            }
            selection.read(self.index, &mut self.current, cx)?; return Ok(false);
        }
        let page = document.pages.get(page_index).ok_or_else(|| ValueError::invariant("Clipboard Cut page disappeared"))?;
        let frame = page.frames.get(self.current.unwrap()).ok_or_else(|| ValueError::invariant("Clipboard Cut frame disappeared"))?;
        if self.page_id.is_none() {
            if !self.page_credit { if !admit_scan_turn(cx, "clipboard-cut-page-owner", 2 * std::mem::size_of::<bool>())? { return Ok(false); } self.page_credit = true; return Ok(false); }
            if self.page_text.take_step(&page.id, &mut self.page_id, cx)? { self.page_closing = true; self.page_credit = false; self.page_text.begin_close(); }
            return Ok(false);
        }
        if self.page_closing {
            if !self.page_text.terminal_is_empty() { self.page_text.close_step(&page.id, cx)?; return Ok(false); }
            if !admit_scan_turn(cx, "clipboard-cut-page-reset", std::mem::size_of::<ChunkedText>() + std::mem::size_of::<bool>())? { return Ok(false); }
            self.page_text = ChunkedText::default(); self.page_closing = false; return Ok(false);
        }
        if self.frame_id.is_none() {
            if !self.frame_credit { if !admit_scan_turn(cx, "clipboard-cut-frame-owner", 2 * std::mem::size_of::<bool>())? { return Ok(false); } self.frame_credit = true; return Ok(false); }
            if self.frame_text.take_step(frame.id(), &mut self.frame_id, cx)? { self.frame_closing = true; self.frame_credit = false; self.frame_text.begin_close(); }
            return Ok(false);
        }
        if self.frame_closing {
            if !self.frame_text.terminal_is_empty() { self.frame_text.close_step(frame.id(), cx)?; return Ok(false); }
            if !admit_scan_turn(cx, "clipboard-cut-frame-reset", std::mem::size_of::<ChunkedText>() + std::mem::size_of::<bool>())? { return Ok(false); }
            self.frame_text = ChunkedText::default(); self.frame_closing = false; return Ok(false);
        }
        let pages = self.pages.as_mut().ok_or_else(|| ValueError::invariant("Clipboard Cut pages are absent"))?;
        if let Some(demand) = pages.next_page_demand() {
            let grant = cx.retained_grant();
            if cx.fuel_remaining() == 0 || grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) { return Ok(false); }
            let progress = pages.admit_page(grant)?; cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(false);
        }
        let bytes = std::mem::size_of::<LayoutMutation>() + 2 * std::mem::size_of::<Option<String>>() + std::mem::size_of::<usize>() + std::mem::size_of::<Option<usize>>() + std::mem::size_of::<bool>();
        if !admit_scan_turn(cx, "clipboard-cut-mutation", bytes)? { return Ok(false); }
        let mutation = LayoutMutation::DeleteFrame(DeleteFrame { page_id: self.page_id.take().expect("funded page identifier"), frame_id: self.frame_id.take().expect("funded frame identifier") });
        if let Err(mutation) = pages.push(mutation) {
            let LayoutMutation::DeleteFrame(row) = mutation else { unreachable!("staged Cut is a deletion") };
            self.page_id = Some(row.page_id); self.frame_id = Some(row.frame_id);
            return Err(ValueError::invariant("Clipboard Cut page rejected its reserved deletion").into());
        }
        self.index += 1; self.current = None; self.index_credit = false; Ok(false)
    }
    /// 📤️ Moves the exact completed pages into the same atomic Clipboard emission.
    pub fn transfer(&mut self, output: &mut Option<Pages>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || self.taken || self.expected != Some(self.index) || output.is_some() || self.page_id.is_some() || self.frame_id.is_some() { return Err(ValueError::invariant("Clipboard Cut transfer is invalid").into()); }
        if !admit_scan_turn(cx, "clipboard-cut-transfer", 2 * std::mem::size_of::<Option<Pages>>() + std::mem::size_of::<bool>())? { return Ok(false); }
        *output = Some(self.pages.take().ok_or_else(|| ValueError::invariant("Clipboard Cut pages are absent"))?); self.taken = true; Ok(true)
    }
    /// ♻️ Begins paid retirement of all retained Cut owners.
    pub fn begin_close(&mut self) { self.closing = true; self.page_text.begin_close(); self.frame_text.begin_close(); }
    /// 📏️ Quotes the next retirement frontier.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.admission.terminal_is_empty() { return Ok(self.admission.close_demand()); }
        if !self.page_text.terminal_is_empty() { return self.page_text.close_demand(body); }
        if !self.frame_text.terminal_is_empty() { return self.frame_text.close_demand(body); }
        if self.remaining.is_none() && (self.pages.is_some() || self.page_id.is_some() || self.frame_id.is_some()) { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<(Option<Pages>, Option<String>, Option<String>)>(), depth: 1, ..Default::default() }); }
        if self.remaining.is_some() || !self.retirement.is_empty() { return self.retirement.next_owner_demands::<(Option<Pages>, Option<String>, Option<String>)>(self.remaining.is_some(), &None, body); }
        if self.source.is_some() { return RetainedCloneBinding::close_demand(&self.source, body); }
        Ok(RetirementDemand::default())
    }
    /// 🧹️ Returns in-flight text and retires pages before original source custody is released.
    pub fn close_step(&mut self, source: RetainedCloneRef<'_, LayoutSnapshot>, selection: &PagedSelection, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        if !selection.matches_source(cx) { return Err(ValueError::invariant("Clipboard Cut close source changed").into()); }
        if self.admission.pending_recovery().is_some() {
            let before = cx.retained_progress(); self.allocate(selection.len(), cx)?; let after = cx.retained_progress();
            return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: after.copied_items - before.copied_items, copied_bytes: after.copied_bytes - before.copied_bytes, retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes, released_bytes: after.released_bytes - before.released_bytes } });
        }
        if !self.admission.terminal_is_empty() { let step = self.admission.retire_step(cx)?; return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() }); }
        if (!self.page_text.terminal_is_empty() || !self.frame_text.terminal_is_empty()) && (!self.bind_source(source, cx)? || cx.retirement_should_yield()) { return Ok(InteractiveJobCloseStep::Blocked); }
        let document = source.get();
        let page = selection.page().and_then(|index| document.pages.get(index));
        if !self.page_text.terminal_is_empty() { let step = self.page_text.close_step(page.map_or("", |page| page.id.as_str()), cx)?; return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() }); }
        if !self.frame_text.terminal_is_empty() {
            let frame = page.and_then(|page| self.current.and_then(|index| page.frames.get(index)));
            let step = self.frame_text.close_step(frame.map_or("", |frame| frame.id()), cx)?; return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() });
        }
        if self.remaining.is_none() && (self.pages.is_some() || self.page_id.is_some() || self.frame_id.is_some()) {
            let bytes = std::mem::size_of::<(Option<Pages>, Option<String>, Option<String>)>(); let grant = cx.retained_grant();
            if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(InteractiveJobCloseStep::Blocked); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; cx.consume_fuel(1);
            self.remaining = Some((self.pages.take(), self.page_id.take(), self.frame_id.take()));
            return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } });
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        if self.remaining.is_none() && self.retirement.is_empty() && self.source.is_some() {
            let demand = RetainedCloneBinding::close_demand(&self.source, body)?;
            let step = close_original_effect_step(cx, demand, |effect| RetainedCloneBinding::close_one(&mut self.source, body, effect))?;
            return Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { InteractiveJobCloseStep::Pending { progress: step.progress() } });
        }
        let demand = self.close_demand(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if self.retirement.is_empty() {
                let turn = self.retirement.begin_granted(&mut self.remaining, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            } else { self.retirement.step_granted(body, effect) }
        })?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { InteractiveJobCloseStep::Pending { progress: step.progress() } })
    }
    #[cfg(test)]
    pub(super) fn source_bound(&self) -> bool { self.source.is_some() }
    /// ✅️ Reports that every staged Cut owner has retired.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.source.is_none() && self.admission.terminal_is_empty() && self.page_text.terminal_is_empty() && self.frame_text.terminal_is_empty() && self.remaining.is_none() && self.pages.is_none() && self.page_id.is_none() && self.frame_id.is_none() && self.retirement.is_empty() }
}
