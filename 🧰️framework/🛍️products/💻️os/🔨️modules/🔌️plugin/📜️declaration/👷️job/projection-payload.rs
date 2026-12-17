//! 📦️ Paid bounded transfer from the original snapshot Pack pages into a retained job result.
use super::*;
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, close_original_effect_step, receive_original_retained_work};
use semio_framework_value::{RetirementPollExit, ValueRefusalKind};
use semio_framework_job_payload::RetainedJobPayload;
use std::mem::size_of;

const CHUNK: usize = 256;
/// 📦️ The original Pack output retained by this transfer.
pub type SnapshotPack = store::os_store::serialization::OriginalSnapshotPackOutput;

fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, "projection result transfer changed its original source or closure authority") }

/// 🧳️ Owns the Pack pages until a retained commit payload has been built and both owners close.
/// The enclosing job must keep this owner at the same address from its first turn through close.
pub struct ProjectionPayloadTransfer {
    source: Option<SnapshotPack>,
    builder: RetainedPayloadBuilder,
    binding: Option<OriginalSourceBinding>,
    location: Option<usize>,
    buffer: [u8; CHUNK],
    length: usize,
    written: usize,
    offset: usize,
    delivered: bool,
    closing: bool,
}

impl ProjectionPayloadTransfer {
    /// 📏️ Quotes the inline owner and its source transfer before admission.
    pub fn admission_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self>() + size_of::<Option<SnapshotPack>>(), depth: 1, ..Default::default() }
    }

    /// 🎟️ Moves the exact Pack owner only when the caller funds its retained transfer.
    pub fn admit(source: &mut Option<SnapshotPack>, grant: RetainedCloneGrant) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        if source.is_none() { return Err(invalid()); }
        let demand = Self::admission_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(None); }
        let owner = Self { source: source.take(), builder: RetainedPayloadBuilder::new(JobPayloadStream::CommitOutput), binding: None, location: None, buffer: [0; CHUNK], length: 0, written: 0, offset: 0, delivered: false, closing: false };
        Ok(Some((owner, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    fn validate(&mut self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        let location = self as *const Self as usize;
        let binding = OriginalSourceBinding::borrow(cx);
        if self.location.is_some_and(|original| original != location) || self.binding.is_some_and(|original| original != binding) || self.source.is_none() { return Err(invalid()); }
        self.location = Some(location);
        self.binding = Some(binding);
        Ok(())
    }

    /// ⏭️ Copies at most one fixed chunk or advances one original payload frontier per turn.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing || self.delivered { return Err(invalid().into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if !self.builder.is_initialized() {
            let turn = self.builder.advance_initialization(cx);
            receive_original_retained_work(cx, turn)?;
            return Ok(false);
        }
        if self.written < self.length {
            let turn = self.builder.append_original(cx, &self.buffer[..self.length], &mut self.written);
            receive_original_retained_work(cx, turn)?;
            if self.written == self.length { self.length = 0; self.written = 0; }
            return Ok(false);
        }
        let bytes = self.source.as_ref().ok_or_else(invalid)?.bytes().retained_bytes();
        if self.offset < bytes.len() {
            let grant = cx.retained_grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes == 0 { return Ok(false); }
            let mut copied = 0;
            let mut failure = None;
            let limit = CHUNK.min(grant.maximum_copy_bytes);
            while copied < limit && self.offset < bytes.len() && !cx.should_yield() {
                match bytes.next_get_depth_demand(self.offset) {
                    Ok(depth) if depth <= grant.maximum_depth => {},
                    Ok(_) => break,
                    Err(error) => { failure = Some(ValueError::from(error)); break; }
                }
                match bytes.get_source_work_demand(self.offset) {
                    Ok(work) if work <= cx.fuel_remaining() => {},
                    Ok(_) if copied > 0 || !cx.fuel_turn_untouched() => break,
                    Ok(_) => { failure = Some(ValueError::literal(ValueRefusalKind::WorkLimit, "projection page lookup exceeds one original turn")); break; }
                    Err(error) => { failure = Some(ValueError::from(error)); break; }
                }
                let turn = bytes.get_source_step(self.offset, cx.fuel_remaining());
                cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));
                let byte = match turn.result {
                    Ok(Some(byte)) => byte,
                    Ok(None) => break,
                    Err(error) => { failure = Some(ValueError::from(error)); break; }
                };
                self.buffer[copied] = *byte;
                self.offset += 1;
                copied += 1;
            }
            if copied > 0 {
                self.length = copied;
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() })?;
            }
            if let Some(error) = failure { return Err(error.into()); }
            return Ok(false);
        }
        if self.builder.published().is_none() {
            let turn = self.builder.seal(cx);
            receive_original_retained_work(cx, turn)?;
        }
        Ok(self.builder.published().is_some())
    }

    /// 📬️ Borrows the sealed job payload while this transfer retains its original source.
    pub fn published(&self) -> Option<&RetainedJobPayload> { self.builder.published() }

    /// 🫴️ Transfers the sealed payload after its scheduler outcome has been consumed.
    pub(crate) fn take_finished(&mut self, cx: &mut StepContext<'_>, output: &mut Option<RetainedJobPayload>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing || self.delivered || output.is_some() { return Err(invalid().into()); }
        if cx.retained_grant().maximum_copy_bytes < size_of::<bool>() { return Ok(false); }
        let mut grant = cx.retained_grant();
        grant.maximum_copy_bytes -= size_of::<bool>();
        let mut turn = self.builder.take_finished(output, grant);
        if output.is_some() {
            self.delivered = true;
            if let Ok(RetainedCloneStep::Progress(progress) | RetainedCloneStep::Complete(progress)) = &mut turn.result { progress.copied_bytes += size_of::<bool>(); }
        }
        receive_original_retained_work(cx, turn)?;
        Ok(output.is_some())
    }

    /// 🛑️ Cancels production and begins paid retirement of the payload pages.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 📭️ Reports that the payload and original Pack have both left this owner.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.source.is_none() && self.builder.terminal_is_empty() }

    /// 📏️ Quotes the next payload retirement or original Pack handoff.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if !self.builder.terminal_is_empty() { return self.builder.retirement_demands(); }
        if self.source.is_some() { return Ok(RetirementDemand { copy_bytes: size_of::<Option<SnapshotPack>>() + size_of::<usize>() * 3 + size_of::<bool>(), depth: 1, ..Default::default() }); }
        Ok(RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() })
    }

    /// ♻️ Returns one payload owner turn, then transfers the original Pack to its caller for retirement.
    pub fn close(&mut self, cx: &mut StepContext<'_>, output: &mut Option<SnapshotPack>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Err(invalid().into()); }
        if self.source.is_none() && self.builder.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        self.validate(cx)?;
        if output.is_some() { return Err(invalid().into()); }
        if !self.builder.terminal_is_empty() {
            let demand = self.builder.retirement_demands()?;
            return close_original_effect_step(cx, demand, |effect| semio_framework_value::RetainedWorkPoll::Complete(self.builder.close_step(effect)));
        }
        let demand = RetirementDemand { copy_bytes: size_of::<Option<SnapshotPack>>() + size_of::<usize>() * 3 + size_of::<bool>(), depth: 1, ..Default::default() };
        close_original_effect_step(cx, demand, |effect| {
            let result = (|| -> Result<RetainedCloneStep, RetirementPollExit> {
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                *output = self.source.take();
                self.length = 0; self.written = 0; self.offset = 0; self.binding = None; self.location = None; self.delivered = false;
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
            })();
            RetirementPollExit::settle(effect, result)
        })
    }
}

impl Drop for ProjectionPayloadTransfer {
    fn drop(&mut self) { assert!(std::thread::panicking() || (self.source.is_none() && self.builder.terminal_is_empty()), "projection payload transfer requires paid closure"); }
}
