//! 📬️ Authenticated page requests feed one retained segment owner.
use super::{bank::{CandidateBank, VerifiedSegment}, invalid, PageFrontier, PagedPageCheckpoint};
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};
use semio_ui_retained_tree::tree::UiDocumentTree;
use semio_ui_world_resources::WorldResourceTextCursor;
use std::mem::size_of;
use ui_contract::{UiNodeId, window_resource::{WindowResource, WindowResourcePage}};

struct ActivePage {
    checkpoint: PagedPageCheckpoint,
    cursor: WorldResourceTextCursor,
}

/// 📥️ Keeps committed pages across marker revisions and binds each partial page to its own cursor.
pub struct PagedSegmentReceiver {
    frontier: PageFrontier,
    resource: WindowResource,
    bank: CandidateBank,
    active: Option<ActivePage>,
}

impl PagedSegmentReceiver {
    pub fn new(frontier: PageFrontier, resource: WindowResource) -> Self {
        Self { frontier, resource, bank: CandidateBank::new(frontier, resource), active: None }
    }

    pub fn next_page(&self) -> Option<u32> { self.bank.next_page() }

    pub fn has_active_page(&self) -> bool { self.active.is_some() }

    /// 🌱️ Admits fixed page metadata under its freshly inspected document revision.
    pub fn begin_page(&mut self, document: &UiDocumentTree, marker: UiNodeId, page: WindowResourcePage, window: &str, owner: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.active.is_some() || page.resource != self.resource || self.next_page() != Some(page.index) || document.generation() != self.frontier.document_generation || document.revision().0 < self.frontier.document_revision || window.len() > ui_contract::UI_TEXT_MAX_BYTES || owner.len() > 2 * ui_contract::UI_TEXT_MAX_BYTES + 32 { return Err(invalid()); }
        let copied = size_of::<Option<ActivePage>>();
        let grant = effect.grant();
        let work = (window.len() + owner.len()) as u64 + 1;
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied || !effect.performed(work)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        let Some((cursor, _)) = WorldResourceTextCursor::new(document, marker, page, grant).map_err(|_| invalid())? else { return Ok(RetainedCloneStep::Progress(Default::default())) };
        let checkpoint = self.bank.open_page(page, window, owner)?;
        self.active = Some(ActivePage { checkpoint, cursor });
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() }))
    }

    /// 🧾️ Accepts a page only once its cursor, witness and original ownership transfer complete.
    pub fn advance_page(&mut self, document: &UiDocumentTree, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let active = self.active.as_mut().ok_or_else(invalid)?;
        if !active.cursor.matches_document(document) { return Err(invalid()); }
        if !active.checkpoint.ready() {
            let step = active.checkpoint.advance_cursor(self.frontier, &mut active.cursor, document, effect)?;
            let (RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress)) = step;
            return Ok(RetainedCloneStep::Progress(progress));
        }
        let grant = effect.grant();
        let copied = size_of::<Option<ActivePage>>();
        let Some(copy) = grant.maximum_copy_bytes.checked_sub(copied) else { return Ok(RetainedCloneStep::Progress(Default::default())) };
        let child = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: copy, ..grant };
        match self.bank.append(self.frontier, &mut active.checkpoint, &mut effect.nested(child))? {
            RetainedCloneStep::Progress(progress) => Ok(RetainedCloneStep::Progress(progress)),
            RetainedCloneStep::Complete(mut progress) => {
                self.active = None;
                progress.copied_bytes += copied;
                Ok(RetainedCloneStep::Complete(progress))
            }
        }
    }

    /// ♻️ Returns the partial page backing before the page slot can be reused.
    pub fn discard_page_demand(&mut self, body: usize) -> Result<Option<RetirementDemand>, ValueError> {
        let Some(active) = self.active.as_mut() else { return Ok(None) };
        active.checkpoint.cancel();
        if active.checkpoint.terminal_is_empty() { return Ok(None); }
        active.checkpoint.close_demand(body).map(Some)
    }

    pub fn discard_page_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        match self.active.as_mut() {
            Some(active) => active.checkpoint.close_step(body, effect),
            None => semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }),
        }
    }

    pub fn clear_discarded_page(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(active) = self.active.as_ref() else { return Ok(RetainedCloneStep::Complete(Default::default())) };
        if !active.checkpoint.terminal_is_empty() { return Err(invalid()); }
        let demand = RetirementDemand { copy_bytes: size_of::<Option<ActivePage>>(), depth: 1, ..Default::default() };
        if effect.grant().maximum_items == 0 || !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        self.active = None;
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 📤️ Transfers a complete segment directly into the next owner's vacant slot.
    pub fn transfer(&mut self, output: &mut Option<VerifiedSegment>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.active.is_some() { return Err(invalid()); }
        self.bank.transfer(self.frontier, self.resource, output, effect)
    }

    pub fn cancel(&mut self) { self.bank.cancel(); }

    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.bank.close_demand(body) }

    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll { self.bank.close_step(body, effect) }

    pub fn terminal_is_empty(&self) -> bool { self.active.is_none() && self.bank.terminal_is_empty() }
}
