use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step, default_now_us, receive_original_retained_work};
use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, retained_clone::RetainedCloneSource, retirement::controlled::ControlledRetirement};
use semio_s_artifact_layout_layout_model::Frame;

const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };


fn retained_document(caller: &mut OriginalJobFixtureCaller, document: LayoutSnapshot, grant: RetainedCloneGrant) -> RetainedCloneSource<LayoutSnapshot> {
    let mut admission = RetainedCloneSource::<LayoutSnapshot>::admission_owned(document, ()); let mut source = None;
    for _ in 0..128 { if admission.terminal_is_empty() { break; } caller.turn(grant, |cx| { let issued = cx.retained_grant(); if let Some((turn, work)) = cx.with_original_effect(issued, |_, effect| match admission.phase() { "projectionStart" => admission.project_owned(effect), "ready" => admission.take_output(&mut source, effect), _ => admission.advance(effect) })? { receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work })?; } Ok(()) }).unwrap(); }
    assert!(admission.terminal_is_empty()); source.unwrap()
}
fn retire_document(caller: &mut OriginalJobFixtureCaller, source: &mut RetainedCloneSource<LayoutSnapshot>, grant: RetainedCloneGrant) {
    for _ in 0..4096 { if source.terminal_is_empty() { break; } caller.retirement_turn(grant, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, source.next_close_demand(body)?, |effect| source.close_step(body, effect))?; Ok(()) }).unwrap(); } assert!(source.terminal_is_empty());
}

#[test]
fn paged_copy_and_cut_match_shared_selection_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️.json")).unwrap();
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let Frame::Rect { locked, .. } = document.pages[0].frames.iter_mut().find(|frame| frame.id() == "frame-1").unwrap() else { panic!("rectangle") };
    *locked = Some(true);
    let mut ids = fixture["cutSelection"].as_array().unwrap().iter().map(|row| row["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    ids.push(ids[0].clone());
    for cut in [false, true] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(732), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut plan = PagedSelection::new(cut);
        for _ in 0..100_000 { if caller.turn(GRANT, |cx| plan.step(&document, "page-1", &ids, cx)).unwrap() { break; } }
        assert!(plan.complete());
        let mut actual = Vec::new();
        for index in 0..plan.len() {
            let mut selected = None;
            for _ in 0..128 { if caller.turn(GRANT, |cx| plan.read(index, &mut selected, cx)).unwrap() { break; } }
            actual.push(document.pages[plan.page().unwrap()].frames[selected.unwrap()].id().to_owned());
        }
        let expected = if cut { fixture["expectedCutIds"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_owned()).collect::<Vec<_>>() } else { document.pages[0].frames.iter().filter(|frame| ids.iter().any(|id| id == frame.id())).map(|frame| frame.id().to_owned()).collect::<Vec<_>>() };
        assert_eq!(actual, expected);
        if cut {
            let mut source = retained_document(&mut caller, document.clone(), GRANT);
            let mut work = crate::paged_cut::PagedCut::default();
            for _ in 0..100_000 { if caller.turn(GRANT, |cx| work.step(source.try_borrow().unwrap(), &plan, cx)).unwrap() { break; } }
            let mut output = None;
            for _ in 0..128 { if caller.turn(GRANT, |cx| work.transfer(&mut output, cx)).unwrap() { break; } }
            let deleted = output.as_ref().expect("funded mutation pages").iter().map(|mutation| { let crate::LayoutMutation::DeleteFrame(row) = mutation else { panic!("Cut must delete a frame") }; row.frame_id.clone() }).collect::<Vec<_>>();
            assert_eq!(deleted, expected);
            work.begin_close();
            for _ in 0..4096 { if work.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| work.close_step(source.try_borrow().unwrap(), &plan, cx)).unwrap(); }
            assert!(work.terminal_is_empty());
            let mut output = ControlledRetirement::retain(output);
            for _ in 0..4096 {
                if output.terminal_is_empty() { break; }
                caller.retirement_turn(GRANT, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, output.next_demand(body)?, |effect| output.step(body, effect))?; Ok(()) }).unwrap();
            }
            assert!(output.terminal_is_empty());
            let mut cancelled = crate::paged_cut::PagedCut::default();
            for _ in 0..40 { if caller.turn(GRANT, |cx| cancelled.step(source.try_borrow().unwrap(), &plan, cx)).unwrap() { break; } }
            cancelled.begin_close(); caller.cancel().cancel_now();
            for _ in 0..4096 { if cancelled.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| cancelled.close_step(source.try_borrow().unwrap(), &plan, cx)).unwrap(); }
            assert!(cancelled.terminal_is_empty());
            retire_document(&mut caller, &mut source, GRANT);
        }
        let mut owner = ControlledRetirement::new(plan).unwrap_or_else(|_| panic!("selection retirement"));
        for _ in 0..4096 {
            if owner.terminal_is_empty() { break; }
            caller.retirement_turn(GRANT, |cx| { let demand = owner.selected_demand(4096)?; close_original_effect_step(cx, demand, |effect| owner.step(4096, effect))?; Ok(()) }).unwrap();
        }
        assert!(owner.terminal_is_empty());
        caller.retire(STOCK);
    }
}

#[test]
fn paged_cut_emits_the_shared_selection_across_two_original_pages() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️paged-cut.json")).unwrap();
    let ids: Vec<String> = serde_json::from_value(fixture["ids"].clone()).unwrap();
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let template = document.pages[0].frames.iter().find(|frame| matches!(frame, Frame::Rect { .. })).unwrap().clone();
    document.pages[0].frames = ids.iter().map(|id| { let mut frame = template.clone(); let Frame::Rect { id: frame_id, locked, .. } = &mut frame else { unreachable!() }; *frame_id = id.clone(); *locked = None; frame }).collect();
    let page_grant = RetainedCloneGrant { maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, ..GRANT };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(741), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
    let mut plan = PagedSelection::new(true);
    for _ in 0..1_000_000 { if caller.turn(page_grant, |cx| plan.step(&document, "page-1", &ids, cx)).unwrap() { break; } }
    assert!(plan.complete()); assert_eq!(plan.len(), ids.len());
    assert_eq!(crate::paged_cut::Pages::page_count(ids.len()), fixture["expectedPageCount"].as_u64().unwrap() as usize);
    let mut source = retained_document(&mut caller, document.clone(), page_grant);
    let mut work = crate::paged_cut::PagedCut::default(); let mut done = false;
    for _ in 0..128 { caller.turn(page_grant, |cx| work.step(source.try_borrow().unwrap(), &plan, cx)).unwrap(); if work.source_bound() { break; } } assert!(work.source_bound());
    let mut foreign = retained_document(&mut caller, document.clone(), page_grant); let mut refused = false;
    for _ in 0..128 { if caller.turn(page_grant, |cx| work.step(foreign.try_borrow().unwrap(), &plan, cx)).is_err() { refused = true; break; } } assert!(refused);
    retire_document(&mut caller, &mut foreign, page_grant);
    for _ in 0..1_000_000 { if caller.turn(page_grant, |cx| work.step(source.try_borrow().unwrap(), &plan, cx)).unwrap() { done = true; break; } }
    assert!(done);
    let mut output = None; for _ in 0..128 { if caller.turn(page_grant, |cx| work.transfer(&mut output, cx)).unwrap() { break; } }
    let pages = output.as_ref().expect("funded original mutation pages");
    let actual = pages.iter().map(|mutation| { let crate::LayoutMutation::DeleteFrame(row) = mutation else { panic!("Cut must delete a frame") }; row.frame_id.clone() }).collect::<Vec<_>>();
    assert_eq!(actual, ids);
    work.begin_close(); for _ in 0..100_000 { if work.terminal_is_empty() { break; } caller.retirement_turn(page_grant, |cx| work.close_step(source.try_borrow().unwrap(), &plan, cx)).unwrap(); } assert!(work.terminal_is_empty());
    let mut output = ControlledRetirement::retain(output);
    for _ in 0..100_000 { if output.terminal_is_empty() { break; } caller.retirement_turn(page_grant, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, output.next_demand(body)?, |effect| output.step(body, effect))?; Ok(()) }).unwrap(); } assert!(output.terminal_is_empty());
    retire_document(&mut caller, &mut source, page_grant);
    let mut plan = ControlledRetirement::new(plan).unwrap_or_else(|_| panic!("selection retirement"));
    for _ in 0..100_000 { if plan.terminal_is_empty() { break; } caller.retirement_turn(page_grant, |cx| { let demand = plan.selected_demand(4096)?; close_original_effect_step(cx, demand, |effect| plan.step(4096, effect))?; Ok(()) }).unwrap(); } assert!(plan.terminal_is_empty()); caller.retire(STOCK);
}
