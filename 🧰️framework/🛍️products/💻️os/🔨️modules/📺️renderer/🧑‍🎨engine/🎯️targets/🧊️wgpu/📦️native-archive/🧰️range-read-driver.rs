//! 🧰️ Drives one funded physical action at a time for an authorized native range.

use crate::range_collector::NativeRangeCollector;
use crate::range_handback::NativeRangeHandback;
use crate::range_source_probe::{NativeRangeSourceProbe, NativeRangeSourceState};
use crate::verified_blob::NativeBlobVerification;
use semio_framework_blob_folder::{BlobAddress, BlobError, ExactBlobFile};
use semio_framework_replication_mutation::ByteReference;
use semio_framework_value::retained_clone::OriginalSourceTurnIdentity;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::{
    OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep,
    RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError,
};
use std::mem::size_of;

type Quote = (RetirementDemand, u64);
type Work = Result<RetainedCloneProgress, ValueError>;

/// 🚦️ Reports what the native caller can fund on its next turn.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeRangeReadAction {
    AdmitProbe,
    Open,
    AdmitVerifier,
    Verify,
    Collect,
    RetireBlob,
    RetireProbe,
    Complete,
    Unavailable,
    Terminal,
}

/// 🧷️ Keeps the frontier, descriptor and verifier in stable, independently closable slots.
pub struct NativeRangeReadDriver {
    source: Option<OriginalSourceTurnIdentity>,
    count: usize,
    frontier_committed: bool,
    cancelled: bool,
    collector: ControlledRetirement<NativeRangeCollector>,
    probe: ControlledRetirement<NativeRangeSourceProbe>,
    blob: ControlledRetirement<NativeBlobVerification>,
}

#[derive(Clone, Copy)]
enum CloseTarget { Blob, Probe, Collector }

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }

fn with_control((mut demand, work): Quote, bytes: usize) -> Quote {
    demand.copy_bytes += bytes;
    (demand, work + bytes as u64)
}

fn paid_control(effect: &mut RetainedAllocationEffect<'_>, quote: Quote, bytes: usize) -> Result<bool, ValueError> {
    let (demand, work) = with_control(quote, bytes);
    Ok(effect.funds(demand, work)? && effect.performed(bytes as u64)?)
}

fn cancellation_quote() -> Quote {
    let bytes = size_of::<bool>();
    (RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, bytes as u64)
}

fn close_quote<T: semio_framework_value::retirement::RetireOwned>(
    owner: &ControlledRetirement<T>, body: usize,
) -> Result<Quote, ValueError> {
    Ok((owner.next_demand(body)?, owner.next_computational_work(body)?))
}

impl NativeRangeReadDriver {
    /// 🪑️ Provides empty owner slots before any range or descriptor is retained.
    pub fn empty() -> Self {
        Self {
            source: None, count: 0, frontier_committed: false, cancelled: false,
            collector: ControlledRetirement::empty(),
            probe: ControlledRetirement::empty(),
            blob: ControlledRetirement::empty(),
        }
    }

    /// 📏️ Quotes the fixed frontier birth and the driver's scope control.
    pub fn admission_quote() -> Quote {
        with_control(NativeRangeCollector::admission_quote(), size_of::<Option<OriginalSourceTurnIdentity>>() + size_of::<usize>())
    }

    /// 🌱️ Admits the exact authorized file interval and captured source count into the caller's resident slots.
    pub fn admit(
        &mut self, file: ByteReference, from: u64, to: u64, count: usize,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Work {
        if self.source.is_some() { return Err(invalid("native range driver is already used")); }
        let source = effect.work_source_turn().ok_or_else(|| invalid("native range driver has no original Source"))?;
        let controls = size_of::<Option<OriginalSourceTurnIdentity>>() + size_of::<usize>();
        if !paid_control(effect, NativeRangeCollector::admission_quote(), controls)? { return Ok(Default::default()); }
        let slot = self.collector.original_slot_mut().ok_or_else(|| invalid("native range collector slot is retiring"))?;
        let mut progress = NativeRangeCollector::admit(file, from, to, slot, effect)?;
        if slot.is_some() {
            self.source = Some(source);
            self.count = count;
            progress.copied_bytes += controls;
        }
        Ok(progress)
    }

    /// ⏭️ Names the next action without opening a file or taking custody.
    pub fn action(&self) -> NativeRangeReadAction {
        use NativeRangeReadAction::*;
        if self.cancelled { return Terminal; }
        let Some(collector) = self.collector.original() else { return Terminal; };
        if self.frontier_committed {
            if !self.blob.terminal_is_empty() { return RetireBlob; }
            if !self.probe.terminal_is_empty() { return RetireProbe; }
        }
        if collector.ready_bytes().is_some() { return Complete; }
        if let Some(blob) = self.blob.original() {
            return if blob.verified().is_some() { Collect } else { Verify };
        }
        if let Some(probe) = self.probe.original() {
            return match probe.state() {
                NativeRangeSourceState::Probe => Open,
                NativeRangeSourceState::Admit => AdmitVerifier,
                NativeRangeSourceState::Exhausted => Unavailable,
                NativeRangeSourceState::HandedOff => Terminal,
            };
        }
        AdmitProbe
    }

    /// 📏️ Quotes one business step. Descriptor retirement uses a close grant.
    pub fn work_quote(&self) -> Result<Option<Quote>, ValueError> {
        use NativeRangeReadAction::*;
        let quote = match self.action() {
            AdmitProbe => with_control(NativeRangeSourceProbe::admission_quote(), size_of::<bool>()),
            Open => NativeRangeSourceProbe::open_quote(),
            AdmitVerifier => NativeRangeSourceProbe::verifier_quote(),
            Verify => self.blob.original().ok_or_else(|| invalid("native range verifier is absent"))?.next_quote(),
            Collect => {
                let collector = self.collector.original().ok_or_else(|| invalid("native range collector is absent"))?;
                let blob = self.blob.original().ok_or_else(|| invalid("native range verifier is absent"))?;
                with_control(collector.next_quote(blob)?, size_of::<bool>())
            }
            RetireBlob | RetireProbe | Complete | Unavailable | Terminal => return Ok(None),
        };
        Ok(Some(quote))
    }

    pub(crate) fn original_source(&self) -> Option<OriginalSourceTurnIdentity> { self.source }

    fn check(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if self.source.is_none() || self.source != effect.work_source_turn() {
            return Err(invalid("native range driver Source changed"));
        }
        Ok(())
    }

    /// 👣️ Advances one admitted business action without scanning or reading another source.
    pub fn work_step(
        &mut self, live: impl Fn() -> bool,
        open: impl FnOnce(usize, &BlobAddress, usize) -> Result<Option<ExactBlobFile>, BlobError>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Work {
        use NativeRangeReadAction::*;
        self.check(effect)?;
        if self.cancelled || !live() { return Ok(Default::default()); }
        let action = self.action();
        let collector = self.collector.original_mut().ok_or_else(|| invalid("native range collector is absent"))?;
        match action {
            AdmitProbe => {
                let quote = NativeRangeSourceProbe::admission_quote();
                if !paid_control(effect, quote, size_of::<bool>())? { return Ok(Default::default()); }
                let slot = self.probe.original_slot_mut().ok_or_else(|| invalid("native range probe slot is retiring"))?;
                let mut progress = NativeRangeSourceProbe::admit(collector, self.count, slot, effect)?;
                if slot.is_some() {
                    self.frontier_committed = false;
                    progress.copied_bytes += size_of::<bool>();
                }
                Ok(progress)
            }
            Open => self.probe.original_mut().ok_or_else(|| invalid("native range probe is absent"))?
                .open_next(collector, live, open, effect),
            AdmitVerifier => {
                let slot = self.blob.original_slot_mut().ok_or_else(|| invalid("native range verifier slot is retiring"))?;
                self.probe.original_mut().ok_or_else(|| invalid("native range probe is absent"))?
                    .admit_verifier(collector, live, slot, effect)
            }
            Verify => self.blob.original_mut().ok_or_else(|| invalid("native range verifier is absent"))?.step(effect),
            Collect => {
                let blob = self.blob.original().ok_or_else(|| invalid("native range verifier is absent"))?;
                if !paid_control(effect, collector.next_quote(blob)?, size_of::<bool>())? { return Ok(Default::default()); }
                let (committed, mut progress) = collector.step_with_frontier(blob, effect)?;
                if committed {
                    self.frontier_committed = true;
                    progress.copied_bytes += size_of::<bool>();
                }
                Ok(progress)
            }
            RetireBlob | RetireProbe | Complete | Unavailable | Terminal => Err(invalid("native range has no business action")),
        }
    }

    fn close_target(&self, cancelled: bool) -> Option<CloseTarget> {
        match (cancelled || self.cancelled, self.action()) {
            (false, NativeRangeReadAction::RetireBlob) => Some(CloseTarget::Blob),
            (false, NativeRangeReadAction::RetireProbe) => Some(CloseTarget::Probe),
            (true, _) if !self.blob.terminal_is_empty() => Some(CloseTarget::Blob),
            (true, _) if !self.probe.terminal_is_empty() => Some(CloseTarget::Probe),
            (true, _) if !self.collector.terminal_is_empty() => Some(CloseTarget::Collector),
            _ => None,
        }
    }

    /// 📏️ Quotes one existing owner close using the caller's separate retirement reserve.
    pub fn retirement_quote(&self, body: usize, cancelled: bool) -> Result<Option<Quote>, ValueError> {
        if cancelled && !self.cancelled && !self.collector.terminal_is_empty() { return Ok(Some(cancellation_quote())); }
        match self.close_target(cancelled) {
            Some(CloseTarget::Blob) => close_quote(&self.blob, body).map(Some),
            Some(CloseTarget::Probe) => close_quote(&self.probe, body).map(Some),
            Some(CloseTarget::Collector) => close_quote(&self.collector, body).map(Some),
            None => Ok(None),
        }
    }

    /// ♻️ Returns one owner under its original Source. Cancellation also closes the unfinished frontier.
    pub fn retire_step(&mut self, body: usize, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if let Err(error) = self.check(effect) {
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { work: 0, result: Err(error.into()) });
        }
        if cancelled && !self.cancelled && !self.collector.terminal_is_empty() {
            let (demand, work) = cancellation_quote();
            let funded = effect.funds(demand, work).and_then(|funded| if funded { effect.performed(work) } else { Ok(false) });
            let turn = match funded {
                Ok(true) => {
                    self.cancelled = true;
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
                    RetainedWorkOutcome { work: u128::from(work), result: Ok(RetainedCloneStep::Progress(progress)) }
                }
                Ok(false) => RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Progress(Default::default())) },
                Err(error) => RetainedWorkOutcome { work: 0, result: Err(error.into()) },
            };
            return RetainedWorkPoll::Complete(turn);
        }
        match self.close_target(cancelled) {
            Some(CloseTarget::Blob) => self.blob.step(body, effect),
            Some(CloseTarget::Probe) => self.probe.step(body, effect),
            Some(CloseTarget::Collector) => self.collector.step(body, effect),
            None => RetainedWorkPoll::Complete(RetainedWorkOutcome { work: 0, result: Ok(RetainedCloneStep::Complete(Default::default())) }),
        }
    }

    /// 🔒️ Moves a complete collector only after its physical owners have returned.
    pub fn take_handback(
        &mut self, live: impl FnOnce() -> bool, handback: &mut Option<NativeRangeHandback>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Work {
        self.check(effect)?;
        if !live() { return Ok(Default::default()); }
        if self.action() != NativeRangeReadAction::Complete { return Err(invalid("native range read is not complete")); }
        let slot = self.collector.original_slot_mut().ok_or_else(|| invalid("native range collector slot is retiring"))?;
        NativeRangeHandback::admit(slot, handback, effect)
    }
}

#[cfg(test)]
#[path = "🧪️range-read-driver.rs"]
mod tests;
