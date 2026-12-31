//! 📷️ Frame warning identity is formatted in funded, cancellable turns.
use super::*;
use semio_framework_job::OriginalRetirementPump;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedWorkPoll, RetirementDemand};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCapture;

fn grant(d: RetirementDemand) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth } }
fn turn<R>(d: RetirementDemand, work: u64, call: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> Option<R> {
    OriginalRetirementPump::new().turn(work, u64::MAX, || Some(0), grant(d)).unwrap().with_effect(call).unwrap().map(|(value, _)| value)
}
fn retire<T: semio_framework_value::retirement::RetireOwned>(value: T) {
    let mut owner = ControlledRetirement::new(value).unwrap_or_else(|_| panic!("warning retirement unsupported"));
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { return; }
        let d = owner.selected_demand(32).unwrap();
        let work = owner.next_computational_work(32).unwrap();
        if let Some(RetainedWorkPoll::Complete(result)) = turn(d, work, |effect| owner.step(32, effect)) { result.result.unwrap(); }
    }
    panic!("warning owner did not retire");
}
#[test]
fn warning_bytes_match_independent_fixture_and_cancel_safely() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️warning.json")).unwrap();
    let body = fixture["bodyBytes"].as_u64().unwrap() as usize;
    for row in fixture["cases"].as_array().unwrap() {
        let kind = match row["kind"].as_str().unwrap() { "frame-blurred" => CaptureWarningKind::Blurred, "frame-unreadable" => CaptureWarningKind::Unreadable, "frame-unplaced" => CaptureWarningKind::Unplaced, _ => panic!("unknown warning") };
        for cancel_after in [None, Some(0usize), Some(1usize), Some(5usize)] {
            let mut capture = Some(CameraCapture { stream_id: row["stream"].as_str().unwrap().into(), frame_index: row["frame"].as_u64().unwrap() as u32, asset_id: row["asset"].as_str().unwrap().into() });
            let mut owner = None;
            turn(CaptureWarning::admit_demand(), CaptureWarning::admit_work_demand(), |effect| CaptureWarning::admit(kind, &mut capture, &mut owner, effect)).unwrap().result.unwrap().unwrap();
            assert!(capture.is_none());
            let mut owner = owner.unwrap();
            let (before, work) = owner.next_demand(body, u64::MAX).unwrap();
            let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant(before) };
            if let Some((result, _)) = OriginalRetirementPump::new().turn(work, u64::MAX, || Some(0), denied).unwrap().with_effect(|effect| owner.step(body, effect)).unwrap() { assert_eq!(result.result.unwrap().1, Default::default()); }
            assert_eq!(owner.next_demand(body, u64::MAX).unwrap(), (before, work));
            let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant(before) };
            if let Some((result, _)) = OriginalRetirementPump::new().turn(work, u64::MAX, || Some(0), denied).unwrap().with_effect(|effect| owner.step(body, effect)).unwrap() { assert_eq!(result.result.unwrap().1, Default::default()); }
            assert_eq!(owner.next_demand(body, u64::MAX).unwrap(), (before, work));
            for step in 0..100_000 {
                if cancel_after == Some(step) || owner.output_ready() { break; }
                let (d, work) = owner.next_demand(body, u64::MAX).unwrap();
                if let Some(result) = turn(d, work, |effect| owner.step(body, effect)) { result.result.unwrap(); }
            }
            if cancel_after.is_none() {
                assert!(owner.output_ready());
                let (mut output, mut original) = (None, None);
                turn(CaptureWarning::take_demand(), CaptureWarning::take_work_demand(), |effect| owner.take(&mut output, &mut original, effect)).unwrap().result.unwrap().unwrap();
                let output = output.unwrap();
                assert_eq!(output, row["expected"].as_str().unwrap());
                retire((output, original.unwrap()));
            }
            retire(owner);
        }
    }
}
