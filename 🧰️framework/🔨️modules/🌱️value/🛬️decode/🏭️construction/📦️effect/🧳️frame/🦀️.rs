//! 🧭️ Original receiving retains each callback boundary and child outcome in its caller-owned frame.
#[path="🎛️driver/🦀️.rs"]mod native_receiving_control_driver;
#[path="📤️copy/🦀️.rs"]mod native_resident_copy;
pub use native_resident_copy::NativeResidentCopyLoan;
#[path="🔭️observer/🦀️.rs"]
mod original_decode_observer;
pub use semio_framework_value_control_contract::*;
pub use semio_framework_value_retirement::retirement;
use semio_framework_value_native_outcome::{OriginalConstructionPostProof,OriginalConstructionPublishedProof,OriginalReceivingPrimary,NativeDecodeAllocationOutcome,NativeDecodeAllocationProgress,NativeDecodeAllocationAdmission};
/// 🪪️ Identifies the original Work action whose semantic producer actually started.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct NativeReceivingPendingWitness{binding:OriginalWorkBindingIdentity,action:OriginalWorkActionIdentity}
impl NativeReceivingPendingWitness{
 pub fn semantic_identity(&self)->(OriginalWorkBindingIdentity,OriginalWorkActionIdentity){(self.binding,self.action)}
}
/// 🪪️ Evidence copied only from the frame's actually granted construction witness.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct NativeReceivingConstructionBinding{action:OriginalConstructionActionIdentity,work:OriginalWorkBindingIdentity,work_action:OriginalWorkActionIdentity,source:Option<OriginalSourceTurnIdentity>,grant:RetainedCloneGrant}
impl NativeReceivingConstructionBinding{
 /// 🪪️ Derives the opaque relay only from the genuine construction witness and its actual Work effect.
 pub fn from_original_effect(proof:&OriginalConstructionEffectProof,effect:&RetainedAllocationEffect<'_>)->Result<Self,ValueError>{let work=proof.work_binding();let source=proof.source_turn();if source.is_none()||!proof.matches_effect(effect){return Err(ValueError::invariant("original construction effect witness changed"))}Ok(Self{action:proof.identity(),work,work_action:effect.work_identity().action_identity(),source,grant:effect.grant()})}
 /// 🪪️ Derives the same opaque relay from the actual construction effect that already carries its action, Work and Source.
 pub fn from_effect(effect:&RetainedAllocationEffect<'_>)->Result<Self,ValueError>{let action=effect.construction_action().ok_or_else(||ValueError::invariant("original construction effect absent"))?;let source=effect.work_source_turn();if source.is_none(){return Err(ValueError::invariant("original construction effect lacks its Source"))}Ok(Self{action,work:OriginalWorkBindingIdentity::from_effect(effect),work_action:effect.work_identity().action_identity(),source,grant:effect.grant()})}
 pub fn action(&self)->OriginalConstructionActionIdentity{self.action}
 pub fn work(&self)->OriginalWorkBindingIdentity{self.work}
 pub fn work_action(&self)->OriginalWorkActionIdentity{self.work_action}
 pub fn source(&self)->Option<OriginalSourceTurnIdentity>{self.source}
 pub fn matches_effect(&self,effect:&RetainedAllocationEffect<'_>)->bool{effect.construction_action()==Some(self.action)&&self.source.is_some()&&self.source==effect.work_source_turn()&&self.grant==effect.grant()&&self.work_action==effect.work_identity().action_identity()&&self.work.matches_effect(effect)}
}
/// 🪪️ Erases the typed authority and callback of one original producer so frame logic is not instantiated per producer.
pub trait OriginalProducerDrive<H:?Sized,E>{
 fn invoke(&mut self,control:&mut H,effect:&mut RetainedAllocationEffect<'_>,producer:&mut Option<OriginalEffectAction<RetainedCloneStep,E>>,binding:&NativeReceivingConstructionBinding)->Result<bool,ValueError>;
 fn invoke_with_proof(&mut self,control:&mut H,effect:&mut RetainedAllocationEffect<'_>,producer:&mut Option<OriginalEffectAction<RetainedCloneStep,E>>,binding:&NativeReceivingConstructionBinding,_proof:&OriginalConstructionEffectProof)->Result<bool,ValueError>{self.invoke(control,effect,producer,binding)}
 fn finish(&mut self,producer:&mut Option<OriginalEffectAction<RetainedCloneStep,E>>)->Result<(),ValueError>;
}
/// 🪪️ Pairs one typed authority with its single-use callback behind the erased drive.
pub struct BoundProducerDrive<'a,H:?Sized,P:OriginalEffectProducer,F>{authority:&'a mut OriginalEffectAuthority<P>,invoke:Option<F>,host:std::marker::PhantomData<fn(&mut H)>}
impl<'a,H:?Sized,P:OriginalEffectProducer,F> BoundProducerDrive<'a,H,P,F> where F:FnOnce(&mut H,&mut RetainedAllocationEffect<'_>,&mut OriginalEffectAuthority<P>,&mut Option<OriginalEffectAction<P::Output,P::Failure>>,&NativeReceivingConstructionBinding)->Result<bool,ValueError>{
 pub fn new(authority:&'a mut OriginalEffectAuthority<P>,invoke:F)->Self{Self{authority,invoke:Some(invoke),host:std::marker::PhantomData}}
}
impl<H:?Sized,P:OriginalEffectProducer<Output=RetainedCloneStep>,F> OriginalProducerDrive<H,P::Failure> for BoundProducerDrive<'_,H,P,F> where F:FnOnce(&mut H,&mut RetainedAllocationEffect<'_>,&mut OriginalEffectAuthority<P>,&mut Option<OriginalEffectAction<RetainedCloneStep,P::Failure>>,&NativeReceivingConstructionBinding)->Result<bool,ValueError>{
 fn invoke(&mut self,control:&mut H,effect:&mut RetainedAllocationEffect<'_>,producer:&mut Option<OriginalEffectAction<RetainedCloneStep,P::Failure>>,binding:&NativeReceivingConstructionBinding)->Result<bool,ValueError>{let invoke=self.invoke.take().ok_or_else(||ValueError::invariant("original producer callback already consumed"))?;invoke(control,effect,self.authority,producer,binding)}
 fn finish(&mut self,producer:&mut Option<OriginalEffectAction<RetainedCloneStep,P::Failure>>)->Result<(),ValueError>{self.authority.finish(producer)}
}
/// 🪪 Lends the exact granted action proof only while its original effect is active.
pub struct ProofProducerDrive<'a,H:?Sized,P:OriginalEffectProducer,F>{authority:&'a mut OriginalEffectAuthority<P>,invoke:Option<F>,host:std::marker::PhantomData<fn(&mut H)>}
impl<'a,H:?Sized,P:OriginalEffectProducer,F> ProofProducerDrive<'a,H,P,F>{pub fn new(authority:&'a mut OriginalEffectAuthority<P>,invoke:F)->Self{Self{authority,invoke:Some(invoke),host:std::marker::PhantomData}}}
impl<H:?Sized,P:OriginalEffectProducer<Output=RetainedCloneStep>,F> OriginalProducerDrive<H,P::Failure> for ProofProducerDrive<'_,H,P,F> where F:FnOnce(&mut H,&mut RetainedAllocationEffect<'_>,&mut OriginalEffectAuthority<P>,&mut Option<OriginalEffectAction<RetainedCloneStep,P::Failure>>,&NativeReceivingConstructionBinding,&OriginalConstructionEffectProof)->Result<bool,ValueError>{
 fn invoke(&mut self,_:&mut H,_:&mut RetainedAllocationEffect<'_>,_:&mut Option<OriginalEffectAction<RetainedCloneStep,P::Failure>>,_:&NativeReceivingConstructionBinding)->Result<bool,ValueError>{Err(ValueError::invariant("original construction proof absent"))}
 fn invoke_with_proof(&mut self,control:&mut H,effect:&mut RetainedAllocationEffect<'_>,producer:&mut Option<OriginalEffectAction<RetainedCloneStep,P::Failure>>,binding:&NativeReceivingConstructionBinding,proof:&OriginalConstructionEffectProof)->Result<bool,ValueError>{let invoke=self.invoke.take().ok_or_else(||ValueError::invariant("original producer callback already consumed"))?;invoke(control,effect,self.authority,producer,binding,proof)}
 fn finish(&mut self,producer:&mut Option<OriginalEffectAction<RetainedCloneStep,P::Failure>>)->Result<(),ValueError>{self.authority.finish(producer)}
}
/// 🧵️ Lends the same native receiving authorities without transferring their producers or budgets.
pub trait NativeReceivingEffectHost{
 fn original_work(&mut self)->OriginalWorkBorrow<'_>;
 fn begin_construction(&mut self,demand:RetirementDemand,action:&mut Option<OriginalConstructionAction>)->Result<OriginalConstructionIssuerIdentity,ValueError>;
 fn work_issuer(&self)->Option<OriginalWorkIssuerIdentity>;
 fn construction(&mut self)->Result<OriginalConstructionLoan<'_>,ValueError>;
 fn publish_receiving_completion(&mut self,receiving:&mut OriginalReceivingPrimary,payout:&OriginalConstructionAction,proof:&OriginalWorkActionProof)->Result<bool,ValueError>;
 fn checkpoint(&mut self)->Result<(),ValueError>;
 fn has_retirement(&self)->bool;
 fn observe_retirement(&mut self)->Result<(),ValueError>;
 fn pending_work(&self)->u64;
 fn has_pending_work(&self)->bool;
 fn work_quote_pending(&self)->bool;
 fn validate_work_proof(&self,proof:&OriginalWorkActionProof,actual:u128)->Result<bool,ValueError>;
 fn prepare_allocation_effect(&mut self,bytes:usize,actual:&Option<usize>,state:&mut Option<NativeDecodeAllocationProgress>,cancellable:bool)->NativeDecodeAllocationAdmission;
 fn recover_allocation_callback(&mut self,state:&mut NativeDecodeAllocationProgress)->Result<bool,ValueError>;
 fn settle_allocation_progress(&mut self,state:&mut NativeDecodeAllocationProgress,actual:Option<usize>)->Result<bool,ValueError>;
}
#[macro_export]
macro_rules! native_resident_success_actor {() => {
 struct NativeResidentSuccessProducer<E:NativeReceivingEffectError>(std::marker::PhantomData<fn()->E>);
 impl<E:NativeReceivingEffectError> OriginalEffectProducer for NativeResidentSuccessProducer<E>{
  type Output=RetainedCloneStep;type Failure=ValueError;type Context<'a,'b>=(&'a mut NativeReceivingEffect<E>,&'a mut Option<RetainedCloneStep>,&'a mut Option<semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding>,Option<semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding>) where 'b:'a;
  fn validate_context<'a,'b>(&self,_:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a{Ok(())}
  fn source_turn<'a,'b>(&self,_:&Self::Context<'a,'b>)->Option<semio_framework_value_control_contract::OriginalSourceTurnIdentity> where 'b:'a{None}
  fn receive<'r,'a,'b>(&mut self,context:&mut Self::Context<'a,'b>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{let Some(current)=context.3 else{return Ok(reply.complete(Err(ValueError::invariant("acknowledgement binding absent"))))};if context.2.is_some_and(|bound|bound!=current)||!current.matches_effect(effect){return Ok(reply.complete(Err(ValueError::invariant("acknowledgement binding changed"))))}match context.0.retire_resident_success_into(context.1,effect){Ok(Some(mut progress))=>{if context.2.is_none(){*context.2=Some(current);progress.copied_bytes=progress.copied_bytes.checked_add(std::mem::size_of::<Option<semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding>>()).ok_or_else(||ValueError::invariant("acknowledgement binding extent overflow"))?}Ok(reply.complete(Ok(RetainedCloneStep::Complete(progress))))},Ok(None)=>Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))),Err(error)=>Ok(reply.complete(Err(error)))}}
  fn recover<'r,'a,'b>(&mut self,context:&mut Self::Context<'a,'b>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{let Some(current)=context.3 else{return Ok(reply.complete(Err(ValueError::invariant("acknowledgement binding absent"))))};if context.2.is_some_and(|bound|bound!=current)||!current.matches_effect(effect){return Ok(reply.complete(Err(ValueError::invariant("acknowledgement binding changed"))))}match context.0.retire_resident_success_into(context.1,effect){Ok(Some(mut progress))=>{if context.2.is_none(){*context.2=Some(current);progress.copied_bytes=progress.copied_bytes.checked_add(std::mem::size_of::<Option<semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding>>()).ok_or_else(||ValueError::invariant("acknowledgement binding extent overflow"))?}Ok(reply.complete(Ok(RetainedCloneStep::Complete(progress))))},Ok(None)=>Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))),Err(error)=>Ok(reply.complete(Err(error)))}}
 }
 /// 🧳️ Retains the original successful frame and destination until the acknowledgement Post settles.
 pub struct NativeResidentSuccessAck<E:NativeReceivingEffectError>{semantic:NativeReceivingEffect<E>,semantic_binding:Option<semio_framework_value_control_contract::OriginalWorkBindingIdentity>,destination:Option<RetainedCloneStep>,metadata_binding:Option<semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding>,failure_completion:Option<semio_framework_value_control_contract::OriginalConstructionCompletion>,failure_retry:Option<semio_framework_value_control_contract::OriginalConstructionCompletion>,metadata:NativeReceivingEffect<ValueError>,seed:Option<NativeResidentSuccessProducer<E>>,authority:Option<OriginalEffectAuthority<NativeResidentSuccessProducer<E>>>,closing:Option<(semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,bool)>}
 impl<E:NativeReceivingEffectError> NativeResidentSuccessAck<E>{
  /// 🌱️ Creates only vacant inline owners; no original Source action is issued.
  pub const fn vacant()->Self{Self{semantic:NativeReceivingEffect::empty(),semantic_binding:None,destination:None,metadata_binding:None,failure_completion:None,failure_retry:None,metadata:NativeReceivingEffect::empty(),seed:Some(NativeResidentSuccessProducer(std::marker::PhantomData)),authority:None,closing:None}}
  /// 🧩️ Counts actual vacant semantic, metadata and owner fields.
  pub const fn vacant_field_count()->usize{NativeReceivingEffect::<E>::vacant_field_count()+NativeReceivingEffect::<ValueError>::vacant_field_count()+8}
  /// 📏️ Quotes one vacant native field without initializing its backing.
  ///
  /// # Safety
  /// The pointer must address aligned, writable storage for this owner.
  pub unsafe fn vacant_field_size(target:*mut std::mem::MaybeUninit<Self>,index:usize)->Option<usize>{let semantic=NativeReceivingEffect::<E>::vacant_field_count();let metadata=NativeReceivingEffect::<ValueError>::vacant_field_count();let owner=target.cast::<Self>();if index<semantic{return unsafe{NativeReceivingEffect::<E>::vacant_field_size(std::ptr::addr_of_mut!((*owner).semantic).cast(),index)}}if index<semantic+metadata{return unsafe{NativeReceivingEffect::<ValueError>::vacant_field_size(std::ptr::addr_of_mut!((*owner).metadata).cast(),index-semantic)}}match index-semantic-metadata{0=>Some(std::mem::size_of::<Option<semio_framework_value_control_contract::OriginalWorkBindingIdentity>>()),1=>Some(std::mem::size_of::<Option<RetainedCloneStep>>()),2=>Some(std::mem::size_of::<Option<semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding>>()),3|4=>Some(std::mem::size_of::<Option<semio_framework_value_control_contract::OriginalConstructionCompletion>>()),5=>Some(std::mem::size_of::<Option<NativeResidentSuccessProducer<E>>>()),6=>Some(std::mem::size_of::<Option<OriginalEffectAuthority<NativeResidentSuccessProducer<E>>>>()),7=>Some(std::mem::size_of::<Option<(semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,bool)>>()),_=>None}}
  /// 🪑️ Writes one vacant field without moving an initialized owner.
  ///
  /// # Safety
  /// The pointer must address aligned, writable storage, and each field may be written once.
  pub unsafe fn write_vacant_field(target:*mut std::mem::MaybeUninit<Self>,index:usize)->bool{let semantic=NativeReceivingEffect::<E>::vacant_field_count();let metadata=NativeReceivingEffect::<ValueError>::vacant_field_count();let owner=target.cast::<Self>();if index<semantic{return unsafe{NativeReceivingEffect::<E>::write_vacant_field(std::ptr::addr_of_mut!((*owner).semantic).cast(),index)}}if index<semantic+metadata{return unsafe{NativeReceivingEffect::<ValueError>::write_vacant_field(std::ptr::addr_of_mut!((*owner).metadata).cast(),index-semantic)}}unsafe{match index-semantic-metadata{0=>std::ptr::addr_of_mut!((*owner).semantic_binding).write(None),1=>std::ptr::addr_of_mut!((*owner).destination).write(None),2=>std::ptr::addr_of_mut!((*owner).metadata_binding).write(None),3=>std::ptr::addr_of_mut!((*owner).failure_completion).write(None),4=>std::ptr::addr_of_mut!((*owner).failure_retry).write(None),5=>std::ptr::addr_of_mut!((*owner).seed).write(Some(NativeResidentSuccessProducer(std::marker::PhantomData))),6=>std::ptr::addr_of_mut!((*owner).authority).write(None),7=>std::ptr::addr_of_mut!((*owner).closing).write(None),_=>return false}}true}
  /// 🔭️ Observes the actual private semantic frame phase.
  pub fn semantic_phase(&self)->NativeReceivingEffectPhase{self.semantic.phase()}
  pub fn metadata_phase(&self)->NativeReceivingEffectPhase{self.metadata.phase()}
  /// ⏳️ Reports whether the private semantic frame retains an unfinished action.
  pub fn semantic_pending(&self)->bool{self.semantic.has_pending_recovery()&&!self.semantic.transfer_ready()}
  /// ✅️ Reports that the same semantic frame has settled its original actions.
  pub fn semantic_ready(&self)->bool{self.semantic.transfer_ready()}
  /// ✅️ Reports a settled semantic success available for acknowledgement.
  pub fn semantic_success_ready(&self)->bool{self.semantic.resident_success_step().is_some()}
  /// 🔄️ Reports a paid, bound owner ready for another semantic action.
  pub fn reusable(&self)->bool{self.semantic_binding.is_some()&&self.seed.is_some()&&self.authority.is_none()&&self.destination.is_none()&&self.metadata_binding.is_none()&&self.failure_completion.is_none()&&self.failure_retry.is_none()&&self.closing.is_none()&&self.semantic.has_no_retained_custody()&&self.metadata.has_no_retained_custody()}
  /// 🪢️ Reports whether the vacant owner needs its original paid binding.
  pub fn binding_needed(&self)->bool{self.bind_semantic_demand().is_ok()}
  /// 🏭️ Reports whether the actual producer can be prepared under a paid action.
  pub fn authority_preparation_needed(&self)->bool{self.prepare_authority_demand().is_ok()}
  /// 🧾️ Reports an original binding, preparation or close Post awaiting proof.
  pub fn source_post_pending(&self)->bool{self.closing.is_some()}
  /// ⏳️ Reports an unfinished private acknowledgement action.
  pub fn acknowledgement_pending(&self)->bool{self.metadata.has_pending_recovery()&&!self.metadata.transfer_ready()}
  /// ✅️ Reports that the private acknowledgement actions have settled.
  pub fn acknowledgement_ready(&self)->bool{self.metadata.transfer_ready()}
 /// 🧮️ Reports a settled acknowledgement whose nested child work is not yet reported, so it must settle before any outcome transfer.
  pub fn acknowledgement_reporting(&self)->bool{self.metadata.transfer_ready()&&self.metadata.child_work_unreported()}
 /// 🧮️ Reports a settled semantic frame whose nested child work is not yet reported.
 pub fn semantic_reporting(&self)->bool{self.semantic.transfer_ready()&&self.semantic.child_work_unreported()}
 /// 📏️ Quotes the acknowledgement turn: the retained request while pending, else the resident success ack plus its binding extent.
  pub fn acknowledgement_demand(&self)->Result<RetirementDemand,ValueError>{if self.metadata.has_pending_recovery(){return Ok(self.metadata.pending_request().ok_or_else(||ValueError::invariant("acknowledgement request absent"))?.0)}let mut demand=self.semantic.resident_success_ack_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding>>()).ok_or_else(||ValueError::invariant("acknowledgement binding extent overflow"))?;Ok(demand)}
  /// 📐️ Quotes binding the vacant owner to one original Work and Source.
  pub fn bind_semantic_demand(&self)->Result<RetirementDemand,ValueError>{if self.semantic_binding.is_some()||self.closing.is_some()||self.failure_owner().is_some()||self.seed.is_none()||self.authority.is_some()||!self.semantic.has_no_retained_custody()||!self.metadata.has_no_retained_custody(){return Err(ValueError::invariant("semantic binding is not vacant"))}Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<semio_framework_value_control_contract::OriginalWorkBindingIdentity>>()+std::mem::size_of::<Option<(semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,bool)>>(),depth:1,..Default::default()})}
  /// 🪢️ Records the genuine Source binding under its separately funded action.
  pub fn bind_semantic_into<'r>(&mut self,binding:semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{let demand=match self.bind_semantic_demand(){Ok(demand)=>demand,Err(error)=>return Ok(reply.complete(Err(error)))};if !binding.matches_effect(effect){return Ok(reply.complete(Err(ValueError::invariant("semantic binding Source changed"))))}if !semio_framework_value_control_contract::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(semio_framework_value_control_contract::ValueRefusalKind::WorkLimit,"semantic binding Work exceeded"))))}self.semantic_binding=Some(semio_framework_value_control_contract::OriginalWorkBindingIdentity::from_effect(effect));self.closing=Some((binding,false));Ok(reply.complete(Ok(RetainedCloneStep::Complete(semio_framework_value_control_contract::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))}
  /// 📐️ Quotes cancellation of a paid binding before an authority exists.
  pub fn cancel_unprepared_binding_demand(&self)->Result<RetirementDemand,ValueError>{if self.semantic_binding.is_none()||self.closing.is_some()||self.seed.is_none()||self.authority.is_some()||self.destination.is_some()||self.failure_owner().is_some()||!self.semantic.has_no_retained_custody()||!self.metadata.has_no_retained_custody(){return Err(ValueError::invariant("semantic binding is not cancellable"))}Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<semio_framework_value_control_contract::OriginalWorkBindingIdentity>>()+std::mem::size_of::<Option<(semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,bool)>>(),depth:1,..Default::default()})}
  /// ↩️ Clears the same unused binding only under its own paid Source action.
  pub fn cancel_unprepared_binding_into<'r>(&mut self,binding:semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{let demand=match self.cancel_unprepared_binding_demand(){Ok(demand)=>demand,Err(error)=>return Ok(reply.complete(Err(error)))};if !binding.matches_effect(effect)||!self.semantic_binding.is_some_and(|original|original.matches_effect(effect)){return Ok(reply.complete(Err(ValueError::invariant("semantic cancellation Source changed"))))}if !semio_framework_value_control_contract::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(semio_framework_value_control_contract::ValueRefusalKind::WorkLimit,"semantic cancellation Work exceeded"))))}self.semantic_binding=None;self.closing=Some((binding,false));Ok(reply.complete(Ok(RetainedCloneStep::Complete(semio_framework_value_control_contract::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))}
  /// 📐️ Quotes paid placement of the actual acknowledgement producer authority.
  pub fn prepare_authority_demand(&self)->Result<RetirementDemand,ValueError>{if self.closing.is_some()||self.failure_owner().is_some()||self.seed.is_none()||self.authority.is_some()||self.semantic_binding.is_none()||(!self.semantic.has_no_retained_custody()&&self.semantic.resident_success_step().is_none()){return Err(ValueError::invariant("acknowledgement producer is not ready"))}Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<NativeResidentSuccessProducer<E>>>()+std::mem::size_of::<Option<OriginalEffectAuthority<NativeResidentSuccessProducer<E>>>>()+std::mem::size_of::<Option<(semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,bool)>>(),depth:1,..Default::default()})}
  /// 🏭️ Places the same native producer only under its paid original effect.
  pub fn prepare_authority_into<'r>(&mut self,binding:semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{let demand=match self.prepare_authority_demand(){Ok(demand)=>demand,Err(error)=>return Ok(reply.complete(Err(error)))};if !binding.matches_effect(effect)||!self.semantic_binding.is_some_and(|original|original.matches_effect(effect)){return Ok(reply.complete(Err(ValueError::invariant("acknowledgement producer Source changed"))))}if !semio_framework_value_control_contract::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(semio_framework_value_control_contract::ValueRefusalKind::WorkLimit,"acknowledgement producer Work exceeded"))))}self.authority=Some(OriginalEffectAuthority::new(self.seed.take().expect("native producer retained")));self.closing=Some((binding,false));Ok(reply.complete(Ok(RetainedCloneStep::Complete(semio_framework_value_control_contract::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))}
  /// 📐️ Quotes the original semantic outcome for separately funded error publication.
  pub fn semantic_transfer_demand(&self)->Result<RetirementDemand,ValueError>{if self.metadata.has_pending_recovery()||self.destination.is_some()||self.closing.is_some()||self.semantic.resident_success_step().is_some(){return Err(ValueError::invariant("semantic failure is not available"))}self.semantic.transfer_demand()}
  /// 🧾️ Reports the settled semantic action's physical progress for the turn that performed it.
 pub fn semantic_settled_progress(&self)->Option<semio_framework_value_control_contract::RetainedCloneProgress>{self.semantic.settled_progress()}
 /// 📤️ Transfers the exact semantic outcome into its real caller-owned slot under the original effect.
  pub fn transfer_semantic_into<'r,F:From<ValueError>>(&mut self,output:&mut Option<crate::NativeReceivingEffectOutcome<E>>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,F>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,F>,ValueError>{if self.metadata.has_pending_recovery()||self.destination.is_some()||self.closing.is_some()||self.semantic.resident_success_step().is_some(){return Ok(reply.complete(Err(ValueError::invariant("semantic failure is not available").into())))}self.semantic.transfer_into(output,effect,reply)}
  /// 👁️ Exposes the result only while the actual successful acknowledgement proof remains resident.
  pub fn result(&self)->Option<&RetainedCloneStep>{if self.failure_owner().is_none()&&matches!(self.metadata.resident_success_step(),Some(RetainedCloneStep::Complete(_))){self.destination.as_ref()}else{None}}
  /// 📐️ Prices the settled acknowledgement metadata before its separate paid retirement.
  pub fn metadata_close_demand(&self)->Result<RetirementDemand,ValueError>{if self.closing.is_some()||self.destination.is_none()||!matches!(self.metadata.resident_success_step(),Some(RetainedCloneStep::Complete(_)))||self.failure_owner().is_some_and(|completion|!completion.is_published()||completion.status()!=Some(semio_framework_value_control_contract::OriginalConstructionAcceptStatus::Refused)){return Err(ValueError::invariant("acknowledgement metadata is not ready"))}let mut demand=self.metadata.resident_success_ack_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(2*std::mem::size_of::<Option<(semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,bool)>>()).ok_or_else(||ValueError::invariant("acknowledgement close extent overflow"))?;Ok(demand)}
  /// 📐️ Prices release of the exact idle producer and its resident success slot.
  pub fn authority_close_demand(&self)->Result<RetirementDemand,ValueError>{if self.closing.is_some()||self.authority.is_none()||!self.semantic.has_no_retained_custody()||!self.metadata.has_no_retained_custody(){return Err(ValueError::invariant("acknowledgement authority is not ready"))}let mut demand=OriginalEffectAuthority::<NativeResidentSuccessProducer<E>>::producer_transfer_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<RetainedCloneStep>>()+std::mem::size_of::<Option<semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding>>()+std::mem::size_of::<Option<semio_framework_value_control_contract::OriginalWorkBindingIdentity>>()).and_then(|bytes|bytes.checked_add(2*std::mem::size_of::<Option<(semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,bool)>>())).ok_or_else(||ValueError::invariant("acknowledgement close extent overflow"))?;Ok(demand)}
  /// 🧾️ Retires metadata under the actual separately issued construction action.
  pub fn close_metadata_into<'r>(&mut self,binding:semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
   let demand=match self.metadata_close_demand(){Ok(demand)=>demand,Err(error)=>return Ok(reply.complete(Err(error)))};if !binding.matches_effect(effect){return Ok(reply.complete(Err(ValueError::invariant("acknowledgement metadata Source changed"))))}if !semio_framework_value_control_contract::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
   let mut discarded=None;match self.metadata.retire_resident_success_into(&mut discarded,effect){Ok(Some(mut progress))=>{progress.copied_bytes=demand.copy_bytes;self.closing=Some((binding,false));Ok(reply.complete(Ok(RetainedCloneStep::Complete(progress))))},Ok(None)=>Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))),Err(error)=>Ok(reply.complete(Err(error)))}
  }
  /// 📐️ Quotes the same producer's paid return into its original resident seed slot.
  pub fn rearm_authority_demand(&self)->Result<RetirementDemand,ValueError>{if self.closing.is_some()||self.seed.is_some()||self.authority.is_none()||self.destination.is_none()||self.semantic_binding.is_none()||self.failure_owner().is_some()||!self.semantic.has_no_retained_custody()||!self.metadata.has_no_retained_custody(){return Err(ValueError::invariant("acknowledgement producer is not reusable"))}let mut demand=OriginalEffectAuthority::<NativeResidentSuccessProducer<E>>::producer_transfer_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<RetainedCloneStep>>()+std::mem::size_of::<Option<semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding>>()+2*std::mem::size_of::<Option<(semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,bool)>>()).ok_or_else(||ValueError::invariant("acknowledgement rearm extent overflow"))?;Ok(demand)}
  /// 🔄️ Retains the same native producer and original Work binding through its rearm Post.
  pub fn rearm_authority_into<'r>(&mut self,binding:semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{let demand=match self.rearm_authority_demand(){Ok(demand)=>demand,Err(error)=>return Ok(reply.complete(Err(error)))};if !binding.matches_effect(effect)||!self.semantic_binding.is_some_and(|original|original.matches_effect(effect)){return Ok(reply.complete(Err(ValueError::invariant("acknowledgement rearm Source changed"))))}if !semio_framework_value_control_contract::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}let original_binding=self.metadata_binding.ok_or_else(||ValueError::invariant("acknowledgement original binding absent"))?;let context=(&mut self.semantic,&mut self.destination,&mut self.metadata_binding,Some(original_binding));let turn=OriginalEffectAuthority::transfer_producer(&mut self.authority,&context,&mut self.seed,effect);match turn.result{Ok(Some(mut progress))=>{self.destination=None;self.metadata_binding=None;progress.copied_bytes=demand.copy_bytes;self.closing=Some((binding,true));Ok(reply.complete(Ok(RetainedCloneStep::Complete(progress))))},Ok(None)=>Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))),Err(error)=>Ok(reply.complete(Err(error)))}}
  /// 📤️ Transfers and retires the exact idle producer after metadata Post is accepted.
  pub fn close_authority_into<'r>(&mut self,binding:semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
   let demand=match self.authority_close_demand(){Ok(demand)=>demand,Err(error)=>return Ok(reply.complete(Err(error)))};if !binding.matches_effect(effect)||self.semantic_binding.is_some_and(|original|!original.matches_effect(effect)){return Ok(reply.complete(Err(ValueError::invariant("acknowledgement authority Source changed"))))}if !semio_framework_value_control_contract::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
   let mut producer=None;let original_binding=self.metadata_binding.unwrap_or(binding);let context=(&mut self.semantic,&mut self.destination,&mut self.metadata_binding,Some(original_binding));let turn=OriginalEffectAuthority::transfer_producer(&mut self.authority,&context,&mut producer,effect);match turn.result{Ok(Some(mut progress))=>{drop(producer.take());self.destination=None;self.metadata_binding=None;self.semantic_binding=None;progress.copied_bytes=demand.copy_bytes;self.closing=Some((binding,true));Ok(reply.complete(Ok(RetainedCloneStep::Complete(progress))))},Ok(None)=>Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))),Err(error)=>Ok(reply.complete(Err(error)))}
  }
  /// 🪓️ Reports a settled semantic frame that no resident success acknowledgement can retire.
  fn semantic_settled_discard(&self)->bool{self.semantic.settled_discard_demand().is_ok()}
  /// 🪓️ Reports a settled metadata frame that no resident success acknowledgement can retire.
  fn metadata_settled_discard(&self)->bool{self.metadata.settled_discard_demand().is_ok()}
  /// 🪓️ Selects the next effect-only cancellation phase of a never-posted or already-settled acknowledgement.
  fn cancel_phase(&self)->Result<u8,ValueError>{if self.closing.is_some()||self.failure_owner().is_some_and(|completion|!completion.is_published()||completion.status()!=Some(semio_framework_value_control_contract::OriginalConstructionAcceptStatus::Refused))||(self.metadata.has_pending_recovery()&&!self.metadata.transfer_ready()){return Err(ValueError::invariant("acknowledgement Post must settle before cancellation"))}Ok(if !self.semantic.has_no_retained_custody(){if self.semantic.transfer_ready()&&self.semantic_settled_discard(){7}else{1}}else if !self.metadata.has_no_retained_custody(){if self.metadata.transfer_ready()&&self.metadata_settled_discard(){8}else{2}}else if self.destination.is_some(){3}else if self.metadata_binding.is_some(){4}else if self.authority.is_some(){5}else if self.semantic_binding.is_some(){6}else{0})}
  /// 📐️ Quotes exactly the next cancellation phase; every phase is one funded effect action.
  pub fn cancel_demand(&self)->Result<RetirementDemand,ValueError>{let header=|bytes:usize|RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};match self.cancel_phase()?{1=>self.semantic.resident_success_ack_demand(),2=>self.metadata.resident_success_ack_demand(),7=>self.semantic.settled_discard_demand(),8=>self.metadata.settled_discard_demand(),3=>Ok(header(std::mem::size_of::<Option<RetainedCloneStep>>())),4=>Ok(header(std::mem::size_of::<Option<semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding>>())),5=>self.authority_close_demand(),6=>Ok(header(std::mem::size_of::<Option<semio_framework_value_control_contract::OriginalWorkBindingIdentity>>())),_=>Err(ValueError::invariant("acknowledgement has nothing to cancel"))}}
  /// 🪓️ Reports that the acknowledgement still holds custody that retirement must cancel.
  pub fn cancel_needed(&self)->bool{!self.terminal_is_empty()}
  /// 🪓️ Discards one phase of unposted metadata or releases settled custody through the retirement effect, never publishing a Post.
  pub fn cancel_into<'r>(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
   let phase=self.cancel_phase()?;let demand=self.cancel_demand()?;
   if !semio_framework_value_control_contract::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
   let receipt=semio_framework_value_control_contract::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
   let progress=match phase{
    1=>{let mut discarded=None;match self.semantic.retire_resident_success_into(&mut discarded,effect){Ok(Some(mut progress))=>{progress.copied_bytes=demand.copy_bytes;progress},Ok(None)=>return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))),Err(error)=>return Ok(reply.complete(Err(error)))}},
    2=>{let mut discarded=None;match self.metadata.retire_resident_success_into(&mut discarded,effect){Ok(Some(mut progress))=>{progress.copied_bytes=demand.copy_bytes;progress},Ok(None)=>return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))),Err(error)=>return Ok(reply.complete(Err(error)))}},
    7=>match self.semantic.discard_settled_into(effect){Ok(Some(progress))=>progress,Ok(None)=>return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))),Err(error)=>return Ok(reply.complete(Err(error)))},
    8=>match self.metadata.discard_settled_into(effect){Ok(Some(progress))=>progress,Ok(None)=>return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))),Err(error)=>return Ok(reply.complete(Err(error)))},
    5=>{let mut producer=None;let context=(&mut self.semantic,&mut self.destination,&mut self.metadata_binding,None);let turn=OriginalEffectAuthority::transfer_producer(&mut self.authority,&context,&mut producer,effect);match turn.result{Ok(Some(mut progress))=>{drop(producer.take());progress.copied_bytes=demand.copy_bytes;progress},Ok(None)=>return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))),Err(error)=>return Ok(reply.complete(Err(error)))}},
    _=>{if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(semio_framework_value_control_contract::ValueRefusalKind::WorkLimit,"acknowledgement cancellation Work exceeded"))))}match phase{3=>self.destination=None,4=>self.metadata_binding=None,_=>self.semantic_binding=None}receipt}
   };
   Ok(reply.complete(Ok(RetainedCloneStep::Progress(progress))))
  }
  /// 🛂️ Authenticates the exact accepted Source Post before another teardown phase.
  pub fn accept_close(&mut self,proof:&semio_framework_value_native_outcome::OriginalConstructionAcceptedProof<'_>)->Result<bool,ValueError>{let Some((binding,_))=self.closing else{return Ok(false)};if proof.action_identity()!=binding.action()||proof.work_binding()!=binding.work()||proof.work_action()!=binding.work_action(){return Err(ValueError::invariant("acknowledgement close proof changed"))}self.closing=None;Ok(true)}
  /// 📏️ Quotes taking the exact published refused metadata Post into this actor.
  pub fn refuse_close_demand(&self)->Result<RetirementDemand,ValueError>{if self.closing.is_none()||self.failure_owner().is_some(){return Err(ValueError::invariant("acknowledgement has no vacant refused Post owner"))}Ok(RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<semio_framework_value_control_contract::OriginalConstructionCompletion>>()+std::mem::size_of::<Option<(semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,bool)>>(),depth:1,..Default::default()})}
  /// 🛑️ Retains the exact published refusal before allowing paid cancellation of the already performed metadata action.
  pub fn refuse_close_into<'r>(&mut self,loan:&semio_framework_value_control_contract::OriginalConstructionLoan<'_>,work:&semio_framework_value_control_contract::OriginalWorkBorrow<'_>,proof:&semio_framework_value_control_contract::OriginalWorkActionProof,completion:&mut Option<semio_framework_value_control_contract::OriginalConstructionCompletion>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
   let demand=match self.refuse_close_demand(){Ok(demand)=>demand,Err(error)=>return Ok(reply.complete(Err(error)))};let(binding,_)=self.closing.ok_or_else(||ValueError::invariant("acknowledgement refused Post binding absent"))?;
   if !binding.work().matches_effect(effect){return Ok(reply.complete(Err(ValueError::invariant("acknowledgement refusal Source changed"))))}
   let handoff=match semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding::from_effect(effect){Ok(binding)=>binding,Err(error)=>return Ok(reply.complete(Err(error)))};
   let matches={let Some(completion)=completion.as_ref()else{return Ok(reply.complete(Err(ValueError::invariant("acknowledgement refused Post absent"))))};let Some(published)=semio_framework_value_native_outcome::OriginalConstructionPublishedProof::authenticate(loan,completion,work,proof)? else{return Ok(reply.complete(Err(ValueError::invariant("acknowledgement refusal proof changed"))))};published.status()==semio_framework_value_control_contract::OriginalConstructionAcceptStatus::Refused&&published.action_identity()==binding.action()&&published.work_binding()==binding.work()&&published.work_action()==binding.work_action()};
   if !matches{return Ok(reply.complete(Err(ValueError::invariant("acknowledgement refusal proof changed"))))}if !semio_framework_value_control_contract::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(semio_framework_value_control_contract::ValueRefusalKind::WorkLimit,"acknowledgement refusal custody exceeded Work"))))}self.failure_completion=completion.take();self.closing=Some((handoff,false));Ok(reply.complete(Ok(RetainedCloneStep::Complete(semio_framework_value_control_contract::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
  }
  /// 👁️ Lends the actual published refusal while its completion remains owned here.
  pub fn published_failure_completion(&self)->Option<&semio_framework_value_control_contract::OriginalConstructionCompletion>{self.failure_owner().filter(|completion|completion.is_published()&&completion.status()==Some(semio_framework_value_control_contract::OriginalConstructionAcceptStatus::Refused))}
  /// ⚠️ Borrows the exact published acknowledgement Post refusal while this actor owns it.
  fn failure_owner(&self)->Option<&semio_framework_value_control_contract::OriginalConstructionCompletion>{self.failure_completion.as_ref().or(self.failure_retry.as_ref())}
  pub fn failure(&self)->Option<&ValueError>{self.failure_owner()?.refusal()}
  /// 🧾️ Settles the original acknowledgement Work before its refused receipt payout.
  pub fn prepare_failure_payout(&mut self,control:&mut NativeDecodeControl<'_>)->Result<(),ValueError>{self.metadata.finish_child_work_for_payout(control)}
  /// 📦️ Stages the exact refused acknowledgement receipt into this actor under the real payout.
  pub fn stage_failure_with_loan(&mut self,loan:&semio_framework_value_control_contract::OriginalConstructionLoan<'_>,payout:&semio_framework_value_control_contract::OriginalConstructionAction,effect:&mut crate::RetainedAllocationEffect<'_>)->semio_framework_value_control_contract::RetainedWorkOutcome<Option<semio_framework_value_control_contract::RetainedCloneProgress>,ValueError>{if self.failure_retry.is_some(){return semio_framework_value_control_contract::RetainedWorkOutcome{result:Err(ValueError::invariant("acknowledgement failure slot occupied")),work:0}}self.metadata.stage_receipt_completion_with_loan(loan,payout,&mut self.failure_completion,effect)}
  /// 🔁️ Restages the same sealed error after the separately published original payout refusal.
  pub fn retry_failure_with_loan(&mut self,loan:&semio_framework_value_control_contract::OriginalConstructionLoan<'_>,refusal:&semio_framework_value_control_contract::OriginalConstructionCompletion,payout:&semio_framework_value_control_contract::OriginalConstructionAction,effect:&mut crate::RetainedAllocationEffect<'_>)->semio_framework_value_control_contract::RetainedWorkOutcome<Option<semio_framework_value_control_contract::RetainedCloneProgress>,ValueError>{let witness=match loan.witness(payout){Ok(witness)=>witness,Err(error)=>return semio_framework_value_control_contract::RetainedWorkOutcome{result:Err(error),work:0}};if self.failure_completion.is_some(){loan.restage_completion(&mut self.failure_completion,&mut self.failure_retry,refusal,&witness,effect)}else{loan.restage_completion(&mut self.failure_retry,&mut self.failure_completion,refusal,&witness,effect)}}
  /// 🛂️ Publishes only the exact payout action and Work proof recorded inside the original completion.
  pub fn publish_failure(&mut self,loan:&semio_framework_value_control_contract::OriginalConstructionLoan<'_>,payout:&mut semio_framework_value_control_contract::OriginalConstructionAction,work:&semio_framework_value_control_contract::OriginalWorkBorrow<'_>,proof:&semio_framework_value_control_contract::OriginalWorkActionProof)->Result<bool,ValueError>{let completion=if self.failure_completion.is_some(){self.failure_completion.as_mut()}else{self.failure_retry.as_mut()}.ok_or_else(||ValueError::invariant("acknowledgement failure completion absent"))?;loan.publish_completion(completion,payout,work,proof)}
  /// 🔗️ Reconciles that same published refusal without moving or replacing its original error.
  pub fn reconcile_failure(&mut self,control:&mut NativeDecodeControl<'_>)->Result<(),ValueError>{let completion=self.failure_completion.as_ref().or(self.failure_retry.as_ref()).ok_or_else(||ValueError::invariant("acknowledgement failure completion absent"))?;let binding=self.metadata_binding.ok_or_else(||ValueError::invariant("acknowledgement original binding absent"))?;self.metadata.prepare_refused_transfer(control,completion,binding)}
  /// 📐️ Prices the exact published failure owner and a resident close binding.
  pub fn failure_close_demand(&self)->Result<RetirementDemand,ValueError>{if self.closing.is_some()||self.metadata.phase()!=NativeReceivingEffectPhase::Empty||self.authority.is_some()||self.destination.is_some(){return Err(ValueError::invariant("acknowledgement failure is not ready to retire"))}let completion=self.failure_owner().ok_or_else(||ValueError::invariant("acknowledgement failure completion absent"))?;if !completion.is_published(){return Err(ValueError::invariant("acknowledgement failure remains sealed"))}let mut demand=completion.release_demand();demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<(semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,bool)>>()).ok_or_else(||ValueError::invariant("acknowledgement failure extent overflow"))?;Ok(demand)}
  /// ♻️ Explicitly retires the observed failure and retains the exact pending Source action.
  pub fn close_failure_into<'r>(&mut self,binding:semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding,loan:&mut semio_framework_value_control_contract::OriginalConstructionLoan<'_>,payout:&semio_framework_value_control_contract::OriginalConstructionEffectProof,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{let demand=match self.failure_close_demand(){Ok(demand)=>demand,Err(error)=>return Ok(reply.complete(Err(error)))};if !binding.matches_effect(effect)||payout.identity()!=binding.action(){return Ok(reply.complete(Err(ValueError::invariant("acknowledgement failure Source changed"))))}if !semio_framework_value_control_contract::retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}let slot=if self.failure_completion.is_some(){&mut self.failure_completion}else{&mut self.failure_retry};let turn=loan.retire_completion_recording(slot,payout,&mut self.closing,(binding,true),effect);match turn.result{Ok(Some(progress))=>Ok(reply.complete(Ok(RetainedCloneStep::Complete(progress)))),Ok(None)=>Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))),Err(error)=>Ok(reply.complete(Err(error)))}}
  /// 🏁️ Reports terminality only after both real accepted Source Posts.
  pub fn terminal_is_empty(&self)->bool{self.semantic_binding.is_none()&&self.closing.is_none()&&self.destination.is_none()&&self.metadata_binding.is_none()&&self.failure_completion.is_none()&&self.failure_retry.is_none()&&self.authority.is_none()&&self.semantic.has_no_retained_custody()&&self.metadata.has_no_retained_custody()}

 }
 impl<E:NativeReceivingEffectError> Drop for NativeResidentSuccessAck<E>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"resident acknowledgement requires paid Source retirement")}}
 impl NativeDecodeControl<'_>{
  /// 🛂️ Drives the same acknowledgement and retains both its result and Source Post evidence.
  pub fn advance_resident_success<E:NativeReceivingEffectError>(&mut self,actor:&mut NativeResidentSuccessAck<E>)->Result<NativeReceivingEffectState,ValueError>{if actor.closing.is_some()||(actor.metadata.phase()==NativeReceivingEffectPhase::Empty&&actor.destination.is_some()){return Err(ValueError::invariant("acknowledgement close is active"))}let demand=actor.acknowledgement_demand()?;let authority=actor.authority.as_mut().ok_or_else(||ValueError::invariant("acknowledgement authority already retired"))?;let state=self.drive_original_effect_bound_with(demand,1,&mut actor.metadata,authority,|_,effect,authority,action,binding|authority.drive(&mut (&mut actor.semantic,&mut actor.destination,&mut actor.metadata_binding,Some(*binding)),effect,action),false,false)?;if let NativeReceivingEffectState::Ready{work}=state{if let Some(failure)=actor.metadata.child_failure(){return Err(failure)}if actor.metadata.child_work().is_none(){let released=actor.metadata.take(self)?;if let Err(failure)=released.result{if failure.child.is_some()||failure.producer_refusal.is_some()||failure.work_refusal.is_some(){return Err(ValueError::invariant("acknowledgement refused beyond its quote"))}}return Ok(NativeReceivingEffectState::Pending{work:work.checked_add(released.work).ok_or_else(||ValueError::invariant("acknowledgement work overflow"))?})}}Ok(state)}
  /// 🛂️ Drives the one private semantic frame through its actual resident producer.
  pub fn receive_resident_semantic<P>(&mut self,demand:RetirementDemand,maximum_work:u64,owner:&mut NativeResidentSuccessAck<P::Failure>,authority:&mut OriginalEffectAuthority<P>,invoke:impl FnOnce(&mut NativeDecodeControl<'_>,&mut crate::RetainedAllocationEffect<'_>,&mut OriginalEffectAuthority<P>,&mut Option<OriginalEffectAction<RetainedCloneStep,P::Failure>>,&semio_framework_value_native_receiving_frame::NativeReceivingConstructionBinding)->Result<bool,ValueError>)->Result<NativeReceivingEffectState,ValueError> where P:OriginalEffectProducer<Output=RetainedCloneStep>,P::Failure:NativeReceivingEffectError{if owner.metadata.has_pending_recovery()||owner.destination.is_some()||owner.closing.is_some()||owner.failure_owner().is_some(){return Err(ValueError::invariant("acknowledgement already started"))}let binding=semio_framework_value_native_receiving_frame::NativeReceivingEffectHost::original_work(self).binding_identity()?;if owner.semantic_binding!=Some(binding){return Err(ValueError::invariant("semantic Work owner changed"))}self.receive_original_effect_retaining_work_with(demand,maximum_work,&mut owner.semantic,authority,invoke)}
 }
}}
use std::mem::ManuallyDrop;
pub use semio_framework_value_control_contract::{OriginalEffectAction,OriginalEffectAuthority,OriginalEffectCallbackMode,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete};
struct PerformedScope<'turn,H:NativeReceivingEffectHost+?Sized>{control:&'turn mut H,receipt:&'turn mut Option<semio_framework_value_control_contract::OriginalWorkPerformedReceipt>,claim:&'turn mut Option<Result<u128,ValueError>>,action:Option<semio_framework_value_control_contract::OriginalWorkActionIdentity>}
impl<H:NativeReceivingEffectHost+?Sized> Drop for PerformedScope<'_,H>{fn drop(&mut self){let mut work=self.control.original_work();*self.claim=Some(work.claim_performed(self.action,self.receipt).and_then(|()|work.performed_total(self.action)))}}
struct ConstructionMarkerScope<'a>{action:&'a mut OriginalConstructionAction,marker:&'a mut Option<usize>}
impl Drop for ConstructionMarkerScope<'_>{fn drop(&mut self){if self.marker.is_none(){*self.marker=self.action.actual()}}}

fn marker_mismatch(actual:Option<usize>,progress:RetainedCloneProgress)->Option<ValueError>{let differs=match actual{Some(bytes)=>bytes!=progress.retained_capacity_bytes,None=>progress.retained_capacity_bytes!=0};differs.then(||ValueError::literal(ValueRefusalKind::InvariantViolated,"native physical marker differs from retained child capacity").with_retained_progress(progress))}

/// 🚦️ Each pending callback requires its original recipient to resolve its actual outcome.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NativeReceivingEffectPhase{Empty,GrantStarted,Granted,EffectStarted,EffectFinished,ReceiptStarted,Settled}
/// 🧭️ Copy status leaves all original typed outcomes in their resident frame.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum NativeReceivingEffectState{Pending{work:u128},Ready{work:u128}}
/// 🧳️ The complete original receiving result is transferred into its caller-owned slot.
pub type NativeReceivingEffectOutcome<E:NativeReceivingEffectError>=RetainedWorkOutcome<RetainedCloneStep,NativeReceivingEffectFailure<E>>;
/// 🎯️ Projects one actual preborn typed child slot without issuing Source metadata authority.
#[derive(Debug,PartialEq,Eq)]
pub struct NativeEffectCapturePlan{frame:usize,child:usize,extent:usize,error:std::any::TypeId,phase:NativeReceivingEffectPhase}
impl NativeEffectCapturePlan{pub fn frame_identity(&self)->usize{self.frame}pub fn child_destination(&self)->(usize,usize){(self.child,self.extent)}pub fn error_type(&self)->std::any::TypeId{self.error}pub fn phase(&self)->NativeReceivingEffectPhase{self.phase}}
pub use semio_framework_value_native_outcome::{NativeReceivingEffectError,NativeReceivingEffectFailure};
/// 🧬️ Opaque identity of one successful original Work action and its exact Source scope.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct NativeReceivingSuccessIdentity{binding:OriginalWorkBindingIdentity,action:OriginalWorkActionIdentity}
impl NativeReceivingSuccessIdentity{/// 🛂️ Checks only the same genuine Work scope and Source.
 pub fn matches_effect(&self,effect:&RetainedAllocationEffect<'_>)->bool{self.binding.matches_effect(effect)}}
/// 🪢️ The one inline holder of the effect's resident producer action or retained child outcome; the two roles are sequential phases of one effect and never coexist, so the effect keeps a single inline copy of the failure.
pub enum EffectRelay<E:NativeReceivingEffectError>{Empty,Producer(OriginalEffectAction<RetainedCloneStep,E>),Child(RetainedWorkOutcome<RetainedCloneStep,E>)}
impl<E:NativeReceivingEffectError> EffectRelay<E>{
 fn is_producer(&self)->bool{matches!(self,Self::Producer(_))}
 fn child_ref(&self)->Option<&RetainedWorkOutcome<RetainedCloneStep,E>>{match self{Self::Child(turn)=>Some(turn),_=>None}}
 fn take_child(&mut self)->Option<RetainedWorkOutcome<RetainedCloneStep,E>>{match self{Self::Child(_)=>match std::mem::replace(self,Self::Empty){Self::Child(turn)=>Some(turn),_=>None},_=>None}}
 fn set_child(&mut self,turn:RetainedWorkOutcome<RetainedCloneStep,E>){assert!(!self.is_producer(),"a retained child replaces no resident producer");*self=Self::Child(turn)}
 fn unpack_producer(relay:&mut ManuallyDrop<Self>)->Option<OriginalEffectAction<RetainedCloneStep,E>>{match &**relay{Self::Producer(_)=>match std::mem::replace(&mut **relay,Self::Empty){Self::Producer(action)=>Some(action),_=>None},_=>None}}
 fn pack_producer(relay:&mut ManuallyDrop<Self>,producer:Option<OriginalEffectAction<RetainedCloneStep,E>>){if let Some(action)=producer{assert!(matches!(&**relay,Self::Empty),"a resident producer returns to an empty relay");**relay=Self::Producer(action)}}
}
struct ProducerRelayGuard<'a,E:NativeReceivingEffectError>{relay:&'a mut ManuallyDrop<EffectRelay<E>>,producer:Option<OriginalEffectAction<RetainedCloneStep,E>>,reply:Option<Result<RetainedCloneStep,E>>}
impl<'a,E:NativeReceivingEffectError> ProducerRelayGuard<'a,E>{fn new(relay:&'a mut ManuallyDrop<EffectRelay<E>>)->Self{let producer=EffectRelay::unpack_producer(relay);Self{relay,producer,reply:None}}}
impl<E:NativeReceivingEffectError> Drop for ProducerRelayGuard<'_,E>{fn drop(&mut self){if let(Some(action),Some(reply))=(self.producer.as_mut(),self.reply.take()){action.restore_reply(reply)}EffectRelay::pack_producer(self.relay,self.producer.take())}}
/// 🧳️ Keeps actual work and every original callback authority outside the operation stack.
pub struct NativeReceivingEffect<E:NativeReceivingEffectError=ValueError>{ack_identity:Option<NativeReceivingSuccessIdentity>,binding:Option<OriginalWorkBindingIdentity>,ready:bool,settled_progress:RetainedCloneProgress,phase:NativeReceivingEffectPhase,maximum_work:Option<u64>,relay:ManuallyDrop<EffectRelay<E>>,producer_refusal:ManuallyDrop<Option<ValueError>>,recipient:Option<OriginalConstructionIssuerIdentity>,action:Option<OriginalConstructionAction>,demand:RetirementDemand,grant:Option<RetainedCloneGrant>,actual:Option<usize>,unallocated_started:bool,work_settled:bool,work_commit_pending:bool,work_reported:u128,retiring:bool,actual_work:u128,performed:Option<semio_framework_value_control_contract::OriginalWorkPerformedReceipt>,partial_work:ManuallyDrop<Option<semio_framework_value_control_contract::OriginalWorkPartialOutcome>>,work_claim:ManuallyDrop<Option<Result<u128,ValueError>>>,work_proof:Option<semio_framework_value_control_contract::OriginalWorkActionProof>,work_action:Option<semio_framework_value_control_contract::OriginalWorkActionIdentity>,work_issuer:Option<semio_framework_value_control_contract::OriginalWorkIssuerIdentity>,allocation:ManuallyDrop<Option<NativeDecodeAllocationProgress>>,work_refusal:ManuallyDrop<Option<ValueError>>,receipt_primary:ManuallyDrop<OriginalReceivingPrimary>}
/// 🧾️ Charges the work a granted effect closure reports to its actual original receipt before the closure's outcome is retained.
fn charged<E:NativeReceivingEffectError>(effect:&mut RetainedAllocationEffect<'_>,operation:impl FnOnce(&mut Option<usize>,RetainedCloneGrant)->RetainedWorkOutcome<RetainedCloneStep,E>)->RetainedWorkOutcome<RetainedCloneStep,E>{let grant=effect.grant();let turn=operation(effect.actual(),grant);if let Ok(work)=u64::try_from(turn.work){if work>0{let _=effect.performed(work);}}turn}
impl<E:NativeReceivingEffectError> Default for NativeReceivingEffect<E>{fn default()->Self{Self::empty()}}
impl<E:NativeReceivingEffectError> NativeReceivingEffect<E>{/// 🌱️ Creates only vacant native metadata without issuing any authority.
 pub const fn empty()->Self{Self{ack_identity:None,binding:None,ready:false,settled_progress:RetainedCloneProgress{copied_items:0,copied_bytes:0,retained_capacity_bytes:0,released_bytes:0},phase:NativeReceivingEffectPhase::Empty,maximum_work:None,relay:ManuallyDrop::new(EffectRelay::Empty),producer_refusal:ManuallyDrop::new(None),recipient:None,action:None,demand:RetirementDemand{copy_bytes:0,capacity_bytes:0,release_bytes:0,depth:0},grant:None,actual:None,unallocated_started:false,work_settled:false,work_commit_pending:false,work_reported:0,retiring:false,actual_work:0,performed:None,partial_work:ManuallyDrop::new(None),work_claim:ManuallyDrop::new(None),work_proof:None,work_action:None,work_issuer:None,allocation:ManuallyDrop::new(None),work_refusal:ManuallyDrop::new(None),receipt_primary:ManuallyDrop::new(OriginalReceivingPrimary::empty())}}}

macro_rules! empty_native_effect_fields {
 ($($field:ident=$value:expr),+ $(,)?)=>{
  impl<E:NativeReceivingEffectError> NativeReceivingEffect<E>{
   /// 📏️ Number of independently initialized vacant effect fields.
   pub const EMPTY_FIELD_COUNT:usize=[$(stringify!($field)),+].len();
   /// 🧮️ Quotes the two typed moves of one vacant effect field.
   pub fn empty_field_demand(index:usize)->Result<RetirementDemand,ValueError>{
    fn extent<S,T>(_:fn(&S)->&T)->usize{std::mem::size_of::<T>()}
    let fields=[$(2*extent::<Self,_>(|owner|&owner.$field)),+];
    Ok(RetirementDemand{copy_bytes:*fields.get(index).ok_or_else(||ValueError::invariant("vacant receiving field index is invalid"))?,depth:1,..Default::default()})
   }
   /// 🌱️ Places one vacant field in exclusive, uninitialized final storage.
   /// # Safety
   /// The field must be initialized exactly once; the owner may be used or dropped only after every field is initialized.
   pub unsafe fn initialize_empty_field(target:*mut Self,index:usize,bytes:usize)->Result<(),ValueError>{
    if bytes!=Self::empty_field_demand(index)?.copy_bytes{return Err(ValueError::invariant("vacant receiving field quote differs"))}
    let fields:[fn(*mut Self);{[$(stringify!($field)),+].len()}]=[$(|owner|unsafe{std::ptr::addr_of_mut!((*owner).$field).write($value)}),+];
    fields[index](target);Ok(())
   }
  }
 }
}
empty_native_effect_fields!(ack_identity=None,binding=None,ready=false,settled_progress=Default::default(),phase=NativeReceivingEffectPhase::Empty,maximum_work=None,relay=ManuallyDrop::new(EffectRelay::Empty),producer_refusal=ManuallyDrop::new(None),recipient=None,action=None,demand=Default::default(),grant=None,actual=None,unallocated_started=false,work_settled=false,work_commit_pending=false,work_reported=0,retiring=false,actual_work=0,performed=None,partial_work=ManuallyDrop::new(None),work_claim=ManuallyDrop::new(None),work_proof=None,work_action=None,work_issuer=None,allocation=ManuallyDrop::new(None),work_refusal=ManuallyDrop::new(None),receipt_primary=ManuallyDrop::new(OriginalReceivingPrimary::empty()));
impl<E:NativeReceivingEffectError> NativeReceivingEffect<E>{

 pub fn prepare_original<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,demand:RetirementDemand,maximum_work:u64)->Result<bool,ValueError>{
  use NativeReceivingEffectPhase as Phase;
  if self.ack_identity.is_some(){return Err(Self::invalid("preparing an original receiving requires no pending acknowledgement identity"))}
  if self.phase==Phase::Empty{if self.action.is_some()&&self.maximum_work!=Some(maximum_work){return Err(ValueError::invariant("original receiving Work ceiling changed"))}self.maximum_work=Some(maximum_work);self.quote(control,demand)?}else if !self.matches_demand(demand)||self.maximum_work!=Some(maximum_work){return Err(ValueError::invariant("original receiving demand or work ceiling changed"))}
  if self.phase==Phase::GrantStarted&&!self.recover_grant(control)?{return Ok(false)}
  if self.phase==Phase::Granted{match self.prepare_work(control,maximum_work)?{None=>return Ok(false),Some(false)=>self.cancel_unstarted(control)?,Some(true)=>{self.effect_admitted(control)?;self.phase=Phase::EffectStarted;if demand.capacity_bytes!=0{match control.prepare_allocation_effect(demand.capacity_bytes,&self.actual,&mut self.allocation,!self.retiring){NativeDecodeAllocationAdmission::Admitted=>{},NativeDecodeAllocationAdmission::Refused(outcome)=>{self.receipt_primary.native_allocation=Some(outcome);self.phase=Phase::EffectFinished},NativeDecodeAllocationAdmission::Pending=>return Ok(false)}}}}}Ok(true)
 }
 pub fn capture_plan(&self)->NativeEffectCapturePlan{NativeEffectCapturePlan{frame:std::ptr::from_ref(self)as usize,child:std::ptr::from_ref(&*self.relay)as usize,extent:std::mem::size_of::<EffectRelay<E>>(),error:std::any::TypeId::of::<E>(),phase:self.phase}}
 pub fn validate_capture_plan(&self,plan:&NativeEffectCapturePlan)->Result<(),ValueError>{if self.capture_plan().eq(plan){Ok(())}else{Err(ValueError::invariant("native capture declaration differs from its actual retained frame"))}}
 /// 🧾️ Settles only the actual claimed partial receipt through its original Source producer.
 pub fn settle_partial_work<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<bool,ValueError>{
  self.reconcile_performed(control)?;if !self.same_work(control){return Err(Self::invalid("partial work settlement requires the work action of the control's current original work"))}
  if self.partial_work.is_none(){
   if !control.original_work().partial_pending(self.work_action)?{return Ok(true)}
   match control.original_work().settle_partial_into(self.work_action,&mut self.partial_work){Ok(true)=>{},Ok(false)=>return Ok(false),Err(error)=>{self.work_commit_pending=true;if self.work_refusal.is_none(){*self.work_refusal=Some(error);return Err(Self::invalid("partial work settlement was refused by the original work and its refusal is retained by the frame"))}return Err(error)}}
  }
  let(_,_,total,admitted,source)=self.partial_work.take().ok_or_else(||Self::invalid("partial work settlement requires a retained partial work receipt"))?.into_parts();self.actual_work=total;if !admitted&&self.receipt_primary.work_overrun.is_none(){self.receipt_primary.work_overrun=Some(ValueError::literal(ValueRefusalKind::WorkLimit,"original receiving work exceeded its original quote"))}if let Some(error)=source{self.work_commit_pending=true;if self.work_refusal.is_none(){*self.work_refusal=Some(error);return Err(Self::invalid("partial work settlement carried a Source refusal, which the frame retains as its work refusal"))}return Err(error)}Ok(true)

 }
 fn recorded_work(&self)->u128{self.work_claim.as_ref().and_then(|result|result.as_ref().ok()).copied().unwrap_or(self.actual_work)}
 pub fn reconcile_performed<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<(),ValueError>{if let Some(result)=self.work_claim.take(){self.actual_work=result?}if self.performed.is_some(){control.original_work().claim_performed(self.work_action,&mut self.performed)?;self.actual_work=control.original_work().performed_total(self.work_action)?}Ok(())}
 pub fn run_producer<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,grant:RetainedCloneGrant,operation:impl FnOnce(&mut H,&mut crate::RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,E>)->Result<(),ValueError>{
  self.reconcile_performed(control)?;control.original_work().validate_action_source(self.work_action)?;control.original_work().issue_performed(self.work_action,&mut self.performed)?;
  if let Some(state)=self.allocation.as_mut(){state.start_operation()?}else{self.unallocated_started=true}
  let before=self.recorded_work();let maximum=control.pending_work();let mut scope=PerformedScope{control,receipt:&mut self.performed,claim:&mut self.work_claim,action:self.work_action};
  let turn={let sink=scope.receipt.as_mut().expect("original performed receipt issued");let mut effect=crate::RetainedAllocationEffect::new(grant,maximum,&mut self.actual,sink);operation(&mut *scope.control,&mut effect)};drop(scope);
  self.retain_child(turn);self.reconcile_performed(control)?;let actual=self.recorded_work().checked_sub(before).expect("original producer work regressed");eprintln!("DIAGF {} reported={:?} actual={actual}",std::any::type_name::<Self>(),self.relay.child_ref().map(|t|t.work));if self.relay.child_ref().is_some_and(|turn|turn.work!=actual)&&self.receipt_primary.work_refusal.is_none(){self.receipt_primary.work_refusal=Some(ValueError::literal(ValueRefusalKind::InvariantViolated,"receiving work report differs from its original performed receipt"))}Ok(())
 }

 /// 🧳️ Recovers the same resident producer and transfers only its validated original reply.
 pub fn drive_original_producer<P,H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,authority:&mut OriginalEffectAuthority<P>,invoke:impl FnOnce(&mut H,&mut crate::RetainedAllocationEffect<'_>,&mut OriginalEffectAuthority<P>,&mut Option<OriginalEffectAction<RetainedCloneStep,E>>)->Result<bool,ValueError>)->Result<bool,ValueError>where P:OriginalEffectProducer<Output=RetainedCloneStep,Failure=E>{self.drive_original_producer_bound(control,authority,|control,effect,authority,action,_|invoke(control,effect,authority,action))}
 /// 🪪️ Lends frame-authenticated construction evidence to the same original producer callback.
 pub fn drive_original_producer_bound<P,H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,authority:&mut OriginalEffectAuthority<P>,invoke:impl FnOnce(&mut H,&mut crate::RetainedAllocationEffect<'_>,&mut OriginalEffectAuthority<P>,&mut Option<OriginalEffectAction<RetainedCloneStep,E>>,&NativeReceivingConstructionBinding)->Result<bool,ValueError>)->Result<bool,ValueError>where P:OriginalEffectProducer<Output=RetainedCloneStep,Failure=E>{self.drive_original_producer_dyn(control,&mut BoundProducerDrive::<H,P,_>::new(authority,invoke))}
 /// 🪪️ Drives the same resident producer through one erased callback pair so the frame logic is compiled once per host and failure.
 pub fn drive_original_producer_dyn<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,drive:&mut dyn OriginalProducerDrive<H,E>)->Result<bool,ValueError>{
  if self.phase!=NativeReceivingEffectPhase::EffectStarted||self.relay.child_ref().is_some(){return Err(Self::invalid("the original producer runs only in the EffectStarted phase and before any child result is retained"))}
  if !self.settle_partial_work(control)?{return Ok(false)}
  let grant=self.effect_admitted(control)?;let construction=self.construction_binding(control)?;control.original_work().issue_performed(self.work_action,&mut self.performed)?;
  if let Some(state)=self.allocation.as_mut(){state.start_operation()?}else{self.unallocated_started=true}
  let remaining=u128::from(control.pending_work()).saturating_sub(self.recorded_work());let maximum=u64::try_from(remaining).map_err(|_|Self::invalid("remaining original work does not fit the 64-bit work quantum"))?;
  let scope=PerformedScope{control,receipt:&mut self.performed,claim:&mut self.work_claim,action:self.work_action};
  let mut marker=ConstructionMarkerScope{action:self.action.as_mut().ok_or_else(||Self::invalid("the original producer requires the frame's construction action"))?,marker:&mut self.actual};if marker.action.identity()!=construction.action()||marker.action.actual()!=*marker.marker{return Err(Self::invalid("the original producer requires its construction marker to match the granted action identity and actual extent"))}let invoked={let sink=scope.receipt.as_mut().expect("original performed receipt issued");let recipient=scope.control.construction()?;let proof=recipient.effect_proof(&*marker.action)?;let mut full_effect=recipient.effect_for_action(&mut *marker.action,maximum,sink)?;drop(recipient);let mut effect=full_effect.reborrow(grant,maximum)?;if effect.construction_action()!=Some(construction.action()){return Err(Self::invalid("the original producer requires its effect to carry the granted construction action"))}{let mut guard=ProducerRelayGuard::new(&mut self.relay);drive.invoke_with_proof(&mut *scope.control,&mut effect,&mut guard.producer,&construction,&proof)}};drop(marker);drop(scope);
  self.reconcile_performed(control)?;
  if let Err(error)=invoked{if self.producer_refusal.is_some(){return Err(error)}*self.producer_refusal=Some(error);return Ok(false)}
  if !self.settle_partial_work(control)?{return Ok(false)}
  let result={let mut guard=ProducerRelayGuard::new(&mut self.relay);
   let moved=match guard.producer.as_mut(){Some(action)=>action.transfer_reply(&mut guard.reply),None=>Err(Self::invalid("the original producer must stay resident until its reply is transferred"))};
   if !moved?{return Ok(false)}
   drive.finish(&mut guard.producer)?;
   guard.reply.take().ok_or_else(||Self::invalid("the original producer must have transferred its reply before the child result is retained"))?
  };self.retain_child(RetainedWorkOutcome{result,work:self.recorded_work()});Ok(true)
 }

 /// 🪪️ Borrows only the opaque identity of this frame’s actual resident construction action.
 pub fn original_action_identity(&self)->Option<OriginalConstructionActionIdentity>{self.action.as_ref().map(OriginalConstructionAction::identity)}
 /// 🔭️ Returns the precise callback boundary held by the original frame.
 pub fn phase(&self)->NativeReceivingEffectPhase{self.phase}
 /// 🛟️ Loans the actual unsettled frame so its original control can resolve callbacks before close.
 /// 🪹️ Checks the actual resident custody, including actions installed before the phase changes.
 pub fn has_no_retained_custody(&self)->bool{self.phase==NativeReceivingEffectPhase::Empty&&self.ack_identity.is_none()&&!self.ready&&!self.unallocated_started&&!self.work_settled&&!self.work_commit_pending&&!self.retiring&&self.actual_work==0&&self.work_reported==0&&self.settled_progress==RetainedCloneProgress::default()&&!self.relay.is_producer()&&self.producer_refusal.is_none()&&self.action.is_none()&&self.grant.is_none()&&self.actual.is_none()&&self.performed.is_none()&&self.partial_work.is_none()&&self.work_claim.is_none()&&self.work_proof.is_none()&&self.work_action.is_none()&&self.allocation.is_none()&&self.receipt_primary.native_allocation.is_none()&&self.relay.child_ref().is_none()&&self.receipt_primary.quote_refusal.is_none()&&self.receipt_primary.primary.is_none()&&self.work_refusal.is_none()&&self.receipt_primary.work_refusal.is_none()&&self.receipt_primary.work_overrun.is_none()&&self.receipt_primary.receipt_refusal.is_none()&&self.receipt_primary.is_empty()}
 pub fn has_pending_recovery(&self)->bool{!self.has_no_retained_custody()}
 pub fn pending_recovery(&mut self)->Option<&mut Self>{if self.has_pending_recovery(){Some(self)}else{None}}
 /// 📏️ Checks the exact demand retained before the original grant callback.
 /// 📏️ Borrows the retained original demand without inspecting the source.
 pub fn pending_demand(&self)->Option<RetirementDemand>{self.has_pending_recovery().then_some(self.demand)}
 /// 🧾️ Observes the same demand and Work ceiling already frozen before Source callbacks.
 pub fn pending_request(&self)->Option<(RetirementDemand,u64)>{self.has_pending_recovery().then_some(self.maximum_work).flatten().map(|work|(self.demand,work))}

 pub fn matches_demand(&self,demand:RetirementDemand)->bool{self.demand==demand}
 /// 📏️ Returns the actual effect marker retained through an unwind.
 pub fn actual(&self)->Option<usize>{self.actual}
 /// 🧾️ Reads the submitted physical receipt without replacing the original child progress.
 pub fn construction_progress(&self)->Option<RetainedCloneProgress>{self.action.as_ref().and_then(OriginalConstructionAction::progress)}
 /// 🧾️ Observes only the actual recorded construction verdict while the frame owns its action.
 pub fn recorded_receipt_status(&self)->Option<OriginalConstructionAcceptStatus>{self.action.as_ref().and_then(OriginalConstructionAction::recorded_accept_status)}
 /// 🪪️ Lends the same validated granted construction action before the original producer enters.
 pub fn with_granted_construction<H:NativeReceivingEffectHost+?Sized,R>(&self,control:&mut H,operation:impl FnOnce(&OriginalConstructionActionWitness<'_>)->R)->Result<R,ValueError>{
  if self.phase!=NativeReceivingEffectPhase::EffectStarted||!self.same_work(control){return Err(Self::invalid("granted construction access requires the EffectStarted phase and the control's own work action"))}
  let binding=control.original_work().binding_identity()?;if self.binding!=Some(binding){return Err(Self::invalid("granted construction access requires the control's work binding to equal the frame's recorded binding"))}
  let action=self.action.as_ref().ok_or_else(||Self::invalid("granted construction access requires the frame's construction action"))?;let loan=control.construction()?;let witness=loan.witness(action)?;
  if witness.phase()!=OriginalConstructionPhase::Granted||Some(witness.grant().ok_or_else(||Self::invalid("granted construction access requires its witness to carry the issued grant"))?)!=self.grant||witness.work_binding()!=binding||witness.source_turn().is_some_and(|source|Some(source)!=binding.source_turn()){return Err(Self::invalid("granted construction access requires a Granted witness with the frame's grant, the control's work binding and the same Source turn"))}
  Ok(operation(&witness))
 }
 /// 🧬️ Copies only evidence made from this frame's validated actual granted action.
 pub fn construction_binding<H:NativeReceivingEffectHost+?Sized>(&self,control:&mut H)->Result<NativeReceivingConstructionBinding,ValueError>{let work_action=self.work_action.ok_or_else(||Self::invalid("construction binding requires the frame's work action"))?;self.with_granted_construction(control,|witness|NativeReceivingConstructionBinding{action:witness.identity(),work:witness.work_binding(),work_action,source:witness.work_binding().source_turn(),grant:witness.grant().expect("granted witness")})}
 /// ⏱️ Borrows the actual retained child work without transferring its outcome.
 pub fn child_work(&self)->Option<u128>{self.relay.child_ref().map(|_|self.recorded_work())}
 /// 🚨️ Names the typed failure a settled child carries so a metadata frame never buries it.
 pub fn child_failure(&self)->Option<ValueError>{let failure=self.relay.child_ref()?.result.as_ref().err()?;Some(failure.cause().cloned().unwrap_or_else(||ValueError::invariant("acknowledgement metadata child failed")))}
 /// 🧾️ Borrows the original finished Work proof without transferring or recreating it.
 pub fn finished_work_proof(&self)->Option<&OriginalWorkActionProof>{self.work_proof.as_ref().filter(|proof|proof.is_finished())}
 /// 🔐️ Checks the actual retained Work binding against a paid effect.
 pub fn matches_work_effect(&self,effect:&RetainedAllocationEffect<'_>)->bool{self.binding.is_some_and(|binding|binding.matches_effect(effect))}
 /// 🧾️ Reports whether the original work reservation has already settled.
 pub fn work_is_settled(&self)->bool{self.work_settled}
 /// 🔁️ Reports whether the original work settlement still needs its issuer.
 pub fn work_commit_is_pending(&self)->bool{self.work_commit_pending}
 /// 🧮️ Reports recorded child work that its original caller has not yet received.
 pub fn child_work_unreported(&self)->bool{self.relay.child_ref().is_some()&&self.recorded_work()!=self.work_reported}
 /// 📐️ Quotes discarding a settled frame that is not a resident success; it is one transfer-sized action.
 pub fn settled_discard_demand(&self)->Result<RetirementDemand,ValueError>{if !self.transfer_ready()||self.resident_success(){return Err(Self::invalid("the settled discard demand requires a settled frame that is not a resident success"))}self.transfer_demand()}
 /// ⛽️ Quotes the Work of one settled discard: its transfer action plus every child unit not yet reported to the caller.
 pub fn settled_discard_work_demand(&self)->Result<u64,ValueError>{self.settled_discard_demand()?;let unreported=self.recorded_work().checked_sub(self.work_reported).ok_or_else(||Self::invalid("original action work regressed"))?;let unreported=u64::try_from(unreported).map_err(|_|Self::invalid("the settled discard work does not fit the Work range"))?;unreported.checked_add(self.transfer_work_demand()).ok_or_else(||Self::invalid("the settled discard work does not fit the Work range"))}
 /// 🪓️ Discards one settled non-success frame, charging its unreported child Work to the same paid effect so the receipt stays exact.
 pub fn discard_settled_into(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{let demand=self.settled_discard_demand()?;let work=self.settled_discard_work_demand()?;if !self.binding.is_some_and(|binding|binding.matches_effect(effect)){return Err(Self::invalid("discarding a settled frame requires a binding matching the effect"))}if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None)}if !effect.performed(work)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"settled frame discard exceeded its original Work"))}self.claim_child_work();if self.work_proof.as_ref().is_some_and(|proof|proof.is_finished()){drop(self.work_proof.take())}drop(self.take_assembled());Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
 /// 🧮️ Transfers a retained child work observation to its original caller only once.
 pub fn claim_child_work(&mut self)->u128{let total=self.recorded_work();let delta=total.checked_sub(self.work_reported).expect("original action work regressed");self.work_reported=total;delta}
 /// 🧾️ Observes the pending allocation progress without transferring its authority.
 pub fn allocation_progress(&self)->Option<&NativeDecodeAllocationProgress>{self.allocation.as_ref()}
 /// 🪪️ Resolves the original allocation callback through its receiving frame.
 pub fn recover_allocation_callback<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<bool,ValueError>{if self.relay.child_ref().is_some()&&!self.valid_work_proof(control)?{return Err(Self::invalid("allocation callback recovery requires a valid finished work proof whenever a child result is retained"))}if self.phase!=NativeReceivingEffectPhase::EffectStarted||!self.same_recipient(control){return Err(Self::invalid("allocation callback recovery requires the EffectStarted phase and the frame's original recipient"))}let state=self.allocation.as_mut().ok_or_else(||Self::invalid("allocation callback recovery requires a resident allocation state"))?;control.recover_allocation_callback(state)}
 /// 🔁️ Re-binds a started action to the current Source dispatch of its unchanged recipient and Work.
 pub fn rebind_source<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<(),ValueError>{if self.action.is_none(){return Ok(())}if !self.same_work(control){return Err(Self::invalid("re-binding a started action requires the control's original Work"))}let action=self.action.as_mut().expect("checked started action");let binding=control.original_work().binding_identity()?;control.construction()?.rebind(action,binding)}
 pub fn same_recipient<H:NativeReceivingEffectHost+?Sized>(&self,control:&mut H)->bool{Self::recipient(control).is_ok_and(|recipient|Some(recipient.identity())==self.recipient)}
 /// 🛟️ Cleanup observes cancellation while retaining permission to drain its original owner.
 pub fn quote_retirement<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,demand:RetirementDemand,maximum_work:u64)->Result<(),ValueError>{if self.phase!=NativeReceivingEffectPhase::Empty||self.ack_identity.is_some()||!control.has_retirement(){return Err(Self::invalid("retirement quote requires the Empty phase, no pending acknowledgement identity and a control that retains retirement"))}self.retiring=true;self.maximum_work=Some(maximum_work);control.observe_retirement()?;self.work_issuer=control.work_issuer();let identity=control.begin_construction(demand,&mut self.action)?;self.recipient=Some(identity);let mut recipient=Self::recipient(control)?;self.demand=demand;self.phase=NativeReceivingEffectPhase::GrantStarted;recipient.quote(self.action.as_mut().ok_or_else(||Self::invalid("retirement quote requires the construction action it just began"))?)?;self.recover_grant(control)?;Ok(())}
 pub fn same_work<H:NativeReceivingEffectHost+?Sized>(&self,control:&H)->bool{self.work_issuer.is_some()&&self.work_issuer==control.work_issuer()}
 /// 🪪️ Observes only the started semantic action retained by the same Work and construction owners.
 pub fn started_semantic_witness<H:NativeReceivingEffectHost+?Sized>(&self,control:&mut H)->Result<Option<NativeReceivingPendingWitness>,ValueError>{
  if !self.same_work(control)||!self.same_recipient(control)||(!self.relay.is_producer()&&self.relay.child_ref().is_none()){return Ok(None)}
  let Some(binding)=self.binding else{return Ok(None)};
  if !binding.same_work(&control.original_work().binding_identity()?){return Ok(None)}
  let action=self.work_action.or_else(||self.work_proof.as_ref().map(OriginalWorkActionProof::action_identity));
  Ok(action.map(|action|NativeReceivingPendingWitness{binding,action}))
 }
 pub fn valid_work_proof<H:NativeReceivingEffectHost+?Sized>(&self,control:&mut H)->Result<bool,ValueError>{if !self.same_work(control)||!self.work_settled{return Ok(false)}match self.child_work().zip(self.work_proof.as_ref()){Some((actual,proof)) if proof.is_finished()&&self.work_action.is_none()=>control.original_work().validates_finished(proof,actual),Some((actual,proof)) if Some(proof.action_identity())==self.work_action=>control.validate_work_proof(proof,actual),_=>Ok(false)}}
 /// 🧾️ Returns the child Work action in place while retaining its exact proof for payout.
 pub fn finish_child_work_for_payout<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<(),ValueError>{if self.phase!=NativeReceivingEffectPhase::ReceiptStarted||self.action.as_ref().and_then(|action|action.recorded_accept_status())!=Some(semio_framework_value_control_contract::OriginalConstructionAcceptStatus::Refused)||!self.same_recipient(control)||!self.valid_work_proof(control)?||self.work_proof.as_ref().is_none_or(|proof|proof.is_finished()){return Err(Self::invalid("payout of refused child work requires a refused construction action, the frame's recipient and a valid unfinished work proof"))}control.original_work().finish_retained(&mut self.work_proof,&mut self.work_action)}
 fn invalid(reason:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,reason)}
 pub fn recipient<H:NativeReceivingEffectHost+?Sized>(control:&mut H)->Result<OriginalConstructionLoan<'_>,ValueError>{control.construction()}
 /// 🎟️ Retains the callback boundary before requesting the original physical grant.
 pub fn quote<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,demand:RetirementDemand)->Result<(),ValueError>{if self.phase!=NativeReceivingEffectPhase::Empty||self.ack_identity.is_some(){return Err(Self::invalid("quote requires the Empty phase and no pending acknowledgement identity"))}if self.action.is_none(){control.checkpoint()?;self.work_issuer=control.work_issuer();let identity=control.begin_construction(demand,&mut self.action)?;self.recipient=Some(identity)}let binding=control.original_work().binding_identity()?;if self.binding.is_some_and(|original|original!=binding){return Err(Self::invalid("quote requires the control's work binding to equal the frame's recorded binding"))}let mut recipient=Self::recipient(control)?;let action=self.action.as_ref().ok_or_else(||Self::invalid("quote requires the frame's construction action"))?;if action.demand()!=demand||action.phase()!=OriginalConstructionPhase::Fresh||action.work_binding()!=binding||!recipient.validates_action(action)?||self.recipient.is_some_and(|identity|identity!=recipient.identity()){return Err(Self::invalid("quote requires a Fresh action with the same demand and work binding, validated by the recipient that issued it"))}self.recipient=Some(recipient.identity());self.demand=demand;self.phase=NativeReceivingEffectPhase::GrantStarted;recipient.quote(self.action.as_mut().ok_or_else(||Self::invalid("quote requires the construction action when requesting the original grant"))?)?;self.recover_grant(control)?;Ok(())}
 /// 🪪️ Resolves a grant callback interrupted after its original recipient started it.
 pub fn recover_grant<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<bool,ValueError>{if self.phase!=NativeReceivingEffectPhase::GrantStarted{return Err(Self::invalid("grant recovery requires the GrantStarted phase"))}let mut recipient=Self::recipient(control)?;if Some(recipient.identity())!=self.recipient{return Err(Self::invalid("grant recovery requires the original recipient recorded when the grant started"))}let action=self.action.as_mut().ok_or_else(||Self::invalid("grant recovery requires the frame's construction action"))?;let Some(reply)=recipient.recover_grant(action)?else{return Ok(false)};match reply{Ok(grant)=>{self.grant=Some(grant);if retained_clone_grant_admits(grant,self.demand){self.phase=NativeReceivingEffectPhase::Granted}else{recipient.cancel(action,false,Default::default(),None)?;self.phase=NativeReceivingEffectPhase::Settled}},Err(error)=>{self.receipt_primary.quote_refusal=Some(error);self.phase=NativeReceivingEffectPhase::Settled}}Ok(true)}
 /// ⛽️ Publishes this exact original work action before the producer can return or unwind.
 pub fn prepare_work<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,units:u64)->Result<Option<bool>,ValueError>{if self.phase!=NativeReceivingEffectPhase::Granted||!self.same_work(control){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"native receiving requires its original work action"))}control.original_work().prepare_resident_receiving(units,&mut self.work_action)}
 /// ▶️ Executes one child only after the original allocation quote and retains its exact turn.
 pub fn effect<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,operation:impl FnOnce(&mut Option<usize>,RetainedCloneGrant)->RetainedWorkOutcome<RetainedCloneStep,E>)->Result<(),ValueError>{self.effect_controlled(control,|_,effect|charged(effect,operation))}
 /// 📤️ Retains a funded child that creates no allocation or allocation callback.
 pub fn effect_unallocated<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,operation:impl FnOnce(&mut Option<usize>,RetainedCloneGrant)->RetainedWorkOutcome<RetainedCloneStep,E>)->Result<(),ValueError>{self.effect_unallocated_controlled(control,|_,effect|charged(effect,operation))}
 pub fn effect_admitted<H:NativeReceivingEffectHost+?Sized>(&self,control:&mut H)->Result<RetainedCloneGrant,ValueError>{if !self.same_work(control)||self.work_action.is_none()||self.work_action!=control.original_work().action_identity()||!control.has_pending_work()||control.work_quote_pending()||Self::recipient(control).ok().is_none_or(|recipient|Some(recipient.identity())!=self.recipient){return Err(Self::invalid("effect admission requires the control's pending work to be the frame's own unquoted work action and the recorded original recipient"))}control.original_work().validate_action_source(self.work_action)?;self.grant.ok_or_else(||Self::invalid("effect admission requires the frame's issued grant"))}
 fn retain_child(&mut self,turn:RetainedWorkOutcome<RetainedCloneStep,E>){self.relay.set_child(turn);let progress=match &self.relay.child_ref().expect("resident original child").result{Ok(step)=>step.progress(),Err(error)=>error.receiving_progress()};if self.receipt_primary.primary.is_none(){self.receipt_primary.primary=marker_mismatch(self.actual,progress)}}
 /// 🧵️ Lends the actual decoder only after its original allocation quote resides in this frame.
 pub fn effect_controlled<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,operation:impl FnOnce(&mut H,&mut crate::RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,E>)->Result<(),ValueError>{if self.phase!=NativeReceivingEffectPhase::Granted{return Err(Self::invalid("a controlled effect requires the Granted phase"))}self.effect_admitted(control)?;self.phase=NativeReceivingEffectPhase::EffectStarted;match control.prepare_allocation_effect(self.demand.capacity_bytes,&self.actual,&mut self.allocation,!self.retiring){semio_framework_value_native_outcome::NativeDecodeAllocationAdmission::Admitted=>{},semio_framework_value_native_outcome::NativeDecodeAllocationAdmission::Refused(outcome)=>{self.receipt_primary.native_allocation=Some(outcome);self.phase=NativeReceivingEffectPhase::EffectFinished;return Ok(())},semio_framework_value_native_outcome::NativeDecodeAllocationAdmission::Pending=>return Ok(())}self.resume_effect_controlled(control,operation)}
 /// 🎬️ Runs an untouched resident producer after only its original interrupted allocation quote recovered.
 pub fn resume_effect_controlled<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,operation:impl FnOnce(&mut H,&mut crate::RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,E>)->Result<(),ValueError>{if self.phase!=NativeReceivingEffectPhase::EffectStarted||self.actual.is_some()||self.relay.child_ref().is_some()||self.receipt_primary.native_allocation.is_some()||self.unallocated_started||self.allocation.as_ref().is_none_or(|state|state.operation_started()||!matches!(state.phase(),semio_framework_value_native_outcome::NativeDecodeAllocationPhase::Absent|semio_framework_value_native_outcome::NativeDecodeAllocationPhase::QuoteAccepted)){return Err(Self::invalid("a controlled effect requires an unstarted allocation in the Absent or QuoteAccepted phase and no unallocated start"))}let grant=self.effect_admitted(control)?;self.run_producer(control,grant,operation)}
 /// 🔁️ Reuses an untouched original allocation quote without issuing or executing a second effect.
 pub fn resume_effect<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,operation:impl FnOnce(&mut Option<usize>,RetainedCloneGrant)->RetainedWorkOutcome<RetainedCloneStep,E>)->Result<(),ValueError>{self.resume_effect_controlled(control,|_,effect|charged(effect,operation))}
 /// 🪡️ Lends the same paid decoder turn to a child that creates no allocation.
 pub fn effect_unallocated_controlled<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,operation:impl FnOnce(&mut H,&mut crate::RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,E>)->Result<(),ValueError>{if self.phase!=NativeReceivingEffectPhase::Granted||self.demand.capacity_bytes!=0{return Err(Self::invalid("an unallocated controlled effect requires the Granted phase and a demand without capacity bytes"))}let grant=self.effect_admitted(control)?;self.phase=NativeReceivingEffectPhase::EffectStarted;self.run_producer(control,grant,operation)?;self.phase=NativeReceivingEffectPhase::EffectFinished;Ok(())}
 /// 🧷️ Completes only the original allocation-free child already retained before an interruption.
 pub fn finish_unallocated<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<(),ValueError>{if self.phase!=NativeReceivingEffectPhase::EffectStarted||!self.unallocated_started||self.allocation.is_some()||!self.valid_work_proof(control)?||Self::recipient(control)?.identity()!=self.recipient.ok_or_else(||Self::invalid("finishing an unallocated effect requires the recorded original recipient"))?{return Err(Self::invalid("finishing an unallocated effect requires the EffectStarted phase, an unallocated start, no allocation, a valid work proof and the recorded original recipient"))}let progress=match &self.relay.child_ref().ok_or_else(||Self::invalid("finishing an unallocated effect requires its retained child result"))?.result{Ok(step)=>step.progress(),Err(error)=>error.receiving_progress()};if self.actual.is_none()&&progress.retained_capacity_bytes!=0{return Err(Self::invalid("finishing an unallocated effect requires an actual extent whenever the child receipt retains capacity"))}if self.receipt_primary.primary.is_none(){self.receipt_primary.primary=marker_mismatch(self.actual,progress)}self.phase=NativeReceivingEffectPhase::EffectFinished;Ok(())}
 /// 🧳️ Resolves the real retained child after an interrupted allocation-free action.
 pub fn resolve_unallocated_child<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,turn:RetainedWorkOutcome<RetainedCloneStep,E>)->Result<(),(ValueError,RetainedWorkOutcome<RetainedCloneStep,E>)>{if self.phase!=NativeReceivingEffectPhase::EffectStarted||self.demand.capacity_bytes!=0||!self.unallocated_started||self.allocation.is_some()||self.relay.child_ref().is_some()||!self.same_recipient(control){return Err((Self::invalid("resolving an unallocated child requires EffectStarted, a demand without capacity bytes, an unallocated start, no allocation, no earlier child and the original recipient"),turn))}self.relay.set_child(turn);self.phase=NativeReceivingEffectPhase::EffectFinished;Ok(())}
 /// 🔄️ Restores a pre-allocation interruption only while no effect or callback request was born.
 pub fn retry_unstarted<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<(),ValueError>{if self.phase!=NativeReceivingEffectPhase::EffectStarted||!self.same_recipient(control)||self.unallocated_started||self.allocation.is_some()||self.receipt_primary.native_allocation.is_some()||self.relay.child_ref().is_some()||self.actual.is_some(){return Err(Self::invalid("retrying an unstarted effect requires EffectStarted, the original recipient and no unallocated start, allocation, outcome, child or actual extent"))}self.phase=NativeReceivingEffectPhase::Granted;Ok(())}
 /// 🪹️ Reports an allocation-free effect before its semantic operation begins.
 pub fn unallocated_effect_unstarted(&self)->bool{self.phase==NativeReceivingEffectPhase::EffectStarted&&self.demand.capacity_bytes==0&&!self.unallocated_started&&self.allocation.is_none()&&self.receipt_primary.native_allocation.is_none()&&self.relay.child_ref().is_none()&&!self.relay.is_producer()&&self.actual.is_none()}
 /// 🐚️ Retires a proved unstarted receiving effect through its original funding.
 pub fn cancel_unstarted_recovery<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<Option<bool>,ValueError>{
  use NativeReceivingEffectPhase as Phase;
  if self.actual.is_some()||self.unallocated_started||self.relay.is_producer()||self.relay.child_ref().is_some(){return Ok(None)}
  match self.phase{
   Phase::Granted=>{self.cancel_unstarted(control)?;Ok(Some(true))},
   Phase::EffectStarted if self.unallocated_effect_unstarted()=>{self.retry_unstarted(control)?;self.cancel_unstarted(control)?;Ok(Some(true))},
   Phase::EffectStarted if self.allocation.as_ref().is_some_and(|state|!state.operation_started())=>self.cancel_unstarted_allocation(control).map(Some),
   Phase::EffectFinished if self.receipt_primary.native_allocation.as_ref().is_some_and(|outcome|outcome.actual.is_none())=>{self.receipt(control)?;Ok(Some(self.phase==Phase::Settled))},
   _=>Ok(None),
  }
 }
 /// ♻️ Returns an unstarted allocation through its original callback and recipients.
 pub fn cancel_unstarted_allocation<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<bool,ValueError>{
  if self.phase!=NativeReceivingEffectPhase::EffectStarted||!self.same_work(control)||!self.same_recipient(control)||self.relay.child_ref().is_some()||self.relay.is_producer()||self.actual.is_some()||self.allocation.as_ref().is_none_or(|state|state.operation_started()){return Err(Self::invalid("allocation cancellation requires the original unstarted effect"))}
  use semio_framework_value_native_outcome::NativeDecodeAllocationPhase as Phase;
  if self.allocation.as_ref().is_some_and(|state|matches!(state.phase(),Phase::QuoteStarted|Phase::SettlementStarted))&&!self.recover_allocation_callback(control)?{return Ok(false)}
  self.finish_allocation(control)?;
  if self.phase==NativeReceivingEffectPhase::EffectStarted{return Ok(false)}
  self.cancel_unperformed_work(control)?;
  self.receipt(control)?;
  Ok(self.phase==NativeReceivingEffectPhase::Settled)
 }
 /// 🧳️ Resolves an interrupted child with its real retained result and work before allocation settlement.
 pub fn resolve_child<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,turn:RetainedWorkOutcome<RetainedCloneStep,E>)->Result<(),(ValueError,RetainedWorkOutcome<RetainedCloneStep,E>)>{if self.phase!=NativeReceivingEffectPhase::EffectStarted||!self.same_recipient(control)||self.relay.child_ref().is_some()||self.allocation.as_ref().is_none_or(|state|!state.operation_started()){return Err((Self::invalid("resolving a child requires EffectStarted, the original recipient, no earlier child and a started allocation operation"),turn))}self.relay.set_child(turn);let progress=match &self.relay.child_ref().expect("retained original child").result{Ok(step)=>step.progress(),Err(error)=>error.receiving_progress()};self.receipt_primary.primary=marker_mismatch(self.actual,progress);Ok(())}
 /// 🧮️ Installs an actual owner-supplied marker only when it matches the retained child receipt.
 pub fn resolve_effect_marker<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,actual:Option<usize>)->Result<(),ValueError>{if self.phase!=NativeReceivingEffectPhase::EffectStarted||!self.same_recipient(control){return Err(Self::invalid("resolving an effect marker requires the EffectStarted phase and the original recipient"))}let turn=self.relay.child_ref().ok_or_else(||Self::invalid("resolving an effect marker requires the retained child result"))?;let progress=match &turn.result{Ok(step)=>step.progress(),Err(error)=>error.receiving_progress()};if self.actual.is_some()&&self.actual!=actual{return Err(Self::invalid("resolving an effect marker requires the supplied extent to equal the recorded actual extent"))}if actual.is_none()&&progress.retained_capacity_bytes!=0{return Err(Self::invalid("resolving an effect marker requires an actual extent whenever the child receipt retains capacity"))}if self.receipt_primary.primary.is_none(){self.receipt_primary.primary=marker_mismatch(actual,progress)}self.actual=actual;Ok(())}
 /// 🔁️ Retains the resolved allocation outcome before any construction receipt callback.
 pub fn finish_allocation<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<(),ValueError>{if self.phase!=NativeReceivingEffectPhase::EffectStarted||!self.same_recipient(control)||self.receipt_primary.native_allocation.is_some()||(self.relay.child_ref().is_some()&&!self.valid_work_proof(control)?){return Err(Self::invalid("finishing an allocation requires EffectStarted, the original recipient, no outcome yet and a valid work proof for any child"))}let state=self.allocation.as_mut().ok_or_else(||Self::invalid("finishing an allocation requires its allocation state"))?;if state.operation_started()&&self.relay.child_ref().is_none(){return Err(Self::invalid("finishing an allocation requires a retained child once its allocation operation started"))}if let Some(turn)=self.relay.child_ref(){let progress=match &turn.result{Ok(step)=>step.progress(),Err(error)=>error.receiving_progress()};if self.actual.is_none()&&progress.retained_capacity_bytes!=0{return Err(Self::invalid("finishing an allocation requires an actual extent whenever the child receipt retains capacity"))}if self.receipt_primary.primary.is_none(){self.receipt_primary.primary=marker_mismatch(self.actual,progress)}}if !matches!(state.phase(),semio_framework_value_native_outcome::NativeDecodeAllocationPhase::Settled|semio_framework_value_native_outcome::NativeDecodeAllocationPhase::QuoteRefused){if !control.settle_allocation_progress(state,self.actual)?{return Ok(())}}let state=self.allocation.take().ok_or_else(||Self::invalid("finishing an allocation requires its allocation state to still be resident when the outcome is taken"))?;match state.into_outcome(){Ok(outcome)=>self.receipt_primary.native_allocation=Some(outcome),Err(state)=>{*self.allocation=Some(state);return Err(Self::invalid("finishing an allocation requires its allocation state to settle into an outcome"))}}self.phase=NativeReceivingEffectPhase::EffectFinished;Ok(())}
 /// 🧾️ Commits the original held work and retains any independent refusal in this frame.
 pub fn settle_original_work<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<bool,ValueError>{if !self.same_work(control)||self.relay.child_ref().is_none()||!matches!(self.phase,NativeReceivingEffectPhase::EffectStarted|NativeReceivingEffectPhase::EffectFinished)||!self.same_recipient(control)||self.work_settled{return Err(Self::invalid("settling original work requires its work action, a retained child, EffectStarted or EffectFinished, the original recipient and unsettled work"))}if !self.settle_partial_work(control)?{self.work_commit_pending=true;return Ok(false)}let actual=self.recorded_work();match control.original_work().commit(actual,self.work_action,&mut self.work_proof){Ok(accepted)=>{if !accepted&&self.receipt_primary.work_overrun.is_none(){self.receipt_primary.work_overrun=Some(ValueError::literal(ValueRefusalKind::WorkLimit,"original receiving work exceeded its original quote"))}},Err(error)=>{self.work_commit_pending=true;if self.work_refusal.is_none(){*self.work_refusal=Some(error);return Err(Self::invalid("original work settlement was refused and the frame retains the refusal"))}return Err(error)}}self.work_settled=true;self.work_commit_pending=false;Ok(true)}
 /// 🔁️ Retries only the original pending work commit while retaining its earlier refusal.
 pub fn retry_original_work<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<bool,ValueError>{if !self.work_commit_pending||self.work_settled{return Err(Self::invalid("retrying original work requires a pending work commit that is not yet settled"))}self.settle_original_work(control)}
 /// ⛽️ Retains a separate original work settlement refusal without replacing any child cause.
 pub fn record_work_refusal<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,refusal:ValueError)->Result<(),(ValueError,ValueError)>{if !matches!(self.phase,NativeReceivingEffectPhase::Granted|NativeReceivingEffectPhase::EffectStarted|NativeReceivingEffectPhase::EffectFinished)||!self.same_recipient(control)||self.work_refusal.is_some(){return Err((Self::invalid("recording a work refusal requires Granted, EffectStarted or EffectFinished, the original recipient and no earlier work refusal"),refusal))}*self.work_refusal=Some(refusal);Ok(())}
 /// ⏪️ Cancels the original held work only when this frame proves no child effect began.
 pub fn cancel_unperformed_work<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<(),ValueError>{if !self.same_recipient(control)||self.relay.child_ref().is_some()||self.actual.is_some()||self.unallocated_started{return Err(Self::invalid("cancelling unperformed work requires the original recipient and no child, actual extent or unallocated start"))}let unstarted=match self.phase{NativeReceivingEffectPhase::Granted=>true,NativeReceivingEffectPhase::EffectFinished=>self.receipt_primary.native_allocation.as_ref().is_some_and(|outcome|outcome.actual.is_none()),NativeReceivingEffectPhase::EffectStarted=>self.allocation.as_ref().is_some_and(|state|!state.operation_started()&&state.phase()==semio_framework_value_native_outcome::NativeDecodeAllocationPhase::QuoteRefused),_=>false};if !unstarted||!self.same_work(control){return Err(Self::invalid("cancelling unperformed work requires an unstarted grant or refused allocation quote and the frame's own work action"))}control.original_work().cancel(&mut self.work_action)}
 /// 🪹️ Cancels only the same unstarted Fresh action while retaining every frame refusal for paid transfer.
 pub fn cancel_fresh_with_loan(&mut self,recipient:&mut OriginalConstructionLoan<'_>,work:&mut OriginalWorkBorrow<'_>)->Result<(),ValueError>{
  let binding=work.binding_identity()?;
  let action=self.action.as_ref().ok_or_else(||Self::invalid("fresh cancellation requires the resident action"))?;
  if self.phase!=NativeReceivingEffectPhase::Empty||self.binding.is_none_or(|original|!original.same_work(&binding))||self.recipient!=Some(recipient.identity())||binding.source_turn().is_none()||binding.source_turn()!=recipient.source_turn()||action.work_binding()!=binding||action.phase()!=OriginalConstructionPhase::Fresh||!recipient.validates_action(action)?||self.work_action.is_some()||self.grant.is_some()||self.actual.is_some()||self.allocation.is_some()||self.unallocated_started||self.relay.is_producer()||self.relay.child_ref().is_some(){return Err(Self::invalid("fresh cancellation requires the original Source, unstarted action and vacant effect"))}
  recipient.cancel(self.action.as_mut().expect("fresh action checked"),false,Default::default(),None)?;self.phase=NativeReceivingEffectPhase::Settled;Ok(())
 }
 /// ⏪️ Leaves an admitted grant unused when the original work quote declined before any effect.
 pub fn cancel_unstarted<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<(),ValueError>{if self.phase!=NativeReceivingEffectPhase::Granted{return Err(Self::invalid("cancelling an unstarted grant requires the Granted phase"))}if self.work_action.is_some(){if !self.same_work(control){return Err(Self::invalid("cancelling an unstarted grant requires the frame's own work action"))}control.original_work().cancel(&mut self.work_action)?}let mut recipient=Self::recipient(control)?;if Some(recipient.identity())!=self.recipient{return Err(Self::invalid("cancelling an unstarted grant requires the recorded original recipient"))}recipient.cancel(self.action.as_mut().ok_or_else(||Self::invalid("cancelling an unstarted grant requires the frame's construction action"))?,false,Default::default(),None)?;self.phase=NativeReceivingEffectPhase::Settled;Ok(())}
 /// 🧾️ Submits retained actual progress once under the unchanged original construction recipient.
 pub fn receipt<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<(),ValueError>{self.receipt_with_preservation(control,false)}
 /// 🧾️ Preserves the original refused action when the caller drives a receipt payout.
 pub fn receipt_with_preservation<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,preserve:bool)->Result<(),ValueError>{if self.phase!=NativeReceivingEffectPhase::EffectFinished||self.work_commit_pending||(self.relay.child_ref().is_some()&&!self.valid_work_proof(control)?){return Err(Self::invalid("receipt requires EffectFinished, no pending work commit and a valid work proof for any child"))}if self.relay.child_ref().is_none()&&self.work_action.is_some(){self.cancel_unperformed_work(control)?}let mut recipient=Self::recipient(control)?;if Some(recipient.identity())!=self.recipient{return Err(Self::invalid("receipt requires the recorded original recipient"))}let action=self.action.as_mut().ok_or_else(||Self::invalid("receipt requires the frame's construction action"))?;let Some(turn)=self.relay.child_ref()else{if self.actual.is_some(){return Err(Self::invalid("a receipt without a child result requires no actual extent"))}recipient.cancel(action,false,Default::default(),None)?;self.phase=NativeReceivingEffectPhase::Settled;return Ok(())};let progress=match &turn.result{Ok(step)=>step.progress(),Err(error)=>error.receiving_progress()};let grant=self.grant.ok_or_else(||Self::invalid("receipt requires the issued grant"))?;let submitted=match self.actual{Some(bytes)=>RetainedCloneProgress{retained_capacity_bytes:bytes,..progress},None if progress.retained_capacity_bytes==0=>progress,None=>return Err(Self::invalid("receipt requires an actual extent whenever the child receipt retains capacity"))};if (!progress.fits(grant)||!submitted.fits(grant))&&self.receipt_primary.quote_refusal.is_none(){self.receipt_primary.quote_refusal=Some(ValueError::literal(ValueRefusalKind::InvariantViolated,"native child receipt exceeds original grant"))}self.phase=NativeReceivingEffectPhase::ReceiptStarted;if let Err(error)=recipient.post(action,submitted,self.actual){if action.phase()==semio_framework_value_control_contract::OriginalConstructionPhase::Granted{self.phase=NativeReceivingEffectPhase::EffectFinished}return Err(error)}self.recover_receipt_with_preservation(control,preserve)?;Ok(())}
 /// 🪪️ Resolves an interrupted receipt without issuing it again or changing its owner.
 pub fn recover_receipt<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<bool,ValueError>{self.recover_receipt_with_preservation(control,false)}
 /// 🪢️ Resolves the callback and optionally leaves a refused action resident for payout.
 pub fn recover_receipt_with_preservation<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,preserve:bool)->Result<bool,ValueError>{if self.phase!=NativeReceivingEffectPhase::ReceiptStarted{return Err(Self::invalid("receipt recovery requires the ReceiptStarted phase"))}let mut recipient=Self::recipient(control)?;if Some(recipient.identity())!=self.recipient{return Err(Self::invalid("receipt recovery requires the recorded original recipient"))}let Some(action)=self.action.as_mut()else{return Ok(false)};let status=if action.phase()==semio_framework_value_control_contract::OriginalConstructionPhase::Settled{action.recorded_accept_status()}else{recipient.recover_accept(action)?};match status{None=>Ok(false),Some(OriginalConstructionAcceptStatus::Refused) if preserve=>Ok(true),Some(semio_framework_value_control_contract::OriginalConstructionAcceptStatus::Refused)=>{let progress=action.progress().ok_or_else(||Self::invalid("refused receipt lost its submitted progress"))?;let refusal=recipient.finish_refused(&mut self.action)?;self.settled_progress=progress;if self.receipt_primary.receipt_refusal.is_none(){self.receipt_primary.receipt_refusal=Some(refusal)}self.phase=NativeReceivingEffectPhase::Settled;Ok(true)},Some(semio_framework_value_control_contract::OriginalConstructionAcceptStatus::Accepted)=>{self.phase=NativeReceivingEffectPhase::Settled;Ok(true)}}}
 /// 📦️ Stages the same refused receipt action into a caller-owned sealed completion.
 pub fn stage_receipt_completion<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,payout:&OriginalConstructionAction,output:&mut Option<OriginalConstructionCompletion>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{
  let fail=|error|RetainedWorkOutcome{result:Err(error),work:0};
  if !self.has_refused_receipt()||!self.same_recipient(control){return fail(Self::invalid("receipt staging requires the original refused action and recipient"))}
  match self.valid_work_proof(control){Ok(true)=>{},Ok(false)=>return fail(Self::invalid("receipt staging requires valid original Work")),Err(error)=>return fail(error)}
  let recipient=match Self::recipient(control){Ok(recipient)=>recipient,Err(error)=>return fail(error)};
  self.stage_original_receipt_with_loan(&recipient,payout,output,effect)
 }
 /// 🪢️ Stages the original refusal through the same disjoint Work effect and physical loan.
 pub fn stage_receipt_completion_with_loan(&mut self,recipient:&OriginalConstructionLoan<'_>,payout:&OriginalConstructionAction,output:&mut Option<OriginalConstructionCompletion>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{
  if !self.has_refused_receipt(){return RetainedWorkOutcome{result:Err(Self::invalid("receipt staging requires the original refused action")),work:0}}
  self.stage_original_receipt_with_loan(recipient,payout,output,effect)
 }
 /// 🧾️ Retains the finished Work proof before staging an accepted original receipt.
 pub fn finish_accepted_work_for_payout<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<(),ValueError>{
  if self.phase!=NativeReceivingEffectPhase::Settled||self.action.as_ref().and_then(OriginalConstructionAction::recorded_accept_status)!=Some(OriginalConstructionAcceptStatus::Accepted)||!self.same_recipient(control)||!self.valid_work_proof(control)?||self.work_proof.as_ref().is_none_or(|proof|proof.is_finished()){return Err(Self::invalid("payout of accepted work requires an accepted action, the original recipient and a valid unfinished work proof"))}
  control.original_work().finish_retained(&mut self.work_proof,&mut self.work_action)
 }
 /// 🪑️ Moves the actual accepted receipt into its caller-resident completion under a distinct paid payout.
 pub fn stage_accepted_receipt_with_loan(&mut self,recipient:&OriginalConstructionLoan<'_>,payout:&OriginalConstructionAction,output:&mut Option<OriginalConstructionCompletion>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{
  if !self.has_accepted_receipt(){return RetainedWorkOutcome{result:Err(Self::invalid("receipt staging requires the original accepted action")),work:0}}
  self.stage_original_receipt_with_loan(recipient,payout,output,effect)
 }
 /// 💸️ Stages either outcome of the original Post through its independently paid payout action.
 pub fn stage_original_receipt_with_loan(&mut self,recipient:&OriginalConstructionLoan<'_>,payout:&OriginalConstructionAction,output:&mut Option<OriginalConstructionCompletion>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{
  let fail=|error|RetainedWorkOutcome{result:Err(error),work:0};
  if !(self.has_accepted_receipt()||self.has_refused_receipt())||self.recipient!=Some(recipient.identity())||self.binding.is_none_or(|binding|!binding.matches_effect(effect))||self.finished_work_proof().is_none_or(|proof|Some(proof.actual_work())!=self.child_work()){
   return fail(Self::invalid("original receipt staging requires its settled action, finished Work proof and original recipient"))
  }
  let witness=match recipient.witness(payout){Ok(witness)=>witness,Err(error)=>return fail(error)};
  let progress=self.action.as_ref().and_then(OriginalConstructionAction::progress).unwrap_or_default();
  let turn=recipient.stage_completion(&mut self.action,output,&witness,effect);
  if matches!(turn.result,Ok(Some(_))){self.settled_progress=progress}
  turn
 }
 /// 🪢️ Stages the already-published completion through the same original authorities.
 pub fn stage_published_receipt_with_loan(&mut self,recipient:&OriginalConstructionLoan<'_>,source:&mut Option<semio_framework_value_control_contract::OriginalConstructionCompletion>,payout:&OriginalConstructionAction,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{let fail=|error|RetainedWorkOutcome{result:Err(error),work:0};if self.phase!=NativeReceivingEffectPhase::ReceiptStarted||self.action.is_some()||Some(recipient.identity())!=self.recipient||self.binding.is_none_or(|binding|!binding.matches_effect(effect))||self.work_proof.as_ref().is_none_or(|proof|!proof.is_finished()||Some(proof.actual_work())!=self.child_work()){return fail(Self::invalid("published receipt staging requires a recorded binding for this effect, a finished work proof of the child's actual work and the original recipient"))}self.receipt_primary.stage_receipt_completion(source,recipient,payout,effect)}
 /// 🔁️ Retries the published receipt through its separately owned original payout refusal.
 pub fn retry_published_receipt_with_loan(&mut self,recipient:&OriginalConstructionLoan<'_>,refusal:&semio_framework_value_control_contract::OriginalConstructionCompletion,payout:&OriginalConstructionAction,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{let fail=|error|RetainedWorkOutcome{result:Err(error),work:0};if self.phase!=NativeReceivingEffectPhase::ReceiptStarted||self.action.is_some()||Some(recipient.identity())!=self.recipient||self.binding.is_none_or(|binding|!binding.matches_effect(effect))||self.work_proof.as_ref().is_none_or(|proof|!proof.is_finished()||Some(proof.actual_work())!=self.child_work()){return fail(Self::invalid("published receipt retry requires a recorded binding for this effect, a finished work proof of the child's actual work and the original recipient"))}self.receipt_primary.retry_receipt_completion(refusal,recipient,payout,effect)}
 /// 🧳️ Stages a published original completion into this frame’s final receiving owner.
 pub fn stage_published_receipt_completion<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,source:&mut Option<semio_framework_value_control_contract::OriginalConstructionCompletion>,payout:&OriginalConstructionAction,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{let fail=|error|RetainedWorkOutcome{result:Err(error),work:0};if self.phase!=NativeReceivingEffectPhase::ReceiptStarted||self.action.is_some()||!self.same_recipient(control){return fail(Self::invalid("published receipt completion staging requires the ReceiptStarted phase, no resident action and the original recipient"))}match self.valid_work_proof(control){Ok(true)=>{},Ok(false)=>return fail(Self::invalid("published receipt completion staging requires a valid work proof")),Err(error)=>return fail(error)}let recipient=match Self::recipient(control){Ok(recipient)=>recipient,Err(error)=>return fail(error)};self.receipt_primary.stage_receipt_completion(source,&recipient,payout,effect)}
 /// 🔁️ Retries only with the separately published original payout refusal.
 pub fn retry_published_receipt_completion<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,refusal:&semio_framework_value_control_contract::OriginalConstructionCompletion,payout:&OriginalConstructionAction,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>,ValueError>{let fail=|error|RetainedWorkOutcome{result:Err(error),work:0};if self.phase!=NativeReceivingEffectPhase::ReceiptStarted||self.action.is_some()||!self.same_recipient(control){return fail(Self::invalid("published receipt completion retry requires the ReceiptStarted phase, no resident action and the original recipient"))}match self.valid_work_proof(control){Ok(true)=>{},Ok(false)=>return fail(Self::invalid("published receipt completion retry requires a valid work proof")),Err(error)=>return fail(error)}let recipient=match Self::recipient(control){Ok(recipient)=>recipient,Err(error)=>return fail(error)};self.receipt_primary.retry_receipt_completion(refusal,&recipient,payout,effect)}
 /// 🔓️ Publishes the receiving cause only after the exact payout and Work proof settle.
 pub fn publish_receipt_completion<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,payout:&OriginalConstructionAction,proof:&OriginalWorkActionProof)->Result<bool,ValueError>{if self.phase!=NativeReceivingEffectPhase::ReceiptStarted||self.action.is_some()||!self.same_recipient(control)||!self.valid_work_proof(control)?{return Err(Self::invalid("receipt completion publication requires the ReceiptStarted phase, no resident action, the original recipient and a valid work proof"))}let published=control.publish_receiving_completion(&mut self.receipt_primary,payout,proof)?;if published{self.phase=NativeReceivingEffectPhase::Settled}Ok(published)}
 /// 📬️ Transfers the settled child, work and all independent refusals to its original caller.

 /// 🔒️ Freezes the actual Work owner and Source before the original receiving callbacks begin.
 pub fn bind_original<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<(),ValueError>{let binding=control.original_work().binding_identity()?;match self.binding{Some(original)if original!=binding=>Err(Self::invalid("binding the original work requires the frame's recorded binding to equal the control's work binding")),Some(_)=>Ok(()),None if self.phase==NativeReceivingEffectPhase::Empty&&self.ack_identity.is_none()=>{self.binding=Some(binding);Ok(())},None=>Err(Self::invalid("binding the original work requires an Empty frame without acknowledgement identity when no binding is recorded"))}}
 /// 🪑️ Settles the original actions while every typed cause remains in this frame.
 pub fn prepare_transfer<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<(),ValueError>{
  if self.ready{return Ok(())}
  if self.phase!=NativeReceivingEffectPhase::Settled||self.partial_work.is_some()||self.relay.is_producer()||self.performed.is_some()||self.work_claim.is_some()||self.allocation.is_some()||self.work_commit_pending||(self.action.is_none()&&!self.receipt_primary.has_receipt_completion()&&self.receipt_primary.receipt_refusal.is_none())||self.receipt_primary.receipt_completion_pending()||(self.work_action.is_some()&&self.work_proof.is_none()){return Err(Self::invalid("transfer preparation requires a recorded binding, a resident action or retained receipt completion or refusal, no pending completion and a finished work proof when work was issued"))}
  if Self::recipient(control)?.identity()!=self.recipient.ok_or_else(||Self::invalid("transfer preparation requires a recorded original recipient"))?{return Err(Self::invalid("transfer preparation requires the recorded original recipient to match the control's recipient"))}let progress=self.construction_progress().unwrap_or(self.settled_progress);
  if self.work_proof.is_some(){if !self.valid_work_proof(control)?{return Err(Self::invalid("transfer preparation requires a valid work proof"))}if self.work_proof.as_ref().is_some_and(|proof|!proof.is_finished()){control.original_work().finish(&mut self.work_proof,&mut self.work_action)?}}
  let mut recipient=Self::recipient(control)?;if Some(recipient.identity())!=self.recipient{return Err(Self::invalid("transfer preparation requires the recorded original recipient to match the control's recipient after its work proof is finished"))}if self.action.is_some(){if self.action.as_ref().and_then(|action|action.recorded_accept_status())==Some(semio_framework_value_control_contract::OriginalConstructionAcceptStatus::Accepted){recipient.finish_accepted(&mut self.action)?}else{recipient.finish(&mut self.action)?}}self.settled_progress=progress;self.ready=true;Ok(())
 }
 /// 🚫️ Lends the settled original refusal while it is still available for paid publication.
 pub fn has_refused_receipt(&self)->bool{self.phase==NativeReceivingEffectPhase::ReceiptStarted&&self.action.as_ref().and_then(OriginalConstructionAction::recorded_accept_status)==Some(OriginalConstructionAcceptStatus::Refused)}
 /// 👁️ Reports only the actual accepted receipt still resident in this frame.
 pub fn has_accepted_receipt(&self)->bool{self.phase==NativeReceivingEffectPhase::Settled&&self.action.as_ref().and_then(OriginalConstructionAction::recorded_accept_status)==Some(OriginalConstructionAcceptStatus::Accepted)}
 /// 🧾️ Settles the actual accepted receipt while retaining the genuine finished Work proof.
 pub fn prepare_transfer_retaining_work<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<(),ValueError>{
  if self.ready{return Ok(())}if self.phase!=NativeReceivingEffectPhase::Settled||self.partial_work.is_some()||self.relay.is_producer()||self.performed.is_some()||self.work_claim.is_some()||self.allocation.is_some()||self.work_commit_pending||self.action.as_ref().and_then(OriginalConstructionAction::recorded_accept_status)!=Some(OriginalConstructionAcceptStatus::Accepted)||self.receipt_primary.receipt_completion_pending()||self.work_proof.is_none(){return Err(Self::invalid("transfer preparation retaining work requires a recorded binding, an accepted action, no pending completion and a work proof"))}
  if Self::recipient(control)?.identity()!=self.recipient.ok_or_else(||Self::invalid("transfer preparation retaining work requires a recorded original recipient"))?||!self.valid_work_proof(control)?{return Err(Self::invalid("transfer preparation retaining work requires the recorded original recipient to match the control's recipient and a valid work proof"))}let progress=self.construction_progress().unwrap_or(self.settled_progress);if self.work_proof.as_ref().is_some_and(|proof|!proof.is_finished()){control.original_work().finish_retained(&mut self.work_proof,&mut self.work_action)?}let mut recipient=Self::recipient(control)?;if Some(recipient.identity())!=self.recipient{return Err(Self::invalid("transfer preparation retaining work requires the recorded original recipient to match the control's recipient before accepting"))}recipient.finish_accepted(&mut self.action)?;self.settled_progress=progress;self.ready=true;Ok(())
 }
 /// 🪪️ Returns the canonical coordinate of the original Post still held by this frame.
 pub fn settled_receipt_binding(&self)->Option<NativeReceivingConstructionBinding>{
  let (action,proof)=self.action.as_ref().zip(self.finished_work_proof())?;
  let work=self.binding?;
  let binding=NativeReceivingConstructionBinding{action:action.identity(),work,work_action:proof.action_identity(),source:work.source_turn(),grant:action.grant()?};
  self.settled_receipt_source(binding).map(|_|binding)
 }
 fn settled_receipt_source(&self,binding:NativeReceivingConstructionBinding)->Option<(&OriginalConstructionAction,&OriginalWorkActionProof)>{
  if self.ready||self.work_action.is_some()||!self.work_settled||self.binding!=Some(binding.work())||!(self.has_accepted_receipt()||self.has_refused_receipt()){return None}
  let (action,proof)=self.action.as_ref().zip(self.finished_work_proof())?;
  (action.identity()==binding.action()&&action.work_binding()==binding.work()&&proof.action_identity()==binding.work_action()&&Some(proof.actual_work())==self.child_work()).then_some((action,proof))
 }
 /// 🧷️ Authenticates a settled original Post while its action and finished Work remain resident.
 pub fn settled_receipt_proof<'a>(&'a self,recipient:&OriginalConstructionLoan<'_>,work:&OriginalWorkBorrow<'_>,binding:NativeReceivingConstructionBinding)->Result<Option<OriginalConstructionPostProof<'a>>,ValueError>{
  if self.recipient!=Some(recipient.identity()){return Ok(None)}
  let Some((action,work_proof))=self.settled_receipt_source(binding)else{return Ok(None)};
  OriginalConstructionPostProof::authenticate(recipient,action,work,work_proof)
 }
 /// 📥️ Reconciles the same resident Post after its funded consumer finishes.
 pub fn prepare_settled_receipt_transfer<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,binding:NativeReceivingConstructionBinding)->Result<(),ValueError>{
  let (action,_)=self.settled_receipt_source(binding).ok_or_else(||Self::invalid("settled receipt transfer requires the original binding"))?;
  if !self.same_recipient(control)||!self.valid_work_proof(control)?||!Self::recipient(control)?.validates_action(action)?{
   return Err(Self::invalid("settled receipt transfer requires the original recipient and finished Work proof"))
  }
  if self.has_refused_receipt(){self.recover_receipt(control)?;}
  self.prepare_transfer(control)
 }
 /// 🛂️ Authenticates a published Post for this frame before its original receipt is acknowledged.
 pub fn published_receipt_proof<'a>(&'a self,recipient:&OriginalConstructionLoan<'_>,completion:&'a OriginalConstructionCompletion,work:&OriginalWorkBorrow<'_>,binding:NativeReceivingConstructionBinding)->Result<Option<OriginalConstructionPublishedProof<'a>>,ValueError>{
  if self.ready||self.action.is_some()||self.work_action.is_some()||!self.work_settled||self.binding!=Some(binding.work())||self.recipient!=Some(recipient.identity()){return Ok(None)}
  let Some(work_proof)=self.finished_work_proof()else{return Ok(None)};
  if Some(work_proof.actual_work())!=self.child_work(){return Ok(None)}
  let Some(proof)=OriginalConstructionPublishedProof::authenticate(recipient,completion,work,work_proof)?else{return Ok(None)};
  let phase=match proof.status(){OriginalConstructionAcceptStatus::Accepted=>NativeReceivingEffectPhase::Settled,OriginalConstructionAcceptStatus::Refused=>NativeReceivingEffectPhase::ReceiptStarted};
  Ok((self.phase==phase&&proof.action_identity()==binding.action()&&proof.work_binding()==binding.work()&&proof.work_action()==binding.work_action()).then_some(proof))
 }
 /// 🛂️ Reconciles the same published accepted completion without reconstructing its Source or Work proof.
 pub fn prepare_accepted_transfer<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,completion:&OriginalConstructionCompletion,binding:NativeReceivingConstructionBinding)->Result<(),ValueError>{
  if completion.status()!=Some(OriginalConstructionAcceptStatus::Accepted){return Err(Self::invalid("accepted transfer requires an accepted Post"))}
  self.prepare_published_transfer(control,completion,binding)
 }
 /// 🛂️ Reconciles the same published refused completion while its owner remains resident elsewhere.
 pub fn prepare_refused_transfer<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,completion:&OriginalConstructionCompletion,binding:NativeReceivingConstructionBinding)->Result<(),ValueError>{
  if completion.status()!=Some(OriginalConstructionAcceptStatus::Refused){return Err(Self::invalid("refused transfer requires a refused Post"))}
  self.prepare_published_transfer(control,completion,binding)
 }
 /// 🔖️ Reconciles the published original Post before transferring its resident child outcome.
 pub fn prepare_published_transfer<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H,completion:&OriginalConstructionCompletion,binding:NativeReceivingConstructionBinding)->Result<(),ValueError>{
  let phase=match completion.status(){
   Some(OriginalConstructionAcceptStatus::Accepted)=>NativeReceivingEffectPhase::Settled,
   Some(OriginalConstructionAcceptStatus::Refused)=>NativeReceivingEffectPhase::ReceiptStarted,
   None=>return Err(Self::invalid("published transfer requires a settled Post outcome")),
  };
  if self.ready||self.phase!=phase||self.action.is_some()||!completion.is_published()||completion.action_identity()!=Some(binding.action())||completion.work_binding()!=Some(binding.work())||self.binding!=Some(binding.work())||self.work_action.is_some()||self.finished_work_proof().is_none_or(|proof|proof.action_identity()!=binding.work_action())||!self.same_recipient(control)||!self.valid_work_proof(control)?{
   return Err(Self::invalid("published transfer requires the recorded Post, finished Work proof and original recipient"))
  }
  let recipient=Self::recipient(control)?;
  if !recipient.validates_completion(completion)?{return Err(Self::invalid("published transfer requires the recipient to validate the completion"))}
  self.phase=NativeReceivingEffectPhase::Settled;
  self.ready=true;
  Ok(())
 }
 /// 🧾️ Reports the exact physical progress this settled action was receipted with, for its own turn.
 pub fn settled_progress(&self)->Option<RetainedCloneProgress>{self.transfer_ready().then_some(self.settled_progress)}
 /// 👓️ Reports a settled outcome without moving its child or independently retained refusals.
 pub fn transfer_ready(&self)->bool{self.ready&&self.phase==NativeReceivingEffectPhase::Settled}
 /// 🪪️ Identifies the settled original action under its Work owner.
 pub fn transfer_identity(&self,effect:&RetainedAllocationEffect<'_>)->Option<(OriginalWorkBindingIdentity,OriginalWorkActionIdentity)>{let binding=self.binding.filter(|binding|binding.matches_effect(effect))?;if !self.transfer_ready(){return None}Some((binding,self.finished_work_proof()?.action_identity()))}
 /// 🪹️ Checks that no binding or retained custody occupies the frame.
 pub fn is_pristine(&self)->bool{self.has_no_retained_custody()&&self.binding.is_none()&&self.recipient.is_none()&&self.work_issuer.is_none()}
 /// 📐️ Quotes clearing the vacant binding metadata.
 pub fn empty_binding_release_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Option<OriginalWorkBindingIdentity>>()+std::mem::size_of::<Option<OriginalConstructionIssuerIdentity>>()+std::mem::size_of::<Option<OriginalWorkIssuerIdentity>>(),depth:1,..Default::default()}}
 /// ♻️ Releases vacant binding metadata under its original Work.
 pub fn release_empty_binding(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,ValueError>{if !self.has_no_retained_custody()||self.binding.is_some_and(|binding|!binding.matches_effect(effect)){return Err(Self::invalid("empty binding release requires vacant custody and original Work"))}let demand=Self::empty_binding_release_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(false)}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"empty binding release exceeded original Work"))}self.binding=None;self.recipient=None;self.work_issuer=None;Ok(true)}
 /// 📐️ Quotes the outcome and its original transfer Post.
 pub fn tracked_transfer_demand(&self)->Result<RetirementDemand,ValueError>{let mut demand=self.transfer_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<semio_framework_value_native_outcome::OriginalEffectPostIdentity>>()).ok_or_else(||Self::invalid("tracked transfer demand overflow"))?;Ok(demand)}
 /// 📤️ Transfers the outcome together with the actual invocation Post.
 pub fn transfer_tracked_into<'reply,F:From<ValueError>>(&mut self,output:&mut Option<NativeReceivingEffectOutcome<E>>,post:&mut Option<semio_framework_value_native_outcome::OriginalEffectPostIdentity>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,F>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,F>,ValueError>{if output.is_some()||post.is_some()||self.transfer_identity(effect).is_none(){return Ok(reply.complete(Err(Self::invalid("tracked transfer requires the original ready action and vacant slots").into())))}let identity=semio_framework_value_native_outcome::OriginalEffectPostIdentity::from_effect(effect)?;let demand=self.tracked_transfer_demand()?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"tracked transfer exceeded original Work").into())))}drop(self.work_proof.take());*output=Some(self.take_assembled());*post=Some(identity);Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))}
 /// 🪹️ Validates that only a successful child and settled native metadata remain resident.
 fn resident_success(&self)->bool{
  self.transfer_ready()&&self.binding.is_some()&&self.recorded_work()==self.work_reported&&self.relay.child_ref().is_some_and(|turn|turn.result.is_ok())&&self.receipt_primary.native_allocation.as_ref().is_none_or(|outcome|outcome.primary.is_none()&&outcome.quote_refusal.is_none()&&outcome.extent_refusal.is_none()&&outcome.settlement_refusal.is_none())&&!self.relay.is_producer()&&self.producer_refusal.is_none()&&self.action.is_none()&&self.performed.is_none()&&self.partial_work.is_none()&&self.work_claim.is_none()&&self.work_action.is_none()&&self.work_proof.as_ref().is_none_or(|proof|proof.is_finished())&&self.allocation.is_none()&&self.receipt_primary.quote_refusal.is_none()&&self.receipt_primary.primary.is_none()&&self.work_refusal.is_none()&&self.receipt_primary.work_refusal.is_none()&&self.receipt_primary.work_overrun.is_none()&&self.receipt_primary.receipt_refusal.is_none()&&self.receipt_primary.is_empty_apart_from_native_allocation()
 }
 /// 👁️ Borrows the copyable successful step only after its original actions have settled.
 pub fn resident_success_step(&self)->Option<RetainedCloneStep>{if !self.resident_success(){return None}self.relay.child_ref()?.result.as_ref().ok().copied()}
 /// 🧬️ Borrows the exact finished Work proof identity of this successful resident frame.
 pub fn resident_success_identity(&self)->Result<NativeReceivingSuccessIdentity,ValueError>{if !self.resident_success(){return Err(Self::invalid("the resident success identity requires a resident success"))}let proof=self.work_proof.as_ref().filter(|proof|proof.is_finished()).ok_or_else(||Self::invalid("the resident success identity requires a finished work proof"))?;Ok(NativeReceivingSuccessIdentity{binding:self.binding.ok_or_else(||Self::invalid("the resident success identity requires a recorded binding"))?,action:proof.action_identity()})}
 /// 🧷️ Authenticates the same live proof or its paid post-ack marker, never a replacement frame.
 pub fn matches_success_identity(&self,identity:NativeReceivingSuccessIdentity)->bool{if self.ack_identity==Some(identity){return self.phase==NativeReceivingEffectPhase::Empty}self.resident_success_identity().is_ok_and(|actual|actual==identity)}
 /// 📏️ Prices the resident success handoff and the exact terminal identity write.
 pub fn resident_success_driver_demand(&self)->Result<RetirementDemand,ValueError>{if self.ack_identity.is_some(){return Err(Self::invalid("the resident success driver demand requires no pending acknowledgement identity"))}self.resident_success_identity()?;let mut demand=self.resident_success_ack_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<NativeReceivingSuccessIdentity>>()).ok_or_else(||Self::invalid("the resident success driver demand does not fit the copy byte range"))?;Ok(demand)}
 /// 📥️ Acknowledges this exact frame while retaining its original opaque identity in place.
 pub fn retire_resident_success_for_driver(&mut self,identity:NativeReceivingSuccessIdentity,output:&mut Option<RetainedCloneStep>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{if self.ack_identity.is_some()||self.resident_success_identity()?!=identity{return Err(Self::invalid("resident success retirement requires no pending acknowledgement identity and the identity of the resident success"))}let demand=self.resident_success_driver_demand()?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(None)}let Some(mut progress)=self.retire_resident_success_into(output,effect)?else{return Ok(None)};self.ack_identity=Some(identity);progress.copied_bytes=demand.copy_bytes;Ok(Some(progress))}
 /// 📐️ Prices clearing the same paid terminal marker after the acknowledgement owner settles.
 pub fn success_identity_close_demand(&self,identity:NativeReceivingSuccessIdentity)->Result<RetirementDemand,ValueError>{if self.ack_identity!=Some(identity)||self.phase!=NativeReceivingEffectPhase::Empty{return Err(Self::invalid("the success identity close demand requires the acknowledged identity and the Empty phase"))}Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<NativeReceivingSuccessIdentity>>(),depth:1,..Default::default()})}
 /// ♻️ Clears only the same terminal marker under the matching original Source Work.
 pub fn close_success_identity(&mut self,identity:NativeReceivingSuccessIdentity,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{let demand=self.success_identity_close_demand(identity)?;if !identity.binding.matches_effect(effect){return Err(Self::invalid("closing the success identity requires its binding to match the effect"))}if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(None)}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original success identity retirement exceeded its Work"))}self.ack_identity=None;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
 /// 📐️ Prices only the live successful result and metadata retired by its acknowledgement.
 pub fn resident_success_ack_demand(&self)->Result<RetirementDemand,ValueError>{
  if !self.resident_success(){return Err(Self::invalid("the resident success acknowledgement demand requires a resident success"))}
  let sizes=[std::mem::size_of::<Option<RetainedWorkOutcome<RetainedCloneStep,E>>>(),std::mem::size_of::<Option<RetainedCloneStep>>(),std::mem::size_of::<Option<OriginalWorkBindingIdentity>>(),std::mem::size_of::<bool>()*5,std::mem::size_of::<RetainedCloneProgress>(),std::mem::size_of::<NativeReceivingEffectPhase>(),std::mem::size_of::<Option<u64>>(),std::mem::size_of::<Option<OriginalConstructionIssuerIdentity>>(),std::mem::size_of::<Option<RetainedCloneGrant>>(),std::mem::size_of::<Option<usize>>(),std::mem::size_of::<u128>()*2,std::mem::size_of::<Option<OriginalWorkIssuerIdentity>>(),if self.receipt_primary.native_allocation.is_some(){std::mem::size_of::<Option<NativeDecodeAllocationOutcome>>()}else{0},if self.work_proof.is_some(){std::mem::size_of::<Option<OriginalWorkActionProof>>()}else{0}];
  let copy_bytes=sizes.into_iter().try_fold(0usize,|total,size|total.checked_add(size)).ok_or_else(||Self::invalid("the resident success acknowledgement demand does not fit the copy byte range"))?;Ok(RetirementDemand{copy_bytes,depth:1,..Default::default()})
 }
 /// 🧾️ Retires only validated successful native fields under the actual original Work effect.
 pub fn retire_resident_success_into(&mut self,output:&mut Option<RetainedCloneStep>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if output.is_some()||!self.resident_success()||!self.binding.is_some_and(|binding|binding.matches_effect(effect)){return Err(Self::invalid("retiring the resident success requires an empty output, a resident success and a binding matching the effect"))}
  let demand=self.resident_success_ack_demand()?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(None)}
  if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"native success acknowledgement exceeded its original Work"))}
  let turn=self.relay.take_child().expect("validated resident child");let step=match turn.result{Ok(step)=>step,Err(_)=>unreachable!("validated resident success")};drop(self.receipt_primary.native_allocation.take());drop(self.work_proof.take());*output=Some(step);
  self.binding=None;self.ready=false;self.settled_progress=Default::default();self.phase=NativeReceivingEffectPhase::Empty;self.maximum_work=None;self.recipient=None;self.grant=None;self.actual=None;self.unallocated_started=false;self.work_settled=false;self.work_commit_pending=false;self.work_reported=0;self.retiring=false;self.work_issuer=None;self.actual_work=0;
  Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
 }
 /// 📤️ Pays to acknowledge a successful resident result under its original Work binding.
 pub fn acknowledge_resident_success_into<'reply,F:From<ValueError>>(&mut self,output:&mut Option<RetainedCloneStep>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,F>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,F>,ValueError>{
  match self.retire_resident_success_into(output,effect){Ok(Some(progress))=>Ok(reply.complete(Ok(RetainedCloneStep::Complete(progress)))),Ok(None)=>Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))),Err(error)=>Ok(reply.complete(Err(error.into())))}
 }
 fn payout_refusal_demand(occupied:bool,refusal:&ValueError)->RetirementDemand{
  let release_bytes=match &refusal.message{std::borrow::Cow::Owned(message) if occupied=>message.capacity(),_=>0};
  RetirementDemand{copy_bytes:std::mem::size_of::<Option<ValueError>>()*(1+usize::from(!occupied)),release_bytes,depth:1,..Default::default()}
 }
 /// 🗃️ Preserves the first payout grant refusal and retires subsequent refusals under the original Source.
 pub fn settle_payout_grant_refusal(&mut self,refusal:&mut Option<ValueError>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if self.phase!=NativeReceivingEffectPhase::Settled||!self.binding.is_some_and(|binding|binding.matches_effect(effect))||self.finished_work_proof().is_none(){
   return Err(Self::invalid("payout grant refusal requires its unsettled original outcome"));
  }
  Self::settle_payout_refusal(&mut self.receipt_primary.allocation_refusal,refusal,effect)
 }
 /// 📏 Quotes transfer of the first payout grant refusal or physical release of a subsequent one.
 pub fn payout_grant_refusal_demand(&self,refusal:&ValueError)->RetirementDemand{Self::payout_refusal_demand(self.receipt_primary.allocation_refusal.is_some(),refusal)}
 /// 📬 Quotes transfer or release of the receipt refusal from a completed payout retirement.
 pub fn payout_receipt_refusal_demand(&self,refusal:&ValueError)->RetirementDemand{Self::payout_refusal_demand(self.receipt_primary.receipt_refusal.is_some(),refusal)}
 /// 🧾 Preserves the first receipt refusal while the original outcome still owns its Work proof.
 pub fn settle_payout_receipt_refusal(&mut self,refusal:&mut Option<ValueError>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if !self.valid_payout_refusal_effect(effect){
   return Err(Self::invalid("payout receipt refusal requires its resident original outcome"));
  }
  Self::settle_payout_refusal(&mut self.receipt_primary.receipt_refusal,refusal,effect)
 }
 fn settle_payout_refusal(primary:&mut Option<ValueError>,refusal:&mut Option<ValueError>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  let pending=refusal.as_ref().ok_or_else(||Self::invalid("payout refusal is absent"))?;
  let demand=Self::payout_refusal_demand(primary.is_some(),pending);
  if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
  if primary.is_none(){*primary=refusal.take()}else{drop(refusal.take())}
  Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,released_bytes:demand.release_bytes,..Default::default()}))
 }
 /// ⚠️ Quotes an Effect failure in the original receiving outcome.
 pub fn payout_effect_refusal_demand(&self,refusal:&ValueError)->RetirementDemand{Self::payout_refusal_demand(self.receipt_primary.primary.is_some(),refusal)}
 /// 🧾 Keeps the actual payout Effect failure separate from its grant, Work and receipt.
 pub fn settle_payout_effect_refusal(&mut self,refusal:&mut Option<ValueError>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if !self.valid_payout_refusal_effect(effect){return Err(Self::invalid("payout Effect refusal requires its resident original outcome"))}
  Self::settle_payout_refusal(&mut self.receipt_primary.primary,refusal,effect)
 }
 /// ⛽ Quotes retaining a payout Work refusal independently of the original receipt.
 pub fn payout_work_refusal_demand(&self,refusal:&ValueError)->RetirementDemand{
  Self::payout_refusal_demand(self.work_refusal.is_some()&&self.receipt_primary.work_refusal.is_some(),refusal)
 }
 /// 🧾 Keeps actual payout Work errors in the native outcome under the finished original proof.
 pub fn settle_payout_work_refusal(&mut self,refusal:&mut Option<ValueError>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
  if !self.valid_payout_refusal_effect(effect){
   return Err(Self::invalid("payout Work refusal requires its resident original outcome"));
  }
  let slot=if self.work_refusal.is_none(){&mut self.work_refusal}else{&mut self.receipt_primary.work_refusal};
  Self::settle_payout_refusal(slot,refusal,effect)
 }
 fn valid_payout_refusal_effect(&self,effect:&RetainedAllocationEffect<'_>)->bool{
  matches!(self.phase,NativeReceivingEffectPhase::ReceiptStarted|NativeReceivingEffectPhase::Settled)&&self.binding.is_some_and(|binding|binding.matches_effect(effect))&&self.finished_work_proof().is_some()
 }
 /// 📐️ Prices both native frame reset and the complete caller-owned result destination.
 pub fn transfer_demand(&self)->Result<RetirementDemand,ValueError>{if !self.transfer_ready()||self.binding.is_none(){return Err(Self::invalid("the transfer demand requires a transfer-ready frame with a recorded binding"))}Self::retained_outcome_transfer_demand()}
 /// 📦️ Quotes the outcome extent independently of its transfer-ready phase.
 pub fn retained_outcome_transfer_demand()->Result<RetirementDemand,ValueError>{let copy_bytes=std::mem::size_of::<Self>().checked_add(std::mem::size_of::<Option<NativeReceivingEffectOutcome<E>>>()).ok_or_else(||Self::invalid("the transfer demand does not fit the copy byte range"))?;Ok(RetirementDemand{copy_bytes,depth:1,..Default::default()})}
 /// ⛽️ One bounded native transfer moves the already-resident outcome without a callback.
 pub const fn transfer_work_demand(&self)->u64{1}
 /// 📤️ Transfers every original cause only through a funded effect from the same genuine Work owner.
 pub fn transfer_into<'reply,F:From<ValueError>>(&mut self,output:&mut Option<NativeReceivingEffectOutcome<E>>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,F>)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,F>,ValueError>{
  if output.is_some()||!self.transfer_ready()||!self.binding.is_some_and(|binding|binding.matches_effect(effect)){return Ok(reply.complete(Err(Self::invalid("transfer requires an empty output, a transfer-ready frame and a binding matching the effect").into())))}
  let demand=self.transfer_demand()?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<self.transfer_work_demand(){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit,"native outcome transfer exceeded its original Work").into())))}
  if self.work_proof.as_ref().is_some_and(|proof|proof.is_finished()){drop(self.work_proof.take())}*output=Some(self.take_assembled());Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))
 }

 pub fn take<H:NativeReceivingEffectHost+?Sized>(&mut self,control:&mut H)->Result<NativeReceivingEffectOutcome<E>,ValueError>{if self.receipt_primary.has_receipt_completion()||self.work_proof.as_ref().is_some_and(|proof|proof.is_finished()){return Err(Self::invalid("taking the outcome requires no retained receipt completion and no finished work proof"))}self.prepare_transfer(control)?;Ok(self.take_assembled())}
 fn take_assembled(&mut self)->NativeReceivingEffectOutcome<E>{
  let progress=self.settled_progress;let reported=self.work_reported;let actual_work=self.recorded_work();
  let turn=self.relay.take_child().unwrap_or_else(||RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0});
  let allocation=self.receipt_primary.native_allocation.take();
  let allocation_failed=allocation.as_ref().is_some_and(|outcome|outcome.primary.is_some()||outcome.quote_refusal.is_some()||outcome.extent_refusal.is_some()||outcome.settlement_refusal.is_some());
  let refused=turn.result.is_err()||self.producer_refusal.is_some()||self.work_refusal.is_some()||self.receipt_primary.primary.is_some()||self.receipt_primary.quote_refusal.is_some()||self.receipt_primary.allocation_refusal.is_some()||self.receipt_primary.work_refusal.is_some()||self.receipt_primary.work_overrun.is_some()||self.receipt_primary.receipt_refusal.is_some()||allocation_failed;
  let result=if refused||self.receipt_primary.has_receipt_completion(){
   let mut receiving=std::mem::replace(&mut *self.receipt_primary,OriginalReceivingPrimary::empty());
   
   
   
   
   receiving.native_allocation=allocation;
   
   receiving.progress=progress;
   if !refused{receiving.primary=Some(ValueError::literal(ValueRefusalKind::InvariantViolated,"native receiving settled with an unaccepted construction completion"));}
   Err(NativeReceivingEffectFailure{child:turn.result.err(),producer_refusal:self.producer_refusal.take(),work_refusal:self.work_refusal.take(),receiving})
  }else{Ok(turn.result.ok().expect("settled child step"))};
  self.binding=None;self.ready=false;self.settled_progress=Default::default();self.phase=NativeReceivingEffectPhase::Empty;self.maximum_work=None;self.recipient=None;self.action=None;self.grant=None;self.actual=None;self.unallocated_started=false;self.work_settled=false;self.work_commit_pending=false;self.work_reported=0;self.retiring=false;self.work_issuer=None;self.actual_work=0;RetainedWorkOutcome{result,work:actual_work.checked_sub(reported).expect("original action work already reported")}}
}
impl<E:NativeReceivingEffectError> Drop for NativeReceivingEffect<E>{fn drop(&mut self){let empty=self.has_no_retained_custody();assert!(std::thread::panicking()||empty,"native receiving frame requires original callback settlement and paid closure");if empty{unsafe{ManuallyDrop::drop(&mut self.receipt_primary)}}}}

impl<E:NativeReceivingEffectError> crate::retirement::RetirementCursor for NativeReceivingEffect<E>{
 fn next_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{if self.terminal_is_empty(){Ok(Default::default())}else{Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original receiving callbacks and child work must settle before retirement"))}}
 fn next_computational_work(&self,body:usize)->Result<u64,ValueError>{self.next_demand(body)?;Ok(0)}
 fn close_into<'reply>(&mut self,body:usize,_:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,crate::retirement::RetirementStep,semio_framework_value_retirement::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,crate::retirement::RetirementStep,semio_framework_value_retirement::OriginalRetirementFailure>,ValueError>{match self.next_demand(body){Ok(_)=>Ok(reply.complete(Ok(crate::retirement::RetirementStep::Complete(0)))),Err(error)=>Ok(reply.complete(Err(error.into())))}}
 fn recover_close_into<'reply>(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,crate::retirement::RetirementStep,semio_framework_value_retirement::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'reply,crate::retirement::RetirementStep,semio_framework_value_retirement::OriginalRetirementFailure>,ValueError>{self.close_into(body,effect,reply)}
 fn terminal_release_bytes(&self)->Option<usize>{self.terminal_is_empty().then_some(size_of::<Self>())}
 fn terminal_is_empty(&self)->bool{self.has_no_retained_custody()}
}
/// ♻️ Retains the same receiving frame until its original callbacks have settled.
pub struct NativeReceivingEffectRetirement<E:NativeReceivingEffectError>{frame:Option<NativeReceivingEffect<E>>}
impl<E:NativeReceivingEffectError> Drop for NativeReceivingEffectRetirement<E>{fn drop(&mut self){assert!(std::thread::panicking()||self.frame.is_none(),"original receiving frame retirement requires paid closure")}}
impl<E:NativeReceivingEffectError> crate::retirement::RetireOwned for NativeReceivingEffect<E>{
 type RetirementCursor=Self;
 fn retirement_seed(self)->Self{self}
 fn retirement_ready(&self)->bool{self.has_no_retained_custody()}
 fn retirement_birth_bytes(&self)->Option<usize>{self.has_no_retained_custody().then_some(std::mem::size_of::<Self>())}
 fn controlled_retirement_supported()->bool{true}
}

#[cfg(test)]
mod marker_tests{
 use super::*;

 #[test]
 fn vacant_fields_build_the_original_empty_frame_and_allow_partial_cancellation(){
  type Frame=NativeReceivingEffect<ValueError>;
  for cut in 0..=Frame::EMPTY_FIELD_COUNT{
   let mut storage=Box::<Frame>::new_uninit();
   for index in 0..cut{
    let demand=Frame::empty_field_demand(index).unwrap();
    assert!(demand.copy_bytes+std::mem::size_of::<(usize,usize)>()<=32768,"effect field {index}: {demand:?}");
    unsafe{Frame::initialize_empty_field(storage.as_mut_ptr(),index,demand.copy_bytes).unwrap()};
   }
   if cut==Frame::EMPTY_FIELD_COUNT{let frame=unsafe{storage.assume_init()};assert!(frame.has_no_retained_custody());assert_eq!(frame.phase(),NativeReceivingEffectPhase::Empty);drop(frame);}else{drop(storage)}
  }
 }

 #[test]
 fn empty_phase_keeps_an_owned_refusal_out_of_terminal_retirement(){
  let mut frame=NativeReceivingEffect::<ValueError>::empty();assert!(frame.has_no_retained_custody());let error=ValueError::literal(ValueRefusalKind::InvalidValue,"retained refusal");let pointer=error.message.as_ptr();*frame.producer_refusal=Some(error);assert!(!frame.has_no_retained_custody());assert!(!crate::retirement::RetirementCursor::terminal_is_empty(&frame));assert_eq!(frame.producer_refusal.take().unwrap().message.as_ptr(),pointer);*frame.work_claim=Some(Ok(0));assert!(!frame.has_no_retained_custody());frame.work_claim.take();assert!(frame.has_no_retained_custody());
 }

 #[test]
 fn transferring_a_settled_child_preserves_receipt_custody_and_unreported_work(){
  let law:serde_json::Value=serde_json::from_str(include_str!("vacant-custody.json")).unwrap();
  for case in law["transfers"].as_array().unwrap(){
   let mut frame=NativeReceivingEffect::<ValueError>::empty();
   frame.phase=NativeReceivingEffectPhase::Settled;
   frame.actual_work=case["actualWork"].as_u64().unwrap().into();
   frame.work_reported=case["reportedWork"].as_u64().unwrap().into();
   let progress=RetainedCloneProgress{copied_items:1,..Default::default()};
   frame.settled_progress=progress;
   frame.retain_child(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(progress)),work:frame.actual_work});
   let receipt=case["receipt"].as_str().map(|message|ValueError::new(ValueRefusalKind::InvalidValue,message));
   let receipt_ptr=receipt.as_ref().map(|error|error.message.as_ptr());
   if receipt.is_some(){*frame.receipt_primary=OriginalReceivingPrimary::from_decoded_fields(None,None,None,None,None,None,None,None,None,receipt,Default::default());}
   let turn=frame.take_assembled();
   assert_eq!(turn.work,u128::from(case["unreportedWork"].as_u64().unwrap()));
   assert_eq!(turn.result.is_ok(),case["success"].as_bool().unwrap());
   match turn.result{
    Ok(step)=>assert_eq!(step.progress(),progress),
    Err(failure)=>{
     assert_eq!(failure.receiving.progress,progress);
     assert_eq!(failure.receiving.refusal_kind(),Some(ValueRefusalKind::InvariantViolated));
     let retained=failure.receiving.receipt_completion().unwrap();
     assert_eq!(Some(retained.message.as_ref()),case["receipt"].as_str());
     assert_eq!(Some(retained.message.as_ptr()),receipt_ptr);
    }
   }
   assert_eq!(frame.has_no_retained_custody(),case["vacant"].as_bool().unwrap());
  }
 }

 #[test]
 fn real_fresh_source_action_prevents_empty_phase_retirement(){
  struct Work;impl OriginalWorkRecipient for Work{type Context<'a,'b>=(&'a OriginalSourceTurnIssuer,&'a OriginalSourceTurn)where 'b:'a;fn validate_context<'a,'b>(&self,c:&Self::Context<'a,'b>)->Result<(),ValueError>where 'b:'a{c.0.validate(c.1).map_err(Into::into)}fn source_turn<'a,'b>(&self,c:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity>where 'b:'a{Some(c.1.identity())}fn admits<'r,'a,'b>(&mut self,_:&mut Self::Context<'a,'b>,q:OriginalWorkQuote<'r>,_:u64,_:u64)->OriginalWorkQuoteComplete<'r>where 'b:'a{q.complete(Ok(true))}fn settle_partial<'r,'a,'b>(&mut self,_:&mut Self::Context<'a,'b>,q:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r>where 'b:'a{q.complete(Ok(()))}fn recover_partial<'r,'a,'b>(&mut self,_:&mut Self::Context<'a,'b>,q:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r>where 'b:'a{q.pending()}}
  struct Physical;impl OriginalConstructionRecipient for Physical{type Context<'a,'b>=(&'a OriginalSourceTurnIssuer,&'a OriginalSourceTurn)where 'b:'a;fn validate_context<'a,'b>(&self,c:&Self::Context<'a,'b>)->Result<(),ValueError>where 'b:'a{c.0.validate(c.1).map_err(Into::into)}fn source_turn<'a,'b>(&self,c:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity>where 'b:'a{Some(c.1.identity())}fn grant<'r,'a,'b>(&mut self,_:&mut Self::Context<'a,'b>,r:OriginalConstructionGrant<'r>)->OriginalConstructionGrantComplete<'r>where 'b:'a{panic!("fresh cancellation invoked grant")}fn accept<'r,'a,'b>(&mut self,_:&mut Self::Context<'a,'b>,r:OriginalConstructionAccept<'r>)->OriginalConstructionAcceptComplete<'r>where 'b:'a{panic!("fresh cancellation invoked accept")}fn submitted<'a,'b>(&self,_:&Self::Context<'a,'b>)->RetainedCloneProgress where 'b:'a{Default::default()}}
  let law:serde_json::Value=serde_json::from_str(include_str!("vacant-custody.json")).unwrap();let source=OriginalSourceTurnIssuer::new();let turn=source.issue().unwrap();let mut context=(&source,&turn);let mut construction_context=(&source,&turn);let mut work=OriginalWorkAuthority::new(Work);let mut construction=OriginalConstructionAuthority::new(Physical);work.with_loan(&mut context,|loan|{let mut loan=loan.reborrow();let mut original=OriginalWork{state:OriginalWorkState::fresh(),recipient:Some(&mut loan)};construction.with_loan(&mut construction_context,|physical|{let mut frame=NativeReceivingEffect::<ValueError>::empty();physical.begin(Default::default(),&mut frame.action,&OriginalWorkBorrow::new(&mut original)).unwrap();assert_eq!(frame.phase(),NativeReceivingEffectPhase::Empty);assert_eq!(frame.has_no_retained_custody(),law["realAction"].as_bool().unwrap());assert!(!crate::retirement::RetirementCursor::terminal_is_empty(&frame));let mut work=OriginalWorkBorrow::new(&mut original);frame.binding=Some(work.binding_identity().unwrap());frame.recipient=Some(physical.identity());let refusal=ValueError::new(ValueRefusalKind::InvalidValue,law["freshCancel"]["refusal"].as_str().unwrap());let pointer=refusal.message.as_ptr();*frame.producer_refusal=Some(refusal);let other_source=OriginalSourceTurnIssuer::new();let other_turn=other_source.issue().unwrap();let mut other_context=(&other_source,&other_turn);let mut other=OriginalConstructionAuthority::new(Physical);other.with_loan(&mut other_context,|foreign|assert!(frame.cancel_fresh_with_loan(foreign,&mut work).is_err())).unwrap();assert_eq!(frame.action.as_ref().unwrap().phase(),OriginalConstructionPhase::Fresh);frame.cancel_fresh_with_loan(physical,&mut work).unwrap();assert_eq!(frame.phase(),NativeReceivingEffectPhase::Settled);assert_eq!(frame.producer_refusal.as_ref().unwrap().message.as_ptr(),pointer);assert!(!frame.relay.is_producer());physical.finish(&mut frame.action).unwrap();frame.phase=NativeReceivingEffectPhase::Empty;frame.binding=None;frame.recipient=None;drop(frame.producer_refusal.take());assert!(frame.has_no_retained_custody())}).unwrap()}).unwrap();assert!(!work.has_live_actions());
 }

 #[test]
 fn settled_discard_quotes_and_claims_exactly_its_unreported_child_work(){
  struct Work;impl OriginalWorkRecipient for Work{type Context<'a,'b>=(&'a OriginalSourceTurnIssuer,&'a OriginalSourceTurn)where 'b:'a;fn validate_context<'a,'b>(&self,c:&Self::Context<'a,'b>)->Result<(),ValueError>where 'b:'a{c.0.validate(c.1).map_err(Into::into)}fn source_turn<'a,'b>(&self,c:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity>where 'b:'a{Some(c.1.identity())}fn admits<'r,'a,'b>(&mut self,_:&mut Self::Context<'a,'b>,q:OriginalWorkQuote<'r>,_:u64,_:u64)->OriginalWorkQuoteComplete<'r>where 'b:'a{q.complete(Ok(true))}fn settle_partial<'r,'a,'b>(&mut self,_:&mut Self::Context<'a,'b>,q:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r>where 'b:'a{q.complete(Ok(()))}fn recover_partial<'r,'a,'b>(&mut self,_:&mut Self::Context<'a,'b>,q:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r>where 'b:'a{q.pending()}}
  struct Physical;impl OriginalConstructionRecipient for Physical{type Context<'a,'b>=(&'a OriginalSourceTurnIssuer,&'a OriginalSourceTurn)where 'b:'a;fn validate_context<'a,'b>(&self,c:&Self::Context<'a,'b>)->Result<(),ValueError>where 'b:'a{c.0.validate(c.1).map_err(Into::into)}fn source_turn<'a,'b>(&self,c:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity>where 'b:'a{Some(c.1.identity())}fn grant<'r,'a,'b>(&mut self,_:&mut Self::Context<'a,'b>,r:OriginalConstructionGrant<'r>)->OriginalConstructionGrantComplete<'r>where 'b:'a{r.complete(Ok(Default::default()))}fn accept<'r,'a,'b>(&mut self,_:&mut Self::Context<'a,'b>,r:OriginalConstructionAccept<'r>)->OriginalConstructionAcceptComplete<'r>where 'b:'a{r.complete(Ok(()))}fn submitted<'a,'b>(&self,_:&Self::Context<'a,'b>)->RetainedCloneProgress where 'b:'a{Default::default()}}
  let source=OriginalSourceTurnIssuer::new();let turn=source.issue().unwrap();let mut context=(&source,&turn);let mut work=OriginalWorkAuthority::new(Work);
  work.with_loan(&mut context,|loan|{let mut loan=loan.reborrow();let mut original=OriginalWork{state:OriginalWorkState::fresh(),recipient:Some(&mut loan)};let binding=OriginalWorkBorrow::new(&mut original).binding_identity().unwrap();
   let mut frame=NativeReceivingEffect::<ValueError>::empty();assert!(frame.settled_discard_demand().is_err());
   frame.binding=Some(binding);frame.ready=true;frame.phase=NativeReceivingEffectPhase::Settled;frame.relay.set_child(RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvalidValue,"refused child")),work:0});frame.actual_work=5;frame.work_reported=2;
   assert!(frame.transfer_ready()&&frame.child_work_unreported()&&!frame.resident_success());
   assert_eq!(frame.settled_discard_demand().unwrap(),frame.transfer_demand().unwrap());
   assert_eq!(frame.settled_discard_work_demand().unwrap(),frame.transfer_work_demand()+3);
   assert_eq!(frame.claim_child_work(),3);assert!(!frame.child_work_unreported());assert_eq!(frame.settled_discard_work_demand().unwrap(),frame.transfer_work_demand());
   drop(frame.relay.take_child());frame.binding=None;frame.ready=false;frame.phase=NativeReceivingEffectPhase::Empty;frame.actual_work=0;frame.work_reported=0;assert!(frame.has_no_retained_custody());
  }).unwrap();
 }

 #[test]
 fn explicit_marker_never_invents_a_post_from_child_progress(){
  let corpus:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::repo_text!("🧰️framework/🔨️modules/🌱️value/🛬️decode/🛂️allocation/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();for case in corpus["receivingMarkerCases"].as_array().unwrap(){let actual=case["actual"].as_u64().map(|value|value as usize);let retained=case["retained"].as_u64().unwrap()as usize;let progress=RetainedCloneProgress{retained_capacity_bytes:retained,..Default::default()};let error=marker_mismatch(actual,progress);assert_eq!(error.is_some(),case["mismatch"].as_bool().unwrap());if let Some(error)=error{assert_eq!(error.retained_progress(),progress);}}
 }


}


/// 🚦️ Returns actual settled custody or leaves the original action resident.
pub enum NativeReceivingEffectPoll<E:NativeReceivingEffectError>{Pending{work:u128},Complete(RetainedWorkOutcome<RetainedCloneStep,NativeReceivingEffectFailure<E>>)}

#[path="✅️success/🦀️.rs"]mod success_acknowledgement;

#[path="⚠️failure/🦀️.rs"]mod failure_data;


impl<E:NativeReceivingEffectError> NativeReceivingEffect<E>{
 /// 🧩️ Counts the native fields in the vacant receiving frame.
 pub const fn vacant_field_count()->usize{28}
 /// 📐️ Quotes one actual vacant frame field.
 ///
 /// # Safety
 /// The pointer must address suitably aligned storage for this frame.
 pub unsafe fn vacant_field_size(target:*mut std::mem::MaybeUninit<Self>,index:usize)->Option<usize>{fn field_size<T>(_:*mut T)->usize{std::mem::size_of::<T>()}let target=target.cast::<Self>();unsafe{match index{0=>Some(field_size(std::ptr::addr_of_mut!((*target).ack_identity))),1=>Some(field_size(std::ptr::addr_of_mut!((*target).binding))),2=>Some(field_size(std::ptr::addr_of_mut!((*target).ready))),3=>Some(field_size(std::ptr::addr_of_mut!((*target).settled_progress))),4=>Some(field_size(std::ptr::addr_of_mut!((*target).phase))),5=>Some(field_size(std::ptr::addr_of_mut!((*target).maximum_work))),6=>Some(field_size(std::ptr::addr_of_mut!((*target).relay))),7=>Some(field_size(std::ptr::addr_of_mut!((*target).producer_refusal))),8=>Some(field_size(std::ptr::addr_of_mut!((*target).recipient))),9=>Some(field_size(std::ptr::addr_of_mut!((*target).action))),10=>Some(field_size(std::ptr::addr_of_mut!((*target).demand))),11=>Some(field_size(std::ptr::addr_of_mut!((*target).grant))),12=>Some(field_size(std::ptr::addr_of_mut!((*target).actual))),13=>Some(field_size(std::ptr::addr_of_mut!((*target).unallocated_started))),14=>Some(field_size(std::ptr::addr_of_mut!((*target).work_settled))),15=>Some(field_size(std::ptr::addr_of_mut!((*target).work_commit_pending))),16=>Some(field_size(std::ptr::addr_of_mut!((*target).work_reported))),17=>Some(field_size(std::ptr::addr_of_mut!((*target).retiring))),18=>Some(field_size(std::ptr::addr_of_mut!((*target).actual_work))),19=>Some(field_size(std::ptr::addr_of_mut!((*target).performed))),20=>Some(field_size(std::ptr::addr_of_mut!((*target).partial_work))),21=>Some(field_size(std::ptr::addr_of_mut!((*target).work_claim))),22=>Some(field_size(std::ptr::addr_of_mut!((*target).work_proof))),23=>Some(field_size(std::ptr::addr_of_mut!((*target).work_action))),24=>Some(field_size(std::ptr::addr_of_mut!((*target).work_issuer))),25=>Some(field_size(std::ptr::addr_of_mut!((*target).allocation))),26=>Some(field_size(std::ptr::addr_of_mut!((*target).work_refusal))),27=>Some(field_size(std::ptr::addr_of_mut!((*target).receipt_primary))),_=>None}}}
 /// 🌱️ Initializes exactly one field of an untyped vacant frame.
 ///
 /// # Safety
 /// The pointer must address untyped, aligned frame storage; each field must be written exactly once before treating it as initialized.
 pub unsafe fn write_vacant_field(target:*mut std::mem::MaybeUninit<Self>,index:usize)->bool{let target=target.cast::<Self>();unsafe{match index{0=>std::ptr::addr_of_mut!((*target).ack_identity).write(None),1=>std::ptr::addr_of_mut!((*target).binding).write(None),2=>std::ptr::addr_of_mut!((*target).ready).write(false),3=>std::ptr::addr_of_mut!((*target).settled_progress).write(RetainedCloneProgress{copied_items:0,copied_bytes:0,retained_capacity_bytes:0,released_bytes:0}),4=>std::ptr::addr_of_mut!((*target).phase).write(NativeReceivingEffectPhase::Empty),5=>std::ptr::addr_of_mut!((*target).maximum_work).write(None),6=>std::ptr::addr_of_mut!((*target).relay).write(ManuallyDrop::new(EffectRelay::Empty)),7=>std::ptr::addr_of_mut!((*target).producer_refusal).write(ManuallyDrop::new(None)),8=>std::ptr::addr_of_mut!((*target).recipient).write(None),9=>std::ptr::addr_of_mut!((*target).action).write(None),10=>std::ptr::addr_of_mut!((*target).demand).write(RetirementDemand{copy_bytes:0,capacity_bytes:0,release_bytes:0,depth:0}),11=>std::ptr::addr_of_mut!((*target).grant).write(None),12=>std::ptr::addr_of_mut!((*target).actual).write(None),13=>std::ptr::addr_of_mut!((*target).unallocated_started).write(false),14=>std::ptr::addr_of_mut!((*target).work_settled).write(false),15=>std::ptr::addr_of_mut!((*target).work_commit_pending).write(false),16=>std::ptr::addr_of_mut!((*target).work_reported).write(0),17=>std::ptr::addr_of_mut!((*target).retiring).write(false),18=>std::ptr::addr_of_mut!((*target).actual_work).write(0),19=>std::ptr::addr_of_mut!((*target).performed).write(None),20=>std::ptr::addr_of_mut!((*target).partial_work).write(ManuallyDrop::new(None)),21=>std::ptr::addr_of_mut!((*target).work_claim).write(ManuallyDrop::new(None)),22=>std::ptr::addr_of_mut!((*target).work_proof).write(None),23=>std::ptr::addr_of_mut!((*target).work_action).write(None),24=>std::ptr::addr_of_mut!((*target).work_issuer).write(None),25=>std::ptr::addr_of_mut!((*target).allocation).write(ManuallyDrop::new(None)),26=>std::ptr::addr_of_mut!((*target).work_refusal).write(ManuallyDrop::new(None)),27=>std::ptr::addr_of_mut!((*target).receipt_primary).write(ManuallyDrop::new(OriginalReceivingPrimary::empty())),_=>return false}}true}
}



