//! 🧰️ Runs native range stages through the caller's existing Source and retirement effects.

use crate::range_handback::NativeRangeHandback;
use crate::range_read_driver::{NativeRangeReadAction, NativeRangeReadDriver};
use crate::range_recipient::{NativeRangeCompletedBody, NativeRangeRecipient};
use semio_framework_blob_folder::{BlobAddress, BlobError, ExactBlobFile};
use semio_framework_job::{close_original_source_effect_step, receive_original_retained_work, OriginalTurnFailure, StepContext};
use semio_framework_replication_mutation::{parse_byte_file_url, ByteReference, ByteTreeReader};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::{
    OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep,
    RetainedWorkOutcome, RetirementDemand, ValueError,
};

type Quote = (RetirementDemand, u64);
type Turn = Result<NativeRangeJobStep, OriginalTurnFailure>;

/// 🎯️ The exact retained file and bounded interval carried by a native range operation.
#[derive(Clone, Copy)]
pub struct NativeRangeReadRequest { file: ByteReference, from: u64, to: u64 }

impl NativeRangeReadRequest {
    /// 🔗️ Parses the canonical retained URL and validates the whole requested extent.
    pub fn from_url(url: &str, from: u64, length: u32) -> Option<Self> {
        let file = parse_byte_file_url(url)?;
        let to = from.checked_add(u64::from(length))?;
        let geometry = ByteTreeReader::bounded_range_io_demand(&file, from, to).ok()?;
        (geometry.output_bytes != 0).then_some(Self { file, from, to })
    }
}

/// 📚️ Provides the fixed captured source scope for one native range.
pub trait NativeRangeReadSources {
    /// 🔢️ Counts the scoped candidates, which are probed individually.
    fn source_count(&self) -> usize;
    /// 📂️ Opens the named exact descriptor from one captured candidate.
    fn open_exact_source(&self, index: usize, hash: &BlobAddress, extent: usize) -> Result<Option<ExactBlobFile>, BlobError>;
}

/// 🚦️ Reports what the I/O driver should schedule next on the same original caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeRangeJobStep {
    Waiting,
    Advanced,
    Retire,
    Ready,
    Unavailable,
    Cancelled,
    Empty,
}

/// 🧷️ Keeps the physical read, verified handback and resident body through their paid closure.
pub struct NativeRangeReadJob {
    terminating: bool,
    reader: NativeRangeReadDriver,
    handback: ControlledRetirement<NativeRangeHandback>,
    recipient: ControlledRetirement<NativeRangeRecipient>,
}

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }

fn work(
    cx: &mut StepContext<'_>, (demand, fuel): Quote,
    step: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError>,
) -> Turn {
    let grant = cx.retained_grant();
    if cx.should_yield() || cx.fuel_remaining() < fuel || !retained_clone_grant_admits(grant, demand) {
        return Ok(NativeRangeJobStep::Waiting);
    }
    let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| step(effect))?
        else { return Ok(NativeRangeJobStep::Waiting); };
    let settled = receive_original_retained_work(cx, RetainedWorkOutcome {
        result: result.map(RetainedCloneStep::Progress), work: performed,
    })?;
    let progress = settled.progress();
    Ok(if performed == 0 && progress == RetainedCloneProgress::default() {
        NativeRangeJobStep::Waiting
    } else {
        NativeRangeJobStep::Advanced
    })
}

fn retire(
    cx: &mut StepContext<'_>, (demand, fuel): Quote,
    step: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll,
) -> Turn {
    if cx.retirement_should_yield() || cx.fuel_remaining() < fuel
        || !retained_clone_grant_admits(cx.retained_grant(), demand) {
        return Ok(NativeRangeJobStep::Waiting);
    }
    let before = cx.original_work_units_spent();
    let closed = close_original_source_effect_step(cx, demand, step)?;
    Ok(if cx.original_work_units_spent() == before && closed.progress() == RetainedCloneProgress::default() {
        NativeRangeJobStep::Waiting
    } else {
        NativeRangeJobStep::Advanced
    })
}

fn close_owner<T: semio_framework_value::retirement::RetireOwned>(
    owner: &mut ControlledRetirement<T>, body: usize, cx: &mut StepContext<'_>,
) -> Turn {
    let quote = (owner.next_demand(body)?, owner.next_computational_work(body)?);
    retire(cx, quote, |effect| owner.step(body, effect))
}

impl NativeRangeReadJob {
    /// 🪑️ Provides empty resident slots to the owner of the actual native caller.
    pub fn empty() -> Self {
        Self {
            terminating: false,
            reader: NativeRangeReadDriver::empty(),
            handback: ControlledRetirement::empty(),
            recipient: ControlledRetirement::empty(),
        }
    }

    fn validate_source(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if self.reader.original_source().is_some_and(|source| Some(source) != cx.original_source_turn_identity()) {
            return Err(invalid("native range job Source changed"));
        }
        Ok(())
    }

    /// 🎫️ Admits a parsed request using only the captured source count.
    pub fn admit_request(
        &mut self, request: NativeRangeReadRequest, source_count: usize,
        live: impl Fn() -> bool, cx: &mut StepContext<'_>,
    ) -> Turn {
        self.admit(request.file, request.from, request.to, source_count, live, cx)
    }

    /// 🌱️ Admits one actor-authorized exact interval in a separately funded step.
    pub fn admit(
        &mut self, file: ByteReference, from: u64, to: u64, source_count: usize,
        live: impl Fn() -> bool, cx: &mut StepContext<'_>,
    ) -> Turn {
        self.validate_source(cx)?;
        if self.terminating || cx.is_cancelled() || !live() {
            self.terminating = true;
            return Ok(NativeRangeJobStep::Cancelled);
        }
        work(cx, NativeRangeReadDriver::admission_quote(), |effect| {
            if !live() { return Ok(Default::default()); }
            self.reader.admit(file, from, to, source_count, effect)
        })
    }

    /// ⏭️ Performs at most one funded read, transfer, reservation, copy or acknowledgement.
    pub fn advance(
        &mut self, live: impl Fn() -> bool,
        open: impl FnOnce(usize, &BlobAddress, usize) -> Result<Option<ExactBlobFile>, BlobError>,
        cx: &mut StepContext<'_>,
    ) -> Turn {
        use NativeRangeJobStep::*;
        self.validate_source(cx)?;
        if self.terminating || cx.is_cancelled() || !live() {
            self.terminating = true;
            return Ok(Cancelled);
        }
        match self.reader.action() {
            NativeRangeReadAction::RetireBlob | NativeRangeReadAction::RetireProbe => return Ok(Retire),
            NativeRangeReadAction::Unavailable => return Ok(Unavailable),
            NativeRangeReadAction::Complete => {
                let slot = self.handback.original_slot_mut().ok_or_else(|| invalid("native range handback is closing"))?;
                return work(cx, NativeRangeHandback::admission_quote(), |effect| self.reader.take_handback(live, slot, effect));
            }
            NativeRangeReadAction::Terminal => {}
            _ => {
                let quote = self.reader.work_quote()?.ok_or_else(|| invalid("native range read action is unquoted"))?;
                return work(cx, quote, |effect| self.reader.work_step(live, open, effect));
            }
        }
        let Some(handback) = self.handback.original_mut() else { return Ok(Empty); };
        let slot = self.recipient.original_slot_mut().ok_or_else(|| invalid("native range recipient is closing"))?;
        let Some(recipient) = slot.as_mut() else {
            return work(cx, NativeRangeRecipient::admission_quote(), |effect| {
                if !live() { return Ok(Default::default()); }
                NativeRangeRecipient::admit(handback, slot, effect)
            });
        };
        if recipient.locally_complete(handback) { return Ok(Ready); }
        if !recipient.is_reserved() {
            return work(cx, recipient.reserve_quote(), |effect| {
                if !live() { return Ok(Default::default()); }
                recipient.reserve(effect)
            });
        }
        work(cx, recipient.next_quote(handback)?, |effect| {
            if !live() { return Ok(Default::default()); }
            recipient.step(handback, effect)
        })
    }

    /// ♻️ Returns one retired read owner or, when terminating, the retained response and handback.
    pub fn close_step(&mut self, terminating: bool, cx: &mut StepContext<'_>) -> Turn {
        self.validate_source(cx)?;
        self.terminating |= terminating;
        let body = cx.retained_grant().maximum_copy_bytes;
        let terminating = self.terminating;
        if let Some(quote) = self.reader.retirement_quote(body, terminating)? {
            return retire(cx, quote, |effect| self.reader.retire_step(body, terminating, effect));
        }
        if !terminating { return Ok(NativeRangeJobStep::Empty); }
        if let Some(recipient) = self.recipient.original_mut().filter(|owner| !owner.terminal_is_empty()) {
            return retire(cx, recipient.retirement_quote(body)?, |effect| recipient.retire_step(body, effect));
        }
        if !self.recipient.terminal_is_empty() { return close_owner(&mut self.recipient, body, cx); }
        if !self.handback.terminal_is_empty() { return close_owner(&mut self.handback, body, cx); }
        Ok(NativeRangeJobStep::Empty)
    }

    /// 🧺️ Lends the completed resident owners only for a separately authorized transfer.
    pub fn with_completed_resident<T>(
        &mut self, run: impl FnOnce(&mut NativeRangeRecipient, &NativeRangeHandback) -> T,
    ) -> Option<T> {
        if self.terminating { return None; }
        let handback = self.handback.original()?;
        let recipient = self.recipient.original_mut()?;
        if !recipient.locally_complete(handback) { return None; }
        Some(run(recipient, handback))
    }

    /// 🔏️ Borrows completion without extracting bytes or passing publication authority.
    pub fn completed_body(&self) -> Option<NativeRangeCompletedBody<'_>> {
        if self.terminating { return None; }
        self.recipient.original()?.completed_body(self.handback.original()?)
    }
}

#[cfg(test)]
#[path = "🧪️range-read-job.rs"]
mod tests;
