use super::*;
use crate::selection::PagedSelection;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step, default_now_us};
use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};

const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };

#[test]
fn paged_reference_scan_reads_original_frames_in_selection_order() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let ids = document.pages[0].frames.iter().map(|frame| frame.id().to_owned()).collect::<Vec<_>>();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(735), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
    let mut selection = PagedSelection::new(false);
    for _ in 0..100_000 { if caller.turn(GRANT, |cx| selection.step(&document, "page-1", &ids, cx)).unwrap() { break; } }
    assert!(selection.complete());
    let mut scan = PagedReferences::default();
    let mut frames = Vec::new(); let mut stories = Vec::new(); let mut links = Vec::new(); let mut complete = false;
    for _ in 0..100_000 {
        match caller.turn(GRANT, |cx| scan.step(&document, &selection, cx)).unwrap() {
            Some(ReferenceStep::Frame(index)) => frames.push(index),
            Some(ReferenceStep::Story(index)) => { let semio_s_artifact_layout_layout_model::Frame::Text { story_id, .. } = &document.pages[0].frames[index] else { panic!("story frame") }; stories.push(story_id.clone()); },
            Some(ReferenceStep::Link(index)) => { let semio_s_artifact_layout_layout_model::Frame::Image { link_id, .. } = &document.pages[0].frames[index] else { panic!("image frame") }; links.push(link_id.clone()); },
            Some(ReferenceStep::Complete) => { complete = true; break; },
            None => {},
        }
    }
    assert!(complete);
    assert_eq!(frames, (0..document.pages[0].frames.len()).collect::<Vec<_>>());
    assert_eq!(stories, serde_json::from_value::<Vec<String>>(fixture["expectedStoryRefs"].clone()).unwrap());
    assert_eq!(links, serde_json::from_value::<Vec<String>>(fixture["expectedImageRefs"].clone()).unwrap());
    let mut owner = ControlledRetirement::new(selection).unwrap_or_else(|_| panic!("selection retirement"));
    for _ in 0..4096 {
        if owner.terminal_is_empty() { break; }
        caller.retirement_turn(GRANT, |cx| { let demand = owner.selected_demand(4096)?; close_original_effect_step(cx, demand, |effect| owner.step(4096, effect))?; Ok(()) }).unwrap();
    }
    assert!(owner.terminal_is_empty()); caller.retire(STOCK);
}
