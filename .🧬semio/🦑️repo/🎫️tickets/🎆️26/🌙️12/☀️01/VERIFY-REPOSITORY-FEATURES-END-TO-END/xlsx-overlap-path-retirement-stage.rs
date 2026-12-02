//! ♻️ Staged resident path retirement; the parent must retain it until terminal.
use semio_framework_value_control_contract::{RetainedAllocationEffect, RetainedWorkOutcome};
use semio_framework_value_paged_list::{PagedList, PagedListReleaseFailure, PagedListReleaseOutcome};
use std::mem::ManuallyDrop;

#[derive(Clone, Copy)]
pub(crate) struct PathEntry { pub node: usize, pub right: bool }

#[must_use]
pub(crate) struct RetiringPath {
    pages: ManuallyDrop<PagedList<PathEntry, 4096>>,
}

pub(crate) enum RetireTurn {
    Item(RetainedWorkOutcome),
    Page(RetainedWorkOutcome<PagedListReleaseOutcome, PagedListReleaseFailure>),
    Complete,
}

impl RetiringPath {
    pub(crate) fn begin(pages: PagedList<PathEntry, 4096>) -> Self {
        Self { pages: ManuallyDrop::new(pages) }
    }

    pub(crate) fn step(&mut self, output: &mut Option<PathEntry>, effect: &mut RetainedAllocationEffect<'_>) -> RetireTurn {
        retire_path_step(&mut self.pages, output, effect)
    }

    pub(crate) fn finish(mut self) -> Result<(), Self> {
        if !self.pages.terminal_is_empty() { return Err(self); }
        unsafe { ManuallyDrop::drop(&mut self.pages); }
        Ok(())
    }
}

/// ♻️ Advances one original path owner without transferring its resident header.
pub(crate) fn retire_path_step(pages: &mut PagedList<PathEntry, 4096>, output: &mut Option<PathEntry>, effect: &mut RetainedAllocationEffect<'_>) -> RetireTurn {
    if !pages.is_empty() {
        RetireTurn::Item(pages.pop_source_step(output, effect))
    } else if !pages.terminal_is_empty() {
        RetireTurn::Page(pages.release_empty_page(effect))
    } else {
        RetireTurn::Complete
    }
}
