//! 🫴️ Opens an ordinal Pack using the original local owned-record cursor.
use pack::snapshot::ArtifactDsl;
use semio_framework_dsl_record::{receiving::DslOwnedReceivingRecord, BorrowedDslRecord};
use semio_framework_job::{OriginalTurnFailure, OriginalTurnPrimary, StepContext};
use semio_framework_value::{
    retirement::controlled::ControlledRetirement, ErasedSnapshotRetirement,
    OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant,
    RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll,
    RetirementDemand, ValueError, ValueRefusalKind,
};
use semio_os_store_codec_registry::native_snapshot::OriginalSnapshotRecordReceiving;
use semio_os_store_engine_owners::lifted_operation::{
    MemberSnapshotOpenOperation, MemberSnapshotOpenProgress, MemberSnapshotOpenStep,
};
use semio_os_store_member_open::{
    MemberOpenAdmissionError, MemberOpenDiagnostic, MemberOpenInputStep, MemberOpenPhase,
    MemberOpenProgress, MemberOpenRequest,
};
use std::mem::{size_of, ManuallyDrop};

/// 🧱️ Declares that every owned field and close action completes synchronously in its original local effect.
pub trait LocalMemberSnapshot:
    DslOwnedReceivingRecord + BorrowedDslRecord + ArtifactDsl + Send + Sync + 'static
{
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Frame,
    Receive,
    Retire,
    Ready,
}

/// 📸️ Retains the exact member request, ordinal cursor and typed output through paid closure.
pub struct OriginalOwnedRecordMemberSnapshotOpen<S: LocalMemberSnapshot> {
    request: ManuallyDrop<Option<MemberOpenRequest>>,
    receiver: ManuallyDrop<Option<OriginalSnapshotRecordReceiving<S>>>,
    snapshot: ManuallyDrop<Option<S>>,
    snapshot_close: Option<ControlledRetirement<S>>,
    phase: Phase,
    pending: Option<(RetainedCloneGrant, usize, u64, RetirementDemand)>,
    closing: bool,
    terminal: bool,
    turns: u64,
}

fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"ordinal member open custody changed")}
fn fixed(bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()}}
fn paid(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn fits(g:RetainedCloneGrant,d:RetirementDemand)->bool{semio_framework_value::retained_clone::retained_clone_grant_admits(g,d)}
fn progress_step(p:RetainedCloneProgress)->MemberSnapshotOpenStep{MemberSnapshotOpenStep::Pending(MemberSnapshotOpenProgress{opening:MemberOpenProgress{phase:MemberOpenPhase::Snapshot,completed:0,total:0},retained_progress:p})}
impl<S:LocalMemberSnapshot> OriginalOwnedRecordMemberSnapshotOpen<S>{
    fn step_frame(
        &mut self,
        cx: &mut StepContext<'_>,
        grant: RetainedCloneGrant,
    ) -> Result<MemberSnapshotOpenStep, OriginalTurnFailure> {
        let byte_cost = size_of::<usize>() + size_of::<u64>();
        let frame_cost = size_of::<semio_os_store_member_open::MemberOpenFrame>();
        let phase_cost = size_of::<Phase>();
        if !fits(grant, fixed(10 * byte_cost + frame_cost + phase_cost)) {
            return Ok(progress_step(Default::default()));
        }

        let request = self.request.as_mut().ok_or_else(invalid)?;
        let before = request.input_offset;
        let result = request.step_input(cx);
        let copied = request.input_offset - before;
        let mut progress = paid(fixed(copied * byte_cost + frame_cost));
        let step = match result {
            MemberOpenInputStep::Framed(_) => {
                self.phase = Phase::Receive;
                progress.copied_bytes += phase_cost;
                progress_step(progress)
            }
            MemberOpenInputStep::Pending(_) => progress_step(progress),
            MemberOpenInputStep::Rejected(diagnostic) => {
                MemberSnapshotOpenStep::Rejected(diagnostic)
            }
        };
        cx.consume_retained(progress)?;
        Ok(step)
    }

    /// 🧹️ Closes the decoder's scratch for as long as this grant and turn fund it: one owner per call left a finished
    /// member idling through a turn per owner, long enough for the load to read as stalled.
    fn step_retire(
        &mut self,
        cx: &mut StepContext<'_>,
        grant: RetainedCloneGrant,
    ) -> Result<MemberSnapshotOpenStep, OriginalTurnFailure> {
        let mut spent = RetainedCloneProgress::default();
        while !self.receiver.as_ref().ok_or_else(invalid)?.terminal_is_empty() {
            let left = RetainedCloneGrant {
                maximum_items: grant.maximum_items.saturating_sub(spent.copied_items),
                maximum_copy_bytes: grant.maximum_copy_bytes.saturating_sub(spent.copied_bytes),
                maximum_capacity_bytes: grant.maximum_capacity_bytes.saturating_sub(spent.retained_capacity_bytes),
                maximum_release_bytes: grant.maximum_release_bytes.saturating_sub(spent.released_bytes),
                ..grant
            }
            .restricted_by(cx.retained_grant());
            let receiver = self.receiver.as_mut().ok_or_else(invalid)?;
            let demand = receiver.close_demands(left.maximum_copy_bytes)?;
            if !fits(left, demand) || cx.should_yield() {
                return Ok(progress_step(spent));
            }
            let Some((poll, performed)) = cx.with_original_source_effect(left, |_, effect| {
                receiver.close_poll(left.maximum_copy_bytes, effect)
            })? else {
                return Ok(progress_step(spent));
            };
            let turn = match poll {
                RetainedWorkPoll::Pending { work } => RetainedWorkOutcome {
                    result: Ok(RetainedCloneStep::Progress(Default::default())),
                    work: work.max(performed),
                },
                RetainedWorkPoll::Complete(turn) => RetainedWorkOutcome {
                    result: turn.result,
                    work: turn.work.max(performed),
                },
            };
            let progress = semio_framework_job::receive_original_receiving_work(cx, turn)?.progress();
            if progress == RetainedCloneProgress::default() {
                return Ok(progress_step(spent));
            }
            spent = spent.saturating_add(progress);
        }
        if spent != RetainedCloneProgress::default() {
            return Ok(progress_step(spent));
        }

        let demand = fixed(size_of::<Option<OriginalSnapshotRecordReceiving<S>>>() + size_of::<Phase>());
        if !fits(grant, demand) {
            return Ok(progress_step(Default::default()));
        }
        let Some((turn, _)) = cx.with_original_source_effect(grant, |_, effect| {
            let result = effect.performed(1).map(|admitted| {
                let progress = if admitted {
                    self.receiver.take();
                    self.phase = Phase::Ready;
                    paid(demand)
                } else {
                    Default::default()
                };
                RetainedCloneStep::Progress(progress)
            });
            RetainedWorkOutcome { result, work: effect.performed_work() }
        })? else {
            return Ok(progress_step(Default::default()));
        };
        let step = semio_framework_job::receive_original_receiving_work(cx, turn)?;
        if self.phase == Phase::Ready {
            return Ok(MemberSnapshotOpenStep::Ready);
        }
        Ok(progress_step(step.progress()))
    }

 fn step_take(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<MemberSnapshotOpenStep, OriginalTurnFailure> {
  let mut demand = self.receiver.as_ref().ok_or_else(invalid)?.take_demand()?;
  demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Phase>()).ok_or_else(invalid)?;
  if !fits(grant, demand) { return Ok(progress_step(Default::default())); }
  let Some(((result, work), _)) = cx.with_original_source_effect(grant, |_, effect| {
   let result = match effect.performed(1) {
    Ok(true) => self.receiver.as_mut().unwrap().take_into(&mut self.snapshot, grant).and_then(|mut progress| {
     if self.snapshot.is_some() {
      progress.copied_bytes = progress.copied_bytes.checked_add(size_of::<Phase>()).ok_or_else(invalid)?;
      self.phase = Phase::Retire;
     }
     Ok(progress)
    }),
    Ok(false) => Ok(Default::default()),
    Err(error) => Err(error),
   };
   (result, effect.performed_work())
  })? else { return Ok(progress_step(Default::default())); };
  let step = semio_framework_job::receive_original_receiving_work(cx, RetainedWorkOutcome { result: result.map(RetainedCloneStep::Progress), work })?;
  Ok(progress_step(step.progress()))
 }

 fn step_receive(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<MemberSnapshotOpenStep, OriginalTurnFailure> {
  let source = self.request.as_ref().ok_or_else(invalid)?.original_snapshot_source(cx).map_err(semio_os_store_member_open::source_admission::diagnostic_error)?;
  let demand = match self.pending {
   Some((_, _, _, demand)) => demand,
   None => match self.receiver.as_ref() {
    Some(receiver) => receiver.demands(&source, grant.maximum_copy_bytes)?,
    None => fixed(size_of::<OriginalSnapshotRecordReceiving<S>>()),
   },
  };
  if !fits(grant, demand) { return Ok(progress_step(Default::default())); }
  let mut scope = None;
  let mut reply = None;
  let mut issued = None;
  let mut held = None;
  let pending = self.pending;
  let Some((opened, performed)) = cx.with_original_source_effect(grant, |cx, effect| {
   cx.with_native_receiving_work(&mut scope, demand, |native, offered, work| {
    let available = grant.restricted_by(offered);
    let (selected, body, units, _) = pending.unwrap_or((available, available.maximum_copy_bytes, work, demand));
    if selected.restricted_by(available) != selected || units > work || units == 0 { return Ok(()); }
    issued = Some((selected, body, units, demand));
    if self.receiver.is_none() {
     if !effect.performed(1)? { return Ok(()); }
     reply = Some(match OriginalSnapshotRecordReceiving::<S>::admit(&source, S::envelope_id(), protocol::PackLimits::default(), native, selected) {
      Ok(Some((receiver, progress))) => { *self.receiver = Some(receiver); RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(progress), work: 0 }) },
      Ok(None) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(Default::default()), work: 0 }),
      Err(error) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }),
     });
    } else {
     let mut child = effect.reborrow(selected, units)?;
     let receiver = self.receiver.as_mut().unwrap();
     reply = Some(if pending.is_some() {
      receiver.step_local_poll(&source, native, body, &mut child)
     } else {
      let (poll, resume) = receiver.step_local_batch(&source, native, body, &mut child);
      held = resume;
      poll
     });
    }
    Ok(())
   })
  })? else { return Ok(progress_step(Default::default())); };
  if !opened? { return Ok(progress_step(Default::default())); }
  let scope = scope.ok_or_else(invalid)?;
  if issued.is_none() {
   if scope.is_refused() { return Err(OriginalTurnPrimary::NativeSource(scope).into()); }
   return Ok(progress_step(Default::default()));
  }
  let poll = reply.unwrap_or(RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok(Default::default()), work: 0 }));
  let turn = match poll {
   RetainedWorkPoll::Pending { work } => {
    self.pending = issued;
    RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Default::default())), work: work.max(performed) }
   },
   RetainedWorkPoll::Complete(turn) => {
    self.pending = None;
    RetainedWorkOutcome { result: turn.result.map(RetainedCloneStep::Progress).map_err(OriginalTurnPrimary::Receiving), work: turn.work.max(performed) }
   },
  };
  if held.is_some() { self.pending = held; }
  let source_failed = scope.is_refused();
  let result = semio_framework_job::receive_original_receiving_work(cx, turn);
  if source_failed {
   return match result {
    Ok(step) => Err(OriginalTurnFailure { effects: step.progress(), primary: OriginalTurnPrimary::NativeSource(scope), receipt_refusal: None, context_refusal: None, work_refusal: None }),
    Err(mut failure) => {
     let primary = std::mem::replace(&mut failure.primary, OriginalTurnPrimary::Value(invalid()));
     let child = match primary {
      OriginalTurnPrimary::Receiving(child) => child,
      OriginalTurnPrimary::Value(error) => error.into(),
      other => { failure.primary = other; return Err(failure); },
     };
     let call = match scope.call {
      Ok(()) => Ok(Err(child)),
      Err(call) => Err(semio_framework_value_native_owned::native_decoding::NativeCallFailure { output: Some(Err(child)), operation: call.operation, context: call.context, receipt_refusal: call.receipt_refusal }),
     };
     failure.primary = OriginalTurnPrimary::NativeRetirementSource(semio_framework_job::OriginalNativeReceivingOutcome { call, source_refusal: scope.source_refusal, scope_refusal: scope.scope_refusal, observation_refusal: scope.observation_refusal, settlement_refusal: scope.settlement_refusal });
     Err(failure)
    },
   };
  }
  let step = result?;
  self.turns = self.turns.saturating_add(u64::from(step.progress().copied_items > 0));
  Ok(MemberSnapshotOpenStep::Pending(MemberSnapshotOpenProgress { opening: MemberOpenProgress { phase: MemberOpenPhase::Snapshot, completed: self.turns, total: 0 }, retained_progress: step.progress() }))
 }

 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if self.terminal{return Ok(Default::default())}
  if !self.closing{return Ok(fixed(size_of::<bool>()))}
  if self.pending.is_some(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"ordinal member pending action needs its original Source"))}
  if let Some(receiver)=self.receiver.as_ref(){if !receiver.terminal_is_empty(){return receiver.close_demands(body)}
  return Ok(fixed(size_of::<Option<OriginalSnapshotRecordReceiving<S>>>()));
 }
  if let Some(owner)=self.snapshot_close.as_ref(){if !owner.terminal_is_empty(){return owner.next_demand(body)}
  return Ok(fixed(size_of::<Option<ControlledRetirement<S>>>()));
 }
  if self.snapshot.is_some(){return Ok(fixed(2*size_of::<Option<S>>()+2*size_of::<Option<ControlledRetirement<S>>>()));
 }
  if let Some(request)=self.request.as_ref(){if !request.terminal_is_empty(){return request.next_demand(body)}
  return Ok(fixed(size_of::<Option<MemberOpenRequest>>()));
 }
  Ok(fixed(size_of::<bool>()))
 }
}
impl<S:LocalMemberSnapshot> MemberSnapshotOpenOperation for OriginalOwnedRecordMemberSnapshotOpen<S>{
 type Snapshot=S;
 fn begin_birth_bytes(request:&MemberOpenRequest)->Result<usize,MemberOpenDiagnostic>{request.admitted_expected().map(|_|0)}
 fn begin(request:MemberOpenRequest)->Result<Self,MemberOpenAdmissionError>{if let Err(diagnostic)=request.admitted_expected(){return Err(MemberOpenAdmissionError{diagnostic,request})}
  Ok(Self{request:ManuallyDrop::new(Some(request)),receiver:ManuallyDrop::new(None),snapshot:ManuallyDrop::new(None),snapshot_close:None,phase:Phase::Frame,pending:None,closing:false,terminal:false,turns:0})}
 fn step(&mut self,cx:&mut StepContext<'_>,grant:RetainedCloneGrant)->Result<MemberSnapshotOpenStep,OriginalTurnFailure>{
  if self.closing||self.terminal{return Ok(MemberSnapshotOpenStep::Rejected(MemberOpenDiagnostic::Stale))}
  let request=self.request.as_ref().ok_or_else(invalid)?;
 if let Err(diagnostic)=request.check_step_authority(cx){return Ok(MemberSnapshotOpenStep::Rejected(diagnostic))}
  if cx.should_yield(){return Ok(progress_step(Default::default()))}
  let grant=grant.restricted_by(cx.retained_grant());
  let stage=match self.phase{Phase::Frame=>"member-open.ordinal.frame",Phase::Receive=>"member-open.ordinal.receive",Phase::Retire=>"member-open.ordinal.retire",Phase::Ready=>"member-open.ordinal.ready"};
  cx.set_stage(stage);
  if self.phase==Phase::Frame{return self.step_frame(cx,grant)}
  if self.phase==Phase::Ready{return Ok(MemberSnapshotOpenStep::Ready)}
  if self.phase==Phase::Retire{return self.step_retire(cx,grant)}
  if self.receiver.as_ref().is_some_and(|receiver|receiver.is_ready()){return self.step_take(cx,grant)}
  self.step_receive(cx,grant)
 }
 fn take_ready(&mut self,cx:&mut StepContext<'_>)->Result<Option<(S,MemberOpenRequest)>,OriginalTurnFailure>{if self.phase!=Phase::Ready||self.closing||self.terminal{return Ok(None)}self.request.as_ref().ok_or_else(invalid)?.check_step_authority(cx).map_err(semio_os_store_member_open::source_admission::diagnostic_error)?;
 if self.snapshot.is_none()||self.request.is_none()||self.receiver.is_some()||self.pending.is_some(){return Err(invalid().into())}
  let d=fixed(2*(size_of::<Option<S>>()+size_of::<Option<MemberOpenRequest>>())+size_of::<bool>());
 if !fits(cx.retained_grant(),d)||cx.should_yield(){return Ok(None)}cx.consume_retained(paid(d))?;
 cx.consume_fuel(1);
 let snapshot=self.snapshot.take().ok_or_else(invalid)?;
 let request=self.request.take().ok_or_else(invalid)?;
 self.terminal=true;
 Ok(Some((snapshot,request)))}
}
impl<S:LocalMemberSnapshot> ErasedSnapshotRetirement for OriginalOwnedRecordMemberSnapshotOpen<S>{
 fn native_header_release(&self)->Option<semio_framework_value::RetirementHeaderRelease>{self.terminal_is_empty().then(||unsafe{semio_framework_value::RetirementHeaderRelease::native(self,0,0)})}
 fn next_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demand(0)?.copy_bytes)}fn next_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.close_demand(body)?.capacity_bytes)}fn next_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demand(0)?.release_bytes)}fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(self.close_demand(0)?.depth)}fn next_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.close_demand(body)}
 fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
  let result = (|| -> Result<RetainedCloneStep, semio_framework_value::RetirementPollExit> {
   if self.terminal { return Ok(RetainedCloneStep::Complete(Default::default())); }
   let demand = self.close_demand(body)?;
   if !fits(effect.grant(), demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
   if self.closing {
    if let Some(receiver) = self.receiver.as_mut() {
     if !receiver.terminal_is_empty() { return semio_framework_value::RetirementPollExit::resume(receiver.close_poll(body, effect)); }
    } else if let Some(owner) = self.snapshot_close.as_mut() {
     if !owner.terminal_is_empty() { return semio_framework_value::RetirementPollExit::resume(owner.step(body, effect)); }
    } else if let Some(request) = self.request.as_mut().filter(|_| self.snapshot.is_none()) {
     if !request.terminal_is_empty() { return semio_framework_value::RetirementPollExit::resume(ErasedSnapshotRetirement::close_step(request, body, effect)); }
    }
   }
   if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
   if !self.closing { self.closing = true; }
   else if self.receiver.is_some() { self.receiver.take(); }
   else if self.snapshot_close.is_some() { self.snapshot_close.take(); }
   else if let Some(snapshot) = self.snapshot.take() {
    match ControlledRetirement::new(snapshot) {
     Ok(owner) => self.snapshot_close = Some(owner),
     Err((error, snapshot)) => { *self.snapshot = Some(snapshot); return Err(error.into()); },
    }
   }
   else if self.request.is_some() { self.request.take(); }
   else { self.terminal = true; }
   Ok(if self.terminal { RetainedCloneStep::Complete(paid(demand)) } else { RetainedCloneStep::Progress(paid(demand)) })
  })();
  semio_framework_value::RetirementPollExit::settle(effect, result)
 }
 fn terminal_is_empty(&self)->bool{self.terminal&&self.request.is_none()&&self.receiver.is_none()&&self.snapshot.is_none()&&self.snapshot_close.is_none()&&self.pending.is_none()}
}
impl<S:LocalMemberSnapshot> Drop for OriginalOwnedRecordMemberSnapshotOpen<S>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"ordinal member open abandoned original custody")}}
