//! 🧱 Original-effect adapter for the ticket-local radix node owner.
use semio_framework_value_persistent::{list::{PagedList, PagedListReservationOutcome, PagedListReleaseOutcome}, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_framework_value_persistent::retained_clone::{ValueError, ValueRefusalKind};
use std::mem::{ManuallyDrop, size_of};

/// 🧾 Keeps the actual allocation, copy and release progress from the last funded page action.
pub struct FundedPages { pages: ManuallyDrop<PagedList<Node, {usize::MAX}>>, receipt: RetainedCloneProgress }
impl FundedPages {
    pub fn new() -> Self { Self { pages: ManuallyDrop::new(PagedList::with_page_items(64)), receipt: Default::default() } }
    pub fn take_receipt(&mut self) -> RetainedCloneProgress { std::mem::take(&mut self.receipt) }
    fn header() -> usize { size_of::<RadixMembership<Self>>() * 2 }
    fn child(grant: RetainedCloneGrant) -> RetainedCloneGrant { RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes.saturating_sub(Self::header()), maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant } }
    fn add_receipt(&mut self, progress: RetainedCloneProgress) -> Result<(), ValueError> { self.receipt = self.receipt.checked_add(progress)?; Ok(()) }
    fn error() -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, "radix paged owner failed") }
    fn lookup_admitted(&self, index: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
        let work = self.pages.get_source_work_demand(index).map_err(|_| Self::error())?;
        let depth = self.pages.next_get_depth_demand(index).map_err(|_| Self::error())?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < size_of::<Node>() * 2 || grant.maximum_depth < depth || effect.remaining_work_units()? < work { return Ok(false); }
        effect.performed(work)
    }
}
impl NodeOwner for FundedPages {
    type Error = ValueError;
    type Control<'a> = RetainedAllocationEffect<'a>;
    fn admit(&mut self, effect: &mut Self::Control<'_>) -> Result<bool, ValueError> {
        self.receipt = Default::default();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < Self::header() || grant.maximum_depth == 0 { return Ok(false); }
        if !effect.performed(1)? { return Ok(false); }
        self.receipt.copied_bytes = Self::header();
        Ok(true)
    }
    fn read(&mut self, index: usize, effect: &mut Self::Control<'_>) -> Result<Reply<Node>, ValueError> {
        let child_grant = Self::child(effect.grant());
        let mut nested = effect.nested(child_grant);
        if !self.lookup_admitted(index, &mut nested)? { return Ok(Reply::Pending); }
        let turn = self.pages.get_source_step(index, u64::MAX);
        let node = *turn.result.map_err(|_| Self::error())?.ok_or_else(Self::error)?;
        self.add_receipt(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Node>(), ..Default::default() })?;
        Ok(Reply::Ready(node))
    }
    fn append(&mut self, node: Node, effect: &mut Self::Control<'_>) -> Result<Reply<usize>, ValueError> {
        let child_grant = Self::child(effect.grant());
        let mut nested = effect.nested(child_grant);
        if !self.pages.has_reserved_slot() {
            let turn = self.pages.reserve_one_funded(&mut nested);
            match turn.result.map_err(|_| Self::error())? { PagedListReservationOutcome::Denied => {}, PagedListReservationOutcome::Ready(progress) => self.add_receipt(progress)? }
            return Ok(Reply::Pending);
        }
        let index = self.pages.len();
        let mut input = Some(node);
        let turn = self.pages.adopt_reserved(&mut input, &mut nested);
        let progress = turn.result.map_err(|_| Self::error())?;
        self.add_receipt(RetainedCloneProgress { copied_items: usize::from(progress.progressed), copied_bytes: progress.placed_bytes, retained_capacity_bytes: progress.allocated_bytes, released_bytes: progress.released_allocation_bytes, ..Default::default() })?;
        Ok(if input.is_none() { Reply::Ready(index) } else { Reply::Pending })
    }
    fn link(&mut self, index: usize, side: usize, child: usize, effect: &mut Self::Control<'_>) -> Result<Reply<()>, ValueError> {
        let child_grant = Self::child(effect.grant());
        let mut nested = effect.nested(child_grant);
        if !self.lookup_admitted(index, &mut nested)? { return Ok(Reply::Pending); }
        let turn = self.pages.get_mut_source_step(index, u64::MAX);
        let node = turn.result.map_err(|_| Self::error())?.ok_or_else(Self::error)?;
        if node.children[side].is_some() { return Err(Self::error()); }
        node.children[side] = Some(child);
        self.add_receipt(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Node>() * 2, ..Default::default() })?;
        Ok(Reply::Ready(()))
    }
    fn close_step(&mut self, effect: &mut Self::Control<'_>) -> Result<Reply<()>, ValueError> {
        let child_grant = Self::child(effect.grant());
        let mut nested = effect.nested(child_grant);
        if !self.pages.is_empty() {
            let mut output = None;
            let turn = self.pages.pop_source_step(&mut output, &mut nested);
            match turn.result? { RetainedCloneStep::Complete(progress) | RetainedCloneStep::Progress(progress) => self.add_receipt(progress)? }
            return Ok(if output.is_some() { Reply::Ready(()) } else { Reply::Pending });
        }
        if self.pages.terminal_is_empty() { return Ok(Reply::Ready(())); }
        let turn = self.pages.release_empty_page(&mut nested);
        match turn.result.map_err(|_| Self::error())? {
            PagedListReleaseOutcome::Denied => Ok(Reply::Pending),
            PagedListReleaseOutcome::Ready(progress) => {
                self.add_receipt(RetainedCloneProgress { copied_items: usize::from(progress.progressed), copied_bytes: progress.placed_bytes, released_bytes: progress.released_allocation_bytes, ..Default::default() })?;
                Ok(Reply::Ready(()))
            }
        }
    }
    fn terminal_is_empty(&self) -> bool { self.pages.terminal_is_empty() }
}
impl Drop for FundedPages {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.pages.terminal_is_empty(), "funded radix pages require controlled close");
        if self.pages.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.pages); } }
    }
}
