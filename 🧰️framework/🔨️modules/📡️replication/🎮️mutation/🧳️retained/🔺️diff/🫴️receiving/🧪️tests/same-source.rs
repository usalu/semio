use semio_framework_value_native_decoding_continuation::NativeDecodeContinuationWithRetirement;
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use semio_framework_replication_retained as sut;
#[path="../../../../../../🌱️value/📽️projection/👁️post/🧪️testing/🦀️.rs"]
mod post_fixture;
use post_fixture::PostFixture;
use semio_framework_value_testing_allocator as _;
use sut::retained::{RetainedDiffPreflightStep};
use semio_framework_value::{ErasedSnapshotRetirement,RetirementDemand,ValueError,retained_clone::{RetainedCloneGrant,RetainedCloneRef,RetainedCloneStep,RetainedCloneProgress}};
use semio_framework_value::shared_issuance::SealedShared;
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use std::mem::size_of;
#[derive(semio_framework_value::RetireOwned)]
struct Diff{text:String}
#[derive(semio_framework_value::RetireOwned)]
struct Projection{text:Option<SealedShared<String>>}
#[path="../../../../../../🌱️value/🛬️decode/🏭️construction/🧪️tests/source-bank.rs"]
mod source_bank;
fn effect_same_source<E:semio_framework_value_native_owned::native_decoding::NativeReceivingEffectError>(control:&mut NativeDecodeControl<'_>,demand:RetirementDemand,work:u64,frame:&mut semio_framework_value_native_owned::native_decoding::NativeReceivingEffect<E>,run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<RetainedCloneStep,E>)->Result<semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll<E>,ValueError>{control.receive_effect(demand,work,frame,|_,effect|run(effect))}

fn generalize_same_source<F>(call:F)->F where F:for<'r> FnMut(&mut semio_framework_value::RetainedAllocationEffect<'_>,semio_framework_value_control_contract::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,bool)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,ValueError>{call}
type SameSourceCall<'a,T,E>=dyn for<'r> FnMut(&mut semio_framework_value::RetainedAllocationEffect<'_>,semio_framework_value_control_contract::OriginalEffectReply<'r,T,E>,bool)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'r,T,E>,ValueError>+'a;
struct SameSourceTurn<T,E>(semio_framework_value_control_contract::OriginalSourceTurnIdentity,std::marker::PhantomData<fn()->(T,E)>);
struct SameSourceFrame<'a,'b,T,E>{call:&'a mut SameSourceCall<'b,T,E>}
impl<T:'static,E:'static> semio_framework_value_control_contract::OriginalEffectProducer for SameSourceTurn<T,E>{
 type Output=T;type Failure=E;type Context<'a,'b>=SameSourceFrame<'a,'b,T,E> where 'b:'a;
 fn validate_context<'a,'b>(&self,_:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a{Ok(())}
 fn source_turn<'a,'b>(&self,_:&Self::Context<'a,'b>)->Option<semio_framework_value_control_contract::OriginalSourceTurnIdentity> where 'b:'a{Some(self.0)}
 fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'r,T,E>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'r,T,E>,ValueError> where 'b:'a{(c.call)(effect,reply,false)}
 fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'r,T,E>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'r,T,E>,ValueError> where 'b:'a{(c.call)(effect,reply,true)}
}

fn relay_preflight_result<'r>(inner:&Option<Result<RetainedDiffPreflightStep,semio_framework_value::OriginalRetirementFailure>>,binding:&mut Option<semio_framework_value_control_contract::OriginalWorkBindingIdentity>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,ValueError>{
 let Some(result)=inner.as_ref()else{return Ok(reply.pending())};
 let copy=preflight_relay_copy();
 if effect.remaining_work_units()?<1||!sut::retained_mutation_demand_fits(RetirementDemand{copy_bytes:copy,depth:1,..Default::default()},effect.grant()){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original preflight relay lacks its paid reply extent"))}
 if !effect.performed(1)?{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original preflight relay exceeded its Work"))}
 *binding=Some(semio_framework_value_control_contract::OriginalWorkBindingIdentity::from_effect(effect));
 let mut progress=match result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};
 progress.copied_items=progress.copied_items.max(1);progress.copied_bytes=progress.copied_bytes.checked_add(copy).ok_or_else(||ValueError::invariant("original preflight relay extent overflow"))?;
 Ok(reply.complete(Ok(RetainedCloneStep::Progress(progress))))
}

fn preflight_relay_demand(mut demand:RetirementDemand)->Result<RetirementDemand,ValueError>{demand.copy_bytes=demand.copy_bytes.checked_add(preflight_relay_copy()).ok_or_else(||ValueError::invariant("original preflight relay extent overflow"))?;Ok(demand)}
fn preflight_relay_work(work:u64)->Result<u64,ValueError>{work.checked_add(1).ok_or_else(||ValueError::invariant("original preflight relay Work overflow"))}

fn preflight_nested_same_source<'r>(owner:&mut sut::retained::RetainedDiffOwner<Projection,Diff>,diff:RetainedCloneRef<'_,Diff>,original:RetainedCloneRef<'_,Projection>,post:RetainedCloneRef<'_,Projection>,body:usize,maximum:u64,inner:&mut Option<Result<RetainedDiffPreflightStep,semio_framework_value::OriginalRetirementFailure>>,binding:&mut Option<semio_framework_value_control_contract::OriginalWorkBindingIdentity>,native:&mut NativeDecodeControl<'_>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:semio_framework_value_control_contract::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,recover:bool)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,ValueError>{
 if inner.is_none(){if !recover{let demand=preflight_relay_demand(owner.preflight_demand(diff,original,post,body,maximum)?)?;let work=preflight_relay_work(owner.preflight_work_demand(diff,original,post,body,maximum)?)?;if !sut::retained_mutation_demand_fits(demand,effect.grant())||effect.remaining_work_units()?<work{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}}let copy=preflight_relay_copy();let grant=effect.grant();let grant=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes.checked_sub(copy).ok_or_else(||ValueError::invariant("original preflight relay grant"))?,..grant};let work=effect.remaining_work_units()?.checked_sub(1).ok_or_else(||ValueError::invariant("original preflight relay Work"))?;let mut child=effect.reborrow(grant,work)?;let nested=semio_framework_value_control_contract::OriginalEffectReply::borrow(inner)?;if recover{drop(sut::retained::recover_preflight_retained_diff_into(owner,diff,original,post,body,maximum,&mut child,native,nested)?)}else{drop(sut::retained::preflight_retained_diff_into(owner,diff,original,post,body,maximum,&mut child,native,nested)?);}}
 relay_preflight_result(inner,binding,effect,reply)
}

fn preflight_relay_copy()->usize{size_of::<RetainedCloneProgress>()+size_of::<Option<semio_framework_value_control_contract::OriginalWorkBindingIdentity>>()+2*size_of::<Option<Result<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>>>()}

type SameSourcePreflight=Result<RetainedDiffPreflightStep,semio_framework_value::OriginalRetirementFailure>;
fn take_preflight_result_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<SameSourcePreflight>>()+size_of::<Option<semio_framework_value_control_contract::OriginalWorkBindingIdentity>>(),depth:1,..Default::default()}}
fn take_preflight_result(inner:&mut Option<SameSourcePreflight>,binding:&mut Option<semio_framework_value_control_contract::OriginalWorkBindingIdentity>,output:&mut Option<SameSourcePreflight>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<RetainedCloneStep,ValueError>{
 let demand=take_preflight_result_demand();if inner.is_none()||output.is_some()||!binding.is_some_and(|binding|binding.matches_effect(effect)){return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::invariant("original preflight handback requires one resident result")),work:0}}
 let remaining=match effect.remaining_work_units(){Ok(work)=>work,Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error),work:0}};
 if remaining<1||!sut::retained_mutation_demand_fits(demand,effect.grant()){return semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}
 match effect.performed(1){Ok(true)=>{},Ok(false)=>return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original preflight handback exceeded its Work")),work:0},Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error),work:0}}
 *output=inner.take();*binding=None;semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1}
}

struct SameSourcePreflightFrame{
 authority:Option<semio_framework_value_control_contract::OriginalEffectAuthority<SameSourceTurn<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>>>,
 receiving:semio_framework_value_native_owned::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
 handback:semio_framework_value_native_owned::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,
 handoff_authority:Option<semio_framework_value_control_contract::OriginalEffectAuthority<SameSourceTurn<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>>>,
 outcome:Option<semio_framework_value_native_owned::native_decoding::NativeReceivingEffectOutcome<semio_framework_value::OriginalRetirementFailure>>,
 handoff_quote:Option<(RetirementDemand,u64)>,
 parent_quote:Option<(RetirementDemand,u64)>,
 inner:Option<SameSourcePreflight>,
 binding:Option<semio_framework_value_control_contract::OriginalWorkBindingIdentity>,
 output:Option<SameSourcePreflight>,
}
impl SameSourcePreflightFrame{
 fn new(source:semio_framework_value_control_contract::OriginalSourceTurnIdentity)->Self{Self{authority:Some(semio_framework_value_control_contract::OriginalEffectAuthority::new(SameSourceTurn(source,std::marker::PhantomData))),receiving:Default::default(),handback:Default::default(),handoff_authority:Some(semio_framework_value_control_contract::OriginalEffectAuthority::new(SameSourceTurn(source,std::marker::PhantomData))),outcome:None,handoff_quote:None,parent_quote:None,inner:None,binding:None,output:None}}
}

fn drive_preflight_same_source(frame:&mut SameSourcePreflightFrame,owner:&mut sut::retained::RetainedDiffOwner<Projection,Diff>,diff:RetainedCloneRef<'_,Diff>,original:RetainedCloneRef<'_,Projection>,post:RetainedCloneRef<'_,Projection>,body:usize,maximum:u64,demand:RetirementDemand,work:u64,native:&mut NativeDecodeControl<'_>)->Result<semio_framework_value_native_owned::native_decoding::NativeReceivingEffectState,ValueError>{
 let inner=&mut frame.inner;let binding=&mut frame.binding;
 native.receive_original_effect_retained_with(demand,work,&mut frame.receiving,frame.authority.as_mut().expect("original parent authority"),|native,effect,authority,action|{
  let mut call=generalize_same_source(|effect,reply,recover|preflight_nested_same_source(owner,diff,original,post,body,maximum,inner,binding,native,effect,reply,recover));
  authority.drive(&mut SameSourceFrame{call:&mut call},effect,action)
 })
}

fn handback_preflight_result(frame:&mut SameSourcePreflightFrame,native:&mut NativeDecodeControl<'_>)->Result<semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll<semio_framework_value::OriginalRetirementFailure>,ValueError>{
 let inner=&mut frame.inner;let binding=&mut frame.binding;let output=&mut frame.output;
 effect_same_source::<semio_framework_value::OriginalRetirementFailure>(native,take_preflight_result_demand(),1,&mut frame.handback,|effect|{let turn=take_preflight_result(inner,binding,output,effect);semio_framework_value::RetainedWorkOutcome{result:turn.result.map_err(Into::into),work:turn.work}})
}

static ORIGINAL_RECEIPT_REFUSAL:&str="original field receipt was refused";
thread_local!{static OBSERVED_NATIVE_FAILURE:std::cell::Cell<u8>=const{std::cell::Cell::new(0)};static OBSERVED_FAILURE_PROGRESS:std::cell::Cell<Option<RetainedCloneProgress>>=const{std::cell::Cell::new(None)};}
fn observe_native_failure(failure:&semio_framework_value_native_owned::native_decoding::NativeReceivingFailure){
 use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectError;
 let mut facts=1u8|same_source_cases::failure_variant(failure);if let Some(cause)=failure.cause(){if cause.kind==semio_framework_value::ValueRefusalKind::WorkLimit{facts|=2}if cause.kind==semio_framework_value::ValueRefusalKind::Canceled{facts|=4}if cause.message.as_ptr()==ORIGINAL_RECEIPT_REFUSAL.as_ptr()&&cause.message.len()==ORIGINAL_RECEIPT_REFUSAL.len(){facts|=32}}let primary=failure.primary();if primary.has_receipt_completion(){facts|=8}if primary.receipt_refusal.is_some(){facts|=16}OBSERVED_NATIVE_FAILURE.with(|observed|observed.set(facts));OBSERVED_FAILURE_PROGRESS.with(|observed|observed.set(Some(failure.retained_progress())));
}
struct SameSourceApply{
 projection:semio_framework_value::retained_clone::RetainedOwnedProjectionAdmission<String>,
 field:semio_framework_value_native_owned::native_decoding::owned::NativeIntrinsicSharedField<String>,
 staged:std::mem::ManuallyDrop<Option<SealedShared<String>>>,
 failure:std::mem::ManuallyDrop<Option<semio_framework_value_native_owned::native_decoding::NativeReceivingFailure>>,
 take_failure:std::mem::ManuallyDrop<Option<semio_framework_value_native_owned::OriginalReceivingPrimary>>,
 retirement:semio_framework_value::retained_clone::RetainedCloneClose,
 flight:sut::retained::Flight,
 ready:bool,
 closing:bool,
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum FieldPreflightPhase{Projection,Result,Failure,Success,Metadata,Refuse,Take,Advance}
impl SameSourceApply{
 fn preflight_phase(&self)->FieldPreflightPhase{
  if self.projection.terminal_is_empty(){FieldPreflightPhase::Projection}
  else if self.take_failure.is_some(){FieldPreflightPhase::Refuse}
  else if self.field.pending_original_result_ready(){FieldPreflightPhase::Result}
  else if self.field.failure_ready(){FieldPreflightPhase::Failure}
  else if self.field.pending_original_success_ready(){FieldPreflightPhase::Success}
  else if self.field.pending_original_metadata_ready(){FieldPreflightPhase::Metadata}
  else if self.failure.is_some()||self.take_failure.is_some(){FieldPreflightPhase::Refuse}
  else if self.field.ready(){FieldPreflightPhase::Take}
  else{FieldPreflightPhase::Advance}
 }
 fn field_quote(&self,diff:RetainedCloneRef<'_,Diff>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
  Ok(match self.preflight_phase(){
   FieldPreflightPhase::Projection=>{let projection=unsafe{semio_framework_value::retained_clone::RetainedNativeFieldProjection::<Diff,String>::new(|diff|&diff.text,0)};(projection.demand(diff,&self.projection)?,projection.work_demand(diff,&self.projection)?)},
   FieldPreflightPhase::Result=>(self.field.pending_original_result_demand()?,self.field.pending_original_result_work_demand()?),
   FieldPreflightPhase::Failure=>self.failure_handback_quote()?,
   FieldPreflightPhase::Success=>(self.field.pending_original_success_demand()?,self.field.pending_original_success_work_demand()?),
   FieldPreflightPhase::Metadata=>(self.field.pending_original_metadata_demand()?,self.field.pending_original_metadata_work_demand()?),
   FieldPreflightPhase::Refuse=>(RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()},1),
   FieldPreflightPhase::Take=>{let mut demand=self.field.take_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(2*size_of::<Option<semio_framework_value_native_owned::OriginalReceivingPrimary>>()+size_of::<bool>()).ok_or_else(||ValueError::invariant("original field-take failure slot extent overflow"))?;let work=self.field.take_work_demand()?.checked_add(1).ok_or_else(||ValueError::invariant("original field-take failure slot Work overflow"))?;(demand,work)},
   FieldPreflightPhase::Advance=>{let text=self.projection.borrow()?;(self.field.demands(text,body,maximum)?,self.field.advance_work_demand(text,body,maximum)?)}
  })
 }
}

fn preadmission_error(failure:semio_framework_value_native_owned::native_decoding::NativeReceivingFailure)->ValueError{
 use semio_framework_value_native_owned::native_decoding::NativeReceivingFailure;
 match failure{NativeReceivingFailure::Primary(mut primary)=>{let error=primary.primary.take().expect("direct pre-admission refusal has its original ValueError");assert_eq!(primary.progress,error.retained_progress());primary.progress=Default::default();assert!(primary.is_empty(),"direct refusal has no residual native owners");error},_=>panic!("a completed native effect must stay in the paid failure slot")}
}

impl SameSourceApply{
 fn control_quote(&self,diff:RetainedCloneRef<'_,Diff>,body:usize,maximum:u64)->Result<Option<(RetirementDemand,u64)>,ValueError>{if self.preflight_phase()!=FieldPreflightPhase::Advance{return Ok(None)}self.field_quote(diff,body,maximum).map(Some)}
 fn advance_field_control(&mut self,diff:RetainedCloneRef<'_,Diff>,body:usize,maximum:u64,native:&mut NativeDecodeControl<'_>)->Result<(),ValueError>{
  let(demand,_)=self.field_quote(diff,body,maximum)?;let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
  match self.field.advance(self.projection.borrow()?,native,body,maximum,grant){semio_framework_value::RetainedWorkPoll::Pending{..}|semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(_),..})=>Ok(()),semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Err(failure),..})=>Err(preadmission_error(failure))}
 }
}

impl SameSourceApply{
 fn result_reply<'r>(&mut self,body:usize,maximum:u64,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:sut::retained::Reply<'r,sut::retained::RetainedDiffPreflightAdvance>,recover:bool)->Result<sut::retained::Done<'r,sut::retained::RetainedDiffPreflightAdvance>,ValueError>{
  let mut work=0u128;let result:Result<RetainedCloneStep,semio_framework_value::RetirementPollExit>=(||{let turn=sut::retained_routed!(self.flight,effect,recover,1,body,maximum,None,work,|r|self.field.take_original_advance_result(effect,r,false),self.field.take_original_advance_result(effect,r,true));Ok(turn?)})();
  Ok(match result{Ok(step)=>reply.complete(Ok(sut::retained::RetainedDiffPreflightAdvance::Progress(step.progress()))),Err(semio_framework_value::RetirementPollExit::Pending(_))=>reply.pending(),Err(semio_framework_value::RetirementPollExit::Failed(error))=>reply.complete(Err(error))})
 }
}

impl SameSourceApply{
 fn acknowledgement_reply<'r>(&mut self,phase:FieldPreflightPhase,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:sut::retained::Reply<'r,sut::retained::RetainedDiffPreflightAdvance>)->Result<sut::retained::Done<'r,sut::retained::RetainedDiffPreflightAdvance>,ValueError>{
  let mut work=0u128;let result=match phase{
   FieldPreflightPhase::Success=>sut::retained::native_child(effect,&mut work,|effect,reply|self.field.acknowledge_original_advance_success(effect,reply))?,
   FieldPreflightPhase::Metadata=>sut::retained::native_child(effect,&mut work,|effect,reply|self.field.clear_original_advance_metadata(effect,reply))?,
   _=>return Err(ValueError::invariant("original field acknowledgement selected the wrong phase")),
  };Ok(reply.complete(result.map(|step|sut::retained::RetainedDiffPreflightAdvance::Progress(step.progress()))))
 }
}

impl SameSourceApply{
 fn take_reply<'r>(&mut self,diff:RetainedCloneRef<'_,Diff>,body:usize,maximum:u64,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:sut::retained::Reply<'r,sut::retained::RetainedDiffPreflightAdvance>)->Result<sut::retained::Done<'r,sut::retained::RetainedDiffPreflightAdvance>,ValueError>{
  let(demand,work)=self.field_quote(diff,body,maximum)?;if !sut::retained_mutation_demand_fits(demand,effect.grant())||effect.remaining_work_units()?<work{return Ok(reply.complete(Ok(sut::retained::RetainedDiffPreflightAdvance::Progress(Default::default()))))}
  if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original field-take handback Work refused").into())))}
  let reserved=2*size_of::<Option<semio_framework_value_native_owned::OriginalReceivingPrimary>>()+size_of::<bool>();let grant=effect.grant();let grant=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes.checked_sub(reserved).ok_or_else(||ValueError::invariant("original field-take prefix"))?,..grant};let remaining=effect.remaining_work_units()?;let mut child=effect.reborrow(grant,remaining)?;
  let turn=match self.field.take(&mut self.staged,&mut child){semio_framework_value::RetainedWorkPoll::Pending{..}=>return Ok(reply.pending()),semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn};
  Ok(match turn.result{Ok(step)=>{let mut p=step.progress();if matches!(step,RetainedCloneStep::Complete(_)){self.ready=true;p.copied_bytes+=size_of::<bool>();reply.complete(Ok(sut::retained::RetainedDiffPreflightAdvance::Ready(p,true)))}else{reply.complete(Ok(sut::retained::RetainedDiffPreflightAdvance::Progress(p)))}},Err(failure)=>{let mut p=failure.retained_progress();p.copied_items=p.copied_items.max(1);p.copied_bytes=p.copied_bytes.checked_add(reserved).ok_or_else(||ValueError::invariant("original field-take failure extent overflow"))?;*self.take_failure=Some(failure);self.ready=true;reply.complete(Ok(sut::retained::RetainedDiffPreflightAdvance::Ready(p,false)))}})
 }
}

fn fresh_apply()->SameSourceApply{SameSourceApply{projection:Default::default(),field:Default::default(),staged:std::mem::ManuallyDrop::new(None),failure:std::mem::ManuallyDrop::new(None),take_failure:std::mem::ManuallyDrop::new(None),retirement:Default::default(),flight:Default::default(),ready:false,closing:false}}

impl SameSourceApply{
 fn failure_reply<'r>(&mut self,diff:RetainedCloneRef<'_,Diff>,body:usize,maximum:u64,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:sut::retained::Reply<'r,sut::retained::RetainedDiffPreflightAdvance>,recover:bool)->Result<sut::retained::Done<'r,sut::retained::RetainedDiffPreflightAdvance>,ValueError>{
  let reserve=2*size_of::<Option<semio_framework_value_native_owned::OriginalReceivingPrimary>>();
  if !recover{let(demand,work)=self.field_quote(diff,body,maximum)?;if !sut::retained_mutation_demand_fits(demand,effect.grant())||effect.remaining_work_units()?<work{return Ok(reply.complete(Ok(sut::retained::RetainedDiffPreflightAdvance::Progress(Default::default()))))}if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original failure handback Work refused").into())))}self.flight.start(effect,2,body,maximum,None)?;}else if self.flight.resume(effect,body,maximum,None)?!=2{return Err(ValueError::invariant("original failure handback route changed"))}
  let grant=effect.grant();let grant=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes.checked_sub(reserve).ok_or_else(||ValueError::invariant("original failure handback prefix"))?,..grant};let remaining=effect.remaining_work_units()?;let mut child=effect.reborrow(grant,remaining)?;let mut result=None;let nested=semio_framework_value_control_contract::OriginalEffectReply::borrow(&mut result)?;if recover{drop(self.field.recover_take_failure_into(&mut self.failure,&mut child,nested)?)}else{drop(self.field.take_failure_into(&mut self.failure,&mut child,nested)?)}
  let Some(result)=self.flight.settle(&mut result)else{return Ok(reply.pending())};
  Ok(match result{Ok(step)=>{if let Some(failure)=self.failure.as_ref(){observe_native_failure(failure)}reply.complete(Ok(sut::retained::RetainedDiffPreflightAdvance::Progress(step.progress())))},Err(failure)=>{let mut p=failure.retained_progress();p.copied_items=p.copied_items.max(1);p.copied_bytes=p.copied_bytes.checked_add(reserve).ok_or_else(||ValueError::invariant("original failure refusal extent overflow"))?;*self.take_failure=Some(failure);reply.complete(Ok(sut::retained::RetainedDiffPreflightAdvance::Progress(p)))}})
 }
}

impl SameSourceApply{
 fn dispatch_preflight_reply<'r>(&mut self,diff:RetainedCloneRef<'_,Diff>,body:usize,maximum:u64,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:sut::retained::Reply<'r,sut::retained::RetainedDiffPreflightAdvance>,recover:bool)->Result<sut::retained::Done<'r,sut::retained::RetainedDiffPreflightAdvance>,ValueError>{
  if recover{return match self.flight.route(){Some(1)=>self.result_reply(body,maximum,effect,reply,true),Some(2)=>self.failure_reply(diff,body,maximum,effect,reply,true),_=>Err(ValueError::invariant("original field preflight recovery has no saved route"))}}
  match self.preflight_phase(){
   FieldPreflightPhase::Projection=>{let projection=unsafe{semio_framework_value::retained_clone::RetainedNativeFieldProjection::<Diff,String>::new(|diff|&diff.text,0)};let mut work=0u128;let result=sut::retained::native_child(effect,&mut work,|effect,reply|projection.admit_into(diff,&mut self.projection,effect,reply))?;Ok(reply.complete(result.map(|step|sut::retained::RetainedDiffPreflightAdvance::Progress(step.progress())).map_err(Into::into)))},
   FieldPreflightPhase::Result=>self.result_reply(body,maximum,effect,reply,false),
   FieldPreflightPhase::Failure=>self.failure_reply(diff,body,maximum,effect,reply,false),
   FieldPreflightPhase::Success|FieldPreflightPhase::Metadata=>self.acknowledgement_reply(self.preflight_phase(),effect,reply),
   FieldPreflightPhase::Take=>self.take_reply(diff,body,maximum,effect,reply),
   FieldPreflightPhase::Refuse=>{let(demand,work)=self.field_quote(diff,body,maximum)?;if !sut::retained_mutation_demand_fits(demand,effect.grant())||effect.remaining_work_units()?<work{return Ok(reply.complete(Ok(sut::retained::RetainedDiffPreflightAdvance::Progress(Default::default()))))}if !effect.performed(1)?{return Ok(reply.complete(Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original refusal Work denied").into())))}self.ready=true;Ok(reply.complete(Ok(sut::retained::RetainedDiffPreflightAdvance::Ready(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()},false))))},
   FieldPreflightPhase::Advance=>Ok(reply.complete(Ok(sut::retained::RetainedDiffPreflightAdvance::Progress(Default::default())))),
  }
 }
}

impl SameSourceApply{
 fn field_close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.field.is_closing(){return self.field.begin_close_demand()}
  if !self.field.terminal_is_empty(){return self.field.close_demands(body)}
  if !self.projection.terminal_is_empty(){return self.projection.close_demand(body)}
  if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<SealedShared<String>>(false,&None,body)}
  if self.take_failure.is_some(){return self.retirement.next_owner_demands::<semio_framework_value_native_owned::OriginalReceivingPrimary>(true,&None,body)}
  if self.failure.is_some(){return self.retirement.next_owner_demands::<semio_framework_value_native_owned::native_decoding::NativeReceivingFailure>(true,&None,body)}
  self.retirement.next_owner_demands::<SealedShared<String>>(self.staged.is_some(),&None,body)
 }
 fn field_close_work(&self,body:usize)->Result<u64,ValueError>{
  if !self.field.is_closing(){return self.field.begin_close_work_demand()}
  if !self.field.terminal_is_empty(){return self.field.close_work_demand(body)}
  if !self.projection.terminal_is_empty(){return self.projection.close_work_demand(body)}
  if !self.retirement.is_empty(){return self.retirement.next_owner_work::<SealedShared<String>>(false,&None,body)}
  if self.take_failure.is_some(){return self.retirement.next_owner_work::<semio_framework_value_native_owned::OriginalReceivingPrimary>(true,&None,body)}
  if self.failure.is_some(){return self.retirement.next_owner_work::<semio_framework_value_native_owned::native_decoding::NativeReceivingFailure>(true,&None,body)}
  self.retirement.next_owner_work::<SealedShared<String>>(self.staged.is_some(),&None,body)
 }
 fn field_terminal_is_empty(&self)->bool{self.closing&&self.field.terminal_is_empty()&&self.projection.terminal_is_empty()&&self.take_failure.is_none()&&self.failure.is_none()&&self.staged.is_none()&&self.retirement.is_empty()&&self.flight.idle()}
}

impl SameSourceApply{
 fn field_close_reply<'r>(&mut self,mut original:Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:sut::retained::Reply<'r>,recover:bool)->Result<sut::retained::Done<'r>,ValueError>{
  use semio_framework_value::RetirementPollExit;
  let base=effect.performed_work();let mut work=0u128;let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   let route=if recover{self.flight.route().ok_or_else(||ValueError::invariant("original close route missing"))?}else{
    if !self.flight.idle(){return Err(ValueError::invariant("original close already pending").into())}
    if self.field_terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()))}
    let demand=self.field_close_demand(body)?;let units=self.field_close_work(body)?;if !sut::retained_mutation_demand_fits(demand,effect.grant())||effect.remaining_work_units()?<units{return Ok(RetainedCloneStep::Progress(Default::default()))}
    if !self.field.is_closing(){let step=sut::retained::native_child(effect,&mut work,|effect,reply|self.field.begin_close_into(effect,reply))??;return Ok(RetainedCloneStep::Progress(step.progress()))}
    if !self.field.terminal_is_empty(){if self.field.requires_original_birth(){return Err(ValueError::invariant("original field Birth must settle before close").into())}if self.field.requires_original_control(){2}else{1}}
    else if !self.projection.terminal_is_empty(){if self.projection.requires_original_birth(){return Err(ValueError::invariant("original projection Birth must settle before close").into())}if self.projection.requires_original_control(){6}else{5}}
    else if !self.retirement.is_empty(){if self.retirement.requires_original_birth(){return Err(ValueError::invariant("original retirement Birth must settle before close").into())}if self.retirement.requires_original_control(){4}else{3}}
    else{
     let turn=if self.take_failure.is_some(){self.retirement.begin_granted(&mut self.take_failure,effect)}else if self.failure.is_some(){self.retirement.begin_granted(&mut self.failure,effect)}else{self.retirement.begin_granted(&mut self.staged,effect)};work+=turn.work;let progress=turn.result?.map(|step|step.progress()).unwrap_or_default();return Ok(if self.field_terminal_is_empty(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
    }
   };
   let loan=if matches!(route,2|4|6){original.as_deref_mut()}else{None};let missing=||ValueError::invariant("original field close controller missing");
   let step=sut::retained_routed!(self.flight,effect,recover,route,body,0,loan,work,|r|match route{
    1=>self.field.close_step(body,effect,r),2=>self.field.close_original_step(original.as_deref_mut().ok_or_else(missing)?,body,effect,r),
    3=>self.retirement.step_into(body,effect,r),4=>self.retirement.step_original_into(original.as_deref_mut().ok_or_else(missing)?,body,effect,r),5=>self.projection.close_into(body,effect,r),6=>self.projection.close_original_into(original.as_deref_mut().ok_or_else(missing)?,body,effect,r),_=>Err(missing())},
    match route{1=>self.field.recover_close_step(body,effect,r),2=>self.field.recover_close_original_step(original.as_deref_mut().ok_or_else(missing)?,body,effect,r),
    3=>self.retirement.recover_step_into(body,effect,r),4=>self.retirement.recover_step_original_into(original.as_deref_mut().ok_or_else(missing)?,body,effect,r),5=>self.projection.recover_close_into(body,effect,r),6=>self.projection.recover_close_original_into(original.as_deref_mut().ok_or_else(missing)?,body,effect,r),_=>Err(missing())})?;
   Ok(RetainedCloneStep::Progress(step.progress()))
  })();
  sut::retained::conclude(effect,base,result,work,|step|step.progress(),reply)
 }
}

impl SameSourceApply{
 fn failure_handback_quote(&self)->Result<(RetirementDemand,u64),ValueError>{let mut demand=self.field.failure_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(2*size_of::<Option<semio_framework_value_native_owned::OriginalReceivingPrimary>>()).ok_or_else(||ValueError::invariant("failure handback refusal slot extent overflow"))?;let work=self.field.failure_work_demand()?.checked_add(1).ok_or_else(||ValueError::invariant("failure handback refusal Work overflow"))?;Ok((demand,work))}

 fn pending_cleanup_demand(&self)->Result<Option<RetirementDemand>,ValueError>{
  if let Some(demand)=self.field.pending_original_advance_demand(){return Ok(Some(demand))}
  if self.field.pending_original_result_ready(){return self.field.pending_original_result_demand().map(Some)}
  if self.field.failure_ready(){return self.failure_handback_quote().map(|(demand,_)|Some(demand))}
  if self.field.pending_original_success_ready(){return self.field.pending_original_success_demand().map(Some)}
  if self.field.pending_original_metadata_ready(){return self.field.pending_original_metadata_demand().map(Some)}
  Ok(None)
 }
}

impl SameSourceApply{
 fn field_commit_demand(&self)->Result<RetirementDemand,ValueError>{if !self.ready||self.staged.is_none()||self.failure.is_some()||self.take_failure.is_some(){return Err(ValueError::invariant("original field commit requires admitted staged value"))}Ok(RetirementDemand{copy_bytes:3*size_of::<Option<SealedShared<String>>>(),depth:1,..Default::default()})}
 fn field_commit(&mut self,post:&mut Projection,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->semio_framework_value::OriginalRetirementOutcome{
  let demand=match self.field_commit_demand(){Ok(demand)=>demand,Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}};
  let remaining=match effect.remaining_work_units(){Ok(work)=>work,Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}};
  if !sut::retained_mutation_demand_fits(demand,effect.grant())||remaining<1{return semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}
  match effect.performed(1){Ok(true)=>{},Ok(false)=>return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original field commit exceeded its Work").into()),work:0},Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}}
  std::mem::swap(&mut*self.staged,&mut post.text);semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1}
 }
}

impl sut::retained::RetainedDiffFragment<Projection> for Diff{type FragmentApply=SameSourceApply;}
impl sut::retained::RetainedDiffApply<Projection,Diff> for SameSourceApply{
 fn new()->Self{fresh_apply()}
 fn preflight_demand(&self,diff:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:RetainedCloneRef<'_,Projection>,body:usize,maximum:u64)->Result<RetirementDemand,ValueError>{if self.preflight_phase()==FieldPreflightPhase::Advance{Ok(Default::default())}else{self.field_quote(diff,body,maximum).map(|quote|quote.0)}}
 fn preflight_work_demand(&self,diff:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:RetainedCloneRef<'_,Projection>,body:usize,maximum:u64)->Result<u64,ValueError>{if self.preflight_phase()==FieldPreflightPhase::Advance{Ok(0)}else{self.field_quote(diff,body,maximum).map(|quote|quote.1)}}
 fn preflight_reply<'r>(&mut self,diff:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:RetainedCloneRef<'_,Projection>,body:usize,maximum:u64,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,_:&mut NativeDecodeControl<'_>,reply:sut::retained::Reply<'r,sut::retained::RetainedDiffPreflightAdvance>,recover:bool)->Result<sut::retained::Done<'r,sut::retained::RetainedDiffPreflightAdvance>,ValueError>{self.dispatch_preflight_reply(diff,body,maximum,effect,reply,recover)}
 fn preflight_control_demand(&self,diff:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,body:usize,maximum:u64)->Result<Option<(RetirementDemand,u64)>,ValueError>{self.control_quote(diff,body,maximum)}
 fn advance_preflight_control(&mut self,diff:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,body:usize,maximum:u64,native:&mut NativeDecodeControl<'_>)->Result<(),ValueError>{self.advance_field_control(diff,body,maximum,native)}
 fn pending_preflight_close_demand(&self)->Option<RetirementDemand>{self.pending_cleanup_demand().expect("original pending field preflight must have a valid quote")}
 fn take_messages(&mut self)->Vec<semio_framework_replication_mutation::MutationMessage>{Vec::new()}
 fn commit_demand(&self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:&Projection,_:usize)->Result<RetirementDemand,ValueError>{self.field_commit_demand()}
 fn commit_work_demand(&self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:&Projection,_:usize)->Result<u64,ValueError>{self.field_commit_demand()?;Ok(1)}
 fn commit(&mut self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,post:&mut Projection,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,_:sut::ApplyCapability)->semio_framework_value::OriginalRetirementOutcome{self.field_commit(post,effect)}
 fn begin_close(&mut self){self.closing=true;}
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.field_close_demand(body)}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.field_close_work(body)}
 fn requires_original_birth(&self)->bool{if !self.flight.idle(){return false}if !self.field.terminal_is_empty(){self.field.requires_original_birth()}else if !self.projection.terminal_is_empty(){self.projection.requires_original_birth()}else{self.retirement.requires_original_birth()}}
 fn requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}if !self.field.terminal_is_empty(){self.field.requires_original_control()}else if !self.projection.terminal_is_empty(){self.projection.requires_original_control()}else{self.retirement.requires_original_control()}}

 fn close_original_birth_step(&mut self,original:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->semio_framework_value::OriginalRetirementPoll{if !self.field.terminal_is_empty(){self.field.close_original_birth_step(original,grant)}else if !self.projection.terminal_is_empty(){self.projection.close_original_birth_step(original,grant)}else{self.retirement.step_original_birth(original,grant)}}
 fn close_reply<'r>(&mut self,original:Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:sut::retained::Reply<'r>,recover:bool)->Result<sut::retained::Done<'r>,ValueError>{self.field_close_reply(original,body,effect,reply,recover)}
 fn terminal_is_empty(&self)->bool{self.field_terminal_is_empty()}
}

impl Drop for SameSourceApply{
 fn drop(&mut self){let empty=self.field_terminal_is_empty();assert!(std::thread::panicking()||empty,"original field Apply retains paid owners");if empty{unsafe{std::mem::ManuallyDrop::drop(&mut self.staged);std::mem::ManuallyDrop::drop(&mut self.failure);std::mem::ManuallyDrop::drop(&mut self.take_failure);}}}
}

fn observed_field_control(bank:&mut source_bank::Bank,native:&mut NativeDecodeControl<'_>,owner:&mut sut::retained::RetainedDiffOwner<Projection,Diff>,diff:RetainedCloneRef<'_,Diff>,original:RetainedCloneRef<'_,Projection>,post:RetainedCloneRef<'_,Projection>,body:usize,maximum:u64,grant:RetainedCloneGrant)->Result<bool,ValueError>{
 let before={let mut wallet=bank.wallet.lock().unwrap();wallet.capture_receipts=true;wallet.spent};let ledger=native.ledger_identity();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||bank.run(native,|native|owner.advance_preflight_control(diff,original,post,body,maximum,grant,native)));let after={let mut wallet=bank.wallet.lock().unwrap();wallet.capture_receipts=false;wallet.spent};assert!(!heap.overflowed);assert_eq!((heap.requested_bytes,heap.released_bytes),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));assert_eq!(native.ledger_identity(),ledger);result
}
fn assert_field_receipts(bank:&source_bank::Bank,fixture:&serde_json::Value){
 let plan:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🔺️diff/🫴️receiving/🧪️tests/🧫️fixtures/field-advance.json")).unwrap();let cursor=size_of::<<String as semio_framework_value::retained_clone::RetainedClone>::Cursor>();let resolve=|value:&serde_json::Value|match value.as_str(){Some("cursor")=>cursor,Some("text")=>fixture["text"].as_str().unwrap().len(),Some("sealed")=>fixture["sealedBytes"].as_u64().unwrap()as usize,None=>value.as_u64().unwrap()as usize,_=>panic!("unknown field receipt extent")};let wallet=bank.wallet.lock().unwrap();let expected=plan["capacities"].as_array().unwrap();let releases=plan["releases"].as_array().unwrap();assert_eq!(wallet.captured_calls,expected.len(),"actual field Post capacities: {:?}; copies: {:?}; releases: {:?}",&wallet.receipt_capacity_bytes[..wallet.captured_calls.min(wallet.receipt_capacity_bytes.len())],&wallet.receipt_copy_bytes[..wallet.captured_calls.min(wallet.receipt_copy_bytes.len())],&wallet.receipt_release_bytes[..wallet.captured_calls.min(wallet.receipt_release_bytes.len())]);assert_eq!(releases.len(),expected.len());assert!(wallet.captured_calls<=wallet.receipt_capacity_bytes.len());for(index,value)in expected.iter().enumerate(){assert_eq!(wallet.receipt_capacity_bytes[index],resolve(value),"field capacity receipt {index}");assert_eq!(wallet.receipt_release_bytes[index],resolve(&releases[index]),"field release receipt {index}");}
}

fn birth_same_source(bank:&mut source_bank::Bank,native:&mut NativeDecodeControl<'_>,frame:&mut semio_framework_value_native_owned::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,output:&mut Option<sut::retained::RetainedDiffOwner<Projection,Diff>>)->Result<semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll<semio_framework_value::OriginalRetirementFailure>,ValueError>{
 let demand=sut::retained::retained_diff_birth_demand::<Projection,Diff>();bank.run(native,|native|native.receive_effect(demand,1,frame,|_,effect|{
  if output.is_some(){return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::invariant("original diff Birth output occupied").into()),work:0}}
  match effect.performed(1){Ok(true)=>{},Ok(false)=>return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original diff Birth Work denied").into()),work:0},Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}}
  let grant=effect.grant();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||sut::retained::begin_retained_diff::<Projection,Diff>(grant,effect.actual()));
  let result=result.map_err(Into::into).map(|born|match born{Some((owner,progress))=>{*output=Some(owner);RetainedCloneStep::Complete(progress)},None=>RetainedCloneStep::Progress(Default::default())});
  if let Ok(step)=&result{assert!(!heap.overflowed);let progress=step.progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));}semio_framework_value::RetainedWorkOutcome{result,work:1}
 }))
}

fn drive_receipt_transfer(frame:&mut SameSourcePreflightFrame,native:&mut NativeDecodeControl<'_>)->Result<semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll<semio_framework_value::OriginalRetirementFailure>,ValueError>{
 let(demand,work)=match frame.handoff_quote{Some(quote)=>quote,None=>{let quote=(frame.receiving.transfer_demand()?,frame.receiving.transfer_work_demand());frame.handoff_quote=Some(quote);quote}};let receiving=&mut frame.receiving;let outcome=&mut frame.outcome;
 native.receive_original_effect(demand,work,&mut frame.handback,frame.handoff_authority.as_mut().expect("original handback authority"),|_,effect,authority,action|{
  let mut call=generalize_same_source(|effect,reply,_recover|receiving.transfer_into(outcome,effect,reply));
  authority.drive(&mut SameSourceFrame{call:&mut call},effect,action)
 })
}



fn fixture_source<T:semio_framework_value::retirement::RetireOwned+Sync+'static>(value:T)->semio_framework_value_clone_source_testing::FixtureSource<T>{semio_framework_value_clone_source_testing::FixtureSource::from_owner(value)}

fn drive_receipt_ack(frame:&mut SameSourcePreflightFrame,native:&mut NativeDecodeControl<'_>)->Result<semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll<semio_framework_value::OriginalRetirementFailure>,ValueError>{
 use semio_framework_value_native_owned::native_decoding::NativeReceivingEffect;
 let demand=NativeReceivingEffect::<semio_framework_value::OriginalRetirementFailure>::acknowledge_success_demand::<semio_framework_value::OriginalRetirementFailure>()?;let outcome=&mut frame.outcome;
 native.receive_original_effect(demand,1,&mut frame.handback,frame.handoff_authority.as_mut().expect("original handback authority"),|_,effect,authority,action|{
  let mut call=generalize_same_source(|effect,reply,_recover|NativeReceivingEffect::<semio_framework_value::OriginalRetirementFailure>::acknowledge_success_into(outcome,effect,reply));
  authority.drive(&mut SameSourceFrame{call:&mut call},effect,action)
 })
}

fn successful_native_turn(poll:semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll<semio_framework_value::OriginalRetirementFailure>)->bool{
 use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll;
 match poll{NativeReceivingEffectPoll::Pending{..}=>false,NativeReceivingEffectPoll::Complete(turn)=>{turn.result.unwrap_or_else(|failure|panic!("original same-Source metadata effect refused: {failure:?}"));true}}
}
fn preflight_same_source_once(bank:&mut source_bank::Bank,native:&mut NativeDecodeControl<'_>,owner:&mut sut::retained::RetainedDiffOwner<Projection,Diff>,frame:&mut SameSourcePreflightFrame,diff:RetainedCloneRef<'_,Diff>,original:RetainedCloneRef<'_,Projection>,post:RetainedCloneRef<'_,Projection>,body:usize,maximum:u64)->Result<(),ValueError>{
 let full=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 for _ in 0..10000{if frame.parent_quote.is_none(){if observed_field_control(bank,native,owner,diff,original,post,body,maximum,full)?{continue}let demand=preflight_relay_demand(owner.preflight_demand(diff,original,post,body,maximum)?)?;let work=preflight_relay_work(owner.preflight_work_demand(diff,original,post,body,maximum)?)?;frame.parent_quote=Some((demand,work));}let(demand,work)=frame.parent_quote.unwrap();let state=bank.run(native,|native|drive_preflight_same_source(frame,owner,diff,original,post,body,maximum,demand,work,native))?;if matches!(state,semio_framework_value_native_owned::native_decoding::NativeReceivingEffectState::Ready{..}){break}}
 if !frame.receiving.transfer_ready(){return Err(ValueError::invariant("original central preflight did not settle"))}
 for _ in 0..10000{let poll=bank.run(native,|native|drive_receipt_transfer(frame,native))?;if successful_native_turn(poll){frame.handoff_quote=None;break}}
 if frame.outcome.is_none(){return Err(ValueError::invariant("original central preflight receipt was not transferred"))}
 for _ in 0..10000{let poll=bank.run(native,|native|drive_receipt_ack(frame,native))?;if successful_native_turn(poll){break}}
 if frame.outcome.is_some(){return Err(ValueError::invariant("original central preflight receipt was not acknowledged"))}
 for _ in 0..10000{let poll=bank.run(native,|native|handback_preflight_result(frame,native))?;if successful_native_turn(poll){break}}
 frame.parent_quote=None;if frame.output.is_none(){return Err(ValueError::invariant("original central preflight result was not handed back"))}Ok(())
}

fn clear_preflight_success(frame:&mut SameSourcePreflightFrame,native:&mut NativeDecodeControl<'_>)->Result<semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll<semio_framework_value::OriginalRetirementFailure>,ValueError>{
 let demand=RetirementDemand{copy_bytes:2*size_of::<Option<SameSourcePreflight>>(),depth:1,..Default::default()};let output=&mut frame.output;
 effect_same_source(native,demand,1,&mut frame.handback,|effect|{
  let eligible=matches!(output.as_ref(),Some(Ok(RetainedDiffPreflightStep::Progress(_))))||matches!(output.as_ref(),Some(Ok(RetainedDiffPreflightStep::Admitted(_,messages))) if messages.is_empty()&&messages.capacity()==0);
  if !eligible{return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::invariant("only empty successful preflight outputs can be cleared here").into()),work:0}}
  let remaining=match effect.remaining_work_units(){Ok(work)=>work,Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}};
  if !sut::retained_mutation_demand_fits(demand,effect.grant())||remaining<1{return semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}
  match effect.performed(1){Ok(true)=>{},Ok(false)=>return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original preflight output clear denied").into()),work:0},Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}}
  drop(output.take());semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1}
 })
}

fn close_same_source_owner(bank: &mut source_bank::Bank, native: &mut NativeDecodeControl<'_>, owner: &mut sut::retained::RetainedDiffOwner<Projection, Diff>, body: usize) -> Result<(), ValueError> {
    let full = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut frame = semio_framework_value_native_owned::native_decoding::NativeReceivingEffect::<semio_framework_value::OriginalRetirementFailure>::default();
    let mut authority = Some(semio_framework_value_control_contract::OriginalEffectAuthority::new(SameSourceTurn::<RetainedCloneStep, semio_framework_value::OriginalRetirementFailure>(bank.turn.identity(), std::marker::PhantomData)));
    owner.begin_close();
    let result = (|| {
        let mut selected = None;
        for _ in 0..10000 {
            if selected.is_none() && owner.terminal_is_empty() { return Ok(()); }
            let (demand, work, original) = match selected {
                Some(quote) => quote,
                None => {
                    if owner.requires_original_birth() {
                        return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "original close selected a Birth without a bounded quote"));
                    }
                    let quote = (owner.close_demand(body)?, owner.close_work_demand(body)?, owner.requires_original_control());
                    selected = Some(quote);
                    quote
                }
            };
            let poll = bank.run(native, |native| native.with_retirement(full, |retirement| {
                retirement.receive_original_effect(demand, work, &mut frame, authority.as_mut().expect("original close authority"), |retirement, effect, authority, action| {
                    let mut call = generalize_same_source(|effect, reply, recover| {
                        if original {
                            retirement.with_original_close(|loan| if recover { owner.recover_close_original_into(loan, body, effect, reply) } else { owner.close_original_into(loan, body, effect, reply) })
                        } else if recover {
                            owner.recover_close_into(body, effect, reply)
                        } else {
                            owner.close_into(body, effect, reply)
                        }
                    });
                    authority.drive(&mut SameSourceFrame { call: &mut call }, effect, action)
                })
            }))?;
            same_source_cases::observe_close(&poll,demand,work,native);
            if successful_native_turn(poll) { selected = None; }
        }
        Err(ValueError::invariant("original same-Source close exceeded its bound"))
    })();
    if let Err(failure) = &result { eprintln!("same-source close failed before authority retirement: {failure:?}"); }
    retire_same_source_authority(bank, native, &mut authority)?;
    result
}

fn commit_same_source(bank:&mut source_bank::Bank,native:&mut NativeDecodeControl<'_>,owner:&mut sut::retained::RetainedDiffOwner<Projection,Diff>,diff:RetainedCloneRef<'_,Diff>,original:RetainedCloneRef<'_,Projection>,post:&mut PostFixture<Projection>,body:usize)->Result<(),ValueError>{
 let mut frame=semio_framework_value_native_owned::native_decoding::NativeReceivingEffect::<semio_framework_value::OriginalRetirementFailure>::default();let mut selected=None;
 for _ in 0..10000{let(demand,work)=match selected{Some(quote)=>quote,None=>{let quote=(owner.commit_demand(diff,original,post.mutable_read(),body)?,owner.commit_work_demand(diff,original,post.mutable_read(),body)?);selected=Some(quote);quote}};let poll=bank.run(native,|native|native.receive_effect(demand,work,&mut frame,|_,effect|sut::retained::commit_retained_diff(owner,diff,original,&mut *post,effect)))?;match poll{semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll::Pending{..}=>{},semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll::Complete(turn)=>{selected=None;let step=turn.result.unwrap_or_else(|_|panic!("original same-Source commit refused"));if matches!(step,RetainedCloneStep::Complete(_)){return Ok(())}}}}
 Err(ValueError::invariant("original same-Source commit exceeded its bound"))
}

#[test]
fn same_source_central_success_preserves_receipts_ledger_and_live_source(){
 let fixture:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🔺️diff/🫴️receiving/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let mut bank=source_bank::Bank::from_stock(&fixture["stock"],false);let mut callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;let mut native=NativeDecodeControl::new(fixture["maximumOwned"].as_u64().unwrap()as usize,&mut callback);let initial=fixture["initialOwned"].as_u64().unwrap()as usize;native.charge(initial).unwrap();let ledger=native.ledger_identity();
 let mut diff=fixture_source(Diff{text:fixture["text"].as_str().unwrap().to_owned()});let mut original=fixture_source(Projection{text:None});let mut post=PostFixture::new(Projection{text:None});let mut birth=semio_framework_value_native_owned::native_decoding::NativeReceivingEffect::<semio_framework_value::OriginalRetirementFailure>::default();let mut owner=None;
 for _ in 0..10000{let poll=birth_same_source(&mut bank,&mut native,&mut birth,&mut owner).unwrap();if successful_native_turn(poll){break}}let mut owner=owner.expect("original central diff Birth was admitted");let mut parent=SameSourcePreflightFrame::new(bank.turn.identity());let mut admitted=false;let mut checked_foreign=false;
 for _ in 0..10000{preflight_same_source_once(&mut bank,&mut native,&mut owner,&mut parent,diff.borrow(),original.borrow(),post.borrow(),4096,1<<20).unwrap();let result=parent.output.as_ref().expect("funded central preflight reply").as_ref().unwrap_or_else(|_|panic!("original central preflight refused"));let ready=match result{RetainedDiffPreflightStep::Progress(_)=>false,RetainedDiffPreflightStep::Admitted(_,messages)=>{assert!(messages.is_empty());true},RetainedDiffPreflightStep::Refused(..)=>panic!("original central preflight rejected the valid edit")};if !checked_foreign{let mut foreign=fixture_source(Diff{text:fixture["text"].as_str().unwrap().to_owned()});assert_eq!(foreign.borrow().get().text,diff.borrow().get().text);let error=owner.preflight_work_demand(foreign.borrow(),original.borrow(),post.borrow(),4096,1<<20).unwrap_err();assert_eq!(error.kind,semio_framework_value::ValueRefusalKind::InvariantViolated);assert_eq!(native.ledger_identity(),ledger);for _ in 0..10000{if foreign.terminal_is_empty(){break}foreign.close_once().unwrap();}assert!(foreign.terminal_is_empty());checked_foreign=true;}for _ in 0..10000{let poll=bank.run(&mut native,|native|clear_preflight_success(&mut parent,native)).unwrap();if successful_native_turn(poll){break}}assert!(parent.output.is_none());if ready{admitted=true;break}}assert!(admitted&&checked_foreign);assert_eq!(native.ledger_identity(),ledger);assert_eq!(diff.borrow().get().text,fixture["text"].as_str().unwrap());assert!(original.borrow().get().text.is_none());assert!(post.text.is_none());assert_field_receipts(&bank,&fixture);retire_same_source_authority(&mut bank,&mut native,&mut parent.authority).unwrap();retire_same_source_authority(&mut bank,&mut native,&mut parent.handoff_authority).unwrap();
 {let wallet=bank.wallet.lock().unwrap();let expected=initial+wallet.spent.retained_capacity_bytes;assert_eq!(native.owned_bytes(),expected);assert!(wallet.spent.released_bytes>=size_of::<<String as semio_framework_value::retained_clone::RetainedClone>::Cursor>());assert_eq!(wallet.receipt_capacity_bytes[..wallet.captured_calls].iter().sum::<usize>(),size_of::<<String as semio_framework_value::retained_clone::RetainedClone>::Cursor>()+fixture["text"].as_str().unwrap().len()+fixture["sealedBytes"].as_u64().unwrap()as usize);}
    commit_same_source(&mut bank, &mut native, &mut owner, diff.borrow(), original.borrow(), &mut post, 4096).unwrap();
    assert_eq!(post.text.as_ref().unwrap().as_str(), fixture["text"].as_str().unwrap());
    let receipt = native.pause().unwrap_or_else(|(failure, _)| panic!("original decoder could not pass to retirement: {failure:?}"));
    let mut recipient = semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient::new();
    let mut close = receipt.with_retirement_recipient(&mut recipient).unwrap_or_else(|(failure, _)| panic!("initial original retirement recipient was refused: {failure:?}"));
    close.decode(&mut callback, None, |native| {
        assert_eq!(native.ledger_identity(), ledger);
        close_same_source_owner(&mut bank, native, &mut owner, 4096)
    }).unwrap();
    assert!(!close.has_pending_work());
    drop(close);
    assert!(recipient.terminal_is_empty());
    assert!(owner.terminal_is_empty());
    assert_eq!(diff.borrow().get().text, fixture["text"].as_str().unwrap());
    assert!(original.borrow().get().text.is_none());
    drop(owner);
 let mut published=fixture_source(post.into_inner());for _ in 0..10000{if diff.terminal_is_empty(){break}diff.close_once().unwrap();}assert!(diff.terminal_is_empty());for _ in 0..10000{if original.terminal_is_empty(){break}original.close_once().unwrap();}assert!(original.terminal_is_empty());for _ in 0..10000{if published.terminal_is_empty(){break}published.close_once().unwrap();}assert!(published.terminal_is_empty());
}

type SameSourceAuthority=semio_framework_value_control_contract::OriginalEffectAuthority<SameSourceTurn<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>>;
fn unused_same_source_call<'r>(_:&mut semio_framework_value::RetainedAllocationEffect<'_>,_:semio_framework_value_control_contract::OriginalEffectReply<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,_:bool)->Result<semio_framework_value_control_contract::OriginalEffectReplyComplete<'r,RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>,ValueError>{Err(ValueError::invariant("terminal producer transfer cannot invoke its callback"))}
fn retire_same_source_authority(bank:&mut source_bank::Bank,native:&mut NativeDecodeControl<'_>,authority:&mut Option<SameSourceAuthority>)->Result<(),ValueError>{
 let mut producer=None;let mut frame=semio_framework_value_native_owned::native_decoding::NativeReceivingEffect::<semio_framework_value::OriginalRetirementFailure>::default();let demand=SameSourceAuthority::producer_transfer_demand()?;
 for _ in 0..10000{let poll=bank.run(native,|native|native.receive_effect(demand,1,&mut frame,|_,effect|{let mut call=unused_same_source_call;let context=SameSourceFrame{call:&mut call};let turn=SameSourceAuthority::transfer_producer(authority,&context,&mut producer,effect);semio_framework_value::RetainedWorkOutcome{result:turn.result.map(|progress|progress.map_or(RetainedCloneStep::Progress(Default::default()),RetainedCloneStep::Complete)).map_err(Into::into),work:turn.work}}))?;if successful_native_turn(poll){break}}
 if authority.is_some()||producer.is_none(){return Err(ValueError::invariant("original producer authority did not transfer"))}
 let demand=RetirementDemand{copy_bytes:size_of::<Option<SameSourceTurn<RetainedCloneStep,semio_framework_value::OriginalRetirementFailure>>>(),depth:1,..Default::default()};
 for _ in 0..10000{let poll=bank.run(native,|native|native.receive_effect(demand,1,&mut frame,|_,effect|{if !sut::retained_mutation_demand_fits(demand,effect.grant()){return semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}match effect.performed(1){Ok(true)=>{},Ok(false)=>return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original producer clear Work denied").into()),work:0},Err(error)=>return semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}}drop(producer.take());semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:1}}))?;if successful_native_turn(poll){break}}
 if producer.is_some(){return Err(ValueError::invariant("original producer was not cleared"))}Ok(())
}

#[path="same-source-cases.rs"]
mod same_source_cases;
