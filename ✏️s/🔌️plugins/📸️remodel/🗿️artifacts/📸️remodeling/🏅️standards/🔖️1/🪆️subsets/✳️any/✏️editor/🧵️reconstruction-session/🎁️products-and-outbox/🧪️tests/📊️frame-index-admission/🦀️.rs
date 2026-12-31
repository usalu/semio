//! 📊️ Neutral uniqueness, refusal and controlled cancellation laws.
use super::*;
use semio_framework_job::OriginalRetirementPump;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedWorkPoll, RetirementDemand};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{MediaStream, FrameRef};
fn grant(d: RetirementDemand) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth } }
fn turn<R>(d: RetirementDemand, work: u64, call: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> Option<R> {
    OriginalRetirementPump::new().turn(work, u64::MAX, || Some(0), grant(d)).unwrap().with_effect(call).unwrap().map(|(value, _)| value)
}
fn retire<T: semio_framework_value::retirement::RetireOwned>(value: T) {
    let mut owner = ControlledRetirement::new(value).unwrap_or_else(|_| panic!("retirement unsupported"));
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { return; }
        let d = owner.selected_demand(64).unwrap();
        let work = owner.next_computational_work(64).unwrap();
        if let Some(RetainedWorkPoll::Complete(result)) = turn(d, work, |effect| owner.step(64, effect)) { result.result.unwrap(); }
    }
    panic!("index owner did not retire");
}
#[test]
fn frame_indices_are_unique_across_all_orderings() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️cases.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let stream = MediaStream { frames: case["indices"].as_array().unwrap().iter().map(|index| FrameRef { index: index.as_u64().unwrap() as u32, ..Default::default() }).collect(), ..Default::default() };
        for cancel_after in [None, Some(0), Some(3)] {
            let mut slot = None;
            turn(FrameIndexAdmission::admit_demand(), FrameIndexAdmission::admit_work_demand(), |effect| FrameIndexAdmission::admit(&stream, &mut slot, effect)).unwrap().result.unwrap().unwrap();
            let mut owner = slot.unwrap();
            let mut turns = 0;
            while !owner.complete() && cancel_after != Some(turns) {
                let (d, work) = owner.next_demand().unwrap();
                if matches!(case["name"].as_str(), Some("empty" | "sparse")) { assert_eq!(d.capacity_bytes, 0); }
                let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant(d) };
                if let Some((result, _)) = OriginalRetirementPump::new().turn(work, u64::MAX, || Some(0), denied).unwrap().with_effect(|effect| owner.step(&stream, effect)).unwrap() {
                    assert_eq!(result.result.unwrap().1, Default::default());
                }
                assert_eq!(owner.next_demand().unwrap(), (d, work));
                turn(d, work, |effect| owner.step(&stream, effect)).unwrap().result.unwrap();
                turns += 1;
                assert!(turns < 100_000);
            }
            if cancel_after.is_none() {
                assert!(owner.complete());
                assert_eq!(owner.duplicate().map(u64::from), case["duplicate"].as_u64(), "{}", case["name"]);
            }
            retire(owner);
        }
    }
}
