//! 🧪️ Shared authored creation-target matching law.
use super::*;
#[test]
fn authored_target_requires_one_exact_editor() {
 let fixture: serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 for case in fixture["cases"].as_array().unwrap(){
  let target=&case["target"];let candidates=case["candidates"].as_array().unwrap();
  let found=unique_preferred_v1(candidates.iter().enumerate(),|(_,row)| matches_preferred_target_v1(row["app"].as_str().unwrap(),row["kind"].as_str().unwrap(),row["schema"].as_str().unwrap(),row["role"].as_str()==Some("editor"),target["app"].as_str().unwrap(),target["kind"].as_str().unwrap(),target["schema"].as_str().unwrap())).map(|(index,_)|index as u64);
  assert_eq!(found,case["expected"].as_u64(),"{}",case["id"]);
 }
}

