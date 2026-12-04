//! 🧾 Persistent native capture metadata action and original Post custody.
use super::capture_receiver::{WorksheetCaptureMetadata,WorksheetCaptureReceiver};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,native_decoding::{NativeDecodeControl,NativeRetirementDecodeControl,NativeReceivingConstructionBinding,NativeReceivingEffect,NativeReceivingEffectOutcome,NativeReceivingEffectState,OriginalConstructionAcceptedProof},retained_clone::{OriginalConstructionAction,OriginalConstructionCompletion,OriginalConstructionEffectProof,OriginalConstructionLoan,OriginalConstructionPhase,OriginalEffectAuthority,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity,OriginalWorkActionIdentity,OriginalWorkActionProof,OriginalWorkPartialOutcome,OriginalWorkPerformedReceipt,OriginalWorkBorrow,OriginalWorkBindingIdentity,retained_clone_grant_admits}};
use std::mem::size_of;
fn fault()->ValueError{ValueError::invariant("worksheet capture metadata original action changed")}
struct MetadataProducer{source:OriginalSourceTurnIdentity,operation:WorksheetCaptureMetadata,refusal:bool,failure:bool}
struct MetadataRefusalContext<'a,'b>{completion:&'a mut Option<OriginalConstructionCompletion>,proof:&'a OriginalWorkActionProof,loan:&'a OriginalConstructionLoan<'b>,work:&'a OriginalWorkBorrow<'b>}
struct MetadataFailureContext<'a,'b>{loan:&'a mut OriginalConstructionLoan<'b>,proof:&'a OriginalConstructionEffectProof}
struct MetadataContext<'a,'b>{failure:Option<MetadataFailureContext<'a,'b>>,receiver:&'a mut WorksheetCaptureReceiver,binding:Option<NativeReceivingConstructionBinding>,refusal:Option<MetadataRefusalContext<'a,'b>>}
trait MetadataControl {
 fn original_work_source_turn(&mut self)->Result<Option<OriginalSourceTurnIdentity>,ValueError>;
 fn actual_work(&self)->u128;
 fn with_original_work_and_construction<R>(&mut self,operation:impl FnOnce(&mut OriginalWorkBorrow<'_>,&mut OriginalConstructionLoan<'_>)->Result<R,ValueError>)->Result<R,ValueError>;
 fn receive_metadata(&mut self,demand:RetirementDemand,work:u64,frame:&mut NativeReceivingEffect<ValueError>,authority:&mut OriginalEffectAuthority<MetadataProducer>,receiver:&mut WorksheetCaptureReceiver)->Result<NativeReceivingEffectState,ValueError>;
 fn receive_refusal(&mut self,demand:RetirementDemand,work:u64,frame:&mut NativeReceivingEffect<ValueError>,authority:&mut OriginalEffectAuthority<MetadataProducer>,receiver:&mut WorksheetCaptureReceiver,original:&mut WorksheetCaptureMetadataAction)->Result<NativeReceivingEffectState,ValueError>;
 fn receive_actor_failure(&mut self,demand:RetirementDemand,work:u64,frame:&mut NativeReceivingEffect<ValueError>,authority:&mut OriginalEffectAuthority<MetadataProducer>,receiver:&mut WorksheetCaptureReceiver)->Result<NativeReceivingEffectState,ValueError>;
 fn reconcile_refusal(&mut self,frame:&mut NativeReceivingEffect<ValueError>,completion:&OriginalConstructionCompletion,binding:NativeReceivingConstructionBinding)->Result<(),ValueError>;
 fn reconcile(&mut self,frame:&mut NativeReceivingEffect<ValueError>,completion:&OriginalConstructionCompletion,binding:NativeReceivingConstructionBinding)->Result<(),ValueError>;
}
impl MetadataControl for NativeDecodeControl<'_>{
 fn original_work_source_turn(&mut self)->Result<Option<OriginalSourceTurnIdentity>,ValueError>{NativeDecodeControl::original_work_source_turn(self)}
 fn actual_work(&self)->u128{NativeDecodeControl::actual_work(self)}
 fn with_original_work_and_construction<R>(&mut self,operation:impl FnOnce(&mut OriginalWorkBorrow<'_>,&mut OriginalConstructionLoan<'_>)->Result<R,ValueError>)->Result<R,ValueError>{NativeDecodeControl::with_original_work_and_construction(self,operation)}
 fn receive_metadata(&mut self,demand:RetirementDemand,work:u64,frame:&mut NativeReceivingEffect<ValueError>,authority:&mut OriginalEffectAuthority<MetadataProducer>,receiver:&mut WorksheetCaptureReceiver)->Result<NativeReceivingEffectState,ValueError>{self.receive_original_effect_preserving_receipt_with(demand,work,frame,authority,|_,effect,authority,action,binding|{let mut context=MetadataContext{failure:None,receiver,binding:Some(*binding),refusal:None};authority.drive(&mut context,effect,action)})}
 fn receive_refusal(&mut self,demand:RetirementDemand,work:u64,frame:&mut NativeReceivingEffect<ValueError>,authority:&mut OriginalEffectAuthority<MetadataProducer>,receiver:&mut WorksheetCaptureReceiver,original:&mut WorksheetCaptureMetadataAction)->Result<NativeReceivingEffectState,ValueError>{self.receive_original_effect_preserving_receipt_with(demand,work,frame,authority,|control,effect,authority,action,binding|control.with_original_work_and_construction(|work,loan|{let work=work.reborrow();let loan=loan.reborrow();let proof=original.frame.finished_work_proof().ok_or_else(fault)?;let mut context=MetadataContext{failure:None,receiver,binding:Some(*binding),refusal:Some(MetadataRefusalContext{completion:&mut original.completion,proof,loan:&loan,work:&work})};authority.drive(&mut context,effect,action)}))}
 fn receive_actor_failure(&mut self,demand:RetirementDemand,work:u64,frame:&mut NativeReceivingEffect<ValueError>,authority:&mut OriginalEffectAuthority<MetadataProducer>,receiver:&mut WorksheetCaptureReceiver)->Result<NativeReceivingEffectState,ValueError>{self.receive_original_effect_preserving_proof_with(demand,work,frame,authority,|control,effect,authority,action,binding,proof|control.with_original_work_and_construction(|_,loan|{let mut loan=loan.reborrow();let mut context=MetadataContext{failure:Some(MetadataFailureContext{loan:&mut loan,proof}),receiver,binding:Some(*binding),refusal:None};authority.drive(&mut context,effect,action)}))}
 fn reconcile_refusal(&mut self,frame:&mut NativeReceivingEffect<ValueError>,completion:&OriginalConstructionCompletion,binding:NativeReceivingConstructionBinding)->Result<(),ValueError>{frame.prepare_refused_transfer(self,completion,binding)}
 fn reconcile(&mut self,frame:&mut NativeReceivingEffect<ValueError>,completion:&OriginalConstructionCompletion,binding:NativeReceivingConstructionBinding)->Result<(),ValueError>{frame.prepare_accepted_transfer(self,completion,binding)}
}
impl MetadataControl for NativeRetirementDecodeControl<'_, '_>{
 fn original_work_source_turn(&mut self)->Result<Option<OriginalSourceTurnIdentity>,ValueError>{NativeRetirementDecodeControl::original_work_source_turn(self)}
 fn actual_work(&self)->u128{NativeRetirementDecodeControl::actual_work(self)}
 fn with_original_work_and_construction<R>(&mut self,operation:impl FnOnce(&mut OriginalWorkBorrow<'_>,&mut OriginalConstructionLoan<'_>)->Result<R,ValueError>)->Result<R,ValueError>{NativeRetirementDecodeControl::with_original_work_and_construction(self,operation)}
 fn receive_metadata(&mut self,demand:RetirementDemand,work:u64,frame:&mut NativeReceivingEffect<ValueError>,authority:&mut OriginalEffectAuthority<MetadataProducer>,receiver:&mut WorksheetCaptureReceiver)->Result<NativeReceivingEffectState,ValueError>{if frame.has_no_retained_custody(){return Err(fault())}self.receive_original_effect_preserving_receipt_with(demand,work,frame,authority,|_,effect,authority,action,binding|{let mut context=MetadataContext{failure:None,receiver,binding:Some(*binding),refusal:None};authority.drive(&mut context,effect,action)})}
 fn receive_refusal(&mut self,demand:RetirementDemand,work:u64,frame:&mut NativeReceivingEffect<ValueError>,authority:&mut OriginalEffectAuthority<MetadataProducer>,receiver:&mut WorksheetCaptureReceiver,original:&mut WorksheetCaptureMetadataAction)->Result<NativeReceivingEffectState,ValueError>{self.receive_original_effect_preserving_receipt_with(demand,work,frame,authority,|control,effect,authority,action,binding|control.with_original_work_and_construction(|work,loan|{let work=work.reborrow();let loan=loan.reborrow();let proof=original.frame.finished_work_proof().ok_or_else(fault)?;let mut context=MetadataContext{failure:None,receiver,binding:Some(*binding),refusal:Some(MetadataRefusalContext{completion:&mut original.completion,proof,loan:&loan,work:&work})};authority.drive(&mut context,effect,action)}))}
 fn receive_actor_failure(&mut self,demand:RetirementDemand,work:u64,frame:&mut NativeReceivingEffect<ValueError>,authority:&mut OriginalEffectAuthority<MetadataProducer>,receiver:&mut WorksheetCaptureReceiver)->Result<NativeReceivingEffectState,ValueError>{self.receive_original_effect_preserving_proof_with(demand,work,frame,authority,|control,effect,authority,action,binding,proof|control.with_original_work_and_construction(|_,loan|{let mut loan=loan.reborrow();let mut context=MetadataContext{failure:Some(MetadataFailureContext{loan:&mut loan,proof}),receiver,binding:Some(*binding),refusal:None};authority.drive(&mut context,effect,action)}))}
 fn reconcile_refusal(&mut self,frame:&mut NativeReceivingEffect<ValueError>,completion:&OriginalConstructionCompletion,binding:NativeReceivingConstructionBinding)->Result<(),ValueError>{self.prepare_refused_receiving_transfer(frame,completion,binding)}
 fn reconcile(&mut self,frame:&mut NativeReceivingEffect<ValueError>,completion:&OriginalConstructionCompletion,binding:NativeReceivingConstructionBinding)->Result<(),ValueError>{self.prepare_accepted_receiving_transfer(frame,completion,binding)}
}
impl OriginalEffectProducer for MetadataProducer{
 type Output=RetainedCloneStep;type Failure=ValueError;type Context<'a,'b>=MetadataContext<'a,'b> where 'b:'a;
 fn validate_context<'a,'b>(&self,context:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a{if context.receiver.original_source()!=Some(self.source){return Err(fault())}Ok(())}
 fn source_turn<'a,'b>(&self,_:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity> where 'b:'a{Some(self.source)}
 fn receive<'r,'a,'b>(&mut self,context:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{if self.failure{let input=context.failure.as_mut().ok_or_else(fault)?;context.receiver.metadata_failure_close_into(context.binding.ok_or_else(fault)?,input.loan,input.proof,effect,reply)}else if self.refusal{let input=context.refusal.as_mut().ok_or_else(fault)?;context.receiver.metadata_refuse_into(input.loan,input.work,input.proof,input.completion,effect,reply)}else{context.receiver.metadata_into(self.operation,context.binding.ok_or_else(fault)?,effect,reply)}}
 fn recover<'r,'a,'b>(&mut self,context:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{self.receive(context,effect,reply)}
}
/// 🪙 Selects staging of the original completion or retirement of its published owner.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetMetadataPayout{Stage,Retire}
#[derive(Clone,Copy)]
enum WorksheetAcceptedPayoutFailure{Effect,Work}
/// 🚦 Reports the exact native Work and physical grant admission frontier.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetMetadataPayoutAdmission{Pending,Denied,Granted,Refused}
/// 🧭 Selects the next native accepted metadata Post completion action.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetMetadataPostStage{SelectRetirement,Admission,Effect,Work,Post,Publish,Authenticate,Reconcile,Finish,OriginalRefused,OriginalFailure,GrantRefused,EffectRefused,WorkRefused,PayoutRefused,Complete}
/// 🚦 Reports one concrete accepted Post progression turn.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetMetadataPostStep{Pending,Denied,Progress(RetainedCloneProgress),OriginalRefused,OriginalFailure,GrantRefused,EffectRefused,WorkRefused,PayoutRefused,Complete}
/// 🧳 Retains the metadata Source action, payout owner and Work receipts through suspension.
pub struct WorksheetCaptureMetadataAction{source:Option<OriginalSourceTurnIdentity>,request:Option<(WorksheetCaptureMetadata,RetirementDemand)>,authority:Option<OriginalEffectAuthority<MetadataProducer>>,producer:Option<MetadataProducer>,frame:NativeReceivingEffect<ValueError>,success:Option<RetainedCloneStep>,action_retired:bool,outcome:Option<NativeReceivingEffectOutcome<ValueError>>,binding:Option<NativeReceivingConstructionBinding>,completion:Option<OriginalConstructionCompletion>,payout_refusal:Option<OriginalConstructionCompletion>,retry:Option<OriginalConstructionCompletion>,retry_next:Option<OriginalConstructionCompletion>,payout:Option<OriginalConstructionAction>,payout_request:Option<(WorksheetMetadataPayout,RetirementDemand)>,grant_refusal:Option<ValueError>,work:Option<OriginalWorkActionIdentity>,performed:Option<OriginalWorkPerformedReceipt>,claim:Option<Result<u128,ValueError>>,actual:Option<u128>,marker:Option<usize>,payout_progress:Option<RetainedCloneProgress>,payout_completed:Option<bool>,effect_refusal:Option<ValueError>,work_refusal:Option<ValueError>,work_refusal_extra:Option<ValueError>,partial_settled:bool,payout_returning:bool,partial:Option<OriginalWorkPartialOutcome>,proof:Option<OriginalWorkActionProof>,accepted:bool}
impl Default for WorksheetCaptureMetadataAction{fn default()->Self{Self{source:None,request:None,authority:None,producer:None,frame:NativeReceivingEffect::empty(),success:None,action_retired:false,outcome:None,binding:None,completion:None,payout_refusal:None,retry:None,retry_next:None,payout:None,payout_request:None,grant_refusal:None,work:None,performed:None,claim:None,actual:None,marker:None,payout_progress:None,payout_completed:None,effect_refusal:None,work_refusal:None,work_refusal_extra:None,partial_settled:false,payout_returning:false,partial:None,proof:None,accepted:false}}}
impl WorksheetCaptureMetadataAction{
 /// 📏 Quotes placement of the original metadata producer and frozen selection.
 pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<OriginalSourceTurnIdentity>>()+size_of::<Option<(WorksheetCaptureMetadata,RetirementDemand)>>()+size_of::<Option<OriginalEffectAuthority<MetadataProducer>>>(),depth:1,..Default::default()}}
 /// 🌱 Retains the exact metadata operation before its original callback can run.
 pub fn begin(&mut self,receiver:&WorksheetCaptureReceiver,operation:WorksheetCaptureMetadata,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if !self.terminal_is_empty(){return Err(fault())}let source=receiver.original_source().ok_or_else(fault)?;if effect.work_source_turn()!=Some(source){return Err(fault())}let request=receiver.metadata_demand(operation)?;let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.source=Some(source);self.request=Some((operation,request));self.authority=Some(OriginalEffectAuthority::new(MetadataProducer{source,operation,refusal:false,failure:false}));Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 🌱 Retains a native action that moves the original published refusal into its actor.
 pub fn begin_refusal(&mut self,receiver:&WorksheetCaptureReceiver,original:&WorksheetCaptureMetadataAction,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if !self.terminal_is_empty(){return Err(fault())}let source=receiver.original_source().ok_or_else(fault)?;if effect.work_source_turn()!=Some(source)||original.source!=Some(source)||original.completion.as_ref().is_none_or(|completion|!completion.is_published()||completion.status()!=Some(semio_framework_value::retained_clone::OriginalConstructionAcceptStatus::Refused))||original.frame.finished_work_proof().is_none(){return Err(fault())}let request=receiver.metadata_refuse_demand()?;let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.source=Some(source);self.request=Some((WorksheetCaptureMetadata::Bind,request));self.authority=Some(OriginalEffectAuthority::new(MetadataProducer{source,operation:WorksheetCaptureMetadata::Bind,refusal:true,failure:false}));Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 🛑 Drives or recovers the exact original refusal handoff under its own native Post.
 pub fn advance_refusal(&mut self,receiver:&mut WorksheetCaptureReceiver,original:&mut WorksheetCaptureMetadataAction,control:&mut NativeDecodeControl<'_>)->Result<NativeReceivingEffectState,ValueError>{self.advance_refusal_on(receiver,original,control)}
 fn advance_refusal_on<C:MetadataControl>(&mut self,receiver:&mut WorksheetCaptureReceiver,original:&mut WorksheetCaptureMetadataAction,control:&mut C)->Result<NativeReceivingEffectState,ValueError>{let source=self.source.ok_or_else(fault)?;if receiver.original_source()!=Some(source)||original.source!=Some(source)||control.original_work_source_turn()?!=Some(source){return Err(fault())}let(demand,work)=self.demand()?;let authority=self.authority.as_mut().ok_or_else(fault)?;control.receive_refusal(demand,work,&mut self.frame,authority,receiver,original)}
 /// 🌱 Retains the actor failure close under its own original native action.
 pub fn begin_actor_failure(&mut self,receiver:&WorksheetCaptureReceiver,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if !self.terminal_is_empty(){return Err(fault())}let source=receiver.original_source().ok_or_else(fault)?;if effect.work_source_turn()!=Some(source){return Err(fault())}let request=receiver.metadata_failure_close_demand()?;let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.source=Some(source);self.request=Some((WorksheetCaptureMetadata::Bind,request));self.authority=Some(OriginalEffectAuthority::new(MetadataProducer{source,operation:WorksheetCaptureMetadata::Bind,refusal:false,failure:true}));Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// ⏭️ Drives the actor failure close with the exact granted action proof.
 pub fn advance_actor_failure(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut NativeDecodeControl<'_>)->Result<NativeReceivingEffectState,ValueError>{self.advance_actor_failure_on(receiver,control)}
 fn advance_actor_failure_on<C:MetadataControl>(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut C)->Result<NativeReceivingEffectState,ValueError>{let source=self.source.ok_or_else(fault)?;if receiver.original_source()!=Some(source)||control.original_work_source_turn()?!=Some(source){return Err(fault())}let(demand,work)=self.demand()?;let authority=self.authority.as_mut().ok_or_else(fault)?;control.receive_actor_failure(demand,work,&mut self.frame,authority,receiver)}
 /// 📏 Quotes the same resident metadata action across every callback recovery.
 pub fn demand(&self)->Result<(RetirementDemand,u64),ValueError>{Ok((self.request.ok_or_else(fault)?.1,1))}
 /// ⏭️ Drives or recovers the actual source action while preserving its Post and finished Work.
 pub fn advance(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut NativeDecodeControl<'_>)->Result<NativeReceivingEffectState,ValueError>{self.advance_on(receiver,control)}
 fn advance_on<C:MetadataControl>(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut C)->Result<NativeReceivingEffectState,ValueError>{let source=self.source.ok_or_else(fault)?;if receiver.original_source()!=Some(source)||control.original_work_source_turn()?!=Some(source){return Err(fault())}let(demand,work)=self.demand()?;let authority=self.authority.as_mut().ok_or_else(fault)?;control.receive_metadata(demand,work,&mut self.frame,authority,receiver)}
 /// 📬 Reports the exact settled Post whose payout remains owned by this frame.
 pub fn receipt_binding(&self)->Option<NativeReceivingConstructionBinding>{self.binding.or_else(||self.frame.settled_receipt_binding())}
 /// 📏 Quotes retention of the exact settled Post binding before it moves to payout.
 pub fn retain_binding_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<NativeReceivingConstructionBinding>>(),depth:1,..Default::default()}}
 /// 🪪 Retains the exact native Post coordinates while its original frame still owns them.
 pub fn retain_binding(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.binding.is_some()||effect.work_source_turn()!=self.source{return Err(fault())}let binding=self.frame.settled_receipt_binding().ok_or_else(fault)?;if !binding.work().matches_effect(effect){return Err(fault())}let demand=Self::retain_binding_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.binding=Some(binding);Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 🧾 Lends the actual resident frame for its native payout and refusal settlement.
 pub fn receipt_mut(&mut self)->&mut NativeReceivingEffect<ValueError>{&mut self.frame}
 /// 📏 Quotes freezing one exact physical payout selection.
 pub fn payout_selection_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<(WorksheetMetadataPayout,RetirementDemand)>>(),depth:1,..Default::default()}}
 /// 🪢 Selects the original Post staging or published completion retirement once.
 pub fn select_payout(&mut self,kind:WorksheetMetadataPayout,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.source.is_none()||effect.work_source_turn()!=self.source||self.payout_request.is_some()||self.payout.is_some()||self.work.is_some()||self.grant_refusal.is_some()||self.effect_refusal.is_some()||self.work_refusal.is_some()||self.work_refusal_extra.is_some(){return Err(fault())}let selected=match kind{WorksheetMetadataPayout::Stage=>{if self.binding.is_none()||self.completion.is_some(){return Err(fault())}OriginalConstructionCompletion::demand()},WorksheetMetadataPayout::Retire=>{if !self.accepted||!self.frame.transfer_ready(){return Err(fault())}self.completion.as_ref().ok_or_else(fault)?.release_demand()}};let demand=Self::payout_selection_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.payout_request=Some((kind,selected));Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 📏 Returns the unchanged native physical quote for this payout.
 pub fn payout_demand(&self)->Result<RetirementDemand,ValueError>{Ok(self.payout_request.ok_or_else(fault)?.1)}
 /// ⛽ Resumes the same original Work and physical grant actions without substituting a payout.
 pub fn advance_payout_admission(&mut self,control:&mut NativeDecodeControl<'_>)->Result<WorksheetMetadataPayoutAdmission,ValueError>{self.advance_payout_admission_on(control)}
 fn advance_payout_admission_on<C:MetadataControl>(&mut self,control:&mut C)->Result<WorksheetMetadataPayoutAdmission,ValueError>{if control.original_work_source_turn()?!=self.source||self.grant_refusal.is_some(){return Err(fault())}let demand=self.payout_demand()?;control.with_original_work_and_construction(|work,loan|{if self.payout.is_none(){match work.prepare(1,&mut self.work)?{None=>return Ok(WorksheetMetadataPayoutAdmission::Pending),Some(false)=>return Ok(WorksheetMetadataPayoutAdmission::Denied),Some(true)=>{}}loan.begin(demand,&mut self.payout,work)?}let action=self.payout.as_mut().ok_or_else(fault)?;if action.demand()!=demand{return Err(fault())}match action.phase(){OriginalConstructionPhase::Fresh=>{loan.quote(action)?;Ok(WorksheetMetadataPayoutAdmission::Pending)},OriginalConstructionPhase::GrantStarted=>match loan.recover_grant(action)?{None=>Ok(WorksheetMetadataPayoutAdmission::Pending),Some(Ok(_))=>Ok(WorksheetMetadataPayoutAdmission::Granted),Some(Err(error))=>{self.grant_refusal=Some(error);Ok(WorksheetMetadataPayoutAdmission::Refused)}},OriginalConstructionPhase::Granted=>Ok(WorksheetMetadataPayoutAdmission::Granted),OriginalConstructionPhase::GrantRefused=>Ok(WorksheetMetadataPayoutAdmission::Refused),_=>Err(fault())}})}
 /// 📏 Quotes release of an unperformed payout selection and its native admission slots.
 pub fn cancel_payout_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<(WorksheetMetadataPayout,RetirementDemand)>>()+size_of::<Option<OriginalConstructionAction>>()+size_of::<Option<OriginalWorkActionIdentity>>(),depth:1,..Default::default()}}
 /// 🛑 Cancels only an unperformed payout after its original grant callback has settled.
 pub fn cancel_payout_admission(&mut self,loan:&mut OriginalConstructionLoan<'_>,work:&mut OriginalWorkBorrow<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.payout_request.is_none()||effect.work_source_turn()!=self.source||work.binding_identity()?.source_turn()!=self.source||self.performed.is_some()||self.claim.is_some()||self.actual.is_some()||self.marker.is_some()||self.payout_progress.is_some()||self.payout_completed.is_some()||self.effect_refusal.is_some()||self.work_refusal.is_some()||self.work_refusal_extra.is_some()||self.partial_settled||self.payout_returning||self.partial.is_some()||self.proof.is_some(){return Err(fault())}if self.payout.as_ref().is_some_and(|action|!matches!(action.phase(),OriginalConstructionPhase::Fresh|OriginalConstructionPhase::Granted|OriginalConstructionPhase::GrantRefused)){return Err(fault())}let demand=Self::cancel_payout_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}if let Some(action)=self.payout.as_mut(){if action.phase()!=OriginalConstructionPhase::GrantRefused{loan.cancel(action,false,RetainedCloneProgress::default(),None)?}loan.finish(&mut self.payout)?}if self.work.is_some(){work.cancel(&mut self.work)?}self.payout_request=None;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 🪃 Returns the refused payout reservation through the matching original loans.
 fn finish_refused_grant(&mut self,loan:&mut OriginalConstructionLoan<'_>,work:&mut OriginalWorkBorrow<'_>)->Result<(),ValueError>{
  if self.grant_refusal.is_none()||self.payout_request.is_none()||work.binding_identity()?.source_turn()!=self.source||self.proof.is_some()||self.performed.is_some()||self.claim.is_some()||self.actual.is_some()||self.marker.is_some()||self.payout_progress.is_some()||self.payout_completed.is_some()||self.partial.is_some()||self.partial_settled||self.payout_returning{return Err(fault())}
  if let Some(action)=self.payout.as_ref(){
   if action.phase()!=OriginalConstructionPhase::GrantRefused||!loan.validates_action(action)?{return Err(fault())}
   loan.finish(&mut self.payout)?;
  }
  if self.work.is_some(){work.cancel(&mut self.work)?}
  Ok(())
 }
 fn retain_refused_grant_demand(&self)->Result<RetirementDemand,ValueError>{
  let mut demand=self.frame.payout_grant_refusal_demand(self.grant_refusal.as_ref().ok_or_else(fault)?);
  demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<(WorksheetMetadataPayout,RetirementDemand)>>()).ok_or_else(fault)?;
  Ok(demand)
 }
 fn retain_refused_grant(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if self.payout_request.is_none()||self.payout.is_some()||self.work.is_some()||effect.work_source_turn()!=self.source{return Err(fault())}
  let demand=self.retain_refused_grant_demand()?;
  if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None)}
  let Some(mut progress)=self.frame.settle_payout_grant_refusal(&mut self.grant_refusal,effect)?else{return Ok(None)};
  if !effect.performed(1)?{return Err(fault())}
  self.payout_request=None;
  progress.copied_bytes=demand.copy_bytes;
  Ok(Some(progress))
 }
 /// ⚠️ Lends the retained physical grant refusal for native controlled retirement.
 pub fn payout_grant_refusal(&mut self)->&mut Option<ValueError>{&mut self.grant_refusal}
 fn accepted_payout_failure(&self)->Option<(WorksheetAcceptedPayoutFailure,&ValueError)>{
  use WorksheetAcceptedPayoutFailure::{Effect,Work};
  if self.payout.as_ref().and_then(OriginalConstructionAction::recorded_accept_status)!=Some(semio_framework_value::retained_clone::OriginalConstructionAcceptStatus::Accepted){return None}
  self.effect_refusal.as_ref().map(|error|(Effect,error)).or_else(||self.work_refusal.as_ref().or(self.work_refusal_extra.as_ref()).map(|error|(Work,error)))
 }
 fn retain_accepted_payout_failure(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  use WorksheetAcceptedPayoutFailure::{Effect,Work};
  match self.accepted_payout_failure().ok_or_else(fault)?.0{
   Effect=>self.frame.settle_payout_effect_refusal(&mut self.effect_refusal,effect),
   Work=>{
    let refusal=if self.work_refusal.is_some(){&mut self.work_refusal}else{&mut self.work_refusal_extra};
    self.frame.settle_payout_work_refusal(refusal,effect)
   }
  }
 }
 /// 🧾 Drives the exact granted completion move using its original payout witness and Work receipt.
 pub fn perform_payout(&mut self,control:&mut NativeDecodeControl<'_>)->Result<bool,ValueError>{self.perform_payout_on(control)}
 fn perform_payout_on<C:MetadataControl>(&mut self,control:&mut C)->Result<bool,ValueError>{if control.original_work_source_turn()?!=self.source{return Err(fault())}let(kind,_)=self.payout_request.ok_or_else(fault)?;let payout=self.payout.as_ref().ok_or_else(fault)?;if let Some(completed)=self.payout_completed{return control.with_original_work_and_construction(|work,loan|{if !loan.validates_action(payout)?||work.binding_identity()?!=payout.work_binding(){return Err(fault())}work.validate_action_source(self.work)?;Ok(completed)})}if self.payout_progress.is_some()||self.claim.is_some()||self.actual.is_some()||self.performed.is_some()||self.effect_refusal.is_some()||payout.phase()!=OriginalConstructionPhase::Granted{return Err(fault())}let grant=payout.grant().ok_or_else(fault)?;let action=self.work.ok_or_else(fault)?;control.with_original_work_and_construction(|work,loan|{let mut scope=work.performed_scope(Some(action),&mut self.performed,&mut self.claim)?;let mut effect=scope.effect(grant,1,&mut self.marker)?;let turn=match kind{WorksheetMetadataPayout::Stage=>self.frame.stage_original_receipt_with_loan(loan,payout,&mut self.completion,&mut effect),WorksheetMetadataPayout::Retire=>loan.retire_completion(&mut self.completion,payout,&mut effect)};match turn.result{Ok(Some(progress))=>{self.payout_progress=Some(progress);self.payout_completed=Some(true);Ok(true)},Ok(None)=>{self.payout_progress=Some(RetainedCloneProgress::default());self.payout_completed=Some(false);Ok(false)},Err(error)=>{self.payout_progress=Some(error.retained_progress());self.effect_refusal=Some(error);self.payout_completed=Some(false);Ok(false)}}})}
 /// 📏 Reports the retained payout effect refusal without discarding its original cause.
 pub fn payout_effect_refusal(&mut self)->&mut Option<ValueError>{&mut self.effect_refusal}
 /// 📏 Reports the retained original Work refusal without discarding its cause.
 pub fn payout_work_refusal(&mut self)->&mut Option<ValueError>{&mut self.work_refusal}
 /// ⚠️ Lends a second independently retained Work refusal when both callbacks refused.
 pub fn payout_work_refusal_extra(&mut self)->&mut Option<ValueError>{&mut self.work_refusal_extra}
 /// ⛽ Settles the same performed receipt and retains its exact native Work proof.
 pub fn settle_payout_work(&mut self,control:&mut NativeDecodeControl<'_>)->Result<bool,ValueError>{self.settle_payout_work_on(control)}
 fn settle_payout_work_on<C:MetadataControl>(&mut self,control:&mut C)->Result<bool,ValueError>{if control.original_work_source_turn()?!=self.source||self.payout_progress.is_none(){return Err(fault())}control.with_original_work_and_construction(|work,_|{if self.actual.is_none(){if let Some(claim)=self.claim.take(){match claim{Ok(actual)=>self.actual=Some(actual),Err(error)=>{if self.work_refusal.is_some(){self.claim=Some(Err(error));return Err(fault())}self.work_refusal=Some(error)}}}if self.actual.is_none()&&self.performed.is_some(){work.claim_performed(self.work,&mut self.performed)?;self.actual=Some(work.performed_total(self.work)?)}if self.actual.is_none(){return Err(fault())}}if !self.partial_settled{if !work.settle_partial_into(self.work,&mut self.partial)?{return Ok(false)}let(_,_,_,admitted,refusal)=self.partial.take().ok_or_else(fault)?.into_parts();if let Some(error)=refusal{if self.work_refusal.is_some(){self.work_refusal_extra=Some(error)}else{self.work_refusal=Some(error)}}else if !admitted&&self.work_refusal.is_none(){self.work_refusal=Some(fault())}self.partial_settled=true}if self.proof.is_none(){if !work.commit(self.actual.ok_or_else(fault)?,self.work,&mut self.proof)?&&self.work_refusal.is_none(){self.work_refusal=Some(fault())}}Ok(self.proof.is_some())})}
 /// 📬 Posts or recovers the exact physical payout and retains any refused action.
 pub fn settle_payout_post(&mut self,control:&mut NativeDecodeControl<'_>)->Result<Option<semio_framework_value::retained_clone::OriginalConstructionAcceptStatus>,ValueError>{self.settle_payout_post_on(control)}
 fn settle_payout_post_on<C:MetadataControl>(&mut self,control:&mut C)->Result<Option<semio_framework_value::retained_clone::OriginalConstructionAcceptStatus>,ValueError>{if control.original_work_source_turn()?!=self.source||self.proof.is_none(){return Err(fault())}let progress=self.payout_progress.ok_or_else(fault)?;control.with_original_work_and_construction(|_,loan|{let action=self.payout.as_mut().ok_or_else(fault)?;match action.phase(){OriginalConstructionPhase::Granted=>{loan.post(action,progress,self.marker)?;Ok(None)},OriginalConstructionPhase::AcceptStarted=>loan.recover_accept(action),OriginalConstructionPhase::Settled=>Ok(action.recorded_accept_status()),_=>Err(fault())}})}
 /// 📏 Quotes return of the accepted payout action and its finished Work owner.
 pub fn finish_payout_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<OriginalConstructionAction>>()+size_of::<Option<OriginalWorkActionIdentity>>()+size_of::<Option<OriginalWorkActionProof>>()+size_of::<Option<(WorksheetMetadataPayout,RetirementDemand)>>()+size_of::<Option<RetainedCloneProgress>>()+size_of::<Option<u128>>()+size_of::<Option<bool>>()+2*size_of::<bool>(),depth:1,..Default::default()}}
 /// ♻️ Returns only the exact accepted payout and Work after its completion has been reconciled.
 pub fn finish_accepted_payout(&mut self,loan:&mut OriginalConstructionLoan<'_>,work:&mut OriginalWorkBorrow<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.source.is_none()||effect.work_source_turn()!=self.source||work.binding_identity()?.source_turn()!=self.source||self.payout_request.is_none()||self.performed.is_some()||self.claim.is_some()||self.partial.is_some()||!self.partial_settled||self.marker.is_some(){return Err(fault())}let(kind,_)=self.payout_request.ok_or_else(fault)?;let progress=self.payout_progress.ok_or_else(fault)?;if !self.payout_returning{let action=self.payout.as_ref().ok_or_else(fault)?;if action.recorded_accept_status()!=Some(semio_framework_value::retained_clone::OriginalConstructionAcceptStatus::Accepted)||self.proof.is_none(){return Err(fault())}match kind{WorksheetMetadataPayout::Stage=>{if let Some(completion)=self.completion.as_ref(){if !completion.is_published()||!self.accepted{return Err(fault())}}else if progress!=RetainedCloneProgress::default()&&!self.frame.transfer_ready(){return Err(fault())}},WorksheetMetadataPayout::Retire=>{if self.completion.is_some()&&progress!=RetainedCloneProgress::default(){return Err(fault())}}}}let demand=Self::finish_payout_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.payout_returning=true;if self.payout.is_some(){loan.finish_accepted(&mut self.payout)?}if self.work.is_some(){work.finish(&mut self.proof,&mut self.work)?}if self.proof.is_some(){return Err(fault())}self.payout_request=None;self.payout_progress=None;self.payout_completed=None;self.actual=None;self.partial_settled=false;self.payout_returning=false;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 🧾 Finishes the exact refused payout Work while retaining its proof for the separate refusal payout.
 pub fn finish_refused_payout_work(&mut self,control:&mut NativeDecodeControl<'_>)->Result<(),ValueError>{self.finish_refused_payout_work_on(control)}
 fn finish_refused_payout_work_on<C:MetadataControl>(&mut self,control:&mut C)->Result<(),ValueError>{if control.original_work_source_turn()?!=self.source||self.payout.as_ref().and_then(OriginalConstructionAction::recorded_accept_status)!=Some(semio_framework_value::retained_clone::OriginalConstructionAcceptStatus::Refused)||self.proof.is_none(){return Err(fault())}control.with_original_work_and_construction(|work,loan|{if !loan.validates_action(self.payout.as_ref().ok_or_else(fault)?)?{return Err(fault())}if self.proof.as_ref().is_some_and(OriginalWorkActionProof::is_finished){return Ok(())}work.finish_retained(&mut self.proof,&mut self.work)})}
 /// 📏 Quotes custody of the actual refused payout Post.
 pub fn payout_refusal_stage_demand()->RetirementDemand{OriginalConstructionCompletion::demand()}
 /// 📦 Stages the refused payout under a separately granted native payout action.
 pub fn stage_payout_refusal(&mut self,loan:&OriginalConstructionLoan<'_>,payout:&OriginalConstructionAction,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let fail=||RetainedWorkOutcome{result:Err(fault()),work:0};if effect.work_source_turn()!=self.source||self.binding.is_none_or(|binding|!binding.work().matches_effect(effect))||self.proof.as_ref().is_none_or(|proof|!proof.is_finished())||self.payout.as_ref().and_then(OriginalConstructionAction::recorded_accept_status)!=Some(semio_framework_value::retained_clone::OriginalConstructionAcceptStatus::Refused){return fail()}let witness=match loan.witness(payout){Ok(witness)=>witness,Err(error)=>return RetainedWorkOutcome{result:Err(error),work:0}};loan.stage_completion(&mut self.payout,&mut self.payout_refusal,&witness,effect)}
 /// 👁️ Lends the exact published payout refusal until separately paid retirement.
 pub fn published_payout_refusal(&self)->Option<&OriginalConstructionCompletion>{self.payout_refusal.as_ref().filter(|completion|completion.is_published())}
 /// 📬 Publishes the exact refused payout under its separately settled native action and Work.
 pub fn publish_payout_refusal(&mut self,loan:&OriginalConstructionLoan<'_>,payout:&mut OriginalConstructionAction,work:&OriginalWorkBorrow<'_>,proof:&OriginalWorkActionProof)->Result<bool,ValueError>{loan.publish_completion(self.payout_refusal.as_mut().ok_or_else(fault)?,payout,work,proof)}
 /// 📏 Quotes reissuing the same unpublished original completion after the published refusal.
 pub fn retry_completion_demand()->RetirementDemand{OriginalConstructionCompletion::restage_demand()}
 /// 🔁 Restages the exact original completion against the published refusal and a new payout witness.
 pub fn retry_completion(&mut self,loan:&OriginalConstructionLoan<'_>,payout:&OriginalConstructionAction,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let fail=||RetainedWorkOutcome{result:Err(fault()),work:0};if effect.work_source_turn()!=self.source||self.binding.is_none_or(|binding|!binding.work().matches_effect(effect)){return fail()}let Some(refusal)=self.payout_refusal.as_ref()else{return fail()};let witness=match loan.witness(payout){Ok(witness)=>witness,Err(error)=>return RetainedWorkOutcome{result:Err(error),work:0}};loan.restage_completion(&mut self.completion,&mut self.retry,refusal,&witness,effect)}
 /// 🔁 Restages the same still-unpublished retry after an independently published nested payout refusal.
 pub fn retry_again(&mut self,loan:&OriginalConstructionLoan<'_>,refusal:&OriginalConstructionCompletion,payout:&OriginalConstructionAction,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let fail=||RetainedWorkOutcome{result:Err(fault()),work:0};if effect.work_source_turn()!=self.source||self.binding.is_none_or(|binding|!binding.work().matches_effect(effect)){return fail()}let witness=match loan.witness(payout){Ok(witness)=>witness,Err(error)=>return RetainedWorkOutcome{result:Err(error),work:0}};loan.restage_completion(&mut self.retry,&mut self.retry_next,refusal,&witness,effect)}
 /// 📏 Quotes rotation of the same restaged original between its two resident retry slots.
 pub fn rotate_retry_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<OriginalConstructionCompletion>>(),depth:1,..Default::default()}}
 /// 🔄 Returns the newest exact retry to its resident publication slot.
 pub fn rotate_retry(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.retry.is_some()||self.retry_next.is_none()||effect.work_source_turn()!=self.source||self.binding.is_none_or(|binding|!binding.work().matches_effect(effect)){return Err(fault())}let demand=Self::rotate_retry_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.retry=self.retry_next.take();Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 📬 Publishes the same restaged original under its actual retry payout and Work proof.
 pub fn publish_retry(&mut self,loan:&OriginalConstructionLoan<'_>,payout:&mut OriginalConstructionAction,work:&OriginalWorkBorrow<'_>,proof:&OriginalWorkActionProof)->Result<bool,ValueError>{loan.publish_completion(self.retry.as_mut().ok_or_else(fault)?,payout,work,proof)}
 /// 📏 Quotes handback of the published retry into the original completion slot.
 pub fn promote_retry_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<OriginalConstructionCompletion>>(),depth:1,..Default::default()}}
 /// 📤 Preserves the published retry as the original completion for receipt acknowledgement.
 pub fn promote_retry(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.completion.is_some()||self.retry.as_ref().is_none_or(|retry|!retry.is_published())||effect.work_source_turn()!=self.source||self.binding.is_none_or(|binding|!binding.work().matches_effect(effect)){return Err(fault())}let demand=Self::promote_retry_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.completion=self.retry.take();Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// ♻️ Returns the published payout refusal only after the retried original has itself been published.
 pub fn retire_payout_refusal(&mut self,loan:&mut OriginalConstructionLoan<'_>,payout:&OriginalConstructionAction,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if effect.work_source_turn()!=self.source||(!self.completion.as_ref().is_some_and(|completion|completion.is_published())&&!(matches!(self.payout_request,Some((WorksheetMetadataPayout::Retire,_)))&&self.completion.is_none()))||self.binding.is_none_or(|binding|!binding.work().matches_effect(effect)){return RetainedWorkOutcome{result:Err(fault()),work:0}}loan.retire_completion(&mut self.payout_refusal,payout,effect)}
 /// 📏 Quotes paid return of the fully resolved refused payout route.
 pub fn finish_refused_payout_demand()->RetirementDemand{let mut demand=Self::finish_payout_demand();demand.copy_bytes+=size_of::<Option<OriginalConstructionCompletion>>();demand}
 /// ♻️ Returns only the finished refused route after its published retry and refusal have closed.
 pub fn finish_refused_payout(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.payout_request.is_none()||self.payout.is_some()||self.work.is_some()||self.payout_refusal.is_some()||self.retry.is_some()||self.retry_next.is_some()||(!self.completion.as_ref().is_some_and(|completion|completion.is_published())&&!(matches!(self.payout_request,Some((WorksheetMetadataPayout::Retire,_)))&&self.completion.is_none()))||self.proof.as_ref().is_none_or(|proof|!proof.is_finished())||self.performed.is_some()||self.claim.is_some()||self.partial.is_some()||!self.partial_settled||self.payout_returning||self.marker.is_some()||effect.work_source_turn()!=self.source||self.binding.is_none_or(|binding|!binding.work().matches_effect(effect)){return Err(fault())}let demand=Self::finish_refused_payout_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.proof=None;self.payout_request=None;self.payout_progress=None;self.payout_completed=None;self.actual=None;self.partial_settled=false;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 🧭 Selects the exact outstanding accepted-Post or payout action.
 pub fn accepted_post_stage(&self)->Result<WorksheetMetadataPostStage,ValueError>{use WorksheetMetadataPostStage::*;use semio_framework_value::retained_clone::OriginalConstructionAcceptStatus as Status;if let Some((kind,_))=self.payout_request{if self.payout_returning{return Ok(Finish)}let Some(action)=self.payout.as_ref()else{return Ok(Admission)};return Ok(match action.phase(){OriginalConstructionPhase::Fresh|OriginalConstructionPhase::GrantStarted=>Admission,OriginalConstructionPhase::GrantRefused=>GrantRefused,OriginalConstructionPhase::Granted if self.payout_progress.is_none()=>Effect,OriginalConstructionPhase::Granted if self.proof.is_none()=>Work,OriginalConstructionPhase::Granted|OriginalConstructionPhase::AcceptStarted=>Post,OriginalConstructionPhase::Settled=>match action.recorded_accept_status(){Some(Status::Refused)=>PayoutRefused,Some(Status::Accepted) if self.effect_refusal.is_some()=>EffectRefused,Some(Status::Accepted) if self.work_refusal.is_some()||self.work_refusal_extra.is_some()=>WorkRefused,Some(Status::Accepted) if kind==WorksheetMetadataPayout::Stage=>{match self.completion.as_ref(){Some(completion) if !completion.is_published()=>Publish,Some(completion) if completion.status()==Some(Status::Refused)=>OriginalRefused,Some(_) if !self.frame.transfer_ready()=>Reconcile,Some(_) if !self.accepted&&self.frame.resident_success_step().is_none()=>OriginalFailure,Some(_) if !self.accepted=>Authenticate,_=>Finish}},Some(Status::Accepted)=>Finish,None=>return Err(fault())}})}if let Some(completion)=self.completion.as_ref(){if !completion.is_published(){return Err(fault())}if completion.status()==Some(Status::Refused){return Ok(OriginalRefused)}if !self.frame.transfer_ready(){return Ok(Reconcile)}if !self.accepted&&self.frame.resident_success_step().is_none(){return Ok(OriginalFailure)}if !self.accepted{return Ok(Authenticate)}}if self.accepted&&self.frame.transfer_ready(){if self.completion.is_some(){Ok(SelectRetirement)}else{Ok(Complete)}}else{Err(fault())}}
 /// 📏 Quotes the selected concrete metadata completion action.
 pub fn accepted_post_demand(&self)->Result<(RetirementDemand,u64),ValueError>{use WorksheetMetadataPostStage::*;Ok(match self.accepted_post_stage()?{SelectRetirement=>(Self::payout_selection_demand(),1),Admission=>(self.payout_demand()?,u64::from(self.work.is_none())),Effect=>(self.payout_demand()?,1),Finish=>(Self::finish_payout_demand(),1),_ =>(RetirementDemand::default(),0)})}
 /// ⏭️ Advances one original accepted-Post action using the real decoder control and paid local effect.
 pub fn advance_accepted_post(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut NativeDecodeControl<'_>,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataPostStep,ValueError>{self.advance_accepted_post_on(receiver,control,effect)}
 fn advance_accepted_post_on<C:MetadataControl>(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut C,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataPostStep,ValueError>{use WorksheetMetadataPostStage::*;use WorksheetMetadataPostStep as Step;if self.source.is_none()||receiver.original_source()!=self.source||control.original_work_source_turn()?!=self.source||effect.work_source_turn()!=self.source{return Err(fault())}match self.accepted_post_stage()?{SelectRetirement=>match self.select_payout(WorksheetMetadataPayout::Retire,effect).result?{Some(progress)=>Ok(Step::Progress(progress)),None=>Ok(Step::Pending)},Admission=>Ok(match self.advance_payout_admission_on(control)?{WorksheetMetadataPayoutAdmission::Pending=>Step::Pending,WorksheetMetadataPayoutAdmission::Denied=>Step::Denied,WorksheetMetadataPayoutAdmission::Granted=>Step::Progress(Default::default()),WorksheetMetadataPayoutAdmission::Refused=>Step::GrantRefused}),Effect=>{self.perform_payout_on(control)?;Ok(Step::Progress(Default::default()))},Work=>Ok(if self.settle_payout_work_on(control)?{Step::Progress(Default::default())}else{Step::Pending}),Post=>Ok(match self.settle_payout_post_on(control)?{None=>Step::Pending,Some(semio_framework_value::retained_clone::OriginalConstructionAcceptStatus::Accepted)=>Step::Progress(Default::default()),Some(semio_framework_value::retained_clone::OriginalConstructionAcceptStatus::Refused)=>Step::PayoutRefused}),Publish=>Ok(if control.with_original_work_and_construction(|work,loan|self.publish_completion(loan,work))?{Step::Progress(Default::default())}else{Step::PayoutRefused}),Authenticate=>Ok(if control.with_original_work_and_construction(|work,loan|self.accept_completion(receiver,loan,work))?{Step::Progress(Default::default())}else{Step::Pending}),Reconcile=>{self.prepare_accepted_transfer_on(control)?;Ok(Step::Progress(Default::default()))},Finish=>match control.with_original_work_and_construction(|work,loan|Ok(self.finish_accepted_payout(loan,work,effect).result))??{Some(progress)=>Ok(Step::Progress(progress)),None=>Ok(Step::Pending)},OriginalRefused=>Ok(Step::OriginalRefused),OriginalFailure=>Ok(Step::OriginalFailure),GrantRefused=>Ok(Step::GrantRefused),EffectRefused=>Ok(Step::EffectRefused),WorkRefused=>Ok(Step::WorkRefused),PayoutRefused=>Ok(Step::PayoutRefused),Complete=>Ok(Step::Complete)}}
 /// 🪙 Lends the original payout, Work, performed receipt, partial result and proof slots.
 pub fn payout_parts(&mut self)->(&mut Option<OriginalConstructionAction>,&mut Option<OriginalWorkActionIdentity>,&mut Option<OriginalWorkPerformedReceipt>,&mut Option<OriginalWorkPartialOutcome>,&mut Option<OriginalWorkActionProof>){(&mut self.payout,&mut self.work,&mut self.performed,&mut self.partial,&mut self.proof)}
 /// 📦 Stages the same settled metadata Post into this owner's persistent completion slot.
 pub fn stage_completion(&mut self,loan:&OriginalConstructionLoan<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if effect.work_source_turn()!=self.source||self.binding.is_none(){return RetainedWorkOutcome{result:Err(fault()),work:0}}match self.payout.as_ref(){Some(payout)=>self.frame.stage_original_receipt_with_loan(loan,payout,&mut self.completion,effect),None=>RetainedWorkOutcome{result:Err(fault()),work:0}}}
 /// 📬 Publishes the exact completion under its retained payout and finished Work proof.
 pub fn publish_completion(&mut self,loan:&OriginalConstructionLoan<'_>,work:&OriginalWorkBorrow<'_>)->Result<bool,ValueError>{loan.publish_completion(self.completion.as_mut().ok_or_else(fault)?,self.payout.as_mut().ok_or_else(fault)?,work,self.proof.as_ref().ok_or_else(fault)?)}
 /// 📏 Quotes paid retirement of the exact published completion.
 pub fn completion_release_demand(&self)->Result<RetirementDemand,ValueError>{Ok(self.completion.as_ref().ok_or_else(fault)?.release_demand())}
 /// ♻️ Returns the published completion after the original frame has reconciled its Post.
 pub fn retire_completion(&mut self,loan:&mut OriginalConstructionLoan<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if !self.accepted||!self.frame.transfer_ready()||effect.work_source_turn()!=self.source{return RetainedWorkOutcome{result:Err(fault()),work:0}}match self.payout.as_ref(){Some(payout)=>loan.retire_completion(&mut self.completion,payout,effect),None=>RetainedWorkOutcome{result:Err(fault()),work:0}}}
 /// 🪪 Lends the real original completion for native publication, proof and paid retirement.
 pub fn completion_mut(&mut self)->&mut Option<OriginalConstructionCompletion>{&mut self.completion}
 /// 🛂 Authenticates the actual published accepted completion against the original finished Work.
 pub fn accept_completion(&mut self,receiver:&mut WorksheetCaptureReceiver,loan:&OriginalConstructionLoan<'_>,work:&OriginalWorkBorrow<'_>)->Result<bool,ValueError>{self.authenticate_completion(receiver,loan,work,false)}
 fn authenticate_completion(&mut self,receiver:&mut WorksheetCaptureReceiver,loan:&OriginalConstructionLoan<'_>,work:&OriginalWorkBorrow<'_>,failed:bool)->Result<bool,ValueError>{if self.accepted||receiver.original_source()!=self.source{return Err(fault())}let completion=self.completion.as_ref().ok_or_else(fault)?;let proof=self.frame.finished_work_proof().ok_or_else(fault)?;let Some(accepted)=OriginalConstructionAcceptedProof::authenticate(loan,completion,work,proof)? else{return Ok(false)};if receiver.metadata_post_pending(){if !receiver.metadata_accept_post(&accepted)?{return Err(fault())}}else if !matches!(self.frame.resident_success_step(),Some(RetainedCloneStep::Progress(_)))&&!(failed&&self.frame.transfer_ready()&&self.frame.resident_success_step().is_none()){return Err(fault())}self.accepted=true;Ok(true)}
 /// 🛑 Transfers the exact published refused completion into the capture actor under a separately funded effect.
 pub fn retain_refusal_into<'r>(&mut self,receiver:&mut WorksheetCaptureReceiver,loan:&OriginalConstructionLoan<'_>,work:&OriginalWorkBorrow<'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{if receiver.original_source()!=self.source||effect.work_source_turn()!=self.source{return Err(fault())}let proof=self.frame.finished_work_proof().ok_or_else(fault)?;receiver.metadata_refuse_into(loan,work,proof,&mut self.completion,effect,reply)}
 /// 📥 Reconciles the exact published refusal while the capture actor retains its owner.
 pub fn prepare_refused_transfer(&mut self,receiver:&WorksheetCaptureReceiver,control:&mut NativeDecodeControl<'_>)->Result<(),ValueError>{self.prepare_refused_transfer_on(receiver,control)}
 fn prepare_refused_transfer_on<C:MetadataControl>(&mut self,receiver:&WorksheetCaptureReceiver,control:&mut C)->Result<(),ValueError>{if control.original_work_source_turn()?!=self.source||receiver.original_source()!=self.source||receiver.metadata_post_pending(){return Err(fault())}let binding=self.binding.ok_or_else(fault)?;control.reconcile_refusal(&mut self.frame,receiver.metadata_published_refusal().ok_or_else(fault)?,binding)}
 /// 📥 Reconciles the same published completion before native frame retirement.
 pub fn prepare_accepted_transfer(&mut self,control:&mut NativeDecodeControl<'_>)->Result<(),ValueError>{self.prepare_accepted_transfer_on(control)}
 fn prepare_accepted_transfer_on<C:MetadataControl>(&mut self,control:&mut C)->Result<(),ValueError>{if control.original_work_source_turn()?!=self.source{return Err(fault())}let binding=self.binding.ok_or_else(fault)?;let completion=self.completion.as_ref().ok_or_else(fault)?;if !completion.is_published()||completion.status()!=Some(semio_framework_value::retained_clone::OriginalConstructionAcceptStatus::Accepted){return Err(fault())}control.reconcile(&mut self.frame,completion,binding)}
 /// 📏 Quotes the same successful native result and its resident completion marker.
 pub fn success_transfer_demand(&self)->Result<RetirementDemand,ValueError>{if self.action_retired||self.success.is_some(){return Err(fault())}let mut demand=self.frame.resident_success_ack_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(fault)?;Ok(demand)}
 /// 📤 Returns the exact native success while retiring its original frame and proof.
 pub fn transfer_success(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if !self.accepted||effect.work_source_turn()!=self.source{return Err(fault())}let demand=self.success_transfer_demand()?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(None)}let Some(mut progress)=self.frame.retire_resident_success_into(&mut self.success,effect)? else{return Ok(None)};self.action_retired=true;progress.copied_bytes=demand.copy_bytes;Ok(Some(progress))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 👁️ Lends the exact transferred native success until its paid return.
 pub fn success(&self)->Option<&RetainedCloneStep>{self.success.as_ref()}
 /// 📏 Quotes the consumed native success header.
 pub fn clear_success_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<RetainedCloneStep>>(),depth:1,..Default::default()}}
 /// ♻️ Returns the transferred Copy success under its original Work binding.
 pub fn clear_success(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.success.is_none()||effect.work_source_turn()!=self.source||self.binding.is_none_or(|binding|!binding.work().matches_effect(effect)){return Err(fault())}let demand=Self::clear_success_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.success=None;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 📏 Quotes transfer of the original settled native outcome into its resident slot.
 pub fn outcome_transfer_demand(&self)->Result<RetirementDemand,ValueError>{self.frame.transfer_demand()}
 /// 📤 Transfers the exact settled success or refusal without dropping its native causes.
 pub fn transfer_outcome_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{if effect.work_source_turn()!=self.source{return Err(fault())}self.frame.transfer_into(&mut self.outcome,effect,reply)}
 /// ♻️ Lends the retained outcome to its native controlled retirement owner.
 pub fn outcome_retirement(&mut self)->&mut Option<NativeReceivingEffectOutcome<ValueError>>{&mut self.outcome}
 /// 📏 Quotes transfer of the idle original metadata producer.
 pub fn producer_transfer_demand()->Result<RetirementDemand,ValueError>{OriginalEffectAuthority::<MetadataProducer>::producer_transfer_demand()}
 /// 📤 Transfers the same producer only after its receiving frame has retired.
 pub fn transfer_producer(&mut self,receiver:&mut WorksheetCaptureReceiver,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if (!self.accepted&&receiver.metadata_post_pending())||!self.frame.has_no_retained_custody()||effect.work_source_turn()!=self.source{return RetainedWorkOutcome{result:Err(fault()),work:0}}let context=MetadataContext{failure:None,receiver,binding:None,refusal:None};OriginalEffectAuthority::transfer_producer(&mut self.authority,&context,&mut self.producer,effect)}
 /// 📏 Quotes return of the idle producer and its original selection headers.
 pub fn release_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<MetadataProducer>>()+size_of::<Option<OriginalSourceTurnIdentity>>()+size_of::<Option<(WorksheetCaptureMetadata,RetirementDemand)>>()+2*size_of::<bool>()+size_of::<Option<NativeReceivingConstructionBinding>>(),depth:1,..Default::default()}}
 /// ♻️ Returns the metadata owner only after its Post, Work and completion have all closed.
 pub fn release(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.producer.is_none()||self.authority.is_some()||!self.frame.has_no_retained_custody()||self.success.is_some()||self.outcome.is_some()||self.completion.is_some()||self.payout_refusal.is_some()||self.retry.is_some()||self.retry_next.is_some()||self.payout.is_some()||self.payout_request.is_some()||self.grant_refusal.is_some()||self.work.is_some()||self.performed.is_some()||self.claim.is_some()||self.actual.is_some()||self.marker.is_some()||self.payout_progress.is_some()||self.payout_completed.is_some()||self.effect_refusal.is_some()||self.work_refusal.is_some()||self.work_refusal_extra.is_some()||self.partial_settled||self.payout_returning||self.partial.is_some()||self.proof.is_some()||effect.work_source_turn()!=self.source{return Err(fault())}let demand=Self::release_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.producer=None;self.request=None;self.source=None;self.binding=None;self.accepted=false;self.action_retired=false;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// ✅ Reports release of every original metadata and payout owner.
 pub fn terminal_is_empty(&self)->bool{self.source.is_none()&&self.request.is_none()&&self.authority.is_none()&&self.producer.is_none()&&self.frame.has_no_retained_custody()&&self.success.is_none()&&!self.action_retired&&self.outcome.is_none()&&self.binding.is_none()&&self.completion.is_none()&&self.payout_refusal.is_none()&&self.retry.is_none()&&self.retry_next.is_none()&&self.payout.is_none()&&self.payout_request.is_none()&&self.grant_refusal.is_none()&&self.work.is_none()&&self.performed.is_none()&&self.claim.is_none()&&self.actual.is_none()&&self.marker.is_none()&&self.payout_progress.is_none()&&self.payout_completed.is_none()&&self.effect_refusal.is_none()&&self.work_refusal.is_none()&&self.work_refusal_extra.is_none()&&!self.partial_settled&&!self.payout_returning&&self.partial.is_none()&&self.proof.is_none()&&!self.accepted}
}

/// 🧭 Selects one ordered metadata action, proof, payout or owner return.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetMetadataDriveStage{Birth,Action,BindReceipt,SelectPayout,Post(WorksheetMetadataPostStage),TransferSuccess,ClearSuccess,TransferProducer,Release,Failure,Complete}
/// 🚦 Reports a concrete metadata driver turn without mixing local and decoder Work.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetMetadataDriveStatus{Pending,Denied,Progress,Refused,Complete}
/// 🧾 Keeps actual caller effect Work and decoder Work independently visible.
#[derive(Clone,Copy,Debug)]
pub struct WorksheetMetadataDriveStep{pub status:WorksheetMetadataDriveStatus,pub local_work:u128,pub native_work:u128,pub progress:RetainedCloneProgress}
/// 🧳 Owns the complete successful metadata action from paid birth through paid return.
#[derive(Default)]
pub struct WorksheetMetadataDrive{owner:WorksheetCaptureMetadataAction,source:Option<OriginalSourceTurnIdentity>,work_binding:Option<OriginalWorkBindingIdentity>,operation:Option<WorksheetCaptureMetadata>,started:bool,done:bool}
impl WorksheetMetadataDrive{
 /// 📏 Quotes construction of the selected metadata owner and driver headers.
 pub fn birth_demand()->RetirementDemand{let mut demand=WorksheetCaptureMetadataAction::birth_demand();demand.copy_bytes+=size_of::<Option<OriginalSourceTurnIdentity>>()+size_of::<Option<WorksheetCaptureMetadata>>()+size_of::<Option<OriginalWorkBindingIdentity>>()+2*size_of::<bool>();demand}
 /// 🪪 Reports the operation frozen at paid driver birth through final return.
 pub fn selected_operation(&self)->Option<WorksheetCaptureMetadata>{self.operation}
 /// ✅ Reports whether the driver has returned every original owner and marker.
 pub fn terminal_is_empty(&self)->bool{self.owner.terminal_is_empty()&&self.source.is_none()&&self.work_binding.is_none()&&self.operation.is_none()&&!self.started&&!self.done}
 /// 👁️ Lends the exact owner for explicit refusal publication and cancellation routes.
 pub fn owner_mut(&mut self)->&mut WorksheetCaptureMetadataAction{&mut self.owner}
 /// 🧭 Selects the first unfinished actual metadata owner.
 pub fn stage(&self)->Result<WorksheetMetadataDriveStage,ValueError>{use WorksheetMetadataDriveStage::*;if self.done{return Ok(Complete)}if !self.started{return Ok(Birth)}let owner=&self.owner;if owner.action_retired{if owner.success.is_some(){return Ok(ClearSuccess)}if owner.authority.is_some(){return Ok(TransferProducer)}if owner.producer.is_some(){return Ok(Release)}return Err(fault())}if owner.binding.is_none(){if owner.frame.settled_receipt_binding().is_some(){return Ok(BindReceipt)}if owner.frame.transfer_ready(){return Ok(Failure)}return Ok(Action)}if owner.payout_request.is_none()&&!owner.accepted&&owner.completion.is_none()&&owner.payout_refusal.is_none()&&owner.retry.is_none()&&owner.retry_next.is_none(){return Ok(SelectPayout)}match owner.accepted_post_stage(){Ok(WorksheetMetadataPostStage::Complete)=>Ok(TransferSuccess),Ok(stage)=>Ok(Post(stage)),Err(error)=>Err(error)}}
 /// 📏 Quotes the selected concrete metadata driver turn.
 pub fn demand(&self)->Result<(RetirementDemand,u64),ValueError>{use WorksheetMetadataDriveStage::*;Ok(match self.stage()?{Birth=>(Self::birth_demand(),2),Action=>self.owner.demand()?,BindReceipt=>(WorksheetCaptureMetadataAction::retain_binding_demand(),1),SelectPayout=>(WorksheetCaptureMetadataAction::payout_selection_demand(),1),Post(_)=>self.owner.accepted_post_demand()?,TransferSuccess=>(self.owner.success_transfer_demand()?,1),ClearSuccess=>(WorksheetCaptureMetadataAction::clear_success_demand(),1),TransferProducer=>(WorksheetCaptureMetadataAction::producer_transfer_demand()?,1),Release=>{let mut demand=WorksheetCaptureMetadataAction::release_demand();demand.copy_bytes+=2*size_of::<bool>();(demand,2)},Failure|Complete=>(RetirementDemand::default(),0)})}
 /// ⏭️ Advances one selected action with its original decoder and separately funded effect.
 pub fn advance(&mut self,operation:WorksheetCaptureMetadata,receiver:&mut WorksheetCaptureReceiver,control:&mut NativeDecodeControl<'_>,maximum:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.advance_on(operation,receiver,control,maximum,effect)}
 fn advance_on<C:MetadataControl>(&mut self,operation:WorksheetCaptureMetadata,receiver:&mut WorksheetCaptureReceiver,control:&mut C,maximum:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{use WorksheetMetadataDriveStage::*;use WorksheetMetadataDriveStatus as Status;let stage=self.stage()?;if stage==Complete{return Ok(WorksheetMetadataDriveStep{status:Status::Complete,local_work:0,native_work:0,progress:Default::default()})}let(demand,work)=self.demand()?;if work>maximum||!retained_clone_grant_admits(effect.grant(),demand){return Ok(WorksheetMetadataDriveStep{status:Status::Denied,local_work:0,native_work:0,progress:Default::default()})}if self.started&&(self.operation!=Some(operation)||self.owner.request.is_none_or(|request|request.0!=operation)||receiver.original_source()!=self.source||control.original_work_source_turn()?!=self.source||effect.work_source_turn()!=self.source||self.work_binding.is_none_or(|binding|!binding.matches_effect(effect))){return Err(fault())}let local_before=effect.performed_work();let native_before=control.actual_work();let mut reported=None;let mut progress=RetainedCloneProgress::default();let status=match stage{Birth=>{if self.source.is_some()||self.done||effect.work_source_turn()!=receiver.original_source(){return Err(fault())}if effect.remaining_work_units()?<2||!effect.performed(1)?{Status::Pending}else{match self.owner.begin(receiver,operation,effect).result?{Some(mut child)=>{child.copied_bytes=demand.copy_bytes;progress=child;self.source=receiver.original_source();self.work_binding=Some(OriginalWorkBindingIdentity::from_effect(effect));self.operation=Some(operation);self.started=true;Status::Progress},None=>Status::Pending}}},Action=>match self.owner.advance_on(receiver,control)?{NativeReceivingEffectState::Pending{work}=>{reported=Some(work);Status::Pending},NativeReceivingEffectState::Ready{work}=>{reported=Some(work);Status::Progress}},BindReceipt=>match self.owner.retain_binding(effect).result?{Some(p)=>{progress=p;Status::Progress},None=>Status::Pending},SelectPayout=>match self.owner.select_payout(WorksheetMetadataPayout::Stage,effect).result?{Some(p)=>{progress=p;Status::Progress},None=>Status::Pending},Post(_)=>match self.owner.advance_accepted_post_on(receiver,control,effect)?{WorksheetMetadataPostStep::Pending=>Status::Pending,WorksheetMetadataPostStep::Denied=>Status::Denied,WorksheetMetadataPostStep::Progress(p)=>{progress=p;Status::Progress},WorksheetMetadataPostStep::OriginalRefused|WorksheetMetadataPostStep::OriginalFailure|WorksheetMetadataPostStep::GrantRefused|WorksheetMetadataPostStep::EffectRefused|WorksheetMetadataPostStep::WorkRefused|WorksheetMetadataPostStep::PayoutRefused=>Status::Refused,WorksheetMetadataPostStep::Complete=>Status::Progress},TransferSuccess=>match self.owner.transfer_success(effect).result?{Some(p)=>{progress=p;Status::Progress},None=>Status::Pending},ClearSuccess=>match self.owner.clear_success(effect).result?{Some(p)=>{progress=p;Status::Progress},None=>Status::Pending},TransferProducer=>match self.owner.transfer_producer(receiver,effect).result?{Some(p)=>{progress=p;Status::Progress},None=>Status::Pending},Release=>{if effect.remaining_work_units()?<2||!effect.performed(1)?{Status::Pending}else{match self.owner.release(effect).result?{Some(mut p)=>{p.copied_bytes=demand.copy_bytes;progress=p;self.started=false;self.done=true;Status::Progress},None=>Status::Pending}}},Failure=>Status::Refused,Complete=>Status::Complete};let native_work=reported.unwrap_or_else(||control.actual_work().saturating_sub(native_before));Ok(WorksheetMetadataDriveStep{status,local_work:effect.performed_work()-local_before,native_work,progress})}
 /// 🧭 Selects a decoder-only turn that must run outside any resident caller Work action.
 pub fn control_selected(&self)->Result<bool,ValueError>{use WorksheetMetadataDriveStage as D;use WorksheetMetadataPostStage as P;Ok(matches!(self.stage()?,D::Action|D::Post(P::Admission|P::Effect|P::Work|P::Post|P::Publish|P::Authenticate|P::Reconcile|P::OriginalRefused|P::OriginalFailure|P::GrantRefused|P::EffectRefused|P::WorkRefused|P::PayoutRefused|P::Complete)))}
 /// ⏭ Drives the exact resident native action without reserving a second enclosing Work action.
 pub fn advance_control(&mut self,operation:WorksheetCaptureMetadata,receiver:&mut WorksheetCaptureReceiver,control:&mut NativeDecodeControl<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.advance_control_on(operation,receiver,control)}
 fn advance_control_on<C:MetadataControl>(&mut self,operation:WorksheetCaptureMetadata,receiver:&mut WorksheetCaptureReceiver,control:&mut C)->Result<WorksheetMetadataDriveStep,ValueError>{
  use WorksheetMetadataDriveStage as D;use WorksheetMetadataPostStage as P;use WorksheetMetadataDriveStatus as S;
  if !self.control_selected()?||!self.started||self.operation!=Some(operation)||self.owner.request.is_none_or(|request|request.0!=operation)||receiver.original_source()!=self.source||control.original_work_source_turn()?!=self.source{return Err(fault())}
  let binding=control.with_original_work_and_construction(|work,_|work.binding_identity())?;if Some(binding)!=self.work_binding{return Err(fault())}
  let before=control.actual_work();let mut reported=None;let status=match self.stage()?{
   D::Action=>match self.owner.advance_on(receiver,control)?{NativeReceivingEffectState::Pending{work}=>{reported=Some(work);S::Pending},NativeReceivingEffectState::Ready{work}=>{reported=Some(work);S::Progress}},
   D::Post(P::Admission)=>match self.owner.advance_payout_admission_on(control)?{WorksheetMetadataPayoutAdmission::Pending=>S::Pending,WorksheetMetadataPayoutAdmission::Denied=>S::Denied,WorksheetMetadataPayoutAdmission::Granted=>S::Progress,WorksheetMetadataPayoutAdmission::Refused=>S::Refused},
   D::Post(P::Effect)=>{self.owner.perform_payout_on(control)?;S::Progress},
   D::Post(P::Work)=>if self.owner.settle_payout_work_on(control)?{S::Progress}else{S::Pending},
   D::Post(P::Post)=>match self.owner.settle_payout_post_on(control)?{None=>S::Pending,Some(semio_framework_value::retained_clone::OriginalConstructionAcceptStatus::Accepted)=>S::Progress,Some(semio_framework_value::retained_clone::OriginalConstructionAcceptStatus::Refused)=>S::Refused},
   D::Post(P::Publish)=>if control.with_original_work_and_construction(|work,loan|self.owner.publish_completion(loan,work))?{S::Progress}else{S::Refused},
   D::Post(P::Authenticate)=>if control.with_original_work_and_construction(|work,loan|self.owner.accept_completion(receiver,loan,work))?{S::Progress}else{S::Pending},
   D::Post(P::Reconcile)=>{self.owner.prepare_accepted_transfer_on(control)?;S::Progress},
   D::Post(P::OriginalRefused|P::OriginalFailure|P::GrantRefused|P::EffectRefused|P::WorkRefused|P::PayoutRefused)=>S::Refused,
   D::Post(P::Complete)=>S::Progress,_=>return Err(fault()),
  };Ok(WorksheetMetadataDriveStep{status,local_work:0,native_work:reported.unwrap_or_else(||control.actual_work().saturating_sub(before)),progress:Default::default()})
 }
 /// 📏 Quotes the completed driver header return.
 pub fn finish_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<OriginalSourceTurnIdentity>>()+size_of::<Option<WorksheetCaptureMetadata>>()+size_of::<Option<OriginalWorkBindingIdentity>>()+size_of::<bool>(),depth:1,..Default::default()}}
 /// ♻️ Returns the completed driver under its original Source.
 pub fn finish(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if !self.done||self.started||!self.owner.terminal_is_empty()||effect.work_source_turn()!=self.source||self.work_binding.is_none_or(|binding|!binding.matches_effect(effect)){return Err(fault())}let demand=Self::finish_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.source=None;self.work_binding=None;self.operation=None;self.done=false;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}

 /// 📏 Quotes return of the metadata producer before any native action owns it.
 pub fn cancel_unstarted_quote(&self)->Result<(RetirementDemand,u64),ValueError>{
  if self.done{return Ok((Self::finish_demand(),1))}
  if !self.started||!self.owner.frame.has_no_retained_custody()||self.owner.binding.is_some(){return Err(fault())}
  if self.owner.producer.is_some(){
   let mut demand=WorksheetCaptureMetadataAction::release_demand();
   demand.copy_bytes+=2*size_of::<bool>();
   return Ok((demand,2))
  }
  if self.owner.authority.as_ref().is_none_or(OriginalEffectAuthority::has_pending_action){return Err(fault())}
  Ok((WorksheetCaptureMetadataAction::producer_transfer_demand()?,1))
 }
 /// 🪃 Returns the exact idle metadata producer and then its paid driver headers.
 pub fn cancel_unstarted(&mut self,receiver:&mut WorksheetCaptureReceiver,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
  let before=effect.performed_work();
  let result=(||{
   let(demand,work)=self.cancel_unstarted_quote()?;
   if receiver.original_source()!=self.source||!self.work_binding.is_some_and(|binding|binding.matches_effect(effect)){return Err(fault())}
   if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None)}
   if self.done{return self.finish(effect).result}
   if self.owner.producer.is_none(){return self.owner.transfer_producer(receiver,effect).result}
   if !effect.performed(1)?{return Ok(None)}
   let Some(mut progress)=self.owner.release(effect).result? else{return Ok(None)};
   self.started=false;
   self.done=true;
   progress.copied_bytes=demand.copy_bytes;
   Ok(Some(progress))
  })();
  RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
}

/// 🚦 Selects cancellation without abandoning a resident native receipt.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorksheetMetadataCancelStage{Unstarted,Local,Control,Refusal,Complete}
impl WorksheetMetadataDrive{
 /// 🧭 Selects the next safe recovery action from the original owner.
 pub fn cancel_recovery_stage(&self)->Result<WorksheetMetadataCancelStage,ValueError>{
  use WorksheetMetadataCancelStage as C;use WorksheetMetadataDriveStage as D;use WorksheetMetadataPostStage as P;
  if self.terminal_is_empty(){return Ok(C::Complete)}
  if self.done{return Ok(C::Unstarted)}
  if !self.started{return Err(fault())}
  if self.owner.grant_refusal.is_some(){return Ok(if self.owner.payout.is_some()||self.owner.work.is_some(){C::Control}else{C::Local})}
  if self.owner.accepted_payout_failure().is_some(){return Ok(C::Local)}
  if self.owner.binding.is_none()&&self.owner.frame.has_no_retained_custody()&&(self.owner.producer.is_some()||self.owner.authority.as_ref().is_some_and(|authority|!authority.has_pending_action())){return Ok(C::Unstarted)}
  if matches!(self.stage()?,D::Failure|D::Post(P::OriginalRefused|P::GrantRefused|P::EffectRefused|P::WorkRefused|P::PayoutRefused)){return Ok(C::Refusal)}
  if self.control_selected()?{Ok(C::Control)}else{Ok(C::Local)}
 }
 /// 📏 Quotes the exact local action or unstarted-owner return; native turns have separate authority.
 pub fn cancel_recovery_quote(&self)->Result<Option<(RetirementDemand,u64)>,ValueError>{if let Some((kind,refusal))=self.owner.accepted_payout_failure(){
   let demand=match kind{WorksheetAcceptedPayoutFailure::Effect=>self.owner.frame.payout_effect_refusal_demand(refusal),WorksheetAcceptedPayoutFailure::Work=>self.owner.frame.payout_work_refusal_demand(refusal)};
   return Ok(Some((demand,1)))
  }use WorksheetMetadataCancelStage as C;match self.cancel_recovery_stage()?{C::Unstarted=>self.cancel_unstarted_quote().map(Some),C::Local if self.owner.grant_refusal.is_some()=>Ok(Some((self.owner.retain_refused_grant_demand()?,2))),C::Local=>self.demand().map(Some),C::Complete=>Ok(Some((RetirementDemand::default(),0))),C::Control|C::Refusal=>Ok(None)}}
 /// ⏭ Drains one paid metadata phase without substituting its original owner.
 pub fn cancel_recovery_local(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut NativeDecodeControl<'_>,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.cancel_recovery_local_on(receiver,control,effect)}
 /// ♻ Drains the same local metadata phase through its narrow original retirement loan.
 pub fn cancel_recovery_local_retirement(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut NativeRetirementDecodeControl<'_, '_>,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.cancel_recovery_local_on(receiver,control,effect)}
 fn cancel_recovery_local_on<C:MetadataControl>(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut C,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{
  use WorksheetMetadataCancelStage as C;use WorksheetMetadataDriveStatus as S;match self.cancel_recovery_stage()?{
   C::Unstarted=>{let turn=self.cancel_unstarted(receiver,effect);let progress=turn.result?;Ok(WorksheetMetadataDriveStep{status:if progress.is_some(){S::Progress}else{S::Pending},local_work:turn.work,native_work:0,progress:progress.unwrap_or_default()})},
   C::Local if self.owner.grant_refusal.is_some()||self.owner.accepted_payout_failure().is_some()=>{
    if receiver.original_source()!=self.source||!self.work_binding.is_some_and(|binding|binding.matches_effect(effect)){return Err(fault())}
    let before=effect.performed_work();
    let progress=if self.owner.grant_refusal.is_some(){self.owner.retain_refused_grant(effect)?}else{self.owner.retain_accepted_payout_failure(effect)?};
    Ok(WorksheetMetadataDriveStep{status:if progress.is_some(){S::Progress}else{S::Pending},local_work:effect.performed_work()-before,native_work:0,progress:progress.unwrap_or_default()})
   }
   C::Local=>{let operation=self.operation.ok_or_else(fault)?;let(_,work)=self.demand()?;self.advance_on(operation,receiver,control,work,effect)},
   C::Complete=>Ok(WorksheetMetadataDriveStep{status:S::Complete,local_work:0,native_work:0,progress:Default::default()}),C::Control|C::Refusal=>Err(fault()),
  }
 }
 /// 📦 Prices transfer only once the failed action has no outstanding Post or payout.
 pub fn failure_transfer_quote(&self)->Result<Option<(RetirementDemand,u64)>,ValueError>{
  let posted=self.owner.accepted&&self.owner.payout_request.is_none()&&self.owner.completion.is_none()&&self.owner.frame.transfer_ready()&&self.owner.frame.resident_success_step().is_none();
  if !posted&&!matches!(self.stage()?,WorksheetMetadataDriveStage::Failure){return Ok(None)}
  let mut demand=self.owner.frame.transfer_demand()?;
  if posted{demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<bool>()).ok_or_else(fault)?;}
  Ok(Some((demand,if posted{2}else{1})))
 }
 /// 📮 Returns the original failure outcome and leaves the idle producer for paid cancellation.
 pub fn transfer_failure(&mut self,receiver:&WorksheetCaptureReceiver,output:&mut Option<NativeReceivingEffectOutcome<ValueError>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
  let before=effect.performed_work();
  let result=(||{
   let(demand,work)=self.failure_transfer_quote()?.ok_or_else(fault)?;
   if output.is_some()||receiver.metadata_post_pending()||receiver.original_source()!=self.source||!self.work_binding.is_some_and(|binding|binding.matches_effect(effect)){return Err(fault())}
   if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None)}
   let mut reply=None;
   drop(self.owner.frame.transfer_into::<ValueError>(output,effect,OriginalEffectReply::borrow(&mut reply)?)?);
   match reply.ok_or_else(fault)??{
    RetainedCloneStep::Progress(_)=>Ok(None),
    RetainedCloneStep::Complete(mut progress)=>{
     if work==2{
      if !effect.performed(1)?{return Err(fault())}
      self.owner.action_retired=true;
      progress.copied_bytes=demand.copy_bytes;
     }
     Ok(Some(progress))
    }
   }
  })();
  RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 /// 📏 Quotes the currently selected native recovery without creating a new owner.
 pub fn cancel_recovery_native_demand(&self)->Result<Option<RetirementDemand>,ValueError>{if self.cancel_recovery_stage()?==WorksheetMetadataCancelStage::Control{Ok(Some(self.demand()?.0))}else{Ok(None)}}
 /// 🛟 Recovers the same native metadata turn through its original retirement capability.
 pub fn cancel_recovery_retirement(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.cancel_recovery_control_on(receiver,control)}
 fn cancel_recovery_control_on<C:MetadataControl>(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut C)->Result<WorksheetMetadataDriveStep,ValueError>{
  if self.cancel_recovery_stage()?!=WorksheetMetadataCancelStage::Control{return Err(fault())}
  if self.owner.grant_refusal.is_some(){
   if receiver.original_source()!=self.source{return Err(fault())}
   control.with_original_work_and_construction(|work,loan|{
    if Some(work.binding_identity()?)!=self.work_binding{return Err(fault())}
    self.owner.finish_refused_grant(loan,work)
   })?;
   return Ok(WorksheetMetadataDriveStep{status:WorksheetMetadataDriveStatus::Progress,local_work:0,native_work:0,progress:Default::default()})
  }
  if self.stage()?==WorksheetMetadataDriveStage::Post(WorksheetMetadataPostStage::OriginalFailure){
   let settled=control.with_original_work_and_construction(|work,loan|{
    if Some(work.binding_identity()?)!=self.work_binding{return Err(fault())}
    self.owner.authenticate_completion(receiver,loan,work,true)
   })?;
   return Ok(WorksheetMetadataDriveStep{status:if settled{WorksheetMetadataDriveStatus::Progress}else{WorksheetMetadataDriveStatus::Pending},local_work:0,native_work:0,progress:Default::default()})
  }
  self.advance_control_on(self.operation.ok_or_else(fault)?,receiver,control)
 }
 /// ⏭ Recovers the original native action while no caller Work action is resident.
 pub fn cancel_recovery_control(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut NativeDecodeControl<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.cancel_recovery_control_on(receiver,control)}
}

/// 🛑 Owns one exact published-refusal handoff through its separately accepted native Post.
#[derive(Default)]
pub struct WorksheetMetadataRefusalDrive{inner:WorksheetMetadataDrive}
impl WorksheetMetadataRefusalDrive{
 /// 🧭 Selects the same resident action, payout and owner-return frontier.
 pub fn stage(&self)->Result<WorksheetMetadataDriveStage,ValueError>{self.inner.stage()}
 /// 📏 Quotes the selected original refusal handoff turn.
 pub fn demand(&self)->Result<(RetirementDemand,u64),ValueError>{self.inner.demand()}
 /// 👁️ Lends the exact owner if the handoff's own Post refuses.
 pub fn owner_mut(&mut self)->&mut WorksheetCaptureMetadataAction{self.inner.owner_mut()}
 /// ✅ Reports return of every handoff owner and marker.
 pub fn terminal_is_empty(&self)->bool{self.inner.terminal_is_empty()}
 /// ⏭️ Drives the refusal move under its real native action and separately accepted Post.
 pub fn advance(&mut self,receiver:&mut WorksheetCaptureReceiver,original:&mut WorksheetCaptureMetadataAction,control:&mut NativeDecodeControl<'_>,maximum:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.advance_on(receiver,original,control,maximum,effect)}
 fn advance_on<C:MetadataControl>(&mut self,receiver:&mut WorksheetCaptureReceiver,original:&mut WorksheetCaptureMetadataAction,control:&mut C,maximum:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{use WorksheetMetadataDriveStage::*;use WorksheetMetadataDriveStatus as Status;let stage=self.inner.stage()?;if !matches!(stage,Birth|Action){return self.inner.advance_on(WorksheetCaptureMetadata::Bind,receiver,control,maximum,effect)}let(demand,work)=self.inner.demand()?;if work>maximum||!retained_clone_grant_admits(effect.grant(),demand){return Ok(WorksheetMetadataDriveStep{status:Status::Denied,local_work:0,native_work:0,progress:Default::default()})}let local_before=effect.performed_work();let native_before=control.actual_work();let mut reported=None;let mut progress=RetainedCloneProgress::default();let status=match stage{Birth=>{if self.inner.source.is_some()||self.inner.done||effect.work_source_turn()!=receiver.original_source(){return Err(fault())}if effect.remaining_work_units()?<2||!effect.performed(1)?{Status::Pending}else{match self.inner.owner.begin_refusal(receiver,original,effect).result?{Some(mut child)=>{child.copied_bytes=demand.copy_bytes;progress=child;self.inner.source=receiver.original_source();self.inner.work_binding=Some(OriginalWorkBindingIdentity::from_effect(effect));self.inner.operation=Some(WorksheetCaptureMetadata::Bind);self.inner.started=true;Status::Progress},None=>Status::Pending}}},Action=>{if !self.inner.started||self.inner.source!=receiver.original_source()||self.inner.source!=original.source||control.original_work_source_turn()?!=self.inner.source||effect.work_source_turn()!=self.inner.source{return Err(fault())}match self.inner.owner.advance_refusal_on(receiver,original,control)?{NativeReceivingEffectState::Pending{work}=>{reported=Some(work);Status::Pending},NativeReceivingEffectState::Ready{work}=>{reported=Some(work);Status::Progress}}},_=>return Err(fault())};Ok(WorksheetMetadataDriveStep{status,local_work:effect.performed_work()-local_before,native_work:reported.unwrap_or_else(||control.actual_work().saturating_sub(native_before)),progress})}
 /// 🧭 Selects an original native action or its decoder-only completion phase.
 pub fn control_selected(&self)->Result<bool,ValueError>{self.inner.control_selected()}
 /// ⏭ Resumes the same refusal producer without an enclosing local Work action.
 pub fn advance_control(&mut self,receiver:&mut WorksheetCaptureReceiver,original:&mut WorksheetCaptureMetadataAction,control:&mut NativeDecodeControl<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.advance_control_on(receiver,original,control)}
 fn advance_control_on<C:MetadataControl>(&mut self,receiver:&mut WorksheetCaptureReceiver,original:&mut WorksheetCaptureMetadataAction,control:&mut C)->Result<WorksheetMetadataDriveStep,ValueError>{
  use WorksheetMetadataDriveStatus as S;if self.inner.stage()?!=WorksheetMetadataDriveStage::Action{return self.inner.advance_control_on(WorksheetCaptureMetadata::Bind,receiver,control)}
  if !self.inner.started||self.inner.source!=receiver.original_source()||self.inner.source!=original.source||control.original_work_source_turn()?!=self.inner.source{return Err(fault())}
  let binding=control.with_original_work_and_construction(|work,_|work.binding_identity())?;if Some(binding)!=self.inner.work_binding{return Err(fault())}
  let turn=self.inner.owner.advance_refusal_on(receiver,original,control)?;let(status,native_work)=match turn{NativeReceivingEffectState::Pending{work}=>(S::Pending,work),NativeReceivingEffectState::Ready{work}=>(S::Progress,work)};
  Ok(WorksheetMetadataDriveStep{status,local_work:0,native_work,progress:Default::default()})
 }
 /// 📏 Quotes returning a refusal producer before its native handoff starts.
 pub fn cancel_unstarted_transfer_demand()->Result<RetirementDemand,ValueError>{WorksheetCaptureMetadataAction::producer_transfer_demand()}
 /// 🛑 Returns an unstarted producer while leaving the original refused Post untouched.
 pub fn cancel_unstarted_transfer(&mut self,receiver:&mut WorksheetCaptureReceiver,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let owner=&mut self.inner.owner;if !self.inner.started||self.inner.done||receiver.original_source()!=self.inner.source||effect.work_source_turn()!=self.inner.source||!owner.frame.has_no_retained_custody()||owner.authority.as_ref().is_none_or(|authority|authority.has_pending_action()||!authority.inspect(|producer|producer.refusal)){return RetainedWorkOutcome{result:Err(fault()),work:0}}let context=MetadataContext{failure:None,receiver,binding:None,refusal:None};OriginalEffectAuthority::transfer_producer(&mut owner.authority,&context,&mut owner.producer,effect)}
 /// 📏 Quotes release of the returned unstarted producer and driver marker.
 pub fn cancel_unstarted_release_demand()->RetirementDemand{let mut demand=WorksheetCaptureMetadataAction::release_demand();demand.copy_bytes+=2*size_of::<bool>();demand}
 /// ♻️ Returns the canceled driver without changing the original actor Post.
 pub fn cancel_unstarted_release(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if !self.inner.started||self.inner.done||effect.work_source_turn()!=self.inner.source||self.inner.owner.producer.is_none()||!self.inner.owner.frame.has_no_retained_custody(){return Err(fault())}let demand=Self::cancel_unstarted_release_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2||!effect.performed(1)?{return Ok(None)}let Some(mut progress)=self.inner.owner.release(effect).result? else{return Ok(None)};self.inner.started=false;self.inner.done=true;progress.copied_bytes=demand.copy_bytes;Ok(Some(progress))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 📏 Quotes return of the completed refusal handoff driver.
 pub fn finish_demand()->RetirementDemand{WorksheetMetadataDrive::finish_demand()}
 /// ♻️ Returns the completed handoff driver under its original Source.
 pub fn finish(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{self.inner.finish(effect)}
}

/// ♻️ Owns actor failure retirement through its separately accepted native Post.
#[derive(Default)]
pub struct WorksheetActorFailureDrive{inner:WorksheetMetadataDrive}
impl WorksheetActorFailureDrive{
 /// 🧭 Selects the same resident action, payout and owner-return frontier.
 pub fn stage(&self)->Result<WorksheetMetadataDriveStage,ValueError>{self.inner.stage()}
 /// 📏 Quotes the selected original refusal handoff turn.
 pub fn demand(&self)->Result<(RetirementDemand,u64),ValueError>{self.inner.demand()}
 /// 👁️ Lends the exact owner if the handoff's own Post refuses.
 pub fn owner_mut(&mut self)->&mut WorksheetCaptureMetadataAction{self.inner.owner_mut()}
 /// ✅ Reports return of every handoff owner and marker.
 pub fn terminal_is_empty(&self)->bool{self.inner.terminal_is_empty()}
 /// ⏭️ Drives the refusal move under its real native action and separately accepted Post.
 pub fn advance(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut NativeDecodeControl<'_>,maximum:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.advance_on(receiver,control,maximum,effect)}
 fn advance_on<C:MetadataControl>(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut C,maximum:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{use WorksheetMetadataDriveStage::*;use WorksheetMetadataDriveStatus as Status;let stage=self.inner.stage()?;if !matches!(stage,Birth|Action){return self.inner.advance_on(WorksheetCaptureMetadata::Bind,receiver,control,maximum,effect)}let(demand,work)=self.inner.demand()?;if work>maximum||!retained_clone_grant_admits(effect.grant(),demand){return Ok(WorksheetMetadataDriveStep{status:Status::Denied,local_work:0,native_work:0,progress:Default::default()})}let local_before=effect.performed_work();let native_before=control.actual_work();let mut reported=None;let mut progress=RetainedCloneProgress::default();let status=match stage{Birth=>{if self.inner.source.is_some()||self.inner.done||effect.work_source_turn()!=receiver.original_source(){return Err(fault())}if effect.remaining_work_units()?<2||!effect.performed(1)?{Status::Pending}else{match self.inner.owner.begin_actor_failure(receiver,effect).result?{Some(mut child)=>{child.copied_bytes=demand.copy_bytes;progress=child;self.inner.source=receiver.original_source();self.inner.work_binding=Some(OriginalWorkBindingIdentity::from_effect(effect));self.inner.operation=Some(WorksheetCaptureMetadata::Bind);self.inner.started=true;Status::Progress},None=>Status::Pending}}},Action=>{if !self.inner.started||self.inner.source!=receiver.original_source()||control.original_work_source_turn()?!=self.inner.source||effect.work_source_turn()!=self.inner.source{return Err(fault())}match self.inner.owner.advance_actor_failure_on(receiver,control)?{NativeReceivingEffectState::Pending{work}=>{reported=Some(work);Status::Pending},NativeReceivingEffectState::Ready{work}=>{reported=Some(work);Status::Progress}}},_=>return Err(fault())};Ok(WorksheetMetadataDriveStep{status,local_work:effect.performed_work()-local_before,native_work:reported.unwrap_or_else(||control.actual_work().saturating_sub(native_before)),progress})}
 /// 🧭 Selects an original native action or its decoder-only completion phase.
 pub fn control_selected(&self)->Result<bool,ValueError>{self.inner.control_selected()}
 /// ⏭ Resumes the same actor-failure producer without an enclosing local Work action.
 pub fn advance_control(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut NativeDecodeControl<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.advance_control_on(receiver,control)}
 fn advance_control_on<C:MetadataControl>(&mut self,receiver:&mut WorksheetCaptureReceiver,control:&mut C)->Result<WorksheetMetadataDriveStep,ValueError>{
  use WorksheetMetadataDriveStatus as S;if self.inner.stage()?!=WorksheetMetadataDriveStage::Action{return self.inner.advance_control_on(WorksheetCaptureMetadata::Bind,receiver,control)}
  if !self.inner.started||self.inner.source!=receiver.original_source()||control.original_work_source_turn()?!=self.inner.source{return Err(fault())}
  let binding=control.with_original_work_and_construction(|work,_|work.binding_identity())?;if Some(binding)!=self.inner.work_binding{return Err(fault())}
  let turn=self.inner.owner.advance_actor_failure_on(receiver,control)?;let(status,native_work)=match turn{NativeReceivingEffectState::Pending{work}=>(S::Pending,work),NativeReceivingEffectState::Ready{work}=>(S::Progress,work)};
  Ok(WorksheetMetadataDriveStep{status,local_work:0,native_work,progress:Default::default()})
 }
 /// 📏 Quotes returning a actor failure producer before its native handoff starts.
 pub fn cancel_unstarted_transfer_demand()->Result<RetirementDemand,ValueError>{WorksheetCaptureMetadataAction::producer_transfer_demand()}
 /// 🛑 Returns an unstarted producer while leaving the actor failure untouched.
 pub fn cancel_unstarted_transfer(&mut self,receiver:&mut WorksheetCaptureReceiver,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let owner=&mut self.inner.owner;if !self.inner.started||self.inner.done||receiver.original_source()!=self.inner.source||effect.work_source_turn()!=self.inner.source||!owner.frame.has_no_retained_custody()||owner.authority.as_ref().is_none_or(|authority|authority.has_pending_action()||!authority.inspect(|producer|producer.failure)){return RetainedWorkOutcome{result:Err(fault()),work:0}}let context=MetadataContext{failure:None,receiver,binding:None,refusal:None};OriginalEffectAuthority::transfer_producer(&mut owner.authority,&context,&mut owner.producer,effect)}
 /// 📏 Quotes release of the returned unstarted producer and driver marker.
 pub fn cancel_unstarted_release_demand()->RetirementDemand{let mut demand=WorksheetCaptureMetadataAction::release_demand();demand.copy_bytes+=2*size_of::<bool>();demand}
 /// ♻️ Returns the canceled driver without changing the actor failure.
 pub fn cancel_unstarted_release(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if !self.inner.started||self.inner.done||effect.work_source_turn()!=self.inner.source||self.inner.owner.producer.is_none()||!self.inner.owner.frame.has_no_retained_custody(){return Err(fault())}let demand=Self::cancel_unstarted_release_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2||!effect.performed(1)?{return Ok(None)}let Some(mut progress)=self.inner.owner.release(effect).result? else{return Ok(None)};self.inner.started=false;self.inner.done=true;progress.copied_bytes=demand.copy_bytes;Ok(Some(progress))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 📏 Quotes the completed driver header return.
 pub fn finish_demand()->RetirementDemand{WorksheetMetadataDrive::finish_demand()}
 /// ♻️ Returns the completed driver under its original Source.
 pub fn finish(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{self.inner.finish(effect)}
}

/// 🛑 Selects the exact outstanding original refusal teardown owner.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub enum WorksheetMetadataRejectionStage{#[default] Handoff,Reconcile,FinishPayout,TransferOutcome,TransferProducer,Release,FinishOriginal,Actor,Complete}
/// 🧳 Keeps each native rejection action until its own Post has settled.
#[derive(Default)]
pub struct WorksheetMetadataRejectionDrive{stage:WorksheetMetadataRejectionStage,source:Option<OriginalSourceTurnIdentity>,handoff:WorksheetMetadataRefusalDrive,actor:WorksheetActorFailureDrive,retry:WorksheetMetadataRetryDrive,retry_target:Option<bool>,retry_used:bool}
impl WorksheetMetadataRejectionDrive{
 /// 🔁 Selects retry of the original metadata payout before starting a refusal handoff.
 pub fn original_retry_selected(&self,original:&WorksheetMetadataDrive)->bool{
  self.stage==WorksheetMetadataRejectionStage::Handoff&&self.source.is_none()&&self.handoff.terminal_is_empty()&&self.actor.terminal_is_empty()&&self.retry_target.is_none()&&(!self.retry.terminal_is_empty()||matches!(original.stage(),Ok(WorksheetMetadataDriveStage::Post(WorksheetMetadataPostStage::PayoutRefused))))
 }
 /// 🧭 Reports the selected exact refusal teardown stage.
 pub fn stage(&self)->WorksheetMetadataRejectionStage{self.stage}
 /// 👁️ Lends the refusal handoff when its own payout requires recovery.
 pub fn handoff_mut(&mut self)->&mut WorksheetMetadataRefusalDrive{&mut self.handoff}
 /// 👁️ Lends the actor failure action when its own payout requires recovery.
 pub fn actor_mut(&mut self)->&mut WorksheetActorFailureDrive{&mut self.actor}
 /// 👁️ Lends the resident retry engine if its own Post refuses recursively.
 pub fn retry_mut(&mut self)->&mut WorksheetMetadataRetryDrive{&mut self.retry}
 /// ✅ Reports return of the rejection driver and its native child owners.
 pub fn terminal_is_empty(&self)->bool{self.stage==WorksheetMetadataRejectionStage::Handoff&&self.source.is_none()&&self.handoff.terminal_is_empty()&&self.actor.terminal_is_empty()&&self.retry.terminal_is_empty()&&self.retry_target.is_none()&&!self.retry_used}
 /// 📏 Quotes the completed rejection driver headers.
 pub fn finish_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<WorksheetMetadataRejectionStage>()+size_of::<Option<OriginalSourceTurnIdentity>>()+size_of::<Option<bool>>()+size_of::<bool>(),depth:1,..Default::default()}}
 /// ♻️ Returns the completed rejection driver under the same Source.
 pub fn finish(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.stage!=WorksheetMetadataRejectionStage::Complete||self.source.is_none()||effect.work_source_turn()!=self.source||!self.handoff.terminal_is_empty()||!self.actor.terminal_is_empty()||!self.retry.terminal_is_empty()||self.retry_target.is_some(){return Err(fault())}let demand=Self::finish_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.source=None;self.retry_used=false;self.stage=WorksheetMetadataRejectionStage::Handoff;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
 /// 🧭 Selects a nested refusal or actor native turn without reserving local Work.
 pub fn control_selected(&self,original:&WorksheetMetadataDrive)->Result<bool,ValueError>{use WorksheetMetadataRejectionStage::*;use WorksheetMetadataDriveStage as D;use WorksheetMetadataPostStage as P;if self.original_retry_selected(original){return self.retry.control_selected(&original.owner)}if let Some(actor)=self.retry_target{let target=if actor{&self.actor.inner.owner}else{&self.handoff.inner.owner};return self.retry.control_selected(target)}if self.stage==Reconcile{return Ok(!original.owner.frame.transfer_ready())}let stage=match self.stage{Handoff=>self.handoff.stage()?,Actor=>self.actor.stage()?,_=>return Ok(false)};if matches!(stage,D::Complete|D::Failure|D::Post(P::OriginalRefused|P::OriginalFailure|P::GrantRefused|P::EffectRefused|P::WorkRefused|P::PayoutRefused)){return Ok(false)}match self.stage{Handoff=>self.handoff.control_selected(),Actor=>self.actor.control_selected(),_=>Ok(false)}}
 /// ⏭ Resumes the same resident child native action before any local stage transition.
 pub fn advance_control(&mut self,original:&mut WorksheetMetadataDrive,receiver:&mut WorksheetCaptureReceiver,control:&mut NativeDecodeControl<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.advance_control_on(original,receiver,control)}
 fn advance_control_on<C:MetadataControl>(&mut self,original:&mut WorksheetMetadataDrive,receiver:&mut WorksheetCaptureReceiver,control:&mut C)->Result<WorksheetMetadataDriveStep,ValueError>{
  use WorksheetMetadataRejectionStage::*;if !self.control_selected(original)?{return Err(fault())}if let Some(actor)=self.retry_target{let target=if actor{&mut self.actor.inner.owner}else{&mut self.handoff.inner.owner};return self.retry.advance_control_on(target,control)}let source=self.source.or(original.source).ok_or_else(fault)?;if receiver.original_source()!=Some(source)||control.original_work_source_turn()?!=Some(source){return Err(fault())}
  if self.original_retry_selected(original){return self.retry.advance_control_on(&mut original.owner,control)}
  match self.stage{Handoff=>self.handoff.advance_control_on(receiver,&mut original.owner,control),Actor=>self.actor.advance_control_on(receiver,control),Reconcile=>{let before=control.actual_work();original.owner.prepare_refused_transfer_on(receiver,control)?;Ok(WorksheetMetadataDriveStep{status:WorksheetMetadataDriveStatus::Progress,local_work:0,native_work:control.actual_work().saturating_sub(before),progress:Default::default()})},_=>Err(fault())}
 }
 /// 📏 Quotes the selected stage and paid driver state transition.
 pub fn demand(&self,original:&WorksheetMetadataDrive)->Result<(RetirementDemand,u64),ValueError>{use WorksheetMetadataRejectionStage::*;if self.original_retry_selected(original){
   return if self.retry.stage()==WorksheetMetadataRetryStage::Complete{Ok((WorksheetMetadataRetryDrive::finish_demand(),1))}else{self.retry.demand(&original.owner)};
  }
  let(mut demand,work)=if let Some(actor)=self.retry_target{if self.retry.stage()==WorksheetMetadataRetryStage::Complete{(WorksheetMetadataRetryDrive::finish_demand(),1)}else{self.retry.demand(if actor{&self.actor.inner.owner}else{&self.handoff.inner.owner})?}}else{match self.stage{Handoff=>if self.handoff.stage()?==WorksheetMetadataDriveStage::Complete{(WorksheetMetadataRefusalDrive::finish_demand(),1)}else{self.handoff.demand()?},Reconcile=>(RetirementDemand::default(),0),FinishPayout=>if original.owner.payout_request.is_some(){(WorksheetCaptureMetadataAction::finish_payout_demand(),1)}else{(RetirementDemand::default(),0)},TransferOutcome=>(original.owner.outcome_transfer_demand()?,1),TransferProducer=>(WorksheetCaptureMetadataAction::producer_transfer_demand()?,1),Release=>(WorksheetCaptureMetadataAction::release_demand(),1),FinishOriginal=>(WorksheetMetadataDrive::finish_demand(),1),Actor=>if self.actor.stage()?==WorksheetMetadataDriveStage::Complete{(WorksheetActorFailureDrive::finish_demand(),1)}else{self.actor.demand()?},Complete=>(RetirementDemand::default(),0)}};if self.stage!=Complete{demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<WorksheetMetadataRejectionStage>()+size_of::<Option<OriginalSourceTurnIdentity>>()+size_of::<Option<bool>>()+size_of::<bool>()).ok_or_else(fault)?;}Ok((demand,if self.stage==Complete{0}else{work.checked_add(1).ok_or_else(fault)?}))}
 /// ⏭️ Drives one paid rejection turn, transferring the failure directly into its candidate owner.
 pub fn advance(&mut self,original:&mut WorksheetMetadataDrive,receiver:&mut WorksheetCaptureReceiver,destination:&mut Option<NativeReceivingEffectOutcome<ValueError>>,control:&mut NativeDecodeControl<'_>,maximum:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.advance_on(original,receiver,destination,control,maximum,effect)}
 fn advance_on<C:MetadataControl>(&mut self,original:&mut WorksheetMetadataDrive,receiver:&mut WorksheetCaptureReceiver,destination:&mut Option<NativeReceivingEffectOutcome<ValueError>>,control:&mut C,maximum:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{use WorksheetMetadataRejectionStage::*;use WorksheetMetadataDriveStatus as Status;if self.stage==Complete{return Ok(WorksheetMetadataDriveStep{status:Status::Complete,local_work:0,native_work:0,progress:Default::default()})}let(demand,work)=self.demand(original)?;if work>maximum||!retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(WorksheetMetadataDriveStep{status:Status::Denied,local_work:0,native_work:0,progress:Default::default()})}if matches!(self.stage,Handoff|Reconcile|FinishPayout|TransferOutcome)&&destination.is_some(){return Err(fault())}let source=self.source.or(original.source).ok_or_else(fault)?;if receiver.original_source()!=Some(source)||control.original_work_source_turn()?!=Some(source)||effect.work_source_turn()!=Some(source){return Err(fault())}
  if self.original_retry_selected(original){
   if self.retry.stage()==WorksheetMetadataRetryStage::Complete{
    let turn=self.retry.finish(effect);
    let progress=turn.result?;
    return Ok(WorksheetMetadataDriveStep{status:if progress.is_some(){Status::Progress}else{Status::Pending},local_work:turn.work,native_work:0,progress:progress.unwrap_or_default()});
   }
   let mut turn=self.retry.advance_on(&mut original.owner,control,maximum,effect)?;
   if turn.status==Status::Complete{turn.status=Status::Progress;}
   return Ok(turn)
  }
  let local_before=effect.performed_work();let native_before=control.actual_work();if !effect.performed(1)?{return Ok(WorksheetMetadataDriveStep{status:Status::Pending,local_work:0,native_work:0,progress:Default::default()})}self.source=Some(source);if let Some(actor)=self.retry_target{let target=if actor{&mut self.actor.inner.owner}else{&mut self.handoff.inner.owner};let turn=self.retry.advance_on(target,control,maximum-1,effect)?;let mut progress=turn.progress;let status=if turn.status==Status::Complete{let Some(p)=self.retry.finish(effect).result? else{return Err(fault())};progress=p;self.retry_target=None;self.retry_used=true;Status::Progress}else{turn.status};return Ok(WorksheetMetadataDriveStep{status,local_work:effect.performed_work()-local_before,native_work:turn.native_work,progress})}let mut reported=None;let mut progress=RetainedCloneProgress::default();let status=match self.stage{Handoff=>{let turn=self.handoff.advance_on(receiver,&mut original.owner,control,maximum-1,effect)?;reported=Some(turn.native_work);progress=turn.progress;if turn.status==Status::Complete{let Some(p)=self.handoff.finish(effect).result? else{return Err(fault())};progress=p;self.stage=Reconcile;Status::Progress}else if turn.status==Status::Refused&&!self.retry_used&&matches!(self.handoff.inner.owner.accepted_post_stage(),Ok(WorksheetMetadataPostStage::PayoutRefused)){self.retry_target=Some(false);Status::Progress}else{turn.status}},Reconcile=>{if !original.owner.frame.transfer_ready(){return Err(fault())}self.stage=FinishPayout;Status::Progress},FinishPayout=>{if original.owner.payout_request.is_some(){match control.with_original_work_and_construction(|work,loan|Ok(original.owner.finish_accepted_payout(loan,work,effect).result))??{Some(p)=>{progress=p;self.stage=TransferOutcome;Status::Progress},None=>Status::Pending}}else{self.stage=TransferOutcome;Status::Progress}},TransferOutcome=>{if destination.is_some(){return Err(fault())}let mut reply=None;drop(original.owner.frame.transfer_into::<ValueError>(destination,effect,OriginalEffectReply::borrow(&mut reply)?)?);match reply.ok_or_else(fault)??{RetainedCloneStep::Complete(p)=>{progress=p;self.stage=TransferProducer;Status::Progress},RetainedCloneStep::Progress(p)=>{progress=p;Status::Pending}}},TransferProducer=>match original.owner.transfer_producer(receiver,effect).result?{Some(p)=>{progress=p;self.stage=Release;Status::Progress},None=>Status::Pending},Release=>match original.owner.release(effect).result?{Some(p)=>{progress=p;original.started=false;original.done=true;self.stage=FinishOriginal;Status::Progress},None=>Status::Pending},FinishOriginal=>match original.finish(effect).result?{Some(p)=>{progress=p;self.stage=Actor;Status::Progress},None=>Status::Pending},Actor=>{let turn=self.actor.advance_on(receiver,control,maximum-1,effect)?;reported=Some(turn.native_work);progress=turn.progress;if turn.status==Status::Complete{let Some(p)=self.actor.finish(effect).result? else{return Err(fault())};progress=p;self.stage=Complete;Status::Progress}else if turn.status==Status::Refused&&!self.retry_used&&matches!(self.actor.inner.owner.accepted_post_stage(),Ok(WorksheetMetadataPostStage::PayoutRefused)){self.retry_target=Some(true);Status::Progress}else{turn.status}},Complete=>Status::Complete};Ok(WorksheetMetadataDriveStep{status,local_work:effect.performed_work()-local_before,native_work:reported.unwrap_or_else(||control.actual_work().saturating_sub(native_before)),progress})}
 /// ♻️ Drives one previously selected original refusal control from retirement.
 pub fn advance_control_retirement(&mut self,original:&mut WorksheetMetadataDrive,receiver:&mut WorksheetCaptureReceiver,control:&mut NativeRetirementDecodeControl<'_, '_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.advance_control_on(original,receiver,control)}
 /// 🧾 Drives one paid refusal cleanup turn through its original loan.
 pub fn advance_retirement(&mut self,original:&mut WorksheetMetadataDrive,receiver:&mut WorksheetCaptureReceiver,destination:&mut Option<NativeReceivingEffectOutcome<ValueError>>,control:&mut NativeRetirementDecodeControl<'_, '_>,maximum:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.advance_on(original,receiver,destination,control,maximum,effect)}

}

/// 🪙 Selects one concrete payout in the one-refusal retry route.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub enum WorksheetMetadataRetryStage{#[default] Begin,SelectRefusal,AdmissionRefusal,EffectRefusal,WorkRefusal,PostRefusal,PublishRefusal,FinishRefusal,SelectRetry,AdmissionRetry,EffectRetry,WorkRetry,PostRetry,PublishRetry,FinishRetry,Promote,SelectRetirement,AdmissionRetirement,EffectRetirement,WorkRetirement,PostRetirement,FinishRetirement,Return,Complete}
/// 🧳 Retains the exact one-level payout retry and its independently funded native action.
#[derive(Default)]
pub struct WorksheetMetadataRetryDrive{stage:WorksheetMetadataRetryStage,source:Option<OriginalSourceTurnIdentity>,engine:WorksheetCaptureMetadataAction,receipt_refusal:Option<ValueError>}
impl WorksheetMetadataRetryDrive{
 /// 🧭 Reports the selected exact retry turn.
 pub fn stage(&self)->WorksheetMetadataRetryStage{self.stage}
 /// 👁️ Lends the resident engine when its own payout refuses recursively.
 pub fn engine_mut(&mut self)->&mut WorksheetCaptureMetadataAction{&mut self.engine}
 /// ✅ Reports a fully returned retry owner.
 pub fn terminal_is_empty(&self)->bool{self.stage==WorksheetMetadataRetryStage::Begin&&self.source.is_none()&&self.engine.terminal_is_empty()&&self.receipt_refusal.is_none()}
 fn publication_is_refused(&self,target:&WorksheetCaptureMetadataAction)->bool{
  let completed=match self.stage{
   WorksheetMetadataRetryStage::FinishRefusal=>target.payout_refusal.is_some(),
   WorksheetMetadataRetryStage::FinishRetry=>target.retry.is_some(),
   _=>false,
  };
  completed&&self.engine.payout.as_ref().and_then(OriginalConstructionAction::recorded_accept_status)==Some(semio_framework_value::retained_clone::OriginalConstructionAcceptStatus::Refused)
 }
 fn retirement_was_applied(&self,target:&WorksheetCaptureMetadataAction)->bool{
  use WorksheetMetadataRetryStage::*;
  self.engine.payout_completed==Some(true)&&match self.stage{
   PostRetirement|FinishRetirement=>target.payout_refusal.is_none(),
   PostRetry|FinishRetry=>matches!(target.payout_request,Some((WorksheetMetadataPayout::Retire,_)))&&target.completion.is_none()&&target.retry.is_none(),
   _=>false,
  }
 }
 fn can_return_refused_receipt(&self,target:&WorksheetCaptureMetadataAction)->bool{
  use WorksheetMetadataRetryStage::*;
  if self.engine.payout_completed!=Some(true){return false}
  match self.stage{
   PostRefusal=>target.payout_refusal.as_ref().is_some_and(|completion|!completion.is_published()),
   PostRetry=>target.retry.as_ref().is_some_and(|completion|!completion.is_published())||self.retirement_was_applied(target),
   PostRetirement=>self.retirement_was_applied(target),
   _=>false,
  }
 }
 /// 🧭 Selects an unfinished native payout action while preserving its original owner.
 pub fn control_selected(&self,target:&WorksheetCaptureMetadataAction)->Result<bool,ValueError>{if self.engine.grant_refusal.is_some(){return Ok(self.engine.payout.is_some()||self.engine.work.is_some())}use WorksheetMetadataRetryStage::*;let done=match self.stage{AdmissionRefusal|AdmissionRetry|AdmissionRetirement=>self.engine.proof.is_some(),EffectRefusal|EffectRetry|EffectRetirement=>self.engine.payout_completed.is_some(),WorkRefusal|WorkRetry|WorkRetirement=>self.engine.proof.is_some(),PostRefusal|PostRetry|PostRetirement=>self.engine.payout.as_ref().is_some_and(|p|p.phase()==OriginalConstructionPhase::Settled),PublishRefusal=>target.payout_refusal.as_ref().is_some_and(OriginalConstructionCompletion::is_published),PublishRetry=>target.retry.as_ref().is_some_and(OriginalConstructionCompletion::is_published),_=>return Ok(false)};Ok(!done)}
 /// ⏭ Advances the same native payout without charging an enclosing local action.
 pub fn advance_control(&mut self,target:&mut WorksheetCaptureMetadataAction,control:&mut NativeDecodeControl<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.advance_control_on(target,control)}
 fn advance_control_on<C:MetadataControl>(&mut self,target:&mut WorksheetCaptureMetadataAction,control:&mut C)->Result<WorksheetMetadataDriveStep,ValueError>{
  use WorksheetMetadataRetryStage::*;use WorksheetMetadataDriveStatus as S;if !self.control_selected(target)?||control.original_work_source_turn()?!=self.engine.source||target.source!=self.engine.source{return Err(fault())}
  let binding=control.with_original_work_and_construction(|work,_|work.binding_identity())?;if self.engine.binding.is_none_or(|value|value.work()!=binding){return Err(fault())}let before=control.actual_work();
  if self.engine.grant_refusal.is_some(){
   control.with_original_work_and_construction(|work,loan|self.engine.finish_refused_grant(loan,work))?;
   return Ok(WorksheetMetadataDriveStep{status:S::Progress,local_work:0,native_work:control.actual_work().saturating_sub(before),progress:Default::default()});
  }
  let status=match self.stage{
   AdmissionRefusal|AdmissionRetry|AdmissionRetirement=>{if self.engine.payout.as_ref().is_some_and(|p|p.phase()==OriginalConstructionPhase::Granted){if self.engine.payout_completed.is_none(){self.perform(target,control)?;S::Progress}else if self.engine.settle_payout_work_on(control)?{S::Progress}else{S::Pending}}else{match self.engine.advance_payout_admission_on(control)?{WorksheetMetadataPayoutAdmission::Pending=>S::Pending,WorksheetMetadataPayoutAdmission::Denied=>S::Denied,WorksheetMetadataPayoutAdmission::Granted|WorksheetMetadataPayoutAdmission::Refused=>S::Progress}}},
   EffectRefusal|EffectRetry|EffectRetirement=>{self.perform(target,control)?;S::Progress},
   WorkRefusal|WorkRetry|WorkRetirement=>if self.engine.settle_payout_work_on(control)?{S::Progress}else{S::Pending},
   PostRefusal|PostRetry|PostRetirement=>match self.engine.settle_payout_post_on(control)?{None=>S::Pending,Some(semio_framework_value::retained_clone::OriginalConstructionAcceptStatus::Accepted)=>S::Progress,Some(semio_framework_value::retained_clone::OriginalConstructionAcceptStatus::Refused) if self.can_return_refused_receipt(target)=>S::Progress,Some(semio_framework_value::retained_clone::OriginalConstructionAcceptStatus::Refused)=>S::Refused},
   PublishRefusal|PublishRetry=>{let published=control.with_original_work_and_construction(|work,loan|{let payout=self.engine.payout.as_mut().ok_or_else(fault)?;let proof=self.engine.proof.as_ref().ok_or_else(fault)?;if self.stage==PublishRefusal{target.publish_payout_refusal(loan,payout,work,proof)}else{target.publish_retry(loan,payout,work,proof)}})?;if published{S::Progress}else{S::Pending}},_=>return Err(fault())};
  Ok(WorksheetMetadataDriveStep{status,local_work:0,native_work:control.actual_work().saturating_sub(before),progress:Default::default()})
 }
 /// 📏 Quotes the selected retry operation and its paid stage marker.
 pub fn demand(&self,target:&WorksheetCaptureMetadataAction)->Result<(RetirementDemand,u64),ValueError>{if let Some(refusal)=self.receipt_refusal.as_ref(){return Ok((target.frame.payout_receipt_refusal_demand(refusal),1))}if let Some(refusal)=self.engine.grant_refusal.as_ref(){return Ok(if self.control_selected(target)?{(RetirementDemand::default(),0)}else{(target.frame.payout_grant_refusal_demand(refusal),1)})}use WorksheetMetadataRetryStage::*;let(mut demand,work)=match self.stage{Begin=>(RetirementDemand{copy_bytes:2*size_of::<Option<OriginalSourceTurnIdentity>>()+size_of::<Option<NativeReceivingConstructionBinding>>(),depth:1,..Default::default()},0),SelectRefusal|SelectRetry|SelectRetirement=>(WorksheetCaptureMetadataAction::payout_selection_demand(),0),AdmissionRefusal|AdmissionRetry|AdmissionRetirement=>(self.engine.payout_demand()?,u64::from(self.engine.work.is_none())),EffectRefusal|EffectRetry|EffectRetirement=>(self.engine.payout_demand()?,1),FinishRefusal|FinishRetry|FinishRetirement=>(self.finish_action_demand(target)?,1+u64::from(self.publication_is_refused(target))),Promote=>(WorksheetCaptureMetadataAction::promote_retry_demand(),1),Return=>{let mut demand=WorksheetCaptureMetadataAction::finish_refused_payout_demand();demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<OriginalSourceTurnIdentity>>()+size_of::<Option<NativeReceivingConstructionBinding>>()).ok_or_else(fault)?;(demand,1)},Complete=>(RetirementDemand::default(),0),_ =>(RetirementDemand::default(),0)};if self.stage!=Complete{demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<WorksheetMetadataRetryStage>()).ok_or_else(fault)?;}let _=target;Ok((demand,if self.stage==Complete{0}else{work.checked_add(1).ok_or_else(fault)?}))}
 fn perform<C:MetadataControl>(&mut self,target:&mut WorksheetCaptureMetadataAction,control:&mut C)->Result<bool,ValueError>{use WorksheetMetadataRetryStage::*;let engine=&mut self.engine;if control.original_work_source_turn()?!=engine.source||target.source!=engine.source{return Err(fault())}let payout=engine.payout.as_ref().ok_or_else(fault)?;if let Some(done)=engine.payout_completed{return control.with_original_work_and_construction(|work,loan|{if !loan.validates_action(payout)?||work.binding_identity()?!=payout.work_binding(){return Err(fault())}work.validate_action_source(engine.work)?;Ok(done)})}if engine.payout_progress.is_some()||engine.claim.is_some()||engine.actual.is_some()||engine.performed.is_some()||engine.effect_refusal.is_some()||payout.phase()!=OriginalConstructionPhase::Granted{return Err(fault())}let grant=payout.grant().ok_or_else(fault)?;let action=engine.work.ok_or_else(fault)?;let stage=match self.stage{AdmissionRefusal=>EffectRefusal,AdmissionRetry=>EffectRetry,AdmissionRetirement=>EffectRetirement,stage=>stage};control.with_original_work_and_construction(|work,loan|{let mut scope=work.performed_scope(Some(action),&mut engine.performed,&mut engine.claim)?;let mut effect=scope.effect(grant,1,&mut engine.marker)?;let turn=match stage{
 EffectRefusal if target.payout_refusal.as_ref().is_some_and(OriginalConstructionCompletion::payout_retry_ready)=>Self::restamp_completion(&mut target.payout_refusal,loan,payout,&mut effect),
 EffectRetry if target.retry.as_ref().is_some_and(OriginalConstructionCompletion::payout_retry_ready)=>Self::restamp_completion(&mut target.retry,loan,payout,&mut effect),
 EffectRefusal=>target.stage_payout_refusal(loan,payout,&mut effect),EffectRetry=>if matches!(target.payout_request,Some((WorksheetMetadataPayout::Retire,_))){loan.retire_completion(&mut target.completion,payout,&mut effect)}else if target.completion.is_none(){target.frame.stage_original_receipt_with_loan(loan,payout,&mut target.retry,&mut effect)}else{target.retry_completion(loan,payout,&mut effect)},EffectRetirement=>target.retire_payout_refusal(loan,payout,&mut effect),_=>return Err(fault())};match turn.result{Ok(Some(progress))=>{engine.payout_progress=Some(progress);engine.payout_completed=Some(true);Ok(true)},Ok(None)=>{engine.payout_progress=Some(RetainedCloneProgress::default());engine.payout_completed=Some(false);Ok(false)},Err(error)=>{engine.payout_progress=Some(error.retained_progress());engine.effect_refusal=Some(error);engine.payout_completed=Some(false);Ok(false)}}})}
 fn restamp_completion(slot:&mut Option<OriginalConstructionCompletion>,loan:&OriginalConstructionLoan<'_>,payout:&OriginalConstructionAction,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
  let before=effect.performed_work();
  let result=(||loan.restamp_refused_payout(slot.as_mut().ok_or_else(fault)?,&loan.witness(payout)?,effect))();
  RetainedWorkOutcome{result,work:effect.performed_work()-before}
 }
 fn finish_action_demand(&self,target:&WorksheetCaptureMetadataAction)->Result<RetirementDemand,ValueError>{
  let mut demand=WorksheetCaptureMetadataAction::finish_payout_demand();
  if self.retirement_was_applied(target)&&self.engine.payout.as_ref().and_then(OriginalConstructionAction::recorded_accept_status)==Some(semio_framework_value::retained_clone::OriginalConstructionAcceptStatus::Refused){
   demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<Option<ValueError>>()).ok_or_else(fault)?;
  }
  if self.publication_is_refused(target){
   let extra=OriginalConstructionCompletion::payout_refusal_demand().copy_bytes-size_of::<Option<OriginalConstructionAction>>();
   demand.copy_bytes=demand.copy_bytes.checked_add(extra).ok_or_else(fault)?;
  }
  Ok(demand)
 }
 fn finish_action<C:MetadataControl>(&mut self,target:&mut WorksheetCaptureMetadataAction,control:&mut C,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{use semio_framework_value::retained_clone::OriginalConstructionAcceptStatus as Status;let before=effect.performed_work();let result=(||{let demand=self.finish_action_demand(target)?;let refuse_publication=self.publication_is_refused(target);let retired=self.retirement_was_applied(target);let engine=&mut self.engine;
 let receipt=engine.payout.as_ref().and_then(OriginalConstructionAction::recorded_accept_status);
 let retire_refused=retired&&receipt==Some(Status::Refused);if effect.work_source_turn()!=engine.source||engine.performed.is_some()||engine.claim.is_some()||engine.partial.is_some()||!engine.partial_settled||engine.marker.is_some(){return Err(fault())}if !engine.payout_returning&&((receipt!=Some(Status::Accepted)&&!retire_refused&&!refuse_publication)||engine.proof.is_none()){return Err(fault())}if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1+u64::from(refuse_publication)||!effect.performed(1)?{return Ok(None)}engine.payout_returning=true;control.with_original_work_and_construction(|work,loan|{if refuse_publication{
  if engine.work.is_some(){work.finish_retained(&mut engine.proof,&mut engine.work)?}
  let completion=if self.stage==WorksheetMetadataRetryStage::FinishRefusal{&mut target.payout_refusal}else{&mut target.retry};
  let proof=engine.proof.as_ref().ok_or_else(fault)?;
  if loan.return_refused_payout(completion.as_mut().ok_or_else(fault)?,&mut engine.payout,&mut self.receipt_refusal,work,proof,effect)?.is_none(){return Err(fault())}
  engine.proof=None;
 }else if retire_refused{
  if self.receipt_refusal.is_some()||!loan.validates_action(engine.payout.as_ref().ok_or_else(fault)?)?{return Err(fault())}
  if engine.work.is_some(){work.finish(&mut engine.proof,&mut engine.work)?}
  self.receipt_refusal=Some(loan.finish_refused(&mut engine.payout)?);
 }else{
  if engine.payout.is_some(){loan.finish_accepted(&mut engine.payout)?}
  if engine.work.is_some(){work.finish(&mut engine.proof,&mut engine.work)?}
 }
 Ok(())})?;if engine.proof.is_some(){return Err(fault())}engine.payout_request=None;engine.payout_progress=None;engine.payout_completed=None;engine.actual=None;engine.partial_settled=false;engine.payout_returning=false;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
}

impl WorksheetMetadataRetryDrive{
 /// ⏭️ Advances one original payout retry without replacing its action or Work proof.
 pub fn advance(&mut self,target:&mut WorksheetCaptureMetadataAction,control:&mut NativeDecodeControl<'_>,maximum:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{self.advance_on(target,control,maximum,effect)}
 fn advance_on<C:MetadataControl>(&mut self,target:&mut WorksheetCaptureMetadataAction,control:&mut C,maximum:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<WorksheetMetadataDriveStep,ValueError>{use WorksheetMetadataRetryStage::*;use WorksheetMetadataDriveStatus as Status;if self.stage==Complete{return Ok(WorksheetMetadataDriveStep{status:Status::Complete,local_work:0,native_work:0,progress:Default::default()})}let(demand,work)=self.demand(target)?;if work>maximum||!retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(WorksheetMetadataDriveStep{status:Status::Denied,local_work:0,native_work:0,progress:Default::default()})}let source=target.source.ok_or_else(fault)?;if effect.work_source_turn()!=Some(source)||control.original_work_source_turn()?!=Some(source)||self.engine.source.is_some_and(|existing|existing!=source)||self.engine.binding.is_some_and(|existing|Some(existing)!=target.binding){return Err(fault())}let local_before=effect.performed_work();let native_before=control.actual_work();if self.receipt_refusal.is_some(){
   let transfer=target.frame.settle_payout_receipt_refusal(&mut self.receipt_refusal,effect)?;
   return Ok(WorksheetMetadataDriveStep{status:if transfer.is_some(){Status::Progress}else{Status::Pending},local_work:effect.performed_work()-local_before,native_work:0,progress:transfer.unwrap_or_default()});
  }if self.engine.grant_refusal.is_some(){
   if self.control_selected(target)?{return Err(fault())}
   let transfer=target.frame.settle_payout_grant_refusal(&mut self.engine.grant_refusal,effect)?;
   return Ok(WorksheetMetadataDriveStep{status:if transfer.is_some(){Status::Progress}else{Status::Pending},local_work:effect.performed_work()-local_before,native_work:0,progress:transfer.unwrap_or_default()});
  }if !effect.performed(1)?{return Ok(WorksheetMetadataDriveStep{status:Status::Pending,local_work:0,native_work:0,progress:Default::default()})}let mut progress=RetainedCloneProgress::default();let status=match self.stage{Begin=>{if !self.engine.terminal_is_empty()||target.binding.is_none(){return Err(fault())}target.finish_refused_payout_work_on(control)?;self.source=Some(source);self.engine.source=Some(source);self.engine.binding=target.binding;self.stage=SelectRefusal;Status::Progress},SelectRefusal|SelectRetry|SelectRetirement=>{let selected=match self.stage{SelectRefusal if target.payout_refusal.as_ref().is_some_and(OriginalConstructionCompletion::payout_retry_ready)=>OriginalConstructionCompletion::payout_retry_demand(),
 SelectRetry if target.retry.as_ref().is_some_and(OriginalConstructionCompletion::payout_retry_ready)=>OriginalConstructionCompletion::payout_retry_demand(),
 SelectRefusal=>WorksheetCaptureMetadataAction::payout_refusal_stage_demand(),SelectRetry=>if matches!(target.payout_request,Some((WorksheetMetadataPayout::Retire,_))){target.completion.as_ref().ok_or_else(fault)?.release_demand()}else if target.completion.is_none(){OriginalConstructionCompletion::demand()}else{WorksheetCaptureMetadataAction::retry_completion_demand()},SelectRetirement=>target.payout_refusal.as_ref().ok_or_else(fault)?.release_demand(),_=>return Err(fault())};if self.engine.payout_request.is_some(){return Err(fault())}self.engine.payout_request=Some((WorksheetMetadataPayout::Stage,selected));self.stage=match self.stage{SelectRefusal=>AdmissionRefusal,SelectRetry=>AdmissionRetry,_=>AdmissionRetirement};Status::Progress},AdmissionRefusal|AdmissionRetry|AdmissionRetirement=>{if self.control_selected(target)?{return Err(fault())}let payout=self.engine.payout.as_ref().ok_or_else(fault)?;if payout.phase()==OriginalConstructionPhase::GrantRefused{Status::Refused}else{self.stage=match self.stage{AdmissionRefusal=>PostRefusal,AdmissionRetry=>PostRetry,_=>PostRetirement};Status::Progress}},EffectRefusal|EffectRetry|EffectRetirement=>{if self.control_selected(target)?{return Err(fault())}self.stage=match self.stage{EffectRefusal=>WorkRefusal,EffectRetry=>WorkRetry,_=>WorkRetirement};Status::Progress},WorkRefusal|WorkRetry|WorkRetirement=>{if self.control_selected(target)?{return Err(fault())}self.stage=match self.stage{WorkRefusal=>PostRefusal,WorkRetry=>PostRetry,_=>PostRetirement};Status::Progress},PostRefusal|PostRetry|PostRetirement=>{if self.control_selected(target)?{return Err(fault())}use semio_framework_value::retained_clone::OriginalConstructionAcceptStatus as Accept;let receipt=self.engine.payout.as_ref().and_then(OriginalConstructionAction::recorded_accept_status);let closed=receipt==Some(Accept::Accepted)||(receipt==Some(Accept::Refused)&&self.can_return_refused_receipt(target));if !closed||self.engine.effect_refusal.is_some()||self.engine.work_refusal.is_some()||self.engine.work_refusal_extra.is_some(){Status::Refused}else{self.stage=match self.stage{PostRefusal if receipt==Some(Accept::Refused)=>FinishRefusal,PostRetry if receipt==Some(Accept::Refused)=>FinishRetry,PostRefusal=>if self.engine.payout_completed==Some(true){PublishRefusal}else{FinishRefusal},PostRetry=>if self.engine.payout_completed==Some(true)&&!matches!(target.payout_request,Some((WorksheetMetadataPayout::Retire,_))){PublishRetry}else{FinishRetry},_=>FinishRetirement};Status::Progress}},PublishRefusal|PublishRetry=>{if self.control_selected(target)?{return Err(fault())}self.stage=if self.stage==PublishRefusal{FinishRefusal}else{FinishRetry};Status::Progress},FinishRefusal|FinishRetry|FinishRetirement=>{let completed=self.engine.payout_completed==Some(true)&&!self.publication_is_refused(target);match self.finish_action(target,control,effect).result?{Some(p)=>{progress=p;self.stage=match self.stage{FinishRefusal=>if completed{if matches!(target.payout_request,Some((WorksheetMetadataPayout::Retire,_)))&&target.completion.is_none(){SelectRetirement}else{SelectRetry}}else{SelectRefusal},FinishRetry=>if completed{if matches!(target.payout_request,Some((WorksheetMetadataPayout::Retire,_))){SelectRetirement}else{Promote}}else{SelectRetry},_=>if completed{Return}else{SelectRetirement}};Status::Progress},None=>Status::Pending}},Promote=>match target.promote_retry(effect).result?{Some(p)=>{progress=p;self.stage=SelectRetirement;Status::Progress},None=>Status::Pending},Return=>match target.finish_refused_payout(effect).result?{Some(p)=>{progress=p;self.engine.source=None;self.engine.binding=None;self.stage=Complete;Status::Progress},None=>Status::Pending},Complete=>Status::Complete};Ok(WorksheetMetadataDriveStep{status,local_work:effect.performed_work()-local_before,native_work:control.actual_work().saturating_sub(native_before),progress})}
 /// 📏 Quotes return of the completed retry selector.
 pub fn finish_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<WorksheetMetadataRetryStage>()+size_of::<Option<OriginalSourceTurnIdentity>>(),depth:1,..Default::default()}}
 /// ♻️ Returns the completed retry selector under its original Source.
 pub fn finish(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{if self.stage!=WorksheetMetadataRetryStage::Complete||!self.engine.terminal_is_empty()||self.source.is_none()||effect.work_source_turn()!=self.source{return Err(fault())}let demand=Self::finish_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}self.source=None;self.stage=WorksheetMetadataRetryStage::Begin;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
}
