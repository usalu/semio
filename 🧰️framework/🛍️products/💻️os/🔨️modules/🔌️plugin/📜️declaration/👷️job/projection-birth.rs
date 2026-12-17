//! 🎟️ Bounded creation of a paired projection job and its mounted receipt authority.
use super::*;
use semio_framework_job::{InteractiveJob, OriginalSourceBinding, OriginalTurnFailure};
use semio_framework_job::{OriginalSourceEncodingContext, OriginalSourceEncodingOwner, SourceEncodingRetainedFailure};
use semio_framework_value::{ErasedSnapshotRetirement, retirement::{RetireOwned, controlled::ControlledRetirement}};

/// 📦️ The three exact owners handed to mounted scheduler preparation.
pub struct ProjectionCaptureReady<P: store::StoreState + store::os_store::serialization::ArtifactStoreSnapshot + RetireOwned + Send + Sync + 'static> {
    pub job: Option<store::ProjectionPackJob<P>>,
    pub authority: Option<store::PreparedProjectionReceipt<P>>,
    pub encoding: Option<OriginalSourceEncodingOwner>,
    source: OriginalSourceBinding,
    operation: u64,
    session: [u8; 16],
    receipt: [u8; 32],
    maximum_bytes: usize,
}

impl<P: store::StoreState + store::os_store::serialization::ArtifactStoreSnapshot + RetireOwned + Send + Sync + 'static> ProjectionCaptureReady<P> {
    /// 🧷️ Identifies the original command Source that owns this handoff.
    pub fn owns_source(&self, cx: &StepContext<'_>) -> bool { self.source.matches(cx) }
    /// 🔑️ Borrows the fixed identity for its original Source without moving either owner.
    pub fn identity(&self, cx: &StepContext<'_>) -> Option<(u64, [u8; 16], [u8; 32])> { self.source.matches(cx).then_some((self.operation, self.session, self.receipt)) }
    /// 🪪️ Checks the original Source and immutable Begin inputs.
    pub fn matches(&self, operation: u64, receipt: &[u8; 32], maximum_bytes: usize, cx: &StepContext<'_>) -> bool { self.source.matches(cx) && self.operation == operation && &self.receipt == receipt && self.maximum_bytes == maximum_bytes }
}

/// 🧷️ Retains both original Store reads through every capture-admission turn.
pub struct ProjectionCaptureBirth<P: store::StoreState + store::os_store::serialization::ArtifactStoreSnapshot + RetireOwned + Send + Sync + 'static> {
    source: OriginalSourceBinding,
    operation: u64,
    session: [u8; 16],
    receipt: [u8; 32],
    maximum_bytes: usize,
    stage: u8,
    mounted: Option<store::ProjectionPackWitness<P>>,
    job_witness: Option<store::ProjectionPackWitness<P>>,
    capture: Option<store::ProjectionPackCapture<P>>,
    job: Option<store::ProjectionPackJob<P>>,
    authority: Option<store::ProjectionReceiptAuthority<P>>,
    prepared: Option<store::PreparedProjectionReceipt<P>>,
    encoding: Option<OriginalSourceEncodingOwner>,
    producer: Option<ProjectionCaptureProducer<P>>,
    read: Option<store::os_store::snapshot_read::SnapshotRead<P>>,
    read_close: Option<ControlledRetirement<store::os_store::snapshot_read::SnapshotRead<P>>>,
    failure: Option<SourceEncodingRetainedFailure>,
    failure_close: Option<ControlledRetirement<SourceEncodingRetainedFailure>>,
    closing: bool,
}

impl<P: store::StoreState + store::os_store::serialization::ArtifactStoreSnapshot + RetireOwned + Send + Sync + 'static> ProjectionCaptureBirth<P> {
    /// 🧷️ Identifies the original command Source that owns this construction.
    pub fn owns_source(&self, cx: &StepContext<'_>) -> bool { self.source.matches(cx) }
    /// 🪪️ Identifies the original capture while its owner remains retained.
    pub fn identity(&self, cx: &StepContext<'_>) -> Option<(u64, [u8; 16], [u8; 32])> { self.source.matches(cx).then_some((self.operation, self.session, self.receipt)) }
    /// 🪪️ Checks the original Source and immutable Begin inputs before another turn.
    pub fn matches(&self, operation: u64, receipt: &[u8; 32], maximum_bytes: usize, cx: &StepContext<'_>) -> bool { self.source.matches(cx) && self.operation == operation && &self.receipt == receipt && self.maximum_bytes == maximum_bytes }
    /// 📏️ Quotes the fixed receiving owner before the original Source constructs it.
    pub fn admission_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Self>() + std::mem::size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 🎟️ Begins the capture only on the caller's funded original Source.
    pub fn admit(operation: u64, receipt: [u8; 32], maximum_bytes: usize, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() { return Err(ValueError::invariant("projection capture birth slot is occupied").into()); }
        let source = OriginalSourceBinding::borrow(cx);
        let mut session = [0; 16]; session.copy_from_slice(&receipt[..16]);
        let demand = Self::admission_demand();
        semio_framework_job::close_original_retained_step(cx, demand, |_| {
            *output = Some(Self { source, operation, session, receipt, maximum_bytes, stage: 0, mounted: None, job_witness: None, capture: None, job: None, authority: None, prepared: None, encoding: Some(OriginalSourceEncodingOwner::new()), producer: None, read: None, read_close: None, failure: None, failure_close: None, closing: false });
            semio_framework_value::RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
        })?;
        Ok(output.is_some())
    }

    /// ⏭️ Captures at most one read, encoder, projection or receipt owner per turn.
    pub fn advance<Mutation: store::StoreMutationFor<P>>(&mut self, store: &store::ArtifactStore<P, Mutation>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || !self.source.matches(cx) { return Err(ValueError::invariant("projection capture birth changed its original Source or is closing").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if self.stage >= 7 { return Ok(true); }
        if self.stage < 2 {
            let mut demand = store::ArtifactStore::<P, Mutation>::projection_pack_witness_demand(); demand.copy_bytes += 1;
            if cx.fuel_remaining() == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
            let Some((witness, mut progress)) = store.projection_pack_witness(cx.retained_grant())? else { return Ok(false); };
            if self.stage == 0 { self.mounted = Some(witness); } else { self.job_witness = Some(witness); }
            self.stage += 1; progress.copied_bytes += 1; cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(false);
        }
        if self.stage == 2 {
            if !self.encoding.as_mut().expect("capture retains its encoding owner").admit_step(cx)? { return Ok(false); }
            let demand = RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() };
            semio_framework_job::close_original_retained_step(cx, demand, |_| { self.stage = 3; semio_framework_value::RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() })), work: 1 } })?;
            return Ok(false);
        }
        if self.stage == 3 {
            let witness = self.job_witness.as_ref().ok_or_else(|| ValueError::invariant("capture lost its job witness"))?;
            let (mut demand, items) = store.projection_pack_capture_demand(witness)?; demand.copy_bytes += 1;
            let mut grant = cx.retained_grant();
            if cx.fuel_remaining() < 2 || grant.maximum_items <= items { return Ok(false); }
            grant.maximum_items -= 1;
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(false); }
            let mut physical = RetainedCloneProgress::default();
            let encoding = self.encoding.as_mut().expect("capture retains its encoding owner");
            cx.with_native_projection(encoding, &mut physical, |native, physical| {
                match store.admit_projection_pack_capture(&mut self.job_witness, grant, native) {
                    Ok(Some((capture, mut progress))) => { self.capture = Some(capture); self.stage = 4; progress.copied_bytes += 1; *physical = progress; Ok(()) }
                    Ok(None) => Ok(()),
                    Err(error) => { *physical = error.retained_progress(); Err(error) }
                }
            })?;
            return Ok(false);
        }
        if self.stage == 4 {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<store::ProjectionPackCapture<P>>>() + std::mem::size_of::<Option<store::ProjectionPackJob<P>>>() + 1, depth: 1, ..Default::default() };
            semio_framework_job::close_original_retained_step(cx, demand, |_| {
                self.job = self.capture.take().map(|capture| store::ProjectionPackJob::new(capture, self.receipt, self.maximum_bytes.min(PROJECTION_CAPTURE_TOOL_CONTRACT.max_output_bytes))); self.stage = 5;
                semio_framework_value::RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
            })?;
            return Ok(false);
        }
        if self.stage == 5 {
            let mut demand = store::ProjectionReceiptAuthority::<P>::admission_demand(); demand.copy_bytes += 1;
            if cx.fuel_remaining() == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
            let job = self.job.as_ref().ok_or_else(|| ValueError::invariant("capture lost its job"))?;
            let Some((authority, mut progress)) = store.admit_projection_receipt_for_job(&mut self.mounted, job, self.session, self.receipt, cx.retained_grant())? else { return Ok(false); };
            self.authority = Some(authority); self.stage = 6; progress.copied_bytes += 1; cx.consume_retained(progress)?; cx.consume_fuel(1); return Ok(false);
        }
        let mut demand = store::PreparedProjectionReceipt::<P>::transfer_demand(); demand.copy_bytes += 1;
        if cx.fuel_remaining() == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        let job = self.job.as_ref().ok_or_else(|| ValueError::invariant("capture lost its job"))?;
        let Some((prepared, mut progress)) = store.prepare_projection_receipt(&mut self.authority, job, &self.session, &self.receipt, cx.retained_grant())? else { return Ok(false); };
        self.prepared = Some(prepared); self.stage = 7; progress.copied_bytes += 1; cx.consume_retained(progress)?; cx.consume_fuel(1); Ok(true)
    }

    /// 🫴️ Transfers the paired owners together under the same Source and a fixed grant.
    pub fn take_ready(&mut self, output: &mut Option<ProjectionCaptureReady<P>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || !self.source.matches(cx) || self.stage != 7 || output.is_some() || self.job.is_none() || self.prepared.is_none() || self.encoding.is_none() { return Err(ValueError::invariant("projection capture ready handoff changed its owner").into()); }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<ProjectionCaptureReady<P>>() + std::mem::size_of::<Option<ProjectionCaptureReady<P>>>(), depth: 1, ..Default::default() };
        semio_framework_job::close_original_retained_step(cx, demand, |_| {
            *output = Some(ProjectionCaptureReady { job: self.job.take(), authority: self.prepared.take(), encoding: self.encoding.take(), source: self.source, operation: self.operation, session: self.session, receipt: self.receipt, maximum_bytes: self.maximum_bytes }); self.stage = 8;
            semio_framework_value::RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
        })?;
        Ok(output.is_some())
    }

    /// ↩️ Reclaims any still-owned ready fields after a denied or partial mounted handoff.
    pub fn reclaim_ready(input: &mut Option<ProjectionCaptureReady<P>>, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let ready = input.as_ref().ok_or_else(|| ValueError::invariant("projection ready return has no owner"))?;
        if output.is_some() || !ready.source.matches(cx) || ready.job.is_some() && ready.encoding.is_none() { return Err(ValueError::invariant("projection ready return changed its original custody").into()); }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<Self>>() + std::mem::size_of::<Option<ProjectionCaptureReady<P>>>(), depth: 1, ..Default::default() };
        semio_framework_job::close_original_retained_step(cx, demand, |_| {
            let mut ready = input.take().expect("projection ready return remains owned");
            *output = Some(Self { source: ready.source, operation: ready.operation, session: ready.session, receipt: ready.receipt, maximum_bytes: ready.maximum_bytes, stage: 7, mounted: None, job_witness: None, capture: None, job: ready.job.take(), authority: None, prepared: ready.authority.take(), encoding: ready.encoding.take(), producer: None, read: None, read_close: None, failure: None, failure_close: None, closing: true });
            semio_framework_value::RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
        })?;
        Ok(output.is_some())
    }

    /// 🛑️ Cancels construction and retains every original owner for paid return.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 📭️ Reports that no captured read, job, encoder or failure remains owned.
    pub fn terminal_is_empty(&self) -> bool {
        (self.closing || self.stage == 8) && self.mounted.is_none() && self.job_witness.is_none() && self.capture.is_none() && self.job.is_none() && self.authority.is_none() && self.prepared.is_none() && self.encoding.is_none() && self.producer.is_none() && self.read.is_none() && self.read_close.is_none() && self.failure.is_none() && self.failure_close.is_none()
    }

    /// 📏️ Quotes the next selected original owner or fixed transfer.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        use semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand;
        if self.read.is_some() || self.read_close.is_some() { return plugin_typed_owner_demand(&self.read, &self.read_close, body); }
        if self.prepared.is_some() { let mut d = store::PreparedProjectionReceipt::<P>::transfer_demand(); d.copy_bytes += std::mem::size_of::<Option<store::PreparedProjectionReceipt<P>>>(); return Ok(d); }
        if self.authority.is_some() { return Ok(store::ProjectionReceiptAuthority::<P>::admission_demand()); }
        if self.mounted.is_some() || self.job_witness.is_some() { return Ok(store::ProjectionPackWitness::<P>::read_transfer_demand()); }
        if let Some(producer) = self.producer.as_ref() {
            if producer.terminal_is_empty() { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<ProjectionCaptureProducer<P>>>(), depth: 1, ..Default::default() }); }
            return Ok(RetirementDemand { copy_bytes: producer.next_close_copy_byte_demand()?, capacity_bytes: producer.next_close_capacity_byte_demand(body)?, release_bytes: producer.next_close_release_byte_demand()?, depth: producer.next_close_depth_demand()? });
        }
        if self.capture.is_some() { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<store::ProjectionPackCapture<P>>>() + std::mem::size_of::<Option<store::ProjectionPackJob<P>>>(), depth: 1, ..Default::default() }); }
        if self.job.is_some() { return Ok(ProjectionCaptureProducer::<P>::admission_demand()); }
        if self.failure.is_some() || self.failure_close.is_some() { return plugin_typed_owner_demand(&self.failure, &self.failure_close, body); }
        if let Some(encoding) = self.encoding.as_ref() {
            if encoding.terminal_is_empty() { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<OriginalSourceEncodingOwner>>(), depth: 1, ..Default::default() }); }
            return encoding.close_demand(body);
        }
        Ok(Default::default())
    }

    /// ♻️ Returns one captured owner while preserving the original Source on refusal.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing || !self.source.matches(cx) { return Err(ValueError::invariant("projection capture close changed its original Source").into()); }
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        if self.read.is_some() || self.read_close.is_some() {
            let demand = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.read, &mut self.read_close, effect));
        }
        if self.prepared.is_some() {
            let demand = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                let result = self.prepared.as_mut().expect("prepared authority remains owned").take_authority(&mut self.authority, effect).map(|mut progress| {
                    if self.authority.is_some() { self.prepared = None; progress.copied_bytes += std::mem::size_of::<Option<store::PreparedProjectionReceipt<P>>>(); }
                    RetainedCloneStep::Progress(progress)
                }).map_err(Into::into);
                semio_framework_value::RetirementPollExit::settle(effect, result)
            });
        }
        if self.authority.is_some() {
            let demand = store::ProjectionReceiptAuthority::<P>::admission_demand();
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                let result = self.authority.as_mut().expect("receipt authority remains owned").take_witness(effect).map(|taken| match taken {
                    Some((witness, mut progress)) => { self.mounted = Some(witness); self.authority = None; progress.copied_bytes += std::mem::size_of::<store::ProjectionReceiptAuthority<P>>(); RetainedCloneStep::Progress(progress) }
                    None => RetainedCloneStep::Progress(Default::default()),
                }).map_err(Into::into);
                semio_framework_value::RetirementPollExit::settle(effect, result)
            });
        }
        if self.mounted.is_some() || self.job_witness.is_some() {
            let demand = store::ProjectionPackWitness::<P>::read_transfer_demand();
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                let witness = if self.mounted.is_some() { &mut self.mounted } else { &mut self.job_witness };
                let result = store::ProjectionPackWitness::take_read(witness, &mut self.read, effect).map(RetainedCloneStep::Progress).map_err(Into::into);
                semio_framework_value::RetirementPollExit::settle(effect, result)
            });
        }
        if let Some(producer) = self.producer.as_mut() {
            producer.begin_close();
            if !producer.terminal_is_empty() { let step = producer.close_step(cx)?; return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() }); }
            let demand = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
            return semio_framework_job::close_original_retained_step(cx, demand, |_| {
                self.producer = None;
                semio_framework_value::RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
            });
        }
        if self.capture.is_some() {
            let demand = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
            return semio_framework_job::close_original_retained_step(cx, demand, |_| {
                self.job = self.capture.take().map(|capture| store::ProjectionPackJob::new(capture, self.receipt, self.maximum_bytes.min(PROJECTION_CAPTURE_TOOL_CONTRACT.max_output_bytes)));
                semio_framework_value::RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
            });
        }
        if self.job.is_some() {
            let demand = ProjectionCaptureProducer::<P>::admission_demand();
            return semio_framework_job::close_original_retained_step(cx, demand, |grant| {
                let result = ProjectionCaptureProducer::admit(&mut self.job, &mut self.encoding, grant).map(|born| match born {
                    Some((producer, progress)) => { self.producer = Some(producer); RetainedCloneStep::Progress(progress) }
                    None => RetainedCloneStep::Progress(Default::default()),
                });
                semio_framework_value::RetainedWorkOutcome { result, work: 1 }
            });
        }
        if self.failure.is_some() || self.failure_close.is_some() {
            let demand = self.close_demand(cx.retained_grant().maximum_copy_bytes)?;
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.failure, &mut self.failure_close, effect));
        }
        if let Some(encoding) = self.encoding.as_mut() {
            if encoding.has_retained_failure() {
                let before = cx.retained_progress(); encoding.take_retained_failure(cx, &mut self.failure)?;
                let progress = semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?;
                return Ok(InteractiveJobCloseStep::Pending { progress });
            }
            if encoding.retirement_recipient()?.has_owner() {
                let body = cx.retained_grant().maximum_copy_bytes; let demand = encoding.close_demand(body)?; let recipient = encoding.retirement_recipient()?;
                if recipient.requires_original_control() || recipient.requires_original_birth() {
                    let grant = cx.retained_grant();
                    let step = semio_plugin_ownership::bounded_ownership::plugin_controlled_effect_close::<ValueError>(cx, grant, |effect, control| recipient.close_step_controlled(body, effect, control))?;
                    let progress = step.progress(); cx.consume_retained(progress)?;
                    return Ok(InteractiveJobCloseStep::Pending { progress });
                }
                return semio_framework_job::close_original_effect_step(cx, demand, |effect| recipient.close_step(body, effect));
            }
            if !encoding.terminal_is_empty() {
                let before = cx.retained_progress(); encoding.close_step(cx)?;
                let progress = semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?;
                return Ok(InteractiveJobCloseStep::Pending { progress });
            }
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<OriginalSourceEncodingOwner>>(), depth: 1, ..Default::default() };
            return semio_framework_job::close_original_retained_step(cx, demand, |_| {
                self.encoding = None;
                semio_framework_value::RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
            });
        }
        Ok(InteractiveJobCloseStep::Complete { progress: Default::default() })
    }
}

impl<P: store::StoreState + store::os_store::serialization::ArtifactStoreSnapshot + RetireOwned + Send + Sync + 'static> Drop for ProjectionCaptureBirth<P> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "projection capture birth requires funded owner return"); }
}
