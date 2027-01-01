use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_editor_interaction::DRAWING_DEFAULT_UTILITY;
use semio_s_artifact_draw_drawing_editor::{DRAWING_GESTURE_RAW_BYTES, DRAWING_GESTURE_RETAINED_BYTES, DrawingCommand, DrawingGestureOperationOwner, DrawingInstanceOperationOwner, DrawingRetainedCommandDecoder};
use semio_s_artifact_draw_drawing_editor_tool as canvas_pointer_down;
use semio_framework_job::{Generation, InteractiveJobCloseStep, OperationId, OriginalJobFixtureCaller};
use semio_framework_job_registry::FixedOperationOwner as _;
use semio_s_artifact_draw_drawing_scene::identity::SceneIdentity;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};

fn grant(items: usize, bytes: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: bytes, maximum_capacity_bytes: bytes, maximum_release_bytes: bytes, maximum_depth: 32 }
}

fn original_caller() -> OriginalJobFixtureCaller {
    OriginalJobFixtureCaller::admit(OperationId(1), Generation(1), grant(1 << 20, 1 << 30), || Some(0), u64::MAX, 1 << 20)
}

fn released(items: usize, bytes: usize) -> InteractiveJobCloseStep {
    InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: items, released_bytes: bytes, ..Default::default() } }
}

fn decode_retained(expected: &'static str, wire: &[u8]) -> bool {
    let mut decoder = DrawingRetainedCommandDecoder::new(expected);
    let (head, tail) = wire.split_at(wire.len() / 2);
    decoder.feed_page(head) && decoder.feed_page(tail) && decoder.finish()
}

fn wire(command: &DrawingCommand) -> Vec<u8> {
    ::protocol::OpBinary::encode_op(command).expect("gesture command encodes")
}

fn key(operation: u64, generation: u64) -> semio_framework_job_registry::FixedOperationKey {
    semio_framework_job_registry::FixedOperationKey::new(semio_framework_job::OperationId(operation), semio_framework_job::Generation(generation))
}

fn drain(registry: &mut semio_framework_job_registry::FixedOperationRegistry<DrawingGestureOperationOwner, 64>) {
    let mut caller = original_caller();
    for _ in 0..64 {
        registry.begin_close_step();
    }
    for _ in 0..256 {
        if registry.is_empty() {
            break;
        }
        caller.turn(grant(1, DRAWING_GESTURE_RETAINED_BYTES), |cx| registry.close_step(cx)).expect("original fixture close turn");
    }
    assert!(registry.is_empty());
    caller.retire_exact();
}

#[test]
fn drawing_gesture_maximum_plus_one_returns_the_exact_owner() {
    let mut registry = semio_framework_job_registry::FixedOperationRegistry::<DrawingGestureOperationOwner, 64>::new(64 * DRAWING_GESTURE_RETAINED_BYTES);
    for operation in 0..64 {
        if registry.admit(key(operation, 0), DrawingGestureOperationOwner::new(DRAWING_DEFAULT_UTILITY, "")).is_err() {
            panic!("every distinct fixed slot must admit through the declared maximum");
        }
    }
    let rejected = match registry.admit(key(64, 0), DrawingGestureOperationOwner::new(DRAWING_DEFAULT_UTILITY, "")) {
        Ok(()) => panic!("maximum plus one must return its exact owner"),
        Err(rejected) => rejected,
    };
    assert_eq!(rejected.key, key(64, 0));
    assert!(rejected.owner.session.is_some());
    let mut owner = rejected.owner;
    owner.cancel();
    owner.begin_close();
    let mut caller = original_caller();
    assert_eq!(caller.turn(grant(1, DRAWING_GESTURE_RETAINED_BYTES), |cx| owner.close_step(cx)).unwrap(), released(1, DRAWING_GESTURE_RETAINED_BYTES));
    assert!(owner.terminal_is_empty());
    caller.retire_exact();
    drain(&mut registry);
}

#[test]
fn drawing_gesture_stale_generation_and_aba_are_exact() {
    let mut caller = original_caller();
    let mut registry = semio_framework_job_registry::FixedOperationRegistry::<DrawingGestureOperationOwner, 64>::new(DRAWING_GESTURE_RETAINED_BYTES);
    assert!(registry.admit(key(7, 1), DrawingGestureOperationOwner::new(DRAWING_DEFAULT_UTILITY, "")).is_ok());
    for _ in 0..64 {
        if registry.cancel_stale_step(semio_framework_job::OperationId(7), semio_framework_job::Generation(2)) {
            break;
        }
    }
    for _ in 0..128 {
        if registry.is_empty() {
            break;
        }
        let _ = caller.turn(grant(1, DRAWING_GESTURE_RETAINED_BYTES), |cx| registry.close_step(cx)).expect("original fixture close turn");
    }
    assert!(registry.is_empty());
    assert!(registry.admit(key(7, 2), DrawingGestureOperationOwner::new(DRAWING_DEFAULT_UTILITY, "")).is_ok(), "the new generation owns the retired slot");
    registry.cancel(key(7, 2));
    for _ in 0..128 {
        if registry.is_empty() {
            break;
        }
        let _ = caller.turn(grant(1, DRAWING_GESTURE_RETAINED_BYTES), |cx| registry.close_step(cx)).expect("original fixture close turn");
    }
    assert!(registry.is_empty());
    caller.retire_exact();
}

#[test]
fn drawing_gesture_interrupted_and_repeated_close_is_terminal_empty() {
    let mut caller = original_caller();
    let mut owner = DrawingGestureOperationOwner::new(DRAWING_DEFAULT_UTILITY, "");
    owner.cancel();
    owner.begin_close();
    assert_eq!(caller.turn(grant(0, DRAWING_GESTURE_RETAINED_BYTES), |cx| owner.close_step(cx)).expect("original fixture close turn"), InteractiveJobCloseStep::Blocked);
    assert_eq!(caller.turn(RetainedCloneGrant { maximum_release_bytes: 0, ..grant(1, DRAWING_GESTURE_RETAINED_BYTES) }, |cx| owner.close_step(cx)).expect("original fixture close turn"), InteractiveJobCloseStep::Blocked);
    assert_eq!(caller.turn(grant(1, DRAWING_GESTURE_RETAINED_BYTES), |cx| owner.close_step(cx)).expect("original fixture close turn"), released(1, DRAWING_GESTURE_RETAINED_BYTES));
    assert_eq!(caller.turn(grant(1, DRAWING_GESTURE_RETAINED_BYTES), |cx| owner.close_step(cx)).expect("original fixture close turn"), InteractiveJobCloseStep::Complete { progress: Default::default() });
    assert!(owner.terminal_is_empty());
    caller.retire_exact();
}

/// 🧾️ The framework's close and maintenance pumps grant one `ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES`
/// page per step; the owner must close under that grant — session dropped on the first page, the
/// declared budget handed back page by page, never a page over the grant.
#[test]
fn drawing_gesture_owner_closes_under_the_framework_page_grant() {
    let mut caller = original_caller();
    let page = store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES;
    let mut owner = DrawingGestureOperationOwner::new(DRAWING_DEFAULT_UTILITY, "");
    owner.begin_close();
    assert_eq!(caller.turn(grant(1, page), |cx| owner.close_step(cx)).expect("original fixture close turn"), released(1, page));
    assert!(owner.session.is_none(), "the session is dropped on the first granted page");
    let mut released = page;
    let mut steps = 1;
    loop {
        match caller.turn(grant(1, page), |cx| owner.close_step(cx)).expect("original fixture close turn") {
            InteractiveJobCloseStep::Pending { progress } => {
                assert_eq!(progress.copied_items, 0);
                assert!(progress.released_bytes > 0 && progress.released_bytes <= page);
                released += progress.released_bytes;
                steps += 1;
                assert!(steps <= DRAWING_GESTURE_RETAINED_BYTES / page + 1, "close terminates within the declared budget");
            }
            InteractiveJobCloseStep::Complete { .. } => break,
            other => panic!("unexpected close step {other:?}"),
        }
    }
    assert_eq!(released, DRAWING_GESTURE_RETAINED_BYTES, "the whole declared budget is handed back");
    assert!(owner.terminal_is_empty());
    caller.retire_exact();
}

#[test]
fn drawing_retained_decoder_is_incremental_exact_and_fail_closed() {
    let pointer_move = wire(&DrawingCommand::CanvasPointerMove(semio_s_artifact_draw_drawing_editor_tool::canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false,  x: 1.0, y: 2.0, width: 10.0, height: 10.0, samples: Vec::new() }));
    let pointer_up = wire(&DrawingCommand::CanvasPointerUp(semio_s_artifact_draw_drawing_editor_tool::canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false,  x: 1.0, y: 2.0, width: 10.0, height: 10.0, shift: false, ctrl: false, meta: false, cancelled: false }));
    assert!(decode_retained("canvasPointerMove", &pointer_move));
    assert!(decode_retained("canvasEscape", &wire(&DrawingCommand::CanvasEscape(semio_s_artifact_draw_drawing_editor_tool::canvas_escape::CanvasEscape {}))));
    assert!(!decode_retained("canvasPointerMove", &pointer_up), "a variant swap rejects");
    assert!(!decode_retained("canvasPointerMove", &pointer_move[..pointer_move.len() - 1]), "truncation rejects");
    assert!(!decode_retained("canvasPointerMove", &vec![0; DRAWING_GESTURE_RAW_BYTES + 1]), "an oversized owner rejects");
    assert!(!decode_retained("canvasPointerMove", br#"["canvasPointerMove",{"x":1,"y":2}]"#), "the retired JSON text shape is no longer a wire");
}

#[test]
fn drawing_preview_drops_a_resting_gesture_while_a_live_one_outlives_another_authors_change() {
    let mut caller = original_caller();
    let mut owner = DrawingInstanceOperationOwner::new();
    let operation = key(9, 4);
    assert!(owner.operations.admit(operation, DrawingGestureOperationOwner::new(DRAWING_DEFAULT_UTILITY, "")).is_ok());
    let source=SceneIdentity{instance:1,base:11,generation:4,revision:[1;32]};
    owner.windows.slots[0].active = Some((operation, source));
    assert!(owner.preview_projection(SceneIdentity{revision:[2;32],..source}, None, "selectDirect", false).is_none());
    assert!(owner.windows.slots[0].active.is_none());
    let remote=key(10, 4);
    assert!(owner.operations.admit(remote, DrawingGestureOperationOwner::new(DRAWING_DEFAULT_UTILITY, "")).is_ok());
    owner.windows.slots[0].active = Some((remote, source));
    assert!(owner.carries_over(remote, source, SceneIdentity{revision:[2;32],base:12,..source}), "another author's change keeps the gesture");
    assert!(!owner.carries_over(remote, source, SceneIdentity{instance:2,..source}), "another app instance never inherits it");
    owner.operations.cancel(remote);
    owner.windows.slots[0].active = None;
    for _ in 0..128 {
        if owner.operations.is_empty() {
            break;
        }
        caller.turn(grant(1, DRAWING_GESTURE_RETAINED_BYTES), |cx| owner.operations.close_step(cx)).expect("original registry close turn");
    }
    assert!(owner.operations.is_empty());
    caller.retire_exact();
}

#[test]
fn mounted_vector_gesture_preview_requires_all_captured_full_width_source_lanes(){
 let cases:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/🎬️scene/🪪️identity/🔣️.json")).unwrap();
 let decode=|value:&serde_json::Value|SceneIdentity{instance:u32::try_from(value["instance"].as_u64().unwrap()).unwrap(),base:semio_s_artifact_draw_drawing_scene::identity::parse_scene_identity_u64(value["base"].as_str().unwrap()).unwrap(),generation:semio_s_artifact_draw_drawing_scene::identity::parse_scene_identity_u64(value["generation"].as_str().unwrap()).unwrap(),revision:value["revision"].as_array().unwrap().iter().map(|byte|u8::try_from(byte.as_u64().unwrap()).unwrap()).collect::<Vec<_>>().try_into().unwrap()};
 for row in cases.as_array().unwrap(){let captured=decode(&row["captured"]);let live=decode(&row["live"]);let mut owner=DrawingInstanceOperationOwner::new();let operation=key(901,captured.generation);let mut gesture=DrawingGestureOperationOwner::new("selectDirect","");let document=semio_s_artifact_draw_drawing_model::default_drawing_document("empty",None);
  gesture.session.as_mut().unwrap().point_query=Some(canvas_pointer_down::DrawingPointQuery::new("canvasPointerDown",canvas_pointer_down::TracePointerJob::new_query(&document,[0.0,0.0],0.0,false),false,"replace".into(),false));assert!(owner.operations.admit(operation,gesture).is_ok());owner.windows.slots[0].active=Some((operation,captured));let expected=row["matches"].as_bool().unwrap();assert_eq!(owner.preview_projection(live,None,"selectDirect",false).is_some(),expected,"{}",row["name"]);assert_eq!(owner.windows.slots[0].active.is_some(),expected);owner.operations.cancel(operation);owner.windows.slots[0].active=None;drain(&mut owner.operations);
 }
}

/// 🚪️ Owners admitted on BOTH cursor parities close through the instance owner's own close
/// protocol under the framework page grant — the registry's shared cursor must not strand a slot.
#[test]
fn drawing_instance_owner_close_reaches_every_slot_parity() {
    use semio_plugin::ArtifactInstanceOperationOwner as _;
    let mut caller = original_caller();
    let mut owner = DrawingInstanceOperationOwner::new();
    for operation in 0..3u64 {
        assert!(owner.operations.admit(key(operation, 0), DrawingGestureOperationOwner::new(DRAWING_DEFAULT_UTILITY, "")).is_ok());
    }
    let page = store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES;
    for _ in 0..4_096 {
        if owner.terminal_is_empty() {
            break;
        }
        let turn = grant(1, page);
        let step = caller.turn(turn, |cx| Ok(owner.close_step(cx, turn))).unwrap().expect("instance owner close step");
        if let semio_plugin::PluginLifecycleStep::Progress(progress) = step {
            assert!(progress.copied_items <= 1 && progress.released_bytes <= page, "one page per step: {step:?}");
        }
    }
    assert!(owner.terminal_is_empty(), "three owners across both cursor parities close under the page grant");
    assert!(owner.operations.is_empty());
    caller.retire_exact();
}

/// 🎰️ The framework mints every tool operation id into the first vacant residue class of its own
/// 64-slot table, so consecutive settled gestures arrive as 256, 320, 384, … — all `≡ 0 (mod 64)`,
/// all addressing ONE direct-mapped slot here. A gesture whose predecessor is cancelled but not yet
/// retired must retire it and admit, never answer `saturated`.
#[test]
fn drawing_gesture_admission_retires_the_retiring_owner_in_its_residue_class() {
    let mut caller = original_caller();
    let mut owner = DrawingInstanceOperationOwner::new();
    let first = key(256, 2);
    assert!(owner.operations.admit(first, DrawingGestureOperationOwner::new(DRAWING_DEFAULT_UTILITY, "")).is_ok());
    owner.operations.cancel(first);
    let second = key(320, 3);
    assert!(!owner.operations.can_admit(second, DRAWING_GESTURE_RETAINED_BYTES), "the retiring predecessor still holds the residue class");
    for _ in 0..128 {
        if owner.operations.can_admit(second, DRAWING_GESTURE_RETAINED_BYTES) {
            break;
        }
        caller.turn(grant(1, DRAWING_GESTURE_RETAINED_BYTES), |cx| owner.operations.close_step(cx)).expect("original registry close turn");
    }
    assert!(owner.operations.can_admit(second, DRAWING_GESTURE_RETAINED_BYTES), "one bounded sweep retires the predecessor");
    assert!(owner.operations.admit(second, DrawingGestureOperationOwner::new(DRAWING_DEFAULT_UTILITY, "")).is_ok());
    owner.operations.cancel(second);
    drain(&mut owner.operations);
    caller.retire_exact();
}

/// 🔁️ A cancelled owner retires within a handful of maintenance steps under the page grant, not one
/// page per 64-slot cursor lap.
#[test]
fn drawing_gesture_maintenance_retires_a_cancelled_owner_promptly() {
    use semio_plugin::ArtifactInstanceOperationOwner as _;
    let mut caller = original_caller();
    let mut owner = DrawingInstanceOperationOwner::new();
    let live = key(448, 3);
    assert!(owner.operations.admit(live, DrawingGestureOperationOwner::new(DRAWING_DEFAULT_UTILITY, "")).is_ok());
    owner.operations.cancel(live);
    let page = store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES;
    let mut steps = 0;
    while !owner.operations.is_empty() {
        let turn = grant(1, page);
        caller.turn(turn, |cx| Ok(owner.maintenance_step(cx, turn))).unwrap().expect("gesture maintenance step");
        steps += 1;
        assert!(steps <= DRAWING_GESTURE_RETAINED_BYTES / page + 2, "the owner retires page by page without idle laps: {steps} steps");
    }
    caller.retire_exact();
}

#[test]
fn drawing_empty_instance_owner_records_its_paid_close_transition() {
    use semio_plugin::ArtifactInstanceOperationOwner as _;
    let rows: Vec<serde_json::Value> = serde_json::from_str(fixture_text!("../../../🔬️gesture-operation-owner/🧫️fixtures/🚪️empty-close/🔣️.json")).unwrap();
    let mut caller = original_caller();
    let mut owner = DrawingInstanceOperationOwner::new();
    for row in rows {
        let copy = row["copyGrant"].as_u64().unwrap() as usize;
        let demand = owner.retirement_demands(copy).unwrap();
        let turn = grant(1, copy);
        let step = caller.turn(turn, |cx| cx.with_original_retirement(|cx| owner.close_step(cx, turn).map_err(Into::into))).unwrap();
        let progress = step.progress().unwrap_or_default();
        assert_eq!(serde_json::json!({
            "demandCopyBytes": demand.copy_bytes,
            "copiedItems": progress.copied_items,
            "copiedBytes": progress.copied_bytes,
            "terminal": owner.terminal_is_empty(),
        }), row["expected"]);
    }
    caller.retire_exact();
}

/// 🖱️ Law: a hover of an older revision beside a newer session is superseded; the same move while the session owns a press is not, so a drag never loses a point.
#[test]
fn drawing_gesture_only_a_hover_of_an_older_revision_is_superseded() {
    let mut caller = original_caller();
    let mut owner = DrawingInstanceOperationOwner::new();
    let live = key(7, 1);
    assert!(caller.turn(grant(32, DRAWING_GESTURE_RETAINED_BYTES), |cx| Ok(owner.admit_live(live, "shapeRect", "law", cx))).unwrap().expect("the session is admitted"));
    let newer = SceneIdentity { instance: 1, base: 9, generation: 5, revision: [5; 32] };
    let older = SceneIdentity { instance: 1, base: 8, generation: 4, revision: [4; 32] };
    owner.windows.slots[0].active = Some((live, newer));
    let moved = DrawingCommand::CanvasPointerMove(semio_s_artifact_draw_drawing_editor_tool::canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 320.0, y: 420.0, width: 1000.0, height: 800.0, samples: Vec::new() });
    assert!(owner.hover_is_superseded(&moved, older, None), "a hover of the older revision has nothing left to say");
    assert!(!owner.hover_is_superseded(&moved, newer, None), "a hover of the current revision is answered");
    owner.operations.get_mut(live).and_then(|held| held.session.as_mut()).expect("the live session").press(canvas_pointer_down::DrawingPointer { utility: "shapeRect".into(), world: [10.0, 10.0], shift: false, alt: false, ctrl: false, meta: false }).expect("a shape press");
    assert!(!owner.hover_is_superseded(&moved, older, None), "a move of a drag in flight is never dropped");
    owner.operations.cancel(live);
    drain(&mut owner.operations);
    caller.retire_exact();
}

/// 🎰️ A turn whose retained grant is spent cannot retire the cancelled predecessor in its residue class: admission yields the turn (`false`) and the gesture is retried, it never answers `saturated`. A later turn with a page grant retires the predecessor and admits.
#[test]
fn drawing_gesture_admission_yields_while_the_predecessor_is_still_retiring() {
    let mut caller = original_caller();
    let mut owner = DrawingInstanceOperationOwner::new();
    let first = key(256, 2);
    assert!(owner.operations.admit(first, DrawingGestureOperationOwner::new(DRAWING_DEFAULT_UTILITY, "")).is_ok());
    owner.operations.cancel(first);
    let second = key(320, 3);
    let starved = caller.turn(grant(0, 0), |cx| Ok(owner.admit_live(second, DRAWING_DEFAULT_UTILITY, "", cx))).unwrap().expect("a starved turn yields instead of faulting");
    assert!(!starved, "the retiring predecessor still holds the residue class");
    assert!(owner.operations.get(second).is_none());
    let mut admitted = false;
    for _ in 0..8 {
        admitted = caller.turn(grant(32, DRAWING_GESTURE_RETAINED_BYTES), |cx| Ok(owner.admit_live(second, DRAWING_DEFAULT_UTILITY, "", cx))).unwrap().expect("a funded turn admits");
        if admitted {
            break;
        }
    }
    assert!(admitted, "funded turns retire the predecessor and admit the next gesture");
    assert!(owner.operations.get(second).is_some());
    owner.operations.cancel(second);
    drain(&mut owner.operations);
    caller.retire_exact();
}

#[test]
fn full_freehand_world_batch_fits_the_retained_wire_budget() {
    let samples = (0..256).map(|i| [i as f64, (i as f64) / 2.0]).collect::<Vec<_>>();
    let command = DrawingCommand::CanvasPointerMove(semio_s_artifact_draw_drawing_editor_tool::canvas_pointer_move::CanvasPointerMove { world_x: Some(255.0), world_y: Some(127.5), world_samples: samples.clone(), pressure: Some(0.5), pressures: vec![0.5; 256], ctrl: false, meta: false, space: false, shift: false, alt: false, x: 255.0, y: 127.5, width: 800.0, height: 600.0, samples });
    let encoded = wire(&command);
    assert!(encoded.len() <= DRAWING_GESTURE_RAW_BYTES, "{} bytes exceed the retained budget", encoded.len());
    assert!(decode_retained("canvasPointerMove", &encoded));
}

/// 🪟️ Two windows retain separate live gestures and local drafts when one is cancelled.
#[test]
fn drawing_gestures_and_drafts_remain_owned_by_their_windows() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("window-owners.json")).unwrap();
    let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    for (id, kind) in [("left", "drawing-composite"), ("right", "drawing-composite"), ("side", "drawing-layers")] { view.window_instances.push(semio_plugin::ViewWindowInstance { id: id.into(), window_kind_id: kind.into() }); }
    for row in fixture["addresses"].as_array().unwrap() {
        view.window_id = row["window"].as_str().map(str::to_string);
        assert_eq!(semio_s_artifact_draw_drawing_editor::DrawingGestureWindows::canvas_window_id(&view), row["expected"].as_str());
    }
    for generation in [Generation(0), Generation(1), Generation(u64::MAX)] {
        for slot in 0..64 {
            let key = semio_s_artifact_draw_drawing_editor::DrawingGestureWindows::operation_key(slot, generation);
            assert_eq!(((key.operation.0 ^ key.generation.0.rotate_left(17)) as usize) % 64, slot);
        }
    }
    let mut owner = DrawingInstanceOperationOwner::new();
    let source = SceneIdentity { instance: 73, base: 1, generation: 1, revision: [4; 32] };
    let document = semio_s_artifact_draw_drawing_model::default_drawing_document("window-test", None);
    for row in fixture["windows"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let index = row["slot"].as_u64().unwrap() as usize;
        let utility = row["utility"].as_str().unwrap();
        assert_eq!(owner.windows.reserve(Some(id), &owner.operations), Some(index));
        let operation = key(index as u64, 1);
        let mut gesture = DrawingGestureOperationOwner::new(utility, "");
        let session = gesture.session.as_mut().unwrap();
        session.window_id = Some(id.into());
        session.pending_retry = Some((1, Vec::new()));
        assert!(session.has_live_gesture());
        session.pending_retry = None;
        session.point_query = Some(canvas_pointer_down::DrawingPointQuery::new("canvasPointerDown", canvas_pointer_down::TracePointerJob::new_query(&document, [0.0, 0.0], 0.0, false), false, "replace".into(), false));
        assert!(owner.operations.admit(operation, gesture).is_ok());
        owner.windows.slots[index].active = Some((operation, source));
        canvas_pointer_down::keep_open_draft(73, Some(id), "window-test", Some(utility));
        canvas_pointer_down::keep_held_nudge(73, Some(id), "window-test", Some(canvas_pointer_down::HeldNudge { total: [index as f64 + 1.0, 0.0], ..Default::default() }));
    }
    let left = fixture["cancel"].as_str().unwrap();
    let right = fixture["survivor"].as_str().unwrap();
    assert!(owner.preview_projection(source, Some(left), "pen", false).is_some());
    assert!(owner.preview_projection(source, Some(right), "pen", false).is_some());
    assert!(owner.preview_projection(source, Some(right), "selectDirect", true).is_some());
    let left_slot = owner.windows.find(Some(left), &owner.operations).unwrap();
    let left_key = owner.windows.slots[left_slot].active.unwrap().0;
    let right_slot = owner.windows.find(Some(right), &owner.operations).unwrap();
    let right_key = owner.windows.slots[right_slot].active.unwrap().0;
    owner.windows.slots[right_slot].waiting = Some((right_key, Some(9), 1));
    owner.operations.get_mut(left_key).unwrap().session.as_mut().unwrap().pending_retry = Some((2, vec!["selected".into()]));
    assert!(owner.operations.get(right_key).unwrap().session.as_ref().unwrap().pending_retry.is_none());
    semio_plugin::ArtifactInstanceOperationOwner::retire_window(&mut owner, 74, left);
    assert!(owner.windows.find(Some(left), &owner.operations).is_some());
    semio_plugin::ArtifactInstanceOperationOwner::retire_window(&mut owner, 73, left);
    assert!(owner.operations.get(left_key).is_none());
    assert!(owner.windows.find(Some(left), &owner.operations).is_none());
    assert!(owner.windows.slots[right_slot].waiting.is_some());
    assert!(owner.preview_projection(source, Some(right), "pen", false).is_some());
    assert!(canvas_pointer_down::draft_is_open(73, Some(right), "window-test", "pen"));
    assert!(!canvas_pointer_down::draft_is_open(73, Some(left), "window-test", "pen"));
    assert_eq!(canvas_pointer_down::held_nudge(73, Some(right), "window-test").unwrap().0.total, [2.0, 0.0]);
    assert!(canvas_pointer_down::held_nudge(73, Some(left), "window-test").is_none());
    canvas_pointer_down::keep_open_draft(73, Some(right), "window-test", None);
    canvas_pointer_down::keep_held_nudge(73, Some(right), "window-test", None);
    let right_slot = owner.windows.find(Some(right), &owner.operations).unwrap();
    let right_key = owner.windows.slots[right_slot].active.unwrap().0;
    owner.operations.cancel(right_key);
    owner.windows.forget(right_key);
    drain(&mut owner.operations);
}

/// 🪑️ A genuinely free bucket takes priority over a cancelled predecessor.
#[test]
fn gesture_window_prefers_free_bucket_to_closing() {
    let mut owner = DrawingInstanceOperationOwner::new();
    let source = SceneIdentity { instance: 73, base: 1, generation: 1, revision: [4; 32] };
    let slot = owner.windows.reserve(Some("old"), &owner.operations).unwrap();
    let operation = semio_s_artifact_draw_drawing_editor::DrawingGestureWindows::operation_key(slot, Generation(7));
    let mut gesture = DrawingGestureOperationOwner::new("pen", "");
    gesture.session.as_mut().unwrap().window_id = Some("old".into());
    assert!(owner.operations.admit(operation, gesture).is_ok());
    owner.windows.slots[slot].active = Some((operation, source));
    owner.operations.cancel(operation);
    owner.windows.forget(operation);
    assert_eq!(owner.windows.reserve(Some("new"), &owner.operations), Some(1));
    drain(&mut owner.operations);
}

/// 🧱️ Saturation and cancellation keep exact operation generations and pane ownership isolated.
#[test]
fn gesture_window_saturation_and_exact_forget() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("window-owners.json")).unwrap();
    let capacity = fixture["capacity"].as_u64().unwrap() as usize;
    let mut owner = DrawingInstanceOperationOwner::new();
    let source = SceneIdentity { instance: 73, base: 1, generation: 1, revision: [4; 32] };
    for index in 0..capacity {
        let id = format!("pane-{index}");
        let slot = owner.windows.reserve(Some(&id), &owner.operations).unwrap();
        let operation = semio_s_artifact_draw_drawing_editor::DrawingGestureWindows::operation_key(slot, Generation(7));
        let mut gesture = DrawingGestureOperationOwner::new("pen", "");
        gesture.session.as_mut().unwrap().window_id = Some(id);
        assert!(owner.operations.admit(operation, gesture).is_ok());
        owner.windows.slots[slot].active = Some((operation, source));
    }
    assert!(owner.windows.reserve(Some("overflow"), &owner.operations).is_none());
    let slot = owner.windows.find(Some("pane-0"), &owner.operations).unwrap();
    let original = owner.windows.slots[slot].active.unwrap().0;
    let other_generation = semio_s_artifact_draw_drawing_editor::DrawingGestureWindows::operation_key(slot, Generation(8));
    owner.windows.forget(other_generation);
    assert_eq!(owner.windows.find(Some("pane-0"), &owner.operations), Some(slot));
    assert!(!owner.operations.is_closing(original));
    owner.operations.cancel(original);
    assert!(owner.operations.is_closing(original));
    assert!(!owner.operations.is_closing(other_generation));
    owner.windows.forget(original);
    assert!(owner.windows.find(Some("pane-0"), &owner.operations).is_none());
    assert_eq!(owner.windows.reserve(Some("replacement"), &owner.operations), Some(slot));
    assert!(owner.windows.find(Some("pane-1"), &owner.operations).is_some());
    for slot in 0..capacity { if let Some((key, _)) = owner.windows.slots[slot].active { owner.operations.cancel(key); owner.windows.forget(key); } }
    drain(&mut owner.operations);
    assert!(!owner.operations.is_closing(original));
}

/// 🛠️ Only a live app-wide authoring tool continues after the shared tool register clears.
#[test]
fn only_authoring_tools_continue_unarmed() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("unarmed-continuation.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut session = canvas_pointer_down::DrawingSession::new(row["utility"].as_str().unwrap(), "");
        if row["live"].as_bool().unwrap() { session.pending_retry = Some((1, Vec::new())); }
        assert_eq!(session.continues_unarmed_tool(), row["continues"].as_bool().unwrap());
    }
}

#[test]
fn failed_nudge_settlement_removes_only_the_observed_press() {
    let rows:serde_json::Value=serde_json::from_str(include_str!("nudge-failure.json")).unwrap();
    let instance=0xfedcba01;
    for row in rows.as_array().unwrap() {
        let mut turns=std::collections::BTreeMap::new();
        for entry in row["entries"].as_array().unwrap() {
            let window=entry[1].as_str().unwrap();let document=entry[2].as_str().unwrap();
            canvas_pointer_down::keep_held_nudge(instance,Some(window),document,Some(canvas_pointer_down::HeldNudge{total:[entry[4].as_f64().unwrap(),0.0],..Default::default()}));
            let actual=canvas_pointer_down::held_nudge(instance,Some(window),document).unwrap().1;
            turns.insert(entry[3].as_u64().unwrap(),actual);
        }
        let ended=&row["ended"];let turn=turns.get(&ended[3].as_u64().unwrap()).copied().unwrap_or(u64::MAX);
        canvas_pointer_down::clear_held_nudge_if_turn(instance,Some(ended[1].as_str().unwrap()),ended[2].as_str().unwrap(),turn);
        for entry in row["entries"].as_array().unwrap() {
            let window=entry[1].as_str().unwrap();let document=entry[2].as_str().unwrap();
            let expected=row["remaining"].as_array().unwrap().iter().find(|remaining|remaining[1]==entry[1] && remaining[2]==entry[2]);
            assert_eq!(canvas_pointer_down::held_nudge(instance,Some(window),document).map(|held|held.0.total[0]),expected.map(|entry|entry[4].as_f64().unwrap()));
            canvas_pointer_down::keep_held_nudge(instance,Some(window),document,None);
        }
    }
}
