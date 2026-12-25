//! 🧬️ Ephemeral publication uses the same original retained semantics and central diff producer as document publication.
use super::*;
use std::mem::{size_of,ManuallyDrop};
use semio_os_store_replay_operation::native::ReplyStash;
use semio_framework_value::retained_clone::{RetainedOwnedProjectionAdmission,OriginalEffectAction,OriginalProjectionFrame,OriginalProjectionFramePhase};
use semio_framework_value::{ArtifactOwnedValueRetirementFactory,FactoryAuthority,ErasedSnapshotRetirement,OriginalRetirementControl,RetainedCloneSource,RetainedOwnedProjection,retained_clone::{RetainedCloneClose,RetainedCloneSourceAdmission,retained_clone_grant_admits}};
use semio_framework_value_factory::owned::FactoryOwnedSourceAuthority;
use semio_framework_value_snapshot_read::{SnapshotRead,CapturedSnapshotSource};
use semio_os_store_replay_operation::{ArtifactDerivedOperation,ArtifactDerivedOperationMode,ArtifactReplayPreparationFactory,ArtifactReplayPreparationRequest,ArtifactReplayPreparationTask,ArtifactReplayPreparationContext,ArtifactReplayPreparationMode};

#[derive(semio_framework_value::FactoryPayloadRetirement)]
struct Factory<P:'static,M:Sync+'static>{#[factory_child] snapshots:Arc<dyn ArtifactOwnedValueRetirementFactory<P>>,#[factory_child] mutations:Arc<dyn ArtifactOwnedValueRetirementFactory<M>>,#[factory_child] semantics:Arc<dyn ArtifactReplayPreparationFactory<P,M>>}

struct Preparation<P:Send+Sync+'static,M:Send+Sync+'static>{
 base:ManuallyDrop<Option<SnapshotRead<P>>>,mutation:ManuallyDrop<Option<M>>,
 authority:ManuallyDrop<Option<FactoryOwnedSourceAuthority<M>>>,admission:ManuallyDrop<Option<RetainedCloneSourceAdmission<M,FactoryOwnedSourceAuthority<M>>>>,source:ManuallyDrop<Option<RetainedCloneSource<M,FactoryOwnedSourceAuthority<M>>>>,input:ManuallyDrop<Option<RetainedOwnedProjection<M>>>,projecting:RetainedOwnedProjectionAdmission<M>,reply:ReplyStash<ValueError>,take_reply:ReplyStash<ValueError>,
 native:ManuallyDrop<Option<ArtifactDerivedOperation<P,M>>>,prepared:ManuallyDrop<Option<store::ArtifactEphemeralOneItemPrepared<P>>>,
 captured:ManuallyDrop<Option<CapturedSnapshotSource<P>>>,retirement:RetainedCloneClose,active:ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,
 snapshots:ManuallyDrop<Option<Arc<dyn ArtifactOwnedValueRetirementFactory<P>>>>,mutations:ManuallyDrop<Option<Arc<dyn ArtifactOwnedValueRetirementFactory<M>>>>,semantics:ManuallyDrop<Option<Arc<dyn ArtifactReplayPreparationFactory<P,M>>>>,factories:[Option<FactoryAuthority>;5],
 context:ArtifactReplayPreparationContext,checkpoint:store::os_store::one_item::ArtifactStoreOneItemCheckpoint,original:Option<(semio_framework_value_native_owned::NativeAllocationIdentity,Option<u64>)>,phase:u8,closing:bool,
 projection:Option<OriginalProjectionFrame<M,FactoryOwnedSourceAuthority<M>>>,projection_action:Option<OriginalEffectAction<RetainedCloneStep,ValueError>>,
}
fn staged_outcome(poll:semio_framework_value::RetainedWorkPoll<RetainedCloneStep,ValueError>)->semio_framework_value::RetainedWorkOutcome{match poll{semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn,semio_framework_value::RetainedWorkPoll::Pending{work}=>semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work}}}
fn value_poll<E:Into<semio_framework_value::RetirementPollExit>>(poll:semio_framework_value::RetainedWorkPoll<RetainedCloneStep,E>)->Result<RetainedCloneStep,semio_framework_value::RetirementPollExit>{match poll{semio_framework_value::RetainedWorkPoll::Pending{work}=>Err(semio_framework_value::RetirementPollExit::Pending(work)),semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn.result.map_err(Into::into)}}
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,message)}
fn header<T>()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<T>(),depth:1,..Default::default()}}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,released_bytes:d.release_bytes}}
impl<P:Send+Sync+'static,M:Send+Sync+'static> Factory<P,M>{
 fn construct(&self,request:store::ArtifactEphemeralOneItemPreparationRequest<P,M>)->Result<Preparation<P,M>,store::ArtifactEphemeralOneItemPreparationRequest<P,M>>{
  if matches!(request.base.0,store::ArtifactEphemeralBaseOwner::Transient(_)){return Err(request);}
  let base=match request.base.0{store::ArtifactEphemeralBaseOwner::Presence(read)|store::ArtifactEphemeralBaseOwner::TransientRead(read)=>read,store::ArtifactEphemeralBaseOwner::Transient(_)=>unreachable!()};
  Ok(Preparation{base:ManuallyDrop::new(Some(base)),mutation:ManuallyDrop::new(Some(request.mutation)),authority:ManuallyDrop::new(None),admission:ManuallyDrop::new(None),source:ManuallyDrop::new(None),input:ManuallyDrop::new(None),projecting:Default::default(),reply:Default::default(),take_reply:Default::default(),native:ManuallyDrop::new(None),prepared:ManuallyDrop::new(None),captured:ManuallyDrop::new(None),retirement:Default::default(),active:ManuallyDrop::new(None),snapshots:ManuallyDrop::new(Some(Arc::clone(&self.snapshots))),mutations:ManuallyDrop::new(Some(Arc::clone(&self.mutations))),semantics:ManuallyDrop::new(Some(Arc::clone(&self.semantics))),factories:Default::default(),context:ArtifactReplayPreparationContext{mode:ArtifactReplayPreparationMode::Prefix,operation_index:0,generation:request.generation.0,base_revision:[0;32]},checkpoint:Default::default(),original:None,phase:0,closing:false,projection:None,projection_action:None})
 }
}
impl<P:Send+Sync+'static,M: ::semio_os_kernel::StoreMutationFor<P>> store::ArtifactEphemeralOneItemPreparationFactory<P,M> for Factory<P,M>{
 fn preflight(&self,_:&M)->Result<store::os_store::one_item::ArtifactStoreOneItemFootprint,String>{Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_ephemeral_item(size_of::<M>()))}
 fn begin(&self,request:store::ArtifactEphemeralOneItemPreparationRequest<P,M>)->Result<Box<dyn store::ArtifactEphemeralOneItemPreparation<P,M>>,store::ArtifactEphemeralOneItemPreparationRequest<P,M>>{self.construct(request).map(|owner|Box::new(owner)as Box<dyn store::ArtifactEphemeralOneItemPreparation<P,M>>)}
}
impl<P:Send+Sync+'static,M:Send+Sync+'static> Preparation<P,M>{
 fn demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  Ok(match self.phase{
   0=>header::<FactoryOwnedSourceAuthority<M>>(),
   1=>self.admission_demand()?,
   2=>self.projecting.demand(self.source.as_ref().ok_or_else(||invalid("transient publication source is absent"))?.try_borrow()?)?,
   7=>self.projecting.take_demand()?,
   3=>{let mut d=self.semantics.as_ref().ok_or_else(||invalid("ephemeral original semantic issuer absent"))?.preparation_birth_demand();d.copy_bytes+=size_of::<ArtifactDerivedOperation<P,M>>()+size_of::<ArtifactReplayPreparationRequest<P,M>>();Ok::<_,ValueError>(d)?},
   4=>self.native.as_ref().ok_or_else(||invalid("ephemeral original semantic owner absent"))?.demands(self.context.generation,self.context.base_revision,body,u64::MAX)?,
   5=>header::<store::ArtifactEphemeralOneItemPrepared<P>>(),
   _=>Default::default(),
  })
 }

 /// 🪜️ Quotes the next admission action: a staged projection stage, the original refusal's handback, the published source or the next bounded admission.
 fn admission_demand(&self)->Result<RetirementDemand,ValueError>{
  let a=self.admission.as_ref().ok_or_else(||invalid("ephemeral original source admission absent"))?;
  if let Some(stage)=a.projection_stage(&self.projection)?{return Ok(a.projection_stage_quote(&self.projection,stage)?.0)}
  if a.projection_result()==Some(false){return Ok(a.take_projection_failure_demand())}
  a.next_demand()
 }
 /// ↩️ Quotes the close of the admission, including any projection the cancelled turn left in flight.
 fn admission_close_demand(&self)->Result<RetirementDemand,ValueError>{
  let a=self.admission.as_ref().ok_or_else(||invalid("ephemeral original source admission absent"))?;
  if let Some(frame)=self.projection.as_ref(){return match frame.phase()?{
   OriginalProjectionFramePhase::Drive if self.projection_action.is_some()=>Ok(frame.projection_demand()),
   OriginalProjectionFramePhase::Drive|OriginalProjectionFramePhase::TransferProducer=>frame.producer_transfer_demand(),
   OriginalProjectionFramePhase::AcceptAnswer=>a.projection_answer_demand(frame),
   OriginalProjectionFramePhase::ReturnOwner=>a.return_projection_owner_demand(frame),
   OriginalProjectionFramePhase::Finish=>Ok(a.finish_projection_demand()),
  }}
  if a.phase()=="ready"{return a.next_demand()}
  match a.projection_result(){Some(true)=>return Ok(a.discard_projection_demand()),Some(false)=>return Ok(a.take_projection_failure_demand()),None=>{}}
  a.next_return_demand()
 }
 /// 🧯️ Hands the original refusal of a failed projection back to the caller.
 fn projected_failure(admission:&mut RetainedCloneSourceAdmission<M,FactoryOwnedSourceAuthority<M>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome{
  let mut failure=None;
  let turn=admission.take_projection_failure(&mut failure,effect);
  semio_framework_value::RetainedWorkOutcome{result:turn.result.and_then(|step|match failure{Some(error)=>Err(error.with_retained_progress(step.progress())),None=>Ok(step)}),work:turn.work}
 }
 fn empty(&self)->bool{self.base.is_none()&&self.mutation.is_none()&&self.authority.is_none()&&self.admission.is_none()&&self.source.is_none()&&self.input.is_none()&&self.projecting.terminal_is_empty()&&self.projection.is_none()&&self.projection_action.is_none()&&self.native.is_none()&&self.prepared.is_none()&&self.captured.is_none()&&self.retirement.is_empty()&&self.active.is_none()&&self.snapshots.is_none()&&self.mutations.is_none()&&self.semantics.is_none()&&self.factories.iter().all(Option::is_none)}
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if let Some(owner)=self.native.as_ref(){return if owner.terminal_is_empty(){Ok(header::<Option<ArtifactDerivedOperation<P,M>>>())}else{owner.demands(self.context.generation,self.context.base_revision,body,u64::MAX)};}
  if let Some(owner)=self.active.as_ref(){return semio_framework_value::factory_ticket_demands(owner,body);}
  if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<CapturedSnapshotSource<P>>(false,&None,body);}
  if !self.projecting.terminal_is_empty(){return self.projecting.close_demand(body);}
  if let Some(owner)=self.input.as_ref(){return if owner.terminal_is_empty(){Ok(header::<Option<RetainedOwnedProjection<M>>>())}else{owner.close_demand(body)};}
  if let Some(owner)=self.source.as_ref().filter(|_|self.admission.is_none()){return if owner.terminal_is_empty(){Ok(header::<Option<RetainedCloneSource<M,FactoryOwnedSourceAuthority<M>>>>())}else{owner.next_close_demand(body)};}
  if self.admission.is_some(){return self.admission_close_demand();}
  if self.authority.is_some(){return self.retirement.next_owner_demands::<FactoryOwnedSourceAuthority<M>>(true,&None,body);}
  if self.base.is_some(){return Ok(CapturedSnapshotSource::<P>::constructor_demand());}
  if self.captured.is_some(){return self.retirement.next_owner_demands::<CapturedSnapshotSource<P>>(true,&None,body);}
  if self.mutation.is_some(){return Ok(semio_framework_value::FactoryOwnedRetirement::<M>::original_admission_demands(&*self.mutation));}
  if self.prepared.is_some(){return Ok(semio_framework_value::factory::ArcRootRetirement::<P>::admission_demand());}
  if self.snapshots.is_some()||self.mutations.is_some()||self.semantics.is_some(){return Ok(header::<FactoryAuthority>());}
  self.factories.iter().find_map(Option::as_ref).map_or(Ok(Default::default()),|owner|owner.demands(body))
 }
 fn close(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,mut control:Option<&mut dyn OriginalRetirementControl>)->semio_framework_value::OriginalRetirementPoll{
  use semio_framework_value::RetirementPollExit as Exit;
  let result=(||->Result<RetainedCloneStep,Exit>{
  let grant=effect.grant();
  if self.empty(){return Ok(RetainedCloneStep::Complete(Default::default()));}
  let demand=self.close_demand(grant.maximum_copy_bytes)?;if !retained_clone_grant_admits(grant,demand){return Ok(RetainedCloneStep::Progress(Default::default()));}
  if self.original.is_some()&&control.as_ref().is_none_or(|control|self.original!=Some((control.ledger_identity(),control.retirement_recipient_identity()))){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"ephemeral retirement requires its original decoder and recipient").into());}
  if let Some(owner)=self.native.as_mut(){if owner.terminal_is_empty(){self.native.take();Exit::pay(effect,1)?;return Ok(RetainedCloneStep::Progress(progress(demand)));}return Exit::resume(owner.close_step_controlled(body,effect,&mut **control.as_mut().ok_or_else(||invalid("ephemeral native retirement lacks original control"))?)).map(|step|RetainedCloneStep::Progress(step.progress()));}
  if self.active.is_some(){return Exit::resume(match control.as_mut(){Some(control)=>semio_framework_value::close_factory_ticket_controlled(&mut self.active,body,effect,&mut **control),None=>semio_framework_value::close_factory_ticket(&mut self.active,body,effect)}).map(|step|RetainedCloneStep::Progress(step.progress()));}
  if let Some(control)=control.as_mut(){control.charge(demand.capacity_bytes)?;}
  if !self.retirement.is_empty(){return Exit::resume(self.retirement.step_granted(body,effect)).map(|step|RetainedCloneStep::Progress(step.progress()));}
  if !self.projecting.terminal_is_empty(){return Exit::resume(self.projecting.close_step(body,effect)).map(|step|RetainedCloneStep::Progress(step.progress()));}
  if let Some(owner)=self.input.as_mut(){if owner.terminal_is_empty(){self.input.take();Exit::pay(effect,1)?;return Ok(RetainedCloneStep::Progress(progress(demand)));}return Exit::resume(owner.close_step(body,effect)).map(|step|RetainedCloneStep::Progress(step.progress()));}
  if let Some(owner)=self.source.as_mut().filter(|_|self.admission.is_none()){if owner.terminal_is_empty(){self.source.take();Exit::pay(effect,1)?;return Ok(RetainedCloneStep::Progress(progress(demand)));}return Exit::resume(owner.close_step(body,effect)).map(|step|RetainedCloneStep::Progress(step.progress()));}
  if let Some(a)=self.admission.as_mut(){if let Some(frame)=self.projection.as_mut(){let turn=match frame.phase()?{OriginalProjectionFramePhase::Drive if self.projection_action.is_some()=>staged_outcome(a.project_staged(&mut self.projection,&mut self.projection_action,2,effect)),OriginalProjectionFramePhase::Drive|OriginalProjectionFramePhase::TransferProducer=>{let turn=frame.transfer_producer(effect);semio_framework_value::RetainedWorkOutcome{result:turn.result.map(|p|RetainedCloneStep::Progress(p.unwrap_or_default())),work:turn.work}},OriginalProjectionFramePhase::AcceptAnswer=>a.accept_projection(frame,effect),OriginalProjectionFramePhase::ReturnOwner=>a.return_projection_owner(frame,effect),OriginalProjectionFramePhase::Finish=>a.finish_projection(&mut self.projection,effect)};Exit::pay(effect,turn.work)?;return Ok(RetainedCloneStep::Progress(turn.result?.progress()));}if let Some(success)=a.projection_result().filter(|_|a.phase()!="ready"){let turn=if success{a.discard_projection(effect)}else{Self::projected_failure(a,effect)};Exit::pay(effect,turn.work)?;return Ok(RetainedCloneStep::Progress(turn.result?.progress()));}if a.phase()=="ready"{let turn=a.take_output(&mut self.source,effect);Exit::pay(effect,turn.work)?;let step=turn.result?;if a.terminal_is_empty(){self.admission.take();}return Ok(RetainedCloneStep::Progress(step.progress()));}let mut back=None;let turn=a.return_inputs(&mut back,effect);let step=turn.result?;if let Some((authority,()))=back{*self.authority=Some(authority);self.admission.take();}return Ok(RetainedCloneStep::Progress(step.progress()));}
  if let Some(step)=self.retirement.begin_granted(&mut self.authority,effect).result?{return Ok(step);}
  if self.base.is_some(){let turn=CapturedSnapshotSource::admit(&mut self.base,self.snapshots.as_ref().unwrap(),effect);let Some((owner,receipt))=turn.result?else{return Ok(RetainedCloneStep::Progress(Default::default()));};*self.captured=Some(owner);return Ok(RetainedCloneStep::Progress(receipt));}
  if let Some(step)=self.retirement.begin_granted(&mut self.captured,effect).result?{return Ok(step);}
  if self.mutation.is_some(){let mut factory=self.mutations.clone();let step=value_poll(semio_framework_value::FactoryOwnedRetirement::admit_original(&mut self.mutation,&mut factory,&mut self.active,effect))?;return Ok(RetainedCloneStep::Progress(step.progress()));}
  if let Some(prepared)=self.prepared.take(){let mut original=Some(prepared.next_root);let mut factory=self.snapshots.clone();let polled=value_poll(semio_framework_value::factory::ArcRootRetirement::admit_original(&mut original,&mut factory,&mut self.active,effect));if let Some(next_root)=original{*self.prepared=Some(store::ArtifactEphemeralOneItemPrepared{next_root});}let step=polled?;let mut receipt=step.progress();if self.active.is_some(){receipt.copied_bytes+=demand.copy_bytes;}return Ok(RetainedCloneStep::Progress(receipt));}
  if let Some(owner)=self.snapshots.take(){self.factories[0]=Some(FactoryAuthority::new(owner));Exit::pay(effect,1)?;return Ok(RetainedCloneStep::Progress(progress(demand)));}
  if let Some(owner)=self.mutations.take(){self.factories[1]=Some(FactoryAuthority::new(owner));Exit::pay(effect,1)?;return Ok(RetainedCloneStep::Progress(progress(demand)));}
  if let Some(owner)=self.semantics.take(){self.factories[2]=Some(FactoryAuthority::new(owner));Exit::pay(effect,1)?;return Ok(RetainedCloneStep::Progress(progress(demand)));}
  if let Some(slot)=self.factories.iter_mut().find(|slot|slot.is_some()){let Some(owner)=slot.as_mut()else{return Err(invalid("transient publication factory close slot is absent").into())};if owner.terminal_is_empty(){*slot=None;Exit::pay(effect,1)?;return Ok(RetainedCloneStep::Progress(progress(demand)))}return Exit::resume(owner.step(body,effect)).map(|step|RetainedCloneStep::Progress(step.progress()));}
  Err(invalid("ephemeral preparation has no close frontier").into())
  })();Exit::settle(effect,result)}
}
impl<P:Send+Sync+'static,M:Send+Sync+'static> store::ArtifactEphemeralOneItemPreparation<P,M> for Preparation<P,M>{
 fn has_pending_receiving_recovery(&self)->bool{self.native.as_ref().is_some_and(ArtifactDerivedOperation::pending_receiving_recovery)}
 fn pending_receiving_demand(&self)->Option<RetirementDemand>{self.native.as_ref().and_then(ArtifactDerivedOperation::pending_receiving_demand)}
 fn finish_receiving_recovery(&mut self,body:usize,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_,'_>)->semio_framework_value::RetainedWorkOutcome<semio_framework_value::retained_clone::RetainedCloneProgress,semio_framework_value::OriginalReceivingPrimary>{
  let Some(owner)=self.native.as_mut()else{return semio_framework_value::RetainedWorkOutcome{result:Err(invalid("ephemeral native preparation has no pending receiving recovery").into()),work:0}};
  let turn=owner.recover_receiving(body,control);semio_framework_value::RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work}
 }
 fn advance(&mut self,grant:store::os_store::one_item::ArtifactStoreOneItemGrant,receiving:&mut semio_framework_value::NativeDecodeControl<'_>)->Result<store::os_store::one_item::ArtifactStoreOneItemPreparationStep,ValueError>{
  use store::os_store::one_item::ArtifactStoreOneItemPreparationStep as Step;
  if self.closing||!grant.permits_one(){return Ok(Step::Blocked);}
  if self.prepared.is_some(){return Ok(Step::Prepared(self.checkpoint,Default::default()));}
  let grant=grant.retained_grant();let demand=self.demands(grant.maximum_copy_bytes)?;if !retained_clone_grant_admits(grant,demand){return Ok(Step::Blocked);}
  let identity=(receiving.ledger_identity(),receiving.retirement_recipient_identity());if self.original.is_some_and(|prior|prior!=identity){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"ephemeral preparation requires its original decoder and recipient"));}self.original=Some(identity);receiving.checkpoint()?;
  if !matches!(self.phase,1|2|4|7){receiving.admit_turn_capacity(grant.maximum_capacity_bytes)?;receiving.charge(demand.capacity_bytes)?;}
  let receipt=match self.phase{
   0=>{*self.admission=Some(RetainedCloneSource::admission_borrowed(FactoryOwnedSourceAuthority::new(self.mutation.take().ok_or_else(||invalid("transient publication mutation is absent"))?,Arc::clone(self.mutations.as_ref().ok_or_else(||invalid("transient publication mutations are absent"))?))));self.phase=1;progress(demand)},
   1=>{let admission=self.admission.as_mut().ok_or_else(||invalid("ephemeral original source admission absent"))?;let ready=admission.phase()=="ready";let output=&mut self.source;let frame=&mut self.projection;let action=&mut self.projection_action;let work=match admission.projection_stage(&*frame)?{Some(stage)=>admission.projection_stage_quote(&*frame,stage)?.1,None=>if admission.projection_result()==Some(false){1}else if ready{admission.take_output_work_demand().max(1)}else{admission.advance_work_demand()?.max(1)}};match receiving.with_allocated_effect(demand,work,|_,effect|match admission.projection_stage(&*frame){Err(error)=>semio_framework_value::RetainedWorkOutcome{result:Err(error),work:0},Ok(Some(stage))=>staged_outcome(admission.project_staged(frame,action,stage,effect)),Ok(None)=>if admission.projection_result()==Some(false){Self::projected_failure(admission,effect)}else if ready{admission.take_output(&mut **output,effect)}else{admission.advance(effect)}})?{Some(turn)=>{let step=turn.result?;if ready&&self.admission.as_ref().is_some_and(|admission|admission.terminal_is_empty()){self.admission.take();self.phase=2;}step.progress()},None=>return Ok(Step::Blocked)}},
   2=>{let source=self.source.as_ref().ok_or_else(||invalid("transient publication source is absent"))?;let original=source.try_borrow()?;let admission=&mut self.projecting;let stash=&mut self.reply;let work=admission.work_demand(original)?.max(1);let Some(answer)=receiving.with_allocated_effect(demand,work,|_,effect|stash.run(|reply,recover|(if recover{admission.recover_admit(reply)}else{admission.admit(original,effect,reply)}).map(drop)))? else{return Ok(Step::Blocked)};let Some(answer)=answer? else{return Ok(Step::Blocked)};let step=answer?;if matches!(step,RetainedCloneStep::Complete(_)){self.phase=7;}step.progress()},
   7=>{let admission=&mut self.projecting;let stash=&mut self.take_reply;let slot=&mut *self.input;let work=admission.take_work_demand()?.max(1);let Some(answer)=receiving.with_allocated_effect(demand,work,|_,effect|stash.run(|reply,recover|(if recover{admission.recover_take(reply)}else{admission.take(slot,effect,reply)}).map(drop)))? else{return Ok(Step::Blocked)};let Some(answer)=answer? else{return Ok(Step::Blocked)};let step=answer?;if matches!(step,RetainedCloneStep::Complete(_)){self.phase=3;}step.progress()},
   3=>{

    let factory=self.semantics.as_ref().unwrap();let parent=demand.copy_bytes-factory.preparation_birth_demand().copy_bytes;let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-parent,..grant};
    let request=ArtifactReplayPreparationRequest{base:self.base.take().unwrap(),input:self.input.take().unwrap(),context:self.context,snapshots:Arc::clone(self.snapshots.as_ref().unwrap()),mutations:Arc::clone(self.mutations.as_ref().unwrap())};
    match factory.begin(request,child){Ok((cursor,mut receipt))=>{let mut owner=ArtifactDerivedOperation{last_work:0,base:ManuallyDrop::new(None),producer:ManuallyDrop::new(None),registry:None,context:self.context,failed_read:ManuallyDrop::new(None),failed_input:ManuallyDrop::new(None),registry_close:ManuallyDrop::new(None),mode:ArtifactDerivedOperationMode::Provisional,policy:protocol::MergePolicy::default(),task:ManuallyDrop::new(None),task_close:ManuallyDrop::new(None),prepared:ManuallyDrop::new(None),mutation:ManuallyDrop::new(None),retirement:ManuallyDrop::new(None),snapshots:ManuallyDrop::new(Some(Arc::clone(self.snapshots.as_ref().unwrap()))),mutations:ManuallyDrop::new(Some(Arc::clone(self.mutations.as_ref().unwrap()))),factory_pending:Default::default(),factory_close:None,message:0,accepted:true,ready:false,finished:false,closing:false,progress:Default::default()};*owner.task=Some(ArtifactReplayPreparationTask::new(self.context,cursor));*self.native=Some(owner);self.phase=4;receipt.copied_bytes+=parent;receipt},Err((error,request))=>{*self.base=Some(request.base);*self.input=Some(request.input);self.factories[3]=Some(FactoryAuthority::new(request.snapshots));self.factories[4]=Some(FactoryAuthority::new(request.mutations));return Err(error);}}
   },
   4=>{let owner=self.native.as_mut().unwrap();let step=owner.step(self.context.generation,self.context.base_revision,grant.maximum_copy_bytes,grant,receiving,&mut||false).map_err(semio_plugin_ownership::bounded_ownership::plugin_failure_error)?;if owner.is_finished(){self.phase=5;}step.progress()},
   5=>{let owner=self.native.as_mut().unwrap();let next=owner.prepared.as_mut().and_then(|prepared|prepared.next.take());owner.cancel();if let Some(next_root)=next{*self.prepared=Some(store::ArtifactEphemeralOneItemPrepared{next_root});self.phase=6;}else{return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"ephemeral original retained semantics refused its captured base"));}progress(demand)},
   _=>return Err(invalid("ephemeral native preparation has an invalid frontier")),
  };
  if !receipt.fits(grant){return Err(invalid("ephemeral native producer exceeded original grant").with_retained_progress(receipt));}
  self.checkpoint.completed_items=self.checkpoint.completed_items.saturating_add(receipt.copied_items as u32);self.checkpoint.completed_bytes=self.checkpoint.completed_bytes.saturating_add(receipt.copied_bytes as u64);
  Ok(if self.prepared.is_some(){Step::Prepared(self.checkpoint,receipt)}else{Step::Progress(self.checkpoint,receipt)})
 }
 fn checkpoint(&self)->store::os_store::one_item::ArtifactStoreOneItemCheckpoint{self.checkpoint}
 fn prepared(&self)->Option<&store::ArtifactEphemeralOneItemPrepared<P>>{self.prepared.as_ref()}
 fn take_prepared(&mut self)->Option<store::ArtifactEphemeralOneItemPrepared<P>>{self.prepared.take()}
 fn cancel(&mut self){self.begin_close();}
 fn begin_close(&mut self){self.closing=true;if let Some(owner)=self.native.as_mut(){owner.cancel();}}
  fn close_step(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementPoll{self.close(body,effect,None)}
  fn close_step_controlled(&mut self,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,control:&mut dyn OriginalRetirementControl)->semio_framework_value::OriginalRetirementPoll{self.close(body,effect,Some(control))}
 fn requires_original_control(&self)->bool{self.original.is_some()}
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demand(0)?.copy_bytes)}
 fn next_close_capacity_byte_demand(&self,body:usize)->Result<usize,ValueError>{Ok(self.close_demand(body)?.capacity_bytes)}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(self.close_demand(0)?.release_bytes)}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(self.close_demand(0)?.depth)}
 fn terminal_is_empty(&self)->bool{self.empty()}
}
impl<P:Send+Sync+'static,M:Send+Sync+'static> Drop for Preparation<P,M>{fn drop(&mut self){assert!(std::thread::panicking()||self.empty(),"ephemeral native publication abandoned original custody");if self.empty(){unsafe{ManuallyDrop::drop(&mut self.base);ManuallyDrop::drop(&mut self.mutation);ManuallyDrop::drop(&mut self.authority);ManuallyDrop::drop(&mut self.admission);ManuallyDrop::drop(&mut self.source);ManuallyDrop::drop(&mut self.input);ManuallyDrop::drop(&mut self.native);ManuallyDrop::drop(&mut self.prepared);ManuallyDrop::drop(&mut self.captured);ManuallyDrop::drop(&mut self.active);ManuallyDrop::drop(&mut self.snapshots);ManuallyDrop::drop(&mut self.mutations);ManuallyDrop::drop(&mut self.semantics);}}}}
/// 🏭️ Uses the mutation family's existing original retained semantics and intrinsic snapshot issuer.
pub fn bounded_transient_preparation_factory<P,M>()->Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<P,M>>
where P:semio_framework_value_snapshot_projection::SnapshotProjection<Output=P>+::semio_os_kernel::StoreState,M:protocol::RetainedMutation<P>+store::ArtifactCanonicalJsonTree+::semio_os_kernel::StoreMutationFor<P>{
 Arc::new(Factory{snapshots:Arc::new(semio_framework_value_factory::OwnedValueRetirementFactory::<P>::default()),mutations:Arc::new(semio_framework_value_factory::OwnedValueRetirementFactory::<M>::default()),semantics:Arc::new(store::PagedOneItemPreparationFactory::<P,M,store::MutationApplyEdit<P,M>>::default())})
}

/// ❄️ Uses the cold reference semantics of a family whose root is a whole owned value (a derived read model): the preparation applies the mutation's cold diff to a clone of the captured base instead of an original retained projection.
pub fn cold_transient_preparation_factory<P,M>()->Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<P,M>>
where P:Clone+semio_framework_value::retirement::RetireOwned+Send+Sync+'static,M:protocol::Mutation<P>+protocol::ColdMutation<P>+store::ArtifactCanonicalJsonTree+semio_framework_value::retirement::RetireOwned+::semio_os_kernel::StoreMutationFor<P>+Send+Sync+'static{
 Arc::new(Factory{snapshots:Arc::new(semio_framework_value_factory::OwnedValueRetirementFactory::<P>::default()),mutations:Arc::new(semio_framework_value_factory::OwnedValueRetirementFactory::<M>::default()),semantics:Arc::new(store::ColdMutationApplyFactory::<P,M>::default())})
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
