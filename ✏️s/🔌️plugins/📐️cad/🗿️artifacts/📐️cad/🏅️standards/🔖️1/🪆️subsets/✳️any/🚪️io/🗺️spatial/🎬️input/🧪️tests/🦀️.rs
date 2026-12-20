//! 🧪️ The captured spatial input retains its source and returns every cancelled prefix.
use super::*;
use semio_framework_job::{Generation, OperationId};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
fn clock()->Option<u64>{Some(1)}
#[test]
fn spatial_input_proves_typed_json_and_retires_cancelled_prefixes(){
 let source=include_bytes!("../../🧪️tests/🧫️fixtures/🔣️.json");
 let grant=RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:16_777_216,maximum_capacity_bytes:16_777_216,maximum_release_bytes:16_777_216,maximum_depth:64};
 let limits=JsonReadLimits{maximum_bytes:1_048_576,maximum_allocation_bytes:grant.maximum_capacity_bytes,maximum_depth:64,maximum_items:100_000};
 for cutoff in [Some(0),Some(1),Some(20),None]{
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(941),Generation(1),grant,clock,100_000_000,10_000_000);caller.retain_dispatch().unwrap();
  let mut owner=caller.turn(grant,|cx|Ok(Box::new(SpatialOwnedInput::new(source,(3,5),OriginalNativeDecodePolicy{maximum_owned_bytes:grant.maximum_capacity_bytes},limits,cx)))).unwrap();
  let mut ready=false;
  for at in 0..100_000{if cutoff==Some(at){break}if caller.turn(grant,|cx|owner.advance(source,(3,5),cx)).unwrap(){ready=true;break}assert!(at<99_999)}
  if cutoff.is_none(){assert!(ready);caller.turn(grant,|cx|{let(wire,_)=owner.completed(cx).expect("validated wire remains resident");assert_eq!(wire.models[0].child_id,"shape-original");assert_eq!(wire.breps[0].child_id,"topology-a");Ok(())}).unwrap();}
  caller.cancel().cancel_now();
  for at in 0..100_000{if owner.terminal_is_empty(){break}let d=owner.close_demands(grant.maximum_copy_bytes).unwrap();let quoted=RetainedCloneGrant{maximum_items:10,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};caller.turn(quoted,|cx|owner.close_step(cx)).unwrap();assert!(at<99_999,"quoted close must progress through every captured prefix")}
  assert!(owner.terminal_is_empty());drop(owner);caller.retire(grant);
 }
}

#[test]
fn malformed_spatial_input_retains_and_retires_its_refusal(){
 let source=b"{invalid";let grant=RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:16_777_216,maximum_capacity_bytes:16_777_216,maximum_release_bytes:16_777_216,maximum_depth:64};
 let limits=JsonReadLimits{maximum_bytes:1_048_576,maximum_allocation_bytes:grant.maximum_capacity_bytes,maximum_depth:64,maximum_items:100_000};let mut caller=OriginalJobFixtureCaller::admit(OperationId(942),Generation(1),grant,clock,100_000_000,10_000_000);caller.retain_dispatch().unwrap();
 let mut owner=caller.turn(grant,|cx|Ok(Box::new(SpatialOwnedInput::new(source,(3,5),OriginalNativeDecodePolicy{maximum_owned_bytes:grant.maximum_capacity_bytes},limits,cx)))).unwrap();let mut refused=false;
 for at in 0..100_000{match caller.turn(grant,|cx|owner.advance(source,(3,5),cx)){Err(_)=>{refused=true;break},Ok(true)=>panic!("malformed input cannot complete"),Ok(false)=>{}}assert!(at<99_999)}assert!(refused);
 caller.cancel().cancel_now();for at in 0..100_000{if owner.terminal_is_empty(){break}caller.turn(grant,|cx|owner.close_step(cx)).unwrap();assert!(at<99_999)}assert!(owner.terminal_is_empty());drop(owner);caller.retire(grant);
}

#[test]
fn archive_roster_limit_matches_portable_vectors_and_refuses_before_index(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️limits.json")).unwrap();assert_eq!(law["limit"].as_u64().unwrap() as usize,semio_os_kernel::os_spr::DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS);
 for row in law["cases"].as_array().unwrap(){let models=row["models"].as_u64().unwrap() as usize;let breps=row["breps"].as_u64().unwrap() as usize;assert_eq!(archive_member_count_allowed(models,breps),row["accepted"].as_bool().unwrap());}assert!(!archive_member_count_allowed(usize::MAX,1));
 let mut source:serde_json::Value=serde_json::from_slice(include_bytes!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let entry=source["breps"][0].clone();source["breps"]=serde_json::Value::Array(vec![entry;semio_os_kernel::os_spr::DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS+1]);let source=serde_json::to_vec(&source).unwrap();
 let grant=RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:16_777_216,maximum_capacity_bytes:134_217_728,maximum_release_bytes:134_217_728,maximum_depth:64};let limits=JsonReadLimits{maximum_bytes:16_777_216,maximum_allocation_bytes:grant.maximum_capacity_bytes,maximum_depth:64,maximum_items:1_000_000};let mut caller=OriginalJobFixtureCaller::admit(OperationId(943),Generation(1),grant,clock,100_000_000,10_000_000);caller.retain_dispatch().unwrap();
 let mut owner=caller.turn(grant,|cx|Ok(Box::new(SpatialOwnedInput::new(&source,(3,5),OriginalNativeDecodePolicy{maximum_owned_bytes:grant.maximum_capacity_bytes},limits,cx)))).unwrap();let mut refused=false;
 for at in 0..1_000_000{match caller.turn(grant,|cx|owner.advance(&source,(3,5),cx)){Err(_)=>{refused=true;break},Ok(true)=>panic!("oversized roster cannot validate"),Ok(false)=>{}}assert!(at<999_999)}assert!(refused);assert!(owner.validation.is_none());assert_eq!(owner.wire.as_ref().unwrap().breps.len(),semio_os_kernel::os_spr::DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS+1);
 caller.cancel().cancel_now();for at in 0..1_000_000{if owner.terminal_is_empty(){break}caller.turn(grant,|cx|owner.close_step(cx)).unwrap();assert!(at<999_999)}assert!(owner.terminal_is_empty());drop(owner);caller.retire(grant);
}
