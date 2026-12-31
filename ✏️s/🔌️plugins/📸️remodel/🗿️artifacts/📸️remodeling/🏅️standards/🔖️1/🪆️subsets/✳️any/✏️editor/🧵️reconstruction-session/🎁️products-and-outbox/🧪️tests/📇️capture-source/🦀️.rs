//! 📇️ The original run source is located in funded, one-frame turns.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{FrameRef, MediaStream, RemodelingSnapshot};

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 } }

#[test]
fn exact_source_survives_denial_and_each_frame_turn() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️source.json")).unwrap();
    let mut scene = RemodelingSnapshot::default();
    scene.streams.push(MediaStream { id: law["stream"].as_str().unwrap().into(), frames: law["frames"].as_array().unwrap().iter().map(|row| FrameRef { index: row["index"].as_u64().unwrap() as u32, asset_id: row["asset"].as_str().unwrap().into(), ..Default::default() }).collect(), ..Default::default() });
    let other = scene.clone();
    let mut cursor = CaptureSourceCursor::new(&scene, law["target"].as_u64().unwrap(), 1);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(902), Generation(1), grant(), || Some(1), u64::MAX, 1 << 20);
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant() };
    caller.turn(grant(), |cx| {
        let (turn, _) = cx.with_original_effect(denied, |_, effect| cursor.advance(&scene, effect))?.expect("denied turn");
        assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap(), (None, Default::default())); assert!(cursor.source(&scene).unwrap().is_none()); Ok(())
    }).unwrap();
    for _ in 0..1 {
        caller.turn(grant(), |cx| {
            let (turn, work) = cx.with_original_effect(grant(), |_, effect| cursor.advance(&scene, effect))?.expect("funded turn");
            let (_, progress) = turn.result?; cx.consume_retained(progress)?;
            cx.consume_work(work); Ok(())
        }).unwrap();
    }
    let source = cursor.source(&scene).unwrap().expect("second source frame");
    assert_eq!((source.stream_id.as_str(), source.frame_index, source.asset_id.as_str()), ("rig:left", 7, "photo:7"));
    assert!(std::ptr::eq(source.stream_id, &scene.streams[0].id));
    assert!(std::ptr::eq(source.asset_id, &scene.streams[0].frames[1].asset_id));
    assert!(cursor.source(&other).is_err());
    caller.retire(grant());
}

#[test]
fn exact_row_distinguishes_duplicate_coordinates() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️source.json")).unwrap();
    let mut scene = RemodelingSnapshot::default();
    scene.streams.push(MediaStream { id: law["stream"].as_str().unwrap().into(), frames: law["duplicateFrames"].as_array().unwrap().iter().map(|row| FrameRef { index: row["index"].as_u64().unwrap() as u32, asset_id: row["asset"].as_str().unwrap().into(), ..Default::default() }).collect(), ..Default::default() });
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(905), Generation(1), grant(), || Some(1), u64::MAX, 1 << 20);
    for (row, expected) in [(0, "photo:first"), (1, "photo:replacement")] {
        let mut cursor = CaptureSourceCursor::new(&scene, law["target"].as_u64().unwrap(), row);
        caller.turn(grant(), |cx| {
            let (turn, work) = cx.with_original_effect(grant(), |_, effect| cursor.advance(&scene, effect))?.expect("funded turn");
            let (found, progress) = turn.result?; assert_eq!(found, Some(true)); cx.consume_retained(progress)?; cx.consume_work(work); Ok(())
        }).unwrap();
        assert_eq!(cursor.source(&scene).unwrap().unwrap().asset_id, expected);
    }
    let mut wrong = CaptureSourceCursor::new(&scene, 8, 1);
    caller.turn(grant(), |cx| { let (turn, work) = cx.with_original_effect(grant(), |_, effect| wrong.advance(&scene, effect))?.expect("funded turn"); let (found, progress) = turn.result?; assert_eq!(found, Some(false)); cx.consume_retained(progress)?; cx.consume_work(work); Ok(()) }).unwrap();
    assert!(wrong.source(&scene).unwrap().is_none()); caller.retire(grant());
}
