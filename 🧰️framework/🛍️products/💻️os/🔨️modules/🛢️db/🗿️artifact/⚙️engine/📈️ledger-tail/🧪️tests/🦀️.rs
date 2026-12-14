//! 🧪️ Ledger decisions must retain the exact document and sole-body contract of engine replay.
use super::validate_ledger_decision_shape;
#[test]
fn ledger_decision_matches_engine_transaction_shape() {
 let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️decision-shape.json")).unwrap();
 let document = fixture["document"].as_str().unwrap();
 for row in fixture["cases"].as_array().unwrap() {
  let accepted = validate_ledger_decision_shape(document, row["decisionDocument"].as_str().unwrap(), row["bodies"].as_array().unwrap().len()).is_ok();
  assert_eq!(accepted, row["accepted"].as_bool().unwrap(), "{}", row["name"]);
 }
}
