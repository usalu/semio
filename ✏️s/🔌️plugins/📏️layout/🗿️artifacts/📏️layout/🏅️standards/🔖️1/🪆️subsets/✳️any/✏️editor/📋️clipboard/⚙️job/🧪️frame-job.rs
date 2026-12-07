use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step, default_now_us, receive_original_retained_work};
use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, retained_clone::RetainedCloneSource, retirement::controlled::ControlledRetirement};

const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };

#[test]
fn frame_job_keeps_its_selection_and_releases_it_after_mid_row_close() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let ids = vec![fixture["typedPacket"]["frames"][0]["id"].as_str().unwrap().to_owned()];
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(740), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
    let mut admission = RetainedCloneSource::<LayoutSnapshot>::admission_owned(document, ()); let mut source = None;
    for _ in 0..128 { if admission.terminal_is_empty() { break; } caller.turn(GRANT, |cx| { let grant = cx.retained_grant(); if let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| match admission.phase() { "projectionStart" => admission.project_owned(effect), "ready" => admission.take_output(&mut source, effect), _ => admission.advance(effect) })? { receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work })?; } Ok(()) }).unwrap(); }
    assert!(admission.terminal_is_empty()); let mut source = source.unwrap();
    let mut input_admission = RetainedCloneSource::<Vec<String>>::admission_owned(ids, ()); let mut input = None;
    for _ in 0..128 { if input_admission.terminal_is_empty() { break; } caller.turn(GRANT, |cx| { let grant = cx.retained_grant(); if let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| match input_admission.phase() { "projectionStart" => input_admission.project_owned(effect), "ready" => input_admission.take_output(&mut input, effect), _ => input_admission.advance(effect) })? { receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work })?; } Ok(()) }).unwrap(); }
    assert!(input_admission.terminal_is_empty()); let mut input = input.unwrap();
    let mut job = None; for _ in 0..128 { if let Some(owner) = caller.turn(GRANT, |cx| FrameSelectionJob::admit(false, cx)).unwrap() { job = Some(owner); break; } }
    let mut job = job.expect("funded frame job"); let mut packet = PacketBytes::<65536>::default();
    for _ in 0..100_000 { let original = source.try_borrow().unwrap(); let selection = input.try_borrow().unwrap().project(0, |ids| ids.as_slice()); caller.turn(GRANT, |cx| job.step(original, "page-1", selection, &mut packet, cx)).unwrap(); if job.input.is_some() { break; } }
    assert!(job.input.is_some());
    let alternate = vec![fixture["typedPacket"]["frames"][0]["id"].as_str().unwrap().to_owned()];
    let mut other_admission = RetainedCloneSource::<Vec<String>>::admission_owned(alternate, ()); let mut other = None;
    for _ in 0..128 { if other_admission.terminal_is_empty() { break; } caller.turn(GRANT, |cx| { let grant = cx.retained_grant(); if let Some((turn, work)) = cx.with_original_effect(grant, |_, effect| match other_admission.phase() { "projectionStart" => other_admission.project_owned(effect), "ready" => other_admission.take_output(&mut other, effect), _ => other_admission.advance(effect) })? { receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work })?; } Ok(()) }).unwrap(); }
    assert!(other_admission.terminal_is_empty()); let mut other = other.unwrap(); let mut rejected = false;
    for _ in 0..128 { let original = source.try_borrow().unwrap(); let alternate = other.try_borrow().unwrap().project(0, |ids| ids.as_slice()); if caller.turn(GRANT, |cx| job.step(original, "page-1", alternate, &mut packet, cx)).is_err() { rejected = true; break; } }
    assert!(rejected);
    for _ in 0..4096 { if other.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, other.next_close_demand(body)?, |effect| other.close_step(body, effect))?; Ok(()) }).unwrap(); } assert!(other.terminal_is_empty());
    for _ in 0..100_000 { let original = source.try_borrow().unwrap(); let selection = input.try_borrow().unwrap().project(0, |ids| ids.as_slice()); caller.turn(GRANT, |cx| job.step(original, "page-1", selection, &mut packet, cx)).unwrap(); if job.section.row_active() { break; } }
    assert!(job.section.row_active());
    let mut done = false;
    for _ in 0..100_000 { let original = source.try_borrow().unwrap(); let selection = input.try_borrow().unwrap().project(0, |ids| ids.as_slice()); if caller.turn(GRANT, |cx| job.step(original, "page-1", selection, &mut packet, cx)).unwrap() { done = true; break; } }
    assert!(done);
    let mut text = None; for _ in 0..100_000 { if let Some(value) = caller.turn(GRANT, |cx| packet.finish(cx)).unwrap() { text = Some(value); break; } }
    let row: serde_json::Value = serde_json::from_str(text.as_ref().unwrap()).unwrap();
    assert_eq!(row["id"], fixture["typedPacket"]["frames"][0]["id"]);
    let mut text = ControlledRetirement::retain(text.take().unwrap());
    for _ in 0..4096 { if text.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, text.next_demand(body)?, |effect| text.step(body, effect))?; Ok(()) }).unwrap(); } assert!(text.terminal_is_empty());
    job.begin_close(); for _ in 0..100_000 { if job.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| job.close(cx)).unwrap(); } assert!(job.terminal_is_empty());
    let mut packet = ControlledRetirement::new(packet).unwrap_or_else(|_| panic!("completed packet retirement"));
    for _ in 0..4096 { if packet.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| { let demand = packet.selected_demand(4096)?; close_original_effect_step(cx, demand, |effect| packet.step(4096, effect))?; Ok(()) }).unwrap(); } assert!(packet.terminal_is_empty());
    let mut job = None; for _ in 0..128 { if let Some(owner) = caller.turn(GRANT, |cx| FrameSelectionJob::admit(false, cx)).unwrap() { job = Some(owner); break; } }
    let mut job = job.expect("second funded frame job"); let mut packet = PacketBytes::<65536>::default();
    for _ in 0..100_000 { let original = source.try_borrow().unwrap(); let selection = input.try_borrow().unwrap().project(0, |ids| ids.as_slice()); caller.turn(GRANT, |cx| job.step(original, "page-1", selection, &mut packet, cx)).unwrap(); if job.section.row_active() { break; } }
    assert!(job.section.row_active()); job.begin_close(); caller.cancel().cancel_now();
    for _ in 0..100_000 { if job.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| job.close(cx)).unwrap(); } assert!(job.terminal_is_empty());
    let mut packet = ControlledRetirement::new(packet).unwrap_or_else(|_| panic!("packet retirement"));
    for _ in 0..4096 { if packet.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| { let demand = packet.selected_demand(4096)?; close_original_effect_step(cx, demand, |effect| packet.step(4096, effect))?; Ok(()) }).unwrap(); } assert!(packet.terminal_is_empty());
    for _ in 0..4096 { if input.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, input.next_close_demand(body)?, |effect| input.close_step(body, effect))?; Ok(()) }).unwrap(); } assert!(input.terminal_is_empty());
    for _ in 0..4096 { if source.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, source.next_close_demand(body)?, |effect| source.close_step(body, effect))?; Ok(()) }).unwrap(); } assert!(source.terminal_is_empty()); caller.retire(STOCK);
}
