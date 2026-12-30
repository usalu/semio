//! 📄️ The pages of one download: the job's original output queue, one page in work, then the file name and type.

use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError, retirement::controlled::ControlledRetirement};
use semio_framework::Fault;
use crate::{ArtifactDownloadOutput, ArtifactOutputChunks, ARTIFACT_OUTPUT_METADATA_BYTES};
use std::mem::size_of;

const PAGE: usize = ArtifactOutputChunks::CHUNK_BYTES;

#[derive(semio_framework_value::RetireOwned, Default)]
struct Output { chunks: Option<ArtifactOutputChunks>, page: Option<Vec<u8>>, filename: String, mime: String }

/// 📤️ Fills, seals and hands over the output queue the retained job was admitted with.
pub struct OriginalDownloadPages {
    output: ControlledRetirement<Output>,
    name: &'static str,
    mime: &'static str,
    size_fault: fn() -> Fault,
    memory_fault: fn() -> Fault,
    copied: usize,
    sealed: bool,
    complete: bool,
}

fn closed() -> ValueError { ValueError::invariant("the download pages are retiring") }

impl OriginalDownloadPages {
    pub fn new(name: &'static str, mime: &'static str, size_fault: fn() -> Fault, memory_fault: fn() -> Fault) -> Self {
        Self { output: ControlledRetirement::retain(Output::default()), name, mime, size_fault, memory_fault, copied: 0, sealed: false, complete: false }
    }

    pub fn is_sealed(&self) -> bool { self.sealed }
    pub fn is_complete(&self) -> bool { self.complete }
    /// 📏️ Returns the number of source bytes accepted into the original pages.
    pub fn copied(&self) -> usize { self.copied }

    /// 📥️ Takes the job's original queue once.
    pub fn receive(&mut self, original: &mut Option<ArtifactOutputChunks>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?;
        let output = self.output.original_mut().ok_or_else(closed)?;
        if output.chunks.is_some() || self.complete { return Ok(true); }
        if original.is_none() { return Err(ValueError::invariant("the download output queue is absent").into()); }
        if !cx.charge_retained_item(2 * size_of::<Option<ArtifactOutputChunks>>(), 0, 0)? { return Ok(false); }
        output.chunks = original.take();
        Ok(true)
    }

    fn metadata_demand(&self) -> RetirementDemand {
        let Some(output) = self.output.original() else { return RetirementDemand::default(); };
        let (copy_bytes, capacity_bytes) = if output.filename.is_empty() {
            (self.name.len() + size_of::<ArtifactDownloadOutput>(), self.name.len())
        } else if output.mime.is_empty() {
            (self.mime.len(), self.mime.len())
        } else {
            (2 * size_of::<Option<ArtifactOutputChunks>>(), 0)
        };
        RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() }
    }

    fn page_ready(output: &Output, written: bool) -> bool {
        output.page.as_ref().is_some_and(|page| page.len() == PAGE || written && !page.is_empty())
    }

    /// 📏️ Quotes the next push, seal, page or copy; `written` says that the source has no more bytes.
    pub fn demand(&self, written: bool) -> Result<RetirementDemand, ValueError> {
        if self.sealed { return Ok(self.metadata_demand()); }
        let output = self.output.original().ok_or_else(closed)?;
        Ok(if Self::page_ready(output, written) {
            output.chunks.as_ref().and_then(ArtifactOutputChunks::next_original_push_demands).unwrap_or_else(ArtifactOutputChunks::original_push_demands)
        } else if written {
            ArtifactOutputChunks::original_seal_demands()
        } else if output.page.is_none() {
            RetirementDemand { capacity_bytes: PAGE, depth: 1, ..Default::default() }
        } else {
            RetirementDemand { copy_bytes: 1 + size_of::<usize>(), depth: 1, ..Default::default() }
        })
    }

    /// ⏭️ Performs one paid push, seal, page allocation or fill.
    pub fn write(&mut self, written: bool, cx: &mut StepContext<'_>, fill: impl FnOnce(&mut [u8]) -> Result<usize, (Fault, usize)>) -> Result<(), OriginalTurnFailure> {
        if self.sealed || !cx.retained_work_can_enter(self.demand(written)?) { return Ok(()); }
        let output = self.output.original_mut().ok_or_else(closed)?;
        let ready = Self::page_ready(output, written);
        let chunks = output.chunks.as_ref().ok_or_else(|| ValueError::invariant("the download output queue is absent"))?;
        if ready {
            if chunks.bytes() + output.page.as_ref().map_or(0, Vec::len) > chunks.maximum() { return Err((self.size_fault)().into()); }
            chunks.push_original(&mut output.page, None, cx)?;
        } else if written {
            self.sealed = chunks.seal_original(cx)?;
        } else if let Some(page) = output.page.as_mut() {
            let start = page.len();
            let room = (PAGE - start).min(cx.retained_grant().maximum_copy_bytes.saturating_sub(size_of::<usize>()));
            if room == 0 || !cx.charge_work_unit() { return Ok(()); }
            page.resize(start + room, 0);
            let (filled, fault) = match fill(&mut page[start..]) { Ok(filled) => (filled, None), Err((fault, filled)) => (filled, Some(fault)) };
            if filled > room { return Err(ValueError::invariant("the download source exceeded its page").into()); }
            page.truncate(start + filled);
            let copied_bytes = if filled == 0 { 0 } else {
                self.copied = self.copied.checked_add(filled).ok_or_else(|| ValueError::invariant("the download byte position overflowed"))?;
                filled + size_of::<usize>()
            };
            let progress = RetainedCloneProgress { copied_items: usize::from(filled != 0 || fault.is_none()), copied_bytes, ..Default::default() };
            let receipt = if progress.copied_items == 0 { Ok(()) } else { cx.consume_retained(progress) };
            if let Some(fault) = fault {
                return Err(OriginalTurnFailure { effects: progress, primary: fault.into(), receipt_refusal: receipt.err(), context_refusal: None, work_refusal: None });
            }
            if let Err(error) = receipt {
                let mut failure = OriginalTurnFailure::from(error);
                failure.effects = progress;
                return Err(failure);
            }
        } else if cx.charge_work_unit() {
            let mut page = Vec::new();
            page.try_reserve_exact(PAGE).map_err(|_| (self.memory_fault)())?;
            let progress = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: page.capacity(), ..Default::default() };
            output.page = Some(page);
            if let Err(error) = cx.consume_retained(progress) {
                let mut failure = OriginalTurnFailure::from(error);
                failure.effects = progress;
                return Err(failure);
            }
        }
        Ok(())
    }

    /// 📏️ Quotes the next step of copying one finished text.
    pub fn text_demand(&self, text: &[u8]) -> Result<RetirementDemand, ValueError> { self.demand(self.copied == text.len()) }

    /// 📋️ Copies one finished text page by page and seals the queue behind it.
    pub fn write_text(&mut self, text: &[u8], cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let rest = text.get(self.copied..).ok_or_else(|| ValueError::invariant("the downloaded text changed"))?;
        self.write(rest.is_empty(), cx, |page| {
            let filled = rest.len().min(page.len());
            page[..filled].copy_from_slice(&rest[..filled]);
            Ok(filled)
        })
    }

    /// 📬️ Names the sealed queue and hands it over for publication.
    pub fn publish(&mut self, cx: &mut StepContext<'_>) -> Result<Option<ArtifactDownloadOutput>, OriginalTurnFailure> {
        if self.complete || !self.sealed { return Err(ValueError::invariant("the download is unsealed or already published").into()); }
        if self.name.is_empty() || self.mime.is_empty() || self.name.len() > ARTIFACT_OUTPUT_METADATA_BYTES || self.mime.len() > ARTIFACT_OUTPUT_METADATA_BYTES {
            return Err(ValueError::invariant("the download metadata exceeds its bound").into());
        }
        let demand = self.metadata_demand();
        let output = self.output.original_mut().ok_or_else(closed)?;
        if output.filename.is_empty() || output.mime.is_empty() {
            if !cx.retained_work_can_enter(demand) || !cx.charge_work_unit() { return Ok(None); }
            let first = output.filename.is_empty();
            let (slot, text) = if first { (&mut output.filename, self.name) } else { (&mut output.mime, self.mime) };
            slot.try_reserve_exact(text.len()).map_err(|_| (self.memory_fault)())?;
            slot.push_str(text);
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: text.len() + if first { size_of::<ArtifactDownloadOutput>() } else { 0 }, retained_capacity_bytes: slot.capacity(), ..Default::default() };
            if let Err(error) = cx.consume_retained(progress) {
                let mut failure = OriginalTurnFailure::from(error);
                failure.effects = progress;
                return Err(failure);
            }
            return Ok(None);
        }
        if output.chunks.is_none() || !cx.charge_retained_item(2 * size_of::<Option<ArtifactOutputChunks>>(), 0, 0)? { return Ok(None); }
        let chunks = output.chunks.take().ok_or_else(closed)?;
        let download = ArtifactDownloadOutput::new(std::mem::take(&mut output.filename), std::mem::take(&mut output.mime), None, chunks)?;
        self.complete = true;
        Ok(Some(download))
    }

    pub fn terminal_is_empty(&self) -> bool { self.output.terminal_is_empty() }
    pub fn close_demand(&self, bytes: usize) -> Result<RetirementDemand, ValueError> { self.output.selected_demand(bytes) }

    /// 🧹️ Retires one page, name or queue that was not handed over.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let demand = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
        semio_framework_job::close_original_effect_step(cx, demand, |effect| self.output.step(effect.grant().maximum_copy_bytes, effect))
    }
}

#[cfg(test)]
#[path = "🧪️prepared-download/🦀️.rs"]
mod tests;
