//! 📤️ The retained carrier and the operation’s bounded download queue share one Source.

use super::carrier::CadBrepCarrierRetirement;
use semio_framework_job::{InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{ByteReadSource, RetirementDemand, ValueError};
use semio_plugin::{Fault, app::{ArtifactDownloadOutput, ArtifactOutputChunks, OriginalDownloadPages}};

fn size_fault() -> Fault { Fault::from("cad.export.brep-download-size") }
fn memory_fault() -> Fault { Fault::from("cad.export.brep-download-memory") }
fn source_fault() -> Fault { Fault::from("cad.export.brep-download-source") }

/// 🧺️ Holds the exact verified original carrier through publication or paid cancellation.
pub struct CadBrepDownload {
    carrier: CadBrepCarrierRetirement,
    pages: OriginalDownloadPages,
    source: OriginalSourceBinding,
    length: usize,
}

impl CadBrepDownload {
    /// 📥️ Receives the carrier after its caller pays the structural transfer.
    pub fn new(carrier: CadBrepCarrierRetirement, cx: &StepContext<'_>) -> Result<Self, (Fault, CadBrepCarrierRetirement)> {
        let length = match carrier.view(cx) {
            Ok(Some(view)) => view.byte_len(),
            _ => return Err((source_fault(), carrier)),
        };
        Ok(Self { carrier, pages: OriginalDownloadPages::new("geometry.sbrep", "application/octet-stream", size_fault, memory_fault), source: OriginalSourceBinding::borrow(cx), length })
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.source.matches(cx) { return Err(source_fault().into()); }
        Ok(())
    }

    /// 📥️ Accepts only an operation queue large enough for the exact carrier.
    pub fn receive(&mut self, queue: &mut Option<ArtifactOutputChunks>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if queue.as_ref().is_some_and(|queue| queue.maximum() < self.length) { return Err(size_fault().into()); }
        self.pages.receive(queue, cx)
    }

    /// 📏️ Quotes the next bounded copy, page push, seal or terminal metadata operation.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> { self.pages.demand(self.pages.copied() == self.length) }

    /// ⏭️ Copies at most one paid page action from the captured carrier, then seals and publishes.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<Option<ArtifactDownloadOutput>, OriginalTurnFailure> {
        self.validate(cx)?;
        if cx.is_cancelled() || cx.should_yield() { return Ok(None); }
        if self.pages.is_sealed() { return self.pages.publish(cx); }
        let view = self.carrier.view(cx).map_err(|_| source_fault())?.ok_or_else(source_fault)?;
        if view.byte_len() != self.length { return Err(source_fault().into()); }
        let offset = self.pages.copied();
        let length = self.length;
        let mut copied = 0;
        self.pages.write(offset == length, cx, |page| {
            copied = view.read_bytes(offset, page);
            if copied == 0 && offset < length { return Err((source_fault(), 0)); }
            Ok(copied)
        })?;
        if self.pages.copied() > self.length { return Err(source_fault().into()); }
        Ok(None)
    }

    /// 📥️ Places a completed output directly in its caller's original retained slot.
    pub fn advance_into(&mut self, output: &mut Option<ArtifactDownloadOutput>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() { return Err(ValueError::invariant("the BRep download recipient is occupied").into()); }
        if let Some(download) = self.advance(cx)? { *output = Some(download); return Ok(true); }
        Ok(false)
    }

    /// 📏️ Quotes the next still-owned output or carrier retirement action.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.pages.terminal_is_empty() { self.pages.close_demand(body) } else { self.carrier.close_demand(body) }
    }

    /// ♻️ Returns the unfinished queue and original carrier under the same Source.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.validate(cx)?;
        let step = if !self.pages.terminal_is_empty() {
            self.pages.close_step(cx)?
        } else {
            self.carrier.close(cx.retained_grant().maximum_copy_bytes, cx)?
        };
        Ok(match step {
            InteractiveJobCloseStep::Complete { progress } if !self.terminal_is_empty() => InteractiveJobCloseStep::Pending { progress },
            other => other,
        })
    }

    /// 📭️ Both the page producer and the source backing have finished paid retirement.
    pub fn terminal_is_empty(&self) -> bool { self.pages.terminal_is_empty() && self.carrier.terminal_is_empty() }
}
