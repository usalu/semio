//! 📋️ Source-bound TSV fields and row boundaries in funded paged ownership.
use super::{invalid, ClipboardError, CLIPBOARD_TEXT_MAX_BYTES, MAX_CELLS};
use super::tab_separated::{TabSeparatedAction, TabSeparatedActions};
use semio_framework_value::paged::PagedBytes;
use semio_framework_value::{PagedList, PagedListReservationFailure, PagedListReservationOutcome, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;

semio_framework_value::artifact_retire_leaf!(TabSeparatedAction, TabSeparatedActions);

/// 🚨️ Carries semantic refusal with the effects already posted by the parser.
#[derive(Debug)]
pub enum PagedClipboardFailure {
    Clipboard(ClipboardError, RetainedCloneProgress),
    Retained(ValueError),
}

fn admits(grant: RetainedCloneGrant, demand: RetirementDemand) -> bool {
    grant.maximum_items > 0 && grant.maximum_copy_bytes >= demand.copy_bytes && grant.maximum_capacity_bytes >= demand.capacity_bytes && grant.maximum_release_bytes >= demand.release_bytes && grant.maximum_depth >= demand.depth
}

fn quote<T, const N: usize>(list: &PagedList<T, N>) -> Result<(RetirementDemand, u64), ValueError> {
    if list.has_reserved_slot() { return Ok((list.push_reserved_source_demand()?, list.push_reserved_source_work_demand()?)); }
    Ok((RetirementDemand { copy_bytes: list.next_reserve_copy_byte_demand()?, capacity_bytes: list.next_allocation_bytes()?, depth: list.next_reserve_depth_demand()?, ..Default::default() }, list.reserve_one_work_demand()?))
}

fn with_pending(mut quote: (RetirementDemand, u64)) -> Result<(RetirementDemand, u64), ValueError> {
    quote.0.copy_bytes = quote.0.copy_bytes.checked_add(size_of::<Option<TabSeparatedAction>>() + size_of::<usize>()).ok_or_else(|| ValueError::invariant("clipboard pending action quote overflow"))?;
    Ok(quote)
}

fn published(step: RetainedCloneStep) -> RetainedCloneStep {
    let mut progress = step.progress();
    progress.copied_bytes += size_of::<Option<TabSeparatedAction>>() + size_of::<usize>();
    RetainedCloneStep::Progress(progress)
}

fn place<T, const N: usize>(list: &mut PagedList<T, N>, input: &mut Option<T>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    if list.has_reserved_slot() { return list.push_reserved_effect(input, effect).result; }
    match list.reserve_one(effect).result {
        Ok(PagedListReservationOutcome::Denied) => Ok(RetainedCloneStep::Progress(Default::default())),
        Ok(PagedListReservationOutcome::Ready(p)) => Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: usize::from(p.progressed), copied_bytes: p.placed_bytes, retained_capacity_bytes: p.allocated_bytes, released_bytes: p.released_allocation_bytes })),
        Err(PagedListReservationFailure::Work(error)) => Err(error),
        Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress { copied_items: usize::from(copied_bytes != 0 || error.allocated_bytes != 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() })),
    }
}

/// 📦️ Holds UTF-8 bytes with cumulative exclusive field and row ends without retaining grammar actions.
#[derive(semio_framework_value::RetireOwned)]
pub struct FundedClipboardRows {
    parser: TabSeparatedActions,
    bytes: PagedBytes<CLIPBOARD_TEXT_MAX_BYTES>,
    field_ends: PagedList<usize, MAX_CELLS>,
    row_ends: PagedList<usize, MAX_CELLS>,
    pending: Option<TabSeparatedAction>,
    byte_offset: usize,
    complete: bool,
    failed: bool,
}

impl FundedClipboardRows {
    pub fn new(text: &str) -> Result<Self, ClipboardError> {
        if text.len() > CLIPBOARD_TEXT_MAX_BYTES { return Err(invalid("the clipboard text exceeds the clipboard capacity")); }
        Ok(Self { parser: TabSeparatedActions::new(text), bytes: PagedBytes::default(), field_ends: PagedList::default(), row_ends: PagedList::default(), pending: None, byte_offset: 0, complete: false, failed: false })
    }
    pub fn is_ready(&self) -> bool { self.complete }
    pub fn position(&self) -> usize { self.parser.position() }
    pub fn bytes(&self) -> Option<&PagedBytes<CLIPBOARD_TEXT_MAX_BYTES>> { self.complete.then_some(&self.bytes) }
    pub fn field_ends(&self) -> Option<&PagedList<usize, MAX_CELLS>> { self.complete.then_some(&self.field_ends) }
    pub fn row_ends(&self) -> Option<&PagedList<usize, MAX_CELLS>> { self.complete.then_some(&self.row_ends) }

    /// 📏️ Quotes the next parser, byte, field or row publication action.
    pub fn demand(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if self.failed { return Err(ValueError::invariant("clipboard rows require retirement after refusal")); }
        if self.complete { return Ok((Default::default(), 0)); }
        match self.pending {
            None => Ok((RetirementDemand { copy_bytes: size_of::<TabSeparatedActions>() + size_of::<Option<TabSeparatedAction>>(), depth: 1, ..Default::default() }, 1)),
            Some(TabSeparatedAction::Text(_)) => with_pending(quote(self.bytes.retained_bytes())?),
            Some(TabSeparatedAction::FieldEnd) => with_pending(quote(&self.field_ends)?),
            Some(TabSeparatedAction::RowEnd) => with_pending(quote(&self.row_ends)?),
            Some(TabSeparatedAction::Ready) => Err(ValueError::invariant("ready clipboard action remained pending")),
        }
    }

    /// 🪙️ Advances exactly one funded parser action, page reservation or owner placement.
    pub fn step(&mut self, text: &str, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, PagedClipboardFailure> {
        let boundary = effect.performed_boundary();
        let result = (|| {
            if !self.parser.matches_source(text) { return Err(PagedClipboardFailure::Clipboard(invalid("clipboard text source changed"), Default::default())); }
            let (demand, work) = self.demand().map_err(PagedClipboardFailure::Retained)?;
            if self.complete { return Ok(RetainedCloneStep::Complete(Default::default())); }
            if !admits(effect.grant(), demand) || effect.remaining_work_units().map_err(PagedClipboardFailure::Retained)? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
            match self.pending {
                None => {
                    if !effect.performed(1).map_err(PagedClipboardFailure::Retained)? { return Err(PagedClipboardFailure::Retained(ValueError::literal(ValueRefusalKind::WorkLimit, "clipboard grammar exceeded its work grant"))); }
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                    match self.parser.next(text, 1) {
                        Ok(Some(TabSeparatedAction::Ready)) => self.complete = true,
                        Ok(action) => self.pending = action,
                        Err(error) => { self.failed = true; return Err(PagedClipboardFailure::Clipboard(invalid(error), progress)); }
                    }
                    Ok(if self.complete { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
                },
                Some(TabSeparatedAction::Text(character)) => {
                    let mut encoded = [0; 4];
                    let bytes = character.encode_utf8(&mut encoded).as_bytes();
                    let mut byte = Some(bytes[self.byte_offset]);
                    let step = place(self.bytes.retained_bytes_mut(), &mut byte, effect).map_err(PagedClipboardFailure::Retained)?;
                    if byte.is_none() { self.byte_offset += 1; if self.byte_offset == bytes.len() { self.byte_offset = 0; self.pending = None; } return Ok(published(step)); }
                    Ok(step)
                },
                Some(TabSeparatedAction::FieldEnd) => {
                    let mut end = Some(self.bytes.len());
                    let step = place(&mut self.field_ends, &mut end, effect).map_err(PagedClipboardFailure::Retained)?;
                    if end.is_none() { self.pending = None; return Ok(published(step)); }
                    Ok(step)
                },
                Some(TabSeparatedAction::RowEnd) => {
                    let mut end = Some(self.field_ends.len());
                    let step = place(&mut self.row_ends, &mut end, effect).map_err(PagedClipboardFailure::Retained)?;
                    if end.is_none() { self.pending = None; return Ok(published(step)); }
                    Ok(step)
                },
                Some(TabSeparatedAction::Ready) => unreachable!(),
            }
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(boundary).expect("clipboard row work receipt") }
    }
}

