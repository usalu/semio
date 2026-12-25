use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step, default_now_us, receive_original_retained_work};
use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, retained_clone::RetainedCloneSource, retirement::controlled::ControlledRetirement};

const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };

#[test]
fn frame_section_writes_canonical_rows_into_the_shared_packet_buffer() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let ids = vec![fixture["typedPacket"]["frames"][0]["id"].as_str().unwrap().to_owned()];
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(737), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
    let mut selection = PagedSelection::new(false);
    for _ in 0..100_000 { if caller.turn(GRANT, |cx| selection.step(&document, "page-1", &ids, cx)).unwrap() { break; } }
    assert!(selection.complete());
    let mut admission = RetainedCloneSource::<LayoutSnapshot>::admission_owned(document, ()); let mut source = None;
    for _ in 0..128 {
        if admission.terminal_is_empty() { break; }
        caller.turn(GRANT, |cx| { let grant = cx.retained_grant();
            if let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| match admission.phase() { "projectionStart" => admission.project_owned(effect), "ready" => admission.take_output(&mut source, effect), _ => admission.advance(effect) })? { receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work })?; } Ok(())
        }).unwrap();
    }
    assert!(admission.terminal_is_empty()); let mut source = source.unwrap();
    let mut packet = PacketBytes::<65536>::default();
    for delimiter in [br#"{"schema":"layout.clipboard.v1","frames":["#.as_slice()] {
        let mut offset = 0;
        for _ in 0..256 { if caller.turn(GRANT, |cx| packet.append(delimiter, &mut offset, cx)).unwrap() { break; } }
        assert_eq!(offset, delimiter.len());
    }
    let mut section = FrameSection::default(); let mut done = false;
    let mut foreign_caller = OriginalJobFixtureCaller::admit(OperationId(738), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
    { let original = source.try_borrow().unwrap(); assert!(foreign_caller.turn(GRANT, |cx| section.step(original, &selection, &mut packet, cx)).is_err()); }
    foreign_caller.retire(STOCK);
    for _ in 0..128 { let original = source.try_borrow().unwrap(); caller.turn(GRANT, |cx| section.step(original, &selection, &mut packet, cx)).unwrap(); if section.source.is_some() { break; } }
    assert!(section.source.is_some());
    let foreign_document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let mut foreign_admission = RetainedCloneSource::<LayoutSnapshot>::admission_owned(foreign_document, ()); let mut foreign = None;
    for _ in 0..128 {
        if foreign_admission.terminal_is_empty() { break; }
        caller.turn(GRANT, |cx| { let grant = cx.retained_grant();
            if let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| match foreign_admission.phase() { "projectionStart" => foreign_admission.project_owned(effect), "ready" => foreign_admission.take_output(&mut foreign, effect), _ => foreign_admission.advance(effect) })? { receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work })?; } Ok(())
        }).unwrap();
    }
    assert!(foreign_admission.terminal_is_empty()); let mut foreign = foreign.unwrap();
    let mut refused = false;
    for _ in 0..128 { let original = foreign.try_borrow().unwrap(); if caller.turn(GRANT, |cx| section.step(original, &selection, &mut packet, cx)).is_err() { refused = true; break; } }
    assert!(refused);
    for _ in 0..4096 { if foreign.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, foreign.next_close_demand(body)?, |effect| foreign.close_step(body, effect))?; Ok(()) }).unwrap(); } assert!(foreign.terminal_is_empty());
    for _ in 0..100_000 {
        let original = source.try_borrow().unwrap();
        if caller.turn(GRANT, |cx| section.step(original, &selection, &mut packet, cx)).unwrap() { done = true; break; }
    }
    assert!(done);
    let suffix = br#"],"stories":[],"links":[],"paragraphStyles":[],"characterStyles":[],"groups":[]}"#;
    let mut offset = 0; for _ in 0..256 { if caller.turn(GRANT, |cx| packet.append(suffix, &mut offset, cx)).unwrap() { break; } } assert_eq!(offset, suffix.len());
    let mut text = None; for _ in 0..100_000 { if let Some(value) = caller.turn(GRANT, |cx| packet.finish(cx)).unwrap() { text = Some(value); break; } }
    let value: serde_json::Value = serde_json::from_str(text.as_ref().unwrap()).unwrap();
    assert_eq!(value["schema"], fixture["typedPacket"]["schema"]); assert_eq!(value["frames"][0]["id"], fixture["typedPacket"]["frames"][0]["id"]); assert_eq!(value["frames"].as_array().unwrap().len(), 1);
    let mut text = ControlledRetirement::retain(text.take().unwrap());
    for _ in 0..4096 { if text.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, text.next_demand(body)?, |effect| text.step(body, effect))?; Ok(()) }).unwrap(); } assert!(text.terminal_is_empty());
    section.begin_close(); for _ in 0..4096 { if section.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| section.close(cx)).unwrap(); } assert!(section.terminal_is_empty());
    let mut interrupted = FrameSection::default(); let mut partial = PacketBytes::<65536>::default();
    for _ in 0..100_000 { let original = source.try_borrow().unwrap(); caller.turn(GRANT, |cx| interrupted.step(original, &selection, &mut partial, cx)).unwrap(); if !interrupted.row.is_empty() { break; } }
    assert!(!interrupted.row.is_empty()); interrupted.begin_close();
    let mut foreign_close = OriginalJobFixtureCaller::admit(OperationId(739), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
    assert!(foreign_close.retirement_turn(GRANT, |cx| interrupted.close(cx)).is_err());
    assert!(!interrupted.terminal_is_empty()); foreign_close.retire(STOCK);
    caller.cancel().cancel_now();
    for _ in 0..4096 { if interrupted.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| interrupted.close(cx)).unwrap(); } assert!(interrupted.terminal_is_empty());
    let mut partial = ControlledRetirement::new(partial).unwrap_or_else(|_| panic!("partial packet retirement"));
    for _ in 0..4096 { if partial.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| { let demand = partial.selected_demand(4096)?; close_original_effect_step(cx, demand, |effect| partial.step(4096, effect))?; Ok(()) }).unwrap(); } assert!(partial.terminal_is_empty());
    let mut packet = ControlledRetirement::new(packet).unwrap_or_else(|_| panic!("packet retirement"));
    for _ in 0..4096 { if packet.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| { let demand = packet.selected_demand(4096)?; close_original_effect_step(cx, demand, |effect| packet.step(4096, effect))?; Ok(()) }).unwrap(); } assert!(packet.terminal_is_empty());
    let mut selection = ControlledRetirement::new(selection).unwrap_or_else(|_| panic!("selection retirement"));
    for _ in 0..4096 { if selection.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| { let demand = selection.selected_demand(4096)?; close_original_effect_step(cx, demand, |effect| selection.step(4096, effect))?; Ok(()) }).unwrap(); } assert!(selection.terminal_is_empty());
    for _ in 0..4096 { if source.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, source.next_close_demand(body)?, |effect| source.close_step(body, effect))?; Ok(()) }).unwrap(); } assert!(source.terminal_is_empty()); caller.retire(STOCK);
}
