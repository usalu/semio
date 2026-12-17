use crate::compressed::CompressedClipboardPng;
use semio_framework_pixels::{BlockingTurns, EffectTurns};
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 8192, maximum_capacity_bytes: 524_288, maximum_release_bytes: 524_288, maximum_depth: 128 }
}

fn input(width: usize, height: usize, offset: usize) -> u8 {
    let row = width * 4 + 1;
    let y = offset / row;
    let column = offset % row;
    assert!(y < height);
    if column == 0 { return 0; }
    let x = (column - 1) / 4;
    match (column - 1) % 4 {
        0 => (17 * (x % 16)) as u8,
        1 => (17 * (y % 16)) as u8,
        2 => (17 * ((x ^ y) % 16)) as u8,
        _ => (17 * ((x + 3 * y) % 16)) as u8,
    }
}

fn close(work: &mut CompressedClipboardPng, turns: &mut BlockingTurns) {
    work.cancel();
    for _ in 0..200_000 {
        if work.terminal_is_empty() { return; }
        if let RetainedWorkPoll::Complete(turn) = turns.turn(grant(), |effect| work.close_step(4096, effect)).unwrap() { turn.result.unwrap(); }
    }
    panic!("retirement did not finish");
}

fn produce(id: &str, width: usize, height: usize) {
    let mut work = CompressedClipboardPng::new(width as u32, height as u32, 524_288, 524_288).unwrap();
    let mut turns = BlockingTurns::new(254);
    let (mut pending, mut cursor) = (None, 0usize);
    let total = (width * 4 + 1) * height;
    for turn in 0..100_000_000 {
        if pending.is_none() && cursor < total { pending = Some(input(width, height, cursor)); cursor += 1; }
        let complete = cursor == total && pending.is_none();
        let step = turns.turn(grant(), |effect| work.advance(&mut pending, complete, effect)).unwrap().unwrap();
        assert!(step.progress().fits(grant()));
        if turn == 10_000 { eprintln!("{id}: turn {turn}, cursor {cursor}/{total}, pending {pending:?}, complete {complete}, progress {:?}, demand {:?}, grant {:?}", step.progress(), work.demands().unwrap(), grant()); }
        if work.output_ready() { break; }
    }
    assert!(work.output_ready());
    let (png, receipt) = work.take_output(grant()).unwrap();
    assert!(receipt.fits(grant()));
    let mut hex = String::with_capacity(png.len() * 2);
    use std::fmt::Write;
    for byte in png { write!(&mut hex, "{byte:02x}").unwrap(); }
    println!("PNG_{id}:{hex}");
    close(&mut work, &mut turns);
}

#[test]
fn small_and_large_pngs_for_independent_decoder() {
    produce("small", 7, 5);
    produce("large", 1024, 1024);
}

#[test]
fn cancelled_partial_input_retires_under_funded_grants() {
    let mut work = CompressedClipboardPng::new(1024, 1024, 524_288, 524_288).unwrap();
    let mut turns = BlockingTurns::new(254);
    let (mut pending, mut cursor) = (None, 0usize);
    for _ in 0..30_000 {
        if pending.is_none() { pending = Some(input(1024, 1024, cursor)); cursor += 1; }
        turns.turn(grant(), |effect| work.advance(&mut pending, false, effect)).unwrap().unwrap();
    }
    assert!(!work.output_ready());
    close(&mut work, &mut turns);
}

#[test]
fn denied_allocation_leaves_input_unconsumed() {
    let mut work = CompressedClipboardPng::new(7, 5, 524_288, 524_288).unwrap();
    let mut turns = BlockingTurns::new(1 << 20);
    let mut pending = Some(0);
    let denied = RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 0 };
    let step = turns.turn(denied, |effect| work.advance(&mut pending, false, effect)).unwrap().unwrap();
    assert_eq!(step.progress(), Default::default());
    assert_eq!(pending, Some(0));
    close(&mut work, &mut turns);
}
