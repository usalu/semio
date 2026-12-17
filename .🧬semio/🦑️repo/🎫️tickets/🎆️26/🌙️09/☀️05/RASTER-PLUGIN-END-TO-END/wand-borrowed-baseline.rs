use semio_framework_pixels::{BlockingTurns, EffectTurns, RasterImage, editing::PixelFloodSelectionJob};
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll, retirement::controlled::ControlledRetirement};
use std::sync::Arc;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 1_048_576, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 64 }
}

fn retire(job: PixelFloodSelectionJob) {
    let mut close = ControlledRetirement::retain(job);
    let mut turns = BlockingTurns::new(254);
    for _ in 0..100_000 {
        if close.terminal_is_empty() { return; }
        if let RetainedWorkPoll::Complete(turn) = turns.turn(grant(), |effect| close.step(8192, effect)).unwrap() { turn.result.unwrap(); }
    }
    panic!("flood retirement stalled");
}

pub fn run() {
    let fixture: serde_json::Value = serde_json::from_str(crate::FIXTURE).unwrap();
    for row in fixture["floodSelections"].as_array().unwrap() {
        let width = row["image"]["width"].as_u64().unwrap() as u32;
        let height = row["image"]["height"].as_u64().unwrap() as u32;
        let pixels: Vec<u8> = serde_json::from_value(row["image"]["pixels"].clone()).unwrap();
        let expected: Vec<u8> = serde_json::from_value(row["expected"].clone()).unwrap();
        let selection: Option<Vec<u8>> = row.get("selection").map(|value| serde_json::from_value(value.clone()).unwrap());
        let source = Arc::new(RasterImage { width, height, pixels });
        for budget in [1, 2, 32] {
            let mut job = PixelFloodSelectionJob::new(source.clone(), row["seed"][0].as_u64().unwrap() as u32, row["seed"][1].as_u64().unwrap() as u32, row["tolerance"].as_u64().unwrap() as u8).unwrap();
            job.reserve_queue().unwrap();
            let mut done = false;
            for _ in 0..10000 {
                let progress = job.advance_selected(budget, selection.as_deref()).unwrap();
                assert!(job.last_work_units() <= budget);
                if progress.done { done = true; break; }
            }
            assert!(done);
            assert_eq!(job.result().unwrap(), expected, "{}", row["name"]);
            retire(job);
            assert_eq!(Arc::strong_count(&source), 1);
        }
        let mut interrupted = PixelFloodSelectionJob::new(source.clone(), row["seed"][0].as_u64().unwrap() as u32, row["seed"][1].as_u64().unwrap() as u32, row["tolerance"].as_u64().unwrap() as u8).unwrap();
        interrupted.reserve_queue().unwrap();
        interrupted.advance_selected(1, selection.as_deref()).unwrap();
        retire(interrupted);
        assert_eq!(Arc::strong_count(&source), 1);
    }
    let mask_law: serde_json::Value = serde_json::from_str(include_str!("wand-borrowed-mask.fixture.json")).unwrap();
    let raw: Vec<[u8; 4]> = serde_json::from_value(mask_law["rgba"].clone()).unwrap();
    let coverage: Vec<u8> = raw.iter().map(|pixel| semio_framework_pixels::compositing::layers::mask_coverage(*pixel)).collect();
    assert_eq!(coverage, serde_json::from_value::<Vec<u8>>(mask_law["normalizedCoverage"].clone()).unwrap());
    let pixels = coverage.into_iter().flat_map(|coverage| [255, 255, 255, coverage]).collect();
    let source = Arc::new(RasterImage { width: 3, height: 1, pixels });
    let mut mask = PixelFloodSelectionJob::new(source, 0, 0, 0).unwrap();
    mask.reserve_queue().unwrap();
    while !mask.advance(1).unwrap().done {}
    assert_eq!(mask.result().unwrap(), serde_json::from_value::<Vec<u8>>(mask_law["expectedFlood"].clone()).unwrap());
    retire(mask);
    let mut blank = PixelFloodSelectionJob::uniform(3, 1, [0; 4], 0, 0, 0).unwrap();
    blank.reserve_queue().unwrap();
    while !blank.advance(1).unwrap().done {}
    assert_eq!(blank.result().unwrap(), serde_json::from_value::<Vec<u8>>(mask_law["blankPixelExpectedFlood"].clone()).unwrap());
    retire(blank);
    println!("Existing flood corpus passed small work budgets, partial retirement and source lease checks");
}
