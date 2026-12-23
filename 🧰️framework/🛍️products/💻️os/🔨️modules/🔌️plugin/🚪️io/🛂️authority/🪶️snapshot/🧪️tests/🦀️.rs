//! 🧪️ The component's production snapshot authority lends Work and construction in both directions and keeps its owner when the grant is too small.
use super::*;
use crate::pure::{install_native_host,NativePureHost,OperationReturnAllocation};
use semio_framework_value::{DslValue,FromValue,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ToValue};
use semio_framework_value_ordered::ordered::OrderedMap;

struct Host;
impl NativePureHost for Host{
 fn log(&self,_:&str,_:&str){}
 fn now_ms(&self)->i64{0}
 fn operation_clock_us(&self,_:u64)->Option<u64>{Some(0)}
 fn actor_execution_clock_us(&self,_:u64)->Option<u64>{None}
 fn trace_span(&self,_:&str){}
 fn original_query_actor(&self,_:u32)->i32{-1}
 fn operation_begin(&self)->Result<u64,u32>{Ok(1<<30)}
 fn operation_progress(&self,_:u64,_:u64,_:u64)->u32{0}
 fn operation_allocation(&self,_:u64,_:u64,_:u64,_:u64)->u32{0}
 fn operation_reserve_return(&self,_:OperationReturnAllocation,_:u64)->u32{0}
 fn operation_finish(&self,_:u64)->u32{0}
 fn report_fault(&self,_:&[u8]){}
}

fn wide()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128}}
fn input(payload:Vec<u8>,grant:RetainedCloneGrant)->Option<sqlite_wire::SnapshotInput>{Some(sqlite_wire::SnapshotInput{dialect:"test@1".into(),encoding:"text".into(),payload,limits:sqlite_wire::SnapshotLimits::from(semio_framework_io_sqlite_snapshot::SqliteDatabaseLimits::default()),native:sqlite_wire::SnapshotGrant::from(grant)})}
fn demand()->RetirementDemand{RetirementDemand{capacity_bytes:4096,depth:1,..Default::default()}}
fn unit()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_depth:16,..Default::default()}}
fn rejected(error:ValueError)->sqlite_wire::SnapshotFileResult{sqlite_wire::SnapshotFileResult::Rejected(sqlite_wire::SnapshotRejection{kind:error.kind,message:error.message.to_string(),diagnostics:Vec::new()})}
fn done(bytes:Vec<u8>)->sqlite_wire::SnapshotFileResult{sqlite_wire::SnapshotFileResult::Done(sqlite_wire::SnapshotFile{bytes,diagnostics:Vec::new()})}
fn close(){
 for _ in 0..100_000{
  let status=snapshot_retirement(4096).unwrap();
  if status.terminal{return}
  let(_,_,cause)=snapshot_close(status.ticket,wide(),sqlite_wire::SnapshotCloseBudget{fuel:1<<30,deadline_us:u64::MAX,clock_binding:1}).unwrap();
  assert_eq!(cause,0);
 }
 panic!("snapshot ticket did not become terminal");
}
fn map()->OrderedMap<u32>{[("z".to_string(),1u32),("界".to_string(),2)].into_iter().collect()}

#[test]
fn production_snapshot_authority_encodes_then_decodes_with_work_and_construction(){
 let _host=install_native_host(std::rc::Rc::new(Host));
 let mut wire=input(Vec::new(),wide());
 let mut encoded=None;
 let outcome=with_snapshot_authority(&mut wire,IoNativeDirection::Encode,false,|_,run,_|{
  let result=(||->Result<(),ValueError>{
   let mut owner=run.snapshot_encode()?;let native=owner.native();
   native.construction_submitted()?;
   native.with_effect(unit(),1,|_,effect|effect.performed(1))?.ok_or_else(||ValueError::invariant("work refused"))??;
   let source=map();encoded=Some(source.to_value_controlled(native)?);source.retire_cold();Ok(())
  })();
  Ok(match result{Ok(())=>done(Vec::new()),Err(error)=>rejected(error)})
 }).unwrap().unwrap();
 assert!(matches!(outcome,sqlite_wire::SnapshotFileResult::Done(_)),"{outcome:?}");
 close();
 let value:DslValue=encoded.unwrap();
 let mut wire=input(Vec::new(),wide());
 let outcome=with_snapshot_authority(&mut wire,IoNativeDirection::Decode,false,|_,run,_|{
  let result=(||->Result<(),ValueError>{
   let mut owner=run.snapshot_decode()?;let native=owner.native();
   native.receive_construction_step(demand(),|_,_|RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}).result.map_err(|failure|failure.primary.or(failure.receipt_refusal).unwrap_or_else(||ValueError::invariant("construction refused")))?;
   native.with_effect(unit(),1,|_,effect|effect.performed(1))?.ok_or_else(||ValueError::invariant("work refused"))??;
   let decoded=OrderedMap::<u32>::from_value_controlled(&value,native)?;
   let expected=map();assert_eq!(decoded,expected);decoded.retire_cold();expected.retire_cold();Ok(())
  })();
  Ok(match result{Ok(())=>done(Vec::new()),Err(error)=>rejected(error)})
 }).unwrap().unwrap();
 assert!(matches!(outcome,sqlite_wire::SnapshotFileResult::Done(_)),"{outcome:?}");
 close();
}

#[test]
fn production_snapshot_authority_refuses_a_too_small_grant_and_keeps_its_owner(){
 let _host=install_native_host(std::rc::Rc::new(Host));
 let grant=RetainedCloneGrant{maximum_capacity_bytes:size_of::<SnapshotOperation>()+64,..wide()};
 let mut wire=input(vec![7;8],grant);
 let outcome=with_snapshot_authority(&mut wire,IoNativeDirection::Decode,false,|_,run,_|{
  let result=run.snapshot_decode().and_then(|mut owner|owner.native().receive_construction_step(demand(),|_,_|panic!("an unadmitted construction must not run")).result.map_err(|failure|failure.primary.or(failure.receipt_refusal).unwrap_or_else(||ValueError::invariant("construction refused"))).map(drop));
  Ok(match result{Ok(())=>done(Vec::new()),Err(error)=>rejected(error)})
 }).unwrap().unwrap();
 let sqlite_wire::SnapshotFileResult::Rejected(rejection)=outcome else{panic!("expected a refusal, got {outcome:?}")};
 assert_eq!(rejection.kind,ValueRefusalKind::OwnershipLimit);
 assert!(!snapshot_retirement(4096).unwrap().terminal);
 close();
}
