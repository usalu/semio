//! 🧪️ A paid Play header handoff keeps the original projection and exact typed Arc.

use super::Puzzle2dPlaySnapshot;
use crate::Puzzle2dSnapshot;
use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep};
use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::testkit as custody;
use std::sync::Arc;

#[test]
fn paid_play_publication_preserves_original_and_moves_the_exact_arc() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("play-publication.json")).unwrap();
    let original=Puzzle2dPlaySnapshot::from_typed(Puzzle2dSnapshot::default());
    let original_projection=original.value() as *const _;
    let candidate=Arc::new(Puzzle2dSnapshot::default());let identity=Arc::as_ptr(&candidate);
    let mut source=Some(candidate);let mut output=None;
    let (demand,work)=Puzzle2dPlaySnapshot::publish_typed_demand();assert_eq!(work,1);
    let permit=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
    let mut short=permit;short.maximum_copy_bytes-=1;
    let (turn,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||custody::run(short,|effect|Puzzle2dPlaySnapshot::publish_typed_from(&mut source,&mut output,effect)));
    assert!(matches!(turn.result.unwrap(),RetainedCloneStep::Progress(progress) if progress==RetainedCloneProgress::default()));assert_eq!(turn.work,0);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
    assert_eq!(source.is_some(),fixture["cases"][0]["sourceRetained"].as_bool().unwrap());assert_eq!(output.is_some(),fixture["cases"][0]["outputPresent"].as_bool().unwrap());
    let (turn,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||custody::run(permit,|effect|Puzzle2dPlaySnapshot::publish_typed_from(&mut source,&mut output,effect)));
    let RetainedCloneStep::Complete(progress)=turn.result.unwrap() else{panic!("funded play publication stalled")};
    assert_eq!(turn.work,u128::from(work));assert_eq!(progress.copied_bytes,demand.copy_bytes);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
    assert_eq!(source.is_some(),fixture["cases"][1]["sourceRetained"].as_bool().unwrap());assert_eq!(output.is_some(),fixture["cases"][1]["outputPresent"].as_bool().unwrap());
    let output=output.unwrap();assert_eq!(Arc::as_ptr(&output.typed),identity);assert!(output.value.get().is_none());assert_eq!(original.value() as *const _,original_projection);assert_ne!(Arc::as_ptr(&original.typed),identity);
}
