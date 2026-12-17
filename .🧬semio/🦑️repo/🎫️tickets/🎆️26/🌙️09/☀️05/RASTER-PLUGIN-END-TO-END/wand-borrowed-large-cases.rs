use crate::{candidate::BorrowedFlood, spec::Frame};
use semio_framework_pixels::{BlockingTurns, EffectTurns};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetainedWorkPoll, retirement::controlled::ControlledRetirement};
use std::sync::Arc;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 1_048_576, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 64 }
}

pub fn run() {
    let source = Arc::new(Frame(vec![77; 512 * 512 * 4], [512, 512]));
    let mut turns = BlockingTurns::new(254);
    let (mut flood, birth) = turns.turn(grant(), |effect| BorrowedFlood::admit(&source, 512, 512, [0, 0], 0, effect)).unwrap().unwrap().unwrap();
    assert_eq!(birth.retained_capacity_bytes, 0);
    let (mut steps, mut copied, mut capacity) = (0usize, 0usize, 0usize);
    loop {
        steps += 1;
        assert!(steps < 100_000);
        let step = turns.turn(grant(), |effect| flood.advance(&source, None, effect)).unwrap().unwrap();
        let progress = step.progress();
        copied += progress.copied_bytes;
        capacity += progress.retained_capacity_bytes;
        if matches!(step, RetainedCloneStep::Complete(_)) { break; }
    }
    assert_eq!(flood.result().unwrap().len(), 512 * 512);
    assert!(flood.result().unwrap().iter().all(|value| *value == 255));
    assert_eq!(flood.result_bounds().unwrap(), Some(0..512 * 512));
    assert_eq!(capacity, 512 * 512 * 6);
    drop(source);
    let mut close = ControlledRetirement::retain(flood);
    let mut released = 0usize;
    for _ in 0..100_000 {
        if close.terminal_is_empty() { break; }
        if let RetainedWorkPoll::Complete(turn) = turns.turn(grant(), |effect| close.step(8192, effect)).unwrap() {
            released += turn.result.unwrap().progress().released_bytes;
        }
    }
    assert!(close.terminal_is_empty());
    assert!(released >= capacity + 512 * 512 * 4);
    println!("512x512 full borrowed flood: {steps} steps, {copied} copied, {capacity} scratch capacity, {released} retired incl. last source");
}
