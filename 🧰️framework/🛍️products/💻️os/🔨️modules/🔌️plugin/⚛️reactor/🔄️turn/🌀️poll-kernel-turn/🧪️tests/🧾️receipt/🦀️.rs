use super::*;
#[test]
fn kernel_receipt_keeps_fresh_conservation_and_reserved_aggregate_work(){
 let corpus:serde_json::Value=serde_json::from_str(include_str!("../../🔣️.json")).unwrap();
 for case in corpus["cases"].as_array().unwrap(){
  let input=serde_json::from_value(serde_json::json!({"operation":1,"generation":1,"epoch":1,"work":{"clockBinding":1,"absoluteDeadlineUs":1,"fuel":case["fuel"]},"grant":{"maximumItems":case["grant"],"maximumCopyBytes":0,"maximumCapacityBytes":0,"maximumReleaseBytes":0,"maximumDepth":1}})).unwrap();
  let aggregate=semio_framework_value::RetainedCloneProgress{copied_items:case["aggregate"].as_u64().unwrap()as usize,..Default::default()};
  let reserved=semio_framework_value::RetainedCloneProgress{copied_items:case["reserved"].as_u64().unwrap()as usize,..Default::default()};
  let result=kernel_work_receipt(input,aggregate,case["work"].as_u64().unwrap(),reserved,case["reservedWork"].as_u64().unwrap());
  assert_eq!(result.is_ok(),case["accepted"].as_bool().unwrap());
  if let Ok(receipt)=result{receipt.validate_for(input).unwrap();assert_eq!(receipt.spent.copied_items,case["fresh"].as_u64().unwrap()as usize);assert_eq!(receipt.work_units_spent,case["freshWork"].as_u64().unwrap());}
 }
}
