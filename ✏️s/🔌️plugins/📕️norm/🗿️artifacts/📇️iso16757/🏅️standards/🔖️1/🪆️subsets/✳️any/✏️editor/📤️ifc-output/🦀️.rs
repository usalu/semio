//! 📤 Original host output for a completed ISO 16757 IFC projection.

use crate::ifc_source::IfcSnapshotSource;
use crate::store::os_store::snapshot_read::SnapshotRead;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{OriginalRetirementPoll, RetainedAllocationEffect, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::RetainedCloneProgress, retirement::controlled::ControlledRetirement};
use semio_plugin::app::{ArtifactDownloadOutput, ArtifactOutputChunks};
use semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_5::IfcOutputCursor;
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use std::mem::size_of;

/// 📦 Result of one original output handoff step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IfcOutputStep { Pending, Progress, Ready }

#[derive(semio_framework_value::RetireOwned)]
struct IfcOutputOwners {
    records: Vec<String>,
    chunks: Option<ArtifactOutputChunks>,
    page: Option<Vec<u8>>,
}

/// 📤 A completed export staged through the host's segmented original output.
pub struct IfcOutputHandoff {
    owners: ControlledRetirement<IfcOutputOwners>,
    record: usize,
    offset: usize,
    sealed: bool,
    failed: bool,
    closing: bool,
}

impl IfcOutputHandoff {
    /// 🌱 Retains a cursor that only a completed IFC export can produce.
    pub fn new(cursor: IfcOutputCursor) -> Result<Self, (ValueError, IfcOutputCursor)> {
        let records = match cursor.into_records() {
            Ok(records) => records,
            Err(cursor) => return Err((ValueError::literal(ValueRefusalKind::InvalidValue, "IFC output cursor has already advanced"), cursor)),
        };
        let owner = IfcOutputOwners { records, chunks: None, page: None };
        let owners = ControlledRetirement::new(owner).unwrap_or_else(|_| unreachable!("IFC output fields support controlled retirement"));
        Ok(Self { owners, record: 0, offset: 0, sealed: false, failed: false, closing: false })
    }

    /// 🛑 Begins controlled retirement without discarding original output allocations.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 📏 Quotes the next selected output retirement step.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.owners.next_demand(body) }

    /// ⛽ Quotes the selected output retirement work.
    pub fn close_work(&self, body: usize) -> Result<u64, ValueError> { self.owners.next_computational_work(body) }

    /// 🧹 Advances output retirement under the host's admitted effect.
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll { self.closing = true; self.owners.step(body, effect) }

    /// 🎛️ Exposes the original retirement cursor for host-controlled child operations.
    pub fn retirement_mut(&mut self) -> &mut dyn semio_framework_value::ErasedSnapshotRetirement { self.closing = true; &mut self.owners }

    /// ✅ Reports when the output owner has been fully retired.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.owners.terminal_is_empty() }

    fn check(&mut self, source: &IfcSnapshotSource, read: &SnapshotRead<Iso16757Snapshot>, generation: u64, revision: [u8; 32], cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.closing || self.failed || cx.is_cancelled() || !source.authority_matches(read, generation, revision) {
            self.failed = true;
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "IFC export cancelled or source authority changed").into());
        }
        Ok(())
    }

    /// ⏭️ Funds and performs one page birth, bounded copy, original push or seal.
    pub fn step(&mut self, source: &IfcSnapshotSource, read: &SnapshotRead<Iso16757Snapshot>, generation: u64, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<IfcOutputStep, OriginalTurnFailure> {
        self.check(source, read, generation, revision, cx)?;
        self.step_authorized(cx)
    }

    fn step_authorized(&mut self, cx: &mut StepContext<'_>) -> Result<IfcOutputStep, OriginalTurnFailure> {
        if self.sealed { return Ok(IfcOutputStep::Ready); }
        if cx.should_yield() { return Ok(IfcOutputStep::Pending); }
        let owners = self.owners.original_mut().expect("live IFC output owner");
        if owners.chunks.is_none() {
            let admitted = ArtifactOutputChunks::original_birth_admit(ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES, &mut owners.chunks, cx)?;
            return Ok(if admitted { IfcOutputStep::Progress } else { IfcOutputStep::Pending });
        }
        if owners.page.as_ref().is_some_and(|page| page.len() == ArtifactOutputChunks::CHUNK_BYTES || self.record == owners.records.len() && !page.is_empty()) {
            let pushed = owners.chunks.as_ref().expect("IFC output chunks").push_original(&mut owners.page, None, cx)?;
            return Ok(if pushed { IfcOutputStep::Progress } else { IfcOutputStep::Pending });
        }
        if self.record == owners.records.len() {
            let sealed = owners.chunks.as_ref().expect("IFC output chunks").seal_original(cx)?;
            if sealed { self.sealed = true; }
            return Ok(if sealed { IfcOutputStep::Ready } else { IfcOutputStep::Pending });
        }
        if owners.page.is_none() {
            cx.original_source_parent()?;
            let demand = RetirementDemand { copy_bytes: size_of::<Vec<u8>>(), capacity_bytes: ArtifactOutputChunks::CHUNK_BYTES, depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) { return Ok(IfcOutputStep::Pending); }
            let mut page = Vec::new();
            page.try_reserve_exact(demand.capacity_bytes).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "IFC output page allocation refused"))?;
            let capacity = page.capacity();
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })?;
            cx.consume_fuel(1);
            owners.page = Some(page);
            return Ok(IfcOutputStep::Progress);
        }
        cx.original_source_parent()?;
        let page = owners.page.as_mut().expect("IFC output page");
        let available = (ArtifactOutputChunks::CHUNK_BYTES - page.len()).min(cx.retained_grant().maximum_copy_bytes);
        if available == 0 { return Ok(IfcOutputStep::Pending); }
        let bytes = owners.records[self.record].as_bytes();
        let count = available.min(bytes.len() - self.offset);
        let end = self.offset + count;
        let demand = RetirementDemand { copy_bytes: count, depth: 1, ..Default::default() };
        if !cx.retained_work_can_enter(demand) { return Ok(IfcOutputStep::Pending); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: count, ..Default::default() })?;
        cx.consume_fuel(1);
        page.extend_from_slice(&bytes[self.offset..end]);
        self.offset = end;
        if end == bytes.len() { self.record += 1; self.offset = 0; }
        Ok(IfcOutputStep::Progress)
    }

    /// 📥 Publishes only sealed output while the original source authority still matches.
    pub fn publish(&mut self, source: &IfcSnapshotSource, read: &SnapshotRead<Iso16757Snapshot>, generation: u64, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<Option<ArtifactDownloadOutput>, OriginalTurnFailure> {
        self.check(source, read, generation, revision, cx)?;
        self.publish_authorized(cx)
    }

    fn publish_authorized(&mut self, cx: &mut StepContext<'_>) -> Result<Option<ArtifactDownloadOutput>, OriginalTurnFailure> {
        let owners = self.owners.original_mut().expect("live IFC output owner");
        if !self.sealed || owners.chunks.is_none() { return Ok(None); }
        cx.original_source_parent()?;
        let filename = "catalogue.ifc";
        let mime = "application/x-step";
        let bytes = filename.len() + mime.len();
        let demand = RetirementDemand { copy_bytes: size_of::<ArtifactDownloadOutput>() + bytes, capacity_bytes: bytes, depth: 1, ..Default::default() };
        if cx.should_yield() || !cx.retained_work_can_enter(demand) { return Ok(None); }
        let mut name = String::new();
        let mut media = String::new();
        name.try_reserve_exact(filename.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "IFC filename allocation refused"))?;
        media.try_reserve_exact(mime.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "IFC MIME allocation refused"))?;
        name.push_str(filename);
        media.push_str(mime);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: name.capacity() + media.capacity(), ..Default::default() })?;
        cx.consume_fuel(1);
        let download = ArtifactDownloadOutput::new(name, media, None, owners.chunks.take().expect("sealed IFC output"))?;
        Ok(Some(download))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
