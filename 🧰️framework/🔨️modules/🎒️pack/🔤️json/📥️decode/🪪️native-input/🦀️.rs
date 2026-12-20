//! 🪪️ Borrowed immutable JSON becomes one native owner through the initiating decoder and funded frontiers.
use semio_framework_pack_json::{close_native_receiver,JsonGrammarCursor,JsonMemberPolicy,JsonReadLimits,JsonSourceCursor,JsonError};
use semio_framework_value::{DslValue,RetirementDemand,RetainedWorkOutcome,RetainedWorkPoll,RetirementPollExit,RetainedAllocationEffect,OriginalRetirementPoll,OriginalRetirementFailure,ValueError,ValueRefusalKind,OriginalRetirementControl};
use semio_framework_value::retained_clone::{RetainedCloneSource,RetainedCloneSourceAdmission,RetainedCloneClose,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,retained_clone_grant_admits};
use semio_framework_value_native_owned::{NativeReceive,NativeDecodeControl};
use semio_framework_value_native_owned::native_decoding::NativeReceivingFailure;
use semio_framework_value::native_decoding::owned::OriginalSourceTurnWitness;
use semio_framework_value_native_owned::owned::{NativeReceivingChild,NativeReceivingRecoverySlot,NativeLocalAuthority,NativeLocalProducer,NativeLocalOperation};
use semio_framework_value::native_decoding::{NativeReceivingEffectOutcome,OriginalConstructionPostProof,OriginalEffectReply,OriginalEffectReplyComplete};
use semio_framework_value_native_receiving_original::NativeReceivingOriginal;
use std::mem::{ManuallyDrop,size_of};
#[derive(Clone,Copy)]
enum Phase{Parse,Source,Shell,Receive,Ready}
/// 🧭️ Read-only scheduling state of a retained JSON local recovery.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum JsonLocalRecoveryState { Idle, Pending, Admit, Transfer, Take, Retire, Reset, Invalid }
/// 🧾️ Keeps the original text borrow, grammar, native receiver and retirement owners in one bounded lifecycle.
pub struct JsonNativeInputCursor<'source,T:NativeReceive<DslValue>+Sync>{
 source:&'source str,ledger:semio_framework_value::retained_clone::NativeAllocationIdentity,recipient:Option<u64>,phase:Phase,closing:bool,faulted:bool,
 parser:ManuallyDrop<Option<JsonGrammarCursor<DslValue>>>,
 admission:ManuallyDrop<Option<RetainedCloneSourceAdmission<DslValue,DslValue>>>,
 parsed:ManuallyDrop<Option<DslValue>>,source_owner:ManuallyDrop<Option<RetainedCloneSource<DslValue>>>,
 receiver:ManuallyDrop<Option<NativeReceivingOriginal<DslValue,T>>>,
 error:ManuallyDrop<Option<JsonError>>,action:NativeReceivingChild<ValueError>,local_recovery:NativeReceivingRecoverySlot<ValueError>,local_outcome:ManuallyDrop<Option<NativeReceivingEffectOutcome<ValueError>>>,local_authority:ManuallyDrop<Option<NativeLocalAuthority<ValueError>>>,retirement:RetainedCloneClose,
}
fn invalid(reason:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,reason)}
fn header<T>()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<T>(),depth:1,..Default::default()}}
fn add(mut demand:RetirementDemand,bytes:usize)->Result<RetirementDemand,ValueError>{demand.copy_bytes=demand.copy_bytes.checked_add(bytes).ok_or_else(||invalid("native JSON input extent overflow"))?;Ok(demand)}
fn refused(failure:semio_framework_value_native_owned::OriginalReceivingPrimary)->ValueError{failure.primary.or(failure.quote_refusal).or(failure.allocation_refusal).unwrap_or_else(||invalid("native JSON input construction refused")).with_retained_progress(failure.progress)}
impl<'source,T:NativeReceive<DslValue>+Sync> JsonNativeInputCursor<'source,T>{
 pub fn constructor_demand()->RetirementDemand{header::<Self>()}
 /// 🎟️ Admits the inline cursor before source traversal, retaining the exact immutable borrow.
 pub fn admit(source:&'source str,limits:JsonReadLimits,control:&NativeDecodeControl<'_>,grant:RetainedCloneGrant)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
  let d=Self::constructor_demand();if !retained_clone_grant_admits(grant,d){return Ok(None)}
  let (_,parser)=JsonSourceCursor::<_,DslValue>::new(source,JsonMemberPolicy::Reject,limits)?.into_grammar();
  Ok(Some((Self{source,ledger:control.ledger_identity(),recipient:control.retirement_recipient_identity(),phase:Phase::Parse,closing:false,faulted:false,parser:ManuallyDrop::new(Some(parser)),admission:ManuallyDrop::new(None),parsed:ManuallyDrop::new(None),source_owner:ManuallyDrop::new(None),receiver:ManuallyDrop::new(None),error:ManuallyDrop::new(None),action:Default::default(),local_recovery:Default::default(),local_outcome:ManuallyDrop::new(None),local_authority:ManuallyDrop::new(Some(semio_framework_value_native_owned::native_decoding::OriginalEffectAuthority::new(NativeLocalProducer::new()))),retirement:Default::default()},RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))
 }
  pub fn source(&self)->&'source str{self.source}
 pub fn ready(&self)->bool{!self.closing&&!self.faulted&&matches!(self.phase,Phase::Ready)&&!self.action.pending()&&self.local_recovery.terminal_is_empty()&&self.local_outcome.is_none()&&self.retirement.is_empty()}
 /// ✅️ Whether the decoder completed before closure, without reopening it.
 pub fn output_completed(&self)->bool{!self.faulted&&matches!(self.phase,Phase::Ready)}
 /// 🛑️ Reports an idle pre-receiver cancellation frontier without moving any owner.
 pub fn cancellation_frontier_idle(&self)->bool{self.closing&&matches!(self.phase,Phase::Parse|Phase::Source|Phase::Shell)&&!self.action.pending()&&self.local_recovery.terminal_is_empty()&&self.local_outcome.is_none()&&self.retirement.is_empty()&&self.receiver.is_none()}
 /// 📐️ Quotes the paid admission or cancellation of a fresh local request.
 pub fn local_request_demand()->RetirementDemand{NativeReceivingChild::<ValueError>::fresh_request_demand()}
 /// 🪪️ Freezes this cursor's next local request under the original Source and Work.
 pub fn arm_local_request<'a>(&mut self,control:&mut NativeDecodeControl<'_>,witness:OriginalSourceTurnWitness<'_>,body:usize,maximum:u64,grant:RetainedCloneGrant,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if let Err(error)=self.same(control){return Ok(reply.complete(Err(error.into())))}
  let binding=control.original_work_borrow().binding_identity()?;
  if self.closing||self.faulted||self.action.pending()||!binding.matches_effect(effect)||effect.work_source_turn()!=Some(witness.identity()){return Ok(reply.complete(Err(invalid("native JSON local admission changed its original Work").into())))}
  let demand=match self.demands(body,maximum){Ok(demand)=>demand,Err(error)=>return Ok(reply.complete(Err(error.into())))};
  let (work,tag)=match self.phase{
   Phase::Parse=>(maximum,1),
   Phase::Shell=>(1,18),
   Phase::Receive if self.receiver.as_ref().is_some_and(|receiver|receiver.output_ready()&&!receiver.pending_recovery_required())=>(1,19),
   Phase::Source=>{let Some(admission)=self.admission.as_ref()else{return Ok(reply.complete(Err(invalid("native JSON admission absent").into())))};let terminal=admission.terminal_is_empty();let projecting=admission.phase()=="projectionStart";let ready=admission.phase()=="ready";let work=if terminal||projecting||ready{1}else{admission.advance_work_demand()?};(work,if terminal{17}else if projecting{16}else if ready{9}else{2})},
   _=>return Ok(reply.complete(Err(invalid("native JSON phase has no local request").into()))),
  };
  self.action.arm_fresh_request(demand,grant,work,body,maximum,tag,effect,reply)
 }
 /// 🧹️ Cancels an admitted, unstarted local request under its original retirement Work.
 pub fn cancel_local_request<'a>(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if !self.closing||self.ledger!=control.ledger_identity()||self.recipient!=control.retirement_recipient_identity(){return Ok(reply.complete(Err(invalid("native JSON local cancellation changed its original decoder").into())))}
  if !control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?.matches_effect(effect)))?{return Ok(reply.complete(Err(invalid("native JSON local cancellation changed Work").into())))}
  self.action.cancel_fresh_request(effect,reply)
 }
 /// 🎯️ Reports an admitted fresh request with no started child or retained handback.
 pub fn needs_cancel_fresh_request(&self)->bool{self.closing&&self.action.fresh_request_armed()&&self.action.effect.has_no_retained_custody()&&self.local_recovery.terminal_is_empty()}
 /// 📐️ Quotes cancelling the fresh request and recording its exact arm link.
 pub fn cancel_fresh_request_linked_demand()->Result<RetirementDemand,ValueError>{NativeReceivingChild::<ValueError>::cancel_fresh_request_linked_demand()}
 /// 🛑️ Cancels only the unstarted original request under its accepted arm Post.
 pub fn cancel_local_request_linked<'a>(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,proof:&OriginalConstructionPostProof<'_>,arm:semio_framework_value::native_decoding::NativeReceivingConstructionBinding,ack:&mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if let Err(error)=self.same_retirement(control,effect){return Ok(reply.complete(Err(error.into())))}if !self.needs_cancel_fresh_request(){return Ok(reply.complete(Err(invalid("native JSON fresh request is not cancellable").into())))}self.action.cancel_fresh_request_linked(proof,arm,ack,effect,reply)
 }
 /// 📐️ Quotes admission of the completed local effect into its retained recovery slot.
 pub fn local_recovery_admission_demand()->RetirementDemand{NativeReceivingRecoverySlot::<ValueError>::admission_demand()}
 /// 🪪️ Admits the exact ready local effect under the original decoder Work.
 pub fn admit_local_recovery<'a>(&mut self,control:&mut NativeDecodeControl<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if let Err(error)=self.same(control){return Ok(reply.complete(Err(error.into())))}if !control.original_work_borrow().binding_identity()?.matches_effect(effect){return Ok(reply.complete(Err(invalid("native JSON recovery changed Work").into())))}self.local_recovery.admit(&mut self.action,effect,reply)
 }
 /// 📐️ Quotes the tracked transfer of the local typed outcome.
 pub fn local_transfer_demand(&self)->Result<RetirementDemand,ValueError>{self.local_recovery.transfer_demand(&self.action)}
 /// 📥️ Transfers the local outcome into the cursor-owned slot without publishing it.
 pub fn transfer_local_recovery<'a>(&mut self,control:&mut NativeDecodeControl<'_>,proof:&OriginalConstructionPostProof<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if let Err(error)=self.same(control){return Ok(reply.complete(Err(error.into())))}if !control.original_work_borrow().binding_identity()?.matches_effect(effect){return Ok(reply.complete(Err(invalid("native JSON transfer changed Work").into())))}self.local_recovery.transfer(proof,&mut self.action,effect,reply)
 }
 /// 📐️ Quotes the proof-gated move into the private outcome owner.
 pub fn local_take_demand()->Result<RetirementDemand,ValueError>{NativeReceivingRecoverySlot::<ValueError>::take_demand()}
 /// 🧳️ Holds the complete typed outcome privately after its original transfer Post.
 pub fn take_local_recovery<'a>(&mut self,control:&mut NativeDecodeControl<'_>,proof:&OriginalConstructionPostProof<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if let Err(error)=self.same(control){return Ok(reply.complete(Err(error.into())))}if !control.original_work_borrow().binding_identity()?.matches_effect(effect){return Ok(reply.complete(Err(invalid("native JSON handback changed Work").into())))}self.local_recovery.take(proof,&mut self.local_outcome,effect,reply)
 }
 /// 📐️ Quotes taking a complete typed local result into a proof-bound owner.
 pub fn local_owned_take_demand()->Result<RetirementDemand,ValueError>{NativeReceivingRecoverySlot::<ValueError>::take_owned_demand()}
 /// 🪪️ Observes only this decoder's actually started original local action.
 pub fn local_started_witness(&self,control:&mut NativeDecodeControl<'_>)->Result<Option<semio_framework_value::native_decoding::NativeReceivingPendingWitness>,ValueError>{self.same(control)?;self.action.effect.started_semantic_witness(control)}
 /// 📦️ Takes the complete local result only under this original decoder and transfer Post.
 pub fn take_local_recovery_owned<'a>(&mut self,control:&mut NativeDecodeControl<'_>,proof:&OriginalConstructionPostProof<'_>,output:&mut Option<semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if self.closing{return Ok(reply.complete(Err(invalid("native JSON normal handback requires live decoder").into())))}if let Err(error)=self.same(control){return Ok(reply.complete(Err(error.into())))}if !control.original_work_borrow().binding_identity()?.matches_effect(effect){return Ok(reply.complete(Err(invalid("native JSON owned handback changed Work").into())))}let binding=semio_framework_value_native_owned::owned::NativeReceivingDecoderBinding::capture(control)?;self.local_recovery.take_owned_bound(proof,output,binding,effect,reply)
 }
 /// 🪢️ Resets a live owned handback only after its result consumer has an accepted Post.
 pub fn reset_local_recovery_owned<'a>(&mut self,control:&mut NativeDecodeControl<'_>,take_proof:&OriginalConstructionPostProof<'_>,take:semio_framework_value::native_decoding::NativeReceivingConstructionBinding,owner:&mut semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>,consumer_ack:&semio_framework_value_native_owned::owned::NativeReceivingResetAck,consumer_proof:&OriginalConstructionPostProof<'_>,reset_ack:&mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if self.closing{return Ok(reply.complete(Err(invalid("native JSON normal reset requires live decoder").into())))}if let Err(error)=self.same(control){return Ok(reply.complete(Err(error.into())))}if !control.original_work_borrow().binding_identity()?.matches_effect(effect)||!owner.matches_take(take_proof)||!owner.terminal_is_empty()||!consumer_ack.accepts(take,consumer_proof)||self.local_outcome.is_some()||!self.retirement.is_empty(){return Ok(reply.complete(Err(invalid("native JSON owned handback is not accepted").into())))}self.local_recovery.reset_linked_owned(take_proof,take,&mut self.action,owner,consumer_ack,consumer_proof,reset_ack,effect,reply)
 }
 /// 📐️ Quotes owned reset, including its acknowledgement and owner Post identity.
 pub fn local_owned_reset_demand()->Result<RetirementDemand,ValueError>{let mut demand=Self::local_reset_demand();demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>>()).and_then(|bytes|bytes.checked_add(size_of::<Option<semio_framework_value::native_decoding::OriginalEffectPostIdentity>>())).ok_or_else(||invalid("native JSON owned reset demand overflow"))?;Ok(demand)}
 /// 📐️ Quotes owned reset with its exact original arm and consumer links.
 pub fn local_owned_reset_armed_demand()->Result<RetirementDemand,ValueError>{let mut demand=Self::local_owned_reset_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>>()).ok_or_else(||invalid("native JSON armed reset demand overflow"))?;Ok(demand)}
 /// 🪢️ Resets a live owned handback under its accepted take, consumer and arm Posts.
 pub fn reset_local_recovery_owned_armed<'a>(&mut self,control:&mut NativeDecodeControl<'_>,take_proof:&OriginalConstructionPostProof<'_>,take:semio_framework_value::native_decoding::NativeReceivingConstructionBinding,owner:&mut semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>,consumer_ack:&semio_framework_value_native_owned::owned::NativeReceivingResetAck,consumer_proof:&OriginalConstructionPostProof<'_>,arm_proof:&OriginalConstructionPostProof<'_>,arm:semio_framework_value::native_decoding::NativeReceivingConstructionBinding,arm_ack:&mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,reset_ack:&mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if self.closing{return Ok(reply.complete(Err(invalid("native JSON normal reset requires live decoder").into())))}if let Err(error)=self.same(control){return Ok(reply.complete(Err(error.into())))}if !control.original_work_borrow().binding_identity()?.matches_effect(effect)||self.local_outcome.is_some()||!self.retirement.is_empty(){return Ok(reply.complete(Err(invalid("native JSON armed handback changed Work").into())))}self.local_recovery.reset_linked_owned_armed(take_proof,take,&mut self.action,owner,consumer_ack,consumer_proof,arm_proof,arm,arm_ack,reset_ack,effect,reply)
 }
 /// 🧾️ Checks whether the original local recovery admission Post was accepted.
 pub fn local_admission_accepted(&self,proof:&OriginalConstructionPostProof<'_>)->bool{self.local_recovery.admission_accepted(proof)}
 /// 🧾️ Checks whether the original local outcome transfer Post was accepted.
 pub fn local_transfer_accepted(&self,proof:&OriginalConstructionPostProof<'_>)->bool{self.local_recovery.transfer_accepted(proof)}
 /// 🧾️ Checks whether the original local outcome take Post was accepted.
 pub fn local_take_accepted(&self,proof:&OriginalConstructionPostProof<'_>)->bool{self.local_recovery.handback_accepted(proof)}
 /// 👁️ Borrows the typed local result only after its exact handback Post was accepted.
 pub fn local_outcome<'a>(&'a self,proof:&OriginalConstructionPostProof<'_>)->Option<&'a NativeReceivingEffectOutcome<ValueError>>{self.local_recovery.handback_accepted(proof).then(||self.local_outcome.as_ref()).flatten()}
 /// 📐️ Quotes controlled retirement of the private local outcome.
 pub fn local_outcome_close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.retirement.next_owner_demands::<NativeReceivingEffectOutcome<ValueError>>(self.local_outcome.is_some(),&None,body)}
 /// ⛽️ Quotes the next private outcome retirement step.
 pub fn local_outcome_close_work(&self,body:usize)->Result<u64,ValueError>{self.retirement.next_owner_work::<NativeReceivingEffectOutcome<ValueError>>(self.local_outcome.is_some(),&None,body)}
 /// 👶️ Reports whether controlled outcome retirement requires its original Birth loan.
 pub fn local_outcome_requires_original_birth(&self)->bool{self.retirement.requires_original_birth()}
 /// 🪢️ Resolves only the already-selected outcome retirement Birth under its original Work.
 pub fn local_outcome_original_birth(&mut self,proof:&OriginalConstructionPostProof<'_>,original:&mut semio_framework_value_native_owned::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
  let binding=match original.original_work().binding_identity(){Ok(binding)=>binding,Err(error)=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})};
  if self.ledger!=original.ledger_identity()||self.recipient!=original.retirement_recipient_identity()||!self.local_recovery.handback_matches_work(proof,binding)||!self.retirement.requires_original_birth(){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("native JSON outcome Birth changed its original handback").into()),work:0})}self.retirement.step_original_birth(original,grant)
 }
 /// ♻️ Retires the private typed outcome under the accepted handback and original decoder.
 pub fn retire_local_outcome(&mut self,proof:&OriginalConstructionPostProof<'_>,control:&mut dyn OriginalRetirementControl,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  if self.ledger!=control.ledger_identity()||self.recipient!=control.retirement_recipient_identity()||!self.local_recovery.handback_matches(proof,effect){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("native JSON outcome retirement changed its original handback").into()),work:0})}
  if !self.retirement.is_empty(){return self.retirement.step_controlled(body,effect,control)}
  let turn=self.retirement.begin_granted(&mut self.local_outcome,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),work:turn.work})
 }
 /// 📐️ Quotes resetting the local recovery after private outcome retirement.
 pub fn local_reset_demand()->RetirementDemand{NativeReceivingRecoverySlot::<ValueError>::reset_demand()}
 /// 🧹️ Resets only after the accepted handback and controlled outcome retirement.
 pub fn reset_local_recovery<'a>(&mut self,control:&mut NativeDecodeControl<'_>,proof:&OriginalConstructionPostProof<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if let Err(error)=self.same(control){return Ok(reply.complete(Err(error.into())))}if self.local_outcome.is_some()||!self.retirement.is_empty()||!control.original_work_borrow().binding_identity()?.matches_effect(effect){return Ok(reply.complete(Err(invalid("native JSON outcome remains owned").into())))}self.local_recovery.reset(proof,&mut self.action,effect,reply)
 }
 /// 🛂️ Qualifies a cancelled cursor against its original decoder and retirement Work.
 fn same_retirement(&self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
  if !self.closing||self.ledger!=control.ledger_identity()||self.recipient!=control.retirement_recipient_identity(){return Err(invalid("native JSON retirement changed its original decoder"))}
  if !control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?.matches_effect(effect)))?{return Err(invalid("native JSON retirement changed its original Work"))}Ok(())
 }
 /// 🎟️ Admits an already-completed local result under the original retirement Work.
 pub fn admit_local_recovery_retirement<'a>(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if let Err(error)=self.same_retirement(control,effect){return Ok(reply.complete(Err(error.into())))}self.local_recovery.admit(&mut self.action,effect,reply)
 }
 /// 📥️ Transfers the original completed local result under its accepted Post.
 pub fn transfer_local_recovery_retirement<'a>(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,proof:&OriginalConstructionPostProof<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if let Err(error)=self.same_retirement(control,effect){return Ok(reply.complete(Err(error.into())))}self.local_recovery.transfer(proof,&mut self.action,effect,reply)
 }
 /// 🧳️ Retains the exact local result after its original handback Post.
 pub fn take_local_recovery_retirement<'a>(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,proof:&OriginalConstructionPostProof<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if let Err(error)=self.same_retirement(control,effect){return Ok(reply.complete(Err(error.into())))}self.local_recovery.take(proof,&mut self.local_outcome,effect,reply)
 }
 /// 📦️ Takes the complete local result under this original retirement decoder.
 pub fn take_local_recovery_owned_retirement<'a>(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,proof:&OriginalConstructionPostProof<'_>,output:&mut Option<semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if let Err(error)=self.same_retirement(control,effect){return Ok(reply.complete(Err(error.into())))}let binding=semio_framework_value_native_owned::owned::NativeReceivingDecoderBinding::capture_retirement(control)?;self.local_recovery.take_owned_bound(proof,output,binding,effect,reply)
 }
 /// 🪢️ Resets a cancelled owned handback only after its terminal consumer Post.
 pub fn reset_local_recovery_owned_retirement<'a>(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,take_proof:&OriginalConstructionPostProof<'_>,take:semio_framework_value::native_decoding::NativeReceivingConstructionBinding,owner:&mut semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>,consumer_ack:&semio_framework_value_native_owned::owned::NativeReceivingResetAck,consumer_proof:&OriginalConstructionPostProof<'_>,reset_ack:&mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if let Err(error)=self.same_retirement(control,effect){return Ok(reply.complete(Err(error.into())))}if !owner.matches_take(take_proof)||!owner.terminal_is_empty()||!consumer_ack.accepts(take,consumer_proof)||self.local_outcome.is_some()||!self.retirement.is_empty(){return Ok(reply.complete(Err(invalid("native JSON owned handback is not accepted").into())))}self.local_recovery.reset_linked_owned(take_proof,take,&mut self.action,owner,consumer_ack,consumer_proof,reset_ack,effect,reply)
 }
 /// 🪢️ Resets a cancelled owned handback under its accepted take, consumer and arm Posts.
 pub fn reset_local_recovery_owned_armed_retirement<'a>(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,take_proof:&OriginalConstructionPostProof<'_>,take:semio_framework_value::native_decoding::NativeReceivingConstructionBinding,owner:&mut semio_framework_value_native_owned::owned::NativeReceivingHandoff<ValueError>,consumer_ack:&semio_framework_value_native_owned::owned::NativeReceivingResetAck,consumer_proof:&OriginalConstructionPostProof<'_>,arm_proof:&OriginalConstructionPostProof<'_>,arm:semio_framework_value::native_decoding::NativeReceivingConstructionBinding,arm_ack:&mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,reset_ack:&mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if let Err(error)=self.same_retirement(control,effect){return Ok(reply.complete(Err(error.into())))}if self.local_outcome.is_some()||!self.retirement.is_empty(){return Ok(reply.complete(Err(invalid("native JSON armed handback remains owned").into())))}self.local_recovery.reset_linked_owned_armed(take_proof,take,&mut self.action,owner,consumer_ack,consumer_proof,arm_proof,arm,arm_ack,reset_ack,effect,reply)
 }
 /// 🧹️ Resets only the accepted handback after controlled result retirement.
 pub fn reset_local_recovery_retirement<'a>(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,proof:&OriginalConstructionPostProof<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if let Err(error)=self.same_retirement(control,effect){return Ok(reply.complete(Err(error.into())))}if self.local_outcome.is_some()||!self.retirement.is_empty(){return Ok(reply.complete(Err(invalid("native JSON outcome remains owned").into())))}self.local_recovery.reset(proof,&mut self.action,effect,reply)
 }
 /// 🪢️ Resets and records its original handback link without an intermediate reply.
 pub fn reset_local_recovery_linked_retirement<'a>(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,proof:&OriginalConstructionPostProof<'_>,preceding:semio_framework_value::native_decoding::NativeReceivingConstructionBinding,ack:&mut Option<semio_framework_value_native_owned::owned::NativeReceivingResetAck>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if let Err(error)=self.same_retirement(control,effect){return Ok(reply.complete(Err(error.into())))}if self.local_outcome.is_some()||!self.retirement.is_empty(){return Ok(reply.complete(Err(invalid("native JSON outcome remains owned").into())))}self.local_recovery.reset_linked(proof,preceding,&mut self.action,ack,effect,reply)
 }
 pub fn demands(&self,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{
  if self.closing{return self.close_demands(body)}if self.faulted{return Err(invalid("faulted native JSON input requires cleanup"))}
  let d=match self.phase{
   Phase::Parse=>add(self.parser.as_ref().ok_or_else(||invalid("native JSON parser absent"))?.normal_step_demands(self.source).map_err(|error|ValueError::literal(error.kind(),"native JSON grammar demand refused"))?,size_of::<Option<DslValue>>()+size_of::<Option<RetainedCloneSourceAdmission<DslValue,DslValue>>>())?,
   Phase::Source=>{let a=self.admission.as_ref().ok_or_else(||invalid("native JSON admission absent"))?;if a.terminal_is_empty(){header::<Option<RetainedCloneSourceAdmission<DslValue,DslValue>>>()}else if a.phase()=="projectionStart"{a.owned_projection_demand()?}else{a.next_demand()?}},
   Phase::Shell=>add(header::<Option<NativeReceivingOriginal<DslValue,T>>>(),size_of::<Option<RetainedCloneSource<DslValue>>>())?,
   Phase::Receive=>{let receiver=self.receiver.as_ref().ok_or_else(||invalid("native JSON receiver absent"))?;if receiver.output_ready()&&!receiver.pending_recovery_required(){RetirementDemand{depth:1,..Default::default()}}else{receiver.demands(body,maximum_work_units)?}},
   Phase::Ready=>self.receiver.as_ref().ok_or_else(||invalid("native JSON receiver absent"))?.take_demand()?,
  };add(d,size_of::<Phase>())
 }
 fn same(&self,control:&NativeDecodeControl<'_>)->Result<(),ValueError>{if self.ledger!=control.ledger_identity()||self.recipient!=control.retirement_recipient_identity(){Err(invalid("native JSON input changed its original decoder"))}else{Ok(())}}
 fn local(proof:Option<&OriginalConstructionPostProof<'_>>,action:&mut NativeReceivingChild<ValueError>,authority:&mut Option<NativeLocalAuthority<ValueError>>,control:&mut NativeDecodeControl<'_>,d:RetirementDemand,g:RetainedCloneGrant,q:u64,body:usize,maximum_work_units:u64,tag:u8,mut op:impl FnMut(&mut NativeDecodeControl<'_>,&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<RetainedCloneStep,ValueError>)->Result<RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>,ValueError>{
  if action.fresh_request_armed()&&action.tag!=tag{return Err(invalid("native JSON local action changed after admission"))}action.tag=tag;let authority=authority.as_mut().ok_or_else(||invalid("native JSON local authority is absent"))?;
  if action.fresh_request_armed(){let Some(proof)=proof else{return Ok(RetainedWorkPoll::Pending{work:0})};Ok(action.poll_local_retained_proven(proof,control,d,g,q,body,maximum_work_units,authority,|control,effect,authority,action|authority.drive(&mut NativeLocalOperation::Poll(&mut |effect|op(control,effect)),effect,action)))}else{Ok(action.poll_local(control,d,g,q,body,maximum_work_units,authority,|control,effect,authority,action|authority.drive(&mut NativeLocalOperation::Poll(&mut |effect|op(control,effect)),effect,action)))}
 }
 /// ⏯️ Performs one original grammar, source or native frontier and forwards its exact physical receipt.
 pub fn advance(&mut self,control:&mut NativeDecodeControl<'_>,witness:OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,grant:RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{
  match self.advance_turn(None,control,witness,body,maximum_work_units,grant){Ok(poll)=>poll,Err(error)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}
 }
 /// ⏯️ Advances an armed local request only while its accepted admission Post is borrowed.
 pub fn advance_armed(&mut self,proof:&OriginalConstructionPostProof<'_>,control:&mut NativeDecodeControl<'_>,witness:OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,grant:RetainedCloneGrant)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{if !self.action.fresh_request_armed(){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("native JSON local request is not armed").into()),work:0})}match self.advance_turn(Some(proof),control,witness,body,maximum_work_units,grant){Ok(poll)=>poll,Err(error)=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}}
 /// 🧾️ Polls the paid local action and returns its single-use observed carrier intact.
 pub fn advance_armed_observed(&mut self,permit:semio_framework_value_native_owned::owned::NativeReceivingInvocation,proof:&OriginalConstructionPostProof<'_>,control:&mut NativeDecodeControl<'_>,body:usize,maximum:u64,grant:RetainedCloneGrant)->Result<semio_framework_value_native_owned::owned::NativeReceivingObservedPoll,ValueError>{
  use semio_framework_value_native_owned::owned::NativeLocalOperation;
  use RetainedWorkPoll::Complete;
  self.same(control)?;if self.closing||self.faulted||!self.action.fresh_request_armed()||self.local_outcome.is_some()||!self.retirement.is_empty()||!self.local_recovery.terminal_is_empty(){return Err(invalid("native JSON observed action is not admitted"))}
  if self.action.request!=Some((body,maximum))||self.action.grant!=Some(grant){return Err(invalid("native JSON observed action changed its original slice"))}let demand=self.action.demand.ok_or_else(||invalid("native JSON observed demand absent"))?;let work=self.action.work.ok_or_else(||invalid("native JSON observed Work absent"))?;
  if grant.maximum_copy_bytes<size_of::<Phase>(){return Err(invalid("native JSON observed grant is too short"))}let child=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:grant.maximum_copy_bytes-size_of::<Phase>(),..grant};let authority=self.local_authority.as_mut().ok_or_else(||invalid("native JSON local authority is absent"))?;
  match self.action.tag{
   1=>{let capture=size_of::<Option<DslValue>>()+size_of::<Option<RetainedCloneSourceAdmission<DslValue,DslValue>>>();if child.maximum_copy_bytes<capture{return Err(invalid("native JSON observed parser grant is too short"))}let source=self.source;let parser=&mut self.parser;let admission=&mut self.admission;let error=&mut self.error;let faulted=&mut self.faulted;let phase=&mut self.phase;
    Ok(self.action.poll_local_retained_observed(permit,proof,control,demand,grant,work,body,maximum,authority,|control,effect,authority,action|authority.drive(&mut NativeLocalOperation::Poll(&mut |effect|{
     let parse=match parser.as_mut(){Some(parse)=>parse,None=>return Complete(RetainedWorkOutcome{result:Err(invalid("native JSON parser absent")),work:0})};let result=parse.step_source(source,1,control,&mut effect.nested(RetainedCloneGrant{maximum_copy_bytes:child.maximum_copy_bytes-capture,..child}),false);let work=u128::from(parse.last_turn_work());let mut progress=parse.normal_step_progress();progress.copied_bytes+=capture+size_of::<Phase>();match result{Ok(Some(value))=>{**admission=Some(RetainedCloneSourceAdmission::new(value,()));*phase=Phase::Source},Ok(None)=>{},Err(error_value)=>{let kind=error_value.kind();**error=Some(error_value);*faulted=true;return Complete(RetainedWorkOutcome{result:Err(ValueError::literal(kind,"native JSON input syntax refused").with_retained_progress(progress)),work})}}Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work})
    }),effect,action)))
   },
   tag @ (2|9|16|17)=>{let admission=&mut self.admission;let owner=&mut self.source_owner;let phase=&mut self.phase;
    Ok(self.action.poll_local_retained_observed(permit,proof,control,demand,grant,work,body,maximum,authority,|_,effect,authority,action|authority.drive(&mut NativeLocalOperation::Poll(&mut |effect|{
     if tag==17{match effect.performed(1){Ok(true)=>{},Ok(false)=>return Complete(RetainedWorkOutcome{result:Err(invalid("native JSON source completion exceeded Work")),work:0}),Err(error)=>return Complete(RetainedWorkOutcome{result:Err(error),work:0})}admission.take();*phase=Phase::Shell;return Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<RetainedCloneSourceAdmission<DslValue,DslValue>>>()+size_of::<Phase>(),..Default::default()})),work:1})}
     let Some(admission)=admission.as_mut()else{return Complete(RetainedWorkOutcome{result:Err(invalid("native JSON admission absent")),work:0})};let turn=if tag==16{admission.project_owned(&mut effect.nested(child))}else if tag==9{admission.take_output(owner,&mut effect.nested(child))}else{admission.advance(&mut effect.nested(child))};let result=turn.result.map(|step|{let mut progress=step.progress();progress.copied_bytes+=size_of::<Phase>();RetainedCloneStep::Progress(progress)});Complete(RetainedWorkOutcome{result,work:turn.work})
    }),effect,action)))
   },
   18=>{let owner=&mut self.source_owner;let receiver=&mut self.receiver;let phase=&mut self.phase;
    Ok(self.action.poll_local_retained_observed(permit,proof,control,demand,grant,work,body,maximum,authority,|_,effect,authority,action|authority.drive(&mut NativeLocalOperation::Poll(&mut |effect|{
     if owner.is_none()||receiver.is_some(){return Complete(RetainedWorkOutcome{result:Err(invalid("native JSON shell custody is invalid")),work:0})}
     match effect.performed(1){Ok(true)=>{},Ok(false)=>return Complete(RetainedWorkOutcome{result:Err(invalid("native JSON shell exceeded Work")),work:0}),Err(error)=>return Complete(RetainedWorkOutcome{result:Err(error),work:0})}
     **receiver=Some(NativeReceivingOriginal::new(owner.take().expect("validated source")));*phase=Phase::Receive;
     Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1})
    }),effect,action)))
   },
   19=>{let receiver=&self.receiver;let phase=&mut self.phase;
    Ok(self.action.poll_local_retained_observed(permit,proof,control,demand,grant,work,body,maximum,authority,|_,effect,authority,action|authority.drive(&mut NativeLocalOperation::Poll(&mut |effect|{
     if !receiver.as_ref().is_some_and(|receiver|receiver.output_ready()&&!receiver.pending_recovery_required()){return Complete(RetainedWorkOutcome{result:Err(invalid("native JSON receiver is not ready")),work:0})}
     match effect.performed(1){Ok(true)=>{},Ok(false)=>return Complete(RetainedWorkOutcome{result:Err(invalid("native JSON readiness exceeded Work")),work:0}),Err(error)=>return Complete(RetainedWorkOutcome{result:Err(error),work:0})}
     *phase=Phase::Ready;Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1})
    }),effect,action)))
   },
   _=>Err(invalid("native JSON observed action is not local")),
  }
 }
 fn advance_turn(&mut self,proof:Option<&OriginalConstructionPostProof<'_>>,control:&mut NativeDecodeControl<'_>,witness:OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,g:RetainedCloneGrant)->Result<RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>,ValueError>{
  use RetainedWorkPoll::{Complete,Pending};
  self.same(control)?;
  if self.closing{return Err(invalid("native JSON input requires retirement authority"))}if self.ready()&&!(self.action.pending()&&self.action.tag==19){return Err(invalid("native JSON input is ready for transfer"))}
  if self.action.fresh_request_armed()&&(proof.is_none()||self.action.effect.transfer_ready()||!self.local_recovery.terminal_is_empty()){return Ok(Pending{work:0})}
  if self.local_outcome.is_some()||!self.retirement.is_empty(){return Ok(Pending{work:0})}
  let in_flight=self.action.demand.is_some();
  let idle=||if in_flight{Pending{work:0}}else{Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})};
  let d=if self.action.fresh_request_armed()||self.action.pending()&&matches!(self.action.tag,18|19){self.action.demand.ok_or_else(||invalid("native JSON admitted demand absent"))?}else{self.demands(body,maximum_work_units)?};if maximum_work_units==0||!retained_clone_grant_admits(g,d){return Ok(idle())}
  if !in_flight{control.checkpoint()?}
  let child=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:g.maximum_copy_bytes-size_of::<Phase>(),..g};
  let q=if in_flight{self.action.work.unwrap_or(1)}else{match self.phase{Phase::Parse=>maximum_work_units,Phase::Source=>match self.admission.as_ref(){Some(a) if a.terminal_is_empty()||a.phase()=="projectionStart"=>1,Some(a) if a.phase()!="ready"=>a.advance_work_demand()?,_=>1},_=>1}};
  let selected=if self.action.fresh_request_armed()||self.action.pending()&&matches!(self.action.tag,18|19){match self.action.tag{1=>Phase::Parse,2|9|16|17=>Phase::Source,18=>Phase::Shell,19=>Phase::Receive,_=>return Err(invalid("native JSON admitted action is not local"))}}else{self.phase};
  let poll=match selected{
   Phase::Parse=>{
    let capture=size_of::<Option<DslValue>>()+size_of::<Option<RetainedCloneSourceAdmission<DslValue,DslValue>>>();
    let source=self.source;let parser=&mut self.parser;let admission=&mut self.admission;let error=&mut self.error;let faulted=&mut self.faulted;let phase_slot=&mut self.phase;
    Self::local(proof,&mut self.action,&mut self.local_authority,control,d,g,q,body,maximum_work_units,1,|control,effect|{
     let parse=match parser.as_mut(){Some(parse)=>parse,None=>return Complete(RetainedWorkOutcome{result:Err(invalid("native JSON parser absent")),work:0})};
     let result=parse.step_source(source,1,control,&mut effect.nested(RetainedCloneGrant{maximum_copy_bytes:child.maximum_copy_bytes-capture,..child}),false);
     let work=u128::from(parse.last_turn_work());let mut p=parse.normal_step_progress();p.copied_bytes+=capture;
     match result{Ok(Some(value))=>{**admission=Some(RetainedCloneSourceAdmission::new(value,()));*phase_slot=Phase::Source},Ok(None)=>{},Err(e)=>{let kind=e.kind();**error=Some(e);*faulted=true;p.copied_bytes+=size_of::<Phase>();return Complete(RetainedWorkOutcome{result:Err(ValueError::literal(kind,"native JSON input syntax refused").with_retained_progress(p)),work})}}
     Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(p)),work})
    })?
   },
   Phase::Source=>{
    if self.admission.as_ref().is_some_and(|admission|admission.terminal_is_empty())||self.action.tag==17{
     let admission=&mut self.admission;let phase_slot=&mut self.phase;
     return Ok(Self::local(proof,&mut self.action,&mut self.local_authority,control,d,g,q,body,maximum_work_units,17,|_,effect|{match effect.performed(1){Ok(true)=>{},Ok(false)=>return Complete(RetainedWorkOutcome{result:Err(invalid("native JSON source completion exceeded Work")),work:1}),Err(error)=>return Complete(RetainedWorkOutcome{result:Err(error),work:1})}admission.take();*phase_slot=Phase::Shell;Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<Option<RetainedCloneSourceAdmission<DslValue,DslValue>>>(),..Default::default()})),work:1})})?.and_then(|step|{let mut p=step.progress();p.copied_bytes=p.copied_bytes.checked_add(size_of::<Phase>()).ok_or_else(||NativeReceivingFailure::from(invalid("native JSON input receipt overflow")))?;Ok(RetainedCloneStep::Progress(p))}));
    }
    let admission=self.admission.as_mut().ok_or_else(||invalid("native JSON admission absent"))?;
    let ready=admission.phase()=="ready"||self.action.tag==9;let projecting=admission.phase()=="projectionStart"||self.action.tag==16;let owner=&mut self.source_owner;
    let poll=Self::local(proof,&mut self.action,&mut self.local_authority,control,d,g,q,body,maximum_work_units,if projecting{16}else if ready{9}else{2},|_,effect|{let turn=if projecting{admission.project_owned(&mut effect.nested(child))}else if ready{admission.take_output(owner,&mut effect.nested(child))}else{admission.advance(&mut effect.nested(child))};Complete(RetainedWorkOutcome{result:turn.result.map(|step|RetainedCloneStep::Progress(step.progress())),work:turn.work})})?;
    if matches!(&poll,Complete(turn) if turn.result.is_ok())&&self.admission.as_ref().is_some_and(|admission|admission.terminal_is_empty()){self.admission.take();self.phase=Phase::Shell}
    poll
   },
   Phase::Shell=>{let owner=&mut self.source_owner;let receiver=&mut self.receiver;let phase=&mut self.phase;
    Self::local(proof,&mut self.action,&mut self.local_authority,control,d,g,q,body,maximum_work_units,18,|_,effect|{
     if owner.is_none()||receiver.is_some(){return Complete(RetainedWorkOutcome{result:Err(invalid("native JSON shell custody is invalid")),work:0})}
     match effect.performed(1){Ok(true)=>{},Ok(false)=>return Complete(RetainedWorkOutcome{result:Err(invalid("native JSON shell exceeded Work")),work:0}),Err(error)=>return Complete(RetainedWorkOutcome{result:Err(error),work:0})}
     **receiver=Some(NativeReceivingOriginal::new(owner.take().expect("validated source")));*phase=Phase::Receive;
     Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes-size_of::<Phase>(),..Default::default()})),work:1})
    })?
   },
   Phase::Receive=>{
    if self.receiver.as_ref().is_some_and(|receiver|receiver.output_ready()&&!receiver.pending_recovery_required())||self.action.tag==19{
     let receiver=&self.receiver;let phase=&mut self.phase;
     Self::local(proof,&mut self.action,&mut self.local_authority,control,d,g,q,body,maximum_work_units,19,|_,effect|{
      if !receiver.as_ref().is_some_and(|receiver|receiver.output_ready()&&!receiver.pending_recovery_required()){return Complete(RetainedWorkOutcome{result:Err(invalid("native JSON receiver is not ready")),work:0})}
      match effect.performed(1){Ok(true)=>{},Ok(false)=>return Complete(RetainedWorkOutcome{result:Err(invalid("native JSON readiness exceeded Work")),work:0}),Err(error)=>return Complete(RetainedWorkOutcome{result:Err(error),work:0})}
      *phase=Phase::Ready;Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:1})
     })?
    }else{
     self.receiver.as_mut().ok_or_else(||invalid("native JSON receiver absent"))?.advance(control,witness,body,maximum_work_units,RetainedCloneGrant{maximum_items:g.maximum_items,..child}).and_then(|step|Ok(RetainedCloneStep::Progress(step.progress())))
    }
   },
   Phase::Ready=>return Err(invalid("native JSON input already ready")),
  };
  Ok(poll.and_then(|step|{let mut p=step.progress();p.copied_bytes=p.copied_bytes.checked_add(size_of::<Phase>()).ok_or_else(||NativeReceivingFailure::from(invalid("native JSON input receipt overflow")))?;Ok(RetainedCloneStep::Progress(p))}))
 }
 /// 📤️ Transfers the original typed result into the caller's slot while retaining funded parser and source cleanup.
 pub fn take(&mut self,control:&mut NativeDecodeControl<'_>,output:&mut Option<T>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,ValueError>{
  let grant=effect.grant();let mut work=0u128;let result=(||{
   self.same(control)?;if !self.ready(){return Err(invalid("native JSON input is not ready"))}let d=self.demands(grant.maximum_copy_bytes,effect.maximum_work_units())?;
   if !retained_clone_grant_admits(grant,d){return Ok(RetainedCloneStep::Progress(Default::default()))}control.checkpoint()?;
   let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-size_of::<Phase>(),..grant};
   let turn=match self.receiver.as_mut().ok_or_else(||invalid("native JSON receiver absent"))?.take(output,&mut effect.nested(child)){RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{..}=>return Err(invalid("native JSON take left its producer reply pending"))};work=turn.work;
   let mut p=turn.result.map_err(refused)?.progress();p.copied_bytes+=size_of::<Phase>();
   if output.is_none(){return Ok(RetainedCloneStep::Progress(p))}self.begin_close();Ok(RetainedCloneStep::Complete(p))
  })();RetainedWorkOutcome{result,work}
 }
 /// 🛑️ Marks cancellation without losing any partially admitted owner or original source.
 pub fn begin_close(&mut self){self.closing=true;}
 /// 🔎️ Observes the private handback without transferring any Post authority.
 pub fn local_recovery_state(&self)->JsonLocalRecoveryState{
  use semio_framework_value_native_owned::owned::NativeReceivingRecoveryState as State;
  match self.local_recovery.state(&self.action){
   State::Idle=>if self.local_outcome.is_some(){JsonLocalRecoveryState::Invalid}else if self.action.pending(){JsonLocalRecoveryState::Pending}else{JsonLocalRecoveryState::Idle},
   State::Ready=>if self.local_outcome.is_none()&&self.retirement.is_empty(){JsonLocalRecoveryState::Admit}else{JsonLocalRecoveryState::Invalid},
   State::Admitted=>if self.local_outcome.is_none()&&self.retirement.is_empty(){JsonLocalRecoveryState::Transfer}else{JsonLocalRecoveryState::Invalid},
   State::Transferred=>if self.local_outcome.is_none()&&self.retirement.is_empty(){JsonLocalRecoveryState::Take}else{JsonLocalRecoveryState::Invalid},
   State::Taken=>if self.local_outcome.is_some()||!self.retirement.is_empty(){JsonLocalRecoveryState::Retire}else{JsonLocalRecoveryState::Reset},
   State::Invalid=>JsonLocalRecoveryState::Invalid,
  }
 }
 /// 🎯️ Reports a completed native receiver awaiting its funded ready-state transition.
 pub fn needs_receiver_ready_request(&self)->bool{matches!(self.phase,Phase::Receive)&&self.receiver.as_ref().is_some_and(|receiver|receiver.output_ready()&&!receiver.pending_recovery_required())}
 /// 🎟️ Reports a live grammar/source frontier requiring original local admission.
 pub fn needs_local_request(&self)->bool{!self.closing&&!self.faulted&&(matches!(self.phase,Phase::Parse|Phase::Source|Phase::Shell)||self.needs_receiver_ready_request())&&!self.action.pending()&&self.local_recovery.terminal_is_empty()&&self.local_outcome.is_none()&&self.retirement.is_empty()}
 /// 🧾️ The frozen local request belongs to this cursor until its original reply settles.
 pub fn pending_local_request(&self)->Option<(usize,u64,RetainedCloneGrant)>{let(body,work)=self.action.request?;Some((body,work,self.action.grant?))}
 pub fn pending_local_action(&self)->bool{self.action.pending()}
 /// 🧾️ The frozen request of the native receiver owner's own original action.
 pub fn pending_receiver_own_request(&self)->Option<(usize,u64,RetainedCloneGrant)>{self.receiver.as_ref()?.pending_own_request()}
 pub fn pending_receiver_own_action(&self)->bool{self.receiver.as_ref().is_some_and(|receiver|receiver.pending_own_action())}
 /// ⏳️ A deeper native receiver requires its own original-action recovery before retirement.
 pub fn pending_nested_recovery(&self)->bool{self.receiver.as_ref().is_some_and(|receiver|receiver.pending_nested_action())}
 /// 🛟️ Settles only the already-started local action; it never begins a parser or source operation.
 pub fn recover_local(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{
  if !self.closing||self.ledger!=control.ledger_identity()||self.recipient!=control.retirement_recipient_identity(){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("native JSON recovery changed its original decoder").into()),work:0})}
  if !self.action.pending(){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}
  let Some(authority)=self.local_authority.as_mut()else{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("native JSON local authority is absent").into()),work:0})};
  self.action.recover_original(control,authority,|_,effect,authority,action|authority.drive(&mut NativeLocalOperation::Poll(&mut |_|RetainedWorkPoll::Pending{work:0}),effect,action))
 }
 /// 🛟️ Settles only the native receiver owner's own existing action under its original authority.
 pub fn recover_receiver_own(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{
  if !self.closing||self.ledger!=control.ledger_identity()||self.recipient!=control.retirement_recipient_identity(){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("native JSON receiver recovery changed its original decoder").into()),work:0})}
  match self.receiver.as_mut(){Some(receiver)=>receiver.recover_pending_own(control),None=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}
 }
 /// 🛟️ Delegates an already-pending nested receiver action without invoking a fresh advance.
 pub fn recover_nested(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{
  if !self.closing||self.ledger!=control.ledger_identity()||self.recipient!=control.retirement_recipient_identity()||self.action.pending()||self.pending_receiver_own_action(){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("native JSON nested recovery changed its original action").into()),work:0})}
  match self.receiver.as_mut(){Some(receiver)=>receiver.recover_pending_nested(control),None=>RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid("native JSON nested receiver is absent").into()),work:0})}
 }
 pub fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.closing{return Err(invalid("native JSON input cleanup not started"))}
  if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<DslValue>(false,&None,body)}
  if let Some(a)=self.admission.as_ref(){return if a.terminal_is_empty(){Ok(RetirementDemand{depth:1,..Default::default()})}else if a.phase()!="ready"&&a.projection_result()==Some(true){Ok(a.discard_projection_demand())}else{a.next_return_demand()}}
  if let Some(r)=self.receiver.as_ref(){return if r.terminal_is_empty(){Ok(RetirementDemand{depth:1,..Default::default()})}else if r.is_closing(){r.close_demands(body)}else{r.begin_close_demand()}}
  if let Some(s)=self.source_owner.as_ref(){return if s.terminal_is_empty(){Ok(RetirementDemand{depth:1,..Default::default()})}else{s.next_close_demand(body)}}
  macro_rules! owner{($field:ident,$ty:ty)=>{if self.$field.is_some(){return self.retirement.next_owner_demands::<$ty>(true,&None,body)}};}
  owner!(parser,JsonGrammarCursor<DslValue>);owner!(parsed,DslValue);owner!(error,JsonError);owner!(local_authority,NativeLocalAuthority<ValueError>);Ok(Default::default())
 }
 /// ⚖️ Quotes the work of the next cleanup action so the caller can open exactly one effect for it.
 pub fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{
  if !self.closing{return Err(invalid("native JSON input cleanup not started"))}
  if !self.retirement.is_empty(){return self.retirement.next_owner_work::<DslValue>(false,&None,body)}
  if let Some(a)=self.admission.as_ref(){return if a.terminal_is_empty(){Ok(1)}else if a.phase()!="ready"&&a.projection_result()==Some(true){Ok(1)}else{a.return_work_demand()}}
  if let Some(r)=self.receiver.as_ref(){return if r.terminal_is_empty(){Ok(1)}else if r.is_closing(){r.close_work_demand(body)}else{r.begin_close_work_demand()}}
  if let Some(s)=self.source_owner.as_ref(){return if s.terminal_is_empty(){Ok(1)}else{s.next_close_work_demand(body)}}
  macro_rules! owner{($field:ident,$ty:ty)=>{if self.$field.is_some(){return self.retirement.next_owner_work::<$ty>(true,&None,body)}};}
  owner!(parser,JsonGrammarCursor<DslValue>);owner!(parsed,DslValue);owner!(error,JsonError);owner!(local_authority,NativeLocalAuthority<ValueError>);Ok(0)
 }
 /// ⚖️ Quotes the work of transferring the ready typed result into the caller's slot.
 pub fn take_work_demand(&self)->Result<u64,ValueError>{if !self.ready(){return Err(invalid("native JSON input is not ready"))}self.receiver.as_ref().ok_or_else(||invalid("native JSON receiver absent"))?.take_work_demand()}
 /// ♻️ Releases each actual source, parser and native receiver under the same retirement issuer.
 pub fn close_step(&mut self,control:&mut dyn OriginalRetirementControl,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  use RetirementPollExit as X;
  let grant=effect.grant();let body=grant.maximum_copy_bytes;
  let result=(||->Result<RetainedCloneStep,X>{
   if self.ledger!=control.ledger_identity()||self.recipient!=control.retirement_recipient_identity(){return Err(invalid("native JSON input cleanup changed its original decoder").into())}
   if self.action.pending()||self.receiver.as_ref().is_some_and(|receiver|receiver.pending_recovery_required()){return Err(invalid("native JSON input requires original receiving recovery").into())}
   let d=self.close_demands(body)?;if !retained_clone_grant_admits(grant,d){return Ok(RetainedCloneStep::Progress(Default::default()))}
   if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}
   if !self.retirement.is_empty(){return X::resume(self.retirement.step_granted(body,effect))}
   if self.admission.as_ref().is_some_and(|a|a.terminal_is_empty()){self.admission.take();X::pay(effect,1)?;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}
   if let Some(a)=self.admission.as_mut(){if a.phase()=="ready"{let turn=a.take_output(&mut self.source_owner,effect);return turn.result.map(|step|RetainedCloneStep::Progress(step.progress())).map_err(Into::into)}if a.projection_result()==Some(true){let turn=a.discard_projection(effect);return turn.result.map(|step|RetainedCloneStep::Progress(step.progress())).map_err(Into::into)}let mut returned=None;let turn=a.return_inputs(&mut returned,effect);if let Some((parsed,()))=returned{*self.parsed=Some(parsed)}if a.terminal_is_empty(){self.admission.take();}return turn.result.map(|step|RetainedCloneStep::Progress(step.progress())).map_err(Into::into)}
   if let Some(receiver)=self.receiver.as_mut(){
    if receiver.terminal_is_empty(){self.receiver.take();X::pay(effect,1)?;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}
    return match close_native_receiver(receiver,body,effect){RetainedWorkPoll::Pending{work}=>Err(X::Pending(work)),RetainedWorkPoll::Complete(turn)=>turn.result.map_err(Into::into)};
   }
   if let Some(owner)=self.source_owner.as_mut(){if owner.terminal_is_empty(){self.source_owner.take();X::pay(effect,1)?;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()}))}return X::resume(owner.close_step(body,effect))}
   macro_rules! owned{($field:ident)=>{if self.$field.is_some(){let turn=self.retirement.begin_granted(&mut self.$field,effect);if let Some(step)=turn.result?{return Ok(step)}}};}
   owned!(parser);owned!(parsed);owned!(error);owned!(local_authority);Ok(RetainedCloneStep::Complete(Default::default()))
  })();X::settle(effect,result)
 }
 pub fn terminal_is_empty(&self)->bool{self.closing&&self.parser.is_none()&&self.admission.is_none()&&self.parsed.is_none()&&self.source_owner.is_none()&&self.receiver.is_none()&&self.error.is_none()&&self.local_outcome.is_none()&&self.local_recovery.terminal_is_empty()&&self.local_authority.is_none()&&self.action.terminal_is_empty()&&self.retirement.is_empty()}
}
impl<T:NativeReceive<DslValue>+Sync> Drop for JsonNativeInputCursor<'_,T>{fn drop(&mut self){assert!(self.terminal_is_empty()||std::thread::panicking(),"native JSON input requires funded cleanup")}}
#[cfg(test)]
#[path="🧪️tests.rs"]
mod tests;
