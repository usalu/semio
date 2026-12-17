//! 📦️ A retained projection producer advances the original encoder and paged result under one Source.
use super::*;
use semio_framework_job::{OriginalSourceEncodingContext, OriginalSourceEncodingOwner, SourceEncodingRetainedFailure};
use semio_framework_job_payload::RetainedJobPayload;
use semio_framework_job::{InteractiveJob, InteractiveJobStep, OriginalJobReturnClaim, OriginalTurnFailure};
use semio_framework_value::{ErasedSnapshotRetirement, retirement::{RetireOwned, controlled::ControlledRetirement}};

type SnapshotRead<P> = store::os_store::snapshot_read::SnapshotRead<P>;

/// 🧳️ Owns the paired capture, its original encoder authority and the bounded Pack transfer.
pub struct ProjectionCaptureProducer<P: store::os_store::serialization::ArtifactStoreSnapshot + RetireOwned + Send + Sync + 'static> {
    job: Option<store::ProjectionPackJob<P>>,
    encoding: OriginalSourceEncodingOwner,
    encoding_ready: bool,
    pack: Option<projection_payload::SnapshotPack>,
    transfer: Option<ProjectionPayloadTransfer>,
    pack_close: Option<ControlledRetirement<projection_payload::SnapshotPack>>,
    witness: Option<store::ProjectionPackWitness<P>>,
    read: Option<SnapshotRead<P>>,
    read_close: Option<ControlledRetirement<SnapshotRead<P>>>,
    failure: Option<SourceEncodingRetainedFailure>,
    failure_close: Option<ControlledRetirement<SourceEncodingRetainedFailure>>,
    closing: bool,
}

impl<P: store::os_store::serialization::ArtifactStoreSnapshot + RetireOwned + Send + Sync + 'static> ProjectionCaptureProducer<P> {
    /// 📏️ Quotes the fixed producer and the two original owners before handoff.
    pub fn admission_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<Option<store::ProjectionPackJob<P>>>() + std::mem::size_of::<Option<OriginalSourceEncodingOwner>>(), depth: 1, ..Default::default() }
    }

    /// 🎟️ Moves the paired job and its original encoder only under a funded transfer.
    pub fn admit(job: &mut Option<store::ProjectionPackJob<P>>, encoding: &mut Option<OriginalSourceEncodingOwner>, grant: RetainedCloneGrant) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        if job.is_none() || encoding.is_none() { return Err(ValueError::invariant("projection producer requires both original owners")); }
        let demand = Self::admission_demand();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(None); }
        let encoding = encoding.take().expect("original encoding owner remains present");
        let encoding_ready = encoding.is_admitted();
        let owner = Self { job: job.take(), encoding, encoding_ready, pack: None, transfer: None, pack_close: None, witness: None, read: None, read_close: None, failure: None, failure_close: None, closing: false };
        Ok(Some((owner, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// ⏭️ Advances one original projection, Pack writer or paged-result turn.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing { return Err(ValueError::invariant("closing projection producer cannot advance").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let job = self.job.as_mut().ok_or_else(|| ValueError::invariant("projection producer lost its original job"))?;
        if self.pack.is_none() && self.transfer.is_none() && job.projection_demand()?.is_some() {
            if !self.encoding_ready { self.encoding_ready = self.encoding.admit_step(cx)?; return Ok(false); }
            if cx.fuel_remaining() < 2 || cx.retained_grant().maximum_items < 2 || cx.retained_grant().maximum_depth == 0 { return Ok(false); }
            let mut grant = cx.retained_grant();
            grant.maximum_items -= 1;
            let demand = job.projection_demand()?.expect("projection demand remains selected");
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(false); }
            let mut physical = RetainedCloneProgress::default();
            cx.with_native_projection(&mut self.encoding, &mut physical, |native, physical| {
                match job.advance_projection_retained(grant, native) {
                    Ok(progress) => { *physical = progress; Ok(()) }
                    Err(error) => { *physical = error.retained_progress(); Err(error) }
                }
            })?;
            return Ok(false);
        }
        if self.pack.is_none() && self.transfer.is_none() {
            job.advance_writer_retained(cx, &mut self.pack)?;
            return Ok(false);
        }
        if self.transfer.is_none() {
            if cx.fuel_remaining() == 0 { return Ok(false); }
            let Some((transfer, progress)) = ProjectionPayloadTransfer::admit(&mut self.pack, cx.retained_grant())? else { return Ok(false); };
            self.transfer = Some(transfer);
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            return Ok(false);
        }
        self.transfer.as_mut().expect("projection transfer remains owned").advance(cx)
    }

    /// 📬️ Borrows only the complete retained result owned by this producer.
    pub fn published(&self) -> Option<&RetainedJobPayload> { self.transfer.as_ref().and_then(ProjectionPayloadTransfer::published) }

    fn step_outcome<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, OriginalTurnFailure> {
        if cx.is_cancelled() || self.closing { return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into); }
        if !self.advance(cx)? { return Ok(None); }
        if !self.job.as_ref().is_some_and(store::ProjectionPackJob::retained_is_current) { return Err(ValueError::invariant("projection source changed before result completion").into()); }
        let payload = self.published().ok_or_else(|| ValueError::invariant("projection result lost its retained payload"))?;
        JobOutcomeBorrow::admit_complete(cx, None, Some(payload)).map_err(Into::into)
    }

    fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        use semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand;
        if let Some(transfer) = self.transfer.as_ref() { return transfer.close_demand(); }
        if self.pack.is_some() || self.pack_close.is_some() { return plugin_typed_owner_demand(&self.pack, &self.pack_close, body); }
        if let Some(job) = self.job.as_ref() { return job.close_demand(); }
        if self.witness.is_some() { return Ok(store::ProjectionPackWitness::<P>::read_transfer_demand()); }
        if self.read.is_some() || self.read_close.is_some() { return plugin_typed_owner_demand(&self.read, &self.read_close, body); }
        if self.failure.is_some() || self.failure_close.is_some() { return plugin_typed_owner_demand(&self.failure, &self.failure_close, body); }
        self.encoding.close_demand(body)
    }

    fn close_typed<T: RetireOwned>(original: &mut Option<T>, owner: &mut Option<ControlledRetirement<T>>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let demand = semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(original, owner, cx.retained_grant().maximum_copy_bytes)?;
        semio_framework_job::close_original_effect_step(cx, demand, |effect| semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(original, owner, effect))
    }

    fn close_inner(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Err(ValueError::invariant("projection producer must begin close").into()); }
        if let Some(transfer) = self.transfer.as_mut() {
            transfer.begin_close();
            if !transfer.terminal_is_empty() { return transfer.close(cx, &mut self.pack); }
            let demand = transfer.close_demand()?;
            return semio_framework_job::close_original_retained_step(cx, demand, |_| {
                self.transfer = None;
                semio_framework_value::RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
            });
        }
        if self.pack.is_some() || self.pack_close.is_some() { return Self::close_typed(&mut self.pack, &mut self.pack_close, cx); }
        if let Some(job) = self.job.as_mut() {
            job.begin_close();
            if !job.terminal_is_empty() { return job.close(cx, &mut self.witness); }
            let demand = job.close_demand()?;
            return semio_framework_job::close_original_retained_step(cx, demand, |_| {
                self.job = None;
                semio_framework_value::RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
            });
        }
        if self.witness.is_some() {
            let demand = store::ProjectionPackWitness::<P>::read_transfer_demand();
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                let result = store::ProjectionPackWitness::take_read(&mut self.witness, &mut self.read, effect).map(RetainedCloneStep::Progress).map_err(Into::into);
                semio_framework_value::RetirementPollExit::settle(effect, result)
            });
        }
        if self.read.is_some() || self.read_close.is_some() { return Self::close_typed(&mut self.read, &mut self.read_close, cx); }
        if self.failure.is_some() || self.failure_close.is_some() { return Self::close_typed(&mut self.failure, &mut self.failure_close, cx); }
        if self.encoding.has_retained_failure() {
            let before = cx.retained_progress();
            self.encoding.take_retained_failure(cx, &mut self.failure)?;
            let progress = semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?;
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        if self.encoding.retirement_pending() {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.encoding.close_demand(body)?;
            let recipient = self.encoding.retirement_recipient()?;
            if recipient.requires_original_control() || recipient.requires_original_birth() {
                let grant = cx.retained_grant();
                let step = semio_plugin_ownership::bounded_ownership::plugin_controlled_effect_close::<ValueError>(cx, grant, |effect, control| recipient.close_step_controlled(body, effect, control))?;
                let progress = step.progress(); cx.consume_retained(progress)?;
                return Ok(InteractiveJobCloseStep::Pending { progress });
            }
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| recipient.close_step(body, effect));
        }
        if !self.encoding.terminal_is_empty() {
            let before = cx.retained_progress();
            self.encoding.close_step(cx)?;
            let progress = semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?;
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        Ok(InteractiveJobCloseStep::Complete { progress: Default::default() })
    }
}

impl<P: store::os_store::serialization::ArtifactStoreSnapshot + RetireOwned + Send + Sync + 'static> InteractiveJob for ProjectionCaptureProducer<P> {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, _: &mut OriginalJobReturnClaim<'_>) -> InteractiveJobStep<'a> {
        InteractiveJobStep::from_callback(self.step_outcome(cx))
    }

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        if descriptor.kind() == JobOutcomeKind::Cancelled { return descriptor.cancelled(); }
        if !self.job.as_ref().is_some_and(store::ProjectionPackJob::retained_is_current) { return Err(ValueError::invariant("projection source changed before result borrow")); }
        descriptor.complete(None, Some(self.published().ok_or_else(|| ValueError::invariant("projection result lost its retained payload"))?))
    }

    fn take_completed_payload(&mut self, output: &mut Option<RetainedJobPayload>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || !self.job.as_ref().is_some_and(store::ProjectionPackJob::retained_is_current) { return Err(ValueError::invariant("projection source changed before completed payload handoff").into()); }
        self.transfer.as_mut().ok_or_else(|| ValueError::invariant("projection result lost its retained payload"))?.take_finished(cx, output)
    }

    fn begin_close(&mut self) { self.closing = true; }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let step = self.close_inner(cx)?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { InteractiveJobCloseStep::Pending { progress: step.progress() } })
    }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.close_demand(body)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand(0)?.depth) }
    fn terminal_is_empty(&self) -> bool { self.closing && self.job.is_none() && self.pack.is_none() && self.pack_close.is_none() && self.transfer.is_none() && self.witness.is_none() && self.read.is_none() && self.read_close.is_none() && self.failure.is_none() && self.failure_close.is_none() && self.encoding.terminal_is_empty() }
}

impl<P: store::os_store::serialization::ArtifactStoreSnapshot + RetireOwned + Send + Sync + 'static> ArtifactReservedJob for ProjectionCaptureProducer<P> {}
