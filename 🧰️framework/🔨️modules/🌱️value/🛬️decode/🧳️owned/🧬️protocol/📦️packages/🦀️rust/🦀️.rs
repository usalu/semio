//! 🛬️ Canonical retained native receiving and original-close protocol.
#[cfg(test)]
extern crate self as semio_framework_value_native_receiver_protocol;
#[cfg(test)]
#[path="../../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs"]
mod retained_outcome_tests;
pub use semio_framework_value_control_contract::*;
pub use semio_framework_value_native_decoding::native_decoding::{NativeDecodeControl,OriginalReceivingPrimary,NativeReceivingFailure,OriginalEffectReply,OriginalEffectReplyComplete};
pub use semio_framework_value_retained_clone::retained_clone;
pub use semio_framework_value_retirement::{OriginalRetirementOutcome,OriginalRetirementPoll,OriginalRetirementFailure,OriginalRetirementCloseLoan};
use retained_clone::RetainedCloneRef;
pub use semio_framework_value_native_clone_engine::RetainedCursorRelease;

pub fn receiving_capacity(control:&NativeDecodeControl<'_>,bytes:usize)->Result<(),ValueError>{if control.owned_bytes().checked_add(bytes).is_none_or(|next|next>control.maximum_bytes()){Err(ValueError::literal(crate::ValueRefusalKind::OwnershipLimit,"native decoding ownership exceeds caller limit"))}else{Ok(())}}

/// 🧾️ The full original child, work and receiving causes remain independent.
pub type NativeReceivingChildFailure<E:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectError=ValueError>=semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectFailure<E>;
/// 🧳️ Wraps one settled typed effect without flattening its independently owned causes.
pub trait NativeReceivingChildError:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectError+Sized{fn into_native_failure(failure:NativeReceivingChildFailure<Self>)->NativeReceivingFailure;}
impl NativeReceivingChildError for ValueError{fn into_native_failure(failure:NativeReceivingChildFailure<Self>)->NativeReceivingFailure{NativeReceivingFailure::ValueEffect(failure)}}
impl NativeReceivingChildError for OriginalRetirementFailure{fn into_native_failure(failure:NativeReceivingChildFailure<Self>)->NativeReceivingFailure{NativeReceivingFailure::RetirementEffect(failure)}}
impl NativeReceivingChildError for OriginalReceivingPrimary{fn into_native_failure(failure:NativeReceivingChildFailure<Self>)->NativeReceivingFailure{NativeReceivingFailure::ReceivingEffect(failure)}}
/// 🪪️ A fresh Source invocation's single-use permit for one actual child poll.
pub struct NativeReceivingInvocation{identity:usize}
/// 🔐️ The Source keeps this key until its corresponding poll is posted.
pub struct NativeReceivingInvocationKey{identity:usize}
impl NativeReceivingInvocation{
 /// 🌱️ Issues a fresh permit and its private matching key without allocating.
 pub fn issue()->Result<(Self,NativeReceivingInvocationKey),ValueError>{
  static NEXT:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(1);
  let identity=NEXT.fetch_update(std::sync::atomic::Ordering::Relaxed,std::sync::atomic::Ordering::Relaxed,|n|n.checked_add(1)).map_err(|_|ValueError::invariant("native receiving invocation identities exhausted"))?;
  Ok((Self{identity},NativeReceivingInvocationKey{identity}))
 }
}
impl semio_framework_value_retirement::retirement::RetireOwned for NativeReceivingInvocation{
 type RetirementCursor=<() as semio_framework_value_retirement::retirement::RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value_retirement::retirement::RetireOwned::retirement_seed(())}
 fn controlled_retirement_supported()->bool{<() as semio_framework_value_retirement::retirement::RetireOwned>::controlled_retirement_supported()}
}
impl semio_framework_value_retirement::retirement::RetireOwned for NativeReceivingInvocationKey{
 type RetirementCursor=<() as semio_framework_value_retirement::retirement::RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value_retirement::retirement::RetireOwned::retirement_seed(())}
 fn controlled_retirement_supported()->bool{<() as semio_framework_value_retirement::retirement::RetireOwned>::controlled_retirement_supported()}
}
/// 🧳️ Owns the complete result and authenticated action of one permitted child poll.
pub struct NativeReceivingObservedPoll{
 identity:usize,pending:bool,work:u128,step:Option<RetainedCloneStep>,failure:Option<NativeReceivingFailure>,witness:Option<semio_framework_value_native_decoding::native_decoding::NativeReceivingPendingWitness>,observation_failure:Option<ValueError>,completed_in_invocation:bool,
}
impl NativeReceivingObservedPoll{
 /// 🔎️ Checks the exact Source invocation without consuming either owner.
 pub fn matches(&self,key:&NativeReceivingInvocationKey)->bool{self.identity==key.identity}
 /// 🪪️ Borrows the authenticated started action, if observation succeeded.
 pub fn witness(&self)->Option<&semio_framework_value_native_decoding::native_decoding::NativeReceivingPendingWitness>{self.witness.as_ref()}
 /// 🏁️ Reports that this same poll started and completed the semantic child.
 pub fn completed_in_invocation(&self)->bool{self.completed_in_invocation}
 /// 📊️ Borrows the complete poll and its independent observation refusal.
 pub fn observation(&self)->(bool,u128,Option<RetainedCloneStep>,Option<&NativeReceivingFailure>,Option<&ValueError>){(self.pending,self.work,self.step,self.failure.as_ref(),self.observation_failure.as_ref())}
}
impl semio_framework_value_retirement::retirement::RetireOwned for NativeReceivingObservedPoll{
 type RetirementCursor=<(Option<NativeReceivingFailure>,Option<ValueError>) as semio_framework_value_retirement::retirement::RetireOwned>::RetirementCursor;
 fn retirement_ready(&self)->bool{use semio_framework_value_retirement::retirement::RetireOwned;self.failure.retirement_ready()&&self.observation_failure.retirement_ready()}
 fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value_retirement::retirement::RetireOwned::retirement_seed((self.failure,self.observation_failure))}
 fn controlled_retirement_supported()->bool{semio_framework_value_retirement::retirement::support::controlled_retirement_supported::<Self>()}
 fn controlled_retirement_supported_in(path:&semio_framework_value_retirement::retirement::RetirementSupport<'_>)->bool{path.supports::<Option<NativeReceivingFailure>>()&&path.supports::<Option<ValueError>>()}
}
/// 📬️ Resident receiving action and its complete original failure remain owned until funded settlement.
pub struct NativeReceivingChild<E:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectError=ValueError>{
 effect:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffect<E>,
 pub demand:Option<RetirementDemand>,
 pub grant:Option<RetainedCloneGrant>,
 pub work:Option<u64>,
 pub ceiling:Option<u64>,
 pub request:Option<(usize,u64)>,
 pub tag:u8,
 recovery:Option<(OriginalWorkBindingIdentity,OriginalWorkActionIdentity)>,
 fresh_binding:Option<OriginalWorkBindingIdentity>,
 fresh_post:Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity>,
}
impl<E:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectError> Default for NativeReceivingChild<E>{fn default()->Self{Self{effect:Default::default(),demand:None,grant:None,work:None,ceiling:None,request:None,tag:0,recovery:None,fresh_binding:None,fresh_post:None}}}
/// 🔎️ Read-only custody phase of the original receiving handback.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NativeReceivingRecoveryState { Idle, Ready, Admitted, Transferred, Taken, Invalid }
/// 🪢️ Identifies an accepted reset Post and the exact handback Post it consumed.
#[derive(Clone,Copy)]
pub struct NativeReceivingResetAck{preceding:semio_framework_value_native_decoding::native_decoding::NativeReceivingConstructionBinding,post:semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity}
impl NativeReceivingResetAck{
 /// ✅️ Admits the exact handback and accepted reset Post.
 pub fn accepts(&self,preceding:semio_framework_value_native_decoding::native_decoding::NativeReceivingConstructionBinding,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>)->bool{self.preceding==preceding&&self.post.accepts_post(proof)}
 /// ✅️ Admits the reset Post that was actually produced with this acknowledgement.
 pub fn accepted_reset(&self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>)->bool{self.post.accepts_post(proof)}
}
/// 🪪️ Decoder, recipient and Work identities borrowed from an actual native control.
#[derive(Clone,Copy)]
pub struct NativeReceivingDecoderBinding{ledger:NativeAllocationIdentity,recipient:Option<u64>,work:OriginalWorkBindingIdentity}
impl NativeReceivingDecoderBinding{
 /// 📍️ Captures the active decoder loan and its original Work.
 pub fn capture(control:&mut NativeDecodeControl<'_>)->Result<Self,ValueError>{let work=control.original_work_borrow().binding_identity()?;Ok(Self{ledger:control.ledger_identity(),recipient:control.retirement_recipient_identity(),work})}
 /// 📍️ Captures the active retirement decoder loan and its original Work.
 pub fn capture_retirement(control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->Result<Self,ValueError>{let work=control.with_original_work_and_construction(|work,_|work.binding_identity())?;Ok(Self{ledger:control.ledger_identity(),recipient:control.retirement_recipient_identity(),work})}
 fn accepts(&self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,effect:&RetainedAllocationEffect<'_>)->bool{self.work==proof.work_binding()&&self.work.matches_effect(effect)}
 fn same_retirement(&self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->Result<bool,ValueError>{if self.ledger!=control.ledger_identity()||self.recipient!=control.retirement_recipient_identity(){return Ok(false)}control.with_original_work_and_construction(|work,_|Ok(work.binding_identity()?==self.work))}
}
/// 🧾️ Borrows the exact retained result and its authenticated original Post.
pub struct NativeReceivingHandoffEvidence<'a,E:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectError>{outcome:&'a semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectOutcome<E>,semantic:(OriginalWorkBindingIdentity,OriginalWorkActionIdentity),proof:&'a semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'a>}
impl<'a,E:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectError> NativeReceivingHandoffEvidence<'a,E>{
 /// 📏️ Reads the actual retained semantic progress without consuming its outcome.
 pub fn retained_progress(&self)->RetainedCloneProgress{match &self.outcome.result{Ok(step)=>step.progress(),Err(failure)=>failure.retained_progress()}}
 /// ⛽️ Reads the actual retained result Work.
 pub fn work(&self)->u128{self.outcome.work}
 /// 🪪️ Reads the original semantic Work binding and action recorded by the receiving child.
 pub fn semantic_identity(&self)->(OriginalWorkBindingIdentity,OriginalWorkActionIdentity){self.semantic}
 /// 🪪️ Borrows the exact authenticated take Post.
 pub fn proof(&self)->&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'a>{self.proof}
}
/// 🧳️ Owns one exact original typed outcome behind its accepted handback Post.
pub struct NativeReceivingHandoff<E:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectError>{post:semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity,semantic:(OriginalWorkBindingIdentity,OriginalWorkActionIdentity),reset_post:Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity>,decoder:Option<NativeReceivingDecoderBinding>,retirement:retained_clone::RetainedCloneClose,retiring:bool,outcome:std::mem::ManuallyDrop<Option<semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectOutcome<E>>>}
impl<E:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectError> NativeReceivingHandoff<E>{
 /// 👁️ Borrows the complete unflattened outcome only under its accepted original take Post.
 pub fn outcome<'a>(&'a self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>)->Option<&'a semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectOutcome<E>>{(!self.retiring&&self.post.accepts_post(proof)).then(||self.outcome.as_ref()).flatten()}
 /// 🧾️ Checks whether this is the owner minted by the accepted take Post.
 pub fn matches_take(&self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>)->bool{self.post.accepts_post(proof)}
 /// 🧾️ Checks whether the original owned reset Post was accepted.
 pub fn matches_reset(&self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>)->bool{self.reset_post.is_some_and(|post|post.accepts_post(proof))}
 /// 🧾️ Issues borrowed evidence only for this owner's accepted original take.
 pub fn evidence<'a>(&'a self,proof:&'a semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'a>)->Option<NativeReceivingHandoffEvidence<'a,E>>{self.outcome(proof).map(|outcome|NativeReceivingHandoffEvidence{outcome,semantic:self.semantic,proof})}
 /// 📐️ Quotes the output move and its exact successor Post link.
 pub fn transfer_demand()->Result<RetirementDemand,ValueError>{native_output_demand::<semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectOutcome<E>>(std::mem::size_of::<Option<NativeReceivingResetAck>>())}
 /// 📤️ Moves the original typed result only under its accepted Post and same Work.
 pub fn transfer<'a>(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,preceding:semio_framework_value_native_decoding::native_decoding::NativeReceivingConstructionBinding,output:&mut Option<semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectOutcome<E>>,ack:&mut Option<NativeReceivingResetAck>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if !self.post.accepts_post(proof)||preceding.action()!=proof.action_identity()||preceding.work()!=proof.work_binding()||preceding.work_action()!=proof.work_action()||!preceding.work().matches_effect(effect)||self.retiring||self.outcome.is_none()||output.is_some()||ack.is_some(){return Ok(reply.complete(Err(ValueError::invariant("receiving handoff requires its accepted original Post and empty owners").into())))}
  let demand=Self::transfer_demand()?;if !retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  let post=semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity::from_effect(effect)?;if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"receiving handoff exceeded original Work"))}
  *ack=Some(NativeReceivingResetAck{preceding,post});*output=self.outcome.take();Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
 }
 /// 📐️ Quotes the paid transition into retirement.
 pub fn begin_retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()}}
 /// 🛑️ Selects retirement only against the accepted take and captured Work.
 pub fn begin_retirement<'a>(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if !self.post.accepts_post(proof)||!self.decoder.is_some_and(|decoder|decoder.accepts(proof,effect))||self.retiring||self.outcome.is_none()||!self.retirement.is_empty(){return Ok(reply.complete(Err(ValueError::invariant("receiving handoff retirement requires its bound original take").into())))}
  let demand=Self::begin_retirement_demand();if !retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"receiving handoff retirement selection exceeded Work"))}self.retiring=true;Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
 }
 /// 📐️ Quotes the next controlled original-outcome retirement step.
 pub fn retirement_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.retiring{return Err(ValueError::invariant("receiving handoff retirement is not selected"))}self.retirement.next_owner_demands::<semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectOutcome<E>>(self.outcome.is_some(),&None,body)}
 /// ⛽️ Quotes the actual retirement Work frontier.
 pub fn retirement_work(&self,body:usize)->Result<u64,ValueError>{if !self.retiring{return Err(ValueError::invariant("receiving handoff retirement is not selected"))}self.retirement.next_owner_work::<semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectOutcome<E>>(self.outcome.is_some(),&None,body)}
 /// 👶️ Whether the selected original close requires its Birth loan.
 pub fn retirement_requires_original_birth(&self)->bool{self.retiring&&self.retirement.requires_original_birth()}
 /// 👶️ Advances only the selected Birth under the captured decoder and Work.
 pub fn retirement_original_birth(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->OriginalRetirementPoll{
  let valid=self.decoder.is_some_and(|binding|binding.ledger==original.ledger_identity()&&binding.recipient==original.retirement_recipient_identity()&&binding.work==proof.work_binding()&&original.original_work().binding_identity().is_ok_and(|work|work==binding.work));
  if !self.retiring||!self.post.accepts_post(proof)||!valid||!self.retirement.requires_original_birth(){return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("receiving handoff Birth changed its original decoder").into()),work:0})}self.retirement.step_original_birth(original,grant)
 }
 /// ♻️ Retires one bounded outcome frontier under the captured decoder and original Work.
 pub fn retirement_step(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  let valid=match self.decoder{Some(binding) if binding.accepts(proof,effect)=>match binding.same_retirement(control){Ok(valid)=>valid,Err(error)=>return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})},_=>false};if !self.retiring||!self.post.accepts_post(proof)||!valid{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("receiving handoff retirement changed its original decoder").into()),work:0})}
  if !self.retirement.is_empty(){return self.retirement.step_controlled(effect.grant().maximum_copy_bytes,effect,control)}if self.outcome.is_some(){let turn=self.retirement.begin_granted(&mut self.outcome,effect);return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into),work:turn.work})}RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0})
 }
 /// 📐️ Quotes the linked terminal retirement Post.
 pub fn finish_retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Option<NativeReceivingResetAck>>(),depth:1,..Default::default()}}
 /// 🧾️ Records a terminal acknowledgement under the same settled Work and take Post.
 pub fn finish_retirement<'a>(&self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,take:semio_framework_value_native_decoding::native_decoding::NativeReceivingConstructionBinding,ack:&mut Option<NativeReceivingResetAck>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if !self.retiring||!self.terminal_is_empty()||!self.post.accepts_post(proof)||!self.decoder.is_some_and(|binding|binding.accepts(proof,effect))||take.action()!=proof.action_identity()||take.work()!=proof.work_binding()||take.work_action()!=proof.work_action()||ack.is_some(){return Ok(reply.complete(Err(ValueError::invariant("receiving handoff retirement is not settled").into())))}let demand=Self::finish_retirement_demand();if !retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}let post=semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity::from_effect(effect)?;if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"receiving handoff retirement acknowledgement exceeded Work"))}*ack=Some(NativeReceivingResetAck{preceding:take,post});Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
 }
 /// 🧹️ Releases a fully retired handoff after its terminal Post was accepted.
 pub fn clear_retired<'a>(owner:&mut Option<Self>,take:semio_framework_value_native_decoding::native_decoding::NativeReceivingConstructionBinding,take_proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,reset_proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if !owner.as_ref().is_some_and(|owner|owner.reset_post.is_some_and(|post|post.accepts_post(reset_proof))&&owner.retiring&&owner.terminal_is_empty()&&owner.post.accepts_post(take_proof)&&owner.decoder.is_some_and(|binding|binding.accepts(take_proof,effect)))||take.action()!=take_proof.action_identity()||take.work()!=take_proof.work_binding()||take.work_action()!=take_proof.work_action(){return Ok(reply.complete(Err(ValueError::invariant("receiving handoff retirement is not accepted").into())))}let demand=Self::clear_demand();if !retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"retired receiving handoff clear exceeded Work"))}*owner=None;Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
 }
 /// 📐️ Quotes release of the emptied proof-bound owner.
 pub fn clear_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Option<Self>>(),depth:1,..Default::default()}}
 /// 🧹️ Clears only after the actual successor Post has been accepted.
 pub fn clear<'a>(owner:&mut Option<Self>,take:semio_framework_value_native_decoding::native_decoding::NativeReceivingConstructionBinding,take_proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,reset_proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if !owner.as_ref().is_some_and(|owner|owner.reset_post.is_some_and(|post|post.accepts_post(reset_proof))&&owner.terminal_is_empty()&&owner.post.accepts_post(take_proof))||take.action()!=take_proof.action_identity()||take.work()!=take_proof.work_binding()||take.work_action()!=take_proof.work_action()||!take.work().matches_effect(effect){return Ok(reply.complete(Err(ValueError::invariant("receiving handoff clear requires its accepted successor").into())))}
  let demand=Self::clear_demand();if !retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"receiving handoff clear exceeded original Work"))}*owner=None;Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
 }
 /// 🪹️ Confirms that this owner no longer contains a semantic result.
 pub fn terminal_is_empty(&self)->bool{self.outcome.is_none()&&self.retirement.is_empty()}
}
impl<E:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectError> Drop for NativeReceivingHandoff<E>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"native receiving handoff retains an original outcome");unsafe{std::mem::ManuallyDrop::drop(&mut self.outcome)}}}
/// 📬️ Keeps an admitted original action and its typed outcome in caller-owned custody.
pub struct NativeReceivingRecoverySlot<E:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectError>{identity:Option<(OriginalWorkBindingIdentity,OriginalWorkActionIdentity)>,admission_post:Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity>,post:Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity>,take_post:Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity>,owned_take:bool,outcome:std::mem::ManuallyDrop<Option<semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectOutcome<E>>>}
impl<E:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectError> Default for NativeReceivingRecoverySlot<E>{fn default()->Self{Self{identity:None,admission_post:None,post:None,take_post:None,owned_take:false,outcome:std::mem::ManuallyDrop::new(None)}}}
impl<E:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectError> Drop for NativeReceivingRecoverySlot<E>{fn drop(&mut self){assert!(std::thread::panicking()||self.identity.is_none()&&self.admission_post.is_none()&&self.post.is_none()&&self.take_post.is_none()&&!self.owned_take&&self.outcome.is_none(),"native receiving recovery retains an original owner")}}
impl<E:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectError> NativeReceivingRecoverySlot<E>{
 /// 🪹️ Reports whether the original recovery owner is empty.
 pub fn terminal_is_empty(&self)->bool{self.identity.is_none()&&self.admission_post.is_none()&&self.post.is_none()&&self.take_post.is_none()&&!self.owned_take&&self.outcome.is_none()}
 /// 🔎️ Reports retained metadata only; this grants no access to its Post.
 pub fn state(&self,child:&NativeReceivingChild<E>)->NativeReceivingRecoveryState{
  use NativeReceivingRecoveryState::*;
  if self.owned_take&&self.take_post.is_none(){return Invalid}
  match (self.identity,self.admission_post,self.post,self.take_post,self.outcome.is_some(),child.recovery){
   (None,None,None,None,false,None)=>if child.effect.transfer_ready(){Ready}else{Idle},
   (Some(identity),Some(_),None,None,false,Some(child_identity)) if identity==child_identity=>Admitted,
   (Some(identity),Some(_),Some(_),None,true,Some(child_identity)) if identity==child_identity=>Transferred,
   (Some(identity),Some(_),Some(_),Some(_),false,Some(child_identity)) if identity==child_identity=>Taken,
   _=>Invalid,
  }
 }
 /// 📐️ Quotes both copies of the original action identity.
 pub fn admission_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<(OriginalWorkBindingIdentity,OriginalWorkActionIdentity)>>() + std::mem::size_of::<Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity>>(),depth:1,..Default::default()}}
 /// 🪪️ Admits only the exact ready child and same Work before outcome transfer.
 pub fn admit<'a>(&mut self,child:&mut NativeReceivingChild<E>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if self.identity.is_some()||self.outcome.is_some()||child.recovery.is_some(){return Ok(reply.complete(Err(ValueError::invariant("receiving recovery admission is occupied").into())))}
  let Some(identity)=child.effect.transfer_identity(effect)else{return Ok(reply.complete(Err(ValueError::invariant("receiving recovery requires the original ready action").into())))};
  if child.fresh_binding.is_some_and(|binding|binding!=identity.0){return Ok(reply.complete(Err(ValueError::invariant("receiving recovery changed the admitted Work").into())))}
  let post=semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity::from_effect(effect)?;let demand=Self::admission_demand();if !retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"receiving recovery admission exceeded original Work"))}child.recovery=Some(identity);self.identity=Some(identity);self.admission_post=Some(post);Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
 }
 /// 📥️ Moves the exact ready outcome into this persistent slot under its original Work.
 pub fn transfer_demand(&self,child:&NativeReceivingChild<E>)->Result<RetirementDemand,ValueError>{if self.identity.is_none()||self.identity!=child.recovery||self.post.is_some()||self.outcome.is_some(){return Err(ValueError::invariant("receiving recovery transfer is not ready"))}child.effect.tracked_transfer_demand()}
 /// 🪪️ Moves the complete outcome and its exact original transfer Post together.
 pub fn transfer<'a>(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,child:&mut NativeReceivingChild<E>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if self.identity.is_none()||self.identity!=child.recovery||child.effect.transfer_identity(effect)!=self.identity||!self.admission_post.is_some_and(|post|post.accepts_post(proof)){return Ok(reply.complete(Err(ValueError::invariant("receiving recovery requires its accepted admission Post").into())))}
  child.effect.transfer_tracked_into(&mut self.outcome,&mut self.post,effect,reply)
 }
 /// 📤️ Moves the complete typed outcome to an empty caller-owned slot under its original Work.
 pub fn take<'a>(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,output:&mut Option<semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectOutcome<E>>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if !self.identity.is_some_and(|(binding,_)|binding.matches_effect(effect)){return Ok(reply.complete(Err(ValueError::invariant("receiving recovery Work changed").into())))}
  if !self.post.is_some_and(|post|post.accepts_post(proof)){return Ok(reply.complete(Err(ValueError::invariant("receiving recovery requires its accepted transfer Post").into())))}
  if self.outcome.is_none()||self.take_post.is_some()||self.owned_take||output.is_some(){return Ok(reply.complete(Err(ValueError::invariant("receiving recovery output slots changed").into())))}
  let post=semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity::from_effect(effect)?;let demand=Self::take_demand()?;if !retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"receiving recovery output exceeded original Work"))}self.take_post=Some(post);*output=self.outcome.take();Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
 }
 /// 📐️ Quotes a proof-bound owner containing the complete typed outcome.
 pub fn take_owned_demand()->Result<RetirementDemand,ValueError>{let copy_bytes=std::mem::size_of::<Option<semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectOutcome<E>>>().checked_add(std::mem::size_of::<Option<NativeReceivingHandoff<E>>>()).and_then(|n|n.checked_add(std::mem::size_of::<Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity>>())).and_then(|n|n.checked_add(std::mem::size_of::<bool>())).ok_or_else(||ValueError::invariant("receiving owned handoff demand overflow"))?;Ok(RetirementDemand{copy_bytes,depth:1,..Default::default()})}
 /// 📦️ Moves the exact outcome into an opaque owner tied to this take Post.
 fn take_owned_inner<'a>(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,output:&mut Option<NativeReceivingHandoff<E>>,decoder:Option<NativeReceivingDecoderBinding>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if !self.identity.is_some_and(|(binding,_)|binding.matches_effect(effect))||!self.post.is_some_and(|post|post.accepts_post(proof))||decoder.is_some_and(|binding|!binding.accepts(proof,effect))||self.outcome.is_none()||self.take_post.is_some()||self.owned_take||output.is_some(){return Ok(reply.complete(Err(ValueError::invariant("receiving owned handoff requires its accepted transfer and empty owner").into())))}
  let demand=Self::take_owned_demand()?;if !retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  let post=semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity::from_effect(effect)?;if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"receiving owned handoff exceeded original Work"))}
  self.take_post=Some(post);self.owned_take=true;*output=Some(NativeReceivingHandoff{post,semantic:self.identity.expect("validated original receiving identity"),reset_post:None,decoder,retirement:Default::default(),retiring:false,outcome:std::mem::ManuallyDrop::new(self.outcome.take())});Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
 }
 /// 📤️ Takes a transfer-only handoff without retirement authority.
 pub fn take_owned<'a>(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,output:&mut Option<NativeReceivingHandoff<E>>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.take_owned_inner(proof,output,None,effect,reply)}
 /// 📦️ Takes a handoff bound to the exact decoder and its retirement recipient.
 pub fn take_owned_bound<'a>(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,output:&mut Option<NativeReceivingHandoff<E>>,decoder:NativeReceivingDecoderBinding,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.take_owned_inner(proof,output,Some(decoder),effect,reply)}
 /// 📐️ Quotes the private outcome destination and its original handback Post.
 pub fn take_demand()->Result<RetirementDemand,ValueError>{native_output_demand::<semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectOutcome<E>>(std::mem::size_of::<Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity>>())}
 /// ✅️ Checks the exact accepted Post that admitted the retained child.
 pub fn admission_accepted(&self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>)->bool{self.admission_post.is_some_and(|post|post.accepts_post(proof))}
 /// ✅️ Checks the exact accepted Post that moved the retained child outcome.
 pub fn transfer_accepted(&self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>)->bool{self.post.is_some_and(|post|post.accepts_post(proof))}
 /// ✅️ Checks the accepted Post for the actual typed handback action.
 pub fn handback_accepted(&self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>)->bool{self.take_post.is_some_and(|post|post.accepts_post(proof))}
 /// 🪪️ Checks both the accepted handback and its original Work owner.
 pub fn handback_matches(&self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,effect:&RetainedAllocationEffect<'_>)->bool{self.handback_accepted(proof)&&self.identity.is_some_and(|(binding,_)|binding.matches_effect(effect))}
 /// 🪢️ Checks the original Work loan before a controlled retirement Birth.
 pub fn handback_matches_work(&self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,binding:OriginalWorkBindingIdentity)->bool{self.handback_accepted(proof)&&self.identity.is_some_and(|(original,_)|original==binding)}
 /// 📐️ Quotes clearing the exact child's frozen request and both admission identities.
 pub fn reset_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*(std::mem::size_of::<Option<RetirementDemand>>()+std::mem::size_of::<Option<RetainedCloneGrant>>()+2*std::mem::size_of::<Option<u64>>()+std::mem::size_of::<Option<(usize,u64)>>()+2*std::mem::size_of::<Option<(OriginalWorkBindingIdentity,OriginalWorkActionIdentity)>>()+std::mem::size_of::<Option<OriginalWorkBindingIdentity>>()+4*std::mem::size_of::<Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity>>()+std::mem::size_of::<u8>())+std::mem::size_of::<bool>(),depth:1,..Default::default()}}
 /// 🧹️ Clears frozen metadata only after the outcome has left both child and slot.
 pub fn reset<'a>(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,child:&mut NativeReceivingChild<E>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if self.owned_take||self.identity.is_none()||self.identity!=child.recovery||self.outcome.is_some()||!self.handback_accepted(proof)||!child.effect.has_no_retained_custody()||!self.identity.is_some_and(|(binding,_)|binding.matches_effect(effect)){return Ok(reply.complete(Err(ValueError::invariant("receiving recovery reset requires the original completed handback").into())))}
  let demand=Self::reset_demand();if !retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"receiving recovery reset exceeded original Work"))}child.demand=None;child.grant=None;child.work=None;child.ceiling=None;child.request=None;child.tag=0;child.recovery=None;child.fresh_binding=None;child.fresh_post=None;self.identity=None;self.admission_post=None;self.post=None;self.take_post=None;Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
 }
 /// 🪢️ Resets and records the exact linked acknowledgement in the same original reply.
 fn reset_linked_inner<'a>(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,preceding:semio_framework_value_native_decoding::native_decoding::NativeReceivingConstructionBinding,child:&mut NativeReceivingChild<E>,ack:&mut Option<NativeReceivingResetAck>,owned:bool,reset_post:Option<&mut Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity>>,arm:Option<(&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,semio_framework_value_native_decoding::native_decoding::NativeReceivingConstructionBinding,&mut Option<NativeReceivingResetAck>)>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  let arm_valid=match (child.fresh_post,arm.as_ref()){(None,None)=>true,(Some(post),Some((proof,binding,ack)))=>post.accepts_post(proof)&&binding.action()==proof.action_identity()&&binding.work()==proof.work_binding()&&binding.work_action()==proof.work_action()&&ack.is_none(),_=>false};
  if !arm_valid||self.owned_take!=owned||reset_post.as_ref().is_some_and(|post|post.is_some())||owned!=reset_post.is_some()||ack.is_some()||self.identity.is_none()||self.identity!=child.recovery||self.outcome.is_some()||!self.handback_accepted(proof)||!child.effect.has_no_retained_custody()||!self.identity.is_some_and(|(binding,_)|binding.matches_effect(effect))||preceding.action()!=proof.action_identity()||preceding.work()!=proof.work_binding()||preceding.work_action()!=proof.work_action(){return Ok(reply.complete(Err(ValueError::invariant("receiving linked reset requires the original completed handback").into())))}
  let mut demand=Self::reset_demand();demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<NativeReceivingResetAck>>()).and_then(|n|n.checked_add(if owned{std::mem::size_of::<Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity>>()}else{0})).and_then(|n|n.checked_add(if arm.is_some(){std::mem::size_of::<Option<NativeReceivingResetAck>>()}else{0})).ok_or_else(||ValueError::invariant("receiving linked reset demand overflow"))?;
  if !retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  let post=semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity::from_effect(effect)?;
  if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"receiving linked reset exceeded original Work"))}
  *ack=Some(NativeReceivingResetAck{preceding,post});if let Some((_,arm_binding,arm_ack))=arm{*arm_ack=Some(NativeReceivingResetAck{preceding:arm_binding,post})}if let Some(reset_post)=reset_post{*reset_post=Some(post)}self.owned_take=false;child.demand=None;child.grant=None;child.work=None;child.ceiling=None;child.request=None;child.tag=0;child.recovery=None;child.fresh_binding=None;child.fresh_post=None;self.identity=None;self.admission_post=None;self.post=None;self.take_post=None;Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
 }

 /// 🧹️ Resets only the original private handback under its accepted take Post.
 pub fn reset_linked<'a>(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,preceding:semio_framework_value_native_decoding::native_decoding::NativeReceivingConstructionBinding,child:&mut NativeReceivingChild<E>,ack:&mut Option<NativeReceivingResetAck>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.reset_linked_inner(proof,preceding,child,ack,false,None,None,effect,reply)}
 /// 🪢️ Resets an owned handback only after its exact empty owner and consumer Post.
 pub fn reset_linked_owned<'a>(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,preceding:semio_framework_value_native_decoding::native_decoding::NativeReceivingConstructionBinding,child:&mut NativeReceivingChild<E>,owner:&mut NativeReceivingHandoff<E>,consumer_ack:&NativeReceivingResetAck,consumer_proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,ack:&mut Option<NativeReceivingResetAck>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if !self.owned_take||!owner.matches_take(proof)||!owner.terminal_is_empty()||owner.reset_post.is_some()||!consumer_ack.accepts(preceding,consumer_proof){return Ok(reply.complete(Err(ValueError::invariant("receiving owned reset requires its accepted consumer Post").into())))}self.reset_linked_inner(proof,preceding,child,ack,true,Some(&mut owner.reset_post),None,effect,reply)
 }

 /// 🪢️ Resets an armed owned handback and links both take and arm to the actual reset Post.
 pub fn reset_linked_owned_armed<'a>(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,preceding:semio_framework_value_native_decoding::native_decoding::NativeReceivingConstructionBinding,child:&mut NativeReceivingChild<E>,owner:&mut NativeReceivingHandoff<E>,consumer_ack:&NativeReceivingResetAck,consumer_proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,arm_proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,arm:semio_framework_value_native_decoding::native_decoding::NativeReceivingConstructionBinding,arm_ack:&mut Option<NativeReceivingResetAck>,ack:&mut Option<NativeReceivingResetAck>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if !self.owned_take||!owner.matches_take(proof)||!owner.terminal_is_empty()||owner.reset_post.is_some()||!consumer_ack.accepts(preceding,consumer_proof){return Ok(reply.complete(Err(ValueError::invariant("receiving armed reset requires its accepted consumer Post").into())))}self.reset_linked_inner(proof,preceding,child,ack,true,Some(&mut owner.reset_post),Some((arm_proof,arm,arm_ack)),effect,reply)
 }

}
/// 🪢️ Where a receiving slot keeps its one resident original action: inline, or in the frame its owning record keeps once for every slot it ever uses.
pub trait SlotFrame:Default+std::ops::DerefMut<Target=NativeReceivingChild<OriginalReceivingPrimary>>{
 /// ⏳️ Reports an unsettled resident action; an unanchored shared frame holds none.
 fn frame_pending(&self)->bool;
 /// 🫙️ Reports that the resident action holds no custody.
 fn frame_idle(&self)->bool{!self.frame_pending()}
 /// 🔗️ Whether the slot lives under a record slot whose own alias already keeps the original source resident, so it checks the captured source coordinates instead of binding another alias.
 const BORROWED:bool=false;
}
/// 🏠️ The action is owned by its slot.
#[derive(Default)]
pub struct OwnedFrame(NativeReceivingChild<OriginalReceivingPrimary>);
impl std::ops::Deref for OwnedFrame{type Target=NativeReceivingChild<OriginalReceivingPrimary>;fn deref(&self)->&Self::Target{&self.0}}
impl std::ops::DerefMut for OwnedFrame{fn deref_mut(&mut self)->&mut Self::Target{&mut self.0}}
impl SlotFrame for OwnedFrame{fn frame_pending(&self)->bool{self.0.pending()}}
/// 🔗️ The action lives in the owning record's single frame at a fixed byte distance from this holder, so moving the whole record never invalidates it.
pub struct SharedFrame{distance:isize,anchored:bool}
impl Default for SharedFrame{fn default()->Self{Self{distance:0,anchored:false}}}
impl SharedFrame{
 /// ⚓️ Anchors this holder to the record frame it shares; both must stay inside one record receiver.
 pub fn anchor(&mut self,frame:*mut NativeReceivingChild<OriginalReceivingPrimary>){self.distance=(frame as isize)-(std::ptr::from_mut(self) as isize);self.anchored=true}
 fn target(&self)->*mut NativeReceivingChild<OriginalReceivingPrimary>{assert!(self.anchored,"a shared receiving frame is anchored before use");((std::ptr::from_ref(self) as isize)+self.distance) as *mut NativeReceivingChild<OriginalReceivingPrimary>}
}
impl std::ops::Deref for SharedFrame{type Target=NativeReceivingChild<OriginalReceivingPrimary>;fn deref(&self)->&Self::Target{unsafe{&*self.target()}}}
impl std::ops::DerefMut for SharedFrame{fn deref_mut(&mut self)->&mut Self::Target{unsafe{&mut *self.target()}}}
impl SlotFrame for SharedFrame{const BORROWED:bool=true;fn frame_pending(&self)->bool{self.anchored&&std::ops::Deref::deref(self).pending()}}
impl NativeReceivingChild<ValueError>{
 /// 📏️ Reads the frozen request of this child's pending recovery.
 pub fn pending_recovery_demand(&self)->Option<RetirementDemand>{self.effect.pending_request().map(|(demand,_)|demand)}
 /// 🛟️ Lends only the pending recovery capability without exposing the child frame.
 pub fn pending_recovery(&mut self)->Option<semio_framework_value_native_decoding::native_decoding::construction::NativeRecoveryLoan<'_>>{self.effect.pending_recovery().map(semio_framework_value_native_decoding::native_decoding::construction::NativeRecoveryLoan::value)}
 /// 🔎️ Reports retained recovery custody without lending the frame.
 pub fn has_pending_recovery(&self)->bool{self.effect.has_pending_recovery()}
 /// 🧾️ Settles only this child's existing recovery under its original Work and Source.
 pub fn finish_recovery(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary>{
  if self.effect.original_action_identity().is_some()&&!control.same_receiving_work(&self.effect){return RetainedWorkOutcome{result:Err(ValueError::invariant("receiving recovery changed the original Work owner").into()),work:0}}
  control.finish_recovery(semio_framework_value_native_decoding::native_decoding::construction::NativeRecoveryLoan::value(&mut self.effect))
 }
}
impl<E:semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectError> NativeReceivingChild<E>{
 /// 🪹️ Reports whether the child has no retained effect custody.
 pub fn has_no_retained_custody(&self)->bool{self.effect.has_no_retained_custody()}
 /// 📬️ Reports whether the original result is ready for its paid transfer.
 pub fn transfer_ready(&self)->bool{self.effect.transfer_ready()}
 /// 📐️ Quotes the original result transfer.
 pub fn transfer_demand(&self)->Result<RetirementDemand,ValueError>{self.effect.transfer_demand()}
 /// ⛽️ Quotes the original result transfer Work.
 pub fn transfer_work_demand(&self)->u64{self.effect.transfer_work_demand()}
 /// 🪪️ Observes the child action under its original decoder and Work.
 pub fn started_semantic_witness(&self,control:&mut NativeDecodeControl<'_>)->Result<Option<semio_framework_value_native_decoding::native_decoding::NativeReceivingPendingWitness>,ValueError>{self.effect.started_semantic_witness(control)}
 /// 📤️ Transfers the original result only under its funded matching effect.
 /// 🧭️ Receives an unarmed original action while retaining its complete outcome.
 pub fn receive_unarmed<'turn,'source,P>(&mut self,control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,work:u64,authority:&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,context:&mut P::Context<'turn,'source>)->Result<semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectState,ValueError> where P:semio_framework_value_native_decoding::native_decoding::OriginalEffectProducer<Output=RetainedCloneStep,Failure=E>,'source:'turn{if self.fresh_binding.is_some()||self.fresh_post.is_some()||self.recovery.is_some()||self.request.is_some()||self.demand.is_some()||self.grant.is_some()||self.work.is_some()||self.ceiling.is_some()||self.tag!=0{return Err(ValueError::invariant("unarmed receiving requires an unarmed child"))}control.receive_original_effect_retained(demand,work,&mut self.effect,authority,context)}
 /// 🪢️ Binds the empty effect of an armed request to its original Work.
 pub fn bind_fresh_original(&mut self,control:&mut NativeDecodeControl<'_>)->Result<(),ValueError>{if !self.fresh_binding.is_some_and(|binding|control.original_work_borrow().binding_identity().is_ok_and(|current|current==binding))||!self.effect.has_no_retained_custody(){return Err(ValueError::invariant("fresh binding requires its original empty request"))}self.effect.bind_original(control)}
 /// 🔎️ Observes whether the child effect has no residual binding.
 pub fn effect_is_pristine(&self)->bool{self.effect.is_pristine()}
 pub fn transfer_result<'reply,F:From<ValueError>>(&mut self,output:&mut Option<semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectOutcome<E>>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,F>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,F>,ValueError>{self.effect.transfer_into(output,effect,reply)}
 /// 🪪️ Reports a paid, issuer-bound fresh request.
 pub fn fresh_request_armed(&self)->bool{self.fresh_binding.is_some()}
 pub fn pending(&self)->bool{self.fresh_binding.is_some()||self.recovery.is_some()||self.request.is_some()||self.demand.is_some()||self.effect.phase()!=semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectPhase::Empty}
 pub fn terminal_is_empty(&self)->bool{!self.pending()}
 /// 📐️ Quotes the frozen request fields and original Work binding.
 pub fn fresh_request_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*(std::mem::size_of::<Option<RetirementDemand>>()+std::mem::size_of::<Option<RetainedCloneGrant>>()+2*std::mem::size_of::<Option<u64>>()+std::mem::size_of::<Option<(usize,u64)>>()+std::mem::size_of::<Option<OriginalWorkBindingIdentity>>()+std::mem::size_of::<Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity>>()+std::mem::size_of::<u8>())+semio_framework_value_native_decoding::native_decoding::NativeReceivingEffect::<E>::empty_binding_release_demand().copy_bytes,depth:1,..Default::default()}}
 /// 🪪️ Freezes a fresh request and its original Work in one funded action.
 pub fn arm_fresh_request<'a>(&mut self,demand:RetirementDemand,grant:RetainedCloneGrant,work:u64,body:usize,maximum:u64,tag:u8,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if self.pending()||self.tag!=0||!self.effect.is_pristine(){return Ok(reply.complete(Err(ValueError::invariant("fresh receiving request is occupied").into())))}
  if work>maximum||!retained_clone::retained_clone_grant_admits(grant,demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  let binding=OriginalWorkBindingIdentity::from_effect(effect);if binding.source_turn().is_none(){return Ok(reply.complete(Err(ValueError::invariant("fresh receiving request needs original Source").into())))}let post=semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity::from_effect(effect)?;
  let quote=Self::fresh_request_demand();if !retained_clone::retained_clone_grant_admits(effect.grant(),quote)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"fresh receiving request exceeded original Work"))}self.demand=Some(demand);self.grant=Some(grant);self.work=Some(work);self.ceiling=Some(maximum);self.request=Some((body,maximum));self.tag=tag;self.fresh_binding=Some(binding);self.fresh_post=Some(post);Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:quote.copy_bytes,..Default::default()}))))
 }
 /// 🧹️ Clears an admitted request only while its frame has no original action or outcome.
 pub fn cancel_fresh_request<'a>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if !self.fresh_binding.is_some_and(|binding|binding.matches_effect(effect))||self.recovery.is_some()||!self.effect.has_no_retained_custody()||self.request.is_none()||self.demand.is_none(){return Ok(reply.complete(Err(ValueError::invariant("fresh receiving cancellation requires its original empty request").into())))}
  let quote=Self::fresh_request_demand();if !retained_clone::retained_clone_grant_admits(effect.grant(),quote)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  if !self.effect.release_empty_binding(effect)?{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}self.demand=None;self.grant=None;self.work=None;self.ceiling=None;self.request=None;self.tag=0;self.fresh_binding=None;self.fresh_post=None;Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:quote.copy_bytes,..Default::default()}))))
 }
 /// 📐️ Quotes fresh-request cancellation and its linked successor Post.
 pub fn cancel_fresh_request_linked_demand()->Result<RetirementDemand,ValueError>{let mut demand=Self::fresh_request_demand();demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<NativeReceivingResetAck>>()).ok_or_else(||ValueError::invariant("fresh receiving cancellation demand overflow"))?;Ok(demand)}
 /// 🛑️ Cancels only the original unstarted request under its accepted arm Post.
 pub fn cancel_fresh_request_linked<'a>(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,arm:semio_framework_value_native_decoding::native_decoding::NativeReceivingConstructionBinding,ack:&mut Option<NativeReceivingResetAck>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'a,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'a,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
  if !self.fresh_binding.is_some_and(|binding|binding.matches_effect(effect))||!self.fresh_post.is_some_and(|post|post.accepts_post(proof))||arm.action()!=proof.action_identity()||arm.work()!=proof.work_binding()||arm.work_action()!=proof.work_action()||self.recovery.is_some()||!self.effect.has_no_retained_custody()||self.request.is_none()||self.demand.is_none()||ack.is_some(){return Ok(reply.complete(Err(ValueError::invariant("fresh receiving cancellation requires its accepted original arm").into())))}
  let demand=Self::cancel_fresh_request_linked_demand()?;if !retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}let post=semio_framework_value_native_decoding::native_decoding::OriginalEffectPostIdentity::from_effect(effect)?;
  if !self.effect.release_empty_binding(effect)?{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}*ack=Some(NativeReceivingResetAck{preceding:arm,post});self.demand=None;self.grant=None;self.work=None;self.ceiling=None;self.request=None;self.tag=0;self.fresh_binding=None;self.fresh_post=None;Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
 }
 /// 🚦️ Settles one exact original child effect and retains every independently owned refusal.
 /// 🪢️ Drives only the resident producer authority and retains its original action across Pending.
 pub fn poll<P>(&mut self,control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,grant:retained_clone::RetainedCloneGrant,work:u64,maximum_work_units:u64,authority:&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,invoke:impl FnOnce(&mut NativeDecodeControl<'_>,&mut crate::RetainedAllocationEffect<'_>,&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,&mut Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectAction<RetainedCloneStep,E>>)->Result<bool,ValueError>)->crate::RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure> where E:NativeReceivingChildError,P:semio_framework_value_native_decoding::native_decoding::OriginalEffectProducer<Output=RetainedCloneStep,Failure=E>{
  use semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectPoll;
  if self.recovery.is_some()||self.fresh_binding.is_some(){return crate::RetainedWorkPoll::Pending{work:0}}
  if self.ceiling.is_some_and(|old|maximum_work_units!=old)||self.ceiling.unwrap_or(maximum_work_units)<work||self.grant.is_some_and(|old|old!=grant){return if self.pending(){crate::RetainedWorkPoll::Pending{work:0}}else{crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}}let _=*self.ceiling.get_or_insert(maximum_work_units);let grant=*self.grant.get_or_insert(grant);let selected=*self.demand.get_or_insert(demand);let units=*self.work.get_or_insert(work);match control.receive_original_effect(selected,units,&mut self.effect,authority,|control,effect,authority,action|{let selected=grant.restricted_by(effect.grant());let units=units.min(effect.maximum_work_units());let mut child=effect.reborrow(selected,units)?;invoke(control,&mut child,authority,action)}){   Ok(NativeReceivingEffectPoll::Pending{work})=>crate::RetainedWorkPoll::Pending{work},
   Ok(NativeReceivingEffectPoll::Complete(turn))=>{self.demand=None;self.grant=None;self.work=None;self.ceiling=None;self.tag=0;match turn.result{Ok(step)=>crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(step),work:turn.work}),Err(failure)=>crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(E::into_native_failure(failure)),work:turn.work})}},
   Err(error)=>{if self.effect.has_no_retained_custody(){self.demand=None;self.grant=None;self.work=None;self.ceiling=None;self.request=None;self.tag=0}crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}
  }
 }
 /// 🪪️ Freezes and authenticates the actual resident local request before the original Source quote.
 pub fn poll_local<P>(&mut self,control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,grant:retained_clone::RetainedCloneGrant,work:u64,body:usize,maximum_work_units:u64,authority:&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,invoke:impl FnOnce(&mut NativeDecodeControl<'_>,&mut crate::RetainedAllocationEffect<'_>,&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,&mut Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectAction<RetainedCloneStep,E>>)->Result<bool,ValueError>)->crate::RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure> where E:NativeReceivingChildError,P:semio_framework_value_native_decoding::native_decoding::OriginalEffectProducer<Output=RetainedCloneStep,Failure=E>{let request=(body,maximum_work_units);if self.request.is_some_and(|original|original!=request){return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("original local receiver request changed").into()),work:0})}self.request=Some(request);let turn=self.poll(control,demand,grant,work,maximum_work_units,authority,invoke);if matches!(turn,crate::RetainedWorkPoll::Complete(_))&&self.demand.is_none(){self.request=None}turn}


 /// 🧳️ Keeps each local outcome in its original frame until a separately paid handback.
 pub fn poll_local_retained<P>(&mut self,control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,grant:RetainedCloneGrant,work:u64,body:usize,maximum:u64,authority:&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,invoke:impl FnOnce(&mut NativeDecodeControl<'_>,&mut RetainedAllocationEffect<'_>,&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,&mut Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectAction<RetainedCloneStep,E>>)->Result<bool,ValueError>)->crate::RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure> where E:NativeReceivingChildError,P:semio_framework_value_native_decoding::native_decoding::OriginalEffectProducer<Output=RetainedCloneStep,Failure=E>{
  self.poll_local_retained_inner(None,control,demand,grant,work,body,maximum,authority,&mut false,invoke)
 }
 /// 🧾️ Drives an armed request only while its exact accepted admission Post is borrowed.
 pub fn poll_local_retained_proven<P>(&mut self,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,grant:RetainedCloneGrant,work:u64,body:usize,maximum:u64,authority:&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,invoke:impl FnOnce(&mut NativeDecodeControl<'_>,&mut RetainedAllocationEffect<'_>,&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,&mut Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectAction<RetainedCloneStep,E>>)->Result<bool,ValueError>)->crate::RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure> where E:NativeReceivingChildError,P:semio_framework_value_native_decoding::native_decoding::OriginalEffectProducer<Output=RetainedCloneStep,Failure=E>{
  self.poll_local_retained_inner(Some(proof),control,demand,grant,work,body,maximum,authority,&mut false,invoke)
 }
 /// 🪪️ Consumes one Source permit in the actual retained child poll.
 pub fn poll_local_retained_observed<P>(&mut self,permit:NativeReceivingInvocation,proof:&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>,control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,grant:RetainedCloneGrant,work:u64,body:usize,maximum:u64,authority:&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,invoke:impl FnOnce(&mut NativeDecodeControl<'_>,&mut RetainedAllocationEffect<'_>,&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,&mut Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectAction<RetainedCloneStep,E>>)->Result<bool,ValueError>)->NativeReceivingObservedPoll where E:NativeReceivingChildError,P:semio_framework_value_native_decoding::native_decoding::OriginalEffectProducer<Output=RetainedCloneStep,Failure=E>{
  let unstarted=self.effect.has_no_retained_custody();let mut entered=false;let poll=self.poll_local_retained_inner(Some(proof),control,demand,grant,work,body,maximum,authority,&mut entered,invoke);
  let (pending,work,step,failure)=match poll{crate::RetainedWorkPoll::Pending{work}=>(true,work,None,None),crate::RetainedWorkPoll::Complete(turn)=>match turn.result{Ok(step)=>(false,turn.work,Some(step),None),Err(error)=>(false,turn.work,None,Some(error))}};
  let (witness,observation_failure)=if entered{match self.effect.started_semantic_witness(control){Ok(witness)=>(witness,None),Err(error)=>(None,Some(error))}}else{(None,None)};
  let completed_in_invocation=unstarted&&entered&&self.effect.transfer_ready()&&witness.is_some()&&observation_failure.is_none();
  NativeReceivingObservedPoll{identity:permit.identity,pending,work,step,failure,witness,observation_failure,completed_in_invocation}
 }
 fn poll_local_retained_inner<P>(&mut self,proof:Option<&semio_framework_value_native_decoding::native_decoding::OriginalConstructionPostProof<'_>>,control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,grant:RetainedCloneGrant,work:u64,body:usize,maximum:u64,authority:&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,entered:&mut bool,invoke:impl FnOnce(&mut NativeDecodeControl<'_>,&mut RetainedAllocationEffect<'_>,&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,&mut Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectAction<RetainedCloneStep,E>>)->Result<bool,ValueError>)->crate::RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure> where E:NativeReceivingChildError,P:semio_framework_value_native_decoding::native_decoding::OriginalEffectProducer<Output=RetainedCloneStep,Failure=E>{
  use semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectState;
  if self.recovery.is_some(){return crate::RetainedWorkPoll::Pending{work:0}}
  if self.fresh_binding.is_some()&&!proof.is_some_and(|proof|self.fresh_post.is_some_and(|post|post.accepts_post(proof))){return crate::RetainedWorkPoll::Pending{work:0}}
  if let Some(binding)=self.fresh_binding{match control.original_work_borrow().binding_identity(){Ok(current)if current==binding=>{},Ok(_)=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("fresh receiving request changed Work").into()),work:0}),Err(error)=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}}
  if self.fresh_binding.is_some()&&(self.demand!=Some(demand)||self.work!=Some(work)){return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("fresh receiving request changed its quote").into()),work:0})}
  if self.effect.transfer_ready(){return crate::RetainedWorkPoll::Pending{work:0}}
  if self.request.is_some_and(|request|request!=(body,maximum)){return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::invariant("original local receiving request changed").into()),work:0})}
  if self.ceiling.is_some_and(|old|old!=maximum)||self.ceiling.unwrap_or(maximum)<work||self.grant.is_some_and(|old|old!=grant){return if self.pending(){crate::RetainedWorkPoll::Pending{work:0}}else{crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}}
  self.request=Some((body,maximum));let _=*self.ceiling.get_or_insert(maximum);let grant=*self.grant.get_or_insert(grant);let selected=*self.demand.get_or_insert(demand);let units=*self.work.get_or_insert(work);
  *entered=true;match control.receive_original_effect_retained_with(selected,units,&mut self.effect,authority,|control,effect,authority,action|{let selected=grant.restricted_by(effect.grant());let units=units.min(effect.maximum_work_units());let mut child=effect.reborrow(selected,units)?;invoke(control,&mut child,authority,action)}){
   Ok(NativeReceivingEffectState::Pending{work})|Ok(NativeReceivingEffectState::Ready{work})=>crate::RetainedWorkPoll::Pending{work},
   Err(error)=>{if self.fresh_binding.is_none()&&self.effect.has_no_retained_custody(){self.demand=None;self.grant=None;self.work=None;self.ceiling=None;self.request=None;self.tag=0}crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}
  }
 }
 /// 🛟️ Resumes the exact pending action while its complete outcome stays resident.
 pub fn recover_original_retained<P>(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,authority:&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,invoke:impl FnOnce(&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,&mut RetainedAllocationEffect<'_>,&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,&mut Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectAction<RetainedCloneStep,E>>)->Result<bool,ValueError>)->Result<semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectState,ValueError> where E:NativeReceivingChildError,P:semio_framework_value_native_decoding::native_decoding::OriginalEffectProducer<Output=RetainedCloneStep,Failure=E>{
  use semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectState;
  if self.recovery.is_some(){return Ok(NativeReceivingEffectState::Pending{work:0})}
  if self.effect.transfer_ready(){return Ok(NativeReceivingEffectState::Ready{work:0})}
  if self.effect.has_no_retained_custody(){return Ok(NativeReceivingEffectState::Pending{work:0})}
  let demand=self.demand.ok_or_else(||ValueError::invariant("native receiving recovery has no original demand"))?;
  let grant=self.grant.ok_or_else(||ValueError::invariant("native receiving recovery has no original grant"))?;
  let work=self.work.ok_or_else(||ValueError::invariant("native receiving recovery has no original work"))?;
  if control.cancel_unstarted_recovery(&mut self.effect)?==Some(false){return Ok(NativeReceivingEffectState::Pending{work:0})}
  let state=control.receive_original_effect_retained_with(demand,work,&mut self.effect,authority,|control,effect,authority,action|{if action.is_none(){return Ok(false)}let selected=grant.restricted_by(effect.grant());let units=work.min(effect.maximum_work_units());let mut child=effect.reborrow(selected,units)?;invoke(control,&mut child,authority,action)})?;
  Ok(state)
 }

 /// 🛟️ Settles only the original non-retained action; the caller must not start a new producer action.
 pub fn recover_original<P>(&mut self,control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,authority:&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,invoke:impl FnOnce(&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,&mut RetainedAllocationEffect<'_>,&mut semio_framework_value_native_decoding::native_decoding::OriginalEffectAuthority<P>,&mut Option<semio_framework_value_native_decoding::native_decoding::OriginalEffectAction<RetainedCloneStep,E>>)->Result<bool,ValueError>)->crate::RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure> where E:NativeReceivingChildError,P:semio_framework_value_native_decoding::native_decoding::OriginalEffectProducer<Output=RetainedCloneStep,Failure=E>{
  use semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectState;
  match self.recover_original_retained(control,authority,invoke){
   Ok(NativeReceivingEffectState::Pending{work})|Ok(NativeReceivingEffectState::Ready{work})=>crate::RetainedWorkPoll::Pending{work},
   Err(error)=>crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0}),
  }
 }

}


/// 📐️ Quotes the actual source and destination option-header writes for one owned publication.
pub fn native_output_demand<T>(extra:usize)->Result<RetirementDemand,ValueError>{let copy_bytes=std::mem::size_of::<Option<T>>().checked_mul(2).and_then(|n|n.checked_add(extra)).ok_or_else(||ValueError::invariant("native output publication extent overflow"))?;Ok(RetirementDemand{copy_bytes,depth:1,..Default::default()})}
/// 📤️ Transfers the exact resident value only after its original effect records the real action.
pub fn native_output_take<T>(source:&mut Option<T>,output:&mut Option<T>,extra:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkPoll<RetainedCloneStep,OriginalReceivingPrimary>{
 let demand=match native_output_demand::<T>(extra){Ok(demand)=>demand,Err(error)=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})};
 if source.is_none()||output.is_some(){return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::literal(crate::ValueRefusalKind::InvariantViolated,"native publication requires its original source and empty output slots").into()),work:0})}
 if !crate::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.maximum_work_units()==0{return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}
 match effect.performed(1){Ok(true)=>{},Ok(false)=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::literal(crate::ValueRefusalKind::WorkLimit,"original publication work exceeded its authority").into()),work:1}),Err(error)=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:1})}
 *output=source.take();crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(crate::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1})
}

/// 📬️ Records one completed pure publication directly into the original borrowed producer reply.
pub fn native_record_pure_take<'reply>(turn:crate::RetainedWorkPoll<RetainedCloneStep,OriginalReceivingPrimary>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalReceivingPrimary>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalReceivingPrimary>,ValueError>{Ok(match turn{crate::RetainedWorkPoll::Pending{..}=>reply.pending(),crate::RetainedWorkPoll::Complete(turn)=>reply.complete(turn.result)})}

/// 🧭️ Selects the resident child action or one separately funded local receiver action.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NativeAdvanceSelection{Nested,Local{work:u64}}

/// 🌱️ Supplies an inline child seed without allocating, releasing, calling out or unwinding.
pub trait NativeReceiverSeed<I:?Sized,T,C:NativeReceiver<I,T>>:Send+'static{fn seed(subset:bool)->Option<C>;/// 🧬️ Selects only this factory’s exact optional immutable seed template.
 fn seed_template(_subset:bool)->Option<semio_framework_value_native_storage::NativeSeedTemplate<C>>{None}}
pub trait NativeReceiver<I:?Sized,T>:Send+'static{
 /// 🧬️ Exposes an optional exact vacant native template for the requested seed variant.
 fn seed_template(_subset:bool)->Option<semio_framework_value_native_storage::NativeSeedTemplate<Self>> where Self:Sized{None}
 fn demands(&self,original:RetainedCloneRef<'_,I>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>;
 /// 🛤️ When the next action only forwards to a resident child slot, which quotes and admits it itself, returns the depth this receiver takes from the grant on the way.
 fn forwards_child(&self,_original:RetainedCloneRef<'_,I>)->Option<usize>{None}
 /// 🧭️ Selects the actual resident child or local action before any original callback.
 fn select_advance(&self,original:RetainedCloneRef<'_,I>,body:usize,maximum_work_units:u64)->Result<NativeAdvanceSelection,ValueError>;
 /// ⏱️ Quotes the exact work of the next resident child or local action; a nested receiver must override it.
 fn advance_work_demand(&self,original:RetainedCloneRef<'_,I>,body:usize)->Result<u64,ValueError>{match self.select_advance(original,body,u64::MAX)?{NativeAdvanceSelection::Local{work}=>Ok(work),NativeAdvanceSelection::Nested=>Err(ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"native receiver lacks its nested work quote"))}}
 /// 🪢️ Polls only the selected resident child without mutating parent metadata.
 fn advance_nested(&mut self,original:RetainedCloneRef<'_,I>,control:&mut NativeDecodeControl<'_>,witness:semio_framework_value_control_contract::OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,grant:RetainedCloneGrant)->crate::RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>;
 /// 🛟️ Recovers an already-pending nested action under its original retirement authority.
 fn recover_pending_advance(&mut self,_original:RetainedCloneRef<'_,I>,_control:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>)->crate::RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"native nested receiver has no original recovery route").into()),work:0})}
 /// 📬️ Records one local action before its original borrowed reply can unwind.
 fn advance_local<'reply>(&mut self,original:RetainedCloneRef<'_,I>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalReceivingPrimary>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalReceivingPrimary>,ValueError>;
 /// 🔁️ Recovers only the same resident local producer action.
 fn recover_advance_local<'reply>(&mut self,_original:RetainedCloneRef<'_,I>,_body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalReceivingPrimary>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalReceivingPrimary>,ValueError>{Ok(reply.pending())}
 /// ⏳️ Reports only an actual resident original child/action that has begun and remains unresolved.
 fn advance_pending(&self)->bool;
 fn output_ready(&self)->bool;
 /// 📐️ Quotes the exact original output-slot publication.
 fn take_demand(&self)->Result<RetirementDemand,ValueError>;
 /// ⏱️ Quotes the actual selected publication work.
 fn take_work_demand(&self)->Result<u64,ValueError>;
 /// 📤️ Publishes only into the caller-resident original output under the same effect.
 fn take<'reply>(&mut self,output:&mut Option<T>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalReceivingPrimary>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalReceivingPrimary>,ValueError>;
 /// 🔁️ Recovers only the same original producer action without replaying a completed transfer.
 fn recover_take<'reply>(&mut self,_output:&mut Option<T>,_effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalReceivingPrimary>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalReceivingPrimary>,ValueError>{Ok(reply.pending())}
 /// 🚪️ Observes this owner's separately paid close-start flag.
 fn is_closing(&self)->bool;
 /// 📐️ Quotes only this owner's close-start flag.
 fn begin_close_demand(&self)->Result<RetirementDemand,ValueError>;
 /// ⏱️ Quotes the actual close-start work.
 fn begin_close_work_demand(&self)->Result<u64,ValueError>;
 /// 🪢️ Starts only this owner under the same original effect.
 fn begin_close_into<'reply>(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>;
 fn recover_begin_close_into<'reply>(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>;
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>;
 fn close_work_demand(&self,_body:usize)->Result<u64,ValueError>{Err(ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"native receiver lacks an original close work quote"))}
 fn close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>;
 fn recover_close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>;
 fn requires_original_control(&self)->bool{false}
 fn requires_original_birth(&self)->bool{false}
 fn close_original_birth_step(&mut self,_original:&mut crate::OriginalRetirementCloseLoan<'_>,_grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{crate::RetainedWorkPoll::Complete(crate::RetainedWorkOutcome{result:Err(crate::ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"native receiver has no original birth to settle").into()),work:0})}
 fn close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>;
 fn recover_close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>;
 fn terminal_is_empty(&self)->bool;
 /// ♻️ Supplies explicit evidence only for this actual empty receiver's bounded native destructor.
 fn native_terminal_release(&self)->Option<RetainedCursorRelease<Self>> where Self:Sized{None}
 /// 🪙️ Quotes the whole remaining close as one funded release when this finished receiver keeps no custody beyond returnable aliases and idle fields; `None` keeps the rung ladder.
 fn flat_close_demand(&self)->Option<(RetirementDemand,u64)>{None}
 /// 🪙️ Performs the quoted flat close and leaves the receiver terminal-empty.
 fn flat_close(&mut self,_:&mut crate::RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{Err(ValueError::invariant("native receiver has no flat close"))}
}

pub struct NativeReceivingBatch{left:RetainedCloneGrant,progress:RetainedCloneProgress,work:u128}
impl NativeReceivingBatch{
 pub fn new(left:RetainedCloneGrant)->Self{Self{left,progress:Default::default(),work:0}}
 pub fn grant(&self)->RetainedCloneGrant{self.left}
 /// ⏱️ Returns the same caller ceiling less actual child work already performed.
 pub fn remaining_work(&self,maximum:u64)->Result<u64,ValueError>{u128::from(maximum).checked_sub(self.work).and_then(|left|u64::try_from(left).ok()).ok_or_else(||ValueError::invariant("native receiving batch exceeded its original work ceiling"))}
 pub fn finish(self)->RetainedWorkOutcome<RetainedCloneStep,OriginalReceivingPrimary>{RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(self.progress)),work:self.work}}
 pub fn refuse(self,e:ValueError)->RetainedWorkOutcome<RetainedCloneStep,OriginalReceivingPrimary>{RetainedWorkOutcome{result:Err(e.with_retained_progress(self.progress).into()),work:self.work}}
 pub fn record(mut self,turn:RetainedWorkOutcome<RetainedCloneStep,OriginalReceivingPrimary>,unposted:bool,complete:bool)->Result<Self,RetainedWorkOutcome<RetainedCloneStep,OriginalReceivingPrimary>>{
  self.work+=turn.work;let step=match turn.result{Ok(s)=>s,Err(mut e)=>{e.progress=self.progress.saturating_add(e.progress);return Err(RetainedWorkOutcome{result:Err(e),work:self.work})}};let p=step.progress();self.progress=match self.progress.checked_add(p){Ok(total)=>total,Err(error)=>return Err(self.refuse(error))};if complete{return Err(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(self.progress)),work:self.work})}if !unposted||p==RetainedCloneProgress::default(){return Err(self.finish())}
  self.left.maximum_items-=p.copied_items;self.left.maximum_copy_bytes-=p.copied_bytes;self.left.maximum_capacity_bytes-=p.retained_capacity_bytes;self.left.maximum_release_bytes-=p.released_bytes;if self.left.maximum_items==0{Err(self.finish())}else{Ok(self)}
 }
}


/// 🪢️ Settles one reply-shaped close action of any owner into a poll while charging its recorded work.
pub fn native_close_settle(effect:&mut crate::RetainedAllocationEffect<'_>,close:impl for<'r> FnOnce(&mut crate::RetainedAllocationEffect<'_>,OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>)->crate::OriginalRetirementPoll{
 let mut close=Some(close);native_close_settle_dyn(effect,&mut |effect,reply|close.take().expect("native close settles once")(effect,reply))
}
/// 🪢️ Settles one erased close action so the poll bookkeeping is compiled once instead of once per owner.
#[inline(never)]
pub fn native_close_settle_dyn(effect:&mut crate::RetainedAllocationEffect<'_>,close:&mut dyn for<'r> FnMut(&mut crate::RetainedAllocationEffect<'_>,OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>)->crate::OriginalRetirementPoll{
 use crate::RetainedWorkPoll::{Complete,Pending};let before=effect.performed_work();let mut slot=None;
 let ran=OriginalEffectReply::borrow(&mut slot).and_then(|reply|close(&mut *effect,reply).map(|_|()));
 let work=effect.performed_work().saturating_sub(before);
 match(ran,slot.take()){(Err(error),_)=>Complete(RetainedWorkOutcome{result:Err(error.into()),work}),(Ok(()),Some(result))=>Complete(RetainedWorkOutcome{result,work}),(Ok(()),None)=>Pending{work}}
}

/// 🔁️ Drives a child producer through a stack reply and relays its recorded answer under the parent's error type.
pub fn native_relay<'r,T,Child,Parent:From<Child>>(reply:OriginalEffectReply<'r,T,Parent>,drive:impl for<'s> FnOnce(OriginalEffectReply<'s,T,Child>)->Result<OriginalEffectReplyComplete<'s,T,Child>,ValueError>)->Result<OriginalEffectReplyComplete<'r,T,Parent>,ValueError>{
 let mut slot=None;{let inner=OriginalEffectReply::borrow(&mut slot)?;drop(drive(inner)?);}
 Ok(match slot.take(){Some(result)=>reply.complete(result.map_err(Into::into)),None=>reply.pending()})
}
/// 🛑️ Records a funded-but-denied close action as zero progress into the borrowed reply.
pub fn native_close_denied<'r>(reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
/// 🌱️ Records one begun owned retirement into the borrowed close reply.
pub fn native_close_begun<'r>(turn:RetainedWorkOutcome<Option<RetainedCloneStep>>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{Ok(reply.complete(turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into)))}
/// 📬️ Records one settled close poll into the borrowed reply, leaving a pending poll to its recovery.
pub fn native_reply_poll<'reply>(poll:crate::OriginalRetirementPoll,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>)->OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>{match poll{crate::RetainedWorkPoll::Pending{..}=>reply.pending(),crate::RetainedWorkPoll::Complete(turn)=>reply.complete(turn.result)}}
pub fn receiving_child_body_budget(body:usize,metadata:usize)->usize{body.saturating_sub(metadata)}

/// 🚪️ Implements one owner's paid, nonrecursive close-start flag.
#[macro_export]
macro_rules! native_receiver_close_start{($vis:vis $field:ident)=>{
 $vis fn is_closing(&self)->bool{self.$field}
 $vis fn begin_close_demand(&self)->Result<$crate::RetirementDemand,$crate::ValueError>{Ok(if self.$field{Default::default()}else{$crate::RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()}})}
 $vis fn begin_close_work_demand(&self)->Result<u64,$crate::ValueError>{Ok(u64::from(!self.$field))}
 $vis fn begin_close_into<'reply>(&mut self,effect:&mut $crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{if self.$field{return Ok(reply.complete(Ok($crate::RetainedCloneStep::Complete(Default::default()))))}let demand=$crate::RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()};if !$crate::retained_clone::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?==0{return Ok(reply.complete(Ok($crate::RetainedCloneStep::Progress(Default::default()))))}match effect.performed(1){Ok(true)=>{},Ok(false)=>return Ok(reply.complete(Err($crate::ValueError::literal($crate::ValueRefusalKind::WorkLimit,"native receiver close start exceeded its work authority").into()))),Err(error)=>return Ok(reply.complete(Err(error.into())))}self.$field=true;Ok(reply.complete(Ok($crate::RetainedCloneStep::Complete($crate::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))}
 $vis fn recover_begin_close_into<'reply>(&mut self,effect:&mut $crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{self.begin_close_into(effect,reply)}
};}

#[doc(hidden)]
#[macro_export]
macro_rules! scalar_close_work_quote{()=>{fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.retirement.is_empty(){return self.retirement.next_owner_work::<T>(false,&None,body)}if self.output.is_some(){return self.retirement.next_owner_work::<T>(true,&None,body)}RetainedCloneBinding::close_work_demand(&self.binding,body)}};}

#[doc(hidden)]
#[macro_export]
macro_rules! string_close_work_quote{()=>{fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.cursor.close_work_demand(body)}};}

#[doc(hidden)]
#[macro_export]
macro_rules! option_close_work_quote{()=>{fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.child.terminal_is_empty(){return self.child.close_work_demand(body)}RetainedCloneBinding::close_work_demand(&self.binding,body)}};}

#[doc(hidden)]
#[macro_export]
macro_rules! box_close_work_quote{()=>{fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if self.terminal_is_empty(){return Ok(0)}if !self.inner.terminal_is_empty(){return self.inner.close_work_demand(body)}if !self.retirement.is_empty(){return self.retirement.next_owner_work::<T>(false,&None,body)}if self.pending_box.is_some(){return self.retirement.next_owner_work::<Box<T>>(true,&None,body)}if self.pending.is_some(){return self.retirement.next_owner_work::<T>(true,&None,body)}Ok(1)}};}

#[doc(hidden)]
#[macro_export]
macro_rules! fixed_array_close_work_quote{()=>{fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.closing{return Err(invalid())}if !self.child.terminal_is_empty(){return self.child.close_work_demand(body)}if !self.retirement.is_empty(){return self.retirement.next_owner_work::<()>(false,&None,body)}if self.pending.is_some(){return self.retirement.next_owner_work::<T>(true,&None,body)}if self.live>0{return Ok(1)}if self.output.is_some(){return self.retirement.next_owner_work::<[T;N]>(true,&None,body)}RetainedCloneBinding::close_work_demand(&self.binding,body)}};}

#[doc(hidden)]
#[macro_export]
macro_rules! set_close_work_quote{()=>{fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.closing{return Err(invalid())}if !self.child.terminal_is_empty(){return self.child.close_work_demand(body)}if !self.retirement.is_empty(){return self.retirement.next_owner_work::<()>(false,&None,body)}if self.residual.is_some(){return self.retirement.next_owner_work::<Residual>(true,&None,body)}if self.cursor.is_some(){return self.retirement.next_owner_work::<UpdateCursor<()>>(true,&None,body)}if self.shared_value.is_some(){return self.retirement.next_owner_work::<SharedOwner<()>>(true,&None,body)}if self.shared_key.is_some(){return self.retirement.next_owner_work::<SharedOwner<String>>(true,&None,body)}if self.value.is_some(){return self.retirement.next_owner_work::<()>(true,&None,body)}if self.key.is_some(){return self.retirement.next_owner_work::<String>(true,&None,body)}if self.members.is_some(){return self.retirement.next_owner_work::<Members>(true,&None,body)}if self.map.is_some(){return self.retirement.next_owner_work::<OrderedMap<()>>(true,&None,body)}RetainedCloneBinding::close_work_demand(&self.binding,body)}};}

#[doc(hidden)]
#[macro_export]
macro_rules! map_close_work_quote{()=>{fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.closing{return Err(invalid())}if !self.child.terminal_is_empty(){return self.child.close_work_demand(body)}if !self.retirement.is_empty(){return self.retirement.next_owner_work::<()>(false,&None,body)}if self.residual.is_some(){return self.retirement.next_owner_work::<Residual<V>>(true,&None,body)}if self.cursor.is_some(){return self.retirement.next_owner_work::<UpdateCursor<V>>(true,&None,body)}if self.shared_value.is_some(){return self.retirement.next_owner_work::<SharedOwner<V>>(true,&None,body)}if self.shared_key.is_some(){return self.retirement.next_owner_work::<SharedOwner<String>>(true,&None,body)}if self.value.is_some(){return self.retirement.next_owner_work::<V>(true,&None,body)}if self.key.is_some(){return self.retirement.next_owner_work::<String>(true,&None,body)}if self.map.is_some(){return self.retirement.next_owner_work::<OrderedMap<V>>(true,&None,body)}RetainedCloneBinding::close_work_demand(&self.binding,body)}};}

#[doc(hidden)]
#[macro_export]
macro_rules! shared_close_work_quote{()=>{fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.slots.terminal_is_empty(){return self.slots.close_work_demand(body)}if !self.child.terminal_is_empty(){return self.child.close_work_demand(body)}if !self.retirement.is_empty(){return self.retirement.next_owner_work::<T>(false,&None,body)}if self.raw.is_some(){return self.retirement.next_owner_work::<T>(true,&None,body)}if self.output.is_some(){return self.retirement.next_owner_work::<R>(true,&None,body)}RetainedCloneBinding::close_work_demand(&self.binding,body)}};}

#[doc(hidden)]
#[macro_export]
macro_rules! list_close_work_quote{()=>{fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.slots.terminal_is_empty(){return self.slots.close_work_demand(body)}if let Some(child)=self.child.get(){if !child.terminal_is_empty(){return child.close_work_demand(body)}}if self.child.reserved()||self.child_retired.is_some(){return Ok(1)}if let Some(builder)=self.builder.get(){if !builder.terminal_is_empty(){return builder.close_work_demand(body)}}if self.builder.reserved()||self.builder_retired.is_some(){return Ok(1)}if !self.retirement.is_empty(){return self.retirement.next_owner_work::<T>(false,&None,body)}if self.raw.is_some(){return self.retirement.next_owner_work::<T>(true,&None,body)}if self.sealed.is_some(){return self.retirement.next_owner_work::<SealedShared<T>>(true,&None,body)}if self.output.is_some(){return self.retirement.next_owner_work::<PersistentList<T>>(true,&None,body)}RetainedCloneBinding::close_work_demand(&self.binding,body)}};}


#[doc(hidden)]
#[macro_export]
macro_rules! list_original_close_bridge{()=>{fn requires_original_birth(&self)->bool{if !self.slots.terminal_is_empty(){return self.slots.requires_original_birth()}if self.child.reserved()||self.child_retired.is_some(){return self.child.get().is_some_and(|c|!c.terminal_is_empty()&&c.requires_original_birth())}if self.builder.reserved()||self.builder_retired.is_some(){return self.builder.get().is_some_and(|c|!c.terminal_is_empty()&&c.requires_original_birth())}self.retirement.requires_original_birth()}fn close_original_birth_step(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{if !self.slots.terminal_is_empty(){return self.slots.close_original_birth_step(original,grant)}if grant.maximum_items==0||grant.maximum_depth==0{return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}let child=RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant};if let Some(c)=self.child.get_mut(){if !c.terminal_is_empty()&&c.requires_original_birth(){return c.close_original_birth_step(original,child)}}if let Some(c)=self.builder.get_mut(){if !c.terminal_is_empty()&&c.requires_original_birth(){return c.close_original_birth_step(original,child)}}self.retirement.step_original_birth(original,grant)}fn requires_original_control(&self)->bool{if !self.slots.terminal_is_empty(){return self.slots.requires_original_control()}if self.child.reserved()||self.child_retired.is_some(){return self.child.get().is_some_and(|c|!c.terminal_is_empty()&&c.requires_original_control())}if self.builder.reserved()||self.builder_retired.is_some(){return self.builder.get().is_some_and(|c|!c.terminal_is_empty()&&c.requires_original_control())}self.retirement.requires_original_control()} fn close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::list_original_close_route!(self,original,body,effect,reply,false)}
 fn recover_close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::list_original_close_route!(self,original,body,effect,reply,true)}};}
#[doc(hidden)]
#[macro_export]
macro_rules! shared_original_close_bridge{()=>{fn requires_original_birth(&self)->bool{if !self.slots.terminal_is_empty(){return self.slots.requires_original_birth()}if !self.child.terminal_is_empty(){return self.child.requires_original_birth()}self.retirement.requires_original_birth()}fn close_original_birth_step(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{if !self.slots.terminal_is_empty(){return self.slots.close_original_birth_step(original,grant)}if grant.maximum_items==0||grant.maximum_depth==0{return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}if !self.child.terminal_is_empty()&&self.child.requires_original_birth(){return self.child.close_original_birth_step(original,RetainedCloneGrant{maximum_depth:grant.maximum_depth-1,..grant})}self.retirement.step_original_birth(original,grant)}fn requires_original_control(&self)->bool{if !self.slots.terminal_is_empty(){return self.slots.requires_original_control()}if !self.child.terminal_is_empty(){return self.child.requires_original_control()}self.retirement.requires_original_control()} fn close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::shared_original_close_route!(self,original,body,effect,reply,false)}
 fn recover_close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::shared_original_close_route!(self,original,body,effect,reply,true)}};}
#[doc(hidden)]
#[macro_export]
macro_rules! ordered_original_close_bridge{()=>{
 fn requires_original_birth(&self)->bool{if !self.child.terminal_is_empty(){self.child.requires_original_birth()}else{self.retirement.requires_original_birth()}}
 fn close_original_birth_step(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{if !self.child.terminal_is_empty(){self.child.close_original_birth_step(original,grant)}else{self.retirement.step_original_birth(original,grant)}}
 fn requires_original_control(&self)->bool{if !self.child.terminal_is_empty(){self.child.requires_original_control()}else{self.retirement.requires_original_control()}}
 fn close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::ordered_original_close_route!(self,original,body,effect,reply,false)}
 fn recover_close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::ordered_original_close_route!(self,original,body,effect,reply,true)}};}
#[doc(hidden)]
#[macro_export]
macro_rules! list_original_close_route{($s:ident,$original:ident,$body:ident,$effect:ident,$reply:ident,$recover:expr)=>{{
if $s.requires_original_birth(){return Ok($reply.complete(Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"settle original birth first").into())))}
if !$s.slots.terminal_is_empty()&&$s.slots.requires_original_control(){return if $recover{$s.slots.recover_close_original_step($original,$body,$effect,$reply)}else{$s.slots.close_original_step($original,$body,$effect,$reply)}}
let g=$effect.grant();let child=RetainedCloneGrant{maximum_depth:g.maximum_depth.saturating_sub(1),..g};
if let Some(c)=$s.child.get_mut(){if !c.terminal_is_empty()&&c.requires_original_control(){return if $recover{c.recover_close_original_step($original,$body,&mut $effect.nested(child),$reply)}else{c.close_original_step($original,$body,&mut $effect.nested(child),$reply)}}}
if let Some(c)=$s.builder.get_mut(){if !c.terminal_is_empty()&&c.requires_original_control(){return if $recover{c.recover_close_original_step($original,$body,&mut $effect.nested(child),$reply)}else{c.close_original_step($original,$body,&mut $effect.nested(child),$reply)}}}
if $s.requires_original_control(){return if $recover{$s.retirement.recover_step_original_into($original,$body,$effect,$reply)}else{$s.retirement.step_original_into($original,$body,$effect,$reply)}}
if $recover{$s.recover_close_step($body,$effect,$reply)}else{$s.close_step($body,$effect,$reply)}
}};}
#[doc(hidden)]
#[macro_export]
macro_rules! shared_original_close_route{($s:ident,$original:ident,$body:ident,$effect:ident,$reply:ident,$recover:expr)=>{{
if $s.requires_original_birth(){return Ok($reply.complete(Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"settle original birth first").into())))}
if !$s.slots.terminal_is_empty()&&$s.slots.requires_original_control(){return if $recover{$s.slots.recover_close_original_step($original,$body,$effect,$reply)}else{$s.slots.close_original_step($original,$body,$effect,$reply)}}
if !$s.child.terminal_is_empty()&&$s.child.requires_original_control(){let g=$effect.grant();let child=RetainedCloneGrant{maximum_depth:g.maximum_depth.saturating_sub(1),..g};return if $recover{$s.child.recover_close_original_step($original,$body,&mut $effect.nested(child),$reply)}else{$s.child.close_original_step($original,$body,&mut $effect.nested(child),$reply)}}
if $s.requires_original_control(){return if $recover{$s.retirement.recover_step_original_into($original,$body,$effect,$reply)}else{$s.retirement.step_original_into($original,$body,$effect,$reply)}}
if $recover{$s.recover_close_step($body,$effect,$reply)}else{$s.close_step($body,$effect,$reply)}
}};}
#[doc(hidden)]
#[macro_export]
macro_rules! ordered_original_close_route{($s:ident,$original:ident,$body:ident,$effect:ident,$reply:ident,$recover:expr)=>{{
if !$s.child.terminal_is_empty()&&$s.child.requires_original_control(){return if $recover{$s.child.recover_close_original_into($original,$body,$effect,$reply)}else{$s.child.close_original_into($original,$body,$effect,$reply)}}
if !$s.retirement.is_empty()&&$s.retirement.requires_original_control(){return if $recover{$s.retirement.recover_step_original_into($original,$body,$effect,$reply)}else{$s.retirement.step_original_into($original,$body,$effect,$reply)}}
if $recover{$s.recover_close_step($body,$effect,$reply)}else{$s.close_step($body,$effect,$reply)}
}};}
#[doc(hidden)]
#[macro_export]
macro_rules! ordered_close_demands{($($field:ident:$ty:ty),* $(,)?)=>{
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.closing{return Err(invalid())}
  if !self.child.terminal_is_empty(){return self.child.close_demands(body)}
  if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<()>(false,&None,body)}
  $(if self.$field.is_some(){return self.retirement.next_owner_demands::<$ty>(true,&None,body)})*
  RetainedCloneBinding::close_demand(&self.binding,body)
 }
};}
#[doc(hidden)]
#[macro_export]
macro_rules! ordered_close_step{($($field:ident),* $(,)?)=>{
 fn close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::ordered_close_route!(self,body,effect,reply,false;$($field),*)}
 fn recover_close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::ordered_close_route!(self,body,effect,reply,true;$($field),*)}
};}
#[doc(hidden)]
#[macro_export]
macro_rules! ordered_close_route{($s:ident,$body:ident,$effect:ident,$reply:ident,$recover:expr;$($field:ident),*)=>{{
let g=$effect.grant();
let d=match $s.close_demands($body){Ok(d)=>d,Err(error)=>return Ok($reply.complete(Err(error.into())))};
if !retained_clone_grant_admits(g,d){return $crate::native_close_denied($reply)}
if !$s.child.terminal_is_empty(){let mut nested=$effect.nested(g);return if $recover{$s.child.recover_close_into($body,&mut nested,$reply)}else{$s.child.close_into($body,&mut nested,$reply)}}
if !$s.retirement.is_empty(){return if $recover{$s.retirement.recover_step_into($body,$effect,$reply)}else{$s.retirement.step_into($body,$effect,$reply)}}
if $recover{return Err(invalid())}
$(if $s.$field.is_some(){return $crate::native_close_begun($s.retirement.begin_granted(&mut $s.$field,$effect),$reply)})*
if $recover{RetainedCloneBinding::recover_close_into(&mut $s.binding,$body,$effect,$reply)}else{RetainedCloneBinding::close_into(&mut $s.binding,$body,$effect,$reply)}
}};}
#[doc(hidden)]
#[macro_export]
macro_rules! scalar_close_route{($s:ident,$body:ident,$effect:ident,$reply:ident,$recover:expr)=>{{
let g=$effect.grant();
let d=match $s.close_demands($body){Ok(d)=>d,Err(error)=>return Ok($reply.complete(Err(error.into())))};
if !retained_clone_grant_admits(g,d){return $crate::native_close_denied($reply)}

if !$s.retirement.is_empty(){return if $recover{$s.retirement.recover_step_into($body,$effect,$reply)}else{$s.retirement.step_into($body,$effect,$reply)}}
if $s.output.is_some(){if $recover{return Err(invalid())}return $crate::native_close_begun($s.retirement.begin_granted(&mut $s.output,$effect),$reply)}
if $recover{RetainedCloneBinding::recover_close_into(&mut $s.binding,$body,$effect,$reply)}else{RetainedCloneBinding::close_into(&mut $s.binding,$body,$effect,$reply)}
}};}
#[doc(hidden)]
#[macro_export]
macro_rules! option_close_route{($s:ident,$body:ident,$effect:ident,$reply:ident,$recover:expr)=>{{
let g=$effect.grant();
let d=match $s.close_demands($body){Ok(d)=>d,Err(error)=>return Ok($reply.complete(Err(error.into())))};
if !retained_clone_grant_admits(g,d){return $crate::native_close_denied($reply)}

if !$s.child.terminal_is_empty(){let mut nested=$effect.nested(g);if !$s.child.is_closing(){return if $recover{$s.child.recover_begin_close_into(&mut nested,$reply)}else{$s.child.begin_close_into(&mut nested,$reply)}}return if $recover{$s.child.recover_close_into($body,&mut nested,$reply)}else{$s.child.close_into($body,&mut nested,$reply)}}
if !$s.retirement.is_empty(){return if $recover{$s.retirement.recover_step_into($body,$effect,$reply)}else{$s.retirement.step_into($body,$effect,$reply)}}
if $recover{return Err(invalid())}
if $s.staged.is_some(){return $crate::native_close_begun($s.retirement.begin_granted(&mut $s.staged,$effect),$reply)}
RetainedCloneBinding::close_into(&mut $s.binding,$body,$effect,$reply)
}};}
#[doc(hidden)]
#[macro_export]
macro_rules! option_original_close_route{($s:ident,$original:ident,$body:ident,$effect:ident,$reply:ident,$recover:expr)=>{{
if !$s.child.terminal_is_empty()&&$s.child.requires_original_control(){return if $recover{$s.child.recover_close_original_into($original,$body,$effect,$reply)}else{$s.child.close_original_into($original,$body,$effect,$reply)}}
if !$s.retirement.is_empty()&&$s.retirement.requires_original_control(){return if $recover{$s.retirement.recover_step_original_into($original,$body,$effect,$reply)}else{$s.retirement.step_original_into($original,$body,$effect,$reply)}}
if $recover{$s.recover_close_step($body,$effect,$reply)}else{$s.close_step($body,$effect,$reply)}
}};}
#[doc(hidden)]
#[macro_export]
macro_rules! result_close_route{($s:ident,$body:ident,$effect:ident,$reply:ident,$recover:expr)=>{{
let g=$effect.grant();
let d=match $s.close_demands($body){Ok(d)=>d,Err(error)=>return Ok($reply.complete(Err(error.into())))};
if !retained_clone_grant_admits(g,d){return $crate::native_close_denied($reply)}

if !$s.ok.terminal_is_empty(){let mut nested=$effect.nested(child_grant(g,0));return if $recover{$s.ok.recover_close_into($body,&mut nested,$reply)}else{$s.ok.close_into($body,&mut nested,$reply)}}
if !$s.err.terminal_is_empty(){let mut nested=$effect.nested(child_grant(g,0));return if $recover{$s.err.recover_close_into($body,&mut nested,$reply)}else{$s.err.close_into($body,&mut nested,$reply)}}
if !$s.retirement.is_empty(){return if $recover{$s.retirement.recover_step_into($body,$effect,$reply)}else{$s.retirement.step_into($body,$effect,$reply)}}
if $recover{return Err(invalid())}
if $s.staged_ok.is_some(){return $crate::native_close_begun($s.retirement.begin_granted(&mut $s.staged_ok,$effect),$reply)}
if $s.staged_err.is_some(){return $crate::native_close_begun($s.retirement.begin_granted(&mut $s.staged_err,$effect),$reply)}
let mut nested=$effect.nested(g);if $recover{$s.selector.recover_close_into($body,&mut nested,$reply)}else{$s.selector.close_into($body,&mut nested,$reply)}
}};}
#[doc(hidden)]
#[macro_export]
macro_rules! result_original_close_route{($s:ident,$original:ident,$body:ident,$effect:ident,$reply:ident,$recover:expr)=>{{
let grant=$effect.grant();if grant.maximum_items==0||grant.maximum_depth==0{return $crate::native_close_denied($reply)}
if !$s.ok.terminal_is_empty()&&$s.ok.requires_original_control(){return if $recover{$s.ok.recover_close_original_into($original,$body,&mut $effect.nested(child_grant(grant,0)),$reply)}else{$s.ok.close_original_into($original,$body,&mut $effect.nested(child_grant(grant,0)),$reply)}}
if !$s.err.terminal_is_empty()&&$s.err.requires_original_control(){return if $recover{$s.err.recover_close_original_into($original,$body,&mut $effect.nested(child_grant(grant,0)),$reply)}else{$s.err.close_original_into($original,$body,&mut $effect.nested(child_grant(grant,0)),$reply)}}
if !$s.retirement.is_empty()&&$s.retirement.requires_original_control(){return if $recover{$s.retirement.recover_step_original_into($original,$body,$effect,$reply)}else{$s.retirement.step_original_into($original,$body,$effect,$reply)}}
if $recover{$s.recover_close_step($body,$effect,$reply)}else{$s.close_step($body,$effect,$reply)}
}};}
#[doc(hidden)]
#[macro_export]
macro_rules! native_mapped_close_route{($s:ident,$body:ident,$effect:ident,$reply:ident,$recover:expr)=>{{
if $s.requires_original_control(){return Ok($reply.complete(Err(ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"native mapped child requires its original close port").into())))}
if $s.terminal_is_empty(){return Ok($reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
let g=$effect.grant();
let d=match $s.close_demands($body){Ok(d)=>d,Err(error)=>return Ok($reply.complete(Err(error.into())))};
if !retained_clone_grant_admits(g,d){return $crate::native_close_denied($reply)}

if !$s.inner.terminal_is_empty(){let mut nested=$effect.nested(child(g));return if $recover{$s.inner.recover_close_into($body,&mut nested,$reply.progress())}else{$s.inner.close_into($body,&mut nested,$reply.progress())}}
if !$s.retirement.is_empty(){return if $recover{$s.retirement.recover_step_into($body,$effect,$reply.progress())}else{$s.retirement.step_into($body,$effect,$reply.progress())}}
if $s.pending.is_none()&&$s.output.is_none()&&$s.binding.is_some(){return if $recover{crate::retained_clone::RetainedCloneBinding::recover_close_into(&mut $s.binding,$body,$effect,$reply)}else{crate::retained_clone::RetainedCloneBinding::close_into(&mut $s.binding,$body,$effect,$reply)}}
if $recover{return Err(invalid())}
if $s.pending.is_some(){$crate::native_close_begun($s.retirement.begin_granted(&mut $s.pending,$effect),$reply)}else{$crate::native_close_begun($s.retirement.begin_granted(&mut $s.output,$effect),$reply)}
}};}
#[doc(hidden)]
#[macro_export]
macro_rules! native_mapped_original_close_route{($s:ident,$original:ident,$body:ident,$effect:ident,$reply:ident,$recover:expr)=>{{
if $s.requires_original_birth(){return Ok($reply.complete(Err(ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"settle original birth before opening a close effect").into())))}
let g=$effect.grant();
if !$s.inner.terminal_is_empty()&&$s.inner.requires_original_control(){let d=match $s.close_demands($body){Ok(d)=>d,Err(error)=>return Ok($reply.complete(Err(error.into())))};if !retained_clone_grant_admits(g,d){return $crate::native_close_denied($reply)}let mut nested=$effect.nested(child(g));return if $recover{$s.inner.recover_close_original_into($original,$body,&mut nested,$reply.progress())}else{$s.inner.close_original_into($original,$body,&mut nested,$reply.progress())}}
if $s.inner.terminal_is_empty()&&$s.retirement.requires_original_control(){return if $recover{$s.retirement.recover_step_original_into($original,$body,$effect,$reply.progress())}else{$s.retirement.step_original_into($original,$body,$effect,$reply.progress())}}
if $recover{$s.recover_close_step($body,$effect,$reply)}else{$s.close_step($body,$effect,$reply)}
}};}
#[doc(hidden)]
#[macro_export]
macro_rules! native_receive_zero_work{($work:expr)=>{if $work==0{return $crate::RetainedWorkOutcome{result:Ok($crate::retained_clone::RetainedCloneStep::Progress(Default::default())),work:0}}};}

#[doc(hidden)]
#[macro_export]
macro_rules! scalar_close_engine{()=>{ fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<T>(false,&None,body);}if self.output.is_some(){return self.retirement.next_owner_demands::<T>(true,&None,body);}RetainedCloneBinding::close_demand(&self.binding,body)}
 $crate::scalar_close_work_quote!();
 fn close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::scalar_close_route!(self,body,effect,reply,false)}
 fn recover_close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::scalar_close_route!(self,body,effect,reply,true)}
 fn close_original_step<'reply>(&mut self,_original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::scalar_close_route!(self,body,effect,reply,false)}
 fn recover_close_original_step<'reply>(&mut self,_original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::scalar_close_route!(self,body,effect,reply,true)}
};}

#[doc(hidden)]
#[macro_export]
macro_rules! option_close_engine{()=>{
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.child.terminal_is_empty(){return if self.child.is_closing(){self.child.close_demands(body)}else{self.child.begin_close_demand()}}if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<T>(false,&None,body)}if self.staged.is_some(){return self.retirement.next_owner_demands::<T>(true,&None,body)}RetainedCloneBinding::close_demand(&self.binding,body)}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.child.terminal_is_empty(){return if self.child.is_closing(){self.child.close_work_demand(body)}else{self.child.begin_close_work_demand()}}if !self.retirement.is_empty(){return self.retirement.next_owner_work::<T>(false,&None,body)}if self.staged.is_some(){return self.retirement.next_owner_work::<T>(true,&None,body)}RetainedCloneBinding::close_work_demand(&self.binding,body)}
 fn close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::option_close_route!(self,body,effect,reply,false)}
 fn recover_close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::option_close_route!(self,body,effect,reply,true)}
 fn requires_original_birth(&self)->bool{if !self.child.terminal_is_empty(){self.child.requires_original_birth()}else{self.retirement.requires_original_birth()}}
 fn close_original_birth_step(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{if !self.child.terminal_is_empty(){self.child.close_original_birth_step(original,grant)}else{self.retirement.step_original_birth(original,grant)}}
 fn requires_original_control(&self)->bool{if !self.child.terminal_is_empty(){self.child.requires_original_control()}else{self.retirement.requires_original_control()}}
 fn close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::option_original_close_route!(self,original,body,effect,reply,false)}
 fn recover_close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::option_original_close_route!(self,original,body,effect,reply,true)}};}

#[doc(hidden)]
#[macro_export]
macro_rules! scalar_output_engine{()=>{
 fn output_ready(&self)->bool{!self.closing&&self.output.is_some()}
 fn take_demand(&self)->Result<RetirementDemand,ValueError>{if !self.output_ready(){return Err(invalid())}$crate::native_output_demand::<T>(std::mem::size_of::<bool>())}
 fn take_work_demand(&self)->Result<u64,ValueError>{self.take_demand().map(|_|1)}
 fn take<'reply>(&mut self,output:&mut Option<T>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,crate::RetainedCloneStep,crate::OriginalReceivingPrimary>)->Result<$crate::OriginalEffectReplyComplete<'reply,crate::RetainedCloneStep,crate::OriginalReceivingPrimary>,crate::ValueError>{let turn=(||->crate::RetainedWorkPoll<RetainedCloneStep,OriginalReceivingPrimary>{if !self.output_ready(){return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid().into()),work:0})}let turn=$crate::native_output_take(&mut self.output,output,std::mem::size_of::<bool>(),effect);if matches!(&turn,crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(crate::RetainedCloneStep::Complete(_)),..})){self.taken=true}turn})();$crate::native_record_pure_take(turn,reply)}
};}

#[doc(hidden)]
#[macro_export]
macro_rules! option_output_engine{()=>{
 fn output_ready(&self)->bool{!self.closing&&matches!(self.phase,2|3)}
 fn take_demand(&self)->Result<RetirementDemand,ValueError>{if !self.output_ready(){return Err(invalid())}if self.phase==3&&self.staged.is_none(){return nested(self.child.take_demand()?,0)}let source=if self.phase==3{std::mem::size_of::<Option<T>>()}else{0};let bytes=source.checked_add(std::mem::size_of::<Option<Option<T>>>()).and_then(|n|n.checked_add(std::mem::size_of::<u8>())).ok_or_else(invalid)?;Ok(fixed(bytes))}
 fn take_work_demand(&self)->Result<u64,ValueError>{self.take_demand()?;if self.phase==3&&self.staged.is_none(){self.child.take_work_demand()}else{Ok(1)}}
 fn take<'reply>(&mut self,output:&mut Option<Option<T>>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,crate::RetainedCloneStep,crate::OriginalReceivingPrimary>)->Result<$crate::OriginalEffectReplyComplete<'reply,crate::RetainedCloneStep,crate::OriginalReceivingPrimary>,crate::ValueError>{let turn=(||->crate::RetainedWorkPoll<RetainedCloneStep,OriginalReceivingPrimary>{
  let d=match self.take_demand(){Ok(d)=>d,Err(error)=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})};if output.is_some(){return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid().into()),work:0})}let g=effect.grant();if !retained_clone_grant_admits(g,d)||effect.maximum_work_units()==0{return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}
  if self.phase==3&&self.staged.is_none(){let child=child_grant(g,0);let mut loan=effect.nested(child);return match self.child.take(&mut self.staged,&mut loan){crate::RetainedWorkPoll::Pending{work}=>crate::RetainedWorkPoll::Pending{work},crate::RetainedWorkPoll::Complete(turn)=>crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|RetainedCloneStep::Progress(step.progress())),work:turn.work})}}
  match effect.performed(1){Ok(true)=>{},Ok(false)=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::literal(crate::ValueRefusalKind::WorkLimit,"original publication work exceeded its authority").into()),work:1}),Err(error)=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:1})}let value=if self.phase==2{None}else{self.staged.take()};*output=Some(value);self.phase=4;crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(receipt(d))),work:1})
 })();$crate::native_record_pure_take(turn,reply)}
};}

#[doc(hidden)]
#[macro_export]
macro_rules! native_owned_output{($ty:ty,$invalid:ident)=>{
 fn take_demand(&self)->Result<RetirementDemand,ValueError>{if !self.output_ready(){return Err($invalid())}$crate::native_output_demand::<$ty>(0)}
 fn take_work_demand(&self)->Result<u64,ValueError>{self.take_demand().map(|_|1)}
 fn take<'reply>(&mut self,output:&mut Option<$ty>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,RetainedCloneStep,OriginalReceivingPrimary>)->Result<$crate::OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalReceivingPrimary>,ValueError>{if !self.output_ready(){return Ok(reply.complete(Err($invalid().into())))}$crate::native_record_pure_take($crate::native_output_take(&mut self.output,output,0,effect),reply)}
};}
#[doc(hidden)]
#[macro_export]
macro_rules! native_owned_output_state{($ty:ty,$invalid:ident,$field:ident,$next:expr)=>{
 fn take_demand(&self)->Result<RetirementDemand,ValueError>{if !self.output_ready(){return Err($invalid())}$crate::native_output_demand::<$ty>(std::mem::size_of_val(&self.$field))}
 fn take_work_demand(&self)->Result<u64,ValueError>{self.take_demand().map(|_|1)}
 fn take<'reply>(&mut self,output:&mut Option<$ty>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,RetainedCloneStep,OriginalReceivingPrimary>)->Result<$crate::OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalReceivingPrimary>,ValueError>{if !self.output_ready(){return Ok(reply.complete(Err($invalid().into())))}let turn=$crate::native_output_take(&mut self.output,output,std::mem::size_of_val(&self.$field),effect);if matches!(&turn,crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(crate::RetainedCloneStep::Complete(_)),..})){self.$field=$next}$crate::native_record_pure_take(turn,reply)}
};}

#[doc(hidden)]
#[macro_export]
macro_rules! native_owned_public_output{($ty:ty,$invalid:ident,$ready:ident)=>{
 /// 📐️ Quotes publication into the caller's original output slot.
 pub fn take_demand(&self)->Result<RetirementDemand,ValueError>{if !self.$ready(){return Err($invalid())}$crate::native_output_demand::<$ty>(0)}
 /// ⏱️ Quotes the selected actual publication work.
 pub fn take_work_demand(&self)->Result<u64,ValueError>{self.take_demand().map(|_|1)}
 /// 📤️ Publishes the exact resident value through the caller's original effect.
 pub fn take(&mut self,output:&mut Option<$ty>,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkPoll<RetainedCloneStep,OriginalReceivingPrimary>{if !self.$ready(){return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err($invalid().into()),work:0})}$crate::native_output_take(&mut self.output,output,0,effect)}
};}

#[doc(hidden)]
#[macro_export]
macro_rules! result_output_engine{()=>{ fn take_demand(&self)->Result<RetirementDemand,ValueError>{if !self.output_ready(){return Err(invalid())}let selected=self.selector.result().ok_or_else(invalid)?;if selected.index==0&&self.staged_ok.is_none(){return nested(self.ok.take_demand()?,0)}if selected.index!=0&&self.staged_err.is_none(){return nested(self.err.take_demand()?,0)}let source=if selected.index==0{std::mem::size_of::<Option<T>>()}else{std::mem::size_of::<Option<E>>()};let bytes=source.checked_add(std::mem::size_of::<Option<Result<T,E>>>()).and_then(|n|n.checked_add(std::mem::size_of::<bool>())).ok_or_else(invalid)?;Ok(fixed(bytes))}
 fn take_work_demand(&self)->Result<u64,ValueError>{self.take_demand()?;let selected=self.selector.result().ok_or_else(invalid)?;if selected.index==0&&self.staged_ok.is_none(){self.ok.take_work_demand()}else if selected.index!=0&&self.staged_err.is_none(){self.err.take_work_demand()}else{Ok(1)}}
 fn take<'reply>(&mut self,output:&mut Option<Result<T,E>>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,crate::RetainedCloneStep,crate::OriginalReceivingPrimary>)->Result<$crate::OriginalEffectReplyComplete<'reply,crate::RetainedCloneStep,crate::OriginalReceivingPrimary>,crate::ValueError>{let turn=(||->crate::RetainedWorkPoll<RetainedCloneStep,OriginalReceivingPrimary>{
  let d=match self.take_demand(){Ok(d)=>d,Err(error)=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})};if output.is_some(){return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid().into()),work:0})}let g=effect.grant();if !retained_clone_grant_admits(g,d)||effect.maximum_work_units()==0{return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}let selected=match self.selector.result(){Some(selected)=>selected,None=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid().into()),work:0})};
  if selected.index==0&&self.staged_ok.is_none(){let mut child=effect.nested(child_grant(g,0));return match self.ok.take(&mut self.staged_ok,&mut child){crate::RetainedWorkPoll::Pending{work}=>crate::RetainedWorkPoll::Pending{work},crate::RetainedWorkPoll::Complete(turn)=>crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|RetainedCloneStep::Progress(step.progress())),work:turn.work})}}
  if selected.index!=0&&self.staged_err.is_none(){let mut child=effect.nested(child_grant(g,0));return match self.err.take(&mut self.staged_err,&mut child){crate::RetainedWorkPoll::Pending{work}=>crate::RetainedWorkPoll::Pending{work},crate::RetainedWorkPoll::Complete(turn)=>crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|step|RetainedCloneStep::Progress(step.progress())),work:turn.work})}}
  match effect.performed(1){Ok(true)=>{},Ok(false)=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::literal(crate::ValueRefusalKind::WorkLimit,"original publication work exceeded its authority").into()),work:1}),Err(error)=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:1})}let value=if selected.index==0{match self.staged_ok.take(){Some(value)=>Ok(value),None=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid().into()),work:1})}}else{match self.staged_err.take(){Some(value)=>Err(value),None=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid().into()),work:1})}};*output=Some(value);self.taken=true;crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(receipt(d))),work:1})
 })();$crate::native_record_pure_take(turn,reply)}
};}

#[doc(hidden)]
#[macro_export]
macro_rules! result_close_engine{()=>{ fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.closing{return Err(invalid())}if !self.ok.terminal_is_empty(){return nested(self.ok.close_demands(body)?,0)}if !self.err.terminal_is_empty(){return nested(self.err.close_demands(body)?,0)}if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<T>(false,&None,body)}if self.staged_ok.is_some(){return self.retirement.next_owner_demands::<T>(true,&None,body)}if self.staged_err.is_some(){return self.retirement.next_owner_demands::<E>(true,&None,body)}self.selector.close_demands(body)}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.closing{return Err(invalid())}if !self.ok.terminal_is_empty(){return self.ok.close_work_demand(body)}if !self.err.terminal_is_empty(){return self.err.close_work_demand(body)}if !self.retirement.is_empty(){return self.retirement.next_owner_work::<T>(false,&None,body)}if self.staged_ok.is_some(){return self.retirement.next_owner_work::<T>(true,&None,body)}if self.staged_err.is_some(){return self.retirement.next_owner_work::<E>(true,&None,body)}self.selector.close_work_demand(body)}
 fn close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::result_close_route!(self,body,effect,reply,false)}
 fn recover_close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::result_close_route!(self,body,effect,reply,true)}
 fn requires_original_birth(&self)->bool{if !self.ok.terminal_is_empty(){self.ok.requires_original_birth()}else if !self.err.terminal_is_empty(){self.err.requires_original_birth()}else{self.retirement.requires_original_birth()}}
 fn close_original_birth_step(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{if grant.maximum_items==0||grant.maximum_depth==0{return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}if !self.ok.terminal_is_empty(){self.ok.close_original_birth_step(original,child_grant(grant,0))}else if !self.err.terminal_is_empty(){self.err.close_original_birth_step(original,child_grant(grant,0))}else{self.retirement.step_original_birth(original,grant)}}
 fn requires_original_control(&self)->bool{if !self.ok.terminal_is_empty(){self.ok.requires_original_control()}else if !self.err.terminal_is_empty(){self.err.requires_original_control()}else{self.retirement.requires_original_control()}}
 fn close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::result_original_close_route!(self,original,body,effect,reply,false)}
 fn recover_close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::result_original_close_route!(self,original,body,effect,reply,true)}
};}

#[path="🎛️slot.rs"]mod slot;
pub use slot::{NativeSlotOperation,NativeSlotProducer,NativeSlotContext};
#[path="🎛️local.rs"]mod local;
pub use local::{NativeLocalOperation,NativeLocalProducer,NativeLocalAuthority,native_receive_local};
/// 🧾️ Runs one grant-priced child step under the original effect and records the work it reports exactly once.
pub fn native_grant_step(effect:&mut crate::RetainedAllocationEffect<'_>,step:impl FnOnce(RetainedCloneGrant,u64)->RetainedWorkOutcome)->crate::RetainedWorkPoll<RetainedCloneStep,ValueError>{
 let turn=step(effect.grant(),effect.maximum_work_units());
 let recorded=u64::try_from(turn.work.saturating_sub(effect.performed_work())).map_err(|_|ValueError::invariant("native grant step work overflow")).and_then(|owed|effect.performed(owed));
 let result=match recorded{Ok(true)=>turn.result,Ok(false)=>Err(ValueError::literal(ValueRefusalKind::WorkLimit,"native grant step exceeded its original work")),Err(error)=>Err(error)};
 crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:turn.work})
}
/// 🪢️ Drives one authored ordered-owner effect through a nested child under its resident local authority.
pub fn native_poll_local<E:NativeReceivingChildError+Send+'static>(child:&mut NativeReceivingChild<E>,control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,grant:retained_clone::RetainedCloneGrant,work:u64,maximum_work_units:u64,authority:&mut NativeLocalAuthority<E>,operation:&mut dyn FnMut(&mut crate::RetainedAllocationEffect<'_>)->crate::RetainedWorkPoll<RetainedCloneStep,E>)->crate::RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{
 child.poll(control,demand,grant,work,maximum_work_units,authority,|_,effect,authority,action|authority.drive(&mut NativeLocalOperation::Poll(operation),effect,action))
}

#[doc(hidden)]
#[macro_export]
macro_rules! native_mapped_receiver_engine {()=>{
impl<I:NativeValueSource+?Sized,T:NativeReceive<I>,U:NativeReceiveMap<T>>NativeReceiver<I,U>for NativeMappedReceiver<I,T,U>{
 fn demands(&self,input:RetainedCloneRef<'_,I>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{if self.closing||self.output.is_some(){return Err(invalid())}input.check_binding(&self.binding)?;if self.binding.is_none(){return Ok(fixed(input.binding_copy_bytes()))}if self.pending.is_some(){return Ok(fixed(std::mem::size_of::<T>().saturating_add(std::mem::size_of::<U>())))}if self.inner.ready(){return nested(self.inner.take_demand()?)}nested(self.inner.demands(input,body,maximum_work_units)?)}
 fn select_advance(&self,input:RetainedCloneRef<'_,I>,_body:usize,_maximum_work_units:u64)->Result<$crate::NativeAdvanceSelection,ValueError>{if self.closing||self.output.is_some(){return Err(invalid())}input.check_binding(&self.binding)?;if self.binding.is_none(){return Ok($crate::NativeAdvanceSelection::Local{work:input.binding_work_demand(&self.binding)?})}if self.pending.is_some(){return Ok($crate::NativeAdvanceSelection::Local{work:1})}if self.inner.ready(){return Ok($crate::NativeAdvanceSelection::Local{work:self.inner.take_work_demand()?})}Ok($crate::NativeAdvanceSelection::Nested)}
 fn advance_work_demand(&self,input:RetainedCloneRef<'_,I>,body:usize)->Result<u64,ValueError>{match self.select_advance(input,body,u64::MAX)?{$crate::NativeAdvanceSelection::Local{work}=>Ok(work),$crate::NativeAdvanceSelection::Nested=>self.inner.advance_work_demand(input,body)}}
 fn advance_nested(&mut self,input:RetainedCloneRef<'_,I>,control:&mut NativeDecodeControl<'_>,witness:semio_framework_value_control_contract::OriginalSourceTurnWitness<'_>,body:usize,maximum_work_units:u64,g:RetainedCloneGrant)->crate::RetainedWorkPoll<RetainedCloneStep,$crate::NativeReceivingFailure>{if self.closing||self.output.is_some()||self.binding.is_none()||self.pending.is_some()||self.inner.ready(){return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(invalid().into()),work:0})}self.inner.advance(input,control,witness,body,maximum_work_units,child(g)).map(|s|RetainedCloneStep::Progress(s.progress()))}
 fn advance_pending(&self)->bool{self.inner.advance_pending()}
 fn advance_local<'reply>(&mut self,input:RetainedCloneRef<'_,I>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,RetainedCloneStep,OriginalReceivingPrimary>)->Result<$crate::OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalReceivingPrimary>,ValueError>{
  let result:Result<Option<RetainedCloneStep>,OriginalReceivingPrimary>=(||{let d=self.demands(input,body,effect.maximum_work_units())?;if !retained_clone_grant_admits(effect.grant(),d){return Ok(Some(RetainedCloneStep::Progress(Default::default())))}
   if self.binding.is_none(){let turn=input.bind(&mut self.binding,effect);return turn.result.map(|p|Some(RetainedCloneStep::Progress(p.unwrap_or_default()))).map_err(Into::into)}
   if self.pending.is_some(){if !effect.performed(1)?{return Err(ValueError::literal(crate::ValueRefusalKind::WorkLimit,"native mapped action exceeded its original work").into())}let value=self.pending.take().ok_or_else(||ValueError::invariant("pending absent"))?;*self.output=Some(U::from_native(value));return Ok(Some(RetainedCloneStep::Complete(receipt(d))))}
   if self.inner.ready(){return match self.inner.take(&mut *self.pending,effect){crate::RetainedWorkPoll::Pending{..}=>Ok(None),crate::RetainedWorkPoll::Complete(turn)=>{let step=turn.result?;Ok(Some(RetainedCloneStep::Progress(step.progress())))}}}
   Err(invalid().into())})();
  Ok(match result{Ok(Some(step))=>reply.complete(Ok(step)),Ok(None)=>reply.pending(),Err(error)=>reply.complete(Err(error))})
 }
 fn output_ready(&self)->bool{!self.closing&&self.output.is_some()}
 semio_framework_value_native_receiver_protocol::native_owned_output!(U,invalid);
 $crate::native_receiver_close_start!(closing);
 fn close_demands(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.closing{return Err(invalid())}if !self.inner.terminal_is_empty(){return nested(self.inner.close_demands(body)?)}if !self.retirement.is_empty(){return self.retirement.demands(body)}if self.pending.is_some(){return self.retirement.next_owner_demands::<T>(true,&None,body)}if self.output.is_some(){return self.retirement.next_owner_demands::<U>(true,&None,body)}if self.binding.is_some(){return crate::retained_clone::RetainedCloneBinding::close_demand(&self.binding,body)}Ok(Default::default())}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{if !self.closing{return Err(invalid())}if !self.inner.terminal_is_empty(){return self.inner.close_work_demand(body)}if !self.retirement.is_empty(){return self.retirement.next_owner_work::<()>(false,&None,body)}if self.pending.is_some(){return self.retirement.next_owner_work::<T>(true,&None,body)}if self.output.is_some(){return self.retirement.next_owner_work::<U>(true,&None,body)}crate::retained_clone::RetainedCloneBinding::close_work_demand(&self.binding,body)}
 fn close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::native_mapped_close_route!(self,body,effect,reply,false)}
 fn recover_close_step<'reply>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::native_mapped_close_route!(self,body,effect,reply,true)}
 fn requires_original_birth(&self)->bool{if !self.inner.terminal_is_empty(){return self.inner.requires_original_birth()}self.retirement.requires_original_birth()}
 fn close_original_birth_step(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->crate::OriginalRetirementPoll{if grant.maximum_items==0||grant.maximum_depth==0{return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0})}if !self.inner.terminal_is_empty()&&self.inner.requires_original_birth(){return self.inner.close_original_birth_step(original,child(grant))}if self.inner.terminal_is_empty()&&self.retirement.requires_original_birth(){return self.retirement.step_original_birth(original,grant)}crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(ValueError::literal(crate::ValueRefusalKind::UnsupportedOwner,"native mapped owner has no original birth to settle").into()),work:0})}
 fn requires_original_control(&self)->bool{if !self.inner.terminal_is_empty(){return self.inner.requires_original_control()}self.retirement.requires_original_control()}
 fn close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::native_mapped_original_close_route!(self,original,body,effect,reply,false)}
 fn recover_close_original_step<'reply>(&mut self,original:&mut crate::OriginalRetirementCloseLoan<'_>,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:$crate::OriginalEffectReply<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>)->Result<$crate::OriginalEffectReplyComplete<'reply,$crate::RetainedCloneStep,$crate::OriginalRetirementFailure>,$crate::ValueError>{$crate::native_mapped_original_close_route!(self,original,body,effect,reply,true)}
 fn terminal_is_empty(&self)->bool{self.inner.terminal_is_empty()&&self.pending.is_none()&&self.output.is_none()&&self.retirement.is_empty()&&self.binding.is_none()}fn native_terminal_release(&self)->Option<RetainedCursorRelease<Self>>{self.terminal_is_empty().then(||unsafe{RetainedCursorRelease::native(|value:&Self|value.terminal_is_empty())})}
}
};}

#[path="../../♻️backing/🦀️.rs"]mod backing;
pub use backing::{NativeReceiverBackingClose,NativeReceiverBackingCloseState};

