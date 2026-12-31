//! 📇️ Original capture identity copies obey work, UTF-8 boundaries and paid cancellation.
use super::*;
use semio_framework_job::OriginalRetirementPump;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedWorkPoll, RetirementDemand};
use semio_framework_value::retirement::{arc_custody::ArcLease, controlled::ControlledRetirement};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{FrameRef, MediaStream, RemodelingSnapshot};
use std::sync::Arc;

fn grant(d: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }
}
fn turn<R>(d: RetirementDemand, work: u64, call: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> R) -> Option<R> {
    OriginalRetirementPump::new().turn(work, u64::MAX, || Some(0), grant(d)).unwrap().with_effect(call).unwrap().map(|(value, _)| value)
}
fn close(copy: &mut CaptureCopy, body: usize) {
    copy.begin_close();
    for _ in 0..100_000 {
        if copy.terminal_is_empty() { return; }
        let d = copy.next_close_demand(body).unwrap();
        let work = copy.next_close_work_demand(body).unwrap();
        if let Some(RetainedWorkPoll::Complete(result)) = turn(d, work, |effect| copy.close_step(body, effect)) { result.result.unwrap(); }
    }
    panic!("capture copy did not close");
}
fn retire_capture(value: semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCapture, body: usize) {
    let mut owner = ControlledRetirement::new(value).unwrap_or_else(|_| panic!("capture retirement unsupported"));
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { return; }
        let d = owner.selected_demand(body).unwrap();
        let work = owner.next_computational_work(body).unwrap();
        if let Some(RetainedWorkPoll::Complete(result)) = turn(d, work, |effect| owner.step(body, effect)) { result.result.unwrap(); }
    }
    panic!("capture output did not close");
}

#[test]
fn copied_capture_is_bounded_cancellable_and_retired() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️copy.json")).unwrap();
    let body = fixture["bodyBytes"].as_u64().unwrap() as usize;
    let source_limit = fixture["sourceTextLimit"].as_u64().unwrap() as usize;
    for row in fixture["cases"].as_array().unwrap() {
        let stream = row["stream"].as_str().unwrap();
        let asset = row["asset"].as_str().unwrap();
        assert_eq!(stream.len(), row["streamUtf8Bytes"].as_u64().unwrap() as usize);
        assert_eq!(asset.len(), row["assetUtf8Bytes"].as_u64().unwrap() as usize);
        for stop in [None, Some(0usize), Some(1usize), Some(3usize)] {
            let mut snapshot = RemodelingSnapshot::default();
            snapshot.streams.push(MediaStream { id: stream.into(), frames: vec![FrameRef { index: 7, asset_id: asset.into(), ..Default::default() }], ..Default::default() });
            let retained = Arc::new(snapshot);
            let mut source = Some(ArcLease::new(Arc::clone(&retained)));
            let mut copy = None;
            let turn_result = turn(CaptureCopy::admit_demand(), CaptureCopy::admit_work_demand(), |effect| CaptureCopy::admit(source_limit, &mut source, &mut copy, effect)).unwrap();
            turn_result.result.unwrap();
            let mut copy = copy.unwrap();
            turn(CaptureCopy::begin_demand(), CaptureCopy::begin_work_demand(), |effect| copy.begin(7, 0, effect)).unwrap().result.unwrap().unwrap();
            let (before, _) = copy.next_demand(body, u64::MAX).unwrap();
            let prior_progress = copy.progress();
            let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant(before) };
            let denied_turn = OriginalRetirementPump::new().turn(1, u64::MAX, || Some(0), denied).unwrap().with_effect(|effect| copy.step(body, effect)).unwrap();
            if let Some((result, _)) = denied_turn { assert!(!result.unwrap()); }
            assert_eq!(copy.next_demand(body, u64::MAX).unwrap().0, before);
            assert_eq!(copy.progress(), prior_progress);
            let mut denied_capacity = false;
            for step in 0..100_000 {
                if stop == Some(step) || copy.output_ready() { break; }
                let (d, work) = copy.next_demand(body, u64::MAX).unwrap();
                if d.capacity_bytes > 0 && !denied_capacity {
                    let prior_progress = copy.progress();
                    let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant(d) };
                    if let Some((result, _)) = OriginalRetirementPump::new().turn(work, u64::MAX, || Some(0), denied).unwrap().with_effect(|effect| copy.step(body, effect)).unwrap() { assert!(!result.unwrap()); }
                    assert_eq!(copy.next_demand(body, u64::MAX).unwrap(), (d, work));
                    assert_eq!(copy.progress(), prior_progress);
                    denied_capacity = true;
                }
                if let Some(result) = turn(d, work, |effect| copy.step(body, effect)) { result.unwrap(); }
            }
            if stop.is_none() {
                assert!(copy.output_ready());
                let mut output = None;
                turn(CaptureCopy::take_demand(), CaptureCopy::take_work_demand(), |effect| copy.take(&mut output, effect)).unwrap().result.unwrap().unwrap();
                let output = output.unwrap();
                assert_eq!((output.stream_id.as_str(), output.frame_index, output.asset_id.as_str()), (stream, 7, asset));
                retire_capture(output, body);
                assert!(copy.idle());
                assert_eq!(Arc::strong_count(&retained), 2);
                turn(CaptureCopy::begin_demand(), CaptureCopy::begin_work_demand(), |effect| copy.begin(7, 0, effect)).unwrap().result.unwrap().unwrap();
                for _ in 0..100_000 {
                    if copy.output_ready() { break; }
                    let (d, work) = copy.next_demand(body, u64::MAX).unwrap();
                    if let Some(result) = turn(d, work, |effect| copy.step(body, effect)) { result.unwrap(); }
                }
                assert!(copy.output_ready());
                let mut second = None;
                turn(CaptureCopy::take_demand(), CaptureCopy::take_work_demand(), |effect| copy.take(&mut second, effect)).unwrap().result.unwrap().unwrap();
                let second = second.unwrap();
                assert_eq!((second.stream_id.as_str(), second.frame_index, second.asset_id.as_str()), (stream, 7, asset));
                retire_capture(second, body);
                assert!(copy.idle());
                assert_eq!(Arc::strong_count(&retained), 2);
            }
            close(&mut copy, body);
            assert_eq!(Arc::strong_count(&retained), 1);
        }
    }
}

#[test]
fn missing_frame_preserves_the_paid_locator_receipt_and_closes() {
    let source_limit = serde_json::from_str::<serde_json::Value>(include_str!("🧫️copy.json")).unwrap()["sourceTextLimit"].as_u64().unwrap() as usize;
    let mut snapshot = RemodelingSnapshot::default();
    snapshot.streams.push(MediaStream { id: "stream".into(), frames: Vec::new(), ..Default::default() });
    let retained = Arc::new(snapshot);
    let mut source = Some(ArcLease::new(Arc::clone(&retained)));
    let mut copy = None;
    turn(CaptureCopy::admit_demand(), CaptureCopy::admit_work_demand(), |effect| CaptureCopy::admit(256, &mut source, &mut copy, effect)).unwrap().result.unwrap();
    let mut copy = copy.unwrap();
    turn(CaptureCopy::begin_demand(), CaptureCopy::begin_work_demand(), |effect| copy.begin(7, 0, effect)).unwrap().result.unwrap().unwrap();
    let (d, work) = copy.next_demand(16, u64::MAX).unwrap();
    assert!(turn(d, work, |effect| copy.step(16, effect)).unwrap().unwrap());
    assert!(copy.source_missing());
    assert!(!copy.output_ready());
    let progress = copy.progress();
    assert_eq!(progress.copied_items, 1);
    assert!(progress.copied_bytes > 0);
    close(&mut copy, 16);
    assert_eq!(Arc::strong_count(&retained), 1);
}

#[test]
fn unpublishable_source_refuses_after_a_paid_locator_turn() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️copy.json")).unwrap();
    let limit = fixture["sourceTextLimit"].as_u64().unwrap() as usize;
    let mut snapshot = RemodelingSnapshot::default();
    snapshot.streams.push(MediaStream { id: "stream".into(), frames: vec![FrameRef { index: 7, asset_id: "x".repeat(limit + 1), ..Default::default() }], ..Default::default() });
    let retained = Arc::new(snapshot);
    let mut source = Some(ArcLease::new(Arc::clone(&retained)));
    let mut copy = None;
    turn(CaptureCopy::admit_demand(), CaptureCopy::admit_work_demand(), |effect| CaptureCopy::admit(limit, &mut source, &mut copy, effect)).unwrap().result.unwrap();
    let mut copy = copy.unwrap();
    turn(CaptureCopy::begin_demand(), CaptureCopy::begin_work_demand(), |effect| copy.begin(7, 0, effect)).unwrap().result.unwrap().unwrap();
    for _ in 0..100 {
        if copy.source_too_large() { break; }
        let (d, work) = copy.next_demand(16, u64::MAX).unwrap();
        turn(d, work, |effect| copy.step(16, effect)).unwrap().unwrap();
    }
    assert!(copy.source_too_large()); assert!(!copy.output_ready()); assert!(copy.progress().copied_bytes > 0);
    close(&mut copy, 16); assert_eq!(Arc::strong_count(&retained), 1);
}
