//! 🪪 Funded IFC authority duplication and captured snapshot admission.

use crate::store::os_store::snapshot_read::{CapturedSnapshotSource, SnapshotRead};
use crate::ifc_source::{IfcAuthorityRead, IfcRetainedExport, IfcSnapshotSource};
use semio_framework_job::{OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_value::{ArtifactOwnedValueRetirementFactory, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::app::ArtifactOutputChunks;
use semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_5::IfcExportJob;
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use std::{mem::size_of, sync::Arc};

#[path = "📏️preflight.rs"]
mod preflight;
pub use preflight::{IfcCataloguePreflight, IfcPreflightStep};

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }

fn same_source(left: &SnapshotRead<Iso16757Snapshot>, right: &SnapshotRead<Iso16757Snapshot>) -> bool {
    std::ptr::eq(left.get(), right.get()) && left.lease_identity().zip(right.lease_identity()).is_some_and(|(left, right)| left.0 == right.0)
}

/// 👥 Duplicates the exact current read into caller custody after its original grant is admitted.
pub fn duplicate_authority(source: &SnapshotRead<Iso16757Snapshot>, authority: &mut Option<SnapshotRead<Iso16757Snapshot>>, generation: u64, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if cx.is_cancelled() || !source.commit_authority_matches(generation, revision) { return Err(invalid("IFC authority is cancelled or stale").into()); }
    if let Some(read) = authority.as_ref() {
        return if same_source(read, source) && read.commit_authority_matches(generation, revision) { Ok(true) } else { Err(invalid("IFC authority read differs from its source").into()) };
    }
    if cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(SnapshotRead::<Iso16757Snapshot>::duplicate_original_demands()) { return Ok(false); }
    let turn = source.duplicate_original(authority, cx.retained_grant());
    receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(RetainedCloneStep::Progress), work: turn.work })?;
    if authority.is_some() && !source.commit_authority_matches(generation, revision) { return Err(invalid("IFC authority changed during duplication").into()); }
    Ok(authority.is_some())
}

/// 📸 Captures the original read and its issuer, preserving custody on an unfunded turn.
pub fn capture_source(source: &mut Option<SnapshotRead<Iso16757Snapshot>>, authority: &SnapshotRead<Iso16757Snapshot>, output: &mut Option<CapturedSnapshotSource<Iso16757Snapshot>>, factory: &Arc<dyn ArtifactOwnedValueRetirementFactory<Iso16757Snapshot>>, generation: u64, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if cx.is_cancelled() || !authority.commit_authority_matches(generation, revision) { return Err(invalid("IFC authority is cancelled or stale").into()); }
    if output.is_some() { return Err(invalid("IFC captured source output is already occupied").into()); }
    let Some(read) = source.as_ref() else { return Err(invalid("IFC original snapshot read is missing").into()) };
    if !same_source(read, authority) || !read.commit_authority_matches(generation, revision) { return Err(invalid("IFC source and authority do not match").into()); }
    let demand = CapturedSnapshotSource::<Iso16757Snapshot>::constructor_demand();
    let work = CapturedSnapshotSource::constructor_work_demand(source);
    if cx.should_yield() || cx.fuel_remaining() < work || !cx.retained_work_can_enter(demand) { return Ok(false); }
    let grant = cx.retained_grant();
    let mut capture = |_: &mut StepContext<'_>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>| {
        let turn = CapturedSnapshotSource::admit(source, factory, effect);
        let result = turn.result.map(|item| match item {
            Some((captured, progress)) => { *output = Some(captured); RetainedCloneStep::Progress(progress) }
            None => RetainedCloneStep::Progress(Default::default()),
        });
        RetainedWorkOutcome { result, work: turn.work }
    };
    let result = if cx.original_source_turn_identity().is_some() { cx.with_original_source_effect(grant, &mut capture) } else { cx.with_original_effect(grant, &mut capture) }?;
    let Some((turn, observed)) = result else { return Ok(false) };
    let mismatch = turn.work != observed;
    receive_original_retained_work(cx, turn)?;
    if mismatch { return Err(invalid("IFC source admission work receipt differs").into()); }
    if output.is_some() && !authority.commit_authority_matches(generation, revision) { return Err(invalid("IFC authority changed during source capture").into()); }
    Ok(output.is_some())
}

fn transfer_ready(cx: &StepContext<'_>, bytes: usize) -> bool {
    !cx.retirement_should_yield() && cx.retained_work_can_enter(RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() })
}

fn pay_transfer(cx: &mut StepContext<'_>, bytes: usize) -> Result<(), OriginalTurnFailure> {
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    Ok(())
}

/// 🪪 Moves an issued authority into its controlled-return owner, including after cancellation.
pub fn own_authority(read: &mut Option<SnapshotRead<Iso16757Snapshot>>, output: &mut Option<IfcAuthorityRead>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if output.is_some() { return if read.is_none() { Ok(true) } else { Err(invalid("IFC authority owner output is occupied").into()) }; }
    if read.is_none() { return Err(invalid("IFC authority read is missing").into()); }
    let bytes = size_of::<Option<SnapshotRead<Iso16757Snapshot>>>() + size_of::<Option<IfcAuthorityRead>>();
    if !transfer_ready(cx, bytes) { return Ok(false); }
    pay_transfer(cx, bytes)?;
    *output = Some(IfcAuthorityRead::new(read.take().expect("validated IFC authority")));
    Ok(true)
}

/// 📸 Moves a captured source into its controlled-return owner, including after cancellation.
pub fn own_captured(source: &mut Option<CapturedSnapshotSource<Iso16757Snapshot>>, output: &mut Option<IfcSnapshotSource>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if output.is_some() { return if source.is_none() { Ok(true) } else { Err(invalid("IFC captured owner output is occupied").into()) }; }
    if source.is_none() { return Err(invalid("IFC captured source is missing").into()); }
    let bytes = size_of::<Option<CapturedSnapshotSource<Iso16757Snapshot>>>() + size_of::<Option<IfcSnapshotSource>>();
    if !transfer_ready(cx, bytes) { return Ok(false); }
    pay_transfer(cx, bytes)?;
    *output = Some(IfcSnapshotSource::new(source.take().expect("validated IFC source")));
    Ok(true)
}

/// 🌱 Moves the preflighted captured source into an empty IFC producer under the caller's original grant.
pub fn prepare_job(source: &mut Option<CapturedSnapshotSource<Iso16757Snapshot>>, authority: &SnapshotRead<Iso16757Snapshot>, preflight: &IfcCataloguePreflight, output: &mut Option<IfcExportJob<IfcSnapshotSource>>, maximum: usize, generation: u64, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if cx.is_cancelled() || !authority.commit_authority_matches(generation, revision) { return Err(invalid("IFC authority is cancelled or stale").into()); }
    if !preflight.ready_for(authority, generation, revision, cx) { return Err(invalid("IFC catalogue preflight is incomplete or belongs to another source").into()); }
    if maximum == 0 || maximum > ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES { return Err(invalid("IFC output budget is outside the host limit").into()); }
    if output.is_some() { return Err(invalid("IFC producer output is already occupied").into()); }
    let Some(captured) = source.as_ref() else { return Err(invalid("IFC captured source is missing").into()) };
    if !std::ptr::eq(captured.get(), authority.get()) { return Err(invalid("IFC captured source differs from its authority").into()); }
    let bytes = size_of::<Option<CapturedSnapshotSource<Iso16757Snapshot>>>() + size_of::<Option<IfcExportJob<IfcSnapshotSource>>>();
    if cx.should_yield() || !transfer_ready(cx, bytes) { return Ok(false); }
    pay_transfer(cx, bytes)?;
    *output = Some(IfcExportJob::new(IfcSnapshotSource::new(source.take().expect("validated IFC source")), maximum));
    if !authority.commit_authority_matches(generation, revision) { return Err(invalid("IFC authority changed during producer preparation").into()); }
    Ok(true)
}

/// 🧵 Moves an IFC producer into controlled-retirement custody, including during cancellation.
pub fn own_job(job: &mut Option<IfcExportJob<IfcSnapshotSource>>, output: &mut Option<IfcRetainedExport>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if output.is_some() { return if job.is_none() { Ok(true) } else { Err(invalid("IFC retained job output is occupied").into()) }; }
    if job.is_none() { return Err(invalid("IFC producer is missing").into()); }
    let bytes = size_of::<Option<IfcExportJob<IfcSnapshotSource>>>() + size_of::<Option<IfcRetainedExport>>();
    if !transfer_ready(cx, bytes) { return Ok(false); }
    pay_transfer(cx, bytes)?;
    match IfcRetainedExport::new(job.take().expect("validated IFC producer")) {
        Ok(owner) => { *output = Some(owner); Ok(true) }
        Err((error, original)) => { *job = Some(original); Err(error.into()) }
    }
}
