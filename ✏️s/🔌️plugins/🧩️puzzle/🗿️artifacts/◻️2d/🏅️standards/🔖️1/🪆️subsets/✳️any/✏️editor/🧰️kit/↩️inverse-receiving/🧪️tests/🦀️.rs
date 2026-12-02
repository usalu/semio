//! 🧪️ Receiving failure conversion preserves every original cause owner.
use super::*;
use crate::standards::v1::subsets::any::schema::testkit as test_source_custody;
use semio_framework_value::{ValueRefusalKind,retirement::controlled::ControlledRetirement};
use semio_framework_value::native_decoding::NativeReceivingEffectFailure;

#[test]
fn inverse_receiving_failure_preserves_every_original_cause() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let labels: Vec<&str> = fixture["failureCauses"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
    let make = |index: usize| ValueError::new(ValueRefusalKind::InvariantViolated, labels[index].to_owned());
    let mut receiving = OriginalReceivingPrimary::from(make(0));
    receiving.retirement_failure = Some(OriginalRetirementFailure::from(make(1)));
    receiving.work_refusal = Some(make(2));
    let failure = NativeReceivingEffectFailure {
        child: Some(OriginalRetirementFailure::from(make(4))),
        producer_refusal: Some(make(3)),
        work_refusal: Some(make(5)),
        receiving,
    };
    let originals = [
        failure.receiving.primary.as_ref().unwrap().message.as_ptr(),
        failure.receiving.retirement_failure.as_ref().unwrap().primary().unwrap().message.as_ptr(),
        failure.receiving.work_refusal.as_ref().unwrap().message.as_ptr(),
        failure.producer_refusal.as_ref().unwrap().message.as_ptr(),
        failure.child.as_ref().unwrap().primary().unwrap().message.as_ptr(),
        failure.work_refusal.as_ref().unwrap().message.as_ptr(),
    ];
    let result = NativeReceivingFailure::from(failure);
    let NativeReceivingFailure::RetirementEffect(retained) = &result else { panic!("retirement effect changed its failure domain") };
    let actual = [
        retained.receiving.primary.as_ref().unwrap(),
        retained.receiving.retirement_failure.as_ref().unwrap().primary().unwrap(),
        retained.receiving.work_refusal.as_ref().unwrap(),
        retained.producer_refusal.as_ref().unwrap(),
        retained.child.as_ref().unwrap().primary().unwrap(),
        retained.work_refusal.as_ref().unwrap(),
    ];
    for (index,error) in actual.into_iter().enumerate() {
        assert_eq!(&*error.message, labels[index]);
        assert_eq!(error.message.as_ptr(), originals[index]);
    }
    let mut owner = match ControlledRetirement::new(result) { Ok(owner) => owner, Err((error,_)) => panic!("{error:?}") };
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let demand = owner.next_demand(4096).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        test_source_custody::close_turn(grant, |effect| owner.step(4096,effect)).unwrap();
    }
    assert!(owner.terminal_is_empty());
}
