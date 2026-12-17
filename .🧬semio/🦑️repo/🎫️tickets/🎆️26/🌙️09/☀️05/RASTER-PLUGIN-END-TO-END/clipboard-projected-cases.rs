use crate::projected::ProjectedClipboardPng;
use semio_framework_pixels::{BlockingTurns, EffectTurns, editing::PixelRect};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetainedWorkPoll};

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 8192, maximum_capacity_bytes: 524_288, maximum_release_bytes: 524_288, maximum_depth: 128 }
}

fn pixels(width: usize, height: usize) -> Vec<u8> {
    let mut result = Vec::with_capacity(width * height * 4);
    for y in 0..height { for x in 0..width {
        result.extend_from_slice(&[(17 * (x % 16)) as u8, (17 * (y % 16)) as u8, (17 * ((x ^ y) % 16)) as u8, (17 * ((x + 3 * y) % 16)) as u8]);
    } }
    result
}

fn close(work: &mut ProjectedClipboardPng, turns: &mut BlockingTurns) {
    work.cancel();
    for _ in 0..200_000 {
        if work.terminal_is_empty() { return; }
        if let RetainedWorkPoll::Complete(turn) = turns.turn(grant(), |effect| work.close_step(4096, effect)).unwrap() { turn.result.unwrap(); }
    }
    panic!("projected producer did not close");
}

fn produce(id: &str, width: u32, height: u32, cancel: bool) {
    let source = pixels(width as usize, height as usize);
    let bounds = PixelRect { x: 0, y: 0, width, height };
    let mut work = ProjectedClipboardPng::new(Some(&source), width, height, bounds, None, 524_288, 524_288).unwrap();
    let mut turns = BlockingTurns::new(254);
    let mut complete = false;
    for turn in 0..100_000_000 {
        let step = turns.turn(grant(), |effect| work.advance(Some(&source), None, effect)).unwrap().unwrap();
        assert!(step.progress().fits(grant()));
        if matches!(step, RetainedCloneStep::Complete(_)) { complete = true; break; }
        if cancel && turn == 100 { break; }
    }
    if cancel { assert!(!complete); close(&mut work, &mut turns); return; }
    assert!(complete);
    let (png, receipt) = work.take_output(grant()).unwrap();
    assert!(receipt.fits(grant()));
    let mut hex = String::with_capacity(png.len() * 2);
    use std::fmt::Write;
    for byte in png { write!(&mut hex, "{byte:02x}").unwrap(); }
    println!("PNG_{id}:{hex}");
    close(&mut work, &mut turns);
}

pub fn run() {
    produce("small", 7, 5, false);
    produce("medium", 512, 512, false);
    produce("large", 1024, 1024, false);
    produce("cancel", 1024, 1024, true);
    println!("projected cancellation retired");
}
