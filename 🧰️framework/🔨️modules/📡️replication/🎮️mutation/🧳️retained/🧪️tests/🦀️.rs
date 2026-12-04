#[path="../../../../🌱️value/📽️projection/👁️post/🧪️testing/🦀️.rs"]
mod post_fixture;
use post_fixture::PostFixture;
use semio_framework_test_fixtures::fixture_text;
use super::*;
use super::diff_tests::{Projection,Diff};
use crate::{MutationOutcome,MutationLeafDescriptor};
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value_clone_source_testing::{FixtureSource,drive::{drive,drive_reply}};
use std::sync::Arc;
use semio_framework_value_factory::vector::FactoryVectorRetirement;
use std::sync::atomic::{AtomicUsize,AtomicBool,Ordering};
struct EmptyPatchFixture{first:Option<u8>,second:Option<String>,third:Option<bool>}
crate::retained_empty_option_patch!(EmptyPatchFixture{first,second,third});
#[test]
fn original_empty_patch_accounts_all_declared_fields(){use crate::retained::patch::RetainedPatchEmpty;let(owned,work)=EmptyPatchFixture::empty_patch();assert_eq!(work,EmptyPatchFixture::empty_patch_work_demand());assert_eq!(work,3);assert!(owned.first.is_none()&&owned.second.is_none()&&owned.third.is_none());}
#[derive(Clone,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_value::RetireOwned)]
struct Operation{set:i64,refused:bool}
impl Mutation<Projection> for Operation{
 type Diff=Diff;const DESCRIPTORS:&'static[MutationLeafDescriptor]=&[];
 fn descriptor(&self)->&'static MutationLeafDescriptor{panic!("retained fixture has no cold descriptor")}
}
struct Preparation{decision:ManuallyDrop<Option<Diff>>,inverse:ManuallyDrop<Option<Vec<Operation>>>,retirement:RetainedCloneClose,flight:Flight,inverse_close:Option<FactoryVectorRetirement<Operation>>,refused:bool,phase:u8,closing:bool}
impl RetainedMutation<Projection> for Operation{type Preparation=Preparation;}
impl RetainedMutationPreparation<Projection,Operation> for Preparation{
 fn new()->Self{Self{decision:ManuallyDrop::new(None),inverse:ManuallyDrop::new(None),retirement:Default::default(),flight:Default::default(),inverse_close:None,refused:false,phase:0,closing:false}}
 fn birth_work()->Result<u64,ValueError>{Ok(size_of::<Self>() as u64+1)}
 fn decision_demand(&self,_:RetainedCloneRef<'_,Operation>,_:RetainedCloneRef<'_,Projection>,_:usize,_:u64)->Result<RetirementDemand,ValueError>{assert_eq!(self.phase,0);Ok(scalar(size_of::<Diff>()+size_of::<u8>()+size_of::<bool>()))}
 fn decision_work_demand(&self,m:RetainedCloneRef<'_,Operation>,p:RetainedCloneRef<'_,Projection>,body:usize,maximum_work_units:u64)->Result<u64,ValueError>{self.decision_demand(m,p,body,maximum_work_units)?;Ok(u64::from(maximum_work_units>0))}
 fn decide_reply<'r>(&mut self,m:RetainedCloneRef<'_,Operation>,p:RetainedCloneRef<'_,Projection>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  if recover{return Err(ValueError::invariant("fixture decision cannot pend"));}let d=self.decision_demand(m,p,body,max)?;if max==0||!retained_mutation_demand_fits(d,effect.grant()){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"fixture decision work"));}self.refused=m.get().refused;if !self.refused{*self.decision=Some(Diff{set:m.get().set,refused:false});}self.phase=1;Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))))
 }
 fn take_decision(&mut self)->RetainedMutationDecision<Diff>{assert_eq!(self.phase,1);self.phase=2;if self.refused{RetainedMutationDecision::Refused(Vec::new())}else{RetainedMutationDecision::Admitted(self.decision.take().unwrap(),Vec::new())}}
 fn inverse_demand(&self,_:RetainedCloneRef<'_,Operation>,_:RetainedCloneRef<'_,Projection>,_:RetainedCloneRef<'_,Diff>,_:usize,_:u64)->Result<RetirementDemand,ValueError>{assert_eq!(self.phase,2);Ok(RetirementDemand{copy_bytes:size_of::<Operation>()+size_of::<Vec<Operation>>()+size_of::<u8>(),capacity_bytes:size_of::<Operation>(),depth:1,..Default::default()})}
 fn inverse_work_demand(&self,m:RetainedCloneRef<'_,Operation>,p:RetainedCloneRef<'_,Projection>,d:RetainedCloneRef<'_,Diff>,body:usize,maximum_work_units:u64)->Result<u64,ValueError>{self.inverse_demand(m,p,d,body,maximum_work_units)?;Ok(u64::from(maximum_work_units>0))}
 fn inverse_reply<'r>(&mut self,m:RetainedCloneRef<'_,Operation>,p:RetainedCloneRef<'_,Projection>,diff:RetainedCloneRef<'_,Diff>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  if recover{return Err(ValueError::invariant("fixture inverse cannot pend"));}let d=self.inverse_demand(m,p,diff,body,max)?;if max==0||!retained_mutation_demand_fits(d,effect.grant()){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"fixture inverse work"));}assert_eq!(diff.get().set,m.get().set);*effect.actual()=Some(0);*self.inverse=Some(Vec::with_capacity(1));self.inverse.as_mut().unwrap().push(Operation{set:p.get().value,refused:false});let capacity=self.inverse.as_ref().unwrap().capacity()*size_of::<Operation>();*effect.actual()=Some(capacity);self.phase=3;Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:capacity,..Default::default()}))))
 }
 fn take_inverse(&mut self)->Vec<Operation>{assert_eq!(self.phase,3);self.phase=4;self.inverse.take().unwrap()}
 fn begin_close(&mut self){self.closing=true;}
 fn close_started(&self)->bool{self.closing}
 fn begin_close_demand(&self)->RetirementDemand{if self.closing{Default::default()}else{RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()}}}
 fn begin_close_work_demand(&self)->u64{u64::from(!self.closing)}
 fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let d=self.begin_close_demand();if self.closing||effect.maximum_work_units()==0||!retained_mutation_demand_fits(d,effect.grant()){return RetainedWorkOutcome{result:Ok(Default::default()),work:0}}match effect.performed(1){Ok(true)=>{self.closing=true;RetainedWorkOutcome{result:Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}),work:1}},Ok(false)=>RetainedWorkOutcome{result:Err(ValueError::invariant("fixture close work")),work:1},Err(error)=>RetainedWorkOutcome{result:Err(error),work:1}}}
 fn close_demand(&self,c:RetainedMutationCloseContext<'_,Operation>,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.retirement.is_empty(){return Ok(RetirementDemand{copy_bytes:self.retirement.next_copy_byte_demand()?,capacity_bytes:self.retirement.next_capacity_byte_demand(body)?,release_bytes:self.retirement.next_release_byte_demand()?,depth:self.retirement.next_depth_demand()?});}
  if self.decision.is_some(){return Ok(self.retirement.next_owner_demands::<Diff>(true,&None,body)?);}
  if let Some(i)=self.inverse_close.as_ref(){return i.demands(c.mutations,body);}
  Ok(if self.inverse.is_some(){FactoryVectorRetirement::<Operation>::constructor_demand()}else{Default::default()})
 }
 fn close_work_demand(&self,c:RetainedMutationCloseContext<'_,Operation>,body:usize)->Result<u64,ValueError>{self.close_demand(c,body)?;if !self.retirement.is_empty(){return self.retirement.next_owner_work::<Diff>(false,&None,body)}if self.decision.is_some(){return self.retirement.next_owner_work::<Diff>(true,&None,body)}if let Some(i)=self.inverse_close.as_ref(){return i.close_work_demand(c.mutations,body)}Ok(u64::from(self.inverse.is_some()))}
 fn requires_original_birth(&self)->bool{if !self.flight.idle(){return false}if let Some(v)=self.inverse_close.as_ref(){return v.requires_original_birth()}!self.retirement.is_empty()&&self.retirement.requires_original_birth()}
 fn requires_original_control(&self)->bool{if let Some(v)=self.flight.loaned(){return v}if let Some(v)=self.inverse_close.as_ref(){return v.requires_original_control()}!self.retirement.is_empty()&&self.retirement.requires_original_control()}
 fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,g:RetainedCloneGrant)->OriginalRetirementPoll{if let Some(v)=self.inverse_close.as_mut(){return v.close_original_birth_step(original,g)}self.retirement.step_original_birth(original,g)}
 fn close_reply<'r>(&mut self,c:RetainedMutationCloseContext<'_,Operation>,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{let g=effect.grant();let base=effect.performed_work();let mut work=0u128;let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
  assert!(self.closing);let route=if recover{self.flight.route().ok_or_else(||ValueError::invariant("fixture close recovery"))?}else{if !self.flight.idle(){return Err(ValueError::invariant("fixture close pending").into())}if !retained_mutation_demand_fits(self.close_demand(c,body)?,g){return Ok(RetainedCloneStep::Progress(Default::default()))}if !self.retirement.is_empty(){if self.retirement.requires_original_control(){2}else{1}}else if self.decision.is_some(){let turn=self.retirement.begin_granted(&mut self.decision,effect);work+=turn.work;if let Some(s)=turn.result?{return Ok(RetainedCloneStep::Progress(s.progress()))}return Ok(RetainedCloneStep::Progress(Default::default()));}else if self.inverse_close.is_some(){3}else if self.inverse.is_some(){4}else{return Ok(RetainedCloneStep::Complete(Default::default()))}};
  let step=match route{
   3=>{let v=self.inverse_close.as_mut().ok_or_else(||ValueError::invariant("fixture inverse close"))?;let step=polled(&mut self.flight,effect,recover,3,body,&mut work,|e|v.close_step(c.mutations,body,e))?.map_err(RetirementPollExit::from)?;if v.terminal_is_empty(){self.inverse_close=None;}step},
   4=>polled(&mut self.flight,effect,recover,4,body,&mut work,|e|FactoryVectorRetirement::admit(&mut *self.inverse,&mut self.inverse_close,e))?.map_err(RetirementPollExit::from)?,
   _=>{let loan=if route==2{original.as_deref_mut()}else{None};let missing=||ValueError::invariant("fixture original close controller");retained_routed!(self.flight,effect,recover,route,body,0,loan,work,|r|match route{1=>self.retirement.step_into(body,effect,r),2=>self.retirement.step_original_into(original.as_deref_mut().ok_or_else(missing)?,body,effect,r),_=>Err(missing())},match route{1=>self.retirement.recover_step_into(body,effect,r),2=>self.retirement.recover_step_original_into(original.as_deref_mut().ok_or_else(missing)?,body,effect,r),_=>Err(missing())})?}
  };Ok(RetainedCloneStep::Progress(step.progress()))
 })();conclude(effect,base,result,work,|step|step.progress(),reply)}
 fn terminal_is_empty(&self)->bool{self.decision.is_none()&&self.inverse.is_none()&&self.inverse_close.is_none()&&self.retirement.is_empty()&&self.flight.idle()}
}
impl Drop for Preparation{fn drop(&mut self){let empty=self.terminal_is_empty();assert!(empty||std::thread::panicking());if empty{unsafe{ManuallyDrop::drop(&mut self.decision);ManuallyDrop::drop(&mut self.inverse);}}}}
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn observe<T>(f:impl FnOnce()->T)->(T,(usize,usize)){let(v,h)=semio_framework_trace::observe_heap_allocations_on_this_thread(f);(v,(h.requested_bytes,h.released_bytes))}
const UNITS:u64=1<<20;
fn source<T:RetireOwned+Sync+'static>(v:T)->FixtureSource<T>{FixtureSource::from_owner(v)}
fn close_source<T:RetireOwned+Sync+'static>(s:&mut FixtureSource<T>){let mut turns=0;while !s.terminal_is_empty(){s.close_once().unwrap();turns+=1;assert!(turns<10000);}}
fn owner_close_turn(o:&mut RetainedMutationOwner<Projection,Operation>,c:RetainedMutationCloseContext<'_,Operation>,g:RetainedCloneGrant)->RetainedWorkOutcome<RetainedCloneStep,OriginalRetirementFailure>{drive_reply(g,UNITS,|v|match v{Ok(s)=>s.progress(),Err(e)=>e.retained_progress()},|effect,reply:Reply<'_>,recover|if recover{o.recover_close_into(c,4096,effect,reply)}else{o.close_into(c,4096,effect,reply)})}
fn close_owner(o:&mut RetainedMutationOwner<Projection,Operation>,c:RetainedMutationCloseContext<'_,Operation>){o.begin_close();let mut turns=0;while !o.terminal_is_empty(){let g=grant(o.close_demand(c,4096).unwrap());let q=o.close_work_demand(c,4096).unwrap();let denied=owner_close_turn(o,c,Default::default());assert_eq!(denied.work,0);denied.result.unwrap();let turn=owner_close_turn(o,c,g);assert!(turn.work<=u128::from(q));turn.result.unwrap();turns+=1;assert!(turns<10000);}}
fn close_diff(o:&mut RetainedDiffOwner<Projection,Diff>){o.begin_close();for turn in 0..1000{if o.terminal_is_empty(){return;}let g=grant(o.close_demand(4096).unwrap());let step=drive_reply(g,UNITS,|v:&Result<RetainedCloneStep,OriginalRetirementFailure>|match v{Ok(s)=>s.progress(),Err(e)=>e.retained_progress()},|e,r,recover|if recover{o.recover_close_into(4096,e,r)}else{o.close_into(4096,e,r)}).result.unwrap();assert!(turn<999,"diff closure stalled: demand={g:?}, receipt={:?}",step.progress());}}
fn decision(o:&mut RetainedMutationOwner<Projection,Operation>,m:&FixtureSource<Operation>,p:&FixtureSource<Projection>)->Option<Diff>{let mut turns=0;loop{let g=grant(o.decision_demand(m.borrow(),p.borrow(),4096,UNITS).unwrap());let call=|o:&mut RetainedMutationOwner<Projection,Operation>,g|drive_reply(g,UNITS,|v:&Result<RetainedMutationDecisionStep<Diff>,OriginalRetirementFailure>|match v{Ok(s)=>s.progress(),Err(e)=>e.retained_progress()},|e,r,recover|if recover{recover_decide_retained_mutation_into(o,m.borrow(),p.borrow(),4096,UNITS,e,r)}else{decide_retained_mutation_into(o,m.borrow(),p.borrow(),4096,UNITS,e,r)}).result.unwrap();let denied=call(o,Default::default());assert_eq!(denied.progress(),Default::default());match call(o,g){RetainedMutationDecisionStep::Progress(_)=>{},RetainedMutationDecisionStep::Admitted(_,d,msg)=>{assert!(msg.is_empty());return Some(d)},RetainedMutationDecisionStep::Refused(_,msg)=>{assert!(msg.is_empty());return None}}turns+=1;assert!(turns<1000);}}
fn preflight(o:&mut RetainedDiffOwner<Projection,Diff>,d:&FixtureSource<Diff>,p:&FixtureSource<Projection>,post:&PostFixture<Projection>){let mut callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;let mut receiving=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(1<<24,&mut callback);assert!(o.inverse_admission(d.borrow(),p.borrow()).is_err());for turn in 0..1000{let g=grant(o.preflight_demand(d.borrow(),p.borrow(),post.borrow(),4096,UNITS).unwrap());let step=drive_reply(g,UNITS,|v:&Result<RetainedDiffPreflightStep,OriginalRetirementFailure>|match v{Ok(s)=>s.progress(),Err(e)=>e.retained_progress()},|effect,reply,recover|if recover{recover_preflight_retained_diff_into(o,d.borrow(),p.borrow(),post.borrow(),4096,UNITS,effect,&mut receiving,reply)}else{preflight_retained_diff_into(o,d.borrow(),p.borrow(),post.borrow(),4096,UNITS,effect,&mut receiving,reply)}).result.unwrap();match step{RetainedDiffPreflightStep::Progress(_)=>{},RetainedDiffPreflightStep::Admitted(_,rows)=>{assert!(rows.is_empty());return},RetainedDiffPreflightStep::Refused(..)=>panic!("forward fixture unexpectedly refused")}assert!(turn<999);}}
fn inverse(o:&mut RetainedMutationOwner<Projection,Operation>,m:&FixtureSource<Operation>,a:&RetainedDiffAdmission<'_,Projection,Diff>,g:RetainedCloneGrant)->RetainedMutationInverseStep<Operation>{drive_reply(g,UNITS,|v:&Result<RetainedMutationInverseStep<Operation>,OriginalRetirementFailure>|match v{Ok(s)=>s.progress(),Err(e)=>e.retained_progress()},|e,r,recover|if recover{recover_inverse_retained_mutation_into(o,m.borrow(),a,4096,UNITS,e,r)}else{inverse_retained_mutation_into(o,m.borrow(),a,4096,UNITS,e,r)}).result.unwrap()}
fn birth()->RetainedMutationOwner<Projection,Operation>{let g=grant(retained_mutation_birth_demand::<Projection,Operation>());let mut output=None;drive(g,UNITS,|e|{let turn=begin_retained_mutation::<Projection,Operation>(UNITS,e);semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map(|value|match value{Some((owner,p))=>{output=Some(owner);RetainedCloneStep::Complete(p)},None=>RetainedCloneStep::Progress(Default::default())}).map_err(Into::into),work:turn.work})}).result.unwrap();output.unwrap()}

/// 🧫️ Portable decision → original typed D → preflight → inverse → central commit agrees with the SQLite oracle.
#[test]
fn retained_mutation_yields_typed_diff_before_preflight_inverse_and_commit(){
 let corpus:serde_json::Value=serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 for case in corpus["cases"].as_array().unwrap(){
  let base=case["base"].as_i64().unwrap();let mut m=source(Operation{set:case["set"].as_i64().unwrap(),refused:case["refused"].as_bool().unwrap()});let mut p=source(Projection{value:base,untouched:vec![1;256]});let mut post=PostFixture::new(Projection{value:base,untouched:vec![2;256]});let pointer=post.untouched.as_ptr();
  let mut o=birth();let factory:Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<Operation>>=Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<Operation>::default());let c=RetainedMutationCloseContext{mutations:&factory};
  if let Some(diff)=decision(&mut o,&m,&p){
   assert_eq!(post.value,base);let mut d=source(diff);let(mut apply,_)=begin_retained_diff::<Projection,Diff>(grant(retained_diff_birth_demand::<Projection,Diff>()),&mut None).unwrap().unwrap();preflight(&mut apply,&d,&p,&post);assert_eq!(post.value,base);
   let a=apply.inverse_admission(d.borrow(),p.borrow()).unwrap();let rows=loop{let g=grant(o.inverse_demand(m.borrow(),&a,4096,UNITS).unwrap());let s=inverse(&mut o,&m,&a,g);assert_eq!(post.value,base);match s{RetainedMutationInverseStep::Progress(_)=>{},RetainedMutationInverseStep::Ready(_,rows)=>break rows}};
   assert_eq!(rows,vec![Operation{set:base,refused:false}]);let mut rows=source(rows);close_source(&mut rows);
   loop{let g=grant(apply.commit_demand(d.borrow(),p.borrow(),post.mutable_read(),4096).unwrap());if matches!(drive(g,UNITS,|e|semio_framework_value::RetainedWorkPoll::Complete(commit_retained_diff(&mut apply,d.borrow(),p.borrow(),&mut *post,e))).result.unwrap(),RetainedCloneStep::Complete(_)){break;}}
   assert_eq!(post.value,case["expected"].as_i64().unwrap());assert_eq!(post.untouched.as_ptr(),pointer);close_owner(&mut o,c);close_diff(&mut apply);close_source(&mut d);
  }else{assert!(case["refused"].as_bool().unwrap());assert_eq!(post.value,base);close_owner(&mut o,c);}
  close_source(&mut p);close_source(&mut m);
 }
}
#[derive(Default,semio_framework_value::FactoryPayloadRetirement)]
struct InverseIssuer{
 #[factory_owned] attempts:AtomicUsize,
 #[factory_owned] issued:AtomicUsize,
 #[factory_owned] last_set:AtomicUsize,
 #[factory_owned] refuse:AtomicBool,
}
impl semio_framework_value::ArtifactOwnedValueRetirementFactory<Operation> for InverseIssuer{
 fn retire_owned_work_demand(&self,row:&Operation)->Result<u64,ValueError>{Ok(1+semio_framework_value::OwnedValueRetirementFactory::<Operation>::default().retire_owned_work_demand(row)?)}
 fn retirement_birth_bytes(&self,_:&Operation)->usize{semio_framework_value::owned_retirement_birth_bytes::<Operation>()}
 fn retire_owned_demands(&self,row:&Operation)->Result<RetirementDemand,ValueError>{semio_framework_value::OwnedValueRetirementFactory::<Operation>::default().retire_owned_demands(row)}
 fn retire_owned<'r>(&self,row:&mut Option<Operation>,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::FactoryProducerReply<'r,dyn semio_framework_value::ErasedSnapshotRetirement,OriginalRetirementFailure>)->semio_framework_value::FactoryProducerReplyComplete<'r,OriginalRetirementFailure>{let boundary=effect.performed_boundary();self.attempts.fetch_add(1,Ordering::SeqCst);self.last_set.store(usize::try_from(row.as_ref().unwrap().set).unwrap(),Ordering::SeqCst);assert!(effect.performed(1).unwrap());if self.refuse.swap(false,Ordering::SeqCst){return reply.complete_observed(effect,boundary,Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"exact original issuer refuses once").into()));}self.issued.fetch_add(1,Ordering::SeqCst);semio_framework_value::OwnedValueRetirementFactory::<Operation>::default().retire_owned(row,effect,reply)}
 fn recover_retire_owned<'r>(&self,_:&mut Option<Operation>,_:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::FactoryProducerReply<'r,dyn semio_framework_value::ErasedSnapshotRetirement,OriginalRetirementFailure>)->semio_framework_value::FactoryProducerReplyComplete<'r,OriginalRetirementFailure>{reply.pending()}
}
/// 🏭️ Cancellation after prepared inverse restores its exact row and allocation on original-provider refusal.
#[test]
fn retained_mutation_inverse_cancellation_preserves_exact_issuer_and_restores_refused_row(){
 let corpus:serde_json::Value=serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let law=&corpus["issuer"];let mut m=source(Operation{set:7,refused:false});let mut p=source(Projection{value:law["inverseSet"].as_i64().unwrap(),untouched:vec![]});let post=PostFixture::new(Projection{value:law["inverseSet"].as_i64().unwrap(),untouched:vec![]});let mut o=birth();let mut d=source(decision(&mut o,&m,&p).unwrap());let(mut apply,_)=begin_retained_diff::<Projection,Diff>(grant(retained_diff_birth_demand::<Projection,Diff>()),&mut None).unwrap().unwrap();preflight(&mut apply,&d,&p,&post);let a=apply.inverse_admission(d.borrow(),p.borrow()).unwrap();
 let mut inverse_turns=0;while o.phase!=4{inverse_turns+=1;assert!(inverse_turns<1000,"semantic inverse stalled phase={}",o.phase);let g=grant(o.inverse_demand(m.borrow(),&a,4096,UNITS).unwrap());inverse(&mut o,&m,&a,g);}
 let pointer=o.preparation.as_ref().unwrap().inverse.as_ref().unwrap().as_ptr();let row=o.preparation.as_ref().unwrap().inverse.as_ref().unwrap()[0].clone();let factory=Arc::new(InverseIssuer::default());factory.refuse.store(true,Ordering::SeqCst);let issuer:Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<Operation>>=factory.clone();let c=RetainedMutationCloseContext{mutations:&issuer};o.begin_close();let mut refused=false;
 let mut close_turns=0;while !o.terminal_is_empty(){close_turns+=1;assert!(close_turns<1000,"semantic exact issuer close stalled phase={}",o.phase);let g=grant(o.close_demand(c,4096).unwrap());match owner_close_turn(&mut o,c,g).result{Ok(_)=>{},Err(_)=>{assert!(!refused);refused=true;let retained=o.preparation.as_ref().unwrap().inverse_close.as_ref().unwrap();assert_eq!(retained.pending(),Some(&row));assert_eq!(retained.allocation_address(),pointer as usize);}}}
 assert!(refused);assert_eq!(factory.attempts.load(Ordering::SeqCst),law["attempts"].as_u64().unwrap()as usize);assert_eq!(factory.issued.load(Ordering::SeqCst),law["issued"].as_u64().unwrap()as usize);assert_eq!(post.value,law["inverseSet"].as_i64().unwrap());close_diff(&mut apply);close_source(&mut d);close_source(&mut p);close_source(&mut m);
}
#[derive(Clone,Copy,semio_framework_value::FactoryPayloadRetirement)]
struct ZstInverseOriginal;
#[derive(Clone,Copy,semio_framework_value::FactoryPayloadRetirement)]
struct ZstInverseOther;
union InverseIssuerSlot{original:ZstInverseOriginal,other:ZstInverseOther}
thread_local!{static OTHER_INVERSE_CALLS:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
impl semio_framework_value::ArtifactOwnedValueRetirementFactory<Operation> for ZstInverseOriginal{
 fn retire_owned_work_demand(&self,row:&Operation)->Result<u64,ValueError>{semio_framework_value::OwnedValueRetirementFactory::<Operation>::default().retire_owned_work_demand(row)}
 fn retirement_birth_bytes(&self,_:&Operation)->usize{semio_framework_value::owned_retirement_birth_bytes::<Operation>()}
 fn retire_owned_demands(&self,row:&Operation)->Result<RetirementDemand,ValueError>{semio_framework_value::OwnedValueRetirementFactory::<Operation>::default().retire_owned_demands(row)}
 fn retire_owned<'r>(&self,row:&mut Option<Operation>,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::FactoryProducerReply<'r,dyn semio_framework_value::ErasedSnapshotRetirement,OriginalRetirementFailure>)->semio_framework_value::FactoryProducerReplyComplete<'r,OriginalRetirementFailure>{semio_framework_value::OwnedValueRetirementFactory::<Operation>::default().retire_owned(row,effect,reply)}
 fn recover_retire_owned<'r>(&self,_:&mut Option<Operation>,_:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::FactoryProducerReply<'r,dyn semio_framework_value::ErasedSnapshotRetirement,OriginalRetirementFailure>)->semio_framework_value::FactoryProducerReplyComplete<'r,OriginalRetirementFailure>{reply.pending()}
}
impl semio_framework_value::ArtifactOwnedValueRetirementFactory<Operation> for ZstInverseOther{
 fn retire_owned_work_demand(&self,_:&Operation)->Result<u64,ValueError>{Ok(0)}
 fn retirement_birth_bytes(&self,_:&Operation)->usize{semio_framework_value::owned_retirement_birth_bytes::<Operation>()}
 fn retire_owned_demands(&self,row:&Operation)->Result<RetirementDemand,ValueError>{semio_framework_value::OwnedValueRetirementFactory::<Operation>::default().retire_owned_demands(row)}
 fn retire_owned<'r>(&self,_:&mut Option<Operation>,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::FactoryProducerReply<'r,dyn semio_framework_value::ErasedSnapshotRetirement,OriginalRetirementFailure>)->semio_framework_value::FactoryProducerReplyComplete<'r,OriginalRetirementFailure>{let boundary=effect.performed_boundary();OTHER_INVERSE_CALLS.set(OTHER_INVERSE_CALLS.get()+1);reply.complete_observed(effect,boundary,Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"foreign zero-sized inverse issuer must not receive original rows").into()))}
 fn recover_retire_owned<'r>(&self,_:&mut Option<Operation>,_:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::FactoryProducerReply<'r,dyn semio_framework_value::ErasedSnapshotRetirement,OriginalRetirementFailure>)->semio_framework_value::FactoryProducerReplyComplete<'r,OriginalRetirementFailure>{reply.pending()}
}
/// 🔑️ Shared semantic cancellation refuses substituted method-table authority at an exact pending inverse row.
#[test]
fn retained_mutation_rejects_same_data_different_method_table_inverse_issuer(){
 let corpus:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../🌱️value/♻️retirement/🏭️factory/📋️vector/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let law=&corpus["issuerAlias"];let slot=Arc::new(InverseIssuerSlot{original:ZstInverseOriginal});let pointer=Arc::as_ptr(&slot);let original:Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<Operation>>=unsafe{Arc::increment_strong_count(pointer);Arc::from_raw(pointer.cast::<ZstInverseOriginal>())};let foreign:Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<Operation>>=unsafe{Arc::increment_strong_count(pointer);Arc::from_raw(pointer.cast::<ZstInverseOther>())};assert_eq!(Arc::as_ptr(&original).cast::<()>(),Arc::as_ptr(&foreign).cast::<()>());OTHER_INVERSE_CALLS.set(0);
 let mut m=source(Operation{set:7,refused:false});let mut p=source(Projection{value:law["pendingId"].as_i64().unwrap(),untouched:vec![]});let post=PostFixture::new(Projection{value:law["pendingId"].as_i64().unwrap(),untouched:vec![]});let mut o=birth();let mut d=source(decision(&mut o,&m,&p).unwrap());let(mut apply,_)=begin_retained_diff::<Projection,Diff>(grant(retained_diff_birth_demand::<Projection,Diff>()),&mut None).unwrap().unwrap();preflight(&mut apply,&d,&p,&post);let a=apply.inverse_admission(d.borrow(),p.borrow()).unwrap();
 for turn in 0..1000{if o.phase==4{break;}let g=grant(o.inverse_demand(m.borrow(),&a,4096,UNITS).unwrap());inverse(&mut o,&m,&a,g);assert!(turn<999);}
 let pointer=o.preparation.as_ref().unwrap().inverse.as_ref().unwrap().as_ptr()as usize;let c=RetainedMutationCloseContext{mutations:&original};o.begin_close();
 for turn in 0..1000{if o.preparation.as_ref().unwrap().inverse_close.as_ref().is_some_and(|v|v.pending().is_some()){break;}let g=grant(o.close_demand(c,4096).unwrap());owner_close_turn(&mut o,c,g).result.unwrap();assert!(turn<999);}
 let pending=o.preparation.as_ref().unwrap().inverse_close.as_ref().unwrap();assert_eq!(pending.pending().unwrap().set,law["pendingId"].as_i64().unwrap());assert_eq!(pending.allocation_address(),pointer);
  let g=grant(o.close_demand(c,4096).unwrap());let result=owner_close_turn(&mut o,RetainedMutationCloseContext{mutations:&foreign},g);assert_eq!(result.work,0);assert!(result.result.is_err());assert_eq!(OTHER_INVERSE_CALLS.get(),law["providerCalls"].as_u64().unwrap()as usize);let pending=o.preparation.as_ref().unwrap().inverse_close.as_ref().unwrap();assert_eq!(pending.pending().unwrap().set,law["pendingId"].as_i64().unwrap());assert_eq!(pending.allocation_address(),pointer);assert_eq!(post.value,law["pendingId"].as_i64().unwrap());
 close_owner(&mut o,c);close_diff(&mut apply);close_source(&mut d);close_source(&mut p);close_source(&mut m);
}

