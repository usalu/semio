use crate::{candidate::BorrowedFlood, raster::RasterFrameBinding};
use semio_framework_pixels::{BlockingTurns, EffectTurns};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetainedWorkPoll, retirement::{RetireOwned, arc_custody::ArcLease, controlled::ControlledRetirement}};
use semio_s_artifact_raster_raster_model::{RasterArtifact, mint_raster_image_child, semio_image_from_rgba8};
use std::sync::Arc;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 1_048_576, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 64 }
}

fn retire<T: RetireOwned>(owner: T) {
    let mut close = ControlledRetirement::retain(owner);
    let mut turns = BlockingTurns::new(254);
    for _ in 0..100_000 {
        if close.terminal_is_empty() { return; }
        if let RetainedWorkPoll::Complete(turn) = turns.turn(grant(), |effect| close.step(8192, effect)).unwrap() { turn.result.unwrap(); }
    }
    panic!("raster authority retirement stalled");
}

pub fn run() {
    let fixture: serde_json::Value = serde_json::from_str(crate::FIXTURE).unwrap();
    let row = &fixture["floodSelections"][0];
    let pixels: Vec<u8> = serde_json::from_value(row["image"]["pixels"].clone()).unwrap();
    let image = semio_image_from_rgba8(3, 2, pixels);
    let mut snapshot = RasterArtifact::default().to_snapshot();
    snapshot.assets.insert("source".into(), mint_raster_image_child("source", &image)).unwrap();
    let snapshot = Arc::new(snapshot);
    let mut turns = BlockingTurns::new(254);
    assert!(turns.turn(grant(), |effect| RasterFrameBinding::admit(&snapshot, "source", [2, 3], effect)).unwrap().is_err());
    assert!(turns.turn(grant(), |effect| RasterFrameBinding::admit(&snapshot, "missing", [3, 2], effect)).unwrap().is_err());
    let denied = turns.turn(RetainedCloneGrant { maximum_copy_bytes: 0, ..grant() }, |effect| RasterFrameBinding::admit(&snapshot, "source", [3, 2], effect)).unwrap().unwrap();
    assert!(denied.is_none());
    let (binding, receipt) = turns.turn(grant(), |effect| RasterFrameBinding::admit(&snapshot, "source", [3, 2], effect)).unwrap().unwrap().unwrap();
    assert_eq!(receipt.retained_capacity_bytes, 0);
    let foreign = Arc::new(snapshot.as_ref().clone());
    assert!(binding.source(&foreign, "source").is_err());
    assert!(binding.source(&snapshot, "missing").is_err());
    let child = binding.source(&snapshot, "source").unwrap();
    let before = Arc::strong_count(&child);
    let denied = turns.turn(RetainedCloneGrant { maximum_copy_bytes: 0, ..grant() }, |effect| BorrowedFlood::admit(child, 3, 2, [2, 0], 0, effect)).unwrap().unwrap();
    assert!(denied.is_none());
    assert_eq!(Arc::strong_count(&child), before);
    let (mut flood, progress) = turns.turn(grant(), |effect| BorrowedFlood::admit(child, 3, 2, [2, 0], 0, effect)).unwrap().unwrap().unwrap();
    assert_eq!(progress.retained_capacity_bytes, 0);
    let denied = turns.turn(RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant() }, |effect| flood.advance(child, None, effect)).unwrap().unwrap();
    assert_eq!(denied.progress(), Default::default());
    let mut done = false;
    for _ in 0..1000 {
        let current = binding.source(&snapshot, "source").unwrap();
        let step = turns.turn(grant(), |effect| flood.advance(current, None, effect)).unwrap().unwrap();
        if matches!(step, RetainedCloneStep::Complete(_)) { done = true; break; }
    }
    assert!(done);
    let expected: Vec<u8> = serde_json::from_value(row["expected"].clone()).unwrap();
    assert_eq!(flood.result().unwrap(), expected);
    assert_eq!(flood.result_bounds().unwrap(), Some(2..6));
    retire(flood);
    retire(binding);
    retire(ArcLease::new(foreign));
    retire(ArcLease::new(snapshot));
    println!("Raster snapshot and original materialized child authority passed");
}
