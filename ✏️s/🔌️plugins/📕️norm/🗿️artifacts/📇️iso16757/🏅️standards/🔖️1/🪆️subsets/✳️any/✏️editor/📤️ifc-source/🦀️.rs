//! 📸 IFC catalogue access through a host-owned immutable snapshot read.

use semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_5::{IfcCatalogueSource, IfcExportJob};
use semio_s_artifact_norm_iso16757_model::{Iso16757Snapshot, part_1::Catalogue};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{ArtifactOwnedValueRetirementFactory, ErasedSnapshotRetirement, OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retirement::controlled::ControlledRetirement};
use std::sync::Arc;
use crate::store::os_store::snapshot_read::{self, CapturedSnapshotSource, SnapshotRead};

/// 📸 A captured source lease whose retirement follows the host protocol.
#[derive(semio_framework_value::RetireOwned)]
pub struct IfcSnapshotSource {
    source: Option<CapturedSnapshotSource<Iso16757Snapshot>>,
    closing: Option<Box<dyn ErasedSnapshotRetirement>>,
}

impl IfcSnapshotSource {
    /// 🌱 Takes a source already admitted by the host with its original retirement issuer.
    pub fn new(source: CapturedSnapshotSource<Iso16757Snapshot>) -> Self {
        Self { source: Some(source), closing: None }
    }

    /// 🧭 Verifies that a live host read names this exact source and current authority.
    pub fn authority_matches(&self, read: &SnapshotRead<Iso16757Snapshot>, generation: u64, revision: [u8; 32]) -> bool {
        self.source.as_ref().is_some_and(|source| std::ptr::eq(source.get(), read.get()) && read.commit_authority_matches(generation, revision))
    }

    /// 📏 Quotes the next source retirement step.
    pub fn close_demands(&self, maximum_copy_bytes: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(closing) = &self.closing {
            snapshot_read::artifact_retirement_box_demands(closing, maximum_copy_bytes)
        } else {
            snapshot_read::artifact_retirement_owned_birth_demands(&self.source)
        }
    }

    /// 🧹 Advances source retirement using the host's admitted effect.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome {
        if self.closing.is_some() {
            snapshot_read::artifact_retirement_box_close_step(&mut self.closing, effect.grant().maximum_copy_bytes, effect)
        } else {
            snapshot_read::artifact_retirement_admit_owned(&mut self.source, &mut self.closing, effect)
        }
    }

    /// 🎛️ Gives the host access to an active retirement ticket when original control is required.
    pub fn closing_mut(&mut self) -> &mut Option<Box<dyn ErasedSnapshotRetirement>> { &mut self.closing }

    /// ✅ Reports when the captured read and retirement state have both been released.
    pub fn terminal_is_empty(&self) -> bool { self.source.is_none() && self.closing.is_none() }
}

impl IfcCatalogueSource for IfcSnapshotSource {
    fn catalogue(&self) -> &Catalogue {
        &self.source.as_ref().expect("live IFC snapshot source").get().catalogue
    }
}

/// 📬 Outcome of one host-funded IFC serialization turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IfcOriginalByteStep { Pending, Progress, Complete }

/// 🧵 An IFC producer retained in the framework's controlled retirement owner.
pub struct IfcRetainedExport {
    job: ControlledRetirement<IfcExportJob<IfcSnapshotSource>>,
    closing: bool,
}

impl IfcRetainedExport {
    /// 🌱 Retains an owned job without losing it if retirement support is unavailable.
    pub fn new(job: IfcExportJob<IfcSnapshotSource>) -> Result<Self, (ValueError, IfcExportJob<IfcSnapshotSource>)> {
        ControlledRetirement::new(job).map(|job| Self { job, closing: false })
    }

    /// ✍️ Borrows the live producer before retirement begins.
    pub fn job_mut(&mut self) -> Option<&mut IfcExportJob<IfcSnapshotSource>> {
        if self.closing { None } else { self.job.original_mut() }
    }

    /// ⏭️ Funds one allocation-free serializer unit into a private byte slot.
    pub fn step_serialization_original(&mut self, authority: &SnapshotRead<Iso16757Snapshot>, generation: u64, revision: [u8; 32], output: &mut Option<u8>, cx: &mut StepContext<'_>) -> Result<IfcOriginalByteStep, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.closing || cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "IFC serializer is cancelled or closing").into()); }
        if output.is_some() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "IFC byte output slot is occupied").into()); }
        let job = self.job.original_mut().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "IFC job is closing"))?;
        let matches = |job: &IfcExportJob<IfcSnapshotSource>| job.source().is_some_and(|source| source.authority_matches(authority, generation, revision));
        if !matches(job) { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "IFC source authority changed").into()); }
        let demand = RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() };
        if cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(IfcOriginalByteStep::Pending); }
        if !job.is_streaming() {
            job.begin_streaming().map_err(|_| ValueError::literal(ValueRefusalKind::InvalidValue, "IFC serializer is not ready"))?;
            cx.consume_fuel(1);
            return Ok(IfcOriginalByteStep::Progress);
        }
        let progress = job.stream_step().map_err(|_| ValueError::literal(ValueRefusalKind::InvalidValue, "IFC serialization refused"))?;
        *output = progress.byte;
        if output.is_some() { cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() })?; }
        cx.consume_fuel(1);
        if !matches(job) { *output = None; return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "IFC authority changed during serialization").into()); }
        Ok(if progress.complete { IfcOriginalByteStep::Complete } else { IfcOriginalByteStep::Progress })
    }

    /// 🛑 Begins the retirement of the original job and its captured source.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 📏 Quotes the next selected producer retirement step.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.job.next_demand(body) }

    /// ⛽ Quotes the selected producer retirement work.
    pub fn close_work(&self, body: usize) -> Result<u64, ValueError> { self.job.next_computational_work(body) }

    /// 🧹 Advances retirement under the host's admitted effect.
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        self.closing = true;
        self.job.step(body, effect)
    }

    /// 🎛️ Exposes the original retirement cursor for host-controlled child operations.
    pub fn retirement_mut(&mut self) -> &mut dyn ErasedSnapshotRetirement {
        self.closing = true;
        &mut self.job
    }

    /// ✅ Reports when the job and its captured source are fully retired.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.job.terminal_is_empty() }
}

/// 🪪 A separate authority read retained until it can be returned through its installed issuer.
pub struct IfcAuthorityRead {
    read: Option<SnapshotRead<Iso16757Snapshot>>,
    retirement: ControlledRetirement<CapturedSnapshotSource<Iso16757Snapshot>>,
    closing: bool,
}

impl IfcAuthorityRead {
    /// 🌱 Takes a host-issued authority read without cloning its snapshot.
    pub fn new(read: SnapshotRead<Iso16757Snapshot>) -> Self {
        Self { read: Some(read), retirement: ControlledRetirement::empty(), closing: false }
    }

    /// 👁️ Borrows the live authority only before retirement starts.
    pub fn read(&self) -> Option<&SnapshotRead<Iso16757Snapshot>> {
        if self.closing { None } else { self.read.as_ref() }
    }

    /// 📏 Quotes the captured-source admission or the next retirement step.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.read.is_some() { Ok(CapturedSnapshotSource::<Iso16757Snapshot>::constructor_demand()) } else { self.retirement.next_demand(body) }
    }

    /// ⛽ Quotes captured-source admission or selected retirement work.
    pub fn close_work(&self, body: usize) -> Result<u64, ValueError> {
        if self.read.is_some() { Ok(CapturedSnapshotSource::constructor_work_demand(&self.read)) } else { self.retirement.next_computational_work(body) }
    }

    /// 🧹 Admits the read with its issuer, then drives its controlled retirement.
    pub fn close_step(&mut self, body: usize, factory: &Arc<dyn ArtifactOwnedValueRetirementFactory<Iso16757Snapshot>>, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        self.closing = true;
        if self.read.is_none() { return self.retirement.step(body, effect); }
        let turn = CapturedSnapshotSource::admit(&mut self.read, factory, effect);
        let result = turn.result.map(|admitted| match admitted {
            Some((source, progress)) => {
                self.retirement = ControlledRetirement::retain(source);
                RetainedCloneStep::Progress(progress)
            }
            None => RetainedCloneStep::Progress(Default::default()),
        }).map_err(OriginalRetirementFailure::from_primary);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: turn.work })
    }

    /// 🎛️ Exposes an admitted retirement cursor for host-controlled child operations.
    pub fn retirement_mut(&mut self) -> Option<&mut dyn ErasedSnapshotRetirement> {
        self.closing = true;
        if self.read.is_some() { None } else { Some(&mut self.retirement) }
    }

    /// ✅ Reports when the authority read and its issuer are fully retired.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.read.is_none() && self.retirement.terminal_is_empty() }
}
