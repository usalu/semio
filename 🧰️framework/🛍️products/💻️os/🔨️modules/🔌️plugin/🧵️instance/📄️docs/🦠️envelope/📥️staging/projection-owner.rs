//! 🪞️ Original source custody for a mounted projection capture.
use crate::envelope_jobs::EnvelopeJobs;
use crate::projection_mount::ProjectionMount;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError};
use semio_plugin_decl_app::{ArtifactApp, tool_contract::{ArtifactReservedToolJob, ProjectionCaptureBirth, ProjectionCaptureProducer, ProjectionCaptureReady}};
use store::{MemberFactory, ReferenceSpaceMember};

pub(crate) struct ProjectionState<P: store::StoreState + store::os_store::serialization::ArtifactStoreSnapshot + semio_framework_value::retirement::RetireOwned + Send + Sync + 'static> {
    identity: Option<(semio_framework_job::OriginalSourceBinding, u64, [u8; 32], usize)>,
    ack: Option<(semio_framework_job::OriginalSourceBinding, u64)>,
    cancel: Option<(semio_framework_job::OriginalSourceBinding, u64)>,
    birth: Option<ProjectionCaptureBirth<P>>,
    pub(crate) ready: Option<ProjectionCaptureReady<P>>,
    producer: Option<ProjectionCaptureProducer<P>>,
    pub(crate) registry: store::ProjectionReceiptRegistry<P>,
    pub(crate) mount: Option<semio_framework_job::OperationId>,
    pub(crate) payload: Option<semio_framework_job::RetainedJobPayload>,
    pub(crate) mailbox: Option<semio_plugin_decl_app::tool_contract::ProjectionCaptureMailbox>,
    authority: Option<store::ProjectionReceiptAuthority<P>>,
    witness: Option<store::ProjectionPackWitness<P>>,
    read: Option<store::os_store::snapshot_read::SnapshotRead<P>>,
    read_close: Option<semio_framework_value::retirement::controlled::ControlledRetirement<store::os_store::snapshot_read::SnapshotRead<P>>>,
}
impl<P: store::StoreState + store::os_store::serialization::ArtifactStoreSnapshot + semio_framework_value::retirement::RetireOwned + Send + Sync + 'static> ProjectionState<P> {
    pub(crate) fn new() -> Self { Self { identity: None, ack: None, cancel: None, birth: None, ready: None, producer: None, registry: store::ProjectionReceiptRegistry::new(), mount: None, payload: None, mailbox: None, authority: None, witness: None, read: None, read_close: None } }
}
impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static> EnvelopeJobs<A, M> {
    pub fn owns_projection_capture_source(&self, cx: &StepContext<'_>) -> bool {
        self.projection.identity.as_ref().is_some_and(|(source, _, _, _)| source.matches(cx))
    }
    /// 🔒️ Whether this Source's projection capture is already closing through acknowledgement or cancellation.
    pub fn projection_capture_closing(&self, cx: &StepContext<'_>) -> bool {
        self.owns_projection_capture_source(cx) && (self.projection.ack.is_some() || self.projection.cancel.is_some())
    }

    pub(crate) fn projection_capture_identity(&self, cx: &StepContext<'_>) -> Option<(u64, [u8; 16], [u8; 32])> {
        if !self.projection.ready.as_ref().is_some_and(|owner| owner.owns_source(cx)) && !self.projection.birth.as_ref().is_some_and(|owner| owner.owns_source(cx)) { return None; }
        let (source, operation, receipt, _) = self.projection.identity.as_ref()?;
        if !source.matches(cx) { return None; }
        let mut session = [0; 16]; session.copy_from_slice(&receipt[..16]);
        Some((*operation, session, *receipt))
    }
    pub fn projection_capture_continuation(&self, operation: u64, receipt: &[u8; 32], cx: &StepContext<'_>) -> bool {
        self.projection_capture_identity(cx).is_some_and(|(id, _, token)| id == operation && &token == receipt)
    }
    pub fn projection_capture_poll_continuation(&self, operation: u64, cx: &StepContext<'_>) -> bool {
        self.projection_capture_identity(cx).is_some_and(|(id, _, _)| id == operation)
    }
    pub fn projection_capture_mount_id(&self, operation: u64, cx: &StepContext<'_>) -> Option<semio_framework_job::OperationId> {
        if !self.projection_capture_poll_continuation(operation, cx) { return None; }
        self.projection.mount.or_else(|| self.projection_mount_owner.as_ref().filter(|mount| mount.source.matches(cx)).and_then(|mount| mount.mount_id))
    }
    pub fn projection_capture_ack_allowed(&self, operation: u64, cx: &StepContext<'_>) -> bool {
        self.projection.cancel.is_none() && (self.projection.ack.as_ref().is_some_and(|(source, id)| *id == operation && source.matches(cx)) || (self.projection_capture_poll_continuation(operation, cx) && self.projection.mailbox.as_ref().is_some_and(|mailbox| mailbox.fully_read())))
    }
    pub fn projection_capture_begin_ack(&mut self, operation: u64, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.projection_capture_ack_allowed(operation, cx) { return Err(ValueError::invariant("projection acknowledgement requires its fully delivered original mailbox").into()); }
        if self.projection.ack.is_some() { return Ok(true); }
        let source = semio_framework_job::OriginalSourceBinding::borrow(cx);
        let demand = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of_val(&self.projection.ack), depth: 1, ..Default::default() };
        semio_framework_job::close_original_retained_step(cx, demand, |_| {
            self.projection.ack = Some((source, operation));
            semio_framework_value::RetainedWorkOutcome { result: Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
        })?;
        Ok(self.projection.ack.is_some())
    }
    pub fn projection_capture_cancel_allowed(&self, operation: u64, cx: &StepContext<'_>) -> bool {
        self.projection.ack.is_none() && (self.projection.cancel.as_ref().is_some_and(|(source, id)| *id == operation && source.matches(cx)) || self.projection.identity.as_ref().is_some_and(|(source, id, _, _)| *id == operation && source.matches(cx)))
    }
    /// 🪪️ Checks the exact interrupted begin, including its receipt while identity remains.
    pub fn projection_partial_cancel_allowed(&self, operation: u64, receipt: &[u8; 32], cx: &StepContext<'_>) -> bool {
        self.projection_capture_cancel_allowed(operation, cx) && self.projection.identity.as_ref().is_none_or(|(source, id, token, _)| source.matches(cx) && *id == operation && token == receipt)
    }
    pub fn projection_capture_begin_cancel(&mut self, operation: u64, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !self.projection_capture_cancel_allowed(operation, cx) { return Err(ValueError::invariant("projection cancellation requires its original capture").into()); }
        if self.projection.cancel.is_some() { return Ok(true); }
        let source = semio_framework_job::OriginalSourceBinding::borrow(cx);
        let demand = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of_val(&self.projection.cancel), depth: 1, ..Default::default() };
        semio_framework_job::close_original_retained_step(cx, demand, |_| {
            self.projection.cancel = Some((source, operation));
            semio_framework_value::RetainedWorkOutcome { result: Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
        })?;
        Ok(self.projection.cancel.is_some())
    }

    /// 🧷️ Only the Source that owns the paired ready receipt can donate its producer.
    pub fn projection_receipt_pending_for(&self, cx: &StepContext<'_>) -> bool {
        self.projection.ready.as_ref().is_some_and(|ready| ready.owns_source(cx))
    }

    /// 📦️ Transfers the exact captured job and its encoder through the reserved owner.
    pub fn take_projection_reserved(&mut self, output: &mut Option<ArtifactReservedToolJob>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let ready = self.projection.ready.as_mut().ok_or_else(|| ValueError::invariant("projection reserved handoff requires its ready owner"))?;
        if !ready.owns_source(cx) { return Err(ValueError::invariant("projection reserved handoff changed its original Source").into()); }
        if output.is_some() { return Ok(true); }
        if self.projection.producer.is_none() {
            if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 { return Ok(false); }
            let Some((producer, progress)) = ProjectionCaptureProducer::admit(&mut ready.job, &mut ready.encoding, cx.retained_grant())? else { return Ok(false); };
            self.projection.producer = Some(producer);
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            return Ok(false);
        }
        ArtifactReservedToolJob::admit_original(&mut self.projection.producer, output, cx)
    }

    /// 🪪️ Binds only the exact mounted operation that the original emission admitted.
    pub fn bind_projection_receipt_operation(&mut self, receipt: semio_plugin_job::original_emission::OriginalEmissionReceipt, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let ready = self.projection.ready.as_ref().ok_or_else(|| ValueError::invariant("projection receipt lost its original owner"))?;
        if !ready.owns_source(cx) { return Err(ValueError::invariant("projection receipt changed its original Source").into()); }
        let operation = receipt.operation(cx)?.operation;
        if let Some(mounted) = self.projection.mount { return if mounted == operation { Ok(true) } else { Err(ValueError::invariant("projection receipt changed its mounted operation").into()) }; }
        let demand = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<semio_framework_job::OperationId>>(), depth: 1, ..Default::default() };
        semio_framework_job::close_original_retained_step(cx, demand, |_| {
            self.projection.mount = Some(operation);
            semio_framework_value::RetainedWorkOutcome { result: Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
        })?;
        Ok(self.projection.mount.is_some())
    }

    /// 🎫️ Installs the Store-issued authority only after its exact worker is mounted.
    pub fn install_projection_receipt(&mut self, store: &store::ArtifactStore<A::Snapshot, A::Mutation>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let mount = self.projection.mount.ok_or_else(|| ValueError::invariant("projection receipt requires its mounted operation"))?;
        let identity = self.projection_capture_identity(cx);
        let ready = self.projection.ready.as_mut().ok_or_else(|| ValueError::invariant("projection receipt lost its ready owner"))?;
        let (_, session, receipt) = identity.ok_or_else(|| ValueError::invariant("projection receipt changed its original Source"))?;
        if !self.projection.registry.terminal_is_empty() {
            return if store.mounted_projection_receipt_is_current(&self.projection.registry, mount.0, &session, &receipt) { Ok(true) } else { Err(ValueError::invariant("projection receipt changed its mounted authority").into()) };
        }
        let authority = ready.authority.as_mut().ok_or_else(|| ValueError::invariant("projection receipt lost its Store authority"))?;
        let mut grant = cx.retained_grant();
        let extra = std::mem::size_of::<Option<store::PreparedProjectionReceipt<A::Snapshot>>>();
        if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 || grant.maximum_copy_bytes < extra { return Ok(false); }
        grant.maximum_copy_bytes -= extra;
        let Some(mut progress) = store.install_started_projection_receipt(&mut self.projection.registry, mount.0, authority, &session, &receipt, grant)? else { return Ok(false); };
        ready.authority = None;
        progress.copied_bytes += extra;
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        Ok(true)
    }

    /// 🎟️ Captures and retains the original Store and its exact projection metadata.
    pub fn begin_projection_capture(&mut self, store: &store::ArtifactStore<A::Snapshot, A::Mutation>, instance: u32, actor: &semio_framework_value::SharedUtf8, operation: u64, receipt: [u8;32], maximum_bytes: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.projection.ack.is_some() || self.projection.cancel.is_some() { return Err(ValueError::invariant("projection capture is closing").into()); }
        if let Some((source, retained_operation, retained_receipt, retained_maximum)) = &self.projection.identity {
            if !source.matches(cx) || *retained_operation != operation || retained_receipt != &receipt || *retained_maximum != maximum_bytes { return Err(ValueError::invariant("projection capture changed its original identity").into()); }
        } else {
            let source = semio_framework_job::OriginalSourceBinding::borrow(cx);
            let demand = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of_val(&self.projection.identity), depth: 1, ..Default::default() };
            semio_framework_job::close_original_retained_step(cx, demand, |_| {
                self.projection.identity = Some((source, operation, receipt, maximum_bytes));
                semio_framework_value::RetainedWorkOutcome { result: Ok(semio_framework_value::RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
            })?;
            return Ok(false);
        }
        if let Some(ready) = self.projection.ready.as_ref() {
            if !ready.matches(operation, &receipt, maximum_bytes, cx) { return Err(ValueError::invariant("projection capture changed its original request").into()); }
        } else {
            if let Some(birth) = self.projection.birth.as_ref() {
                if !birth.matches(operation, &receipt, maximum_bytes, cx) { return Err(ValueError::invariant("projection capture changed its original request").into()); }
            } else {
                if !ProjectionCaptureBirth::admit(operation, receipt, maximum_bytes, &mut self.projection.birth, cx)? { return Ok(false); }
                return Ok(false);
            }
            let birth = self.projection.birth.as_mut().expect("projection birth remains owned");
            if !birth.advance(store, cx)? { return Ok(false); }
            if !birth.take_ready(&mut self.projection.ready, cx)? { return Ok(false); }
            return Ok(false);
        }
        if self.projection_mount_owner.is_none() {
            let Some(mount) = ProjectionMount::admit(instance, actor, cx)? else { return Ok(false); };
            self.projection_mount_owner = Some(mount);
            return Ok(false);
        }
        let mount = self.projection_mount_owner.as_ref().expect("projection mount remains owned");
        if !mount.source.matches(cx) || mount.meta.as_ref().is_some_and(|meta| meta.instance_id != instance || &meta.actor != actor) { return Err(ValueError::invariant("projection mount changed its original metadata").into()); }
        Ok(true)
    }
}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static> EnvelopeJobs<A, M> {
    /// 📭️ Reports that every original projection owner and receipt has been returned.
    pub fn projection_capture_terminal_is_empty(&self) -> bool {
        let p = &self.projection;
        self.projection_mount_owner.is_none() && p.identity.is_none() && p.ack.is_none() && p.cancel.is_none() && p.birth.is_none() && p.ready.is_none() && p.producer.is_none()
            && p.registry.terminal_is_empty() && p.mount.is_none() && p.payload.is_none() && p.mailbox.is_none()
            && p.authority.is_none() && p.witness.is_none() && p.read.is_none() && p.read_close.is_none()
    }

    /// 📏️ Quotes the next exact retained owner in the projection close frontier.
    pub fn projection_capture_close_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        use semio_framework_job::InteractiveJob;
        use semio_framework_value::RetirementDemand;
        let p = &self.projection;
        if let Some(mailbox) = p.mailbox.as_ref() {
            return if mailbox.terminal_is_empty() { Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<semio_plugin_decl_app::tool_contract::ProjectionCaptureMailbox>>(), depth: 1, ..Default::default() }) } else { mailbox.close_demand() };
        }
        if p.payload.is_some() { return Ok(semio_plugin_decl_app::tool_contract::ProjectionCaptureMailbox::admission_demand()); }
        if let Some(producer) = p.producer.as_ref() {
            return if producer.terminal_is_empty() { Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<ProjectionCaptureProducer<A::Snapshot>>>(), depth: 1, ..Default::default() }) } else { Ok(RetirementDemand { copy_bytes: producer.next_close_copy_byte_demand()?, capacity_bytes: producer.next_close_capacity_byte_demand(body)?, release_bytes: producer.next_close_release_byte_demand()?, depth: producer.next_close_depth_demand()? }) };
        }
        if let Some(mount) = self.projection_mount_owner.as_ref() { return mount.close_demand(body); }
        if !p.registry.terminal_is_empty() { return Ok(store::ProjectionReceiptRegistry::<A::Snapshot>::transfer_demand()); }
        if p.authority.is_some() { return Ok(store::ProjectionReceiptAuthority::<A::Snapshot>::admission_demand()); }
        if p.witness.is_some() { return Ok(store::ProjectionPackWitness::<A::Snapshot>::read_transfer_demand()); }
        if p.read.is_some() || p.read_close.is_some() { return semio_plugin_ownership::bounded_ownership::plugin_typed_owner_demand(&p.read, &p.read_close, body); }
        if p.mount.is_some() { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<semio_framework_job::OperationId>>(), depth: 1, ..Default::default() }); }
        if let Some(birth) = p.birth.as_ref() {
            return if birth.terminal_is_empty() { Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<ProjectionCaptureBirth<A::Snapshot>>>(), depth: 1, ..Default::default() }) } else { birth.close_demand(body) };
        }
        if p.ready.is_some() { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<ProjectionCaptureBirth<A::Snapshot>>>() + std::mem::size_of::<Option<ProjectionCaptureReady<A::Snapshot>>>(), depth: 1, ..Default::default() }); }
        if p.identity.is_some() { return Ok(RetirementDemand { copy_bytes: std::mem::size_of_val(&p.identity), depth: 1, ..Default::default() }); }
        if p.cancel.is_some() { return Ok(RetirementDemand { copy_bytes: std::mem::size_of_val(&p.cancel), depth: 1, ..Default::default() }); }
        if p.ack.is_some() { return Ok(RetirementDemand { copy_bytes: std::mem::size_of_val(&p.ack), depth: 1, ..Default::default() }); }
        Ok(Default::default())
    }

    /// ♻️ Returns one projection owner under the original Source and its funded retirement turn.
    pub fn projection_capture_close_step(&mut self, cx: &mut StepContext<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
        use semio_framework_job::{InteractiveJob, close_original_effect_step, close_original_retained_step};
        use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, RetirementPollExit};
        if self.projection.ready.as_ref().is_some_and(|owner| !owner.owns_source(cx))
            || self.projection.birth.as_ref().is_some_and(|owner| !owner.owns_source(cx))
            || self.projection.identity.as_ref().is_some_and(|(source, _, _, _)| !source.matches(cx))
            || self.projection.ack.as_ref().is_some_and(|(source, _)| !source.matches(cx))
            || self.projection.cancel.as_ref().is_some_and(|(source, _)| !source.matches(cx)) {
            return Err(ValueError::invariant("projection close changed its original Source").into());
        }
        let before = cx.retained_progress();
        if let Some(mailbox) = self.projection.mailbox.as_mut() {
            mailbox.begin_close();
            if mailbox.terminal_is_empty() {
                let demand = self.projection_capture_close_demands(cx.retained_grant().maximum_copy_bytes)?;
                close_original_retained_step(cx, demand, |_| { self.projection.mailbox = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 } })?;
            } else {
                let demand = mailbox.close_demand()?;
                cx.with_original_retirement(|cx| close_original_effect_step(cx, demand, |effect| semio_framework_value::RetainedWorkPoll::Complete(mailbox.close_step(effect))))?;
            }
        } else if self.projection.payload.is_some() {
            let (operation, _, receipt) = self.projection_capture_identity(cx).ok_or_else(|| ValueError::invariant("projection payload changed its original Source"))?;
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if let Some((mailbox, progress)) = semio_plugin_decl_app::tool_contract::ProjectionCaptureMailbox::admit(operation, receipt, &mut self.projection.payload, cx.retained_grant())? {
                self.projection.mailbox = Some(mailbox); cx.consume_retained(progress)?; cx.consume_fuel(1);
            }
        } else if let Some(producer) = self.projection.producer.as_mut() {
            producer.begin_close();
            if producer.terminal_is_empty() {
                let demand = self.projection_capture_close_demands(cx.retained_grant().maximum_copy_bytes)?;
                close_original_retained_step(cx, demand, |_| { self.projection.producer = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 } })?;
            } else { producer.close_step(cx)?; }
        } else if let Some(mount) = self.projection_mount_owner.as_mut() {
            if !mount.input_is_empty() { mount.close_input(cx)?; }
            else { cx.with_original_retirement(|cx| ProjectionMount::retire(&mut self.projection_mount_owner, cx))?; }
        } else if !self.projection.registry.terminal_is_empty() {
            let demand = store::ProjectionReceiptRegistry::<A::Snapshot>::transfer_demand();
            cx.with_original_retirement(|cx| close_original_effect_step(cx, demand, |effect| {
                let result = self.projection.registry.take(&mut self.projection.authority, effect).map(RetainedCloneStep::Progress).map_err(Into::into);
                RetirementPollExit::settle(effect, result)
            }))?;
        } else if self.projection.authority.is_some() {
            let demand = store::ProjectionReceiptAuthority::<A::Snapshot>::admission_demand();
            cx.with_original_retirement(|cx| close_original_effect_step(cx, demand, |effect| {
                let result = self.projection.authority.as_mut().expect("projection authority remains owned").take_witness(effect).map(|taken| match taken {
                    Some((witness, mut progress)) => { self.projection.witness = Some(witness); self.projection.authority = None; progress.copied_bytes += std::mem::size_of::<store::ProjectionReceiptAuthority<A::Snapshot>>(); RetainedCloneStep::Progress(progress) }
                    None => RetainedCloneStep::Progress(Default::default()),
                }).map_err(Into::into);
                RetirementPollExit::settle(effect, result)
            }))?;
        } else if self.projection.witness.is_some() {
            let demand = store::ProjectionPackWitness::<A::Snapshot>::read_transfer_demand();
            cx.with_original_retirement(|cx| close_original_effect_step(cx, demand, |effect| {
                let result = store::ProjectionPackWitness::take_read(&mut self.projection.witness, &mut self.projection.read, effect).map(RetainedCloneStep::Progress).map_err(Into::into);
                RetirementPollExit::settle(effect, result)
            }))?;
        } else if self.projection.read.is_some() || self.projection.read_close.is_some() {
            let demand = self.projection_capture_close_demands(cx.retained_grant().maximum_copy_bytes)?;
            cx.with_original_retirement(|cx| close_original_effect_step(cx, demand, |effect| semio_plugin_ownership::bounded_ownership::plugin_typed_owner_original(&mut self.projection.read, &mut self.projection.read_close, effect)))?;
        } else if self.projection.mount.is_some() {
            let demand = self.projection_capture_close_demands(cx.retained_grant().maximum_copy_bytes)?;
            close_original_retained_step(cx, demand, |_| { self.projection.mount = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 } })?;        } else if let Some(birth) = self.projection.birth.as_mut() {
            birth.begin_close();
            if birth.terminal_is_empty() {
                let demand = self.projection_capture_close_demands(cx.retained_grant().maximum_copy_bytes)?;
                close_original_retained_step(cx, demand, |_| { self.projection.birth = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 } })?;
            } else { birth.close_step(cx)?; }
        } else if self.projection.ready.is_some() {
            ProjectionCaptureBirth::reclaim_ready(&mut self.projection.ready, &mut self.projection.birth, cx)?;

        } else if self.projection.identity.is_some() {
            let demand = self.projection_capture_close_demands(cx.retained_grant().maximum_copy_bytes)?;
            close_original_retained_step(cx, demand, |_| { self.projection.identity = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 } })?;
        } else if self.projection.cancel.is_some() {
            let demand = self.projection_capture_close_demands(cx.retained_grant().maximum_copy_bytes)?;
            close_original_retained_step(cx, demand, |_| { self.projection.cancel = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 } })?;
        } else if self.projection.ack.is_some() {
            let demand = self.projection_capture_close_demands(cx.retained_grant().maximum_copy_bytes)?;
            close_original_retained_step(cx, demand, |_| { self.projection.ack = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 } })?;
        }
        let progress = semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?;
        Ok(if self.projection_capture_terminal_is_empty() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
    }
}
