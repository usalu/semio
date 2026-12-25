//! 🏁️ Original finalization request custody and completed Report publication remain in the typed Store owner across turns.
use super::*;
use semio_framework_job::{StepContext,close_original_effect_step,close_original_retained_step};
use semio_os_store_engine_replay::OriginalReplayPublication;
fn work(result:Result<RetainedCloneStep,ValueError>)->semio_framework_value::RetainedWorkOutcome{semio_framework_value::RetainedWorkOutcome{result,work:1}}
fn begun<E>(turn:semio_framework_value::RetainedWorkOutcome<Option<RetainedCloneStep>,E>)->semio_framework_value::RetainedWorkPoll<RetainedCloneStep,E>{semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))),work:turn.work})}
impl<P,Mu> TimeTravelStoreState<P,Mu>where P: store::os_store::serialization::ArtifactStoreSnapshot + ::semio_os_kernel::StoreState,Mu: ::semio_os_kernel::StoreMutationFor<P>{
 /// 📏️ A request handoff moves only existing canonical metadata into this original preallocated Store-state slot.
 pub fn commit_request_demands()->RetirementDemand{RetirementDemand{copy_bytes:2*std::mem::size_of::<store::HistoryFinalization>()+std::mem::size_of::<bool>(),depth:1,..Default::default()}}
 /// 👁️ The actual Store must remain available while any original publisher or request continuation is retained.
 pub fn finalizing(&self)->bool{self.commit_request.is_some()||self.commit_publisher.is_some()||!self.commit_resident.terminal_is_empty()||self.commit_receipt.is_some()||self.commit_outcome.is_some()||self.commit_failure.is_some()||!self.commit_request_close.is_empty()}
 /// 🎟️ Captures the original effect request under the original caller; expensive semantic birth waits for maintenance.
 pub fn commit_finished(&mut self,store:&mut ArtifactStore<P,Mu>,request:&mut Option<store::HistoryFinalization>,actor:Option<&str>,cx:&mut StepContext<'_>)->Result<TimeTravelCommit,Fault>{
  if self.finalizing()||request.is_none(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"completed replay finalization request destination is occupied").into_fault())}let invalid_actor=actor.is_some_and(|actor|actor!=store.local_actor_id().0.as_str());let cancelled=cx.is_cancelled();
  if invalid_actor {  }
  if cancelled {  }
  let d=Self::commit_request_demands();let step=cx.with_original_retirement(|cx|close_original_retained_step(cx,d,|_|{self.commit_request=request.take();self.commit_stage=0;self.commit_closing=cancelled||invalid_actor;self.commit_outcome=invalid_actor.then_some(TimeTravelCommit::Failed);work(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))})).map_err(|failure|{self.commit_failure=Some(failure);self.commit_closing=true;ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original finalization request retained its complete admission failure").into_fault()})?;if step.progress().copied_items==0{return Ok(TimeTravelCommit::Pending)}Ok(TimeTravelCommit::Pending)
 }
 #[cfg(any(test, feature = "artifact-app-testing"))]
 pub(crate) fn original_publication_phase(&self)->Option<u8>{self.commit_publisher.as_ref().map(|owner|owner.preparation_phase())}
 /// 📏️ A contextual close quotes the actual retained publisher and the exact original Store ledgers it returns.
 pub fn commit_close_demands(&self,store:&ArtifactStore<P,Mu>,body:usize)->Result<RetirementDemand,ValueError>{if let Some(owner)=self.commit_publisher.as_ref(){return if owner.terminal_is_empty(){Ok(OriginalReplayPublication::<P,Mu>::boxed_release_demands())}else{owner.close_demands(store,body)}}if !self.commit_resident.terminal_is_empty(){return Ok(self.commit_resident.close_demands(body))}let owner=&self.commit_request_close;if !owner.is_empty(){return owner.demands(body)}if self.commit_request.is_some(){return owner.next_owner_demands::<store::HistoryFinalization>(true,&None,body)}if self.commit_failure.is_some(){return owner.next_owner_demands::<semio_framework_job::OriginalTurnFailure>(true,&None,body)}Ok(RetirementDemand{copy_bytes:std::mem::size_of::<TimeTravelCommit>()+std::mem::size_of::<bool>(),depth:1,..Default::default()})}
 /// 🧳️ An undo or redo Report is still moving into its publisher through [`Self::commit_report`], so no commit driver step may run yet.
 pub fn admitting_report(&self)->bool{self.commit_stage==0&&!self.commit_closing&&(self.commit_publisher.is_some()||!self.commit_resident.terminal_is_empty())}
 /// 🧯️ Retains the complete original refusal without replacing an earlier source or converting its cause.
 pub fn retain_commit_failure(&mut self, failure: semio_framework_job::OriginalTurnFailure) -> Result<(), semio_framework_job::OriginalTurnFailure> {
  if self.commit_failure.is_some() { return Err(failure) }
  self.commit_failure = Some(failure);
  self.commit_closing = true;
  self.commit_outcome = Some(TimeTravelCommit::Failed);
  Ok(())
 }
 /// ♻️ A cancelled authored replay enters the same actual typed retirement queue under its original decoder.
 pub fn retire_authoring_replay(&mut self,store:&mut ArtifactStore<P,Mu>,replay:&mut Option<store::os_store::snapshot_read::ArtifactDerivedReplay<P,Mu>>,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{if replay.is_none(){return Ok(true)}if self.retirements.len()==self.retirements.capacity(){let bytes=(self.retirements.len()+1)*std::mem::size_of::<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>();let release=self.retirements.capacity()*std::mem::size_of::<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>();let d=RetirementDemand{capacity_bytes:bytes,release_bytes:release,depth:1,..Default::default()};close_original_retained_step(cx,d,|_|work(self.retirements.try_reserve_exact(1).map_err(|_|ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed,"original undo retirement queue refused")).map(|_|RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,retained_capacity_bytes:bytes,released_bytes:release,..Default::default()}))))?;return Ok(false)}let grant=cx.retained_grant();
  if let Some(owner)=replay.as_mut().filter(|owner|owner.pending_receiving_recovery()){
   let body=grant.maximum_copy_bytes;let demand=match owner.pending_receiving_demand(){Some(demand)=>demand,None=>store.derived_report_replay_retirement_demands(owner,body)?};
   if cx.retirement_should_yield()||grant.maximum_items==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(false)}
   cx.recover_native_receiving(demand,|native|{
    let turn=owner.recover_receiving(body,native);
    owner.take_preparation_receipt();owner.take_preparation_work();
    turn
   })?;
   return Ok(false)
  }
  let outcome=cx.with_original_effect(grant,|cx,effect|cx.with_native_retirement(|control|store.retire_derived_report_replay_controlled(replay,effect,control)))?;let work=replay.as_mut().and_then(|owner|owner.take_preparation_work());let Some((result,performed))=outcome else{return Ok(false)};if performed!=0{cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX))}else if let Some(work)=work{cx.consume_fuel(work)}let p=match result?{Some((owner,p))=>{self.retirements.push_back(owner);p},None=>replay.as_mut().map_or(Default::default(),|replay|replay.take_preparation_receipt())};if performed==0&&work.is_none(){cx.consume_fuel(p.copied_items as u64)}cx.consume_retained(p)?;Ok(replay.is_none())}
 /// 🧳️ Undo and redo retain their own original completed Report until the same genuine publisher captures it.
 pub fn commit_report(&mut self,store:&ArtifactStore<P,Mu>,result:&mut Option<store::os_store::replay::EditReplayResult<P,Mu>>,request:&mut Option<store::HistoryFinalization>,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  if self.finalizing() && !self.capturing_authored_report(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original time-travel publisher is already occupied").into())}
  let ready=OriginalReplayPublication::admit(store,result,request,cx,&mut self.commit_publisher,&mut self.commit_resident)?;
  if ready{self.commit_stage=1;self.commit_closing=false;}
  Ok(ready || self.commit_publisher.is_some())
 }
 /// 📨️ The author retains the Report until its publisher constructor takes the original.
 pub fn capturing_authored_report(&self)->bool{
  self.commit_request.is_none() && self.commit_publisher.is_none() && !self.commit_closing && !self.commit_resident.terminal_is_empty()
 }
 /// 🪡️ Every preparation, visible decision, acknowledgement and physical return uses the actual current original Job context.
 pub fn step_commit(&mut self, store: &mut ArtifactStore<P, Mu>, cx: &mut StepContext<'_>) -> Result<TimeTravelCommit, semio_framework_job::OriginalTurnFailure> {
   self.step_commit_routed(store, cx, None)
 }

 pub(crate) fn step_commit_routed(&mut self, store: &mut ArtifactStore<P, Mu>, cx: &mut StepContext<'_>, outbound: Option<TimeTravelMemberOutbound<'_>>) -> Result<TimeTravelCommit, semio_framework_job::OriginalTurnFailure> {
  if self.commit_publisher.as_ref().is_some_and(|owner|!owner.matches_caller(cx)){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"native finalization requires its same original caller and decoder recipient").into())}
  let result=(||->Result<TimeTravelCommit,semio_framework_job::OriginalTurnFailure>{
   if !self.finalizing(){return Ok(TimeTravelCommit::Pending)}
    if cx.is_cancelled() && !self.commit_closing {
     self.commit_closing = true;
    }
   if self.commit_closing{
    let turns=cx.retained_grant().maximum_items.min(64);let mut outcome=TimeTravelCommit::Pending;
    for _ in 0..turns{
     if cx.should_yield(){break}
     let before=(cx.retained_progress(),cx.original_work_units_spent());
     outcome=cx.with_original_retirement(|cx|self.close_commit(store,cx))?;
     if outcome!=TimeTravelCommit::Pending||!self.commit_closing||before==(cx.retained_progress(),cx.original_work_units_spent()){break}
    }
    return Ok(outcome)
   }
   match self.commit_stage{
    0=>{let result=OriginalReplayPublication::admit(store,&mut self.finished,&mut self.commit_request,cx,&mut self.commit_publisher,&mut self.commit_resident);match result{Ok(true)=>self.commit_stage=1,Ok(false)=>{},Err(failure)=>{if failure.retained_progress()!=Default::default(){return Err(failure)}self.commit_failure=Some(failure);self.commit_outcome=Some(if self.finished.as_ref().is_some_and(|finished|finished.revision!=store.content_revision()){TimeTravelCommit::Stale}else{TimeTravelCommit::Blocked});self.commit_closing=true;}}},
    1=>{
      let publisher=self.commit_publisher.as_mut().unwrap();
      let turns=cx.retained_grant().maximum_items.min(64);
      for _ in 0..turns {
       if cx.should_yield(){break}
       let before=(cx.retained_progress(),cx.original_work_units_spent(),publisher.preparation_phase());
       if publisher.advance(store,cx)?{self.commit_stage=2;break}
       if before==(cx.retained_progress(),cx.original_work_units_spent(),publisher.preparation_phase()){break}
      }
    },
    2=>{if self.commit_publisher.as_mut().unwrap().publish(store,cx)?{self.commit_stage=3;}},
    3=>{
       if let Some(target) = outbound {
           if !Self::advance_member_outbound(store, target, cx)? { return Ok(TimeTravelCommit::Pending); }
       }
       let grant=cx.retained_grant();let Some((outbound,performed))=cx.with_original_effect(grant,|_,effect|store.advance_original_outbound(effect))?else{return Ok(TimeTravelCommit::Pending)};cx.consume_work(performed);let progress=match &outbound{Ok(Some((_,p)))=>*p,Err(error)=>error.retained_progress(),_=>Default::default()};cx.consume_retained(progress)?;if let Err(error)=outbound{return Err(error.into())}if progress==Default::default(){self.commit_stage=4;}},
    4=>{if self.commit_publisher.as_mut().unwrap().take_receipt(cx,&mut self.commit_receipt)?{self.commit_stage=5;}},
    5=>{if self.commit_publisher.as_mut().unwrap().acknowledge(cx)?{self.commit_stage=6;self.commit_closing=true;}},
    _=>return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"completed replay original driver phase changed").into()),
   }Ok(TimeTravelCommit::Pending)
  })();match result{Ok(outcome)=>Ok(outcome),Err(failure)=>{self.retain_commit_failure(failure)?;Ok(TimeTravelCommit::Pending)}}
 }
 /// 🪆️ Hands the original replay bytes to the composing document's queue before acknowledging the commit.
 fn advance_member_outbound(store: &mut ArtifactStore<P, Mu>, target: TimeTravelMemberOutbound<'_>, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
   use store::os_store::backbone::original_outbox::OriginalBackboneMemberLane;
   let mut parts = store.parts();
   let outbox = &mut parts.wire.original_outbox;
   if outbox.front().is_none() {
       return Ok(true);
   }
   let grant = cx.retained_grant();
   if target.lane.is_none() {
       let step = target.path.steps().last().ok_or_else(|| ValueError::invariant("original replay member path is empty"))?;
       let owner_bytes = target.path.owner_text_bytes();
       let text_bytes = owner_bytes + step.slot.len() + step.child_id.len();
       let demand = RetirementDemand {
           copy_bytes: std::mem::size_of::<OriginalBackboneMemberLane>() + text_bytes,
           capacity_bytes: text_bytes,
           depth: 2,
           ..Default::default()
       };
       if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
           return Ok(false);
       }
       let Some((prepared, work)) = cx.with_original_effect(grant, |_, effect| -> Result<bool, ValueError> {
           if !effect.performed(1)? { return Ok(false); }
           let mut owner = String::with_capacity(owner_bytes);
           target.path.write_owner_text(&mut owner).expect("writing to a String is infallible");
           *target.lane = Some(OriginalBackboneMemberLane { owner, slot: step.slot.clone(), child_id: step.child_id.clone() });
           Ok(true)
       })? else { return Ok(false); };
       cx.consume_work(work);
       if prepared? {
           cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default() })?;
       }
       return Ok(false);
   }
   let Some((result, work)) = cx.with_original_effect(grant, |_, effect| if effect.performed(1)? { outbox.transfer_member_to_channel_step(target.queue, target.lane, grant) } else { Ok(None) })? else {
       return Ok(false);
   };
   cx.consume_work(work);
   match result {
       Ok(Some((_, progress))) => cx.consume_retained(progress)?,
       Ok(None) => {}
       Err(error) => {
           cx.consume_retained(error.retained_progress())?;
           return Err(error.into());
       }
   }
   Ok(false)
 }

 fn close_commit(&mut self,store:&mut ArtifactStore<P,Mu>,cx:&mut StepContext<'_>)->Result<TimeTravelCommit,semio_framework_job::OriginalTurnFailure>{
  if let Some(owner)=self.commit_publisher.as_mut(){if !owner.terminal_is_empty(){owner.close_step(store,cx)?;}else{let d=OriginalReplayPublication::<P,Mu>::boxed_release_demands();close_original_retained_step(cx,d,|_|{self.commit_publisher=None;work(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()})))})?;}return Ok(TimeTravelCommit::Pending)}
  if !self.commit_resident.terminal_is_empty(){self.commit_resident.close_step(cx)?;return Ok(TimeTravelCommit::Pending)}
  if !self.commit_request_close.is_empty(){let owner=&mut self.commit_request_close;let d=owner.demands(cx.retained_grant().maximum_copy_bytes)?;close_original_effect_step(cx,d,|effect|{let body=effect.grant().maximum_copy_bytes;owner.step_granted(body,effect)})?;return Ok(TimeTravelCommit::Pending)}
  if self.commit_request.is_some(){let d=self.commit_request_close.next_owner_demands::<store::HistoryFinalization>(true,&None,cx.retained_grant().maximum_copy_bytes)?;close_original_effect_step(cx,d,|effect|begun(self.commit_request_close.begin_granted(&mut self.commit_request,effect)))?;return Ok(TimeTravelCommit::Pending)}
  if self.commit_failure.is_some(){let d=self.commit_request_close.next_owner_demands::<semio_framework_job::OriginalTurnFailure>(true,&None,cx.retained_grant().maximum_copy_bytes)?;close_original_effect_step(cx,d,|effect|begun(self.commit_request_close.begin_granted(&mut self.commit_failure,effect)))?;return Ok(TimeTravelCommit::Pending)}
  let d=RetirementDemand{copy_bytes:std::mem::size_of::<TimeTravelCommit>()+std::mem::size_of::<bool>(),depth:1,..Default::default()};let mut outcome=TimeTravelCommit::Pending;close_original_retained_step(cx,d,|_|{outcome=self.commit_receipt.take().map_or_else(||self.commit_outcome.take().unwrap_or(TimeTravelCommit::Failed),|receipt|TimeTravelCommit::Finalized{receipt});self.commit_outcome=None;self.commit_closing=false;self.commit_stage=0;work(Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))})?;Ok(outcome)
 }
}
