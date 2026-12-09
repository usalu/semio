//! 🧪️ Shared custody laws use genuine original sources and independently funded transfer receipts.
use super::*;
use crate::retained_clone::RetainedCloneBinding;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value_testing_allocator::observe_retirement_allocations;
use crate::effect::{self,denials,drain,funded};
use semio_framework_value_clone_source_testing::drive::drive;
#[path="fixture.rs"]
mod fixture;
use fixture::PostFixture;
fn checked<S:RetireOwned+Sync+'static>(fixture:&mut PostFixture<S>,mode:PagedOneItemPostMode){
 for _ in 0..1000{let Some(d)=fixture.turn_demand(mode,4096).unwrap()else{return;};let g=funded(d);
  for denied in denials(g,d){let result=fixture.prepare_turn(mode,4096,denied).unwrap();assert_eq!(result,Some(Default::default()));assert_eq!(fixture.turn_demand(mode,4096).unwrap(),Some(d));}
  let p=fixture.prepare_turn(mode,4096,g).unwrap().unwrap();assert!(p.fits(g));
 }panic!("original post transfer stalled");
}
#[test]
fn original_post_lends_actual_projected_value_and_returns_same_payload_before_commit_or_cancel(){
 let corpus:serde_json::Value=serde_json::from_str(fixture_text!("../../👁️post/🧪️tests/🔣️.json")).unwrap();
 for row in corpus["cases"].as_array().unwrap(){let original=row["value"].to_string();let pointer=original.as_ptr();let mut fixture=PostFixture::new(original);
  if row["reads"].as_u64().unwrap()>0{checked(&mut fixture,PagedOneItemPostMode::Original);let mut aliases=[None,None,None,None];for alias in aliases.iter_mut().take(row["reads"].as_u64().unwrap()as usize){let value=fixture.read_mode(PagedOneItemPostMode::Original).unwrap().original().unwrap();assert_eq!(value.get().as_ptr(),pointer);let d=RetirementDemand{copy_bytes:value.binding_copy_bytes(),depth:1,..Default::default()};effect::observed(funded(d),|e|value.bind(alias,e)).0.result.unwrap();}
   assert!(fixture.access(PagedOneItemPostMode::Mutable).is_err());
   for alias in &mut aliases{while alias.is_some(){let d=RetirementDemand{copy_bytes:RetainedCloneBinding::copy_demand(alias).unwrap(),capacity_bytes:RetainedCloneBinding::capacity_demand(alias,4096).unwrap(),release_bytes:RetainedCloneBinding::release_demand(alias).unwrap(),depth:RetainedCloneBinding::depth_demand(alias).unwrap()};let(step,heap)={let g=funded(d);let step=drive(g,effect::CPU,|e|RetainedCloneBinding::close_one(alias,4096,e)).result.unwrap();(step,(step.progress().retained_capacity_bytes,step.progress().released_bytes))};assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));}}
  }
  checked(&mut fixture,PagedOneItemPostMode::Mutable);let post=fixture.into_inner();assert_eq!(post.as_ptr(),pointer);assert_eq!(serde_json::from_str::<serde_json::Value>(&post).unwrap(),row["value"]);
  drain(post);
 }
}
