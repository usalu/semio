use crate::{decode::ClipboardPngInput, encode::ClipboardPngWork};
use semio_framework_pixels::{BlockingTurns, EffectTurns, RasterImage};
use semio_framework_value::{DslValue, RetainedCloneGrant, RetainedCloneStep, RetainedWorkPoll, ToValue};
use std::fmt::Write;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 524_288, maximum_release_bytes: 524_288, maximum_depth: 64 }
}

#[test]
fn stored_png_completes_under_the_actual_reserved_fuel_ceiling() {
    let source = RasterImage { width: 7, height: 5, pixels: (0..140).map(|offset| ((offset * 37 + 11) % 256) as u8).collect() };
    let mut work = ClipboardPngWork::new(source, 524_288).unwrap_or_else(|(error, _)| panic!("{error}"));
    let mut turns = BlockingTurns::new(254);
    let mut complete = false;
    for _ in 0..24 {
        let step = turns.turn(grant(), |effect| work.advance(4096, effect)).unwrap().unwrap();
        assert!(step.progress().fits(grant()));
        if matches!(step, RetainedCloneStep::Complete(_)) {
            complete = true;
            break;
        }
    }
    let output = if complete { work.take_output(grant()).map(|result| result.0) } else { None };
    work.cancel();
    for _ in 0..200 {
        if work.terminal_is_empty() { break; }
        if let RetainedWorkPoll::Complete(turn) = turns.turn(grant(), |effect| work.close_step(4096, effect)).unwrap() {
            turn.result.unwrap();
        }
    }
    assert!(work.terminal_is_empty());
    let bytes = output.expect("stored 7×5 PNG must finish with 254 work units per turn");
    let mut hex = String::new();
    for byte in bytes { write!(hex, "{byte:02x}").unwrap(); }
    println!("STORED_PNG:{hex}");
}

#[test]
fn numeric_png_input_crosses_four_kibibytes_and_retires() {
    let source: Vec<DslValue> = (0..4217).map(|index| (index as u64 % 256).to_value()).collect();
    let mut input = ClipboardPngInput::new(&source, 524_288).unwrap();
    let mut turns = BlockingTurns::new(254);
    for _ in 0..24 {
        if input.ready() { break; }
        let step = turns.turn(grant(), |effect| input.advance(&source, effect)).unwrap().unwrap();
        assert!(step.progress().fits(grant()));
    }
    let bytes = input.ready_source().unwrap().as_ref().unwrap();
    assert_eq!(bytes.len(), source.len());
    assert_eq!(bytes.capacity(), source.len());
    assert!(bytes.iter().enumerate().all(|(index, byte)| usize::from(*byte) == (index % 256)));
    input.cancel();
    for _ in 0..64 {
        if input.terminal_is_empty() { break; }
        if let RetainedWorkPoll::Complete(turn) = turns.turn(grant(), |effect| input.close_step(4096, effect)).unwrap() {
            turn.result.unwrap();
        }
    }
    assert!(input.terminal_is_empty());
}
