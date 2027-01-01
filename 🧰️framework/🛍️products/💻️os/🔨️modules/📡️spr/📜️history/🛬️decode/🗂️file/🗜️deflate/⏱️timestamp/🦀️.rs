//! ⏱️ Retained timestamp text from an authenticated compressed History payload.
use super::{compressed_identity::IdentityStep, metadata, permits, semantic_sources::HistorySemanticSources, RetainedHistoryDeflatePayload};
use protocol::codec::{OriginalWireSourceIdentity, RetainedWireByteSource, RetainedWireFieldDecode};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::ManuallyDrop;

pub(super) struct CompressedTimestamp {
    original: OriginalWireSourceIdentity,
    payload: OriginalWireSourceIdentity,
    range: (usize, usize),
    previous_epoch: Option<i64>,
    text_limit: usize,
    end: Option<usize>,
    field: ManuallyDrop<Option<RetainedWireFieldDecode>>,
    receipt: Option<(RetainedCloneGrant, RetainedCloneProgress)>,
    closing: bool,
    closed: bool,
}

impl CompressedTimestamp {
    pub(super) fn new<S: RetainedWireByteSource + ?Sized>(sources: &HistorySemanticSources<'_, S>, range: (usize, usize), text_limit: usize, previous_epoch: Option<i64>) -> Option<Self> {
        let (original, payload) = sources.sources()?;
        let payload = payload.original_source_identity();
        if range.0 >= range.1 || range.1 > payload.extent { return None; }
        Some(Self { original: original.original_source_identity(), payload, range, previous_epoch, text_limit, end: None, field: ManuallyDrop::new(None), receipt: None, closing: false, closed: false })
    }

    fn fault() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "compressed History timestamp is invalid") }

    fn payload<'a, S: RetainedWireByteSource + ?Sized>(&self, sources: &HistorySemanticSources<'a, S>) -> Result<&'a RetainedHistoryDeflatePayload, ValueError> {
        let (original, payload) = sources.sources().ok_or_else(Self::fault)?;
        if original.original_source_identity() != self.original || payload.original_source_identity() != self.payload { return Err(Self::fault()); }
        Ok(payload)
    }

    fn find_end(&self, payload: &RetainedHistoryDeflatePayload) -> Result<usize, ValueError> {
        let tag = payload.byte_at(self.range.0).ok_or_else(Self::fault)?;
        let mut position = self.range.0 + 1;
        let mut value = 0u64;
        for shift in (0..70).step_by(7) {
            let byte = payload.byte_at(position).filter(|_| position < self.range.1).ok_or_else(Self::fault)?;
            position += 1;
            if shift == 63 && byte > 1 { return Err(Self::fault()); }
            value |= u64::from(byte & 127) << shift;
            if byte & 128 == 0 {
                if tag != 0 { return Ok(position); }
                let length = usize::try_from(value).map_err(|_| Self::fault())?;
                return position.checked_add(length).filter(|end| *end <= self.range.1).ok_or_else(Self::fault);
            }
        }
        Err(Self::fault())
    }

    fn record(&mut self, grant: RetainedCloneGrant, progress: RetainedCloneProgress) -> Result<(), ValueError> {
        self.receipt = Some((grant, progress));
        if !progress.fits(grant) { return Err(ValueError::invariant("compressed timestamp exceeded its grant").with_retained_progress(progress)); }
        Ok(())
    }

    pub(super) fn demands<S: RetainedWireByteSource + ?Sized>(&self, sources: &HistorySemanticSources<'_, S>, copy: usize) -> Result<RetirementDemand, ValueError> {
        let payload = self.payload(sources)?;
        if self.closed || self.receipt.is_some() { return Ok(Default::default()); }
        let Some(field) = self.field.as_ref() else { return Ok(RetirementDemand { depth: 1, ..Default::default() }); };
        if field.terminal_is_empty() { return Ok(RetirementDemand { depth: 1, ..Default::default() }); }
        let mut demand = if self.closing { field.close_demands() } else { field.demands(payload, copy)? };
        demand.depth = demand.depth.checked_add(1).ok_or_else(Self::fault)?;
        Ok(demand)
    }

    pub(super) fn step<S: RetainedWireByteSource + ?Sized>(&mut self, sources: &HistorySemanticSources<'_, S>, effect: &mut RetainedAllocationEffect<'_>) -> Result<IdentityStep, ValueError> {
        let grant = effect.grant();
        if self.closing || self.closed || self.receipt.is_some() || !permits(grant, self.demands(sources, grant.maximum_copy_bytes)?) { return Ok(IdentityStep::Blocked); }
        if self.is_ready() { return Ok(IdentityStep::Ready); }
        let payload = self.payload(sources)?;
        let Some(field) = self.field.as_mut() else {
            if !effect.performed(64)? { return Ok(IdentityStep::Blocked); }
            let end = self.find_end(payload)?;
            let field = RetainedWireFieldDecode::new_timestamp(payload, (self.range.0, end), self.previous_epoch)?;
            let too_large = field.output_bytes() > self.text_limit;
            self.end = Some(end);
            *self.field = Some(field);
            self.record(grant, metadata())?;
            if too_large {
                self.cancel();
                return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "compressed timestamp exceeds its text limit").with_retained_progress(metadata()));
            }
            return Ok(IdentityStep::Progress);
        };
        if !effect.performed(1)? { return Ok(IdentityStep::Blocked); }
        let child = RetainedCloneGrant { maximum_depth: grant.maximum_depth - 1, ..grant };
        let result = field.advance(payload, child);
        let receipt = field.take_receipt();
        if let Some((_, progress)) = receipt { self.record(grant, progress)?; }
        result?;
        Ok(if self.receipt.is_some() { IdentityStep::Progress } else { IdentityStep::Blocked })
    }

    pub(super) fn is_ready(&self) -> bool {
        !self.closing && !self.closed && self.receipt.is_none() && self.field.as_ref().is_some_and(RetainedWireFieldDecode::is_ready)
    }

    pub(super) fn consumed_end(&self) -> Option<usize> { self.end }
    pub(super) fn take_receipt(&mut self) -> Option<(RetainedCloneGrant, RetainedCloneProgress)> { self.receipt.take() }

    pub(super) fn take_ready_into<S: RetainedWireByteSource + ?Sized>(&mut self, sources: &HistorySemanticSources<'_, S>, recipient: &mut Option<String>, grant: RetainedCloneGrant) -> Result<IdentityStep, ValueError> {
        if !self.is_ready() || recipient.is_some() || !permits(grant, self.demands(sources, grant.maximum_copy_bytes)?) { return Ok(IdentityStep::Blocked); }
        let field = self.field.as_mut().expect("ready timestamp owns its original field");
        let result = field.take_text_into(recipient, RetainedCloneGrant { maximum_depth: grant.maximum_depth - 1, ..grant });
        if let Some((_, progress)) = field.take_receipt() {
            self.record(grant, progress)?;
            self.closing = true;
        }
        result?;
        Ok(if self.receipt.is_some() { IdentityStep::Progress } else { IdentityStep::Blocked })
    }

    pub(super) fn cancel(&mut self) {
        self.closing = true;
        if let Some(field) = self.field.as_mut() { field.cancel(); }
    }

    pub(super) fn close_step<S: RetainedWireByteSource + ?Sized>(&mut self, sources: &HistorySemanticSources<'_, S>, effect:&mut RetainedAllocationEffect<'_>) -> Result<IdentityStep, ValueError> {
        if self.closed { return Ok(IdentityStep::Closed); }
        let grant = effect.grant();
        if !self.closing || self.receipt.is_some() || !permits(grant, self.demands(sources, grant.maximum_copy_bytes)?) { return Ok(IdentityStep::Blocked); }
        if let Some(field) = self.field.as_mut().filter(|field| !field.terminal_is_empty()) {
            let result = field.close_step(&mut effect.nested(RetainedCloneGrant { maximum_depth: grant.maximum_depth - 1, ..grant }));
            if let Some((_, progress)) = field.take_receipt() { self.record(grant, progress)?; }
            result?;
            return Ok(if self.receipt.is_some() { IdentityStep::Progress } else { IdentityStep::Blocked });
        }
        if !effect.performed(1)? { return Ok(IdentityStep::Blocked); }
        drop(self.field.take());
        self.closed = true;
        self.record(grant, metadata())?;
        Ok(IdentityStep::Closed)
    }

    pub(super) fn terminal_is_empty(&self) -> bool { self.closed && self.field.is_none() && self.receipt.is_none() }
}

impl Drop for CompressedTimestamp {
    fn drop(&mut self) {
        assert!(self.terminal_is_empty() || std::thread::panicking(), "compressed timestamp abandoned field custody");
        if self.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.field); } }
    }
}
