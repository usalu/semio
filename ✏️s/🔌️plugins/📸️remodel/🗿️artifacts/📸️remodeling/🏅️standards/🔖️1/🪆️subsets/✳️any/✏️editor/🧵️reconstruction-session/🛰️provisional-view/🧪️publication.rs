//! 📷️ A provisional publication is complete only after every sampled camera has its exact source.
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
    let mut owner = ControlledRetirement::new(value).unwrap_or_else(|_| panic!("preview retirement unsupported"));
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { return; }
        let d = owner.selected_demand(32).unwrap();
        let work = owner.next_computational_work(32).unwrap();
        if let Some(RetainedWorkPoll::Complete(result)) = turn(d, work, |effect| owner.step(32, effect)) { result.result.unwrap(); }
    }
    panic!("preview owner did not retire");
}
#[test]
fn preview_requires_all_captures_survives_view_move_and_retires() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️publication.json")).unwrap();
    let rows = fixture["cameras"].as_array().unwrap();
    for cancel_after in [None, Some(0usize), Some(1usize)] {
        let mut view = ProvisionalView::default();
        for row in rows {
            let entity = row["entity"].as_u64().unwrap();
            view.cameras.insert(row["mapKey"].as_u64().unwrap() as usize, ProvisionalCamera { entity, source_row: 0, rotation_wxyz: [1.0,0.0,0.0,0.0], translation: [entity as f32,0.0,0.0] });
        }
        let mut publication = None;
        turn(PreviewPublication::admit_demand(), PreviewPublication::admit_work_demand(), |effect| PreviewPublication::admit(&view, &mut publication, effect)).unwrap().result.unwrap().unwrap();
        let mut publication = publication.unwrap();
        let view = Box::new(view);
        let (before, work) = publication.advance_demand().unwrap();
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant(before) };
        if let Some((result, _)) = OriginalRetirementPump::new().turn(work, u64::MAX, || Some(0), denied).unwrap().with_effect(|effect| publication.advance(&view, effect)).unwrap() {
            assert_eq!(result.result.unwrap().1, Default::default());
        }
        assert_eq!(publication.advance_demand().unwrap(), (before, work));
        let mut accepted = 0usize;
        for _ in 0..100_000 {
            if cancel_after == Some(accepted) || publication.output_ready() { break; }
            if let Some(camera) = publication.pending_camera() {
                assert!(!publication.output_ready());
                let row = rows.iter().find(|row| row["entity"].as_u64() == Some(camera.entity)).unwrap();
                let mut capture = Some(CameraCapture { stream_id: row["stream"].as_str().unwrap().into(), frame_index: row["frame"].as_u64().unwrap() as u32, asset_id: row["asset"].as_str().unwrap().into() });
                while capture.is_some() {
                    let (d, work) = publication.accept_demand().unwrap();
                    turn(d, work, |effect| publication.accept(camera.entity, &mut capture, effect)).unwrap().result.unwrap();
                }
                accepted += 1;
            } else {
                let (d, work) = publication.advance_demand().unwrap();
                turn(d, work, |effect| publication.advance(&view, effect)).unwrap().result.unwrap();
            }
        }
        if cancel_after.is_none() {
            assert_eq!(accepted, rows.len());
            assert!(publication.output_ready());
            let mut output = None;
            let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant(PreviewPublication::take_demand()) };
            if let Some((result, _)) = OriginalRetirementPump::new().turn(PreviewPublication::take_work_demand(), u64::MAX, || Some(0), denied).unwrap().with_effect(|effect| publication.take(&mut output, effect)).unwrap() {
                assert!(result.result.unwrap().is_none());
            }
            assert!(output.is_none());
            assert!(publication.output_ready());
            turn(PreviewPublication::take_demand(), PreviewPublication::take_work_demand(), |effect| publication.take(&mut output, effect)).unwrap().result.unwrap().unwrap();
            assert!(publication.advance_demand().is_err());
            let output = output.unwrap();
            let RemodelingMutation::ReplaceTrajectory(replacement) = &output else { panic!("expected trajectory") };
            let poses = &replacement.trajectory.as_ref().unwrap().poses;
            assert_eq!(poses.len(), rows.len());
            for (index, pose) in poses.iter().enumerate() {
                assert_eq!(pose.camera_id, fixture["expectedIds"][index].as_str().unwrap());
                let capture = pose.capture.as_ref().unwrap();
                assert_eq!((capture.stream_id.as_str(), capture.frame_index, capture.asset_id.as_str()), (rows[index]["stream"].as_str().unwrap(), rows[index]["frame"].as_u64().unwrap() as u32, rows[index]["asset"].as_str().unwrap()));
            }
            retire(output);
        }
        retire(publication);
    }
}
