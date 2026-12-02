//! 🪢️ Original typed member genesis export and admission under one retained Source.

use crate::local_genesis::MemberGenesisSourceAdmission;
use semio_framework_job::{OriginalCallerSourceParent, OriginalSourceBinding, OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_framework_os_store_member_open::{MemberOpenOperation, MemberOpenRequest};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, RetirementPollExit, ValueError, ValueRefusalKind, close_factory_ticket, factory_ticket_demands};
use semio_framework_value::retirement::{RetireOwned, admit_owned_retirement};
use semio_os_store_text_io::{ArtifactStoreSnapshot, OriginalEncodedArtifactGenesis, OriginalSnapshotPackExport};
use std::mem::{ManuallyDrop, size_of};

/// 🌱️ A source-bound producer of one original member opener and its paid cancellation.
pub trait LocalMemberGenesisStage<O>: Send {
    fn advance_demands(&self, body: usize) -> Result<RetirementDemand, ValueError>;
    fn advance_witness(&self) -> &'static str;
    fn advance(&mut self, parent: &OriginalCallerSourceParent, cx: &mut StepContext<'_>, output: &mut Option<O>) -> Result<bool, OriginalTurnFailure>;
    fn close_step(&mut self, parent: &OriginalCallerSourceParent, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>;
    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError>;
    fn terminal_is_empty(&self) -> bool;
}

/// 🧱️ Builds one typed local snapshot from an owned immutable source under paid turns.
pub trait LocalMemberGenesisProducer<P>: RetireOwned + Send + Sync {
    fn next_demand(&self) -> Result<RetirementDemand, ValueError>;
    fn advance(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError>;
    /// ✅️ The retained output is complete and its original controlled retirement is ready.
    fn ready(&self) -> bool;
    fn take_demand(&self) -> RetirementDemand;
    /// 🫴️ Preserves the original snapshot on refusal and transfers it only with its paid receipt.
    fn take(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<(P, RetainedCloneProgress)>, ValueError>;
}

/// 🪶️ Marks a stage whose typed snapshot is already owned.
#[derive(semio_framework_value::RetireOwned)]
pub struct NoLocalMemberPreparation;
impl<P> LocalMemberGenesisProducer<P> for NoLocalMemberPreparation {
    fn next_demand(&self) -> Result<RetirementDemand, ValueError> { Err(invalid("no local member producer was admitted")) }
    fn advance(&mut self, _: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> { Err(invalid("no local member producer was admitted")) }
    fn ready(&self) -> bool { false }
    fn take_demand(&self) -> RetirementDemand { RetirementDemand::default() }
    fn take(&mut self, _: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<(P, RetainedCloneProgress)>, ValueError> { Err(invalid("no local member producer was admitted")) }
}

/// 🎟️ The typed factory funds its concrete opener and retains the admission unchanged on refusal.
pub type StartLocalMember<P, O> = fn(&mut MemberGenesisSourceAdmission<P>, &mut Option<O>, &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>;
/// 📏️ Quotes the concrete typed member opener before the original admission moves.
pub type StartLocalMemberDemand<P> = fn(&MemberGenesisSourceAdmission<P>) -> Result<RetirementDemand, ValueError>;

/// 📦️ Keeps every original local member owner until opener handoff or paid retirement.
pub struct RetainedLocalMemberGenesis<P: RetireOwned + Sync, O: MemberOpenOperation, G: LocalMemberGenesisProducer<P> = NoLocalMemberPreparation> {
    binding: Option<OriginalSourceBinding>,
    snapshot: ManuallyDrop<Option<P>>,
    producer: ManuallyDrop<Option<G>>,
    request: ManuallyDrop<Option<MemberOpenRequest>>,
    exporter: ManuallyDrop<Option<Box<OriginalSnapshotPackExport>>>,
    token: ManuallyDrop<Option<OriginalEncodedArtifactGenesis<P>>>,
    admission: ManuallyDrop<Option<MemberGenesisSourceAdmission<P>>>,
    opened: ManuallyDrop<Option<O>>,
    retirement: ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,
    schema: &'static str,
    epoch: u64,
    maximum_pack_bytes: usize,
    start: StartLocalMember<P, O>,
    start_demand: StartLocalMemberDemand<P>,
    closing: bool,
}

fn invalid(reason: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, reason) }
fn fixed(copy_bytes: usize, capacity_bytes: usize, release_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, capacity_bytes, release_bytes, depth: 1 } }
fn structural(cx: &mut StepContext<'_>, demand: RetirementDemand, action: impl FnOnce()) -> Result<bool, OriginalTurnFailure> {
    if (if cx.original_retirement_active() { cx.retirement_should_yield() } else { cx.should_yield() }) || cx.fuel_remaining() == 0 || !cx.admit_work_step(demand)? { return Ok(false); }
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, released_bytes: demand.release_bytes };
    cx.consume_retained(progress)?;
    cx.consume_fuel(1);
    action();
    Ok(true)
}

impl<P, O, G> RetainedLocalMemberGenesis<P, O, G>
where P: ArtifactStoreSnapshot + RetireOwned + Send + Sync + 'static, O: MemberOpenOperation + Send + 'static, G: LocalMemberGenesisProducer<P> + 'static {
    /// 📏️ Quotes the fixed stage allocation and transfer of both original inputs.
    pub fn birth_demands() -> RetirementDemand { fixed(size_of::<Self>() + 2 * size_of::<Option<P>>() + 2 * size_of::<Option<MemberOpenRequest>>() + size_of::<Option<Box<dyn LocalMemberGenesisStage<O>>>>(), size_of::<Self>(), 0) }
    /// 📏️ Quotes the fixed stage allocation and transfer of the original producer and request.
    pub fn prepared_birth_demands() -> RetirementDemand { fixed(size_of::<Self>() + 2 * size_of::<Option<G>>() + 2 * size_of::<Option<MemberOpenRequest>>() + size_of::<Option<Box<dyn LocalMemberGenesisStage<O>>>>(), size_of::<Self>(), 0) }

    /// 📥️ Admits both original inputs under the caller's exact Source, retaining them on refusal.
    pub fn admit(snapshot: &mut Option<P>, request: &mut Option<MemberOpenRequest>, schema: &'static str, epoch: u64, maximum_pack_bytes: usize, start: StartLocalMember<P, O>, start_demand: StartLocalMemberDemand<P>, cx: &mut StepContext<'_>, output: &mut Option<Box<dyn LocalMemberGenesisStage<O>>>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() || snapshot.is_none() || request.is_none() { return Err(invalid("local member stage requires both original inputs and an empty destination").into()); }
        semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(snapshot.as_ref().unwrap())?;
        request.as_ref().unwrap().check_step_authority(cx).map_err(semio_framework_os_store_member_open::member_admission_diagnostic)?;
        let binding = OriginalSourceBinding::borrow(cx);
        let demand = Self::birth_demands();
        structural(cx, demand, || {
            *output = Some(Box::new(Self { binding: Some(binding), snapshot: ManuallyDrop::new(snapshot.take()), producer: ManuallyDrop::new(None), request: ManuallyDrop::new(request.take()), exporter: ManuallyDrop::new(None), token: ManuallyDrop::new(None), admission: ManuallyDrop::new(None), opened: ManuallyDrop::new(None), retirement: ManuallyDrop::new(None), schema, epoch, maximum_pack_bytes, start, start_demand, closing: false }));
        })
    }

    /// 📥️ Retains the exact lazy producer and request in one funded stage without a second owner.
    pub fn admit_prepared(producer: &mut Option<G>, request: &mut Option<MemberOpenRequest>, schema: &'static str, epoch: u64, maximum_pack_bytes: usize, start: StartLocalMember<P, O>, start_demand: StartLocalMemberDemand<P>, cx: &mut StepContext<'_>, output: &mut Option<Box<dyn LocalMemberGenesisStage<O>>>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() || producer.is_none() || request.is_none() { return Err(invalid("local member stage requires its producer, request and an empty destination").into()); }
        if !P::controlled_retirement_supported() { return Err(invalid("local member snapshot has no controlled retirement authority").into()); }
        semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(producer.as_ref().unwrap())?;
        request.as_ref().unwrap().check_step_authority(cx).map_err(semio_framework_os_store_member_open::member_admission_diagnostic)?;
        let binding = OriginalSourceBinding::borrow(cx);
        structural(cx, Self::prepared_birth_demands(), || {
            *output = Some(Box::new(Self { binding: Some(binding), snapshot: ManuallyDrop::new(None), producer: ManuallyDrop::new(producer.take()), request: ManuallyDrop::new(request.take()), exporter: ManuallyDrop::new(None), token: ManuallyDrop::new(None), admission: ManuallyDrop::new(None), opened: ManuallyDrop::new(None), retirement: ManuallyDrop::new(None), schema, epoch, maximum_pack_bytes, start, start_demand, closing: false }));
        })
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.binding.is_none_or(|binding| !binding.matches(cx)) { return Err(invalid("local member stage changed its original Source").into()); }
        Ok(())
    }
}

impl<P, O, G> LocalMemberGenesisStage<O> for RetainedLocalMemberGenesis<P, O, G>
where P: ArtifactStoreSnapshot + RetireOwned + Send + Sync + 'static, O: MemberOpenOperation + Send + 'static, G: LocalMemberGenesisProducer<P> + 'static {
    fn advance_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.closing { return Err(invalid("closing local member stage cannot advance")); }
        if self.snapshot.is_none() {
            if let Some(producer) = self.producer.as_ref() { return if producer.ready() { Ok(producer.take_demand()) } else { producer.next_demand() }; }
        }
        if self.snapshot.is_some() && (self.producer.is_some() || self.retirement.is_some()) {
            return if let Some(active) = self.retirement.as_ref() { factory_ticket_demands(active, body) } else { semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(self.producer.as_ref().unwrap()) };
        }
        if self.snapshot.is_some() && self.exporter.is_none() { return Ok(OriginalSnapshotPackExport::capture_demands()); }
        if let Some(exporter) = self.exporter.as_ref() {
            if exporter.ready() { return exporter.take_encoded_genesis_demands::<P>(); }
            return if exporter.terminal_is_empty() { Ok(OriginalSnapshotPackExport::boxed_release_demands()) } else { exporter.advance_demands() };
        }
        if self.admission.is_none() && self.request.is_some() && self.token.is_some() {
            return Ok(fixed(size_of::<MemberGenesisSourceAdmission<P>>() + size_of::<Option<MemberOpenRequest>>() + size_of::<Option<OriginalEncodedArtifactGenesis<P>>>(), 0, 0));
        }
        if let Some(admission) = self.admission.as_ref() {
            if self.opened.is_some() {
                return Ok(if admission.terminal_is_empty() { fixed(size_of::<Option<MemberGenesisSourceAdmission<P>>>(), 0, 0) } else { fixed(2 * size_of::<Option<O>>(), 0, 0) });
            }
            return if admission.ready_for_open() { (self.start_demand)(admission) } else { admission.advance_demands(body) };
        }
        if self.opened.is_some() { return Ok(fixed(2 * size_of::<Option<O>>() + size_of::<Option<OriginalSourceBinding>>(), 0, 0)); }
        Err(invalid("local member stage lost its original owners"))
    }

    fn advance_witness(&self) -> &'static str {
        if self.snapshot.is_none() && self.producer.is_some() { return "member-open.local-genesis.produce"; }
        if self.snapshot.is_some() && (self.producer.is_some() || self.retirement.is_some()) { return "member-open.local-genesis.retire-producer"; }
        if let Some(exporter) = self.exporter.as_ref() {
            return if exporter.ready() { "member-open.local-genesis.transfer-pack" } else { "member-open.local-genesis.export-pack" };
        }
        if self.snapshot.is_some() { return "member-open.local-genesis.capture-pack"; }
        if self.opened.is_some() { return "member-open.local-genesis.handoff"; }
        if let Some(admission) = self.admission.as_ref() {
            return if admission.ready_for_open() { "member-open.local-genesis.start-opener" } else { "member-open.local-genesis.admit-source" };
        }
        "member-open.local-genesis.capture-request"
    }

    fn advance(&mut self, parent: &OriginalCallerSourceParent, cx: &mut StepContext<'_>, output: &mut Option<O>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.closing || output.is_some() { return Err(invalid("local member stage cannot advance while closing or into an occupied output").into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if let Some(request) = self.request.as_ref() { request.check_step_authority(cx).map_err(semio_framework_os_store_member_open::member_admission_diagnostic)?; }
        if self.snapshot.is_none() && self.producer.is_some() {
            let producer = self.producer.as_ref().unwrap();
            let demand = if producer.ready() { producer.take_demand() } else { producer.next_demand()? };
            if !cx.admit_work_step(demand)? { return Ok(false); }
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let Some((result, performed)) = cx.with_original_effect(grant, |_, effect| {
                let producer = self.producer.as_mut().unwrap();
                if producer.ready() {
                    return match producer.take(effect)? { Some((snapshot, progress)) => { *self.snapshot = Some(snapshot); if progress.copied_items == 0 { Err(invalid("local member producer transferred an unpaid snapshot").with_retained_progress(progress)) } else { Ok(RetainedCloneStep::Progress(progress)) } }, None => Ok(RetainedCloneStep::Progress(Default::default())) };
                }
                producer.advance(effect).map(RetainedCloneStep::Progress)
            })? else { return Ok(false); };
            let result = match result { Ok(step) if !step.progress().fits(grant) => Err(invalid("local member producer exceeded its quoted grant").with_retained_progress(step.progress())), result => result };
            if performed == 0 {
                if result.as_ref().is_ok_and(|step| step.progress() == RetainedCloneProgress::default()) { return Ok(false); }
                if let Ok(step) = &result { return semio_framework_os_store_member_open::receive_member_close_performed(cx, Err(invalid("local member producer reported unpaid progress").with_retained_progress(step.progress())), performed).map(|_| false); }
            }
            semio_framework_os_store_member_open::receive_member_close_performed(cx, result, performed)?;
            return Ok(false);
        }
        if self.snapshot.is_some() && (self.producer.is_some() || self.retirement.is_some()) {
            let demand = if let Some(active) = self.retirement.as_ref() { factory_ticket_demands(active, cx.retained_grant().maximum_copy_bytes)? } else { semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(self.producer.as_ref().unwrap())? };
            close_original_effect_step(cx, demand, |effect| {
                if self.retirement.is_some() { return close_factory_ticket(&mut self.retirement, effect.grant().maximum_copy_bytes, effect); }
                let result = admit_owned_retirement(&mut self.producer, effect).result.map(|admitted| RetainedCloneStep::Progress(admitted.map_or_else(RetainedCloneProgress::default, |(owner, progress)| { *self.retirement = Some(owner); progress }))).map_err(Into::into);
                RetirementPollExit::settle(effect, result)
            })?;
            return Ok(false);
        }
        if self.snapshot.is_some() && self.exporter.is_none() {
            let view = self.snapshot.as_ref().and_then(ArtifactStoreSnapshot::native_pack_source).ok_or_else(|| invalid("local member snapshot has no native Pack source"))?;
            OriginalSnapshotPackExport::admit(view, self.epoch, self.maximum_pack_bytes, cx, &mut self.exporter)?;
            return Ok(false);
        }
        if let Some(exporter) = self.exporter.as_mut() {
            if !exporter.ready() && !exporter.terminal_is_empty() {
                let view = self.snapshot.as_ref().and_then(ArtifactStoreSnapshot::native_pack_source).ok_or_else(|| invalid("local member snapshot lost its native Pack source"))?;
                exporter.advance(view, self.epoch, cx)?;
                return Ok(false);
            }
            if exporter.ready() { exporter.take_encoded_genesis(&mut self.snapshot, self.epoch, &mut self.token, cx)?; return Ok(false); }
            let demand = OriginalSnapshotPackExport::boxed_release_demands();
            structural(cx, demand, || { drop(self.exporter.take()); })?;
            return Ok(false);
        }
        if self.admission.is_none() && self.request.is_some() && self.token.is_some() {
            let demand = fixed(size_of::<MemberGenesisSourceAdmission<P>>() + size_of::<Option<MemberOpenRequest>>() + size_of::<Option<OriginalEncodedArtifactGenesis<P>>>(), 0, 0);
            structural(cx, demand, || { *self.admission = Some(MemberGenesisSourceAdmission::new(self.request.take().unwrap(), self.schema, self.token.take().unwrap())); })?;
            return Ok(false);
        }
        if let Some(admission) = self.admission.as_mut() {
            if self.opened.is_some() {
                if !admission.terminal_is_empty() {
                    let done = structural(cx, fixed(2 * size_of::<Option<O>>(), 0, 0), || { *output = self.opened.take(); })?;
                    return Ok(done);
                }
                structural(cx, fixed(size_of::<Option<MemberGenesisSourceAdmission<P>>>(), 0, 0), || { self.admission.take(); })?;
                return Ok(false);
            }
            if !admission.admit_source(parent, cx)? || cx.should_yield() { return Ok(false); }
            let started = (self.start)(admission, &mut self.opened, cx)?;
            if started != self.opened.is_some() { return Err(invalid("local member factory changed its opener handoff contract").into()); }
            return Ok(false);
        }
        if self.opened.is_some() {
            let demand = fixed(2 * size_of::<Option<O>>() + size_of::<Option<OriginalSourceBinding>>(), 0, 0);
            let done = structural(cx, demand, || { *output = self.opened.take(); self.binding = None; })?;
            return Ok(done);
        }
        Err(invalid("local member stage lost its original owners").into())
    }

    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.closing && !self.terminal_is_empty() { return Ok(fixed(size_of::<bool>(), 0, 0)); }
        if let Some(opened) = self.opened.as_ref() {
            return if opened.terminal_is_empty() { Ok(fixed(size_of::<Option<O>>(), 0, opened.terminal_drop_byte_demand().ok_or_else(|| invalid("terminal local opener lost its release quote"))?)) } else { opened.next_demand(body) };
        }
        if let Some(admission) = self.admission.as_ref() { return if admission.terminal_is_empty() { Ok(fixed(size_of::<Option<MemberGenesisSourceAdmission<P>>>(), 0, 0)) } else { admission.retirement_demands(body) }; }
        if let Some(exporter) = self.exporter.as_ref() { return if exporter.terminal_is_empty() { Ok(OriginalSnapshotPackExport::boxed_release_demands()) } else { exporter.close_demands() }; }
        if let Some(active) = self.retirement.as_ref() { return factory_ticket_demands(active, body); }
        if self.request.is_some() { return semio_os_store_read::retirement_owner_demands(&self.request, body); }
        if let Some(token) = self.token.as_ref() { return semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(token); }
        if let Some(snapshot) = self.snapshot.as_ref() { return semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(snapshot); }
        if let Some(producer) = self.producer.as_ref() { return semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(producer); }
        Ok(if self.binding.is_some() { fixed(size_of::<Option<OriginalSourceBinding>>(), 0, 0) } else { RetirementDemand::default() })
    }

    fn close_step(&mut self, parent: &OriginalCallerSourceParent, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(true); }
        self.validate(cx)?;
        if !self.closing { structural(cx, fixed(size_of::<bool>(), 0, 0), || { self.closing = true; })?; return Ok(false); }
        if let Some(opened) = self.opened.as_mut() {
            if !opened.terminal_is_empty() { opened.close_step(parent, cx)?; return Ok(false); }
            let demand = fixed(size_of::<Option<O>>(), 0, opened.terminal_drop_byte_demand().ok_or_else(|| invalid("terminal local opener lost its release quote"))?);
            structural(cx, demand, || { drop(self.opened.take()); })?;
            return Ok(false);
        }
        if let Some(admission) = self.admission.as_mut() {
            if !admission.terminal_is_empty() { admission.close_step(parent, cx)?; return Ok(false); }
            structural(cx, fixed(size_of::<Option<MemberGenesisSourceAdmission<P>>>(), 0, 0), || { self.admission.take(); })?;
            return Ok(false);
        }
        if let Some(exporter) = self.exporter.as_mut() {
            if !exporter.terminal_is_empty() { exporter.close(cx)?; return Ok(false); }
            structural(cx, OriginalSnapshotPackExport::boxed_release_demands(), || { drop(self.exporter.take()); })?;
            return Ok(false);
        }
        let demand = self.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
        if self.retirement.is_some() || self.token.is_some() || self.snapshot.is_some() || self.request.is_some() || self.producer.is_some() {
            close_original_effect_step(cx, demand, |effect| {
                if self.retirement.is_some() { return close_factory_ticket(&mut self.retirement, effect.grant().maximum_copy_bytes, effect); }
                if self.request.is_some() { return semio_os_store_read::retirement_owner_close(&mut self.request, effect); }
                let result = if self.token.is_some() { admit_owned_retirement(&mut self.token, effect).result } else if self.snapshot.is_some() { admit_owned_retirement(&mut self.snapshot, effect).result } else { admit_owned_retirement(&mut self.producer, effect).result };
                RetirementPollExit::settle(effect, result.map(|admitted| RetainedCloneStep::Progress(admitted.map_or_else(RetainedCloneProgress::default, |(owner, progress)| { *self.retirement = Some(owner); progress }))).map_err(Into::into))
            })?;
            return Ok(false);
        }
        structural(cx, demand, || { self.binding = None; })?;
        Ok(self.terminal_is_empty())
    }

    fn terminal_is_empty(&self) -> bool { self.binding.is_none() && self.snapshot.is_none() && self.producer.is_none() && self.request.is_none() && self.exporter.is_none() && self.token.is_none() && self.admission.is_none() && self.opened.is_none() && self.retirement.is_none() }
}

impl<P: RetireOwned + Sync, O: MemberOpenOperation, G: LocalMemberGenesisProducer<P>> Drop for RetainedLocalMemberGenesis<P, O, G> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.binding.is_none() && self.snapshot.is_none() && self.producer.is_none() && self.request.is_none() && self.exporter.is_none() && self.token.is_none() && self.admission.is_none() && self.opened.is_none() && self.retirement.is_none(), "local member stage retains original owners until paid closure");
    }
}
