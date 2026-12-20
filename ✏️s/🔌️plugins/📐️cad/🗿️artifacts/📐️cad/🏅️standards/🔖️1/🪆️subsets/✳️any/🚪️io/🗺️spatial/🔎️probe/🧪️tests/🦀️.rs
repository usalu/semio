//! 🧪️ The original JSON probe respects the portable schema corpus and paid cancellation.
use super::*;
use semio_framework_job::{Generation, OperationId};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
fn clock()->Option<u64>{Some(1)}

#[test]
fn original_schema_probe_obeys_neutral_cases_and_closes_prefixes(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔎️schema-probe.json")).unwrap();
 let grant=RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:16_777_216,maximum_capacity_bytes:16_777_216,maximum_release_bytes:16_777_216,maximum_depth:64};
 let limits=JsonReadLimits{maximum_bytes:1_048_576,maximum_allocation_bytes:grant.maximum_capacity_bytes,maximum_depth:64,maximum_items:100_000};
 for row in law["cases"].as_array().unwrap(){let source=row["json"].as_str().unwrap().as_bytes();
  for cutoff in [Some(0),Some(1),Some(20),None]{
   let mut caller=OriginalJobFixtureCaller::admit(OperationId(941),Generation(1),grant,clock,100_000_000,10_000_000);caller.retain_dispatch().unwrap();
   let mut owner=caller.turn(grant,|cx|Ok(Box::new(SpatialSchemaProbe::new(source,(3,5),OriginalNativeDecodePolicy{maximum_owned_bytes:grant.maximum_capacity_bytes},limits,cx)))).unwrap();
   assert!(!caller.turn(RetainedCloneGrant{maximum_items:0,..grant},|cx|owner.advance(source,(3,5),cx)).unwrap());
   if cutoff.is_none(){let foreign=source.to_vec();assert!(caller.turn(grant,|cx|owner.advance(&foreign,(3,5),cx)).is_err());assert!(caller.turn(grant,|cx|owner.advance(source,(3,6),cx)).is_err());}
   let mut ready=false;for at in 0..100_000{if cutoff==Some(at){break}if caller.turn(grant,|cx|owner.advance(source,(3,5),cx)).unwrap(){ready=true;break}assert!(at<99_999)}
   if cutoff.is_none(){assert!(ready);caller.turn(grant,|cx|{assert_eq!(owner.is_modelspace(cx),row["modelspace"].as_bool());Ok(())}).unwrap();}
   caller.cancel().cancel_now();for at in 0..100_000{if owner.terminal_is_empty(){break}let demand=owner.close_demands(grant.maximum_copy_bytes).unwrap();caller.turn(grant,|cx|{let before=cx.retained_progress();owner.close_step(cx)?;let after=cx.retained_progress();assert!(after.copied_bytes-before.copied_bytes<=demand.copy_bytes);assert!(after.retained_capacity_bytes-before.retained_capacity_bytes<=demand.capacity_bytes);assert!(after.released_bytes-before.released_bytes<=demand.release_bytes);Ok(())}).unwrap();assert!(at<99_999)}assert!(owner.terminal_is_empty());drop(owner);caller.retire(grant);
  }
 }
}

#[test]
fn original_schema_probe_refuses_duplicate_root_keys_and_closes(){
 let source=br#"{"schema":"flat","schema":"spatial.modelspace"}"#;
 let grant=RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:16_777_216,maximum_capacity_bytes:16_777_216,maximum_release_bytes:16_777_216,maximum_depth:64};
 let limits=JsonReadLimits{maximum_bytes:1_048_576,maximum_allocation_bytes:grant.maximum_capacity_bytes,maximum_depth:64,maximum_items:100_000};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(942),Generation(1),grant,clock,100_000_000,10_000_000);caller.retain_dispatch().unwrap();
 let mut owner=caller.turn(grant,|cx|Ok(Box::new(SpatialSchemaProbe::new(source,(3,5),OriginalNativeDecodePolicy{maximum_owned_bytes:grant.maximum_capacity_bytes},limits,cx)))).unwrap();
 let mut refused=false;for at in 0..100_000{match caller.turn(grant,|cx|owner.advance(source,(3,5),cx)){Err(_)=>{refused=true;break},Ok(true)=>panic!("duplicate schema cannot complete"),Ok(false)=>{}}assert!(at<99_999)}assert!(refused);
 caller.cancel().cancel_now();for at in 0..100_000{if owner.terminal_is_empty(){break}caller.turn(grant,|cx|owner.close_step(cx)).unwrap();assert!(at<99_999)}assert!(owner.terminal_is_empty());drop(owner);caller.retire(grant);
}
