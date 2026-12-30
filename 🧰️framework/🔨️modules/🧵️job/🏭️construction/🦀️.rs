//! 🏗️ The original Job decoder owns generic construction, candidate custody and complete physical receipts.
use super::{StepContext,OriginalTurnFailure,Generation,OperationId,OriginalPayloadSourceIdentity};
use semio_framework_value_retained_clone::{ValueError, ValueRefusalKind, RetirementDemand, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
/// 📏️ One defining owner declares all five independent currencies before a native birth.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct OriginalConstructionDemand{pub items:usize,pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
impl OriginalConstructionDemand{
 pub fn fits(self,grant:RetainedCloneGrant)->bool{self.items>0&&self.depth>0&&self.items<=grant.maximum_items&&self.copy_bytes<=grant.maximum_copy_bytes&&self.capacity_bytes<=grant.maximum_capacity_bytes&&self.release_bytes<=grant.maximum_release_bytes&&self.depth<=grant.maximum_depth}
 pub fn physical(self)->RetirementDemand{RetirementDemand{copy_bytes:self.copy_bytes,capacity_bytes:self.capacity_bytes,release_bytes:self.release_bytes,depth:self.depth}}
}
/// 🚦️ Constructor progress never substitutes a summary for its retained complete causes.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OriginalConstructionStatus{Pending,Ready,Failed}
/// 🧮️ The items one failure transfer posts: the Source refusal and its child move together as one atomic transfer, so a lifecycle step funded with a single item can pay it.
pub const ORIGINAL_CONSTRUCTION_FAILURE_ITEMS:usize=1;
/// 🧳️ The actual child and independent original Source refusals move together.
#[derive(Debug,semio_framework_value::RetireOwned)]
#[value(crate="::semio_framework_value")]
pub struct OriginalConstructionFailure{pub source:super::OriginalNativeReceivingOutcome,pub child:Option<Result<RetainedCloneProgress,super::OriginalReceivingPrimary>>}

/// 🧭️ Names which independently owned construction cause a failure reports first.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OriginalConstructionOrigin{Native,Operation,Context,ReceiptRefusal,SourcePosting}
/// 🔎️ The typed first cause of a construction failure: its origin and closed refusal kind.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct OriginalConstructionReason{pub origin:OriginalConstructionOrigin,pub kind:Option<ValueRefusalKind>}
enum ConstructionCause<'a>{Native(&'a super::OriginalReceivingPrimary),Value(&'a ValueError)}
impl OriginalConstructionFailure{
 /// 🚨️ Reports this failure under its first actual cause kind and origin rather than a generic refusal.
 pub fn refusal(&self)->ValueError{let Some(reason)=self.reason()else{return ValueError::invariant("construction failed without a retained cause")};let kind=reason.kind.unwrap_or(ValueRefusalKind::InvariantViolated);ValueError::literal(kind,match reason.origin{OriginalConstructionOrigin::Native=>"original construction failed in its native child",OriginalConstructionOrigin::Operation=>"original construction failed in its Source operation",OriginalConstructionOrigin::Context=>"original construction failed in its Source context",OriginalConstructionOrigin::ReceiptRefusal=>"original construction failed at its receipt",OriginalConstructionOrigin::SourcePosting=>"original construction failed posting to its Source"})}
 /// 🔎️ Exposes the first retained cause as a typed reason instead of hiding it behind a generic refusal.
 pub fn reason(&self)->Option<OriginalConstructionReason>{let call=self.source.call.as_ref().err();let kind=|e:&ValueError|Some(e.kind);[self.child.as_ref().and_then(|child|child.as_ref().err()).map(|e|(OriginalConstructionOrigin::Native,e.refusal_kind())),call.and_then(|e|e.operation.as_ref()).map(|e|(OriginalConstructionOrigin::Operation,kind(e))),call.and_then(|e|e.context.as_ref()).map(|e|(OriginalConstructionOrigin::Context,kind(e))),call.and_then(|e|e.receipt_refusal.as_ref()).map(|e|(OriginalConstructionOrigin::ReceiptRefusal,kind(e))),self.source.source_refusal.as_ref().map(|e|(OriginalConstructionOrigin::SourcePosting,kind(e)))].into_iter().flatten().next().map(|(origin,kind)|OriginalConstructionReason{origin,kind})}
 fn cause(&self,index:usize)->Result<(&'static str,ConstructionCause<'_>),ValueError>{let call=self.source.call.as_ref().err();[self.child.as_ref().and_then(|child|child.as_ref().err()).map(|e|("native",ConstructionCause::Native(e))),call.and_then(|e|e.operation.as_ref()).map(|e|("operation",ConstructionCause::Value(e))),call.and_then(|e|e.context.as_ref()).map(|e|("context",ConstructionCause::Value(e))),call.and_then(|e|e.receipt_refusal.as_ref()).map(|e|("receiptRefusal",ConstructionCause::Value(e))),self.source.source_refusal.as_ref().map(|e|("sourcePosting",ConstructionCause::Value(e)))].into_iter().flatten().nth(index).ok_or_else(||ValueError::invariant("construction cause ordinal changed"))}
 fn cause_count(&self)->usize{usize::from(self.child.as_ref().is_some_and(Result::is_err))+self.source.call.as_ref().err().map_or(0,|e|usize::from(e.operation.is_some())+usize::from(e.context.is_some())+usize::from(e.receipt_refusal.is_some()))+usize::from(self.source.source_refusal.is_some())}
}
impl super::OriginalDomainProjection for OriginalConstructionFailure{
 fn projection_identity(&self)->usize{self as*const Self as usize}
 fn projection_view(&self,path:&[usize])->Result<super::OriginalDomainView<'_>,ValueError>{let Some((&index,rest))=path.split_first()else{return Ok(super::OriginalDomainView::IntrinsicObject(self.cause_count()))};match self.cause(index)?.1{ConstructionCause::Native(error)=>super::project_original_receiving_primary(error,rest),ConstructionCause::Value(error)=>super::project_original_value_error(error,rest)}}
 fn projection_key(&self,path:&[usize],index:usize)->Result<&str,ValueError>{let Some((&field,rest))=path.split_first()else{return self.cause(index).map(|(name,_)|name)};match self.cause(field)?.1{ConstructionCause::Native(error)=>super::key_original_receiving_primary(error,rest,index),ConstructionCause::Value(error)=>super::key_original_value_error(error,rest,index)}}
}
impl super::OriginalDomainFailure for OriginalConstructionFailure{
 fn domain_code(&self)->&str{"original-construction"}
 fn domain_message(&self)->&str{"Original native construction failed"}
 fn domain_retained_progress(&self)->RetainedCloneProgress{self.child.as_ref().map_or_else(Default::default,|result|match result{Ok(progress)=>*progress,Err(error)=>error.retained_progress()})}
}
/// 🏭️ Resident producer identity; each turn lends only the one selected construction call.
#[derive(Default,semio_framework_value::RetireOwned)]
#[value(crate="::semio_framework_value")]
pub struct ConstructionProducer{claimed:bool}
/// 🧵️ Lends the genuine Source witness and the selected construction call for one original effect.
pub struct ConstructionRun<'turn,'source>{witness:semio_framework_value_native_owned::native_decoding::owned::OriginalSourceTurnWitness<'source>,run:&'turn mut dyn FnMut(&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>}
impl semio_framework_value_native_owned::native_decoding::OriginalEffectProducer for ConstructionProducer{
 type Output=RetainedCloneStep;type Failure=ValueError;type Context<'turn,'source>=ConstructionRun<'turn,'source> where 'source:'turn;
 fn validate_context<'turn,'source>(&self,_:&Self::Context<'turn,'source>)->Result<(),ValueError>where 'source:'turn{Ok(())}
 fn source_turn<'turn,'source>(&self,context:&Self::Context<'turn,'source>)->Option<super::OriginalSourceTurnIdentity>where 'source:'turn{Some(context.witness.identity())}
 fn receive<'reply,'turn,'source>(&mut self,context:&mut Self::Context<'turn,'source>,effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,reply:semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply,RetainedCloneStep,ValueError>)->Result<semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply,RetainedCloneStep,ValueError>,ValueError>where 'source:'turn{self.claimed=true;let result=(context.run)(effect);Ok(reply.complete(result))}
 fn recover<'reply,'turn,'source>(&mut self,_:&mut Self::Context<'turn,'source>,_:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>,reply:semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply,RetainedCloneStep,ValueError>)->Result<semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply,RetainedCloneStep,ValueError>,ValueError>where 'source:'turn{Ok(reply.pending())}
}
fn child_primary(failure:semio_framework_value_native_owned::native_decoding::NativeReceivingEffectFailure<ValueError>)->super::OriginalReceivingPrimary{let mut receiving=failure.receiving;receiving.allocation_refusal=failure.child.or(receiving.allocation_refusal.take());receiving.primary=receiving.primary.take().or(failure.producer_refusal);receiving.work_refusal=receiving.work_refusal.take().or(failure.work_refusal);receiving}
#[derive(Clone, Copy, PartialEq, Eq, semio_framework_value::RetireOwned)]
#[value(crate="::semio_framework_value")]
enum InterruptedConstruction { Retry, SettleCandidate }

/// 🏠️ One caller-owned frame survives callback interruption and every failed publication.
#[derive(Default,semio_framework_value::RetireOwned)]
#[value(crate="::semio_framework_value")]
pub struct OriginalConstructionAdmission{binding:Option<super::OriginalSourceBinding>,authority:Option<semio_framework_value_native_owned::native_decoding::OriginalEffectAuthority<ConstructionProducer>>,frame:semio_framework_value_native_owned::native_decoding::NativeReceivingEffect,source:Option<super::OriginalNativeReceivingOutcome>,child:Option<Result<RetainedCloneProgress,super::OriginalReceivingPrimary>>,recovery:Option<super::OriginalNativeReceivingOutcome<Result<(),super::OriginalReceivingPrimary>>>,deadline:Option<InterruptedConstruction>,failed_taken:bool,complete:bool}
impl OriginalConstructionAdmission{
 semio_framework_value::initialization::original_empty_fields!(EMPTY_METADATA_FIELDS,empty_metadata_demand,initialize_empty_metadata;
  binding=None,authority=None,source=None,child=None,recovery=None,deadline=None,failed_taken=false,complete=false
 );
 /// 📏️ Number of independently initialized vacant admission fields.
 pub const EMPTY_FIELD_COUNT:usize=semio_framework_value_native_owned::native_decoding::NativeReceivingEffect::<ValueError>::EMPTY_FIELD_COUNT+Self::EMPTY_METADATA_FIELDS;
 /// 🧮️ Quotes one final-address vacant admission field.
 pub fn empty_field_demand(index:usize)->Result<RetirementDemand,ValueError>{let n=semio_framework_value_native_owned::native_decoding::NativeReceivingEffect::<ValueError>::EMPTY_FIELD_COUNT;if index<n{semio_framework_value_native_owned::native_decoding::NativeReceivingEffect::<ValueError>::empty_field_demand(index)}else{Self::empty_metadata_demand(index-n)}}
 /// 🌱️ Places one vacant field in exclusive, uninitialized final storage.
 /// # Safety
 /// Initialize every field exactly once before using or dropping the admission.
 pub unsafe fn initialize_empty_field(target:*mut Self,index:usize,bytes:usize)->Result<(),ValueError>{let n=semio_framework_value_native_owned::native_decoding::NativeReceivingEffect::<ValueError>::EMPTY_FIELD_COUNT;if index<n{unsafe{semio_framework_value_native_owned::native_decoding::NativeReceivingEffect::<ValueError>::initialize_empty_field(std::ptr::addr_of_mut!((*target).frame),index,bytes)}}else{unsafe{Self::initialize_empty_metadata(target,index-n,0,bytes).map(|_|())}}}
 /// 🫆️ Refuses any caller or source other than the one that bound this construction, whatever state the owner is in.
 pub fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{cx.original_source_parent()?.validate_borrowed_context(cx)?;if self.binding.is_some_and(|binding|!binding.matches(cx)){return Err(ValueError::invariant("constructor changed its actual Source").into())}Ok(())}
 /// 🧾️ True while a born candidate still owns its unsettled Source outcome, which the next constructor call must settle before any reset.
 pub fn settling(&self)->bool{self.source.is_some()}
 /// 🔎️ Borrows the exact retained Source and child causes until their paid transfer or retirement.
 pub fn failure_view(&self)->Option<(&super::OriginalNativeReceivingOutcome,Option<&Result<RetainedCloneProgress,super::OriginalReceivingPrimary>>)> {if !self.failure_untaken(){return None}self.source.as_ref().map(|source|(source,self.child.as_ref()))}
 /// 🧷️ Keeps the first static cause of the causes about to move, without allocating, for a later refusal of the same admission.
 fn remember_moved_cause(&self){
  let Some((source,child))=self.failure_view()else{return};let call=source.call.as_ref().err();
  let errors=[call.and_then(|call|call.operation.as_ref()),call.and_then(|call|call.context.as_ref()),call.and_then(|call|call.receipt_refusal.as_ref()),source.source_refusal.as_ref(),source.scope_refusal.as_ref(),source.observation_refusal.as_ref(),source.settlement_refusal.as_ref()];
  let cause=errors.into_iter().flatten().find_map(|error|match &error.message{std::borrow::Cow::Borrowed(message)=>Some((error.kind,*message)),std::borrow::Cow::Owned(_)=>Some((error.kind,"computed message, see its destination"))}).or_else(||child.and_then(|child|child.as_ref().err()).and_then(|error|error.refusal_kind()).map(|kind|(kind,"native receiving refusal")));
  if cause.is_some(){LAST_MOVED_CAUSE.with(|last|last.set(cause));}
 }
 /// 🚨️ Names a failed attempt's owner and every retained cause with its kind and message, while the causes stay resident.
 pub fn failure_refusal(&self,owner:&str)->ValueError{
  let Some((source,child))=self.failure_view()else{return ValueError::new(ValueRefusalKind::InvariantViolated,match LAST_MOVED_CAUSE.with(std::cell::Cell::get){Some((kind,message))=>format!("original construction of {owner} failed; its causes already moved to their destination; the last moved cause was {kind:?}: {message}"),None=>format!("original construction of {owner} failed; its causes already moved to their destination")})};
  let call=source.call.as_ref().err();let mut kind=None;let mut causes=Vec::new();
  if let Some(error)=child.and_then(|child|child.as_ref().err()){kind=error.refusal_kind();causes.push(format!("native {error:?}"));}
  for(name,error)in[("operation",call.and_then(|call|call.operation.as_ref())),("context",call.and_then(|call|call.context.as_ref())),("receipt",call.and_then(|call|call.receipt_refusal.as_ref())),("source posting",source.source_refusal.as_ref()),("scope",source.scope_refusal.as_ref()),("observation",source.observation_refusal.as_ref()),("settlement",source.settlement_refusal.as_ref())]{if let Some(error)=error{kind.get_or_insert(error.kind);causes.push(format!("{name} {:?}: {}",error.kind,error.message));}}
  ValueError::new(kind.unwrap_or(ValueRefusalKind::InvariantViolated),format!("original construction of {owner} failed: {}",causes.join("; ")))
 }
 /// 🧾️ Reports a failure whose causes still await their paid move into the caller's destination.
 pub fn failure_untaken(&self)->bool{self.is_failed()&&!self.failed_taken}
 /// ❌️ Reports a failed construction, whether or not its causes were already moved out.
 pub fn is_failed(&self)->bool{
  self.failed_taken || self.deadline != Some(InterruptedConstruction::Retry) && (
   self.source.as_ref().is_some_and(|source| source.call.is_err() || source.source_refusal.is_some())
    || self.child.as_ref().is_some_and(Result::is_err)
  )
 }
 /// 🔁️ Explicitly retires a completed attempt before its caller advances to another construction.
 pub fn reset_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if self.is_failed()||self.source.is_some()||self.child.is_some()||!self.frame.has_no_retained_custody(){return Err(ValueError::invariant("constructor still owns an unfinished attempt").into())}if !self.complete{return Ok(true)}if construction_metadata(cx,std::mem::size_of::<bool>(),1)?{self.complete=false;return Ok(true)}Ok(false)}
 fn release_authority(&mut self){if let Some(authority)=self.authority.take(){if let Err(authority)=authority.into_producer().map(drop){self.authority=Some(authority)}}}
 pub fn pending_recovery(&mut self)->Option<&mut semio_framework_value_native_owned::native_decoding::NativeReceivingEffect>{self.frame.pending_recovery()}
 /// 🧵️ True while the constructor's native frame was interrupted before its source settled: the state a resumed construction re-enters through the recovery branch of [`admit_original_construction`].
 pub fn frame_interrupted(&self)->bool{self.source.is_none()&&!self.complete&&!self.is_failed()&&!self.frame.has_no_retained_custody()}
 /// 🧭️ Whether this admission's in-flight construction belongs to the caller's actual Source.
 pub fn matches(&self,cx:&StepContext<'_>)->bool{self.binding.is_some_and(|binding|binding.matches(cx))}
 /// 📏️ Quotes the next interrupted recovery or settled metadata retirement on its original Source.
 pub fn interrupted_retirement_demand(&self)->RetirementDemand{
  if self.recovery.is_some(){return RetirementDemand{copy_bytes:std::mem::size_of_val(&self.recovery)*2,depth:1,..Default::default()}}
  if !self.frame.has_no_retained_custody(){return self.frame.pending_request().map(|(demand,_)|demand).unwrap_or(RetirementDemand{depth:1,..Default::default()})}
  self.close_demand()
 }
 /// 🛟️ Recovers an interrupted receiving frame on its original retirement Source before closing it.
 pub fn retire_interrupted_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;
  if self.recovery.is_some(){
   let bytes=std::mem::size_of_val(&self.recovery).checked_mul(2).ok_or_else(||ValueError::invariant("construction recovery outcome quote overflows"))?;
   let work=u64::try_from(bytes).ok().and_then(|n|n.checked_add(1)).ok_or_else(||ValueError::invariant("construction recovery work quote overflows"))?;
   let progress=RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()<work||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(false)}
   cx.retained_progress().checked_add(progress)?;let outcome=self.recovery.take().expect("retained recovery outcome");let failure=!outcome.call.as_ref().is_ok_and(|child|child.is_ok())||outcome.source_refusal.is_some();cx.consume_fuel(work);let receipt=cx.consume_retained(progress);
   if failure{let mut failure=OriginalTurnFailure::from(super::OriginalTurnPrimary::NativeRetirementSource(outcome));failure.effects=progress;failure.receipt_refusal=receipt.err();return Err(failure)}receipt?;return Ok(false)
  }
  if !self.frame.has_no_retained_custody(){
   use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPhase as Phase;
   use semio_framework_value_native_owned::native_decoding::NativeDecodeAllocationPhase as AllocationPhase;
   let (demand,work)=self.frame.pending_request().unwrap_or((RetirementDemand{depth:1,..Default::default()},1));let quote=StepContext::native_retirement_quote(demand,work);let frame=&mut self.frame;
   cx.with_native_retirement_receiving_value(&mut self.recovery,quote,|native,_,_|{
    let result:Result<(),super::OriginalReceivingPrimary>=match frame.phase(){
     Phase::Empty=>native.cancel_fresh_receiving(frame).map_err(Into::into),
     Phase::GrantStarted=>native.recover_receiving_grant(frame).map(|_|()).map_err(Into::into),
     Phase::Granted=>native.cancel_unstarted_receiving(frame).map_err(Into::into),
     Phase::ReceiptStarted=>native.recover_receiving_receipt(frame).map(|_|()).map_err(Into::into),
     Phase::EffectStarted if frame.allocation_progress().is_some_and(|state|matches!(state.phase(),AllocationPhase::QuoteStarted|AllocationPhase::SettlementStarted))=>native.recover_receiving_allocation_callback(frame).map(|_|()).map_err(Into::into),
     Phase::EffectStarted|Phase::EffectFinished|Phase::Settled=>native.finish_receiving(frame).result.map(|_|()),
    };Ok(result)
   })?;return Ok(false)
  }
  self.close_step(cx)
 }
 /// 🪞️ One owner close turn over the admission's settled control: the step carries exactly the control this turn retired, and completes once the admission is terminal.
 pub fn retire_step(&mut self,cx:&mut StepContext<'_>)->Result<crate::InteractiveJobCloseStep,OriginalTurnFailure>{
  let before=cx.retained_progress();let settled=self.terminal_is_empty()||self.close_step(cx)?&&self.terminal_is_empty();let after=cx.retained_progress();
  let progress=RetainedCloneProgress{copied_items:after.copied_items-before.copied_items,copied_bytes:after.copied_bytes-before.copied_bytes,retained_capacity_bytes:after.retained_capacity_bytes-before.retained_capacity_bytes,released_bytes:after.released_bytes-before.released_bytes};
  Ok(if settled{crate::InteractiveJobCloseStep::Complete{progress}}else{crate::InteractiveJobCloseStep::Pending{progress}})
 }
 /// 🧾️ Retires one slot of a born candidate whose unsettled Source outcome is no longer wanted, returning true once the admission is terminal.
 pub fn retire_born_candidate_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.close_step(cx)}
 pub fn terminal_is_empty(&self)->bool{self.binding.is_none()&&self.authority.is_none()&&self.source.is_none()&&self.child.is_none()&&self.recovery.is_none()&&self.deadline.is_none()&&!self.complete&&!self.failed_taken&&self.frame.has_no_retained_custody()}
 /// 📏️ Quotes the next single metadata slot, leaving a producer refusal in its original receiver.
 pub fn close_demand(&self) -> RetirementDemand {
  let copy_bytes = if !self.frame.has_no_retained_custody() {
   0
  } else if self.failure_untaken() {
   self.take_failure_bytes()
  } else if self.deadline == Some(InterruptedConstruction::Retry) && self.child.is_some() {
   std::mem::size_of_val(&self.child)
  } else if self.source.is_some() {
   std::mem::size_of_val(&self.source)+usize::from(self.deadline.is_some())*std::mem::size_of_val(&self.deadline)
  } else if self.child.is_some() {
   std::mem::size_of_val(&self.child)
  } else if self.authority.is_some() {
   std::mem::size_of_val(&self.authority)
  } else if self.complete || self.failed_taken {
   std::mem::size_of::<bool>()
  } else if self.binding.is_some() {
   std::mem::size_of_val(&self.binding)
  } else {
   return Default::default();
  };
  RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
 }
 /// 🧮️ The next constructor close can spend one retained item, or the failure transfer's items while its causes were never taken.
 pub fn close_items(&self) -> usize { if self.failure_untaken() { ORIGINAL_CONSTRUCTION_FAILURE_ITEMS } else { 1 } }

 /// ♻️ Retires one settled control slot, preserving original Source identity until the last slot.
 pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
  self.validate(cx)?;
  if self.terminal_is_empty() { return Ok(true); }
  if self.recovery.is_some(){return Ok(false)}
  if !self.frame.has_no_retained_custody() {
   return Ok(false);
  }
  if self.failure_untaken() {
   if construction_metadata(cx, self.take_failure_bytes(), ORIGINAL_CONSTRUCTION_FAILURE_ITEMS)? {
    drop(self.source.take());
    drop(self.child.take());
    self.failed_taken = true;
   }
   return Ok(false);
  }
  if !construction_metadata(cx, self.close_demand().copy_bytes, self.close_items())? {
   return Ok(false);
  }
  if self.deadline == Some(InterruptedConstruction::Retry) && self.child.is_some() {
   self.child = None;
  } else if self.source.is_some() {
   self.source = None;
   self.deadline = None;
  } else if self.child.is_some() {
   self.child = None;
  } else if self.authority.is_some() {
   self.release_authority();
   if self.authority.is_some() {
    return Err(ValueError::invariant("constructor authority still owns an action").into());
   }
  } else if self.complete {
   self.complete = false;
  } else if self.failed_taken {
   self.failed_taken = false;
  } else {
   self.binding = None;
  }
  Ok(self.terminal_is_empty())
 }
 fn take_failure_bytes(&self)->usize{std::mem::size_of::<Option<OriginalConstructionFailure>>()+std::mem::size_of::<Option<super::OriginalNativeReceivingOutcome>>()+std::mem::size_of_val(&self.child)+std::mem::size_of::<bool>()}
 /// 📐️ Quotes moving this admission's retained failure into its owner's empty resident slot: the items it posts and its physical demand.
 pub fn take_failure_demand(&self)->OriginalConstructionDemand{OriginalConstructionDemand{items:ORIGINAL_CONSTRUCTION_FAILURE_ITEMS,copy_bytes:self.take_failure_bytes(),capacity_bytes:0,release_bytes:0,depth:1}}
 /// 📤️ Transfers all original causes only to the caller's actual empty destination.
 pub fn take_failure_into_step(&mut self,output:&mut Option<OriginalConstructionFailure>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if output.is_some(){return Err(ValueError::invariant("construction failure destination is occupied").into())}if !self.is_failed()||self.failed_taken{return Ok(false)}let bytes=self.take_failure_bytes();if !construction_metadata(cx,bytes,ORIGINAL_CONSTRUCTION_FAILURE_ITEMS)?{return Ok(false)}self.remember_moved_cause();*output=Some(OriginalConstructionFailure{source:self.source.take().expect("failed constructor retains its Source outcome"),child:self.child.take()});self.failed_taken=true;Ok(true)}
}
thread_local!{static LAST_MOVED_CAUSE:std::cell::Cell<Option<(ValueRefusalKind,&'static str)>>=const{std::cell::Cell::new(None)};}
fn construction_metadata(cx:&mut StepContext<'_>,bytes:usize,items:usize)->Result<bool,OriginalTurnFailure>{let progress=RetainedCloneProgress{copied_items:items,copied_bytes:bytes,..Default::default()};if cx.retirement_should_yield()||cx.fuel_remaining()<items as u64||cx.retained_grant().maximum_depth==0||!progress.fits(cx.retained_grant()){return Ok(false)}cx.consume_retained(progress)?;cx.consume_fuel(items as u64);Ok(true)}
/// 🧾️ Quotes the control charged outside the constructor's own claim in one settled turn: the Source binding, then release of the Source outcome and child and the reset (items, copy bytes and fuel).
pub fn original_construction_settle_overhead()->(usize,usize,u64){
 let release=std::mem::size_of::<Option<super::OriginalNativeReceivingOutcome>>()+std::mem::size_of::<Option<Result<RetainedCloneProgress,super::OriginalReceivingPrimary>>>()+std::mem::size_of::<Option<semio_framework_value_native_owned::native_decoding::OriginalEffectAuthority<ConstructionProducer>>>()+std::mem::size_of::<bool>()+std::mem::size_of::<Option<InterruptedConstruction>>();
 let copy=2*std::mem::size_of::<Option<super::OriginalSourceBinding>>()+release+std::mem::size_of::<bool>();
 (6,copy,6)
}
/// 🧾️ The construction actions one nested receiving level acknowledges inside an open receiving scope: binding its Source, placing its acknowledgement producer and acknowledging its resident success, each one item of the native receiving frame.
pub const ORIGINAL_RECEIVING_ACKNOWLEDGEMENT_ACTIONS:usize=3;
/// 🪙️ Quotes the grant an open receiving scope claims for one receiving step of exact physical `demand`: its own action plus the acknowledgement actions of every nested level it may open.
pub fn original_receiving_scope_quote(demand:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:ORIGINAL_RECEIVING_ACKNOWLEDGEMENT_ACTIONS*demand.depth.max(1),maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth}}
/// 🧮️ Quotes the full cost of one settled construction in a single turn, checked before any charge and assuming the decoder's Source loan and return table are already admitted (`admit_step`, `admit_original_return_table`): constructor, candidate, capture and Source outcome, the first receiving scope's headroom and the settle metadata including the Source binding, with its fuel.
pub fn original_construction_settled_quote<O>(demand:OriginalConstructionDemand,work:u64)->Result<(OriginalConstructionDemand,u64),ValueError>{
 let(complete,total)=original_construction_reserve::<O>(demand,work)?;let(items,copy,fuel)=original_construction_settle_overhead();let(scope_items,scope_copy,scope_fuel)=super::original_receiving_scope_headroom();
 let overflow=||ValueError::invariant("settled construction quote overflow");
 Ok((OriginalConstructionDemand{items:complete.items.checked_add(items).and_then(|n|n.checked_add(scope_items)).ok_or_else(overflow)?,copy_bytes:complete.copy_bytes.checked_add(copy).and_then(|n|n.checked_add(scope_copy)).ok_or_else(overflow)?,..complete},total.checked_add(fuel).and_then(|n|n.checked_add(scope_fuel)).ok_or_else(overflow)?))
}
fn construction_grant(demand:OriginalConstructionDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:demand.items,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth}}
/// 🎫️ Quotes the whole grant and fuel a caller funds one turn with so a settled construction settles in it: the settled quote plus the origin refresh every turn of a decoder with a return table pays from its grant before the business runs.
pub fn original_construction_settled_turn_quote<O>(demand:OriginalConstructionDemand,work:u64)->Result<(RetainedCloneGrant,u64),ValueError>{
 let(business,fuel)=original_construction_settled_quote::<O>(demand,work)?;super::original_return_refresh_turn_quote()?.beneath(construction_grant(business),fuel)
}
/// 🪜️ The closing turns a decoder needs once every owner it served has retired: its receiving scope retires its stock after at most one pending Source observation, its state closes, and its Source loan returns through its closing phases.
pub const ORIGINAL_DECODER_TEARDOWN_STEPS:usize=ORIGINAL_SCOPE_RETIREMENT_STEPS+1+ORIGINAL_SOURCE_LOAN_CLOSE_STEPS;
const ORIGINAL_SCOPE_RETIREMENT_STEPS:usize=2;
const ORIGINAL_SOURCE_LOAN_CLOSE_STEPS:usize=5;
/// 🪜️ Quotes the grant and fuel of each closing turn of a decoder after every owner it served has retired: the origin refresh plus the larger of its state closure and its Source loan closure.
pub fn original_decoder_teardown_quote(decoder:&super::OriginalJobDecodeOwner)->Result<(RetainedCloneGrant,u64),ValueError>{
 let state=decoder.retirement_demands(0)?;let source=std::mem::size_of::<Option<super::OriginalCallerSourceLoan>>();
 let step=RetainedCloneGrant{maximum_items:2,maximum_copy_bytes:state.copy_bytes.max(source),maximum_capacity_bytes:state.capacity_bytes,maximum_release_bytes:state.release_bytes,maximum_depth:state.depth.max(1)};
 super::original_return_refresh_turn_quote()?.beneath(step,1)
}
/// 📏️ Quotes the complete same-turn constructor, candidate, capture and Source result plan. Every construction runs inside its own native frame, so the quote is never shallower than depth 1: a caller demand of depth 0 (a default or empty `RetirementDemand`) is quoted as the frame it needs, never as a quote no ceiling can fit.
pub fn original_construction_reserve<O>(demand:OriginalConstructionDemand,work:u64)->Result<(OriginalConstructionDemand,u64),ValueError>{
 let source=super::OriginalNativeReceivingOutcome::<()>::placement();let capture=std::mem::size_of::<Option<Result<RetainedCloneProgress,super::OriginalReceivingPrimary>>>();
 let items=demand.items.checked_add(2).and_then(|n|n.checked_add(source.copied_items)).and_then(|n|n.checked_add(ORIGINAL_CONSTRUCTION_CAPTURE_ITEMS)).ok_or_else(||ValueError::invariant("construction item quote overflow"))?;
 let copy=demand.copy_bytes.checked_add(std::mem::size_of::<Option<O>>()).and_then(|n|n.checked_add(capture)).and_then(|n|n.checked_add(source.copied_bytes)).and_then(|n|n.checked_add(original_construction_capture_bytes())).ok_or_else(||ValueError::invariant("construction copy quote overflow"))?;
 let work=work.checked_add(4).ok_or_else(||ValueError::invariant("construction work quote overflow"))?;
 Ok((OriginalConstructionDemand{items,copy_bytes:copy,depth:demand.depth.max(1),..demand},work))
}
/// 🪙️ Quotes the smallest single-turn grant one construction of `demand` makes progress under: its same-turn reserve plus the control rows of the receiving scope that runs it (the Source outcome placement and two more). A turn whose grant is below it yields without spending, and a host whose largest grant is below it can never run the construction.
pub fn original_construction_step_floor<O>(demand:OriginalConstructionDemand)->Result<RetainedCloneGrant,ValueError>{
 let(reserve,_)=original_construction_reserve::<O>(demand,1)?;let items=super::OriginalNativeReceivingOutcome::<()>::placement().copied_items.checked_add(2).and_then(|n|reserve.items.checked_add(n)).ok_or_else(||ValueError::invariant("construction step floor overflow"))?;
 Ok(RetainedCloneGrant{maximum_items:items,..construction_grant(reserve)})
}
const ORIGINAL_CONSTRUCTION_CAPTURE_ITEMS:usize=1;
fn original_construction_capture_bytes()->usize{std::mem::size_of::<Option<Result<RetainedCloneProgress,super::OriginalReceivingPrimary>>>()+std::mem::size_of::<Option<InterruptedConstruction>>()}
/// 🎟️ The actual caller retains candidate, allocation frame, complete native child and Source outcome.
pub fn admit_original_construction<O>(context:&mut StepContext<'_>,output:&mut Option<O>,admission:&mut OriginalConstructionAdmission,demand:OriginalConstructionDemand,work:u64,construct:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::construction::NativeConstructionScope<'_, '_>,&mut Option<usize>)->semio_framework_value_retained_clone::RetainedWorkOutcome<(O,RetainedCloneProgress)>)->Result<OriginalConstructionStatus,OriginalTurnFailure>{
 original_construction_step(context,output,admission,demand,work,false,construct)
}


/// 🔁️ Advances original construction while retaining a born candidate across a deadline until its receipt is settled.
pub fn admit_original_construction_resumable_step<O>(context:&mut StepContext<'_>,output:&mut Option<O>,admission:&mut OriginalConstructionAdmission,demand:OriginalConstructionDemand,work:u64,construct:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::construction::NativeConstructionScope<'_, '_>,&mut Option<usize>)->semio_framework_value_retained_clone::RetainedWorkOutcome<(O,RetainedCloneProgress)>)->Result<OriginalConstructionStatus,OriginalTurnFailure>{
 original_construction_step(context,output,admission,demand,work,true,construct)
}

fn original_construction_step<O>(context:&mut StepContext<'_>,output:&mut Option<O>,admission:&mut OriginalConstructionAdmission,demand:OriginalConstructionDemand,work:u64,resume_candidate:bool,construct:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::construction::NativeConstructionScope<'_, '_>,&mut Option<usize>)->semio_framework_value_retained_clone::RetainedWorkOutcome<(O,RetainedCloneProgress)>)->Result<OriginalConstructionStatus,OriginalTurnFailure>{
 admission.validate(context)?;
 if admission.is_failed(){return Ok(OriginalConstructionStatus::Failed)}
 if admission.complete{return if output.is_some(){Ok(OriginalConstructionStatus::Ready)}else{Err(ValueError::invariant("completed construction lost its retained candidate").into())}}
 let recovering=!admission.frame.has_no_retained_custody();
 if admission.source.is_some(){
    if admission.deadline == Some(InterruptedConstruction::Retry) {
        admission.close_step(context)?;
        return Ok(OriginalConstructionStatus::Pending);
    }
    if recovering {
        if construction_metadata(context,std::mem::size_of_val(&admission.source),1)?{admission.source=None;}
        return Ok(OriginalConstructionStatus::Pending);
    }
    if admission.deadline == Some(InterruptedConstruction::SettleCandidate) && context.is_cancelled() {
        return Ok(OriginalConstructionStatus::Pending);
    }
    let ready=output.is_some()&&admission.child.is_some();
    let bytes=std::mem::size_of_val(&admission.source)+std::mem::size_of_val(&admission.child)+std::mem::size_of_val(&admission.authority)+std::mem::size_of::<bool>()+usize::from(admission.deadline.is_some())*std::mem::size_of_val(&admission.deadline);
    if !construction_metadata(context,bytes,3)?{return Ok(OriginalConstructionStatus::Pending)}
    admission.source=None;admission.child=None;admission.deadline=None;admission.release_authority();admission.complete=ready;
    return Ok(if ready{OriginalConstructionStatus::Ready}else{OriginalConstructionStatus::Pending})
 }
 if output.is_some()&&!recovering{return Err(ValueError::invariant("construction requires its original empty candidate").into())}
 if context.is_cancelled()||context.should_yield(){return Ok(OriginalConstructionStatus::Pending)}
 if admission.binding.is_none(){if construction_metadata(context,std::mem::size_of_val(&admission.binding),1)?{admission.binding=Some(super::OriginalSourceBinding::borrow(context))}return Ok(OriginalConstructionStatus::Pending)}
 let candidate=std::mem::size_of::<Option<O>>();let capture=RetainedCloneProgress{copied_items:1,copied_bytes:original_construction_capture_bytes(),..Default::default()};let(quoted,total_work)=original_construction_reserve::<O>(demand,work)?;
 let complete=OriginalConstructionDemand{items:quoted.items.saturating_sub(capture.copied_items),copy_bytes:quoted.copy_bytes.saturating_sub(capture.copied_bytes),..quoted};
 let owed=if admission.authority.is_none(){quoted}else{complete};
 let(ceiling,_)=context.original_turn_ceiling();let ceiling=if ceiling.maximum_depth==0{context.retained_grant()}else{ceiling};
 if work>0&&!recovering&&(demand.items==0||demand.depth==0){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original construction quote names no depth, so no grant can ever fund it: a step with nothing to construct must not admit a construction").into())}
 if work>0&&!owed.fits(ceiling){return Err(ValueError::new(ValueRefusalKind::OwnershipLimit,format!("original construction of {} needs {} items, {} copy bytes, {} capacity bytes, {} release bytes at depth {} beyond what the turn ceiling can ever issue ({} items, {} copy bytes, {} capacity bytes, {} release bytes at depth {})",std::any::type_name::<O>(),owed.items,owed.copy_bytes,owed.capacity_bytes,owed.release_bytes,owed.depth,ceiling.maximum_items,ceiling.maximum_copy_bytes,ceiling.maximum_capacity_bytes,ceiling.maximum_release_bytes,ceiling.maximum_depth)).with_retained_progress(RetainedCloneProgress::default()).into())}
 if work==0||!owed.fits(context.retained_grant())||context.fuel_remaining()<total_work{return Ok(OriginalConstructionStatus::Pending)}
 // The resident authority keeps the capture reservation across retries until
 // this attempt is settled or closed. A new attempt pays for its own capture.
 if admission.authority.is_none(){context.consume_retained(capture)?;context.consume_fuel(1);}
 let mut physical=demand.physical();physical.copy_bytes+=candidate;let body_grant=RetainedCloneGrant{maximum_items:demand.items,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
 let OriginalConstructionAdmission{frame,source,child,authority,deadline,..}=admission;
 let authority=authority.get_or_insert_with(||semio_framework_value_native_owned::native_decoding::OriginalEffectAuthority::new(ConstructionProducer::default()));
 let mut producer_entered=false;
 let mut checkpoint_deferred=false;
 let quote=RetainedCloneGrant{maximum_items:complete.items,maximum_copy_bytes:complete.copy_bytes,maximum_capacity_bytes:complete.capacity_bytes,maximum_release_bytes:complete.release_bytes,maximum_depth:complete.depth};
 let interruption = context.with_native_receiving_exact_interruption(source,(quote,total_work),|native,_body_grant,readiness|{
  let source_witness=native.source_witness()?;let mut construct=Some(construct);
  let poll=native.receive_prepared_construction(physical,frame,work+1,authority,|scope,effect,authority,action|{
   let mut run=|effect:&mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>|->Result<RetainedCloneStep,ValueError>{
    producer_entered=true;
    if output.is_some(){return Err(ValueError::invariant("construction cannot overwrite its retained candidate"))}
    let construct=construct.take().ok_or_else(||ValueError::invariant("construction call already consumed"))?;
    let turn=scope.with_limits(body_grant,work,|scope|construct(scope,effect.actual()))?;
    if effect.actual().is_none(){if let Ok((_,progress))=&turn.result{if progress.retained_capacity_bytes!=0{*effect.actual()=Some(progress.retained_capacity_bytes)}}}
    let step=turn.result.and_then(|(candidate,progress)|{*output=Some(candidate);progress.checked_add(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<O>>(),..Default::default()}).map(RetainedCloneStep::Complete)});
    let total=turn.work.checked_add(u128::from(output.is_some())).expect("primitive work is bounded by its held construction scope");
    let owed=u64::try_from(total.saturating_sub(effect.performed_work())).map_err(|_|ValueError::invariant("construction work overflow"))?;
    if owed!=0&&!effect.performed(owed)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"construction exceeded its original work"))}
    let step=step?;
    if let Err(error)=scope.checkpoint() {
      if !resume_candidate || readiness.interruption()!=Some(super::NativeReadinessInterruption::Deadline) || !borrowed_empty_cancellation(&error) {
       return Err(error.with_retained_progress(step.progress()));
      }
      checkpoint_deferred=true;
    }
    Ok(step)
   };
   authority.drive(&mut ConstructionRun{witness:source_witness,run:&mut run},effect,action)
  })?;
  if let semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll::Complete(turn)=poll{*child=Some(turn.result.map(|step|step.progress()).map_err(child_primary));}
  Ok(())
 })?;
 // The physical receipt belongs to this caller, even when the candidate's metadata
 // must wait for another turn. Other admissions may use this context in between.
 if source.is_some() { context.settle_receiving_scope()?; }
 if checkpoint_deferred
  &&frame.has_no_retained_custody()
  &&source.as_ref().is_some_and(|source| source.call.is_ok() && source.source_refusal.is_none())
  &&child.as_ref().is_some_and(Result::is_ok)
 {
  *deadline=Some(InterruptedConstruction::SettleCandidate);
 }else if interruption==Some(super::NativeReadinessInterruption::Deadline)
  &&!context.is_cancelled()
  &&!producer_entered
  &&output.is_none()
  &&frame.has_no_retained_custody()
  &&source.as_ref().is_some_and(|source| empty_deadline_refusal(source, child.as_ref()))
 {
  *deadline=Some(InterruptedConstruction::Retry);
 }
 Ok(if admission.is_failed(){OriginalConstructionStatus::Failed}else{OriginalConstructionStatus::Pending})
}

fn empty_deadline_refusal(
 source: &super::OriginalNativeReceivingOutcome,
 child: Option<&Result<RetainedCloneProgress, super::OriginalReceivingPrimary>>,
) -> bool {
 if source.source_refusal.is_some() { return false; }
 match (&source.call, child) {
  (Err(failure), None) => failure.output.is_none()
   && failure.context.is_none()
   && failure.receipt_refusal.is_none()
   && failure.operation.as_ref().is_some_and(borrowed_empty_cancellation),
  (Ok(()), Some(Err(failure))) => failure.is_empty_apart_from_native_allocation()
   && failure.native_allocation.as_ref().is_some_and(|allocation| {
    allocation.request.is_none()
     && !allocation.admitted
     && allocation.actual.is_none()
     && allocation.quote_refusal.is_none()
     && allocation.extent_refusal.is_none()
     && allocation.settlement_refusal.is_none()
     && allocation.primary.as_ref().is_some_and(borrowed_empty_cancellation)
   }),
  _ => false,
 }
}

fn borrowed_empty_cancellation(error: &ValueError) -> bool {
 error.kind == ValueRefusalKind::Canceled
  && error.retained_progress() == RetainedCloneProgress::default()
  && matches!(&error.message, std::borrow::Cow::Borrowed(_))
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
/// 🧭️ Drives bind, construct and settle as far as this turn allows over the caller's resident admission and output: `Ok(true)` when settled, `Ok(false)` when the next turn must continue with the same admission and output; a quote above the operation ceiling is a typed refusal. The turn reserves the full settled quote before charging anything. A deadline after the constructor retains a failed receipt for retirement.
pub fn admit_original_construction_settled<O>(context:&mut StepContext<'_>,admission:&mut OriginalConstructionAdmission,output:&mut Option<O>,demand:OriginalConstructionDemand,work:u64,construct:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::construction::NativeConstructionScope<'_,'_>,&mut Option<usize>)->semio_framework_value::RetainedWorkOutcome<(O,RetainedCloneProgress)>)->Result<bool,OriginalTurnFailure>{
    settle_original_construction(context,admission,output,demand,work,construct)
}

fn settle_original_construction<O>(context:&mut StepContext<'_>,admission:&mut OriginalConstructionAdmission,output:&mut Option<O>,demand:OriginalConstructionDemand,work:u64,construct:impl FnOnce(&mut semio_framework_value_native_owned::native_decoding::construction::NativeConstructionScope<'_,'_>,&mut Option<usize>)->semio_framework_value::RetainedWorkOutcome<(O,RetainedCloneProgress)>)->Result<bool,OriginalTurnFailure>{
    let mut construct=Some(construct);
    let(settle,fuel_floor)=original_construction_settled_quote::<O>(demand,work)?;
    let(ceiling,ceiling_fuel)=context.original_turn_ceiling();
    if !settle.fits(ceiling)||fuel_floor>ceiling_fuel{return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"original construction quote exceeds the largest grant any turn can have").into())}
    let mut committed=false;
    loop{
        if output.is_some()&&admission.terminal_is_empty(){return Ok(true)}
        if output.is_none()&&!committed{
            if context.retirement_should_yield()||context.fuel_remaining()<fuel_floor||!settle.fits(context.retained_grant()){return Ok(false)}
            committed=true;
        }
        let fuel=context.fuel_remaining();
        let status=original_construction_step(context,output,admission,demand,work,true,|scope,actual|match construct.take(){
            Some(construct)=>construct(scope,actual),
            None=>semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original constructor ran twice")),work:0},
        })?;
        if admission.deadline==Some(InterruptedConstruction::SettleCandidate){return Ok(false)}
        match status{
            OriginalConstructionStatus::Ready=>{
                if output.is_none()||admission.binding.is_none()||!admission.complete{return Err(ValueError::invariant("settled construction lost its candidate or Source").into())}
                if admission.authority.is_some()||admission.source.is_some()||admission.child.is_some()||admission.recovery.is_some()||admission.deadline.is_some()||admission.failed_taken||!admission.frame.has_no_retained_custody(){return Err(ValueError::invariant("settled construction retains unfinished authority").into())}
                let bytes=std::mem::size_of::<bool>()+std::mem::size_of_val(&admission.binding);
                if !construction_metadata(context,bytes,2)?{return Ok(false)}
                admission.complete=false;admission.binding=None;return Ok(true)
            }
            OriginalConstructionStatus::Failed=>return Err(admission.failure_refusal(&format!("{} quoting {demand:?}",std::any::type_name::<O>())).into()),
            OriginalConstructionStatus::Pending=>if context.fuel_remaining()==fuel{return Ok(false)},
        }
    }
}

