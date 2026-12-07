use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step, default_now_us, receive_original_retained_work};
use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, retained_clone::RetainedCloneSource};

const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };

#[test]
fn paged_frame_projection_encodes_original_image_dependency() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let index = document.pages[0].frames.iter().position(|frame| frame.id() == "frame-image-1").unwrap();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(736), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
    let mut admission = RetainedCloneSource::<LayoutSnapshot>::admission_owned(document, ());
    let mut source = None;
    for _ in 0..128 {
        if admission.terminal_is_empty() { break; }
        caller.turn(GRANT, |cx| {
            let grant = cx.retained_grant();
            if let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| match admission.phase() {
                "projectionStart" => admission.project_owned(effect),
                "ready" => admission.take_output(&mut source, effect),
                _ => admission.advance(effect),
            })? { receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work })?; }
            Ok(())
        }).unwrap();
    }
    assert!(admission.terminal_is_empty());
    let mut source = source.unwrap();
    let mut row = BorrowedRowEncoder::default();
    for _ in 0..128 {
        let original = source.try_borrow().unwrap();
        if caller.turn(GRANT, |cx| bind_frame(original, 0, index, &mut row, cx)).unwrap() { break; }
    }
    assert!(!row.is_empty());
    let mut output = Vec::new(); let mut scratch = [0; 32]; let mut complete = false;
    for _ in 0..100_000 {
        let part = caller.turn(GRANT, |cx| row.advance(&mut scratch, cx)).unwrap();
        output.extend_from_slice(&scratch[..part.written]);
        if part.done { complete = true; break; }
    }
    assert!(complete); assert!(row.is_empty());
    let value: serde_json::Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(value["id"], "frame-image-1");
    assert_eq!(value["linkId"], fixture["expectedImageRefs"][0]);
    for _ in 0..4096 {
        if source.terminal_is_empty() { break; }
        caller.retirement_turn(GRANT, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, source.next_close_demand(body)?, |effect| source.close_step(body, effect))?; Ok(()) }).unwrap();
    }
    assert!(source.terminal_is_empty()); caller.retire(STOCK);
}
