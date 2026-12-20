//! 🧬️ Genuine retained decision, central preflight, inverse and capability commit share one original issuer.
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use super::{PagedOneItemEdit,PagedOneItemEditStep,PagedOneItemPreparationFactory};
use semio_framework_value_snapshot_projection::snapshot_projection::post::{PagedOneItemPostMode,PagedOneItemPostRead,PagedOneItemPost,OriginalPostHandback};
use semio_framework_value_snapshot_projection::snapshot_projection::SnapshotProjection;
use semio_framework_pack_json::ArtifactCanonicalJsonTree;
use semio_os_store_one_item_publication::{ArtifactStoreOneItemPreparationFactory,native_source::pay};
use semio_os_spr::{RetainedMutation,RetainedMutationOwner,RetainedDiffOwner,RetainedMutationDecisionStep,RetainedDiffPreflightStep,RetainedMutationInverseStep,RetainedMutationCloseContext,retained_mutation_birth_demand,RetainedDiffAdmission,begin_retained_mutation,decide_retained_mutation_into,recover_decide_retained_mutation_into,begin_retained_diff,preflight_retained_diff_into,recover_preflight_retained_diff_into,inverse_retained_mutation_into,recover_inverse_retained_mutation_into,commit_retained_diff};
use protocol::retained::retained_mutation_birth_work;
use semio_framework_value::{retirement::{RetireOwned,controlled::ControlledRetirement},OriginalRetirementFailure,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,RetainedCloneSource,RetainedCloneRef,native_decoding::{NativeReceivingEffect,NativeDecodeControl,NativeReceivingEffectPoll,NativeReceivingEffectError},retained_clone::{OriginalEffectAction,OriginalEffectAuthority,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedCloneClose,RetainedCloneSourceAdmission,admit_retained_clone_progress}};
use semio_framework_value_factory::{ArtifactOwnedValueRetirementFactory,vector::FactoryVectorRetirement};
use std::{mem::{size_of,ManuallyDrop},sync::Arc};
use protocol::MutationMessageConcat;
#[path="commit-post.rs"]
mod commit_post;
use commit_post::{CommitPost,CommitPostControl};
/// ⛽️ The work ceiling one retained edit turn quotes; a quote beyond the Job's fuel is refused and the turn makes no progress.
const EDIT_TURN_WORK:u64=1<<12;
fn fault(reason:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,reason)}
fn scalar(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn perform(effect:&mut RetainedAllocationEffect<'_>,units:u64)->Result<(),ValueError>{if effect.performed(units)?{Ok(())}else{Err(ValueError::literal(ValueRefusalKind::WorkLimit,"retained mutation action exceeds its work ceiling"))}}
fn once<R>(last_work:&mut u64,receiving:&mut NativeDecodeControl<'_>,grant:RetainedCloneGrant,quote:u64,run:impl FnOnce(&mut NativeDecodeControl<'_>,&mut RetainedAllocationEffect<'_>)->R)->Result<Option<R>,ValueError>{
 let reported=receiving.with_effect_reported(grant,quote,run)?;
 Ok(reported.map(|(result,work)|{*last_work=last_work.saturating_add(u64::try_from(work).unwrap_or(u64::MAX));result}))
}
fn framed<E:NativeReceivingEffectError>(last_work:&mut u64,poll:NativeReceivingEffectPoll<E>,primary:impl FnOnce(semio_framework_value::native_decoding::NativeReceivingEffectFailure<E>)->semio_framework_value::OriginalReceivingPrimary)->Result<RetainedCloneProgress,semio_framework_value::OriginalReceivingPrimary>{
 match poll{
  NativeReceivingEffectPoll::Pending{work}=>{*last_work=last_work.saturating_add(u64::try_from(work).unwrap_or(u64::MAX));Ok(Default::default())}
  NativeReceivingEffectPoll::Complete(turn)=>{*last_work=last_work.saturating_add(u64::try_from(turn.work).unwrap_or(u64::MAX));turn.result.map(|step|step.progress()).map_err(primary)}
 }
}
/// 🛰️ Borrows exactly the owners and sources one original semantic action reads.
enum Action<'t,S:SnapshotProjection,M:RetainedMutation<S>>{
 Decide{owner:&'t mut RetainedMutationOwner<S,M>,mutation:RetainedCloneRef<'t,M>,before:RetainedCloneRef<'t,S>,slot:&'t mut Option<RetainedMutationDecisionStep<M::Diff>>},
 Inverse{owner:&'t mut RetainedMutationOwner<S,M>,mutation:RetainedCloneRef<'t,M>,admission:RetainedDiffAdmission<'t,S,M::Diff>,slot:&'t mut Option<RetainedMutationInverseStep<M>>},
 Preflight{plan:&'t mut RetainedDiffOwner<S,M::Diff>,diff:RetainedCloneRef<'t,M::Diff>,before:RetainedCloneRef<'t,S>,post:RetainedCloneRef<'t,S>,slot:&'t mut Option<RetainedDiffPreflightStep>},
 Commit{plan:&'t mut RetainedDiffOwner<S,M::Diff>,diff:RetainedCloneRef<'t,M::Diff>,before:RetainedCloneRef<'t,S>,post:&'t mut S,handback:Option<OriginalPostHandback<'t>>,ready:&'t mut bool},
 CancelUnstartedCommit,
 AcknowledgePost{plan:&'t mut RetainedDiffOwner<S,M::Diff>,diff:RetainedCloneRef<'t,M::Diff>,before:RetainedCloneRef<'t,S>,post:&'t mut S,proof:&'t semio_framework_value::native_decoding::OriginalConstructionPostProof<'t>,recorded:&'t mut Option<RetainedCloneProgress>},
 CloseSemantics{owner:&'t mut RetainedMutationOwner<S,M>,context:RetainedMutationCloseContext<'t,M>},
 ClosePlan{plan:&'t mut RetainedDiffOwner<S,M::Diff>},
 ClosePlanOriginal{plan:&'t mut RetainedDiffOwner<S,M::Diff>},
 CloseSource{source:&'t mut RetainedCloneSource<M::Diff>},
 CommitOriginalClose{plan:&'t mut RetainedDiffOwner<S,M::Diff>,diff:RetainedCloneRef<'t,M::Diff>,before:RetainedCloneRef<'t,S>,post:&'t mut S,handback:Option<OriginalPostHandback<'t>>},
}
/// 🛰️ Lends one turn's request to the resident producer; its results stay in the edit's own slots.
pub struct Call<'t,'s,S:SnapshotProjection,M:RetainedMutation<S>>{body:usize,maximum:u64,turn:Option<OriginalSourceTurnIdentity>,control:Option<&'t mut NativeDecodeControl<'s>>,original:Option<&'t mut semio_framework_value::OriginalRetirementCloseLoan<'s>>,action:Action<'t,S,M>}
/// 🏭️ Runs each pending-capable semantic child as an original action whose reply is recovered on later turns.
pub struct ApplyProducer<S,M>(std::marker::PhantomData<fn()->(S,M)>);
impl<S,M> Default for ApplyProducer<S,M>{fn default()->Self{Self(std::marker::PhantomData)}}
fn recorded<'r,T>(result:Option<Result<T,OriginalRetirementFailure>>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,keep:impl FnOnce(T)->RetainedCloneProgress)->OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>{
 match result{None=>reply.pending(),Some(Ok(step))=>reply.complete(Ok(RetainedCloneStep::Progress(keep(step)))),Some(Err(failure))=>reply.complete(Err(failure))}
}
impl<S:SnapshotProjection,M:RetainedMutation<S>> ApplyProducer<S,M>{
 fn run<'r>(call:&mut Call<'_,'_,S,M>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  let(body,maximum)=(call.body,call.maximum);let control=call.control.as_deref_mut();let original=call.original.as_deref_mut();
  match &mut call.action{
   Action::Decide{owner,mutation,before,slot}=>{
    let mut stash=None;let inner=OriginalEffectReply::borrow(&mut stash)?;
    drop(if recover{recover_decide_retained_mutation_into(owner,*mutation,*before,body,maximum,effect,inner)}else{decide_retained_mutation_into(owner,*mutation,*before,body,maximum,effect,inner)}?);
    Ok(recorded(stash.take(),reply,|step|{let progress=step.progress();if !matches!(&step,RetainedMutationDecisionStep::Progress(_)){**slot=Some(step);}progress}))
   }
   Action::Inverse{owner,mutation,admission,slot}=>{
    let mut stash=None;let inner=OriginalEffectReply::borrow(&mut stash)?;
    drop(if recover{recover_inverse_retained_mutation_into(owner,*mutation,admission,body,maximum,effect,inner)}else{inverse_retained_mutation_into(owner,*mutation,admission,body,maximum,effect,inner)}?);
    Ok(recorded(stash.take(),reply,|step|{let progress=step.progress();if !matches!(&step,RetainedMutationInverseStep::Progress(_)){**slot=Some(step);}progress}))
   }
   Action::Commit{plan,diff,before,post,handback,ready}=>{
    let mut stash=None;let inner=OriginalEffectReply::borrow(&mut stash)?;
    if plan.commit_requires_original_control(){
     let control=control.ok_or_else(||fault("retained commit requires its receiving control"))?;
     control.with_retirement::<_,ValueError>(effect.grant(),|retirement|retirement.with_original_close(|loan|{
      drop(plan.commit_handback_into(*diff,*before,post,*handback,Some(loan),body,maximum,effect,inner,recover)?);Ok(())
     }))?;
    }else{
     drop(plan.commit_handback_into(*diff,*before,post,*handback,None,body,maximum,effect,inner,recover)?);
    }
    Ok(recorded(stash.take(),reply,|step|{let progress=step.progress();if matches!(step,RetainedCloneStep::Complete(_)){**ready=true;}progress}))
   }
   Action::CloseSemantics{owner,context}=>{
    let mut stash=None;let inner=OriginalEffectReply::borrow(&mut stash)?;
    drop(if recover{owner.recover_close_into(*context,body,effect,inner)}else{owner.close_into(*context,body,effect,inner)}?);
    Ok(recorded(stash.take(),reply,|step|step.progress()))
   }
   Action::CommitOriginalClose{plan,diff,before,post,handback}=>{
    let original=original.ok_or_else(||fault("closing commit requires its original loan"))?;
    let mut stash=None;let inner=OriginalEffectReply::borrow(&mut stash)?;
    if !recover{return Err(fault("closing commit cannot start a new action"))}
    drop(plan.commit_handback_into(*diff,*before,post,*handback,Some(original),body,maximum,effect,inner,true)?);
    Ok(recorded(stash.take(),reply,|step|step.progress()))
   }
   Action::CloseSource{source}=>match (original,recover){
    (Some(loan),false)=>source.close_original_into(loan,body,effect,reply),
    (Some(loan),true)=>source.recover_close_original_into(loan,body,effect,reply),
    (None,false)=>source.close_into(body,effect,reply),
    (None,true)=>source.recover_close_into(body,effect,reply),
   },
   Action::ClosePlanOriginal{plan}=>{
    let original=original.ok_or_else(||fault("closing plan requires its original loan"))?;
    let mut stash=None;let inner=OriginalEffectReply::borrow(&mut stash)?;
    drop(if recover{plan.recover_close_original_into(original,body,effect,inner)}else{plan.close_original_into(original,body,effect,inner)}?);
    Ok(recorded(stash.take(),reply,|step|step.progress()))
   }
   Action::CancelUnstartedCommit=>Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))),
   Action::AcknowledgePost{plan,diff,before,post,proof,recorded}=>{
    if let Some(recorded)=**recorded{
     if !recover{return Err(fault("typed Post acknowledgement was already invoked"))}
     return Ok(reply.complete(Ok(RetainedCloneStep::Complete(recorded))))
    }
    if !recover{perform(effect,1)?;}
    let result=plan.acknowledge_commit_post(*diff,*before,post,proof,effect,recover).and_then(|mut p|{
     let waiting=p==RetainedCloneProgress::default();
     if waiting!=plan.commit_post_pending(){return Err(fault("typed Post acknowledgement did not match its retained progress"))}
     if !waiting{
      p.copied_bytes=p.copied_bytes.checked_add(size_of::<Option<RetainedCloneProgress>>()).ok_or_else(||fault("typed Post receipt overflow"))?;
      **recorded=Some(p);
     }
     Ok(RetainedCloneStep::Complete(p))
    });
    Ok(reply.complete(result.map_err(Into::into)))
   }
   Action::ClosePlan{plan}=>{
    let mut stash=None;let inner=OriginalEffectReply::borrow(&mut stash)?;
    drop(if recover{plan.recover_close_into(body,effect,inner)}else{plan.close_into(body,effect,inner)}?);
    Ok(recorded(stash.take(),reply,|step|step.progress()))
   }
   Action::Preflight{plan,diff,before,post,slot}=>{
    let mut stash=None;let inner=OriginalEffectReply::borrow(&mut stash)?;
    let control=control.ok_or_else(||fault("retained preflight requires its receiving control"))?;
    drop(if recover{recover_preflight_retained_diff_into(plan,*diff,*before,*post,body,maximum,effect,control,inner)}else{preflight_retained_diff_into(plan,*diff,*before,*post,body,maximum,effect,control,inner)}?);
    Ok(recorded(stash.take(),reply,|step|{let progress=match &step{RetainedDiffPreflightStep::Progress(p)|RetainedDiffPreflightStep::Admitted(p,_)|RetainedDiffPreflightStep::Refused(p,_)=>*p};if !matches!(&step,RetainedDiffPreflightStep::Progress(_)){**slot=Some(step);}progress}))
   }
  }
 }
}
impl<S:SnapshotProjection,M:RetainedMutation<S>> OriginalEffectProducer for ApplyProducer<S,M>{
 type Output=RetainedCloneStep;
 type Failure=OriginalRetirementFailure;
 type Context<'turn,'source>=Call<'turn,'source,S,M> where 'source:'turn;
 fn validate_context<'turn,'source>(&self,_:&Self::Context<'turn,'source>)->Result<(),ValueError>where 'source:'turn{Ok(())}
 fn source_turn<'turn,'source>(&self,context:&Self::Context<'turn,'source>)->Option<OriginalSourceTurnIdentity>where 'source:'turn{context.turn}
 fn receive<'r,'turn,'source>(&mut self,context:&mut Self::Context<'turn,'source>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'source:'turn{Self::run(context,effect,reply,false)}
 fn recover<'r,'turn,'source>(&mut self,context:&mut Self::Context<'turn,'source>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'source:'turn{Self::run(context,effect,reply,true)}
}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Stage{Birth,Decide,Source,Plan,Preflight,Inverse,Commit,Join,Publish,Done}

/// 🧬️ Owns original retained semantics, the admitted central diff plan and separately funded publication rows.
pub struct MutationApplyEdit<S:SnapshotProjection,M:RetainedMutation<S>>{
 pub stage:Stage,
 semantics:ManuallyDrop<Option<RetainedMutationOwner<S,M>>>,
 birth_effect:semio_framework_value::native_decoding::NativeReceivingEffect,
 semantic_effect:semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
 original_close_effect:semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
 original_close_body:Option<usize>,
 decision_result:ManuallyDrop<Option<RetainedMutationDecisionStep<M::Diff>>>,
 inverse_result:ManuallyDrop<Option<RetainedMutationInverseStep<M>>>,
 preflight_result:ManuallyDrop<Option<RetainedDiffPreflightStep>>,
 authority:Option<OriginalEffectAuthority<ApplyProducer<S,M>>>,
 pending_work:u64,
 commit_ready:bool,
 commit_post:Option<CommitPost>,
 close_action:Option<OriginalEffectAction<RetainedCloneStep,OriginalRetirementFailure>>,
 diff:ManuallyDrop<Option<M::Diff>>,
 source:ManuallyDrop<Option<RetainedCloneSource<M::Diff>>>,
 admission:ManuallyDrop<Option<RetainedCloneSourceAdmission<M::Diff,M::Diff,()>>>,
 projection:Option<semio_framework_value::retained_clone::OriginalProjectionFrame<M::Diff,M::Diff>>,
 projection_action:Option<OriginalEffectAction<RetainedCloneStep,ValueError>>,
 plan:ManuallyDrop<Option<RetainedDiffOwner<S,M::Diff>>>,
 inverse:ManuallyDrop<Option<Vec<M>>>,
 inverse_close:Option<FactoryVectorRetirement<M>>,
 messages:ManuallyDrop<[Option<Vec<protocol::MutationMessage>>;2]>,
 join:ManuallyDrop<Option<MutationMessageConcat<2>>>,
 retirement:RetainedCloneClose,
 refused:bool,
 closing:bool,
 last_work:u64,
}
impl<S:SnapshotProjection,M:RetainedMutation<S>> Default for MutationApplyEdit<S,M>{fn default()->Self{Self{stage:Stage::Birth,semantics:ManuallyDrop::new(None),birth_effect:Default::default(),semantic_effect:Default::default(),original_close_effect:Default::default(),original_close_body:None,decision_result:ManuallyDrop::new(None),inverse_result:ManuallyDrop::new(None),preflight_result:ManuallyDrop::new(None),authority:Some(OriginalEffectAuthority::new(Default::default())),pending_work:0,commit_ready:false,commit_post:None,close_action:None,diff:ManuallyDrop::new(None),source:ManuallyDrop::new(None),admission:ManuallyDrop::new(None),projection:None,projection_action:None,plan:ManuallyDrop::new(None),inverse:ManuallyDrop::new(None),inverse_close:None,messages:ManuallyDrop::new([None,None]),join:ManuallyDrop::new(None),retirement:Default::default(),refused:false,closing:false,last_work:0}}}
impl<S:SnapshotProjection,M:RetainedMutation<S>> MutationApplyEdit<S,M>{
 fn context(mutations:&Arc<dyn ArtifactOwnedValueRetirementFactory<M>>)->RetainedMutationCloseContext<'_,M>{RetainedMutationCloseContext{mutations}}
 fn parent_copy()->usize{size_of::<Stage>()}
 fn handoff(&self)->bool{self.commit_post.is_none()&&self.semantic_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty&&(self.stage==Stage::Decide&&self.decision_result.is_some()||self.stage==Stage::Inverse&&self.inverse_result.is_some()||self.stage==Stage::Preflight&&self.preflight_result.is_some()||self.stage==Stage::Plan&&self.plan.is_some()&&self.birth_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty||self.stage==Stage::Commit&&self.commit_ready)}
 fn close_child(authority:&mut Option<OriginalEffectAuthority<ApplyProducer<S,M>>>,slot:&mut Option<OriginalEffectAction<RetainedCloneStep,OriginalRetirementFailure>>,effect:&mut RetainedAllocationEffect<'_>,body:usize,action:Action<'_,S,M>)->Result<RetainedCloneProgress,RetirementPollExit>{
  let authority=authority.as_mut().ok_or_else(||fault("retained edit authority is absent"))?;
  if !authority.drive(&mut Call{body,maximum:0,turn:effect.work_source_turn(),control:None,original:None,action},effect,slot)?{return Err(fault("retained child close left its reply pending").into())}
  let mut output=None;slot.as_mut().ok_or_else(||fault("retained child close action is absent"))?.transfer_reply(&mut output)?;authority.finish(slot)?;
  match output{Some(Ok(step))=>Ok(step.progress()),Some(Err(failure))=>Err(RetirementPollExit::Failed(failure)),None=>Err(fault("retained child close recorded no reply").into())}
 }
 fn drive(last_work:&mut u64,receiving:&mut NativeDecodeControl<'_>,frame:&mut NativeReceivingEffect<OriginalRetirementFailure>,authority:&mut OriginalEffectAuthority<ApplyProducer<S,M>>,demand:RetirementDemand,work:u64,body:usize,action:Action<'_,S,M>)->Result<RetainedCloneProgress,semio_framework_value::OriginalReceivingPrimary>{
  let poll=receiving.receive_original_effect(demand,work,frame,authority,|control,effect,authority,slot|{
   let action=match action{
    Action::Decide{owner,mutation,before,slot}=>Action::Decide{owner,mutation,before,slot},
    Action::Inverse{owner,mutation,admission,slot}=>Action::Inverse{owner,mutation,admission,slot},
    Action::Preflight{plan,diff,before,post,slot}=>Action::Preflight{plan,diff,before,post,slot},
    Action::Commit{plan,diff,before,post,handback,ready}=>Action::Commit{plan,diff,before,post,handback,ready},
    Action::CloseSemantics{owner,context}=>Action::CloseSemantics{owner,context},
    Action::ClosePlan{plan}=>Action::ClosePlan{plan},
    Action::ClosePlanOriginal{..}|Action::CommitOriginalClose{..}=>return Err(fault("original close action requires its own retirement loan")),
    Action::CloseSource{..}=>return Err(fault("diff source close requires its original receiving frame")),
    Action::AcknowledgePost{..}|Action::CancelUnstartedCommit=>return Err(fault("tracked Post action requires its resident receiving frame")),
   };
   let maximum=if matches!(&action,Action::Preflight{..}){EDIT_TURN_WORK}else{work};
   authority.drive(&mut Call{body,maximum,turn:effect.work_source_turn(),control:Some(control),original:None,action},effect,slot)
  })?;
  framed(last_work,poll,|failure|{let mut receiving=failure.receiving;receiving.retirement_failure=failure.child;receiving.work_refusal=failure.work_refusal;receiving})
 }
 fn progress(grant:RetainedCloneGrant,mut progress:RetainedCloneProgress)->Result<RetainedCloneProgress,ValueError>{if progress!=Default::default(){progress.copied_bytes=progress.copied_bytes.checked_add(Self::parent_copy()).ok_or_else(||fault("retained semantic receipt overflow"))?;}admit_retained_clone_progress(grant,progress,"original structural semantic parent")}
}
impl<S:SnapshotProjection,M:RetainedMutation<S>> PagedOneItemEdit<S,M> for MutationApplyEdit<S,M>{
 const PREFIX:&'static str="mutation-apply";
 fn recognizes(_:&M)->bool{true}
 fn preflight(_:&M)->Result<usize,String>{if !M::Diff::controlled_retirement_supported(){return Err("mutation-apply-diff-retirement-unsupported".into());}Ok(size_of::<M>())}
 fn post_mode(&self)->PagedOneItemPostMode{if self.stage==Stage::Preflight{PagedOneItemPostMode::Original}else{PagedOneItemPostMode::Mutable}}
 fn advance_demands(&self,before:RetainedCloneRef<'_,S>,mutation:RetainedCloneRef<'_,M>,post:PagedOneItemPostRead<'_,S>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{
  if self.closing||self.stage==Stage::Done{return Err(fault("retained mutation edit is closed"));}
  let parent=Self::parent_copy();
  let mut demand=if let Some(post)=self.commit_post{self.commit_post_demand(post)?}else if self.handoff(){Default::default()}else if let Some(pending)=self.semantic_effect.pending_demand(){pending}else{match self.stage{
   Stage::Birth=>retained_mutation_birth_demand::<S,M>(),
   Stage::Decide=>self.semantics.as_ref().unwrap().decision_demand(mutation,before,body,maximum_work_units)?,
   Stage::Source=>{let admission=self.admission.as_ref().ok_or_else(||fault("retained mutation diff admission is absent"))?;if let Some(stage)=admission.projection_stage(&self.projection)?{admission.projection_stage_quote(&self.projection,stage)?.0}else if admission.projection_result()==Some(false){admission.take_projection_failure_demand()}else{admission.next_demand()?}},
   Stage::Plan=>semio_os_spr::retained_diff_birth_demand::<S,M::Diff>(),
   Stage::Preflight=>self.plan.as_ref().unwrap().preflight_demand(self.source.as_ref().unwrap().try_borrow()?,before,post.original()?,body,maximum_work_units)?,
   Stage::Inverse=>{let a=self.plan.as_ref().unwrap().inverse_admission(self.source.as_ref().unwrap().try_borrow()?,before)?;self.semantics.as_ref().unwrap().inverse_demand(mutation,&a,body,maximum_work_units)?},
   Stage::Commit=>{
    let plan=self.plan.as_ref().unwrap();
    if plan.commit_post_demand().is_some()&&!plan.commit_requires_original_birth(){CommitPost::birth_demand()}else{plan.commit_demand(self.source.as_ref().unwrap().try_borrow()?,before,post.get(),body)?}
   },
   Stage::Join=>if let Some(join)=self.join.as_ref(){join.demand()?}else{MutationMessageConcat::<2>::constructor_demand()},
   Stage::Publish=>self.join.as_ref().unwrap().demand()?,Stage::Done=>unreachable!()
  }};demand.copy_bytes=demand.copy_bytes.checked_add(parent).ok_or_else(||fault("retained semantic header quote overflow"))?;demand.depth=demand.depth.checked_add(1).ok_or_else(||fault("retained semantic depth quote overflow"))?.max(2);Ok(demand)
 }
 fn advance(&mut self,before:RetainedCloneRef<'_,S>,mutation:RetainedCloneRef<'_,M>,post:PagedOneItemPost<'_,S>,body:usize,grant:RetainedCloneGrant,receiving:&mut NativeDecodeControl<'_>)->Result<PagedOneItemEditStep<M>,semio_framework_value::OriginalReceivingPrimary>{
  self.advance_impl(before,mutation,post,body,grant,receiving)
 }
 fn last_turn_work(&self)->u64{self.last_work}

 fn has_pending_receiving_recovery(&self)->bool{self.birth_effect.has_pending_recovery()||self.semantic_effect.has_pending_recovery()||self.commit_post.is_some()&&self.original_close_effect.has_pending_recovery()||self.preflight_close_demand().is_some()}
 fn pending_receiving_demand(&self)->Option<RetirementDemand>{self.commit_post.and_then(|post|self.commit_post_demand(post).ok()).or_else(||self.birth_effect.pending_demand()).or_else(||self.semantic_effect.pending_demand()).or_else(||self.preflight_close_demand())}
 fn pending_receiving_recovery(&mut self)->Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>>{
  use semio_framework_value::native_decoding::construction::NativeRecoveryLoan;
  if self.birth_effect.has_pending_recovery(){return self.birth_effect.pending_recovery().map(NativeRecoveryLoan::value)}
  if self.commit_post.is_some()&&self.original_close_effect.has_pending_recovery(){return self.original_close_effect.pending_recovery().map(NativeRecoveryLoan::retirement)}
  self.semantic_effect.pending_recovery().map(NativeRecoveryLoan::retirement)
 }
 fn finish_receiving_recovery(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value::OriginalReceivingPrimary>{
  let turn=if self.birth_effect.has_pending_recovery(){control.finish_receiving(&mut self.birth_effect)}else if self.semantic_effect.has_pending_recovery(){control.finish_retirement_receiving(&mut self.semantic_effect)}else if self.preflight_close_demand().is_some(){self.plan.as_mut().expect("checked native preflight owner").recover_preflight_close(control)}else{semio_framework_value::RetainedWorkOutcome{result:Ok(Default::default()),work:0}};
  if self.closing&&!self.has_pending_receiving_recovery(){if let Some(o)=self.semantics.as_mut(){o.begin_close();}if let Some(o)=self.plan.as_mut(){o.begin_close();}if let Some(o)=self.join.as_mut(){o.begin_close();}}
  turn
 }
 fn closing_recovery_post_mode(&self)->Option<PagedOneItemPostMode>{
  if !self.closing||!self.has_pending_receiving_recovery(){return None}
  match self.stage{
   Stage::Preflight if self.semantic_effect.child_work().is_none()&&self.plan.as_ref().and_then(RetainedDiffOwner::pending_original_preflight_body).is_some()=>Some(PagedOneItemPostMode::Original),
   Stage::Commit if self.commit_post.is_some()||self.plan.as_ref().and_then(RetainedDiffOwner::pending_original_commit_body).is_some()=>Some(PagedOneItemPostMode::Mutable),
   _=>None,
  }
 }
 fn recover_closing_edit(&mut self,before:RetainedCloneRef<'_,S>,post:PagedOneItemPost<'_,S>,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->Option<RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value::OriginalReceivingPrimary>>{
  if self.closing_recovery_post_mode()?==PagedOneItemPostMode::Original{
   return self.recover_closing_preflight(before,post,control)
  }
  if self.commit_post.is_some(){
   self.last_work=0;
   let result=self.advance_commit_post(before,post,CommitPostControl::Closing(control));
   if self.commit_post.is_none(){self.begin_close()}
   return Some(RetainedWorkOutcome{result,work:u128::from(self.last_work)})
  }
  if !self.semantic_effect.has_pending_recovery(){return None}
  let body=self.plan.as_ref()?.pending_original_commit_body()?;
  let mut work=0u64;let result=(||{
   let(demand,quote)=self.semantic_effect.pending_request().ok_or_else(||fault("pending commit lost its receiving request"))?;
   let diff=self.source.as_ref().ok_or_else(||fault("pending commit lost its diff source"))?.try_borrow()?;
   let (target,handback)=post.mutable_with_handback()?;let plan=self.plan.as_mut().ok_or_else(||fault("pending commit lost its plan"))?;let authority=self.authority.as_mut().ok_or_else(||fault("retained edit authority is absent"))?;
   let poll=control.receive_original_effect(demand,quote,&mut self.semantic_effect,authority,|control,effect,authority,slot|{
    if plan.commit_requires_original_control(){control.with_original_close(|loan|authority.drive(&mut Call{body,maximum:quote,turn:effect.work_source_turn(),control:None,original:Some(loan),action:Action::CommitOriginalClose{plan,diff,before,post:target,handback}},effect,slot))}
    else{authority.drive(&mut Call{body,maximum:quote,turn:effect.work_source_turn(),control:None,original:None,action:Action::Commit{plan,diff,before,post:target,handback,ready:&mut self.commit_ready}},effect,slot)}
   })?;
   framed(&mut work,poll,|failure|{let mut receiving=failure.receiving;receiving.retirement_failure=failure.child;receiving.work_refusal=failure.work_refusal;receiving})
  })();
  if self.semantic_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty{if let Some(owner)=self.semantics.as_mut(){owner.begin_close()}if let Some(plan)=self.plan.as_mut(){plan.begin_close()}if let Some(join)=self.join.as_mut(){join.begin_close()}}
  Some(RetainedWorkOutcome{result,work:u128::from(work)})
 }
 fn original_close_receiving_demand(&self,_:&Arc<dyn ArtifactOwnedValueRetirementFactory<M>>,_:usize)->Result<Option<RetirementDemand>,ValueError>{
  if !self.closing||self.birth_effect.phase()!=semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty||self.semantic_effect.phase()!=semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty||self.decision_result.is_some()||self.preflight_result.is_some()||self.inverse_result.is_some()||self.semantics.is_some(){return Ok(None)}
  if self.original_close_effect.phase()!=semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty{return self.original_close_effect.pending_demand().map(Some).ok_or_else(||fault("original retained edit close lost its receiving demand"))}
  if let Some(plan)=self.plan.as_ref(){
   if plan.terminal_is_empty()||!(plan.requires_original_birth()||plan.requires_original_control()){return Ok(None)}
   let Some(body)=self.original_close_body else{return Ok(Some(scalar(size_of::<Option<usize>>())))};
   return Ok(Some(if plan.requires_original_birth(){plan.close_original_birth_demand(body)?}else{plan.close_demand(body)?}))
  }
  let Some(source)=self.source.as_ref().filter(|source|self.admission.is_none()&&!source.terminal_is_empty())else{return Ok(None)};
  let Some(body)=self.original_close_body else{return Ok(Some(scalar(size_of::<Option<usize>>())))};
  source.next_close_demand(body).map(Some)
 }
 fn original_close_pending_recovery(&mut self)->Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>>{self.original_close_effect.pending_recovery().map(semio_framework_value::native_decoding::construction::NativeRecoveryLoan::retirement)}
 fn original_close_receiving_step(&mut self,mutations:&Arc<dyn ArtifactOwnedValueRetirementFactory<M>>,body:usize,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value::OriginalReceivingPrimary>{
  let mut work=0u64;let result=(||{
   let demand=self.original_close_receiving_demand(mutations,body)?.ok_or_else(||fault("original retained edit close is not selected"))?;
   if self.original_close_body.is_none(){
    let body_slot=&mut self.original_close_body;
    let turn=control.with_original_effect(demand,1,|effect|{let result=(||{if !effect.performed(1)?{return Ok::<_,ValueError>(RetainedCloneProgress::default())}*body_slot=Some(body);Ok(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<usize>>(),..Default::default()})})();(result,effect.performed_work())})?;
    return match turn{Some((result,used))=>{work=u64::try_from(used).unwrap_or(u64::MAX);result.map_err(Into::into)},None=>Ok(Default::default())};
   }
   let body=self.original_close_body.ok_or_else(||fault("original retained edit close body is absent"))?;
   if self.plan.is_none(){
    let source=self.source.as_mut().ok_or_else(||fault("original diff source close is absent"))?;
    if self.original_close_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty&&source.requires_original_birth(){
     let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
     return match control.with_original_close(|loan|Ok::<_,ValueError>(source.close_original_birth_step(loan,grant)))?{RetainedWorkPoll::Pending{work:used}=>{work=u64::try_from(used).unwrap_or(u64::MAX);Ok(Default::default())},RetainedWorkPoll::Complete(turn)=>{work=u64::try_from(turn.work).unwrap_or(u64::MAX);turn.result.map(|step|step.progress()).map_err(Into::into)}};
    }
    let quote=if self.original_close_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty{source.next_close_work_demand(body)?}else{self.original_close_effect.pending_request().ok_or_else(||fault("original diff source close lost its receiving work"))?.1};
    let authority=self.authority.as_mut().ok_or_else(||fault("retained edit authority is absent"))?;
    let poll=control.receive_original_effect(demand,quote,&mut self.original_close_effect,authority,|control,effect,authority,slot|{
     let turn=effect.work_source_turn();
     if source.requires_original_control(){control.with_original_close(|loan|authority.drive(&mut Call{body,maximum:quote,turn,control:None,original:Some(loan),action:Action::CloseSource{source}},effect,slot))}
     else{authority.drive(&mut Call{body,maximum:quote,turn,control:None,original:None,action:Action::CloseSource{source}},effect,slot)}
    })?;
    return framed(&mut work,poll,|failure|{let mut receiving=failure.receiving;receiving.retirement_failure=failure.child;receiving.work_refusal=failure.work_refusal;receiving})
   }
   let plan=self.plan.as_mut().ok_or_else(||fault("original plan close is absent"))?;
   if self.original_close_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty&&plan.requires_original_birth(){
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
    return match control.with_original_close(|loan|Ok::<_,ValueError>(plan.close_original_birth_step(loan,grant)))?{RetainedWorkPoll::Pending{work:used}=>{work=u64::try_from(used).unwrap_or(u64::MAX);Ok(Default::default())},RetainedWorkPoll::Complete(turn)=>{work=u64::try_from(turn.work).unwrap_or(u64::MAX);turn.result.map(|step|step.progress()).map_err(Into::into)}};
   }
   let quote=if self.original_close_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty{plan.close_work_demand(body)?}else{self.original_close_effect.pending_request().ok_or_else(||fault("original plan close lost its receiving work"))?.1};
   let authority=self.authority.as_mut().ok_or_else(||fault("retained edit authority is absent"))?;
   let poll=control.receive_original_effect(demand,quote,&mut self.original_close_effect,authority,|control,effect,authority,slot|control.with_original_close(|loan|authority.drive(&mut Call{body,maximum:quote,turn:effect.work_source_turn(),control:None,original:Some(loan),action:Action::ClosePlanOriginal{plan}},effect,slot)))?;
   framed(&mut work,poll,|failure|{let mut receiving=failure.receiving;receiving.retirement_failure=failure.child;receiving.work_refusal=failure.work_refusal;receiving})
  })();RetainedWorkOutcome{result,work:u128::from(work)}
 }
 fn begin_close(&mut self){self.closing=true;if !self.has_pending_receiving_recovery(){self.commit_post=None;if let Some(o)=self.semantics.as_mut(){o.begin_close();}if let Some(o)=self.plan.as_mut(){o.begin_close();}if let Some(o)=self.join.as_mut(){o.begin_close();}}}
 fn close_demands(&self,mutations:&Arc<dyn ArtifactOwnedValueRetirementFactory<M>>,body:usize)->Result<RetirementDemand,ValueError>{self.owner_close_demands(mutations,body)}
 fn close_work_demand(&self,mutations:&Arc<dyn ArtifactOwnedValueRetirementFactory<M>>,body:usize)->Result<u64,ValueError>{
  self.close_demands(mutations,body)?;
  if self.terminal_is_empty(){return Ok(0)}
  if self.decision_result.is_some(){return u64::try_from(size_of::<Option<RetainedMutationDecisionStep<M::Diff>>>().checked_mul(2).ok_or_else(||fault("retained outcome close extent overflow"))?).ok().and_then(|n|n.checked_add(1)).ok_or_else(||fault("retained outcome close work overflow"))}
  if self.preflight_result.is_some(){return u64::try_from(size_of::<Option<RetainedDiffPreflightStep>>().checked_mul(2).ok_or_else(||fault("retained outcome close extent overflow"))?).ok().and_then(|n|n.checked_add(1)).ok_or_else(||fault("retained outcome close work overflow"))}
  if self.inverse_result.is_some(){return u64::try_from(size_of::<Option<RetainedMutationInverseStep<M>>>().checked_mul(2).ok_or_else(||fault("retained outcome close extent overflow"))?).ok().and_then(|n|n.checked_add(1)).ok_or_else(||fault("retained outcome close work overflow"))}
  if let Some(owner)=self.semantics.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.close_work_demand(Self::context(mutations),body)}}
  if let Some(owner)=self.plan.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.close_work_demand(body)}}
  if let Some(admission)=self.admission.as_ref(){if let Some(frame)=self.projection.as_ref(){if frame.phase()?==semio_framework_value::retained_clone::OriginalProjectionFramePhase::ReturnOwner{return Ok(1)}let stage=admission.projection_stage(&self.projection)?.ok_or_else(||fault("retained mutation projection stage is absent"))?;return Ok(admission.projection_stage_quote(&self.projection,stage)?.1)}if admission.projection_result().is_some(){return Ok(1)}return if admission.phase()=="ready"{Ok(1)}else{admission.return_work_demand()}}
  if let Some(owner)=self.source.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.next_close_work_demand(body)}}
  if !self.retirement.is_empty(){return self.retirement.next_owner_work::<M::Diff>(false,&None,body)}
  if self.diff.is_some(){return self.retirement.next_owner_work::<M::Diff>(true,&None,body)}
  if let Some(owner)=self.inverse_close.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.close_work_demand(mutations,body)}}
  if self.inverse.is_some(){return Ok(1)}
  if let Some(owner)=self.join.as_ref(){return if owner.terminal_is_empty(){Ok(1)}else{owner.close_work_demand()}}
  Ok(u64::from(self.messages.iter().any(Option::is_some)))
 }
 fn close_step(&mut self,mutations:&Arc<dyn ArtifactOwnedValueRetirementFactory<M>>,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
   if !self.closing{return Err(fault("retained mutation edit closure not started").into());}
   if self.birth_effect.has_pending_recovery()||self.semantic_effect.has_pending_recovery(){return Err(fault("retained mutation edit close requires its pending receiving recovery").into());}
   let grant=effect.grant();
   let d=self.close_demands(mutations,grant.maximum_copy_bytes)?;
   if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()));}
   if !semio_os_spr::retained_mutation_demand_fits(d,grant){return Ok(RetainedCloneStep::Progress(Default::default()));}
   self.owner_close_step(mutations,d,effect)
  })();
  RetirementPollExit::settle(effect,result)
 }
 fn terminal_is_empty(&self)->bool{self.owner_terminal_is_empty()}
}
impl<S:SnapshotProjection,M:RetainedMutation<S>> MutationApplyEdit<S,M>{
 fn recover_closing_preflight(&mut self,before:RetainedCloneRef<'_,S>,post:PagedOneItemPost<'_,S>,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->Option<RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value::OriginalReceivingPrimary>>{
  let body=self.plan.as_ref()?.pending_original_preflight_body()?;
  let mut work=0u64;
  let result=(||{
   self.semantic_effect.pending_request().ok_or_else(||fault("pending preflight lost its receiving request"))?;
   let maximum=EDIT_TURN_WORK;
   let diff=self.source.as_ref().ok_or_else(||fault("pending preflight lost its diff source"))?.try_borrow()?;
   let plan=self.plan.as_mut().ok_or_else(||fault("pending preflight lost its plan"))?;
   let authority=self.authority.as_mut().ok_or_else(||fault("retained edit authority is absent"))?;
   let post=post.original()?;
   let slot=&mut self.preflight_result;
   let poll=control.recover_original_effect(&mut self.semantic_effect,authority,|control,effect,authority,action|{
    authority.drive(&mut Call{body,maximum,turn:effect.work_source_turn(),control:Some(control),original:None,action:Action::Preflight{plan,diff,before,post,slot}},effect,action)
   })?;
   framed(&mut work,poll,|failure|{let mut receiving=failure.receiving;receiving.retirement_failure=failure.child;receiving.work_refusal=failure.work_refusal;receiving})
  })();
  let unreported=if result.is_err(){self.semantic_effect.claim_child_work()}else{0};
  self.begin_close();
  Some(RetainedWorkOutcome{result,work:u128::from(work)+unreported})
 }

 fn preflight_close_demand(&self)->Option<RetirementDemand>{
  if !self.closing||self.stage!=Stage::Preflight{return None}
  self.plan.as_ref()?.pending_preflight_close_demand()
 }
 fn advance_impl(&mut self,before:RetainedCloneRef<'_,S>,mutation:RetainedCloneRef<'_,M>,post:PagedOneItemPost<'_,S>,body:usize,grant:RetainedCloneGrant,receiving:&mut NativeDecodeControl<'_>)->Result<PagedOneItemEditStep<M>,semio_framework_value::OriginalReceivingPrimary>{
  self.last_work=0;
  if self.closing||self.stage==Stage::Done{return Err(fault("retained mutation edit is closed").into());}
  if grant.maximum_items==0||grant.maximum_copy_bytes<Self::parent_copy()||grant.maximum_depth<2{return Ok(PagedOneItemEditStep::Progress(Default::default()));}
  let recovering=self.semantic_effect.phase()!=semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty;
  let handoff=self.handoff();
  let demand=if handoff{scalar(Self::parent_copy())}else{self.advance_demands(before,mutation,post.read(),body,EDIT_TURN_WORK)?};if !semio_os_spr::retained_mutation_demand_fits(demand,grant){return Ok(PagedOneItemEditStep::Progress(Default::default()));}
  let birth_handoff=self.stage==Stage::Birth&&self.semantics.is_some()&&self.birth_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty;
  let g=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-Self::parent_copy(),maximum_depth:grant.maximum_depth-1,..grant};
  let previous=self.stage;
  let mut p=match self.stage{
   Stage::Birth=>{
    if birth_handoff{
     if once(&mut self.last_work,receiving,g,1,|_,effect|perform(effect,1))?.transpose()?.is_none(){return Ok(PagedOneItemEditStep::Progress(Default::default()));}
     self.stage=Stage::Decide;RetainedCloneProgress::default()
    }else{
     let d=retained_mutation_birth_demand::<S,M>();let q=retained_mutation_birth_work::<S,M>()?;let slot=&mut self.semantics;
     let poll=receiving.receive_effect(d,q,&mut self.birth_effect,|_,effect|{let maximum=effect.maximum_work_units();let turn=begin_retained_mutation::<S,M>(maximum,effect);RetainedWorkOutcome{result:turn.result.map(|value|match value{Some((owner,p))=>{**slot=Some(owner);RetainedCloneStep::Progress(p)},None=>RetainedCloneStep::Progress(Default::default())}),work:turn.work}})?;
     framed(&mut self.last_work,poll,|failure|{let mut receiving=failure.receiving;receiving.allocation_refusal=failure.child;receiving.work_refusal=failure.work_refusal;receiving})?
    }
   }
   Stage::Decide=>{
    if handoff{
     if once(&mut self.last_work,receiving,g,1,|_,effect|perform(effect,1))?.transpose()?.is_none(){return Ok(PagedOneItemEditStep::Progress(Default::default()));}
     match self.decision_result.take().ok_or_else(||fault("retained decision handoff is absent"))?{RetainedMutationDecisionStep::Admitted(_,d,rows)=>{*self.admission=Some(RetainedCloneSource::admission_owned(d,()));self.messages[0]=Some(rows);self.stage=Stage::Source;},RetainedMutationDecisionStep::Refused(_,rows)=>{self.messages[0]=Some(rows);self.refused=true;self.stage=Stage::Join;},RetainedMutationDecisionStep::Progress(_)=>return Err(fault("retained decision handoff was not terminal").into())}RetainedCloneProgress::default()
    }else{
     let owner=self.semantics.as_mut().ok_or_else(||fault("semantics is absent"))?;
     let(d,q)=if recovering{(self.semantic_effect.pending_demand().ok_or_else(||fault("retained decision recovery lost its demand"))?,self.pending_work)}else{(owner.decision_demand(mutation,before,body,EDIT_TURN_WORK)?,owner.decision_work_demand(mutation,before,body,EDIT_TURN_WORK)?)};
     self.pending_work=q;
     Self::drive(&mut self.last_work,receiving,&mut self.semantic_effect,self.authority.as_mut().ok_or_else(||fault("retained edit authority is absent"))?,d,q,body,Action::Decide{owner,mutation,before,slot:&mut self.decision_result})?
    }
   }
   Stage::Source=>{
    let admission=self.admission.as_mut().ok_or_else(||fault("retained mutation diff admission is absent"))?;
    if let Some(stage)=admission.projection_stage(&self.projection)?{
     let quote=admission.projection_stage_quote(&self.projection,stage)?.1;
     let Some(turn)=once(&mut self.last_work,receiving,g,quote,|_,effect|admission.project_staged(&mut self.projection,&mut self.projection_action,stage,effect))?else{return Ok(PagedOneItemEditStep::Progress(Default::default()));};
     match turn{RetainedWorkPoll::Complete(turn)=>turn.result?.progress(),RetainedWorkPoll::Pending{..}=>RetainedCloneProgress::default()}
    }else if admission.projection_result()==Some(false){
     let mut failure=None;let Some(turn)=once(&mut self.last_work,receiving,g,1,|_,effect|admission.take_projection_failure(&mut failure,effect).result)?else{return Ok(PagedOneItemEditStep::Progress(Default::default()));};turn?;return Err(failure.ok_or_else(||fault("retained mutation projection refusal is absent"))?.into());
    }else if admission.phase()!="ready"{
     let quote=admission.advance_work_demand()?;
     let Some(step)=once(&mut self.last_work,receiving,g,quote,|_,effect|admission.advance(effect).result)?else{return Ok(PagedOneItemEditStep::Progress(Default::default()));};
     step?.progress()
    }else{
     let Some(step)=once(&mut self.last_work,receiving,g,1,|_,effect|{admission.take_output(&mut self.source,effect).result})?else{return Ok(PagedOneItemEditStep::Progress(Default::default()));};
     let step=step?;
     if admission.terminal_is_empty(){self.admission.take();self.stage=Stage::Plan;}
     step.progress()
    }
   }
   Stage::Plan=>{
    if handoff{if once(&mut self.last_work,receiving,g,1,|_,effect|perform(effect,1))?.transpose()?.is_none(){return Ok(PagedOneItemEditStep::Progress(Default::default()));}self.stage=Stage::Preflight;RetainedCloneProgress::default()}else{
     let d=semio_os_spr::retained_diff_birth_demand::<S,M::Diff>();let slot=&mut self.plan;
     let poll=receiving.receive_effect(d,1,&mut self.birth_effect,|_,effect|{let result=perform(effect,1).and_then(|()|begin_retained_diff::<S,M::Diff>(effect.grant(),effect.actual()));RetainedWorkOutcome{result:result.map(|value|match value{Some((owner,p))=>{**slot=Some(owner);RetainedCloneStep::Progress(p)},None=>RetainedCloneStep::Progress(Default::default())}),work:effect.performed_work()}})?;
     framed(&mut self.last_work,poll,|failure|{let mut receiving=failure.receiving;receiving.allocation_refusal=failure.child;receiving.work_refusal=failure.work_refusal;receiving})?
    }
   }
   Stage::Preflight=>{
    if handoff{
     if once(&mut self.last_work,receiving,g,1,|_,effect|perform(effect,1))?.transpose()?.is_none(){return Ok(PagedOneItemEditStep::Progress(Default::default()));}
     match self.preflight_result.take().ok_or_else(||fault("retained preflight handoff is absent"))?{RetainedDiffPreflightStep::Admitted(_,rows)=>{self.messages[1]=Some(rows);self.stage=Stage::Inverse;},RetainedDiffPreflightStep::Refused(_,rows)=>{self.messages[1]=Some(rows);self.refused=true;self.stage=Stage::Join;},RetainedDiffPreflightStep::Progress(_)=>return Err(fault("retained preflight handoff was not terminal").into())}RetainedCloneProgress::default()
    }else{
     let plan=self.plan.as_mut().unwrap();let diff=self.source.as_ref().unwrap().try_borrow()?;let original=post.original()?;
     if !recovering{
      let before_work=receiving.actual_work();
      let selected=plan.advance_preflight_control(diff,before,original,body,EDIT_TURN_WORK,g,receiving);
      self.last_work=u64::try_from(receiving.actual_work().checked_sub(before_work).ok_or_else(||fault("native preflight Work regressed"))?).map_err(|_|fault("native preflight Work overflow"))?;
      if selected?{return Ok(PagedOneItemEditStep::Progress(Default::default()))}
     }
     let(d,q)=if recovering{(self.semantic_effect.pending_demand().ok_or_else(||fault("retained preflight recovery lost its demand"))?,self.pending_work)}else{(plan.preflight_demand(diff,before,original,body,EDIT_TURN_WORK)?,plan.preflight_work_demand(diff,before,original,body,EDIT_TURN_WORK)?)};
     self.pending_work=q;
     Self::drive(&mut self.last_work,receiving,&mut self.semantic_effect,self.authority.as_mut().ok_or_else(||fault("retained edit authority is absent"))?,d,q,body,Action::Preflight{plan,diff,before,post:original,slot:&mut self.preflight_result})?
    }
   }
   Stage::Inverse=>{
    if handoff{
     if once(&mut self.last_work,receiving,g,1,|_,effect|perform(effect,1))?.transpose()?.is_none(){return Ok(PagedOneItemEditStep::Progress(Default::default()));}
     match self.inverse_result.take().ok_or_else(||fault("retained inverse handoff is absent"))?{RetainedMutationInverseStep::Ready(_,rows)=>{*self.inverse=Some(rows);self.stage=Stage::Commit;},RetainedMutationInverseStep::Progress(_)=>return Err(fault("retained inverse handoff was not terminal").into())}RetainedCloneProgress::default()
    }else{
     let admission=self.plan.as_ref().unwrap().inverse_admission(self.source.as_ref().unwrap().try_borrow()?,before)?;let owner=self.semantics.as_mut().ok_or_else(||fault("semantics is absent"))?;
     let(d,q)=if recovering{(self.semantic_effect.pending_demand().ok_or_else(||fault("retained inverse recovery lost its demand"))?,self.pending_work)}else{(owner.inverse_demand(mutation,&admission,body,EDIT_TURN_WORK)?,owner.inverse_work_demand(mutation,&admission,body,EDIT_TURN_WORK)?)};
     self.pending_work=q;
     Self::drive(&mut self.last_work,receiving,&mut self.semantic_effect,self.authority.as_mut().ok_or_else(||fault("retained edit authority is absent"))?,d,q,body,Action::Inverse{owner,mutation,admission,slot:&mut self.inverse_result})?
    }
   }
   Stage::Commit=>{
    if self.commit_post.is_some(){
     self.advance_commit_post(before,post,CommitPostControl::Live(receiving,g))?
    }else if handoff{
     if once(&mut self.last_work,receiving,g,1,|_,effect|perform(effect,1))?.transpose()?.is_none(){return Ok(PagedOneItemEditStep::Progress(Default::default()));}
     self.commit_ready=false;self.stage=Stage::Join;RetainedCloneProgress::default()
    }else{
     let plan=self.plan.as_mut().unwrap();let diff=self.source.as_ref().unwrap().try_borrow()?;
     if !recovering&&plan.commit_requires_original_birth(){
      let turn=receiving.with_retirement::<_,ValueError>(g,|retirement|retirement.with_original_close(|loan|Ok(plan.commit_original_birth_step(loan,g))))?;
      match turn{RetainedWorkPoll::Pending{work}=>{self.last_work=self.last_work.saturating_add(u64::try_from(work).unwrap_or(u64::MAX));RetainedCloneProgress::default()},RetainedWorkPoll::Complete(turn)=>{self.last_work=self.last_work.saturating_add(u64::try_from(turn.work).unwrap_or(u64::MAX));turn.result?.progress()}}
     }else if !recovering&&plan.commit_post_demand().is_some(){
      let(ack,work)=plan.commit_post_demand().ok_or_else(||fault("typed Post quote changed"))?;
      let physical=plan.commit_demand(diff,before,post.read().get(),body)?;
      let physical_work=plan.commit_work_demand(diff,before,post.read().get(),body)?;
      let post=CommitPost::new(body,physical,physical_work,ack,work)?;
      let slot=&mut self.commit_post;
      match once(&mut self.last_work,receiving,g,1,|_,effect|{perform(effect,1)?;*slot=Some(post);Ok::<_,ValueError>(RetainedCloneProgress{copied_items:1,copied_bytes:CommitPost::birth_demand().copy_bytes,..Default::default()})})?.transpose()?{
       Some(progress)=>progress,None=>return Ok(PagedOneItemEditStep::Progress(Default::default())),
      }
     }else if recovering||plan.commit_requires_original_control()||plan.commit_requires_reply(){
      let(d,q)=if recovering{(self.semantic_effect.pending_demand().ok_or_else(||fault("retained commit recovery lost its demand"))?,self.pending_work)}else{(plan.commit_demand(diff,before,post.read().get(),body)?,plan.commit_work_demand(diff,before,post.read().get(),body)?)};self.pending_work=q;
      let (target,handback)=post.mutable_with_handback()?;
      Self::drive(&mut self.last_work,receiving,&mut self.semantic_effect,self.authority.as_mut().ok_or_else(||fault("retained edit authority is absent"))?,d,q,body,Action::Commit{plan,diff,before,post:target,handback,ready:&mut self.commit_ready})?
     }else{
      let quote=plan.commit_work_demand(diff,before,post.read().get(),body)?;let target=post.mutable()?;
      let Some(step)=once(&mut self.last_work,receiving,g,quote,|_,effect|commit_retained_diff(plan,diff,before,target,effect).result)?else{return Ok(PagedOneItemEditStep::Progress(Default::default()));};
      let step=step?;let p=step.progress();if matches!(step,RetainedCloneStep::Complete(_)){self.stage=Stage::Join;}p
     }
    }
   }
   Stage::Join=>{
    if self.join.is_none(){
     let d=MutationMessageConcat::<2>::constructor_demand();if !semio_os_spr::retained_mutation_demand_fits(d,g){return Ok(PagedOneItemEditStep::Progress(Default::default()));}
     let messages=&mut self.messages;
     let Some(admitted)=once(&mut self.last_work,receiving,g,1,|_,effect|{perform(effect,1)?;let batches=std::array::from_fn(|i|messages[i].take().unwrap_or_default());Ok::<_,ValueError>(MutationMessageConcat::admit(batches,g))})?else{return Ok(PagedOneItemEditStep::Progress(Default::default()));};
     match admitted?{Ok((j,p))=>{*self.join=Some(j);p},Err((e,batches))=>{for(i,b)in batches.into_iter().enumerate(){self.messages[i]=Some(b);}return Err(e.into());}}
    }else{
     let join=self.join.as_mut().unwrap();
     let Some(step)=once(&mut self.last_work,receiving,g,1,|_,effect|{perform(effect,1)?;join.advance(g)})?else{return Ok(PagedOneItemEditStep::Progress(Default::default()));};
     let step=step?;if matches!(step,RetainedCloneStep::Complete(_)){self.stage=Stage::Publish;}step.progress()
    }
   }
   Stage::Publish=>{
    let join=self.join.as_mut().unwrap();
    let Some(taken)=once(&mut self.last_work,receiving,g,1,|_,effect|{perform(effect,1)?;join.take(g)})?else{return Ok(PagedOneItemEditStep::Progress(Default::default()));};
    let Some((messages,p))=taken?else{return Ok(PagedOneItemEditStep::Progress(Default::default()));};
    self.stage=Stage::Done;
    let rows=if self.refused{None}else{Some(self.inverse.take().ok_or_else(||fault("retained admitted inverse is absent"))?)};
    let p=Self::progress(grant,p)?;
    return Ok(if let Some(rows)=rows{PagedOneItemEditStep::CompleteOutcome(p,rows,messages)}else{PagedOneItemEditStep::RefusedOutcome(p,messages)});
   }
   Stage::Done=>unreachable!(),
  };
  if self.stage==previous&&p==RetainedCloneProgress::default()&&self.last_work==0&&self.semantic_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty&&self.birth_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty&&self.projection_action.is_none(){
   return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"retained mutation edit stage was funded but neither advanced nor spent work: its work quote is below what the stage costs").into())}
  if self.stage!=previous&&p==RetainedCloneProgress::default(){p.copied_items=1;}
  Ok(PagedOneItemEditStep::Progress(Self::progress(grant,p)?))
 }
 pub fn stage(&self)->Stage{self.stage}
 #[cfg(feature="test-support")]
 pub fn source_publication_pending(&self)->bool{self.source.as_ref().is_some_and(RetainedCloneSource::publication_pending)}
 pub fn inverse_rows(&self)->Option<&[M]>{self.inverse.as_deref()}
 fn owner_close_demands(&self,mutations:&Arc<dyn ArtifactOwnedValueRetirementFactory<M>>,body:usize)->Result<RetirementDemand,ValueError>{
  if self.original_close_effect.phase()!=semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty||self.birth_effect.phase()!=semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty||self.semantic_effect.phase()!=semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty{
   if let Some(demand)=self.original_close_effect.pending_demand().or_else(||self.birth_effect.pending_demand()).or_else(||self.semantic_effect.pending_demand()){return Ok(demand);}
   return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original receiving frame requires its original recovery loan"));
  }
  if self.decision_result.is_some(){return Ok(scalar(size_of::<Option<RetainedMutationDecisionStep<M::Diff>>>().saturating_mul(2)));}
  if self.inverse_result.is_some(){return Ok(scalar(size_of::<Option<RetainedMutationInverseStep<M>>>().saturating_mul(2)));}
  if self.preflight_result.is_some(){return Ok(scalar(size_of::<Option<RetainedDiffPreflightStep>>().saturating_mul(2)));}
  if let Some(o)=self.semantics.as_ref(){return if o.terminal_is_empty(){Ok(scalar(size_of::<Option<RetainedMutationOwner<S,M>>>()))}else{o.close_demand(Self::context(mutations),body)};}
  if let Some(o)=self.plan.as_ref(){return if o.terminal_is_empty(){Ok(scalar(size_of::<Option<RetainedDiffOwner<S,M::Diff>>>()))}else{o.close_demand(body)};}
  if let Some(a)=self.admission.as_ref(){if let Some(frame)=self.projection.as_ref(){if frame.phase()?==semio_framework_value::retained_clone::OriginalProjectionFramePhase::ReturnOwner{return a.return_projection_owner_demand(frame)}let stage=a.projection_stage(&self.projection)?.ok_or_else(||fault("retained mutation projection stage is absent"))?;return Ok(a.projection_stage_quote(&self.projection,stage)?.0)}if let Some(success)=a.projection_result(){return Ok(if success{a.discard_projection_demand()}else{a.take_projection_failure_demand()})}return if a.phase()=="ready"{a.next_demand()}else{a.next_return_demand()};}
   if let Some(o)=self.source.as_ref(){return if o.terminal_is_empty(){Ok(scalar(size_of::<Option<RetainedCloneSource<M::Diff>>>()))}else{o.next_close_demand(body)};}
  if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<M::Diff>(false,&None,body);}
  if self.diff.is_some(){return self.retirement.next_owner_demands::<M::Diff>(true,&None,body);}
  if let Some(o)=self.inverse_close.as_ref(){return if o.terminal_is_empty(){Ok(scalar(size_of::<Option<FactoryVectorRetirement<M>>>()))}else{o.demands(mutations,body)};}
  if self.inverse.is_some(){return Ok(FactoryVectorRetirement::<M>::constructor_demand());}
  if let Some(o)=self.join.as_ref(){return if o.terminal_is_empty(){Ok(scalar(size_of::<Option<MutationMessageConcat<2>>>()))}else{o.close_demand()};}
  if self.messages.iter().any(Option::is_some){return Ok(MutationMessageConcat::<2>::constructor_demand());}
  Ok(Default::default())
 }
 fn owner_close_step(&mut self,mutations:&Arc<dyn ArtifactOwnedValueRetirementFactory<M>>,d:RetirementDemand,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,RetirementPollExit>{
  let grant=effect.grant();
  let moved=||RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()});
  if self.decision_result.is_some(){
   if self.diff.is_some()||self.messages[0].is_some(){return Err(fault("retained decision close slots are occupied").into())}
   match self.decision_result.take().ok_or_else(||fault("retained decision close lost its result"))?{RetainedMutationDecisionStep::Progress(_)=>{},RetainedMutationDecisionStep::Admitted(_,diff,rows)=>{*self.diff=Some(diff);self.messages[0]=Some(rows)},RetainedMutationDecisionStep::Refused(_,rows)=>self.messages[0]=Some(rows)}
   return Ok(moved())
  }
  if self.inverse_result.is_some(){
   if self.inverse.is_some(){return Err(fault("retained inverse close slot is occupied").into())}
   if let RetainedMutationInverseStep::Ready(_,rows)=self.inverse_result.take().ok_or_else(||fault("retained inverse close lost its result"))?{*self.inverse=Some(rows)}
   return Ok(moved())
  }
  if self.preflight_result.is_some(){
   if self.messages[1].is_some(){return Err(fault("retained preflight close slot is occupied").into())}
   match self.preflight_result.take().ok_or_else(||fault("retained preflight close lost its result"))?{RetainedDiffPreflightStep::Progress(_)=>{},RetainedDiffPreflightStep::Admitted(_,rows)|RetainedDiffPreflightStep::Refused(_,rows)=>self.messages[1]=Some(rows)}
   return Ok(moved())
  }
  if let Some(o)=self.semantics.as_mut(){if o.terminal_is_empty(){drop(self.semantics.take());return Ok(moved());}let step=Self::close_child(&mut self.authority,&mut self.close_action,effect,grant.maximum_copy_bytes,Action::CloseSemantics{owner:o,context:Self::context(mutations)})?;return Ok(RetainedCloneStep::Progress(step));}
  if let Some(o)=self.plan.as_mut(){if o.terminal_is_empty(){drop(self.plan.take());self.original_close_body=None;return Ok(moved());}let step=Self::close_child(&mut self.authority,&mut self.close_action,effect,grant.maximum_copy_bytes,Action::ClosePlan{plan:o})?;return Ok(RetainedCloneStep::Progress(step));}
  if let Some(a)=self.admission.as_mut(){
   if let Some(frame)=self.projection.as_mut(){if frame.phase()?==semio_framework_value::retained_clone::OriginalProjectionFramePhase::ReturnOwner{return Ok(RetainedCloneStep::Progress(a.return_projection_owner(frame,effect).result?.progress()))}let stage=a.projection_stage(&self.projection)?.ok_or_else(||fault("retained mutation projection stage is absent"))?;return match a.project_staged(&mut self.projection,&mut self.projection_action,stage,effect){RetainedWorkPoll::Pending{work}=>Err(RetirementPollExit::Pending(work)),RetainedWorkPoll::Complete(turn)=>turn.result.map(|step|RetainedCloneStep::Progress(step.progress())).map_err(Into::into)};}
   if let Some(success)=a.projection_result(){if success{return Ok(RetainedCloneStep::Progress(a.discard_projection(effect).result?.progress()))}let mut failure=None;let step=a.take_projection_failure(&mut failure,effect).result?;if let Some(error)=failure{return Err(error.into())}return Ok(RetainedCloneStep::Progress(step.progress()))}
   if a.phase()=="ready"{let step=a.take_output(&mut self.source,&mut effect.nested(grant)).result?;if a.terminal_is_empty(){self.admission.take();}return Ok(RetainedCloneStep::Progress(step.progress()));}
   let mut back=None;let step=a.return_inputs(&mut back,&mut effect.nested(grant)).result?;if let Some((diff,()))=back{*self.diff=Some(diff);self.admission.take();}return Ok(RetainedCloneStep::Progress(step.progress()));
  }
  if let Some(source)=self.source.as_mut(){
   if source.terminal_is_empty(){drop(self.source.take());self.original_close_body=None;return Ok(moved());}
   if source.requires_original_birth()||source.requires_original_control(){return Err(fault("retained diff source close requires its original receiving frame").into());}
   let step=Self::close_child(&mut self.authority,&mut self.close_action,effect,grant.maximum_copy_bytes,Action::CloseSource{source})?;
   return Ok(RetainedCloneStep::Progress(step));
  }
  if !self.retirement.is_empty(){let step=RetirementPollExit::resume(self.retirement.step_granted(grant.maximum_copy_bytes,&mut effect.nested(grant)))?;return Ok(RetainedCloneStep::Progress(step.progress()));}
  if let Some(s)=self.retirement.begin_granted(&mut self.diff,&mut effect.nested(grant)).result?{return Ok(RetainedCloneStep::Progress(s.progress()));}
  if let Some(o)=self.inverse_close.as_mut(){if o.terminal_is_empty(){self.inverse_close=None;return Ok(moved());}let step=RetirementPollExit::resume(o.close_step(mutations,grant.maximum_copy_bytes,&mut effect.nested(grant)))?;return Ok(RetainedCloneStep::Progress(step.progress()));}
  if self.inverse.is_some(){
   let step=match FactoryVectorRetirement::admit(&mut self.inverse,&mut self.inverse_close,&mut effect.nested(grant)){RetainedWorkPoll::Pending{work}=>return Err(RetirementPollExit::Pending(work)),RetainedWorkPoll::Complete(turn)=>turn.result?};
   return Ok(RetainedCloneStep::Progress(step.progress()));
  }
  if let Some(o)=self.join.as_mut(){if o.terminal_is_empty(){drop(self.join.take());return Ok(moved());}let turn=o.close_step(grant);RetirementPollExit::pay(effect,turn.work)?;return Ok(RetainedCloneStep::Progress(turn.result?.progress()));}
  if self.messages.iter().any(Option::is_some){let batches=std::array::from_fn(|i|self.messages[i].take().unwrap_or_default());return match MutationMessageConcat::admit(batches,grant){Ok((mut o,p))=>{o.begin_close();*self.join=Some(o);Ok(RetainedCloneStep::Progress(p))},Err((e,batches))=>{for(i,b)in batches.into_iter().enumerate(){self.messages[i]=Some(b);}Err(e.into())}};}
  Ok(RetainedCloneStep::Complete(Default::default()))
 }
 fn owner_terminal_is_empty(&self)->bool{self.commit_post.is_none()&&self.original_close_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty&&self.birth_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty&&self.semantic_effect.phase()==semio_framework_value::native_decoding::NativeReceivingEffectPhase::Empty&&self.decision_result.is_none()&&self.inverse_result.is_none()&&self.preflight_result.is_none()&&self.close_action.is_none()&&self.semantics.is_none()&&self.plan.is_none()&&self.source.is_none()&&self.admission.is_none()&&self.projection.is_none()&&self.projection_action.is_none()&&self.diff.is_none()&&self.inverse.is_none()&&self.inverse_close.is_none()&&self.join.is_none()&&self.messages.iter().all(Option::is_none)&&self.retirement.is_empty()}
}
impl<S:SnapshotProjection,M:RetainedMutation<S>> Drop for MutationApplyEdit<S,M>{fn drop(&mut self){let empty=self.terminal_is_empty();assert!(std::thread::panicking()||empty,"retained mutation edit requires complete original ownership closure");if let Some(authority)=self.authority.take(){drop(authority.into_producer());}if empty{unsafe{ManuallyDrop::drop(&mut self.decision_result);ManuallyDrop::drop(&mut self.inverse_result);ManuallyDrop::drop(&mut self.preflight_result);ManuallyDrop::drop(&mut self.admission);ManuallyDrop::drop(&mut self.semantics);ManuallyDrop::drop(&mut self.diff);ManuallyDrop::drop(&mut self.source);ManuallyDrop::drop(&mut self.plan);ManuallyDrop::drop(&mut self.inverse);ManuallyDrop::drop(&mut self.messages);ManuallyDrop::drop(&mut self.join);}}}}
/// 🏭️ Every mounted mutation family supplies required retained semantics and a typed central apply plan.
pub fn mutation_apply_preparation_factory<S,M>()->Arc<dyn ArtifactStoreOneItemPreparationFactory<S,M>>where S:SnapshotProjection<Output=S>,M:RetainedMutation<S>+ArtifactCanonicalJsonTree{Arc::new(PagedOneItemPreparationFactory::<S,M,MutationApplyEdit<S,M>>::default())}

/// 🔩️ Public paths the concrete factory expansion names, so an aggregate crate needs no direct dependency on them.
#[doc(hidden)]
pub mod concrete{
 pub use semio_os_store_one_item_publication::{ArtifactStoreOneItemPreparation,ArtifactStoreOneItemPreparationFactory,ArtifactStoreOneItemPreparationRequest,batch_digest::ArtifactStoreBatchDigest};
 pub use semio_os_store_one_item::{ArtifactStoreOneItemFootprint,ArtifactStoreOneItemGrant};
 pub use semio_os_store_replay_operation::{ArtifactReplayPreparation,ArtifactReplayPreparationFactory,native::ArtifactReplayPreparationRequest};
 pub use semio_os_store_command::HistoryLane;
 pub use semio_os_spr::Edit;
 pub use semio_framework_value::{FactoryPayloadRetirement,RetirementDemand,ValueError,retained_clone::{RetainedCloneBirthDemand,RetainedCloneGrant,RetainedCloneProgress}};
}
/// 🏭️ Compiles the retained preparation and replay glue of one aggregate once, inside the crate that defines it: consumers name this non-generic factory and never instantiate the generic glue again.
#[macro_export]
macro_rules! concrete_mutation_apply_preparation_factory{
 ($vis:vis $name:ident,$snapshot:ty,$mutation:ty)=>{
  /// 🏭️ Non-generic retained preparation factory of its aggregate.
  #[derive(Default,$crate::concrete::FactoryPayloadRetirement)]
  $vis struct $name;
  impl $name{
   #[inline(never)]
   fn glue()->$crate::PagedOneItemPreparationFactory<$snapshot,$mutation,$crate::MutationApplyEdit<$snapshot,$mutation>>{::core::default::Default::default()}
  }
  impl $crate::concrete::ArtifactStoreOneItemPreparationFactory<$snapshot,$mutation> for $name{
   #[inline(never)]
   fn begin_batch_digest(&self,edit:&mut Option<Box<$crate::concrete::Edit<$mutation>>>,grant:$crate::concrete::RetainedCloneGrant)->Result<Option<(Box<dyn $crate::concrete::ArtifactStoreBatchDigest<$mutation>>,$crate::concrete::RetainedCloneProgress)>,$crate::concrete::ValueError>{$crate::concrete::ArtifactStoreOneItemPreparationFactory::begin_batch_digest(&Self::glue(),edit,grant)}
   #[inline(never)]
   fn preflight(&self,mutation:&$mutation,lane:$crate::concrete::HistoryLane)->Result<$crate::concrete::ArtifactStoreOneItemFootprint,String>{$crate::concrete::ArtifactStoreOneItemPreparationFactory::preflight(&Self::glue(),mutation,lane)}
   #[inline(never)]
   fn begin_demand(&self,mutation:&$mutation,lane:$crate::concrete::HistoryLane)->Result<$crate::concrete::RetainedCloneBirthDemand,$crate::concrete::ValueError>{$crate::concrete::ArtifactStoreOneItemPreparationFactory::begin_demand(&Self::glue(),mutation,lane)}
   #[inline(never)]
   fn begin_copy_byte_demand(&self,mutation:&$mutation,lane:$crate::concrete::HistoryLane)->Result<usize,$crate::concrete::ValueError>{$crate::concrete::ArtifactStoreOneItemPreparationFactory::begin_copy_byte_demand(&Self::glue(),mutation,lane)}
   #[inline(never)]
   fn begin(&self,request:$crate::concrete::ArtifactStoreOneItemPreparationRequest<$snapshot,$mutation,$mutation>,grant:$crate::concrete::ArtifactStoreOneItemGrant)->Result<(Box<dyn $crate::concrete::ArtifactStoreOneItemPreparation<$snapshot,$mutation>>,$crate::concrete::RetainedCloneProgress),($crate::concrete::ValueError,$crate::concrete::ArtifactStoreOneItemPreparationRequest<$snapshot,$mutation,$mutation>)>{$crate::concrete::ArtifactStoreOneItemPreparationFactory::begin(&Self::glue(),request,grant)}
  }
  impl $crate::concrete::ArtifactReplayPreparationFactory<$snapshot,$mutation> for $name{
   #[inline(never)]
   fn preparation_birth_demand(&self)->$crate::concrete::RetirementDemand{$crate::concrete::ArtifactReplayPreparationFactory::preparation_birth_demand(&Self::glue())}
   #[inline(never)]
   fn begin(&self,request:$crate::concrete::ArtifactReplayPreparationRequest<$snapshot,$mutation>,grant:$crate::concrete::RetainedCloneGrant)->Result<(Box<dyn $crate::concrete::ArtifactReplayPreparation<$snapshot,$mutation>>,$crate::concrete::RetainedCloneProgress),($crate::concrete::ValueError,$crate::concrete::ArtifactReplayPreparationRequest<$snapshot,$mutation>)>{$crate::concrete::ArtifactReplayPreparationFactory::begin(&Self::glue(),request,grant)}
  }
 };
}

#[cfg(test)]
#[path="🧪️tests/📋️stages/🦀️.rs"]mod stage_contract;

/// 🔬️ Borrows already owned inverse rows for the external original-custody laws.
#[cfg(feature="test-support")]
pub fn inverse_rows<S:SnapshotProjection,M:RetainedMutation<S>>(owner:&MutationApplyEdit<S,M>)->Option<&[M]>{owner.inverse.as_ref().map(Vec::as_slice)}
