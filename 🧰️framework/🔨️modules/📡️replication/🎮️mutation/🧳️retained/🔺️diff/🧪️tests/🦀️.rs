use semio_framework_replication_mutation::Severity;
#[path="../../../../../🌱️value/📽️projection/👁️post/🧪️testing/🦀️.rs"]
mod post_fixture;
use post_fixture::PostFixture;
use semio_framework_replication_mutation::Severity;
use semio_framework_test_fixtures::fixture_text;
use super::*;
use super::diff::*;
use crate::{ApplyCapability,MutationDiff,MutationMessage,MutationMessageLedgerRetirement};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementFailure,OriginalRetirementOutcome,OriginalRetirementPoll,RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneRef,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedCloneClose}};
use std::mem::{ManuallyDrop,size_of};
#[path="../🫴️receiving/🧪️tests/🦀️.rs"]mod receiving;
use crate::DiffAlgebra;
use crate::retained::{RetainedFieldPreparation,RetainedDiagnosticPreparation,RetainedDiagnosticSpec};
use semio_framework_value::{retirement::RetireOwned,retained_clone::RetainedCloneSource};
#[derive(semio_framework_value::RetireOwned,semio_framework_value::SnapshotProjection)]
pub(crate) struct Projection{pub(crate) value:i64,pub(crate) untouched:Vec<u64>}
#[derive(Clone,Default,Debug,PartialEq,semio_framework_value_derive::ToValue,semio_framework_value_derive::FromValue,semio_framework_value::RetireOwned)]
pub(crate) struct Diff{pub(crate) set:i64,pub(crate) refused:bool}
impl DiffAlgebra<Projection> for Diff{fn is_empty(&self)->bool{false}}
impl MutationDiff<Projection> for Diff{}
pub(crate) struct Apply{field:RetainedFieldPreparation<i64>,diagnostic:RetainedDiagnosticPreparation<0>,messages:ManuallyDrop<Option<Vec<MutationMessage>>>,retirement:RetainedCloneClose,phase:u8,prepared:bool,committed:bool,closing:bool}
fn invalid()->ValueError{ValueError::invariant("fixture diff is outside its original frontier")}
impl Apply{
 fn preflight_step(&mut self,diff:RetainedCloneRef<'_,Diff>,original:RetainedCloneRef<'_,Projection>,post:RetainedCloneRef<'_,Projection>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedDiffPreflightAdvance,OriginalRetirementFailure>{
  let base=effect.performed_work();let mut work:u128=0;
  let result=(||->Result<RetainedDiffPreflightAdvance,OriginalRetirementFailure>{
   assert!(!std::ptr::eq(original.get(),post.get()));let grant=effect.grant();let demand=self.preflight_demand(diff,original,post,body,max)?;
   if !retained_mutation_demand_fits(demand,grant){return Ok(RetainedDiffPreflightAdvance::Progress(Default::default()));}
   let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
   match self.phase{
    0=>{work=1;self.phase=if diff.get().refused{2}else{1};},
    1=>if self.field.value().is_none(){let step=native_child(effect,&mut work,|e,r|self.field.advance_into(diff.project(0,|d|&d.set),body,max,e,r))??;progress=step.progress();}else{work=1;self.prepared=true;return Ok(RetainedDiffPreflightAdvance::Ready(progress,true));},
    2=>{work=1;progress=self.diagnostic.start(RetainedDiagnosticSpec{level:Severity::Fatal,code:"mutation.invariant",message:"The authored diff is inadmissible."},grant)?;self.phase=3;},
    3=>{let step=native_child(effect,&mut work,|e,r|self.diagnostic.advance_into([],body,max,e,r))??;progress=step.progress();if matches!(step,RetainedCloneStep::Complete(_)){self.phase=4;}},
    4=>{let turn=self.diagnostic.take(grant);work+=turn.work;let(rows,receipt)=turn.result?.ok_or_else(invalid)?;*self.messages=Some(rows);self.prepared=true;return Ok(RetainedDiffPreflightAdvance::Ready(receipt,true));},
    _=>return Err(invalid().into()),
   }Ok(RetainedDiffPreflightAdvance::Progress(progress))
  })();settle_value(effect,base,result,work,RetainedDiffPreflightAdvance::progress)
 }
 fn close_poll(&mut self,body:usize,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{
  let base=effect.performed_work();let mut work:u128=0;
  let result=(||->Result<RetainedCloneStep,RetirementPollExit>{
   if !self.closing{return Err(invalid().into());}if !retained_mutation_demand_fits(self.close_demand(body)?,effect.grant()){return Ok(RetainedCloneStep::Progress(Default::default()));}
   if !self.field.terminal_is_empty(){if !self.field.close_started(){let turn=self.field.begin_close_paid(effect);work+=turn.work;return Ok(RetainedCloneStep::Progress(turn.result?));}let step=native_child(effect,&mut work,|e,r|self.field.close_into(body,e,r))??;return Ok(RetainedCloneStep::Progress(step.progress()));}
   if !self.diagnostic.terminal_is_empty(){let step=native_child(effect,&mut work,|e,r|self.diagnostic.close_into(body,e,r))??;return Ok(RetainedCloneStep::Progress(step.progress()));}
   if !self.retirement.is_empty(){let step=native_child(effect,&mut work,|e,r|self.retirement.step_into(body,e,r))??;return Ok(RetainedCloneStep::Progress(step.progress()));}
   let turn=self.retirement.begin_granted(&mut self.messages,effect);work+=turn.work;if let Some(step)=turn.result?{return Ok(RetainedCloneStep::Progress(step.progress()));}
   Ok(RetainedCloneStep::Complete(Default::default()))
  })();settle_exit(effect,base,result,work)
 }
}
impl RetainedDiff<Projection> for Diff{type Apply=Apply;}
impl RetainedDiffApply<Projection,Diff> for Apply{
 fn new()->Self{Self{field:Default::default(),diagnostic:Default::default(),messages:ManuallyDrop::new(None),retirement:Default::default(),phase:0,prepared:false,committed:false,closing:false}}
 fn preflight_demand(&self,diff:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:RetainedCloneRef<'_,Projection>,body:usize,max:u64)->Result<RetirementDemand,ValueError>{if self.closing||self.prepared{return Err(invalid());}Ok(match self.phase{1 if self.field.value().is_none()=>self.field.demand(diff.project(0,|d|&d.set),body,max)?,2=>RetainedDiagnosticPreparation::<0>::start_demand(),3=>self.diagnostic.demand([],body,max)?,4=>RetirementDemand{copy_bytes:size_of::<Vec<MutationMessage>>(),depth:1,..Default::default()},_=>RetirementDemand{copy_bytes:size_of::<usize>()+size_of::<bool>(),depth:1,..Default::default()}})}
 fn preflight_work_demand(&self,diff:RetainedCloneRef<'_,Diff>,original:RetainedCloneRef<'_,Projection>,post:RetainedCloneRef<'_,Projection>,body:usize,max:u64)->Result<u64,ValueError>{self.preflight_demand(diff,original,post,body,max)?;let work=match self.phase{1 if self.field.value().is_none()=>self.field.advance_work_demand(diff.project(0,|d|&d.set),body,max)?,3=>self.diagnostic.advance_work_demand([],body,max)?,4=>self.diagnostic.take_work_demand()?,_=>1};Ok(if work<=max{work}else{0})}
 fn preflight_reply<'r>(&mut self,diff:RetainedCloneRef<'_,Diff>,original:RetainedCloneRef<'_,Projection>,post:RetainedCloneRef<'_,Projection>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,_:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,reply:Reply<'r,RetainedDiffPreflightAdvance>,recover:bool)->Result<Done<'r,RetainedDiffPreflightAdvance>,ValueError>{if recover{return Err(invalid());}Ok(reply.complete(self.preflight_step(diff,original,post,body,max,effect).result))}
 fn take_messages(&mut self)->Vec<MutationMessage>{self.messages.take().unwrap_or_default()}
 fn commit_demand(&self,_:RetainedCloneRef<'_,Diff>,_:RetainedCloneRef<'_,Projection>,_:&Projection,_:usize)->Result<RetirementDemand,ValueError>{if !self.prepared||self.committed{return Err(invalid());}self.field.exchange_demand()}
 fn commit_work_demand(&self,diff:RetainedCloneRef<'_,Diff>,original:RetainedCloneRef<'_,Projection>,post:&Projection,body:usize)->Result<u64,ValueError>{self.commit_demand(diff,original,post,body)?;Ok(1)}
 fn commit(&mut self,diff:RetainedCloneRef<'_,Diff>,original:RetainedCloneRef<'_,Projection>,post:&mut Projection,effect:&mut RetainedAllocationEffect<'_>,_:ApplyCapability)->OriginalRetirementOutcome{let base=effect.performed_work();let mut work:u128=0;let result=(||->Result<RetainedCloneStep,OriginalRetirementFailure>{let grant=effect.grant();let demand=self.commit_demand(diff,original,post,grant.maximum_copy_bytes)?;if !retained_mutation_demand_fits(demand,grant){return Ok(RetainedCloneStep::Progress(Default::default()));}let mut value=None;let step=native_child(effect,&mut work,|e,r|self.field.take_into(&mut value,e,r))??;if !matches!(step,RetainedCloneStep::Complete(_)){return Ok(RetainedCloneStep::Progress(step.progress()));}post.value=value.take().ok_or_else(invalid)?;self.committed=true;Ok(RetainedCloneStep::Complete(step.progress()))})();settle(effect,base,result,work)}
 fn begin_close(&mut self){self.closing=true;self.diagnostic.begin_close();}
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{if !self.field.terminal_is_empty(){return if self.field.close_started(){self.field.close_demand(body)}else{Ok(self.field.begin_close_demand())};}if !self.diagnostic.terminal_is_empty(){return self.diagnostic.close_demand(body);}self.retirement.next_owner_demands::<Vec<MutationMessage>>(self.messages.is_some(),&None,body)}
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.close_demand(body)?;if !self.field.terminal_is_empty(){return if self.field.close_started(){self.field.close_work_demand(body)}else{Ok(self.field.begin_close_work_demand())};}if !self.diagnostic.terminal_is_empty(){return self.diagnostic.close_work_demand(body);}self.retirement.next_owner_work::<Vec<MutationMessage>>(self.messages.is_some(),&None,body)}
 fn close_reply<'r>(&mut self,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{if original.is_some()||recover{return Err(invalid());}Ok(match self.close_poll(body,effect){RetainedWorkPoll::Complete(turn)=>reply.complete(turn.result),RetainedWorkPoll::Pending{..}=>reply.pending()})}
 fn terminal_is_empty(&self)->bool{self.field.terminal_is_empty()&&self.diagnostic.terminal_is_empty()&&self.messages.is_none()&&self.retirement.is_empty()}
}
impl Drop for Apply{fn drop(&mut self){let empty=<Self as RetainedDiffApply<Projection,Diff>>::terminal_is_empty(self);assert!(std::thread::panicking()||empty,"fixture diff requires closure");if empty{unsafe{ManuallyDrop::drop(&mut self.messages);}}}}

fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn observe<T>(op:impl FnOnce()->T)->(T,(usize,usize)){let(result,born,released)=crate::test_allocation::observe_backing(op);(result,(born,released))}
pub(crate) fn source<T:RetireOwned+Sync+'static>(value:T)->semio_framework_value_clone_source_testing::FixtureSource<T>{semio_framework_value_clone_source_testing::FixtureSource::from_owner(value)}
pub(crate) fn close_source<T:RetireOwned+Sync+'static>(source:semio_framework_value_clone_source_testing::FixtureSource<T>){drop(source)}
const WORK:u64=1<<20;
fn preflight(owner:&mut RetainedDiffOwner<Projection,Diff>,diff:RetainedCloneRef<'_,Diff>,original:RetainedCloneRef<'_,Projection>,post:RetainedCloneRef<'_,Projection>,g:RetainedCloneGrant,receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->RetainedDiffPreflightStep{
 semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedDiffPreflightStep,OriginalRetirementFailure>(g,WORK,|answer|match answer{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply:Reply<'_,RetainedDiffPreflightStep>,recover|if recover{recover_preflight_retained_diff_into(owner,diff,original,post,128,WORK,effect,receiving,reply)}else{preflight_retained_diff_into(owner,diff,original,post,128,WORK,effect,receiving,reply)}).result.unwrap()
}
fn commit(owner:&mut RetainedDiffOwner<Projection,Diff>,diff:RetainedCloneRef<'_,Diff>,original:RetainedCloneRef<'_,Projection>,post:&mut Projection,g:RetainedCloneGrant)->Result<RetainedCloneStep,OriginalRetirementFailure>{semio_framework_value_clone_source_testing::drive::drive(g,WORK,|effect|RetainedWorkPoll::Complete(commit_retained_diff(owner,diff,original,post,effect))).result}
fn close(owner:&mut RetainedDiffOwner<Projection,Diff>){owner.begin_close();let mut turns=0;while !owner.terminal_is_empty(){turns+=1;assert!(turns<1000);let g=grant(owner.close_demand(4096).unwrap());let step=semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(g,WORK,|answer|match answer{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply:Reply<'_>,recover|if recover{owner.recover_close_into(4096,effect,reply)}else{owner.close_into(4096,effect,reply)}).result.unwrap();assert!(step.progress().fits(g));}}
fn drain<T:RetireOwned>(value:T){let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::new(value).map_err(|(error,_)|error).unwrap();while !owner.terminal_is_empty(){let g=grant(owner.next_demand(4096).unwrap());let work=owner.next_computational_work(4096).unwrap();semio_framework_value_clone_source_testing::drive::drive(g,work,|effect|owner.step(4096,effect)).result.unwrap();}}
fn messages(rows:Vec<MutationMessage>){drain(rows)}

/// 🧫️ Central decisions preserve the actual serialized diff and refuse fatal diagnostics.
#[test]
fn retained_central_diff_preserves_original_serialization_and_refuses_fatal_preflight(){
 let corpus:serde_json::Value=serde_json::from_str(fixture_text!("../../🔺️diff/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 for case in corpus.as_array().unwrap(){
  let original_diff=Diff{set:case["diff"]["set"].as_i64().unwrap(),refused:case["diff"]["refused"].as_bool().unwrap()};let diff=source(original_diff.clone());let before=source(Projection{value:case["before"].as_i64().unwrap(),untouched:vec![42;256]});let mut post=PostFixture::new(Projection{value:case["before"].as_i64().unwrap(),untouched:vec![42;256]});let pointer=post.untouched.as_ptr();let mut callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;let mut receiving=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(1<<24,&mut callback);
  let(mut owner,_)=begin_retained_diff::<Projection,Diff>(grant(retained_diff_birth_demand::<Projection,Diff>()),&mut None).unwrap().unwrap();assert!(owner.commit_demand(diff.borrow(),before.borrow(),&post,128).is_err());
  let mut turns=0;let admitted=loop{turns+=1;assert!(turns<1000);let g=grant(owner.preflight_demand(diff.borrow(),before.borrow(),post.borrow(),128,WORK).unwrap());assert_eq!(preflight(&mut owner,diff.borrow(),before.borrow(),post.borrow(),RetainedCloneGrant::default(),&mut receiving).progress(),Default::default());let step=preflight(&mut owner,diff.borrow(),before.borrow(),post.borrow(),g,&mut receiving);assert!(step.progress().fits(g));assert_eq!(post.value,case["before"].as_i64().unwrap());match step{RetainedDiffPreflightStep::Progress(_)=>{},RetainedDiffPreflightStep::Admitted(_,rows)=>{messages(rows);break true},RetainedDiffPreflightStep::Refused(_,rows)=>{assert_eq!(rows.len(),1);assert_eq!(rows[0].level,Severity::Fatal);messages(rows);break false}}};
  assert_eq!(admitted,case["admitted"].as_bool().unwrap());if admitted{let g=grant(owner.commit_demand(diff.borrow(),before.borrow(),post.mutable_read(),128).unwrap());assert_eq!(commit(&mut owner,diff.borrow(),before.borrow(),&mut post,RetainedCloneGrant::default()).unwrap().progress(),Default::default());let step=commit(&mut owner,diff.borrow(),before.borrow(),&mut post,g).unwrap();assert!(step.progress().fits(g));assert!(matches!(step,RetainedCloneStep::Complete(_)));}else{post.mutable_read();assert!(commit(&mut owner,diff.borrow(),before.borrow(),&mut post,RetainedCloneGrant::default()).is_err());}
  assert_eq!(post.value,case["expected"].as_i64().unwrap());assert_eq!(post.untouched.as_ptr(),pointer);assert_eq!(diff.borrow().get(),&original_diff);assert_eq!(semio_framework_value::ToValue::to_value(diff.borrow().get()),semio_framework_value::ToValue::to_value(&original_diff));close(&mut owner);let(_,heap)=observe(||drop(owner));assert_eq!(heap,(0,0));close_source(diff);close_source(before);
 }
}

/// 🛑️ Every central frontier closes its typed plan before original sources retire.
#[test]
fn retained_central_diff_cancellation_settles_staged_fields_and_original_sources(){
 for refused in [false,true]{for cancel in 0..28{let diff=source(Diff{set:2,refused});let before=source(Projection{value:1,untouched:vec![]});let mut post=PostFixture::new(Projection{value:1,untouched:vec![]});let(mut owner,_)=begin_retained_diff::<Projection,Diff>(grant(retained_diff_birth_demand::<Projection,Diff>()),&mut None).unwrap().unwrap();let mut callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;let mut receiving=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(1<<24,&mut callback);let mut admitted=false;
  for _ in 0..cancel{if admitted{let g=grant(owner.commit_demand(diff.borrow(),before.borrow(),post.mutable_read(),128).unwrap());commit(&mut owner,diff.borrow(),before.borrow(),&mut post,g).unwrap();break;}let g=grant(owner.preflight_demand(diff.borrow(),before.borrow(),post.borrow(),128,WORK).unwrap());match preflight(&mut owner,diff.borrow(),before.borrow(),post.borrow(),g,&mut receiving){RetainedDiffPreflightStep::Progress(_)=>{},RetainedDiffPreflightStep::Admitted(_,rows)=>{messages(rows);admitted=true},RetainedDiffPreflightStep::Refused(_,rows)=>{messages(rows);break}}}close(&mut owner);let(_,heap)=observe(||drop(owner));assert_eq!(heap,(0,0));close_source(diff);close_source(before);
 }}
}

/// 🪢️ Ordered fragments preserve every intermediate output and cancel at every declared frontier.
#[test]
fn ordered_retained_sequence_preserves_stable_outputs_and_closes_every_prefix(){
 let whole:serde_json::Value=serde_json::from_str(fixture_text!("../../🔺️diff/🪢️sequence/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();assert_eq!(whole["postCustody"],serde_json::json!(["original-read","mutable-handback","original-intermediate"]));let corpus=&whole["outputHandoff"];let limit=corpus["maximumTurns"].as_u64().unwrap()as usize;
 for row in corpus["cases"].as_array().unwrap(){for cut in corpus["cancelCuts"].as_array().unwrap(){let before=row["before"].as_i64().unwrap();let diffs=source(row["sets"].as_array().unwrap().iter().map(|value|Diff{set:value.as_i64().unwrap(),refused:false}).collect::<Vec<_>>());let original=source(Projection{value:before,untouched:vec![41;3]});let original_pointer=original.borrow().get().untouched.as_ptr();let mut post=PostFixture::new(Projection{value:before,untouched:vec![42;3]});let post_pointer=post.untouched.as_ptr();let mut sequence=RetainedDiffSequence::<Projection,Diff>::new();let mut callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;let mut receiving=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(1<<20,&mut callback);let mut ready=false;
  for _ in 0..(cut.as_u64().unwrap()as usize).min(limit){let d=sequence.preflight_demand(diffs.borrow(),original.borrow(),post.borrow(),4096,WORK).unwrap();let g=grant(d);let mut step=|g|semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedDiffPreflightAdvance,OriginalRetirementFailure>(g,WORK,|answer|match answer{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply:Reply<'_,RetainedDiffPreflightAdvance>,recover|if recover{sequence.recover_preflight_into(diffs.borrow(),original.borrow(),post.borrow(),4096,WORK,effect,&mut receiving,reply)}else{sequence.preflight_into(diffs.borrow(),original.borrow(),post.borrow(),4096,WORK,effect,&mut receiving,reply)}).result.unwrap();assert_eq!(step(RetainedCloneGrant{maximum_items:0,..g}).progress(),Default::default());drop(step);assert_eq!(sequence.preflight_demand(diffs.borrow(),original.borrow(),post.borrow(),4096,WORK).unwrap(),d);let result=semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedDiffPreflightAdvance,OriginalRetirementFailure>(g,WORK,|answer|match answer{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply:Reply<'_,RetainedDiffPreflightAdvance>,recover|if recover{sequence.recover_preflight_into(diffs.borrow(),original.borrow(),post.borrow(),4096,WORK,effect,&mut receiving,reply)}else{sequence.preflight_into(diffs.borrow(),original.borrow(),post.borrow(),4096,WORK,effect,&mut receiving,reply)}).result.unwrap();assert!(result.progress().fits(g));assert_eq!(post.value,before);assert_eq!(post.untouched.as_ptr(),post_pointer);assert_eq!(original.borrow().get().untouched.as_ptr(),original_pointer);if let RetainedDiffPreflightAdvance::Ready(_,admitted)=result{assert!(admitted);ready=true;break;}}
  if cut.as_u64().unwrap()as usize==limit{assert!(ready);let rows=sequence.take_messages();assert!(rows.is_empty());drop(rows);let g=grant(sequence.commit_demand(diffs.borrow(),original.borrow(),post.mutable_read(),4096).unwrap());let turn=semio_framework_value_clone_source_testing::drive::drive(g,WORK,|effect|RetainedWorkPoll::Complete(sequence.commit(diffs.borrow(),original.borrow(),&mut post,effect,semio_framework_mutation_diff::testing_apply_capability())));let result=turn.result.unwrap();assert!(matches!(result,RetainedCloneStep::Complete(_)));assert!(result.progress().fits(g));assert_eq!(post.value,row["expected"].as_i64().unwrap());}
  sequence.begin_close();for _ in 0..limit{if sequence.terminal_is_empty(){break;}let g=grant(sequence.close_demand(4096).unwrap());let result=semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(g,WORK,|answer|match answer{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply:Reply<'_>,recover|if recover{sequence.recover_close_into(4096,effect,reply)}else{sequence.close_into(4096,effect,reply)}).result.unwrap();assert!(result.progress().fits(g));}assert!(sequence.terminal_is_empty());let(_,heap)=observe(||drop(sequence));assert_eq!(heap,(0,0));close_source(diffs);close_source(original);drain(post.into_inner());
 }}
}

#[test]
fn mutation_message_severity_is_exposed_by_its_owner(){
 let _:fn(&MutationMessage)->&Severity=|message|&message.level;
}
