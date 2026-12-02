//! 🧪️ The original Source retains a lower result and its independent post refusal.
use super::*;

#[test]
fn producer_receipt_refusal_preserves_both_known_physical_extents() {
 fn progress(value:&serde_json::Value)->directory::__value::RetainedCloneProgress{
  let axis=|index:usize|usize::try_from(value[index].as_u64().unwrap()).unwrap();
  directory::__value::RetainedCloneProgress{copied_items:axis(0),copied_bytes:axis(1),retained_capacity_bytes:axis(2),released_bytes:axis(3)}
 }
 let fixture:Vec<serde_json::Value>=serde_json::from_str(include_str!("🔣️producer-receipt.json")).unwrap();
 for case in fixture{
  let declared=(!case["declared"].is_null()).then(||progress(&case["declared"]));
  let posted=producer_receipt(declared,progress(&case["observed"]));
  assert_eq!(posted.is_err(),case["refused"].as_bool().unwrap());
  assert_eq!(posted.unwrap_or_else(|error|error.retained_progress()),progress(&case["retained"]));
 }
}

#[test]
fn deployment_budget_matches_the_authored_contract() {
 let source=include_str!("🔣️budget.json");
 let schema:serde_json::Value=serde_json::from_str(include_str!("../🧬️budget.json")).unwrap();
 let budget:serde_json::Value=serde_json::from_str(source).unwrap();
 let configured=GisMapDurableSourcePolicyV1::configured(Some(source)).unwrap().unwrap();
 assert_eq!(configured.turn_work,budget["turnWork"].as_u64().unwrap());
 assert_eq!(configured.stock.maximum_release_bytes as u64,budget["maximumReleaseBytes"].as_u64().unwrap());
 assert_eq!(configured.admit(37).unwrap().deadline_us,37_000);
 assert!(GisMapDurableSourcePolicyV1::configured(None).unwrap().is_none());
 for name in schema["required"].as_array().unwrap().iter().map(|name|name.as_str().unwrap()) {
  let mut missing=budget.clone();
  missing.as_object_mut().unwrap().remove(name);
  assert!(GisMapDurableSourcePolicyV1::configured(Some(&missing.to_string())).is_err(),"missing {name}");
  let mut insufficient=budget.clone();
  insufficient[name]=serde_json::json!(schema["properties"][name]["minimum"].as_u64().unwrap()-1);
  assert!(GisMapDurableSourcePolicyV1::configured(Some(&insufficient.to_string())).is_err(),"insufficient {name}");
 }
 let mut foreign=budget.clone();
 foreign["retirementWork"]=serde_json::json!(1);
 assert!(GisMapDurableSourcePolicyV1::configured(Some(&foreign.to_string())).is_err());
 let duplicate=source.replacen('{',"{\"turnWork\":32,",1);
 assert!(GisMapDurableSourcePolicyV1::configured(Some(&duplicate)).is_err());
 let mut oversized=budget;
 oversized["maximumCapacityBytes"]=serde_json::json!(1);
 assert!(GisMapDurableSourcePolicyV1::configured(Some(&oversized.to_string())).is_err());
}

#[test]
fn receipt_refusal_retains_the_exact_result_until_explicit_handoff_and_close() {
 let stock=RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};
 let policy=GisMapDurableSourcePolicyV1::new(stock,1_000_000,4096,100_000,1_000_000,1<<20).unwrap();
 let permit=policy.admit(1000).unwrap();
 let operation=semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(),semio_framework_job::RevisionId(0),semio_framework_job::Generation(1),0);
 let mut turn=GisMapDurableSourceTurnV1::<u64,ValueError>::new(permit,operation,||Some(1)).unwrap();
 for _ in 0..4096 {
  if turn.advance(|_,grant|{let mut incorrect=grant;incorrect.maximum_depth=0;OriginalNativeDecodeIssued{value:Ok(37),grant:incorrect,progress:Default::default(),work:0}}).unwrap(){break;}
 }
 let mut invoked=false;
 let blocked=!turn.advance(|_,grant|{invoked=true;OriginalNativeDecodeIssued{value:Ok(99),grant,progress:Default::default(),work:0}}).unwrap()&&!invoked;
 assert!(turn.take_accepted().is_none());
 let mut rejected=turn.take_refused().expect("actual Source refusal remains owned");
 let actual_result=rejected.take_value().expect("original lower result").unwrap();
 let failure=rejected.take_source_refusal();
 let source_refusal=failure.is_some();
 drop(rejected.take_outcome());
 assert!(rejected.take_turn_failure().is_none());
 drop(rejected);
 assert!(!turn.advance(|_,_|panic!("a receiving refusal cannot reopen business turns")).unwrap());
 if let Some(failure)=failure{
  let mut owner=directory::__value::retirement::controlled::ControlledRetirement::retain(failure);
  for _ in 0..4096{if turn.retire_refusal_step(&mut owner).unwrap(){break;}}
  assert!(owner.terminal_is_empty());
 }
 let mut closed=false;
 for _ in 0..4096 {if turn.close_step().unwrap(){closed=true;break;}}
 let actual=serde_json::json!({"blockedUntilHandoff":blocked,"originalResult":actual_result,"sourceRefusal":source_refusal,"closed":closed});
 let expected:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 assert_eq!(actual,expected);
}

#[test]
fn expired_abandoned_request_keeps_the_accepted_result_until_handoff() {
 use std::sync::atomic::{AtomicU64,Ordering};
 static NOW:AtomicU64=AtomicU64::new(1);
 fn now()->Option<u64>{Some(NOW.load(Ordering::SeqCst))}
 NOW.store(1,Ordering::SeqCst);
 let stock=RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};
 let permit=GisMapDurableSourcePolicyV1::new(stock,1_000_000,4096,100_000,1_000_000,1<<20).unwrap().admit(1000).unwrap();
 let operation=semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(),semio_framework_job::RevisionId(0),semio_framework_job::Generation(1),0);
 let mut turn=GisMapDurableSourceTurnV1::<u64,ValueError>::new(permit,operation,now).unwrap();
 assert!((0..4096).any(|_|turn.admit_step()==GisMapDurableSourceAdmissionV1::Ready),"original decoder custody was not admitted");
 assert!(turn.advance(|_,grant|OriginalNativeDecodeIssued{value:Ok(41),grant,progress:Default::default(),work:0}).unwrap());
 NOW.store(1_000_001,Ordering::SeqCst);
 turn.cancel().unwrap();
 assert!(turn.close_admission_step().is_err());
 assert!(turn.close_step().is_err());
 assert!(!turn.advance_retirement(|_,_|panic!("the previous result still owns the handoff")).unwrap());
 assert_eq!(turn.take_accepted().unwrap().unwrap(),41);
 assert!(!turn.advance(|_,grant|OriginalNativeDecodeIssued{value:Ok(42),grant,progress:Default::default(),work:0}).unwrap());
 let mut released=false;
 for _ in 0..4096 {
  if turn.advance_retirement(|control,grant|{
   let before=control.actual_work();
   let performed=control.with_effect(grant,1,|_,effect|effect.performed(1)).unwrap().unwrap().unwrap();
   let work=u64::try_from(control.actual_work()-before).unwrap();
   assert!(performed&&work>0);
   OriginalNativeDecodeIssued{value:Ok(43),grant,progress:Default::default(),work}
  }).unwrap(){
   assert_eq!(turn.take_accepted().unwrap().unwrap(),43);
   released=true;
   break;
  }
 }
 assert!(released,"the retained producer did not receive its retirement turn");
 for _ in 0..4096{if turn.close_step().unwrap(){return;}}
 panic!("abandoned original Source did not retire");
}

#[test]
fn acknowledged_producer_can_finish_from_the_retirement_reserve_without_cancellation() {
 let stock=RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};
 let permit=GisMapDurableSourcePolicyV1::new(stock,1_000_000,4096,100_000,1_000_000,1<<20).unwrap().admit(1000).unwrap();
 let operation=semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(),semio_framework_job::RevisionId(0),semio_framework_job::Generation(1),0);
 let mut turn=GisMapDurableSourceTurnV1::<u64,ValueError>::new(permit,operation,||Some(1)).unwrap();
 assert!((0..4096).any(|_|turn.admit_step()==GisMapDurableSourceAdmissionV1::Ready));
 turn.begin_retirement();
 assert!(!turn.advance(|_,_|panic!("acknowledged producer reopened business")).unwrap());
 assert!((0..4096).any(|_|turn.advance_retirement(|_,grant|OriginalNativeDecodeIssued{value:Ok(47),grant,progress:Default::default(),work:0}).unwrap()));
 assert_eq!(turn.take_accepted().unwrap().unwrap(),47);
 assert!((0..4096).any(|_|turn.close_step().unwrap()));
}

#[test]
fn expired_decoder_admission_keeps_its_refusal_and_partially_admitted_source() {
 use std::sync::atomic::{AtomicU64, Ordering};
 static NOW:AtomicU64=AtomicU64::new(1);
 fn now()->Option<u64>{Some(NOW.load(Ordering::SeqCst))}
 NOW.store(1,Ordering::SeqCst);
 let policy=GisMapDurableSourcePolicyV1::configured(Some(include_str!("🔣️budget.json"))).unwrap().unwrap();
 let operation=Operation::new(semio_framework_job::allocate_operation_id(),semio_framework_job::RevisionId(0),semio_framework_job::Generation(1),0);
 let mut turn=GisMapDurableSourceTurnV1::<u64,ValueError>::new(policy.admit(1000).unwrap(),operation,now).unwrap();
 assert!((0..4096).any(|_|{let _=turn.admit_step();turn.native.is_some()}));
 NOW.store(1_000_001,Ordering::SeqCst);
 assert!(turn.admit_step()==GisMapDurableSourceAdmissionV1::Refused);
 assert!(turn.close_step().is_err());
 let mut rejected=turn.take_refused().unwrap();
 assert!(rejected.take_value().is_none());
 assert!(rejected.take_outcome().is_none());
 assert!(rejected.take_source_refusal().is_none());
 let failure=rejected.take_turn_failure().unwrap();
 let mut retirement=directory::__value::retirement::controlled::ControlledRetirement::retain(failure);
 assert!((0..4096).any(|_|turn.retire_refusal_step(&mut retirement).unwrap()));
 assert!((0..4096).any(|_|turn.close_step().unwrap()));
}

#[test]
fn expired_request_before_source_birth_retires_its_original_refusal() {
 use std::sync::atomic::{AtomicU64, Ordering};
 fn assert_send<T:Send>(){}
 assert_send::<GisMapDurableSourceTurnV1<u64,ValueError>>();
 static NOW:AtomicU64=AtomicU64::new(1);
 fn now()->Option<u64>{Some(NOW.load(Ordering::SeqCst))}
 NOW.store(1,Ordering::SeqCst);
 let policy=GisMapDurableSourcePolicyV1::configured(Some(include_str!("🔣️budget.json"))).unwrap().unwrap();
 let operation=Operation::new(semio_framework_job::allocate_operation_id(),semio_framework_job::RevisionId(0),semio_framework_job::Generation(1),0);
 let mut turn=GisMapDurableSourceTurnV1::<u64,ValueError>::new(policy.admit(1000).unwrap(),operation,now).unwrap();
 assert!(turn.admit_step()==GisMapDurableSourceAdmissionV1::Pending);
 NOW.store(1_000_001,Ordering::SeqCst);
 assert!(turn.admit_step()==GisMapDurableSourceAdmissionV1::Refused);
 assert!(!turn.caller.is_ready()&&turn.native.is_none());
 assert!(turn.close_step().is_err());
 assert!((0..4096).any(|_|turn.close_admission_step().unwrap()));
}

#[test]
fn expired_admitted_source_refuses_to_take_store_custody() {
 use std::sync::atomic::{AtomicU64, Ordering};
 static NOW:AtomicU64=AtomicU64::new(1);
 fn now()->Option<u64>{Some(NOW.load(Ordering::SeqCst))}
 NOW.store(1,Ordering::SeqCst);
 let policy=GisMapDurableSourcePolicyV1::configured(Some(include_str!("🔣️budget.json"))).unwrap().unwrap();
 let operation=Operation::new(semio_framework_job::allocate_operation_id(),semio_framework_job::RevisionId(0),semio_framework_job::Generation(1),0);
 let mut turn=GisMapDurableSourceTurnV1::<u64,ValueError>::new(policy.admit(1000).unwrap(),operation,now).unwrap();
 assert!((0..4096).any(|_|turn.admit_step()==GisMapDurableSourceAdmissionV1::Ready));
 NOW.store(1_000_000,Ordering::SeqCst);
 assert!(turn.admit_step()==GisMapDurableSourceAdmissionV1::Refused);
 assert!(turn.caller.is_ready()&&turn.native.is_some());
 assert!((0..4096).any(|_|turn.close_admission_step().unwrap()));
}

#[test]
fn expired_original_turn_releases_uninvoked_refusal_before_producer_cleanup() {
 use std::sync::atomic::{AtomicU64, Ordering};
 static NOW:AtomicU64=AtomicU64::new(1);
 fn now()->Option<u64>{Some(NOW.load(Ordering::SeqCst))}
 NOW.store(1,Ordering::SeqCst);
 let policy=GisMapDurableSourcePolicyV1::configured(Some(include_str!("🔣️budget.json"))).unwrap().unwrap();
 let operation=Operation::new(semio_framework_job::allocate_operation_id(),semio_framework_job::RevisionId(0),semio_framework_job::Generation(1),0);
 let mut turn=GisMapDurableSourceTurnV1::<u64,ValueError>::new(policy.admit(1000).unwrap(),operation,now).unwrap();
 assert!((0..4096).any(|_|turn.admit_step()==GisMapDurableSourceAdmissionV1::Ready));
 NOW.store(1_000_000,Ordering::SeqCst);
 assert!(turn.advance(|_,_|panic!("expired turn began work")).unwrap());
 let mut rejected=turn.take_refused().unwrap();
 let mut retirement=directory::__value::retirement::controlled::ControlledRetirement::retain(rejected.take_uninvoked_turn_failure().unwrap());
 assert!((0..4096).any(|_|turn.retire_refusal_step(&mut retirement).unwrap()));
 assert!((0..4096).any(|_|turn.advance_retirement(|_,grant|OriginalNativeDecodeIssued{value:Ok(53),grant,progress:Default::default(),work:0}).unwrap()));
 assert_eq!(turn.take_accepted().unwrap().unwrap(),53);
 assert!((0..4096).any(|_|turn.close_step().unwrap()));
}
