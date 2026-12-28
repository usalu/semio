//! 🧪️ Retained close refusals preserve their owner scope without allocation.
use super::*;
use semio_framework_value_testing_allocator as _;
#[test]
fn retained_close_refusal_keeps_scope_kind_progress_and_zero_allocation(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 let progress:RetainedCloneProgress=serde_json::from_value(law["progress"].clone()).unwrap();
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:7,maximum_capacity_bytes:5,maximum_release_bytes:3,maximum_depth:1};
 let(error,heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||admit_retained_clone_close(grant,RetainedCloneStep::Complete(progress),false,"fixture retained owner").unwrap_err());
 assert_eq!(heap,(0,0));
 assert_eq!(error.kind.as_str(),law["kind"].as_str().unwrap());
 assert_eq!(error.message,law["message"].as_str().unwrap());
 assert_eq!(error.scope(),law["scope"].as_str());
 assert_eq!(error.retained_progress(),progress);
 assert_eq!(serde_json::to_value(error.retained_progress()).unwrap(),law["progress"]);
 assert!(admit_retained_clone_close(grant,RetainedCloneStep::Complete(progress),true,"fixture retained owner").is_ok());
 assert!(admit_retained_clone_close(grant,RetainedCloneStep::Progress(progress),false,"fixture retained owner").is_ok());
}

/// ⛽️ Every step a large picture needs is admitted by the receiving half of one turn's fuel.
#[test]
fn a_step_over_a_large_buffer_is_quoted_within_one_turn() {
    let law: serde_json::Value = serde_json::from_str(include_str!("⛽️step-work.json")).unwrap();
    let number = |value: &serde_json::Value, key: &str| usize::try_from(value[key].as_u64().unwrap()).unwrap();
    let fuel = law["turnFuel"].as_u64().unwrap();
    for row in law["rows"].as_array().unwrap() {
        let demand = super::RetirementDemand { copy_bytes: number(row, "copyBytes"), capacity_bytes: number(row, "capacityBytes"), release_bytes: number(row, "releaseBytes"), depth: number(row, "depth") };
        assert_eq!(demand.step_work(), row["work"].as_u64().unwrap(), "{}", row["name"]);
        assert!(demand.step_work() <= fuel.div_ceil(2), "{}", row["name"]);
    }
}
