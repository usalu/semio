use super::*;
use crate::effect::{self,CPU,BODY,funded,loan,cursor as drive};
use crate::retained_clone::{OriginalEffectReply,OriginalEffectReplyComplete,RetainedCloneRef,RetainedCloneStep};
use crate::{OriginalRetirementFailure,RetainedAllocationEffect,RetainedCloneProgress};
#[test]
fn genuine_scalar_projection_preserves_binding_copy_and_take_work_under_one_bank(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 let expected=|key:&str|u128::from(law["expected"][key].as_u64().unwrap());
 let value=law["value"].as_u64().unwrap();let oracle=std::sync::Arc::new(value);
 let mut source=crate::projection_test_source(value);
 assert_eq!(u128::from(u64::projection_birth_work_demand().unwrap()),expected("birthCpu"));
 let mut cursor=u64::projection_seed();assert!(std::mem::size_of::<Option<<u64 as SnapshotProjection>::Projection>>()<=u64::projection_birth_demand().copy_bytes);
 for key in ["bindingCpu","rootCpu","captureCpu"]{
  let d=cursor.demands(source.borrow(),BODY,CPU).unwrap();let g=funded(d);
  let(turn,_)=drive::advance(&mut cursor,source.borrow(),BODY,CPU,RetainedCloneGrant{maximum_items:0,..g});assert_eq!(turn.work,expected("deniedCpu"));assert_eq!(turn.result.unwrap().progress(),Default::default());
  let quoted=cursor.advance_work_demand(source.borrow(),BODY,CPU).unwrap();let(turn,_)=drive::advance(&mut cursor,source.borrow(),BODY,CPU,g);assert!(u128::from(quoted)>=turn.work);assert_eq!(turn.work,expected(key));assert!(turn.result.unwrap().progress().fits(g));
 }
 assert!(cursor.ready());let d=cursor.take_demand().unwrap();let g=funded(d);let quoted=cursor.take_work_demand().unwrap();let(turn,_)=drive::take(&mut cursor,g);assert_eq!(u128::from(quoted),turn.work);assert_eq!(turn.work,expected("takeCpu"));let(output,p)=turn.result.unwrap().unwrap();assert_eq!(output,*oracle);assert!(p.fits(g));
 let quoted=cursor.begin_close_work_demand().unwrap();assert_eq!(u128::from(quoted),expected("closeStartCpu"));let(turn,_)=drive::begin_close_quoted(&mut cursor);assert_eq!(turn.work,u128::from(quoted));turn.result.unwrap();let(repeated,_)=drive::begin_close(&mut cursor,Default::default());assert_eq!(repeated.work,expected("repeatedCloseStartCpu"));repeated.result.unwrap();
 for _ in 0..law["maximumTurns"].as_u64().unwrap(){
  if cursor.terminal_is_empty(){break}
  let d=cursor.close_demands(BODY).unwrap();let g=funded(d);let quoted=cursor.close_work_demand(BODY).unwrap();let(turn,_)=drive::close_step(&mut cursor,BODY,g);assert_eq!(u128::from(quoted),turn.work);assert!(turn.result.unwrap().progress().fits(g));
 }
 assert!(cursor.terminal_is_empty());let(turn,_)=drive::close_step(&mut cursor,BODY,Default::default());assert_eq!(turn.work,expected("cachedCpu"));turn.result.unwrap();
 effect::close_source(&mut source);assert!(source.terminal_is_empty());
}

#[derive(crate::RetireOwned)]
#[value(crate="crate")]
struct RefusingProjectionSource(u8);
struct RefusingProjectionCursor{closing:bool}
type Reply<'r>=OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>;
type Done<'r>=Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>;
unsafe impl SnapshotProjection for RefusingProjectionSource{
 type Output=Self;type Projection=RefusingProjectionCursor;
 fn projection_birth_demand()->RetirementDemand{RetirementDemand{depth:1,..Default::default()}}
 fn projection_birth_work_demand()->Result<u64,ValueError>{Ok(1)}
 fn projection_seed()->RefusingProjectionCursor{RefusingProjectionCursor{closing:false}}
}
impl SnapshotProjectionCursor<RefusingProjectionSource> for RefusingProjectionCursor{
 fn demands(&self,_:RetainedCloneRef<'_,RefusingProjectionSource>,_:usize,max_work:u64)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:usize::from(max_work>0),..Default::default()})}
 fn advance_work_demand(&self,_:RetainedCloneRef<'_,RefusingProjectionSource>,_:usize,max_work:u64)->Result<u64,ValueError>{Ok(u64::from(max_work>0))}
 fn advance_into<'r>(&mut self,_:RetainedCloneRef<'_,RefusingProjectionSource>,_:usize,max_work:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Done<'r>{
  let grant=effect.grant();if max_work==0||grant.maximum_items==0||grant.maximum_depth==0{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}
  if !effect.performed(1)?{return Err(ValueError::invariant("fixture work refused"))}
  let primary=ValueError::literal(ValueRefusalKind::InvalidValue,"actual projection source");let receipt=ValueError::literal(ValueRefusalKind::OwnershipLimit,"actual projection receipt");
  Ok(reply.complete(Err(crate::OriginalRetirementFailure::from_primary_and_receipt(primary,receipt).with_retained_progress(RetainedCloneProgress{copied_items:1,..Default::default()}))))
 }
 fn recover_advance_into<'r>(&mut self,_:RetainedCloneRef<'_,RefusingProjectionSource>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>)->Done<'r>{Err(ValueError::invariant("fixture advance has no unrecorded callback"))}
 fn ready(&self)->bool{false}
 fn take_demand(&self)->Result<RetirementDemand,ValueError>{Err(ValueError::invariant("fixture output absent"))}
 fn take_work_demand(&self)->Result<u64,ValueError>{Err(ValueError::invariant("fixture output absent"))}
 fn take_into<'r>(&mut self,_:&mut Option<RefusingProjectionSource>,_:&mut RetainedAllocationEffect<'_>,_:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{Err(ValueError::invariant("fixture output absent"))}
 fn recover_take_into<'r>(&mut self,_:&mut Option<RefusingProjectionSource>,_:&mut RetainedAllocationEffect<'_>,_:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{Err(ValueError::invariant("fixture output absent"))}
 fn close_started(&self)->bool{self.closing}
 fn begin_close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(Default::default())}
 fn begin_close_work_demand(&self)->Result<u64,ValueError>{Ok(0)}
 fn begin_close_into<'r>(&mut self,_:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Done<'r>{self.closing=true;Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
 fn recover_begin_close_into<'r>(&mut self,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>)->Done<'r>{Err(ValueError::invariant("fixture close start has no unrecorded callback"))}
 fn close_demands(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(Default::default())}
 fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(0)}
 fn close_into<'r>(&mut self,_:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>)->Done<'r>{let _=effect.grant();Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
 fn recover_close_into<'r>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>)->Done<'r>{Err(ValueError::invariant("fixture close has no unrecorded callback"))}
 fn requires_original_birth(&self)->bool{false}
 fn close_original_birth_step(&mut self,_:&mut crate::retained_clone::OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->crate::OriginalRetirementPoll{crate::OriginalRetirementPoll::Complete(crate::RetainedWorkOutcome{result:Err(ValueError::invariant("fixture has no original birth").into()),work:0})}
 fn requires_original_control(&self)->bool{false}
 fn close_original_into<'r>(&mut self,_:&mut crate::retained_clone::OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>)->Done<'r>{Err(ValueError::invariant("fixture has no original control"))}
 fn recover_close_original_into<'r>(&mut self,_:&mut crate::retained_clone::OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>)->Done<'r>{Err(ValueError::invariant("fixture has no original control"))}
 fn terminal_is_empty(&self)->bool{self.closing}
 fn native_terminal_release(&self)->Option<crate::retained_clone::RetainedCursorRelease<Self>>{if !self.terminal_is_empty(){return None}Some(unsafe{crate::retained_clone::RetainedCursorRelease::native(|owner:&Self|owner.terminal_is_empty())})}
}
#[test]
fn original_projection_forwards_the_real_child_work_and_independent_refusals(){
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64};let mut source=crate::projection_test_source(RefusingProjectionSource(7));let mut field=ProjectionField::<RefusingProjectionSource>::default();
 let(born,_)=effect::field::advance(&mut field,source.borrow(),4096,1_000_000,grant);assert_eq!(born.work,1);born.result.unwrap();
 let(denied,_)=effect::field::advance(&mut field,source.borrow(),4096,1_000_000,RetainedCloneGrant{maximum_items:0,..grant});assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),Default::default());
 let mut works=Vec::new();let failure=loop{let(turn,_)=effect::field::advance(&mut field,source.borrow(),4096,1_000_000,grant);works.push(turn.work);match turn.result{Ok(_)=>assert!(works.len()<8),Err(failure)=>break failure}};assert_eq!(works,[3,2,1]);assert_eq!(failure.primary().unwrap().message,"actual projection source");assert_eq!(failure.receipt_refusal().unwrap().message,"actual projection receipt");assert_eq!(failure.retained_progress().copied_items,1);
 effect::drain(failure);effect::field::begin_close_quoted(&mut field).0.result.unwrap();while !field.terminal_is_empty(){effect::field::close_step(&mut field,BODY,grant).0.result.unwrap();}effect::close_source(&mut source);
}

#[derive(crate::RetireOwned,crate::SnapshotProjection)]
#[value(crate="crate")]
struct BoundedProjectionRecord{text:String,values:Vec<String>}
#[test]
fn derived_projection_respects_selected_work_and_retires_every_real_prefix(){
 let law:serde_json::Value=serde_json::from_str(include_str!("bounded/🔣️.json")).unwrap();
 for maximum in law["limits"].as_array().unwrap(){for cut in law["cancellationTurns"].as_array().unwrap().iter().map(|v|Some(v.as_u64().unwrap()as usize)).chain(std::iter::once(None)){
  let maximum=maximum.as_u64().unwrap();let value=BoundedProjectionRecord{text:law["record"]["text"].as_str().unwrap().to_owned(),values:law["record"]["values"].as_array().unwrap().iter().map(|v|v.as_str().unwrap().to_owned()).collect()};
  let mut source=crate::projection_test_source(value);let pointer=source.borrow().get().text.as_ptr();
  let mut cursor=BoundedProjectionRecord::projection_seed();assert!(std::mem::size_of::<Option<<BoundedProjectionRecord as SnapshotProjection>::Projection>>()<=BoundedProjectionRecord::projection_birth_demand().copy_bytes&&BoundedProjectionRecord::projection_birth_work_demand().unwrap()>0);
  let mut attempts=0;while !cursor.ready()&&cut.is_none_or(|cut|attempts<cut){
   assert!(attempts<10000);let q=cursor.advance_work_demand(source.borrow(),4096,maximum).unwrap();let stalled=q==0||q>maximum;let d=cursor.demands(source.borrow(),4096,maximum).unwrap();let g=loan(4096);
   if !stalled{assert!(crate::retained_clone::retained_clone_grant_admits(g,d));}
   let(turn,heap)=drive::advance(&mut cursor,source.borrow(),4096,maximum,g);assert!(turn.work<=u128::from(maximum));if !stalled{assert!(turn.work<=u128::from(q));}let p=turn.result.unwrap().progress();assert_eq!(source.borrow().get().text.as_ptr(),pointer);assert_eq!(source.borrow().get().text,law["record"]["text"].as_str().unwrap());
   if stalled{assert_eq!(turn.work,0);assert_eq!(p,Default::default());assert_eq!(heap,(0,0));break}attempts+=1;
  }
  if cursor.ready()&&cut.is_none(){let g=loan(65536);assert!(crate::retained_clone::retained_clone_grant_admits(g,cursor.take_demand().unwrap()));let(turn,_)=drive::take(&mut cursor,g);let(output,_)=turn.result.unwrap().unwrap();assert_eq!(serde_json::json!({"text":output.text,"values":output.values}),law["record"]);effect::drain(output);}
  drive::begin_close_quoted(&mut cursor).0.result.unwrap();
  for _ in 0..10000{if cursor.terminal_is_empty(){break}let d=cursor.close_demands(65536).unwrap();let q=cursor.close_work_demand(65536).unwrap();let g=loan(65536);assert!(crate::retained_clone::retained_clone_grant_admits(g,d));let(turn,_)=drive::close_step(&mut cursor,65536,g);assert!(turn.work<=u128::from(q));turn.result.unwrap();}
  assert!(cursor.terminal_is_empty());assert_eq!(crate::observe_retirement_allocations(||drop(cursor)).1,(0,0));
  effect::close_source(&mut source);assert!(source.terminal_is_empty());
 }}
}
