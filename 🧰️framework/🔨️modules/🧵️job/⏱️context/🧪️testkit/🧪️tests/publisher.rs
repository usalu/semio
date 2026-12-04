//! 🧪️ A publisher refusal request transfers once and preserves a pre-existing general request.
use super::*;
#[test]
fn publisher_refusal_handshake(){
 let rows:serde_json::Value=serde_json::from_str(include_str!("publisher.json")).unwrap();
 for row in rows.as_array().unwrap(){
  set_birth_receipt_refusal(row["general"].as_bool().unwrap());
  set_publisher_birth_receipt_refusal(row["request"].as_bool().unwrap());
  arm_publisher_birth_receipt_refusal();
  assert_eq!(NEXT_BIRTH_REFUSAL.with(|flag|flag.get()),row["afterFirst"].as_bool().unwrap());
  NEXT_BIRTH_REFUSAL.with(|flag|flag.set(row["general"].as_bool().unwrap()));
  arm_publisher_birth_receipt_refusal();
  assert_eq!(NEXT_BIRTH_REFUSAL.with(|flag|flag.get()),row["afterSecond"].as_bool().unwrap());
 }
 set_birth_receipt_refusal(false);
}
