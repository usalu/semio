use super::close_refusal_blocks;

#[test]
fn exact_surface_close_gate_matches_neutral_vectors(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("close-gate.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  assert_eq!(close_refusal_blocks(row["mounted"].as_bool().unwrap(),row["stage"].as_str(),row["failure"].as_bool().unwrap()),row["blocked"].as_bool().unwrap(),"{}",row["id"]);
 }
}
