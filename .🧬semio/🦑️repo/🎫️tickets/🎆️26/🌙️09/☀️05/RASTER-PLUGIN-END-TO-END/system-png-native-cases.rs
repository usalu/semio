use crate::{decode::ClipboardPngInput, placement::{pasted_affine, source_pixel_affine}, system_png};
use semio_framework::kernel::PastePlacement;
use semio_framework_pixels::{BlockingTurns, EffectTurns, png_decoding::{PngDecodeInput, PngDecodeJob}};
use semio_framework_value::{DslValue, RetainedCloneGrant, RetainedWorkPoll, retirement::controlled::ControlledRetirement};

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 1_048_576, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 64 }
}

fn close_input(input: &mut ClipboardPngInput, turns: &mut BlockingTurns) {
    input.cancel();
    for _ in 0..1000 {
        if input.terminal_is_empty() { return; }
        if let RetainedWorkPoll::Complete(turn) = turns.turn(grant(), |effect| input.close_step(8192, effect)).unwrap() { turn.result.unwrap(); }
    }
    panic!("clipboard input retirement stalled");
}

pub fn run() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("system-png-clipboard.fixture.json")).unwrap();
    let fragment = DslValue::from(&fixture["valid"]["fragment"]);
    let bytes = system_png::validate(&fragment, 1_258_291).unwrap();
    assert!(ClipboardPngInput::new(bytes, 111).is_err());
    let mut input = ClipboardPngInput::new(bytes, 1_258_291).unwrap();
    let mut turns = BlockingTurns::new(254);
    for _ in 0..1000 {
        if input.ready() { break; }
        turns.turn(grant(), |effect| input.advance(bytes, effect)).unwrap().unwrap();
    }
    assert!(input.ready());
    let encoded = input.ready_source().unwrap().take().unwrap();
    assert!(input.terminal_is_empty());
    let mut png = PngDecodeJob::new(PngDecodeInput { data: encoded, max_pixels: 16_777_216, max_bytes: 1_258_291, max_chunks: 65_536 }).map_err(|error| error.0).unwrap();
    for _ in 0..10000 {
        if png.progress().done { break; }
        turns.turn(grant(), |effect| png.advance(effect)).unwrap().unwrap();
    }
    let image = png.result().unwrap();
    assert_eq!((image.width, image.height), (3, 2));
    let expected: Vec<u8> = serde_json::from_value(fixture["valid"]["rgba"].clone()).unwrap();
    assert_eq!(image.pixels, expected);
    let source = source_pixel_affine([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], [3, 2], [3, 2]).unwrap();
    assert_eq!(pasted_affine(&PastePlacement::default(), source, [0, 0], 3, 2), Some([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]));
    let mut close = ControlledRetirement::retain(png);
    for _ in 0..10000 {
        if close.terminal_is_empty() { break; }
        if let RetainedWorkPoll::Complete(turn) = turns.turn(grant(), |effect| close.step(8192, effect)).unwrap() { turn.result.unwrap(); }
    }
    assert!(close.terminal_is_empty());
    let mut invalid = fixture["valid"]["fragment"].clone();
    invalid["packBytes"] = fixture["refusals"].as_array().unwrap().iter().find(|row| row["id"] == "non-byte").unwrap()["changes"]["packBytes"].clone();
    let invalid = DslValue::from(&invalid);
    let bytes = system_png::validate(&invalid, 1_258_291).unwrap();
    let mut input = ClipboardPngInput::new(bytes, 1_258_291).unwrap();
    let mut refused = false;
    for _ in 0..1000 {
        if turns.turn(grant(), |effect| input.advance(bytes, effect)).unwrap().is_err() { refused = true; break; }
    }
    assert!(refused);
    close_input(&mut input, &mut turns);
    let bytes = system_png::validate(&fragment, 1_258_291).unwrap();
    let mut input = ClipboardPngInput::new(bytes, 1_258_291).unwrap();
    turns.turn(grant(), |effect| input.advance(bytes, effect)).unwrap().unwrap();
    close_input(&mut input, &mut turns);
    println!("System PNG bounded input, native decode, exact RGBA, centered placement and retirement passed");
}
