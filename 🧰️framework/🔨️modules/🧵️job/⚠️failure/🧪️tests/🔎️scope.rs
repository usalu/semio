//! 🔎️ Original close scope reaches the terminal diagnostic without replacing its cause.
use super::*;
#[test]
fn close_scope_survives_direct_receiving_and_retirement_diagnostics(){
 let law:serde_json::Value=serde_json::from_str(include_str!("../../../🌱️value/🎟️control/🧬️contract/📏️physical/🧪️tests/🔣️.json")).unwrap();
 let progress:RetainedCloneProgress=serde_json::from_value(law["progress"].clone()).unwrap();
 let refusal=||ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original retained turn completed with retained owners").with_scope("fixture retained owner").with_retained_progress(progress);
 let direct=OriginalTurnFailure::from(refusal());
 let receiving=OriginalTurnFailure::from(OriginalTurnPrimary::Receiving(OriginalReceivingPrimary::from(refusal())));
 let retirement=OriginalTurnFailure::from(OriginalRetirementFailure::from(refusal()));
 for (failure,code) in [(direct,"InvariantViolated"),(receiving,"original-turn"),(retirement,"original-turn")]{
  assert_eq!(failure.effects,progress);
  assert_eq!(failure.diagnostic(),format!("{code}: {} [{}]",law["message"].as_str().unwrap(),law["scope"].as_str().unwrap()));
 }
}
