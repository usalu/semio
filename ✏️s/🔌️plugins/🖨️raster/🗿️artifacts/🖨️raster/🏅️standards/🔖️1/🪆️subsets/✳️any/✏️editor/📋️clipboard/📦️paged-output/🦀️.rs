//! 📦️ A bounded paged byte owner for compressed clipboard output.
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, paged::PagedBytes, retained_clone::retained_clone_grant_admits, retirement::controlled::ControlledRetirement};

const MAX_COMPRESSED_BYTES: usize = 8 * 1024 * 1024;

/// 🧱️ Every page and copied byte stays in the original retained owner until paid close.
pub struct ClipboardPages {
    pages: ControlledRetirement<PagedBytes<MAX_COMPRESSED_BYTES>>,
    maximum: usize,
    closing: bool,
}

impl ClipboardPages {
    pub fn new(maximum: usize) -> Self {
        Self { pages: ControlledRetirement::retain(PagedBytes::default()), maximum: maximum.min(MAX_COMPRESSED_BYTES), closing: false }
    }

    pub fn len(&self) -> Result<usize, ValueError> {
        Ok(self.pages.original().ok_or_else(|| ValueError::invariant("clipboard pages are absent"))?.len())
    }

    pub fn append_demands(&self) -> Result<RetirementDemand, ValueError> {
        let pages = self.pages.original().filter(|_| !self.closing).ok_or_else(|| ValueError::invariant("clipboard pages are closed"))?;
        if pages.len() >= self.maximum { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "compressed clipboard exceeds its output limit")); }
        if pages.cold_free_slots() == 0 { return pages.byte_backing_demand(); }
        Ok(RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() })
    }

    pub fn append(&mut self, byte: u8, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), ValueError> {
        let demand = self.append_demands()?;
        let grant = effect.grant();
        if !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? == 0 {
            return Ok((false, RetainedCloneProgress::default()));
        }
        let pages = self.pages.original_mut().expect("clipboard pages were checked");
        if !effect.performed(1)? { return Ok((false, RetainedCloneProgress::default())); }
        if pages.cold_free_slots() == 0 {
            return Ok((false, pages.reserve_byte_backing(grant)?));
        }
        pages.push_reserved_byte(byte)?;
        Ok((true, RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() }))
    }

    pub fn read_demands(&self, index: usize) -> Result<RetirementDemand, ValueError> {
        let pages = self.pages.original().filter(|_| !self.closing).ok_or_else(|| ValueError::invariant("clipboard pages are closed"))?;
        let depth = pages.retained_bytes().next_get_depth_demand(index).map_err(ValueError::from)?;
        Ok(RetirementDemand { copy_bytes: 1, depth, ..Default::default() })
    }

    pub fn read(&self, index: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<u8>, ValueError> {
        let demand = self.read_demands(index)?;
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(None); }
        let pages = self.pages.original().expect("clipboard pages were checked");
        let work = pages.retained_bytes().get_source_work_demand(index).map_err(ValueError::from)?;
        if effect.remaining_work_units()? < work { return Ok(None); }
        let turn = pages.retained_bytes().get_source_step(index, work);
        let value = turn.result.map_err(ValueError::from)?.copied();
        if !effect.performed(u64::try_from(turn.work).map_err(|_| ValueError::invariant("clipboard page lookup work overflow"))?)? {
            return Err(ValueError::invariant("clipboard page lookup exceeded its work grant"));
        }
        Ok(value)
    }

    pub fn cancel(&mut self) { self.closing = true; }

    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.pages.next_demand(body) }

    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.closing {
            return semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome {
                work: 0, result: Err(ValueError::invariant("clipboard page close requires cancellation").into()),
            });
        }
        self.pages.step(body, effect)
    }

    pub fn terminal_is_empty(&self) -> bool { self.closing && self.pages.terminal_is_empty() }
}

impl Drop for ClipboardPages {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "clipboard pages require funded retirement");
    }
}
