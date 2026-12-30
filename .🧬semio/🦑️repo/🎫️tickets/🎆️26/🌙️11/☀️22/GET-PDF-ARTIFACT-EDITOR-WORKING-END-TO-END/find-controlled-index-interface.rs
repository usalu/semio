//! 🧪️ Unmounted interface for controlled retirement of a real PDF document index.

use std::borrow::BorrowMut;
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetirementDemand, ValueError};
use semio_framework_value::retirement::{RetireOwned, controlled::ControlledRetirement};
use semio_s_artifact_stdio_pdf_page_editor_interaction::{DocumentIndex, DocumentIndexSource};

pub fn admit<T>(source: T) -> Result<ControlledRetirement<T>, (ValueError, T)>
where
    T: RetireOwned + BorrowMut<DocumentIndex>,
{
    ControlledRetirement::new(source)
}

pub fn lease<T>(owner: &mut ControlledRetirement<T>) -> Option<&mut DocumentIndex>
where
    T: RetireOwned + BorrowMut<DocumentIndex>,
{
    owner.original_slot_mut()?.as_mut().map(BorrowMut::borrow_mut)
}

pub fn matches_source(index: &DocumentIndexSource<'_>, source: &DocumentIndexSource<'_>) -> bool {
    index.instance == source.instance && index.document == source.document && index.revision == source.revision
}

pub fn demand<T: RetireOwned>(owner: &ControlledRetirement<T>, body: usize) -> Result<RetirementDemand, ValueError> {
    owner.selected_demand(body)
}

pub fn retire<T: RetireOwned>(owner: &mut ControlledRetirement<T>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
    owner.step(body, effect)
}
