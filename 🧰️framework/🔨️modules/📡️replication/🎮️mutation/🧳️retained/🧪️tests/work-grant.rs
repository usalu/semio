//! 🧮️ Original mutation owner respects its actual Work remainder before binding.
use semio_framework_replication_retained::{self as sut, *};
use semio_framework_replication_retained::retained::{Done,Reply};
use semio_framework_replication_mutation::{Mutation,MutationLeafDescriptor,MutationMessage};
use semio_framework_mutation_diff::{DiffAlgebra,MutationDiff};
use semio_framework_value::{RetirementDemand,ValueError,retirement::RetireOwned,retained_clone::{RetainedCloneSource,RetainedCloneRef,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};
use std::mem::size_of;

#[derive(Clone,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_value::RetireOwned)]
struct Operation{set:i64}
#[derive(semio_framework_value::RetireOwned)]
struct Projection{value:i64}
#[derive(Clone,Default,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_value::RetireOwned)]
struct Diff{value:i64}
impl DiffAlgebra<Projection> for Diff{fn is_empty(&self)->bool{true}}
impl MutationDiff<Projection> for Diff{}
impl Mutation<Projection> for Operation{type Diff=Diff;const DESCRIPTORS:&'static[MutationLeafDescriptor]=&[];fn descriptor(&self)->&'static MutationLeafDescriptor{unreachable!()}}
impl RetainedDiff<Projection> for Diff{type Apply=PreflightApply;}
struct PreflightApply;
impl RetainedDiffApply<Projection,Diff> for PreflightApply{
 fn new()->Self{Self}
 fn preflight_demand(&self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:RetainedCloneRef<'_,Projection>,_:usize,_:u64)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:1,depth:1,..Default::default()})}
 fn preflight_work_demand(&self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:RetainedCloneRef<'_,Projection>,_:usize,_:u64)->Result<u64,ValueError>{Ok(1)}
 fn preflight_reply<'r>(&mut self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:RetainedCloneRef<'_,Projection>,_:usize,_:u64,effect:&mut RetainedAllocationEffect<'_>,_:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,reply:Reply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<Done<'r,RetainedDiffPreflightAdvance>,ValueError>{if recover{return Err(ValueError::invariant("fixture preflight has no pending child"))}let demand=RetirementDemand{copy_bytes:1,depth:1,..Default::default()};if !retained_mutation_demand_fits(demand,effect.grant())||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(reply.complete(Ok(RetainedDiffPreflightAdvance::Progress(Default::default()))))}Ok(reply.complete(Ok(RetainedDiffPreflightAdvance::Ready(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()},true))))}
 fn take_messages(&mut self)->Vec<MutationMessage>{Vec::new()}
 fn commit_demand(&self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:&Projection,_:usize)->Result<RetirementDemand,ValueError>{unreachable!()}
 fn commit_work_demand(&self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:&Projection,_:usize)->Result<u64,ValueError>{unreachable!()}
 fn commit(&mut self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:&mut Projection,_:&mut RetainedAllocationEffect<'_>,_:ApplyCapability)->semio_framework_value::OriginalRetirementOutcome{unreachable!()}
 fn begin_close(&mut self){} fn close_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(Default::default())} fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(0)}
 fn close_reply<'r>(&mut self,_:Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>,_:bool)->Result<Done<'r>,ValueError>{unreachable!()}
 fn terminal_is_empty(&self)->bool{true}
}
struct NeverPreparation(u8);
impl RetainedMutation<Projection> for Operation{type Preparation=NeverPreparation;}
impl RetainedMutationPreparation<Projection,Operation> for NeverPreparation{
 fn new()->Self{Self(0)} fn birth_work()->Result<u64,ValueError>{Ok(1)}
 fn decision_demand(&self,_:RetainedCloneRef<'_,Operation>,_:RetainedCloneRef<'_,Projection>,_:usize,_:u64)->Result<RetirementDemand,ValueError>{unreachable!()}
 fn decision_work_demand(&self,_:RetainedCloneRef<'_,Operation>,_:RetainedCloneRef<'_,Projection>,_:usize,_:u64)->Result<u64,ValueError>{unreachable!()}
 fn decide_reply<'r>(&mut self,_:RetainedCloneRef<'_,Operation>,_:RetainedCloneRef<'_,Projection>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>,_:bool)->Result<Done<'r>,ValueError>{unreachable!()}
 fn take_decision(&mut self)->RetainedMutationDecision<Diff>{unreachable!()}
 fn inverse_demand(&self,_:RetainedCloneRef<'_,Operation>,_:RetainedCloneRef<'_,Projection>,_:RetainedCloneRef<'_,Diff>,_:usize,_:u64)->Result<RetirementDemand,ValueError>{unreachable!()}
 fn inverse_work_demand(&self,_:RetainedCloneRef<'_,Operation>,_:RetainedCloneRef<'_,Projection>,_:RetainedCloneRef<'_,Diff>,_:usize,_:u64)->Result<u64,ValueError>{unreachable!()}
 fn inverse_reply<'r>(&mut self,_:RetainedCloneRef<'_,Operation>,_:RetainedCloneRef<'_,Projection>,_:RetainedCloneRef<'_,Diff>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>,_:bool)->Result<Done<'r>,ValueError>{unreachable!()}
 fn take_inverse(&mut self)->Vec<Operation>{unreachable!()} fn begin_close(&mut self){} fn close_started(&self)->bool{true}
 fn begin_close_demand(&self)->RetirementDemand{Default::default()} fn begin_close_work_demand(&self)->u64{0}
 fn begin_close_paid(&mut self,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{unreachable!()}
 fn close_demand(&self,_:RetainedMutationCloseContext<'_,Operation>,_:usize)->Result<RetirementDemand,ValueError>{Ok(Default::default())}
 fn close_work_demand(&self,_:RetainedMutationCloseContext<'_,Operation>,_:usize)->Result<u64,ValueError>{Ok(0)}
 fn close_reply<'r>(&mut self,_:RetainedMutationCloseContext<'_,Operation>,_:Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>,_:bool)->Result<Done<'r>,ValueError>{unreachable!()}
 fn terminal_is_empty(&self)->bool{true}
}
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn observe<T>(f:impl FnOnce()->T)->(T,(usize,usize)){let(v,h)=semio_framework_trace::observe_heap_allocations_on_this_thread(f);(v,(h.requested_bytes,h.released_bytes))}

use semio_framework_value::retained_clone::{OriginalEffectAuthority,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity,RetainedWorkOutcome,RetainedWorkPoll};
use semio_framework_value::{OriginalRetirementFailure,RetainedAllocationEffect};
use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};
#[path="../🪡️field/🧪️tests/harness.rs"] mod harness;

struct Turn(OriginalSourceTurnIdentity);
struct Context<'a>{owner:&'a mut RetainedMutationOwner<Projection,Operation>,mutation:&'a RetainedCloneSource<Operation>,original:&'a RetainedCloneSource<Projection>}
impl OriginalEffectProducer for Turn{
 type Output=RetainedMutationDecisionStep<Diff>;type Failure=OriginalRetirementFailure;type Context<'a,'b>=Context<'a> where 'b:'a;
 fn validate_context<'a,'b>(&self,_:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a{Ok(())}
 fn source_turn<'a,'b>(&self,_:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity> where 'b:'a{Some(self.0)}
 fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{decide_retained_mutation_into(c.owner,c.mutation.borrow(),c.original.borrow(),4096,4096,effect,reply)}
 fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{recover_decide_retained_mutation_into(c.owner,c.mutation.borrow(),c.original.borrow(),4096,4096,effect,reply)}
}

/// 🎟️ Every neutral grant axis refuses the actual original constructor before it spends Work or allocates.
#[test]
fn retained_mutation_all_grant_axes_refuse_before_constructor(){
 let corpus:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 for row in corpus["grants"].as_array().unwrap(){let d=RetirementDemand{copy_bytes:row["demand"]["copyBytes"].as_u64().unwrap()as usize,capacity_bytes:row["demand"]["capacityBytes"].as_u64().unwrap()as usize,release_bytes:row["demand"]["releaseBytes"].as_u64().unwrap()as usize,depth:row["demand"]["depth"].as_u64().unwrap()as usize};let g:RetainedCloneGrant=serde_json::from_value(row["grant"].clone()).unwrap();assert_eq!(retained_mutation_demand_fits(d,g),row["admitted"].as_bool().unwrap());}
 let mut h=harness::Harness::new();let d=retained_mutation_birth_demand::<Projection,Operation>();let units=sut::retained::retained_mutation_birth_work::<Projection,Operation>().unwrap();let good=grant(d);assert!(d.copy_bytes>0&&d.capacity_bytes>0&&d.depth>0);
 for axis in 0..4{let mut g=good;match axis{0=>g.maximum_items=0,1=>g.maximum_copy_bytes=d.copy_bytes-1,2=>g.maximum_capacity_bytes=d.capacity_bytes-1,_=>g.maximum_depth=0}let(turn,heap)=observe(||h.bank.run_outcome(g,units,|effect|begin_retained_mutation::<Projection,Operation>(units,effect)));assert!(turn.result.unwrap().is_none());assert_eq!(turn.work,0);assert_eq!(heap,(0,0));assert_ne!(h.bank.take_admitted(),Some(false));}
}

/// 🧮️ Short original Work leaves the actual owner untouched; exact alias Work binds on retry.
#[test]
fn original_mutation_binding_waits_for_actual_work(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("🔣️work-grant.json")).unwrap();
 let mut harness=harness::Harness::new();let mutation=harness.source(Operation{set:1});let original=harness.source(Projection{value:0});


 let bank=&mut harness.bank;
 let birth=grant(retained_mutation_birth_demand::<Projection,Operation>());
 let units=sut::retained::retained_mutation_birth_work::<Projection,Operation>().unwrap();
 let((poll,_),heap)=observe(||bank.run(birth,units,|effect|RetainedWorkPoll::Complete(begin_retained_mutation::<Projection,Operation>(units,effect))));
 let RetainedWorkPoll::Complete(turn)=poll else{panic!("birth pending")};let(mut owner,progress)=turn.result.unwrap().unwrap();assert_ne!(bank.take_admitted(),Some(false));bank.post(progress,birth,heap);
 let bind=mutation.borrow().binding_work_demand(&None).unwrap();assert!(bind>1,"a lease alias costs more than one Work unit");let quote=owner.decision_work_demand(mutation.borrow(),original.borrow(),4096,4096).unwrap();assert_eq!(quote,bind);assert_eq!(quote,cases["initialQuote"]["aliasWork"].as_u64().unwrap());assert_eq!(owner.decision_work_demand(mutation.borrow(),original.borrow(),4096,0).unwrap(),cases["initialQuote"]["zeroBudget"].as_u64().unwrap());
 for row in cases["cases"].as_array().unwrap(){
  let available=row["available"].as_u64().unwrap();let admitted=row["admitted"].as_bool().unwrap();
  let selected=grant(owner.decision_demand(mutation.borrow(),original.borrow(),4096,4096).unwrap());
  let mut authority=OriginalEffectAuthority::new(Turn(bank.source_witness().identity()));let(mut action,mut output)=(None,None);
  let mut context=Context{owner:&mut owner,mutation:&mutation,original:&original};
  let((poll,_),heap)=observe(||bank.run(selected,available,|effect|{let before=effect.performed_work();let ready=authority.drive(&mut context,effect,&mut action).unwrap();let work=effect.performed_work()-before;if ready{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work})}else{RetainedWorkPoll::Pending{work}}}));
  assert!(matches!(poll,RetainedWorkPoll::Complete(_)));let progress=action.as_ref().unwrap().recorded_reply().unwrap().as_ref().unwrap().progress();assert_eq!(heap,(progress.retained_capacity_bytes,progress.released_bytes));assert_ne!(bank.take_admitted(),Some(false));bank.post(progress,selected,heap);
  let transfer=grant(OriginalEffectAuthority::<Turn>::transfer_reply_demand().unwrap());let(turn,heap)=observe(||bank.run_outcome(transfer,1,|effect|authority.transfer_reply_into(&mut context,&mut action,&mut output,effect)));let receipt=turn.result.unwrap().unwrap();assert_ne!(bank.take_admitted(),Some(false));bank.post(receipt,transfer,heap);
  let step=output.take().unwrap().unwrap();assert!(matches!(step,RetainedMutationDecisionStep::Progress(_)));assert_eq!(step.progress().copied_items>0,admitted);assert!(authority.into_producer().is_ok());
  let next=owner.decision_work_demand(mutation.borrow(),original.borrow(),4096,4096).unwrap();assert_eq!(next,quote);
 }
 let factory:std::sync::Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<Operation>>=std::sync::Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<Operation>::default());let context=RetainedMutationCloseContext{mutations:&factory};owner.begin_close();

 for _ in 0..10000{if owner.terminal_is_empty(){break}let d=owner.close_demand(context,4096).unwrap();let units=owner.close_work_demand(context,4096).unwrap();let result=harness.turn(grant(d),units,&mut |effect,reply,recover|if recover{owner.recover_close_into(context,4096,effect,reply)}else{owner.close_into(context,4096,effect,reply)});result.result.unwrap();}
 assert!(owner.terminal_is_empty());harness.close_source(original);harness.close_source(mutation);
}

impl sut::retained::set_field::RetainedSetField<Projection,Diff,Operation> for Operation{
 type Authored=i64;type Displaced=i64;
 fn source_projection_work()->Result<u64,ValueError>{Ok(1)} fn original_projection_work()->Result<u64,ValueError>{Ok(1)}
 fn source_accessor(value:&Self)->RetainedWorkOutcome<&i64>{RetainedWorkOutcome{result:Ok(&value.set),work:1}}
 fn original_accessor(value:&Projection)->RetainedWorkOutcome<&i64>{RetainedWorkOutcome{result:Ok(&value.value),work:1}}
 fn source_discriminator()->usize{0} fn original_discriminator()->usize{0}
 fn patch_work_demand()->Result<u64,ValueError>{Ok(1)} fn patch(value:i64)->(Diff,u64){(Diff{value},1)}
 fn inverse_work_demand()->Result<u64,ValueError>{Ok(1)} fn inverse(value:i64)->(Operation,u64){(Operation{set:value},1)}
}

type Leaf=sut::retained::set_field::RetainedSetFieldLeaf<Operation,Projection,Diff,Operation>;
struct LeafTurn(OriginalSourceTurnIdentity);
struct LeafContext<'a>{leaf:&'a mut Leaf,mutation:&'a RetainedCloneSource<Operation>,original:&'a RetainedCloneSource<Projection>}
impl OriginalEffectProducer for LeafTurn{
 type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;type Context<'a,'b>=LeafContext<'a> where 'b:'a;
 fn validate_context<'a,'b>(&self,_:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a{Ok(())}
 fn source_turn<'a,'b>(&self,_:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity> where 'b:'a{Some(self.0)}
 fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{c.leaf.decide_reply(c.mutation.borrow(),c.original.borrow(),4096,4096,effect,reply,false)}
 fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{c.leaf.decide_reply(c.mutation.borrow(),c.original.borrow(),4096,4096,effect,reply,true)}
}
/// 🧮️ The SetSolve-shaped leaf must preserve its source binding under a short actual Work grant.
#[test]
fn set_field_binding_waits_for_actual_work(){
 let rows:serde_json::Value=serde_json::from_str(include_str!("🔣️work-grant.json")).unwrap();
 let mut harness=harness::Harness::new();let mutation=harness.source(Operation{set:1});let original=harness.source(Projection{value:0});let mut leaf=<Leaf as RetainedMutationLeafPreparation<Projection,Operation,Operation>>::new();
 let quote=leaf.decision_work_demand(mutation.borrow(),original.borrow(),4096,4096).unwrap();assert_eq!(quote,11);
 for row in rows["innerCases"].as_array().unwrap(){let available=row["available"].as_u64().unwrap();let admitted=row["admitted"].as_bool().unwrap();let d=leaf.decision_demand(mutation.borrow(),original.borrow(),4096,4096).unwrap();
  let selected=grant(d);let mut authority=OriginalEffectAuthority::new(LeafTurn(harness.bank.source_witness().identity()));let(mut action,mut output)=(None,None);let mut context=LeafContext{leaf:&mut leaf,mutation:&mutation,original:&original};
  let((poll,_),heap)=observe(||harness.bank.run(selected,available,|effect|{let before=effect.performed_work();let ready=authority.drive(&mut context,effect,&mut action).unwrap();let work=effect.performed_work()-before;if ready{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work})}else{RetainedWorkPoll::Pending{work}}}));
  assert!(matches!(poll,RetainedWorkPoll::Complete(_)));let progress=action.as_ref().unwrap().recorded_reply().unwrap().as_ref().unwrap().progress();assert_eq!(heap,(progress.retained_capacity_bytes,progress.released_bytes));assert_ne!(harness.bank.take_admitted(),Some(false));harness.bank.post(progress,selected,heap);
  let transfer=grant(OriginalEffectAuthority::<LeafTurn>::transfer_reply_demand().unwrap());let(turn,heap)=observe(||harness.bank.run_outcome(transfer,1,|effect|authority.transfer_reply_into(&mut context,&mut action,&mut output,effect)));let receipt=turn.result.unwrap().unwrap();assert_ne!(harness.bank.take_admitted(),Some(false));harness.bank.post(receipt,transfer,heap);
  assert_eq!(output.take().unwrap().unwrap().progress().copied_items>0,admitted);assert!(authority.into_producer().is_ok());
 }
 let factory:std::sync::Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<Operation>>=std::sync::Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<Operation>::default());let context=RetainedMutationCloseContext{mutations:&factory};leaf.begin_close();
 for _ in 0..10000{if leaf.terminal_is_empty(){break}let d=leaf.close_demand(context,4096).unwrap();let units=leaf.close_work_demand(context,4096).unwrap();let turn=harness.turn(grant(d),units,&mut |effect,reply,recover|leaf.close_reply(context,None,4096,effect,reply,recover));turn.result.unwrap();}
 assert!(leaf.terminal_is_empty());harness.close_source(original);harness.close_source(mutation);
}


struct DiffTurn(OriginalSourceTurnIdentity);
struct DiffContext<'a,'b>{owner:&'a mut RetainedDiffOwner<Projection,Diff>,diff:&'a RetainedCloneSource<Diff>,original:&'a RetainedCloneSource<Projection>,post:&'a RetainedCloneSource<Projection>,receiving:&'a mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'b>}
impl OriginalEffectProducer for DiffTurn{
 type Output=RetainedDiffPreflightStep;type Failure=OriginalRetirementFailure;type Context<'a,'b>=DiffContext<'a,'b> where 'b:'a;
 fn validate_context<'a,'b>(&self,_:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a{Ok(())}
 fn source_turn<'a,'b>(&self,_:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity> where 'b:'a{Some(self.0)}
 fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{preflight_retained_diff_into(c.owner,c.diff.borrow(),c.original.borrow(),c.post.borrow(),4096,4096,effect,c.receiving,reply)}
 fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a{recover_preflight_retained_diff_into(c.owner,c.diff.borrow(),c.original.borrow(),c.post.borrow(),4096,4096,effect,c.receiving,reply)}
}
fn diff_preflight_turn(h:&mut harness::Harness,owner:&mut RetainedDiffOwner<Projection,Diff>,diff:&RetainedCloneSource<Diff>,original:&RetainedCloneSource<Projection>,post:&RetainedCloneSource<Projection>,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,funded:bool)->RetainedDiffPreflightStep{
 let mut selected=grant(owner.preflight_demand(diff.borrow(),original.borrow(),post.borrow(),4096,4096).unwrap());if !funded{selected.maximum_items=0;}let units=owner.preflight_work_demand(diff.borrow(),original.borrow(),post.borrow(),4096,4096).unwrap();assert!(units>0);let mut authority=OriginalEffectAuthority::new(DiffTurn(h.bank.source_witness().identity()));let(mut action,mut output)=(None,None);let mut context=DiffContext{owner,diff,original,post,receiving};
 let((poll,_),heap)=observe(||h.bank.run(selected,units,|effect|{let before=effect.performed_work();let ready=authority.drive(&mut context,effect,&mut action).unwrap();let work=effect.performed_work()-before;if ready{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work})}else{RetainedWorkPoll::Pending{work}}}));assert!(matches!(poll,RetainedWorkPoll::Complete(_)));let progress=action.as_ref().unwrap().recorded_reply().unwrap().as_ref().unwrap().progress();assert_eq!(heap,(progress.retained_capacity_bytes,progress.released_bytes));assert_ne!(h.bank.take_admitted(),Some(false));h.bank.post(progress,selected,heap);
 let transfer=grant(OriginalEffectAuthority::<DiffTurn>::transfer_reply_demand().unwrap());let(turn,heap)=observe(||h.bank.run_outcome(transfer,1,|effect|authority.transfer_reply_into(&mut context,&mut action,&mut output,effect)));let receipt=turn.result.unwrap().unwrap();assert_ne!(h.bank.take_admitted(),Some(false));h.bank.post(receipt,transfer,heap);let step=output.take().unwrap().unwrap();assert!(authority.into_producer().is_ok());step
}
/// 🔐️ Exact original diff and snapshot aliases survive source substitution attempts and paid cancellation.
#[test]
fn retained_diff_rejects_equal_foreign_sources_and_closes_original_bindings(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️work-grant.json")).unwrap();let row=&fixture["diffIdentity"];let value=row["value"].as_i64().unwrap();let maximum=row["maximumTurns"].as_u64().unwrap();let mut h=harness::Harness::new();let diff=h.source(Diff{value});let foreign_diff=h.source(Diff{value});let original=h.source(Projection{value});let foreign_original=h.source(Projection{value});let post=h.source(Projection{value});let mut actual=None;let(mut owner,_)=begin_retained_diff::<Projection,Diff>(grant(retained_diff_birth_demand::<Projection,Diff>()),&mut actual).unwrap().unwrap();let mut callback=|_|true;let mut receiving=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(1<<20,&mut callback);
 let mut rejected=false;for _ in 0..maximum{if owner.preflight_work_demand(foreign_diff.borrow(),original.borrow(),post.borrow(),4096,4096).is_err(){rejected=true;break}assert!(matches!(diff_preflight_turn(&mut h,&mut owner,&diff,&original,&post,&mut receiving,true),RetainedDiffPreflightStep::Progress(_)));}assert_eq!(rejected,row["foreignDiffRejected"].as_bool().unwrap());
 let mut rejected=false;for _ in 0..maximum{if owner.preflight_work_demand(diff.borrow(),foreign_original.borrow(),post.borrow(),4096,4096).is_err(){rejected=true;break}assert!(matches!(diff_preflight_turn(&mut h,&mut owner,&diff,&original,&post,&mut receiving,true),RetainedDiffPreflightStep::Progress(_)));}assert_eq!(rejected,row["foreignOriginalRejected"].as_bool().unwrap());owner.begin_close();for _ in 0..maximum{if owner.terminal_is_empty(){break}let d=owner.close_demand(4096).unwrap();let work=owner.close_work_demand(4096).unwrap();h.turn(grant(d),work,&mut |effect,reply,recover|if recover{owner.recover_close_into(4096,effect,reply)}else{owner.close_into(4096,effect,reply)}).result.unwrap();}assert!(owner.terminal_is_empty());assert_eq!(diff.borrow().get().value,value);assert_eq!(original.borrow().get().value,value);assert!(row["unchangedAfterCancel"].as_bool().unwrap());h.close_source(post);h.close_source(foreign_original);h.close_source(original);h.close_source(foreign_diff);h.close_source(diff);
}


/// ✅ Admitted preflight retains original typed sources through an original reply and cancellation.
#[test]
fn retained_diff_preflight_preserves_original_values_and_admits_ready(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("../🔺️diff/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 for case in cases.as_array().unwrap().iter().filter(|case|case["admitted"]==true){let before=case["before"].as_i64().unwrap();let value=case["diff"]["set"].as_i64().unwrap();let mut h=harness::Harness::new();let diff=h.source(Diff{value});let original=h.source(Projection{value:before});let post=h.source(Projection{value:before});let mut actual=None;let(mut owner,_)=begin_retained_diff::<Projection,Diff>(grant(retained_diff_birth_demand::<Projection,Diff>()),&mut actual).unwrap().unwrap();let mut callback=|_|true;let mut receiving=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(1<<20,&mut callback);
  let denied=diff_preflight_turn(&mut h,&mut owner,&diff,&original,&post,&mut receiving,false);assert_eq!(denied.progress(),RetainedCloneProgress::default());assert!(owner.inverse_admission(diff.borrow(),original.borrow()).is_err());let mut admitted=false;for _ in 0..64{let step=diff_preflight_turn(&mut h,&mut owner,&diff,&original,&post,&mut receiving,true);assert_eq!(diff.borrow().get().value,value);assert_eq!(original.borrow().get().value,before);assert_eq!(post.borrow().get().value,before);match step{RetainedDiffPreflightStep::Progress(_)=>{},RetainedDiffPreflightStep::Admitted(_,rows)=>{assert!(rows.is_empty());drop(rows);admitted=true;break},RetainedDiffPreflightStep::Refused(..)=>panic!("fixture preflight refused")}}assert!(admitted);assert!(owner.inverse_admission(diff.borrow(),original.borrow()).is_ok());
  owner.begin_close();for _ in 0..64{if owner.terminal_is_empty(){break}let d=owner.close_demand(4096).unwrap();let work=owner.close_work_demand(4096).unwrap();h.turn(grant(d),work,&mut |effect,reply,recover|if recover{owner.recover_close_into(4096,effect,reply)}else{owner.close_into(4096,effect,reply)}).result.unwrap();}assert!(owner.terminal_is_empty());h.close_source(post);h.close_source(original);h.close_source(diff);
 }
}
