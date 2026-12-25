//! 📏️ The neutral queue corpus uses native framework layouts for every supported platform.
use semio_framework_value::RetirementDemand;
use semio_plugin_decl_media::{ArtifactOutputChunks,ArtifactOutputChunksInner};
use std::mem::size_of;
#[test]
fn original_output_birth_quote_matches_neutral_slot_bounds(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let demand=ArtifactOutputChunks::original_birth_demands(row["maximum"].as_u64().unwrap()as usize);
  assert_eq!(demand.is_ok(),row["accepted"].as_bool().unwrap());
  if let Ok(demand)=demand{
   let slots=row["slots"].as_u64().unwrap()as usize;
   let table=slots.div_ceil(512)*size_of::<Vec<Option<Vec<u8>>>>()+if slots<=512 { slots*size_of::<Option<Vec<u8>>>() } else { 0 };
   assert_eq!(demand,RetirementDemand{copy_bytes:size_of::<ArtifactOutputChunks>()+table,capacity_bytes:table+semio_framework_value::shared_retirement_allocation_bytes::<ArtifactOutputChunksInner>(),depth:1,..Default::default()});
   assert!(demand.capacity_bytes<16384);
  }
 }
}
