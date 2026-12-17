use semio_plugin_reactor_core::{REACTOR_TIMER_SLOTS, RECONCILE_STEP_OPPORTUNITY_LIMIT, reconcile_step_opportunities};
use semio_plugin_reactor_turn_limits::{PATCH_CLOSE_UNITS_PER_TURN, PATCH_RETIREMENT_BYTES_PER_UNIT, PATCH_RETIREMENT_ITEMS_PER_UNIT};
use semio_plugin_reactor_lifecycle::{REACTOR_CLOSES, REACTOR_CLOSE_CURSOR, instance_lifetime};
use semio_plugin_reactor_tasks::tasks_fixed_slots::REACTOR_TASK_SLOTS;
use semio_plugin_reactor_lifecycle::life_reactor_close::{ReactorCloseRegistry, activate_reactor_close, mark_reactor_app_retired, reactor_close_complete, release_reactor_close, reserve_reactor_close};
#[cfg(test)]
use semio_ui_runtime::SurfaceReconcileReadyPatch;
use semio_framework::kernel::UiPatch;
use semio_plugin_reactor_patches as patches;
use semio_ui_contract as ui_contract;
use semio_plugin_reactor_turn::turn_close_step::step_reactor_close;

#[test]
fn patch_frame_limit_does_not_limit_internal_reconciliation_steps() {
    let mut original_caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("independently authored original patch fixture caller");
    let mut original_context=original_caller.context();let cx=&mut original_context;
    let result=(||{
    assert_eq!(reconcile_step_opportunities(512), 512);
    assert_eq!(reconcile_step_opportunities(15_640), RECONCILE_STEP_OPPORTUNITY_LIMIT as usize);
    assert_eq!(reconcile_step_opportunities(0), 1);

    })();
    let fuel=original_context.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original patch fixture caller paid source close");result
}

/// ✅️ The task stage terminates on `cancel_instance_tasks_step`'s OWN witness, never on its
/// cursor: the production executor answers `Complete` without advancing the cursor once its
/// sweep has nothing left to visit, so a cursor-bound condition looped forever and no native
/// close ever reached `Retired` (26/09/09/PROCEDURAL-3D-END-TO-END). Production coverage lives
/// in `✏️s/🔌️plugins/🌀️procedural/🧪️tests/🚪️close-ladder/🦀️.rs`, which links a non-test framework.
#[test]
fn reactor_close_drains_requests_resumes_tasks_timers_and_metadata_in_bounded_steps() {
    let mut caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("closed finite original reactor fixture authority");
    let mut cx=caller.context();
    let turn_state = std::pin::pin!(semio_plugin_reactor_turn::ReactorTurnState::new());
    let instance = 991u32;
    let key = instance_lifetime::NativeCloseKey::fixture(instance, 1);
    reserve_reactor_close(key).expect("fixed reactor close admission");
    activate_reactor_close(key).expect("all reservations admitted before activation");
    for _ in 0..4 { step_reactor_close(turn_state.as_ref(),&mut cx).expect("pre-retirement close opportunity"); }
    assert!(REACTOR_CLOSES.with(|closes| closes.borrow().slots.get(ReactorCloseRegistry::index(instance)).is_some_and(|state| !state.requests_complete && state.request_cursor.index == 0)));
    mark_reactor_app_retired(key).expect("exact app retirement witness");
    let mut steps = 0usize;
    loop {
        REACTOR_CLOSE_CURSOR.with(|cursor| cursor.set(ReactorCloseRegistry::index(instance)));
        assert!(step_reactor_close(turn_state.as_ref(), &mut cx).expect("one bounded reactor close opportunity"));
        steps += 1;
        if reactor_close_complete(key).expect("exact retained receipt") {
            break;
        }
        assert!(steps < 8_192, "fixed close cursor must terminate within its structural capacities");
    }
    assert!(steps > REACTOR_TASK_SLOTS + REACTOR_TIMER_SLOTS, "request, resume, task, timer, and metadata owners must retire across distinct opportunities");
    assert!(REACTOR_CLOSES.with(|closes| closes.borrow().slots.get(ReactorCloseRegistry::index(instance)).is_some_and(|state| state.tasks_complete)), "the terminal reactor close must carry the task sweep's own completion witness");
    assert!(reserve_reactor_close(instance_lifetime::NativeCloseKey::fixture(instance, 2)).is_err(), "terminal receipt holds its exact slot until ACK");
    release_reactor_close(key).expect("final exact receipt release");
    assert!(turn_state.as_ref().terminal_is_empty());
    assert!(reactor_close_complete(key).is_err(), "absence is not a terminal receipt");
    let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).expect("same original reactor fixture caller closes with remaining fuel");
}

/// 🌍️ A world-3d scene the size the puzzle 3d editor publishes for the Nakagin Capsule Tower
/// (measured 2026-09-10: 11 lanes, 56 794 payload bytes, the `instances` lane 55 154 of them).
fn nakagin_scale_world_scene() -> semio_ui_scene::World3dScene {
    let instances = (0..180)
        .map(|index| {
            format!(
                r#"{{"disabled":false,"id":"0189{index:04}-66f2-4544-98f0-b6f0c0615492","label":"Capsule With Balcony J · cs_sl{index}_d0_t_f{index}_b_c{index}","meshId":"mesh:capsule_J","objectKind":"Capsule With Balcony J","position":[{index}.45,-12.55,39.58],"rotation":[0,0,0.7071067811865475,0.7071067811865475],"scale":[1,1,1]}}"#
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let meshes = (0..14).map(|index| format!(r#"{{"id":"mesh:capsule_{index}","url":"/mesh/capsule_{index}.glb"}}"#)).collect::<Vec<_>>().join(",");
    let mut scene = semio_ui_scene::World3dScene::base("{}".into(), format!("[{meshes}]"), format!("[{instances}]"), r#"{"method":"rectangle","mode":"replace","ids":[],"hoveredId":null}"#.into());
    scene.vortices_json = Some("[]".into());
    scene.attractions_json = Some("[]".into());
    scene.target_volumes_json = Some("[]".into());
    scene.references_json = Some("[]".into());
    scene.interaction_json = Some(r#"{"hoveredId":null,"gridFactor":1,"granularity":"object","domain":"puzzle3d","selectionMode":"object"}"#.into());
    scene.lod_json = Some(r#"{"gridFactor":1,"automaticLod":true,"depthVariableLod":false,"manualLod":1}"#.into());
    scene.chunking_json = Some(r#"{"chunkSize":64,"radius":8000}"#.into());
    scene.environment_json = Some(r#"{"ambient":{"intensity":1.15},"sun":{"azimuth":0.5,"altitude":0.9}}"#.into());
    scene
}

/// 🩹️ Publishes one Nakagin-scale world surface through a FRESH tracker — its own, not the reactor's
/// thread-local one, so the law can publish the same document twice and price its retirement two
/// ways — and hands back the patch the turn would emit plus the reconcile turns it took at the
/// production per-turn opportunity budget.
fn publish_nakagin_world_patch(surface: &str,cx:&mut semio_framework_job::StepContext<'_>) -> (ui_contract::UiPatch, usize, usize) {
    let node = semio_plugin_window_transient::scene_surface("puzzle3d-main-perspective", semio_ui_contract::SurfaceKind::World3d, &nakagin_scale_world_scene(), "3D view", None).expect("nakagin world surface");
    let tree = semio_plugin_window_transient::built_to_component_tree(node);
    let opportunities = reconcile_step_opportunities(50_000_000);
    let patches = patches::PatchTracker::new();
    patches.begin(surface.to_string(), tree).expect("mounted admission");
    let (mut turns, mut steps, mut owner) = (0usize, 0usize, None);
    'outer: loop {
        turns += 1;
        assert!(turns < 10_000, "reconcile never published after {steps} steps");
        for _ in 0..opportunities {
            if !patches.has_publishable_work() {
                break;
            }
            patches.drive_one(cx).expect("original patch fixture semantic step");
            steps += 1;
            if let Some(ready) = patches.take_ready_patch() {
                owner = Some(ready);
                break 'outer;
            }
        }
    }
    let mut ready = owner.expect("published patch");
    let mut payload = ui_contract::UiPendingPatch::default();
    let mut published = None;
    ready.publish_into(&mut payload, &mut published, semio_ui_runtime::SurfaceReconcileReadyPatch::required_publish_bytes()).expect("publication grant");
    let patch = payload.source_mut().expect("payload").take().expect("published patch");
    while !ready.close_step_with_grant(PATCH_RETIREMENT_ITEMS_PER_UNIT, PATCH_RETIREMENT_BYTES_PER_UNIT).expect("ready close").complete {}
    if let Some(mut published) = published {
        while !published.close_step_with_grant(PATCH_RETIREMENT_ITEMS_PER_UNIT, PATCH_RETIREMENT_BYTES_PER_UNIT).expect("published close").complete {}
    }
    for _ in 0..100_000 {
        if patches.close_step(cx).expect("original patch fixture close step") {
            break;
        }
    }
    (patch, turns, steps)
}

/// 🧹️ Retires one emitted patch at a given per-turn pacing and answers `(turns, units)` — turns being
/// the number of host round trips that pacing costs, because a turn the reactor still has retirement
/// work in is answered as `MoreWork`.
fn retirement_turns(patch: ui_contract::UiPatch, items_per_unit: usize, bytes_per_unit: usize, units_per_turn: usize) -> (usize, usize) {
    let mut owner = ui_contract::UiPendingPatch::default();
    *owner.source_mut().expect("writable payload") = Some(patch);
    let (mut turns, mut units) = (0usize, 0usize);
    loop {
        turns += 1;
        assert!(turns < 100_000, "retirement never completed");
        for _ in 0..units_per_turn {
            units += 1;
            if owner.close_step(items_per_unit, bytes_per_unit).expect("patch retirement").complete {
                return (turns, units);
            }
        }
    }
}

/// ⏱️ Wave W-S2 (ticket 26/09/02): the world-3d publication a 180-object document swap produces must
/// reach the host — and be RETIRED — in a bounded handful of reactor turns, because a turn the
/// reactor still has retirement work in is answered as `MoreWork` and costs the host one more round
/// trip. Measured in the browser 2026-09-10 before this wave: 24.3 s and 8 799 worker messages
/// between the Nakagin example click and the world repaint, with only 5.4 s of main-thread work in
/// it. Measured here: the reconcile is 3 turns, while retiring the very same patch takes over a
/// thousand units — and the reactor granted ONE item per unit, 8 units per turn.
///
/// Both clauses matter: the first is the bound the wave bought (and it reads the PRODUCTION
/// constants, so reverting either half of the pacing fails here instead of in a browser), the second
/// pins the pacing that made it necessary as still visibly expensive.
#[test]
fn a_nakagin_scale_world_publication_reconciles_and_retires_within_a_handful_of_reactor_turns() {
    let mut original_caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("independently authored original patch fixture caller");
    let mut original_context=original_caller.context();let cx=&mut original_context;
    let result=(||{
    let _guard = semio_ui_runtime::surface_reconcile_registry_test_guard();
    let (patch, reconcile_turns, reconcile_steps) = publish_nakagin_world_patch("1:puzzle3d-main-perspective",cx);
    assert!(reconcile_turns <= 8, "the reconcile itself is cheap: {reconcile_turns} turns for {reconcile_steps} steps");
    let (granted_turns, granted_units) = retirement_turns(patch, PATCH_RETIREMENT_ITEMS_PER_UNIT, PATCH_RETIREMENT_BYTES_PER_UNIT, PATCH_CLOSE_UNITS_PER_TURN);
    let (dripped_turns, dripped_units) = retirement_turns(publish_nakagin_world_patch("2:puzzle3d-main-perspective",cx).0, 1, 4_096, 8);
    assert!(dripped_units > 512, "this patch must be document-scaled for the bound below to mean anything; observed {dripped_units} retirement units");
    assert!(dripped_turns > 64, "the pre-W-S2 pacing is what this law guards against; it must stay visibly expensive, observed {dripped_turns} turns");
    assert!(granted_turns <= 8, "one world-3d publication must retire inside a handful of reactor turns; observed {granted_turns} turns over {granted_units} units against {dripped_turns} turns at one item per unit and 8 units per turn");

    })();
    let fuel=original_context.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original patch fixture caller paid source close");result
}

/// 🌍️ Mounts one Nakagin-scale world surface on its OWN tracker and publishes it, leaving the
/// tracker mounted so the caller can retire the surface owner through the terminal ladder — the
/// retained half W-S2 measured only through the emitted patch.
fn mount_and_publish_nakagin_world(surface: &str,cx:&mut semio_framework_job::StepContext<'_>) -> (patches::PatchTracker, ui_contract::UiPatch, semio_ui_runtime::SurfaceReconcilePublishedPatch) {
    let node = semio_plugin_window_transient::scene_surface("puzzle3d-main-perspective", semio_ui_contract::SurfaceKind::World3d, &nakagin_scale_world_scene(), "3D view", None).expect("nakagin world surface");
    let tree = semio_plugin_window_transient::built_to_component_tree(node);
    let tracker = patches::PatchTracker::new();
    tracker.begin(surface.to_string(), tree).expect("mounted admission");
    let mut owner = None;
    for _ in 0..5_000_000 {
        if !tracker.has_publishable_work() {
            break;
        }
        tracker.drive_one(cx).expect("original patch fixture semantic step");
        if let Some(ready) = tracker.take_ready_patch() {
            owner = Some(ready);
            break;
        }
    }
    let mut ready = owner.expect("published patch");
    let mut payload = ui_contract::UiPendingPatch::default();
    let mut published = None;
    ready.publish_into(&mut payload, &mut published, semio_ui_runtime::SurfaceReconcileReadyPatch::required_publish_bytes()).expect("publication grant");
    let patch = payload.source_mut().expect("payload").take().expect("published patch");
    while !ready.close_step_with_grant(PATCH_RETIREMENT_ITEMS_PER_UNIT, PATCH_RETIREMENT_BYTES_PER_UNIT).expect("ready close").complete {}
    (tracker, patch, published.expect("published authority"))
}

/// ⏱️ Wave W-B2 (ticket 26/09/02): a Nakagin `interactionSelect` turn's world-3d surface must retire
/// every one of its ladders — the published patch AND the mounted tracker's close — inside a
/// SINGLE-DIGIT number of reactor turns. A retained table rides the same ladders since ticket 26/09/18
/// U5 §6b: its rows are ordinary `TableRow` built nodes, never a second retire arena of their own.
#[test]
fn a_nakagin_scale_world_turn_retires_every_ladder_within_a_handful_of_reactor_turns() {
    let mut original_caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("independently authored original patch fixture caller");
    let mut original_context=original_caller.context();let cx=&mut original_context;
    let result=(||{
    let _guard = semio_ui_runtime::surface_reconcile_registry_test_guard();
    let instance = 3u32;
    let (tracker, patch, mut published) = mount_and_publish_nakagin_world(&format!("{instance}:puzzle3d-main-perspective"),cx);
    while !published.close_step_with_grant(PATCH_RETIREMENT_ITEMS_PER_UNIT, PATCH_RETIREMENT_BYTES_PER_UNIT).expect("published close").complete {}
    let mut world = ui_contract::UiPendingPatch::default();
    *world.source_mut().expect("writable payload") = Some(patch);
    let key = instance_lifetime::NativeCloseKey::fixture(instance, 1);
    tracker.reserve_close_instance(key).expect("exact close reservation");
    tracker.activate_close_instance(key).expect("activate retained close");
    let (mut turns, mut world_done, mut surface_done) = (0usize, false, false);
    while !world_done || !surface_done {
        turns += 1;
        assert!(turns < 100_000, "world retirement never completed after {turns} turns");
        for _ in 0..PATCH_CLOSE_UNITS_PER_TURN {
            if world_done {
                break;
            }
            world_done = world.close_step(PATCH_RETIREMENT_ITEMS_PER_UNIT, PATCH_RETIREMENT_BYTES_PER_UNIT).expect("world patch retirement").complete;
        }
        for _ in 0..PATCH_CLOSE_UNITS_PER_TURN {
            if tracker.close_step(cx).expect("original patch fixture close step") {
                break;
            }
        }
        for _ in 0..PATCH_CLOSE_UNITS_PER_TURN {
            if semio_ui_runtime::close_surface_reconcile_handback_one().expect("surface handback retirement") {
                break;
            }
        }
        surface_done = tracker.close_instance_complete(key).expect("exact close receipt");
    }
    tracker.release_close_instance(key).expect("final ACK releases close slot");
    assert!(turns < 10, "a world-3d turn must retire every ladder inside a single-digit number of reactor turns; observed {turns} turns");

    })();
    let fuel=original_context.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original patch fixture caller paid source close");result
}

/// 🕹️ Wave B48 LAW: a retired publication remains blocked until its exact host ACK, then the surface
/// becomes re-reservable so the next dirty render actually renders.
///
/// 🧾️ `PatchTracker::reserve_mounted` refuses a slot that still holds an output, a producer or a job, or
/// whose reconciler is checked out, and the turn then only `defer`s that render
/// (`⚛️reactor/🔄️turn/🦀️.rs`). A slot that never returns to reservable is therefore a surface that never
/// re-renders again — silently, because `has_publishable_work` excludes a deferred surface whose slot
/// is not ready, so the guest answers "no more work" and the host's refresh answers `unchanged` from the
/// stale retained tree.
///
/// 🐛️ That is exactly the shape measured live on `:6013` at wasm #58 (wave B48 §3): after a pick, with
/// the right scope declared and all three world bodies asked for and none dropped, the guest answered
/// `changed:[]` with every retained surface still at **revision 1** — on the 1-object document, where no
/// reconcile is large enough to still be in flight. This law is the native question behind that reading,
/// and it names the slot state in its own failure message so a red run says WHICH family held it.
#[test]
fn a_retired_surface_publication_leaves_its_slot_reservable_for_the_next_dirty_render() {
    let mut original_caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("independently authored original patch fixture caller");
    let mut original_context=original_caller.context();let cx=&mut original_context;
    let result=(||{
    let _guard = semio_ui_runtime::surface_reconcile_registry_test_guard();
    let instance = 11u32;
    let surface = format!("{instance}:puzzle3d-main-perspective");
    let (tracker, patch, published) = mount_and_publish_nakagin_world(&surface,cx);
    let revision = patch.revision.0;
    assert_eq!(published.generation(), 1, "the receipt belongs to this mounted generation");
    let (_turns, _units) = retirement_turns(patch, PATCH_RETIREMENT_ITEMS_PER_UNIT, PATCH_RETIREMENT_BYTES_PER_UNIT, PATCH_CLOSE_UNITS_PER_TURN);
    let key = instance_lifetime::NativeCloseKey::fixture(instance, 1);
    let id = ui_contract::SurfaceId::try_from(surface.clone()).expect("fixture surface id");
    let mut steps = 0usize;
    loop {
        assert!(tracker.reserve_mounted(id.clone(), key).is_err(), "the host has not acknowledged the published revision");
        if tracker.debug_state().contains("slot-unacknowledged") { break; }
        assert!(steps < 65_536, "publication did not reach its ACK frontier: {}", tracker.debug_state());
        steps += 1;
        tracker.drive_one(cx).expect("original patch fixture semantic step");
        tracker.close_step(cx).expect("original patch fixture close step");
        let _ = semio_ui_runtime::close_surface_reconcile_handback_one();
    }
    let mut published = Some(published);
    let mut acknowledgement = None;
    assert!(semio_ui_runtime::SurfaceReconcilePublishedPatch::acknowledge_into(&mut published, &mut acknowledgement, &surface, revision, semio_ui_runtime::SurfaceReconcilePublishedPatch::required_acknowledge_bytes()).expect("exact host receipt"));
    assert!(tracker.mark_published_ack(acknowledgement.as_ref().expect("retained acknowledgement")).expect("matching mounted receipt"));
    let mut acknowledgement = acknowledgement.take().unwrap();
    while !acknowledgement.close_step_with_grant(PATCH_RETIREMENT_ITEMS_PER_UNIT, PATCH_RETIREMENT_BYTES_PER_UNIT).expect("acknowledgement close").complete {}
    assert!(acknowledgement.terminal_is_empty());
    let mut steps = 0usize;
    let grant = loop {
        match tracker.reserve_mounted(id.clone(), key) {
            Ok(grant) => break grant,
            Err(_refused) => {
                assert!(steps < 1_000_000, "a published-and-retired world surface never became reservable again after {steps} reconcile steps, so every later dirty render of it would be deferred forever: {}", tracker.debug_state());
                steps += 1;
                tracker.drive_one(cx).expect("original patch fixture semantic step");
                tracker.close_step(cx).expect("original patch fixture close step");
                let _ = semio_ui_runtime::close_surface_reconcile_handback_one();
            }
        }
    };
    grant.cancel();
    assert!(tracker.reserve_mounted(id, key).is_ok(), "a cancelled reservation releases the slot for the render that follows it: {}", tracker.debug_state());

    })();
    let fuel=original_context.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original patch fixture caller paid source close");result
}
