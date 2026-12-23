//! 🧪️ Both clipboard size refusals name the notice the editor can show.
use crate::compressed::CompressedClipboardPng;
use crate::pages::ClipboardPages;
use semio_framework_pixels::{BlockingTurns, EffectTurns};
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 8192, maximum_capacity_bytes: 524_288, maximum_release_bytes: 524_288, maximum_depth: 128 }
}

#[test]
fn every_size_refusal_uses_the_shared_code() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    let number = |value: &serde_json::Value| value.as_u64().expect("a number") as usize;
    let code = fixture["code"].as_str().expect("a code");
    let (width, height) = (number(&fixture["image"]["width"]) as u32, number(&fixture["image"]["height"]) as u32);
    let wire = number(&fixture["wireMaximum"]);
    let refused = CompressedClipboardPng::new(width, height, wire, wire).err().expect("the wire cap refuses");
    assert_eq!(refused.message, code);
    let mut pages = ClipboardPages::new(number(&fixture["pageMaximum"]));
    let refused = pages.append_demands().err().expect("the page cap refuses");
    assert_eq!(refused.message, code);
    pages.cancel();
    let mut turns = BlockingTurns::new(1 << 20);
    for _ in 0..1024 {
        if pages.terminal_is_empty() {
            return;
        }
        if let RetainedWorkPoll::Complete(turn) = turns.turn(grant(), |effect| pages.close_step(4096, effect)).expect("a close turn") {
            turn.result.expect("the pages close");
        }
    }
    panic!("the clipboard pages did not close");
}
