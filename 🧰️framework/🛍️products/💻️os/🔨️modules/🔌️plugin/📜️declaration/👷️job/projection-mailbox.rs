//! 📬️ A retained projection result lends contiguous bounded pages to its mounted owner.
use super::*;
use semio_framework_job_payload::RetainedJobPayload;
use semio_framework_value::{RetainedAllocationEffect, RetainedWorkOutcome};
use std::mem::size_of;

/// 📄️ One page turn reports completion separately from the end of the complete capture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProjectionMailboxPageStep { pub complete: bool, pub terminal: bool }

#[derive(Clone, Copy)]
struct PendingPage { offset: usize, maximum: u32, buffer: usize, length: usize }

/// 🧳️ Owns the original payload until every page is acknowledged and paid close finishes.
pub struct ProjectionCaptureMailbox {
    operation: u64,
    receipt: [u8; 32],
    payload: Option<RetainedJobPayload>,
    cursor: usize,
    page: usize,
    page_offset: usize,
    pending: Option<PendingPage>,
    terminal_delivered: bool,
    closing: bool,
}

fn invalid() -> ValueError { ValueError::invariant("projection mailbox changed its original payload or page sequence") }

impl ProjectionCaptureMailbox {
    /// 📏️ Quotes the fixed receiving owner and original payload transfer.
    pub fn admission_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self>() + size_of::<Option<RetainedJobPayload>>(), depth: 1, ..Default::default() }
    }

    /// 🎟️ Takes the completed original payload only after the caller funds its transfer.
    pub fn admit(operation: u64, receipt: [u8; 32], payload: &mut Option<RetainedJobPayload>, grant: RetainedCloneGrant) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        if payload.is_none() { return Err(invalid()); }
        let demand = Self::admission_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(None); }
        Ok(Some((Self { operation, receipt, payload: payload.take(), cursor: 0, page: 0, page_offset: 0, pending: None, terminal_delivered: false, closing: false }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 🪪️ Borrows the exact host receipt and total without copying retained payload pages.
    pub fn identity(&self) -> Option<(u64, &[u8; 32], usize)> { self.payload.as_ref().map(|payload| (self.operation, &self.receipt, payload.len())) }

    /// 📬️ Reports that every byte was handed to a complete contiguous page receiver.
    pub fn fully_read(&self) -> bool { !self.closing && self.pending.is_none() && self.terminal_delivered && self.payload.as_ref().is_some_and(|payload| self.cursor == payload.len()) }

    /// 📤️ Copies at most one original page span into a preadmitted receiving vector.
    pub fn read_page(&mut self, operation: u64, offset: u64, maximum_bytes: u32, output: &mut Vec<u8>, effect: &mut RetainedAllocationEffect<'_>) -> Result<(ProjectionMailboxPageStep, RetainedCloneProgress), ValueError> {
        if self.closing || operation != self.operation || maximum_bytes == 0 || maximum_bytes > 65_536 { return Err(invalid()); }
        let offset = usize::try_from(offset).map_err(|_| invalid())?;
        let maximum = maximum_bytes as usize;
        match self.pending {
            Some(pending) if pending.offset == offset && pending.maximum == maximum_bytes && pending.buffer == output.as_ptr() as usize && pending.length == output.len() => {},
            None if output.is_empty() => {},
            _ => return Err(invalid()),
        }
        if output.len() > maximum || offset.checked_add(output.len()) != Some(self.cursor) { return Err(invalid()); }
        let payload = self.payload.as_ref().ok_or_else(invalid)?;
        let total = payload.len();
        if self.cursor > total { return Err(invalid()); }
        if self.cursor == total {
            if self.terminal_delivered { return Ok((ProjectionMailboxPageStep { complete: true, terminal: true }, Default::default())); }
            let demand = RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() };
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok((ProjectionMailboxPageStep::default(), Default::default())); }
            self.terminal_delivered = true;
            return Ok((ProjectionMailboxPageStep { complete: true, terminal: true }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }));
        }
        if output.len() == maximum { return Ok((ProjectionMailboxPageStep { complete: true, terminal: false }, Default::default())); }
        if output.capacity() == 0 { return Err(invalid()); }
        let page = payload.page(self.page).ok_or_else(invalid)?;
        let available = page.get(self.page_offset..).ok_or_else(invalid)?;
        let overhead = size_of::<Option<PendingPage>>() + 3 * size_of::<usize>() + size_of::<bool>();
        if available.is_empty() {
            let demand = RetirementDemand { copy_bytes: overhead, depth: 1, ..Default::default() };
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok((ProjectionMailboxPageStep::default(), Default::default())); }
            self.page += 1; self.page_offset = 0;
            self.pending = Some(PendingPage { offset, maximum: maximum_bytes, buffer: output.as_ptr() as usize, length: output.len() });
            return Ok((ProjectionMailboxPageStep::default(), RetainedCloneProgress { copied_items: 1, copied_bytes: overhead, ..Default::default() }));
        }
        let count = available.len().min(maximum - output.len()).min(effect.grant().maximum_copy_bytes.saturating_sub(overhead));
        if output.capacity().saturating_sub(output.len()) < count { return Err(invalid()); }
        let demand = RetirementDemand { copy_bytes: count + overhead, depth: 1, ..Default::default() };
        if count == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok((ProjectionMailboxPageStep::default(), Default::default())); }
        output.extend_from_slice(&available[..count]);
        self.cursor += count; self.page_offset += count;
        if self.page_offset == page.len() { self.page += 1; self.page_offset = 0; }
        let complete = output.len() == maximum || self.cursor == total;
        if self.cursor == total { self.terminal_delivered = true; }
        self.pending = if complete { None } else { Some(PendingPage { offset, maximum: maximum_bytes, buffer: output.as_ptr() as usize, length: output.len() }) };
        Ok((ProjectionMailboxPageStep { complete, terminal: self.cursor == total }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 🛑️ Prevents new reads while the original payload is returned.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 📏️ Quotes the next page, ledger or terminal slot return.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        match self.payload.as_ref() {
            Some(payload) if !payload.terminal_is_empty() => payload.retirement_demands(),
            Some(_) => Ok(RetirementDemand { copy_bytes: size_of::<Option<RetainedJobPayload>>() + size_of::<Option<PendingPage>>(), depth: 1, ..Default::default() }),
            None => Ok(Default::default()),
        }
    }

    /// ♻️ Returns one original page, ledger or terminal header under the caller's effect.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        if !self.closing { return RetainedWorkOutcome { result: Err(invalid()), work: 0 }; }
        let Some(payload) = self.payload.as_mut() else { return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(Default::default())), work: 0 }; };
        if !payload.terminal_is_empty() { return payload.close_step(effect); }
        let demand = match self.close_demand() { Ok(demand) => demand, Err(error) => return RetainedWorkOutcome { result: Err(error), work: 0 } };
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) { return RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 }; }
        match effect.performed(1) {
            Ok(true) => { self.payload = None; self.pending = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 } }
            Ok(false) => RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 },
            Err(error) => RetainedWorkOutcome { result: Err(error), work: 0 },
        }
    }

    /// 📭️ Reports that no original payload remains.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.payload.is_none() }
}

impl Drop for ProjectionCaptureMailbox {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "projection mailbox requires funded payload return"); }
}

