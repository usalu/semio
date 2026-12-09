//! 🏦️ Projection turns run under one real original action over the thread's finite Source bank.
use crate::retained_clone::{OriginalEffectReply,OriginalEffectReplyComplete,RetainedCloneRef,RetainedCloneSource,RetainedCloneStep};
use crate::retirement::{RetireOwned,RetirementCursor,RetirementStep,controlled::ControlledRetirement};
use crate::shared_issuance::{SealedShared,SharedIssuer};
use crate::snapshot_projection::{ProjectionField,ProjectionOutput,SnapshotProjection,SnapshotProjectionCursor};
use crate::{OriginalRetirementFailure,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_framework_value_clone_source_testing::{admit_owned,drive::{drive,drive_reply,with_bank}};
use semio_framework_value_control_contract::RetainedWorkPoll;

pub const CPU:u64=1<<20;
pub const BODY:usize=4096;
pub const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<25,maximum_depth:256};
type Failure=OriginalRetirementFailure;
type Heap=(usize,usize);
type Advanced=(RetainedWorkOutcome<RetainedCloneStep,Failure>,Heap);
type Taken<O>=(RetainedWorkOutcome<Option<(O,RetainedCloneProgress)>,ValueError>,Heap);

/// 🪙️ Issues the one-item grant that exactly covers a quoted demand.
pub fn funded(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
/// 🚫️ Lists every single-currency denial of a funded grant that the quoted demand actually spends.
pub fn denials(g:RetainedCloneGrant,d:RetirementDemand)->impl Iterator<Item=RetainedCloneGrant>{[Some(RetainedCloneGrant{maximum_items:0,..g}),(d.copy_bytes>0).then_some(RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes.saturating_sub(1),..g}),(d.capacity_bytes>0).then_some(RetainedCloneGrant{maximum_capacity_bytes:d.capacity_bytes.saturating_sub(1),..g}),(d.release_bytes>0).then_some(RetainedCloneGrant{maximum_release_bytes:d.release_bytes.saturating_sub(1),..g}),(d.depth>0).then_some(RetainedCloneGrant{maximum_depth:d.depth.saturating_sub(1),..g})].into_iter().flatten()}
fn heap_of(p:RetainedCloneProgress)->Heap{(p.retained_capacity_bytes,p.released_bytes)}
fn failure_progress(r:&Result<RetainedCloneStep,Failure>)->RetainedCloneProgress{r.as_ref().map_or_else(Failure::retained_progress,|step|step.progress())}
fn value_progress(r:&Result<RetainedCloneStep,ValueError>)->RetainedCloneProgress{r.as_ref().map_or_else(ValueError::retained_progress,|step|step.progress())}
fn advanced(outcome:RetainedWorkOutcome<RetainedCloneStep,Failure>)->Advanced{let heap=heap_of(failure_progress(&outcome.result));(outcome,heap)}
fn taken<O>(outcome:RetainedWorkOutcome<RetainedCloneStep,ValueError>,output:Option<O>)->Taken<O>{let heap=heap_of(value_progress(&outcome.result));(RetainedWorkOutcome{result:outcome.result.map(|step|output.map(|value|(value,step.progress()))),work:outcome.work},heap)}

/// 🧵️ Runs one synchronous operation under the thread's real original action and reports its work.
pub fn with_effect<R>(grant:RetainedCloneGrant,maximum:u64,actual:&mut Option<usize>,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->(R,u128){
 let mut output=None;
 let(poll,marker)=with_bank(|bank|{let outcome=bank.run(grant,maximum,|effect|{let boundary=effect.performed_boundary();output=Some(operation(effect));let work=effect.performed_since(boundary).unwrap();RetainedWorkPoll::Complete(RetainedWorkOutcome::<(),ValueError>{result:Ok(()),work})});assert_ne!(bank.take_admitted(),Some(false));outcome});
 let RetainedWorkPoll::Complete(turn)=poll else{panic!("synchronous original action stayed pending")};*actual=marker;turn.result.unwrap();(output.take().unwrap(),turn.work)
}
/// 🏛️ Publishes one value as the original shared allocation under its actual funded effect.
pub fn shared<T:RetireOwned+Send+Sync>(value:T)->SealedShared<T>{
 let mut input=Some(value);let mut output=None;let grant=funded(SealedShared::<T>::source_admission_demand().unwrap());let mut actual=None;
 let(turn,_)=with_effect(grant,CPU,&mut actual,|effect|SealedShared::admit_from(&mut input,SharedIssuer::owned(),&mut output,effect));
 let progress=turn.result.unwrap().progress();assert!(progress.fits(grant));assert_eq!(actual.unwrap_or(0),progress.retained_capacity_bytes);assert!(input.is_none());output.expect("original shared admission")
}
/// 🌱️ Admits one value as an original Source through the real projection protocol.
pub fn source<T:RetireOwned+Sync+'static>(value:T)->RetainedCloneSource<T>{with_bank(|bank|match admit_owned(bank,value,(),STOCK).result{Ok((source,_))=>source,Err(_)=>panic!("original Source admission refused")})}
/// ♻️ Drains one owner through its controlled retirement under real original actions.
pub fn drain<T:RetireOwned>(value:T){
 let mut owner=ControlledRetirement::new(value).map_err(|(error,_)|error).unwrap();
 for _ in 0..100_000{if owner.terminal_is_empty(){return}let d=owner.next_demand(BODY).unwrap();let g=funded(d);let step=drive(g,CPU,|effect|owner.step(BODY,effect)).result.unwrap();assert!(step.progress().fits(g));}
 panic!("original owner did not close");
}
/// ♻️ Closes one original Source through its own funded close steps.
pub fn close_source<T:RetireOwned+Sync+'static>(source:&mut RetainedCloneSource<T>){
 for _ in 0..100_000{if source.terminal_is_empty(){return}let d=source.next_close_demand(BODY).unwrap();assert_eq!(source.next_close_demand(BODY).unwrap(),d);let g=funded(d);let units=source.next_close_work_demand(BODY).unwrap().max(1);let step=drive(g,units,|effect|source.close_step(BODY,effect)).result.unwrap();assert!(step.progress().fits(g));}
 panic!("original Source did not close");
}

type Reply<'r,E>=OriginalEffectReply<'r,RetainedCloneStep,E>;
type Done<'r,E>=Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,E>,ValueError>;

/// 🎟️ Drives the cursor turns of a projection cursor to their recorded replies.
pub mod cursor{
 use super::*;
 /// 🪜️ Runs one original-bound advance turn.
 pub fn advance<S:SnapshotProjection,C:SnapshotProjectionCursor<S>>(cursor:&mut C,original:RetainedCloneRef<'_,S>,body:usize,maximum:u64,grant:RetainedCloneGrant)->Advanced{advanced(drive_reply(grant,maximum,failure_progress,|effect,reply:Reply<'_,Failure>,recover|->Done<'_,Failure>{if recover{cursor.recover_advance_into(original,body,maximum,effect,reply)}else{cursor.advance_into(original,body,maximum,effect,reply)}}))}
 /// 📤️ Runs one owner-transfer turn.
 pub fn take<S:SnapshotProjection,C:SnapshotProjectionCursor<S>>(cursor:&mut C,grant:RetainedCloneGrant)->Taken<S::Output>{let mut output=None;let outcome=drive_reply(grant,CPU,value_progress,|effect,reply:Reply<'_,ValueError>,recover|->Done<'_,ValueError>{if recover{cursor.recover_take_into(&mut output,effect,reply)}else{cursor.take_into(&mut output,effect,reply)}});taken(outcome,output)}
 /// 🚦️ Runs the close-start turn.
 pub fn begin_close<S:SnapshotProjection,C:SnapshotProjectionCursor<S>>(cursor:&mut C,grant:RetainedCloneGrant)->Advanced{advanced(drive_reply(grant,CPU,failure_progress,|effect,reply:Reply<'_,Failure>,recover|->Done<'_,Failure>{if recover{cursor.recover_begin_close_into(effect,reply)}else{cursor.begin_close_into(effect,reply)}}))}
 /// ♻️ Runs one close turn.
 pub fn close_step<S:SnapshotProjection,C:SnapshotProjectionCursor<S>>(cursor:&mut C,body:usize,grant:RetainedCloneGrant)->Advanced{advanced(drive_reply(grant,CPU,failure_progress,|effect,reply:Reply<'_,Failure>,recover|->Done<'_,Failure>{if recover{cursor.recover_close_into(body,effect,reply)}else{cursor.close_into(body,effect,reply)}}))}
 /// 🧮️ Quotes then runs the close-start turn under its exact funding.
 pub fn begin_close_quoted<S:SnapshotProjection,C:SnapshotProjectionCursor<S>>(cursor:&mut C)->Advanced{let d=cursor.begin_close_demand().unwrap();begin_close(cursor,funded(d))}
}
/// 🧺️ Drives the field turns of one lazy projection field to their recorded replies.
pub mod field{
 use super::*;
 pub fn advance<S:SnapshotProjection>(field:&mut ProjectionField<S>,original:RetainedCloneRef<'_,S>,body:usize,maximum:u64,grant:RetainedCloneGrant)->Advanced{advanced(drive_reply(grant,maximum,failure_progress,|effect,reply:Reply<'_,Failure>,recover|->Done<'_,Failure>{if recover{field.recover_advance_into(original,body,maximum,effect,reply)}else{field.advance_into(original,body,maximum,effect,reply)}}))}
 pub fn take_output<S:SnapshotProjection>(field:&mut ProjectionField<S>,grant:RetainedCloneGrant)->Taken<S::Output>{let mut output=None;let outcome=drive_reply(grant,CPU,value_progress,|effect,reply:Reply<'_,ValueError>,recover|->Done<'_,ValueError>{if recover{field.recover_take_output_into(&mut output,effect,reply)}else{field.take_output_into(&mut output,effect,reply)}});taken(outcome,output)}
 pub fn begin_close<S:SnapshotProjection>(field:&mut ProjectionField<S>,grant:RetainedCloneGrant)->Advanced{advanced(drive_reply(grant,CPU,failure_progress,|effect,reply:Reply<'_,Failure>,recover|->Done<'_,Failure>{if recover{field.recover_begin_close_into(effect,reply)}else{field.begin_close_into(effect,reply)}}))}
 pub fn close_all<S:SnapshotProjection>(field:&mut ProjectionField<S>){for _ in 0..100_000{if field.terminal_is_empty(){return}let g=funded(field.close_demands(BODY).unwrap());let step=close_step(field,BODY,g).0.result.unwrap();assert!(step.progress().fits(g));}panic!("projection field did not close");}
 pub fn begin_close_quoted<S:SnapshotProjection>(field:&mut ProjectionField<S>)->Advanced{let d=field.begin_close_demand().unwrap();begin_close(field,funded(d))}
 pub fn close_step<S:SnapshotProjection>(field:&mut ProjectionField<S>,body:usize,grant:RetainedCloneGrant)->Advanced{advanced(drive_reply(grant,CPU,failure_progress,|effect,reply:Reply<'_,Failure>,recover|->Done<'_,Failure>{if recover{field.recover_close_into(body,effect,reply)}else{field.close_into(body,effect,reply)}}))}
}
/// 📍️ Places one projection output under its recorded reply and reports the physical heap.
pub fn place<T,O:ProjectionOutput<T>>(input:&mut Option<O>,target:&mut std::mem::MaybeUninit<T>,grant:RetainedCloneGrant)->(RetainedWorkOutcome<RetainedCloneStep,ValueError>,Heap){let outcome=drive_reply(grant,CPU,value_progress,|effect,reply:Reply<'_,ValueError>,recover|->Done<'_,ValueError>{if recover{Err(ValueError::literal(crate::ValueRefusalKind::InvariantViolated,"placement has no recovery"))}else{O::place_into(input,target,effect,reply)}});let heap=heap_of(value_progress(&outcome.result));(outcome,heap)}
/// 🔬️ Runs one operation under a real original action and observes only its own physical heap.
pub fn observed<R>(grant:RetainedCloneGrant,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->(R,Heap){with_effect(grant,CPU,&mut None,|effect|crate::observe_retirement_allocations(||operation(effect))).0}
fn step_progress(step:&RetirementStep)->RetainedCloneProgress{match step{RetirementStep::Progress(p,_)|RetirementStep::ChildProgress(_,p,_)=>*p,RetirementStep::Failure(failure,_)=>failure.retained_progress(),_=>Default::default()}}
/// 🪜️ Runs one close turn of an erased retirement cursor and reports its physical heap.
pub fn cursor_close(cursor:&mut dyn RetirementCursor,grant:RetainedCloneGrant)->(RetirementStep,Heap){
 let turn=drive_reply(grant,CPU,|reply:&Result<RetirementStep,Failure>|reply.as_ref().map_or_else(Failure::retained_progress,step_progress),|effect,reply:OriginalEffectReply<'_,RetirementStep,Failure>,recover|->Result<OriginalEffectReplyComplete<'_,RetirementStep,Failure>,ValueError>{if recover{cursor.recover_close_into(BODY,effect,reply)}else{cursor.close_into(BODY,effect,reply)}});
 let step=turn.result.unwrap_or_else(|failure|RetirementStep::Failure(failure,0));let heap=heap_of(step_progress(&step));(step,heap)
}
/// 🧾️ Runs one advance turn but reports the raw receipt next to the clamped one the funded host would post, so an overstated receipt is observable.
pub fn advance_receipt<S:SnapshotProjection,C:SnapshotProjectionCursor<S>>(cursor:&mut C,original:RetainedCloneRef<'_,S>,body:usize,maximum:u64,grant:RetainedCloneGrant)->(RetainedWorkOutcome<RetainedCloneStep,Failure>,RetainedCloneProgress){let raw=std::cell::Cell::new(RetainedCloneProgress::default());let outcome=drive_reply(grant,maximum,|r:&Result<RetainedCloneStep,Failure>|{let p=failure_progress(r);raw.set(p);if p.fits(grant){p}else{Default::default()}},|effect,reply:Reply<'_,Failure>,recover|->Done<'_,Failure>{if recover{cursor.recover_advance_into(original,body,maximum,effect,reply)}else{cursor.advance_into(original,body,maximum,effect,reply)}});(outcome,raw.get())}
/// 🏦️ Loans one item with the given copy allowance and every other currency from the finite stock.
pub fn loan(copy:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,..STOCK}}
