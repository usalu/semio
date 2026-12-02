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
impl RetainedDiff<Projection> for Diff{type Apply=NeverApply;}
struct NeverApply;
impl RetainedDiffApply<Projection,Diff> for NeverApply{
 fn new()->Self{Self}
 fn preflight_demand(&self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:RetainedCloneRef<'_,Projection>,_:usize,_:u64)->Result<RetirementDemand,ValueError>{unreachable!()}
 fn preflight_work_demand(&self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:RetainedCloneRef<'_,Projection>,_:usize,_:u64)->Result<u64,ValueError>{unreachable!()}
 fn preflight_reply<'r>(&mut self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:RetainedCloneRef<'_,Projection>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,_:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,_:Reply<'r,RetainedDiffPreflightAdvance>,_:bool)->Result<Done<'r,RetainedDiffPreflightAdvance>,ValueError>{unreachable!()}
 fn take_messages(&mut self)->Vec<MutationMessage>{unreachable!()}
 fn commit_demand(&self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:&Projection,_:usize)->Result<RetirementDemand,ValueError>{unreachable!()}
 fn commit_work_demand(&self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:&Projection,_:usize)->Result<u64,ValueError>{unreachable!()}
 fn commit(&mut self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:&mut Projection,_:&mut RetainedAllocationEffect<'_>,_:ApplyCapability)->semio_framework_value::OriginalRetirementOutcome{unreachable!()}
 fn begin_close(&mut self){} fn close_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(Default::default())} fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(0)}
 fn close_reply<'r>(&mut self,_:Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>,_:bool)->Result<Done<'r>,ValueError>{unreachable!()}
 fn terminal_is_empty(&self)->bool{true}
}
struct NeverPreparation;
impl RetainedMutation<Projection> for Operation{type Preparation=NeverPreparation;}
impl RetainedMutationPreparation<Projection,Operation> for NeverPreparation{
 fn new()->Self{Self} fn birth_work()->Result<u64,ValueError>{Ok(1)}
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
 let quote=owner.decision_work_demand(mutation.borrow(),original.borrow(),4096,4096).unwrap();assert_eq!(quote,3);
 for row in cases["cases"].as_array().unwrap(){
  let available=row["available"].as_u64().unwrap();let admitted=row["admitted"].as_bool().unwrap();
  let selected=grant(owner.decision_demand(mutation.borrow(),original.borrow(),4096,4096).unwrap());
  let mut authority=OriginalEffectAuthority::new(Turn(bank.source_witness().identity()));let(mut action,mut output)=(None,None);
  let mut context=Context{owner:&mut owner,mutation:&mutation,original:&original};
  let((poll,_),heap)=observe(||bank.run(selected,available,|effect|{let before=effect.performed_work();let ready=authority.drive(&mut context,effect,&mut action).unwrap();let work=effect.performed_work()-before;if ready{RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok::<_,ValueError>(()),work})}else{RetainedWorkPoll::Pending{work}}}));
  assert!(matches!(poll,RetainedWorkPoll::Complete(_)));assert!(action.as_mut().unwrap().transfer_reply(&mut output).unwrap());authority.finish(&mut action).unwrap();
  let step=output.take().unwrap().unwrap();let progress=step.progress();assert!(matches!(step,RetainedMutationDecisionStep::Progress(_)));assert_eq!(progress.copied_items>0,admitted);assert_eq!(heap,(progress.retained_capacity_bytes,progress.released_bytes));assert_ne!(bank.take_admitted(),Some(false));bank.post(progress,selected,heap);assert!(authority.into_producer().is_ok());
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
  assert!(matches!(poll,RetainedWorkPoll::Complete(_)));assert!(action.as_mut().unwrap().transfer_reply(&mut output).unwrap());authority.finish(&mut action).unwrap();let progress=output.take().unwrap().unwrap().progress();assert_eq!(progress.copied_items>0,admitted);assert_eq!(heap,(progress.retained_capacity_bytes,progress.released_bytes));assert_ne!(harness.bank.take_admitted(),Some(false));harness.bank.post(progress,selected,heap);assert!(authority.into_producer().is_ok());
 }
 let factory:std::sync::Arc<dyn semio_framework_value::ArtifactOwnedValueRetirementFactory<Operation>>=std::sync::Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<Operation>::default());let context=RetainedMutationCloseContext{mutations:&factory};leaf.begin_close();
 for _ in 0..10000{if leaf.terminal_is_empty(){break}let d=leaf.close_demand(context,4096).unwrap();let units=leaf.close_work_demand(context,4096).unwrap();let turn=harness.turn(grant(d),units,&mut |effect,reply,recover|leaf.close_reply(context,None,4096,effect,reply,recover));turn.result.unwrap();}
 assert!(leaf.terminal_is_empty());harness.close_source(original);harness.close_source(mutation);
}
