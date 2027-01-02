/// 🚦️ Dispatch cursors, frame deferred and maintenance: the native entrypoint driver, the manifest edges, the dispatch cursors, the frame deferred cursor and cancel, the catalogue terminal pair, the maintenance authority, refusal cell and test owner.

use semio_renderer_wgpu_runtime_mailbox::FrameOriginalRecovery;
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn presenter_drains_the_original_deferred_source_before_restoration() {
    let runtime = native_reference_runtime();
    let interaction = frame_maintenance_test_owner(122, 0).interaction.take().expect("interaction fixture");
    let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let mut cursor = FrameDeferredCursor::new(FrameActionOwners::default(), false, false, false, false, 122, caller.alias());
    for _ in 0..16 { if caller.turn_funded(64, |cx| cursor.admit_original(cx)).unwrap() { break; } }
    assert!(cursor.original.is_some());
    {
        let mut owner = runtime.try_lock().unwrap();
        owner.interaction = Some(interaction);
        let checked_out = owner.check_out_interaction("presenter-source-law").unwrap();
        let mut queue = runtime.0.completions.lock().unwrap();
        assert!(queue.reserve_interaction());
        queue.finish(returned_completion(122, RuntimeApply::ResumeFrameDeferred { interaction: Some(checked_out), cursor: Some(cursor) }));
    }
    let mut restored = false;
    for _ in 0..64 {
        if caller.turn_funded(64, |cx| runtime.restore_presenter_interaction_step(cx)).unwrap() == PresenterInteractionStep::Restored { restored = true; break; }
    }
    assert!(restored);
    let mut completion = runtime.0.completions.lock().unwrap().take_at(0).expect("deferred cursor stays queued");
    let RuntimeApply::ResumeFrameDeferred { interaction, cursor } = &mut completion.apply else { panic!("deferred continuation") };
    assert!(interaction.is_none());
    let mut cursor = cursor.take().unwrap();
    assert!(cursor.original.is_none(), "original caller is settled before early restoration");
    cursor.begin_close();
    while !caller.turn_funded(64, |cx| cursor.close_step(cx)).unwrap() {}
    caller.finish();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn presenter_restores_only_the_checked_out_interaction_and_retains_its_deferred_cursor() {
    let runtime = native_reference_runtime();
    let interaction = frame_maintenance_test_owner(121, 0).interaction.take().expect("interaction fixture");
    {
        let mut owner = runtime.try_lock().expect("runtime owner");
        owner.interaction = Some(interaction);
        let checked_out = owner.check_out_interaction("presenter-return-law").expect("exact checkout owner");
        let cursor = FrameDeferredCursor::new(FrameActionOwners::default(), false, false, false, false, 121, semio_framework_job::root_cancel_token());
        let mut queue = runtime.0.completions.lock().expect("runtime completion mailbox lock");
        assert!(queue.reserve_interaction());
        queue.finish(returned_completion(121, RuntimeApply::ResumeFrameDeferred { interaction: Some(checked_out), cursor: Some(cursor) }));
    }

    let mut original = OriginalRendererFixture::new();
    assert_eq!(original.turn(|cx| runtime.restore_presenter_interaction_step(cx)).unwrap(), PresenterInteractionStep::Restored);
    assert!(runtime.try_lock().expect("restored runtime").interaction_available(), "the presenter-only step returns the exact checked-out state");
    let mut completion = runtime.0.completions.lock().expect("runtime completion mailbox lock").take_at(0).expect("deferred cursor remains queued");
    assert!(!completion.restores_interaction);
    let RuntimeApply::ResumeFrameDeferred { interaction, cursor } = &mut completion.apply else { panic!("exact deferred continuation") };
    assert!(interaction.is_none(), "the returned state cannot be applied twice");
    let mut cursor = cursor.take().expect("the deferred cursor remains owned for post-presentation apply");
    cursor.begin_close();
    while !original.turn(|cx| cursor.close_step(cx)).unwrap() {}
    assert!(cursor.terminal_is_empty());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn original_mailbox_apply_and_removal_progress_with_one_unit_loans() {
    let runtime = native_reference_runtime();
    assert!(runtime.0.completions.lock().unwrap().enqueue(RuntimeCompletion { key: Some("window-metrics"), revision: 121, requires_interaction: false, restores_interaction: false, apply: RuntimeApply::Resize { width: 640.0, height: 480.0, dpr: 1.0 } }));
    let mut original = OriginalRendererFixture::new();
    for turn in 0..2 {
        assert!(original.turn(|cx| { let deadline = cx.deadline_us(); cx.with_original_work_loan(1, deadline, |cx| runtime.apply_pending_step(cx)) }).unwrap());
        let queue = runtime.0.completions.lock().unwrap();
        assert_eq!(queue.len(), usize::from(turn == 0));
        if turn == 0 { assert!(matches!(queue.ready.front().unwrap().apply, RuntimeApply::Applied)); }
    }
    assert_eq!(runtime.0.applied_window_metrics_revision.load(Ordering::Acquire), 121);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn original_recovery_returns_the_same_interaction_and_cursor_before_unique_cell_release() {
    let runtime = native_reference_runtime();
    let owner = frame_maintenance_test_owner(241, 1);
    let identity = owner.interaction.as_ref().unwrap().shell.plugins.plugin_filter.as_ptr();
    let cell = Arc::new(FrameExecutionOwnerCell::new(owner));
    let witness = cell.clone();
    *runtime.0.original_recovery.lock().unwrap() = Some(FrameOriginalRecovery::Maintenance(FrameMaintenanceRefusal { owner: cell, reservation_live: false }));
    let mut original = OriginalRendererFixture::new();
    let before = original.receipt();
    assert!(!original.limited(semio_framework_value::RetainedCloneGrant { maximum_items: 0, ..renderer_law_stock() }, |cx| { let mut owner = runtime.try_lock().unwrap(); runtime.recover_original_frame_step(&mut owner, cx) }).unwrap());
    assert_eq!(original.receipt(), before);
    assert!(original.turn(|cx| { let mut owner = runtime.try_lock().unwrap(); runtime.recover_original_frame_step(&mut owner, cx) }).unwrap());
    assert_eq!(runtime.try_lock().unwrap().interaction.as_ref().unwrap().shell.plugins.plugin_filter.as_ptr(), identity);
    assert!(original.turn(|cx| { let mut owner = runtime.try_lock().unwrap(); runtime.recover_original_frame_step(&mut owner, cx) }).unwrap());
    assert!(runtime.try_lock().unwrap().pending_frame_deferred.is_some());
    let (_, denied_heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| original.turn(|cx| { let mut owner = runtime.try_lock().unwrap(); runtime.recover_original_frame_step(&mut owner, cx) }).unwrap());
    assert_eq!((denied_heap.requested_bytes, denied_heap.released_bytes), (0, 0));
    assert!(runtime.0.original_recovery.lock().unwrap().is_some());
    drop(witness);
    let before = original.receipt();
    let (released, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| original.turn(|cx| { let mut owner = runtime.try_lock().unwrap(); runtime.recover_original_frame_step(&mut owner, cx) }).unwrap());
    assert!(released);
    let after = original.receipt();
    assert_eq!((heap.requested_bytes, heap.released_bytes), (0, semio_framework_value::shared_retirement_allocation_bytes::<FrameExecutionOwnerCell<FrameMaintenanceOwner>>()));
    assert_eq!(after.released_bytes - before.released_bytes, heap.released_bytes);
    assert!(runtime.0.original_recovery.lock().unwrap().is_none());
    for _ in 0..32768 { if original.turn(|cx| runtime.close_input_step(cx)).unwrap() { return; } }
    panic!("returned original cursor did not finish bounded close");
}

#[test]
fn native_binary_owns_exactly_one_entrypoint_driver() {
    assert_eq!(BINARY_SOURCE().matches(concat!("block", "_on(")).count(), 1);
    assert_eq!(BINARY_SOURCE().matches("drive_native_entrypoint(").count(), 3);
}

#[test]
fn manifest_has_no_retired_direct_edges() {
    assert!(!MANIFEST_SOURCE().contains(concat!("poll", "ster =")));
    assert!(!MANIFEST_SOURCE().contains(concat!("wasm-bindgen", "-test")));
    assert!(!MANIFEST_SOURCE().lines().any(|line| line.trim_start().starts_with("naga =")));
    assert!(!MANIFEST_SOURCE().lines().any(|line| line.trim_start().starts_with("rfd =")));
    assert!(!MANIFEST_SOURCE().lines().any(|line| line.trim_start().starts_with("ureq =")));
}

#[test]
fn runtime_dispatch_cursor_merges_retained_pointer_by_input_generation() {
    let pointer = ui_host::PointerMoveSample {
        pointer: ui_render::PointerInfo { id: ui_render::PointerId(1), kind: ui_render::PointerKind::Mouse, pressure: None, tilt: None },
        x: 1.0,
        y: 2.0,
        modifiers: ui_render::EventModifiers { shift: true, ..Default::default() },
        generation: ui_host::InputGeneration(2),
    };
    let scroll = ui_host::DiscreteEvent { event: ui_render::DispatchEvent::Scroll { x: 3.0, y: 4.0, delta_x: 5.0, delta_y: 6.0, modifiers: ui_render::EventModifiers { ctrl: true, ..Default::default() } }, generation: ui_host::InputGeneration(1) };
    let key = ui_host::DiscreteEvent { event: ui_render::DispatchEvent::KeyDown { key: "A".to_string(), modifiers: ui_render::EventModifiers::default(), repeat: false, physical: None }, generation: ui_host::InputGeneration(3) };
    let mut events = ui_host::DrainedEvents { pointer_move: Some(pointer), ..Default::default() };
    events.discrete[0] = Some(scroll);
    events.discrete[1] = Some(key);
    let mut caller=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::new(semio_framework_job::RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 });let mut source=None;for _ in 0..16{if caller.turn_funded(64,|cx|super::RuntimeDispatchSource::admit(&mut source,cx)).unwrap(){break}}let original=source.expect("the original dispatch source admits within bounded turns");
    let mut cursor = RuntimeDispatchCursor::new(events,original);

    assert!(matches!(cursor.take_next(), Some(ui_render::DispatchEvent::Scroll { .. })));
    assert!(matches!(cursor.take_next(), Some(ui_render::DispatchEvent::PointerMove { .. })));
    assert!(matches!(cursor.take_next(), Some(ui_render::DispatchEvent::KeyDown { .. })));
    assert!(cursor.take_next().is_none());
    assert!(caller.turn(|cx|cursor.close_step(cx)).unwrap());
    assert!(cursor.terminal_is_empty());caller.finish();
}

#[test]
fn runtime_dispatch_cursor_retires_one_owned_event_per_step() {
    let mut events = ui_host::DrainedEvents::default();
    for (index, slot) in events.discrete.iter_mut().enumerate() {
        *slot = Some(ui_host::DiscreteEvent { event: ui_render::DispatchEvent::Paste { text: "x".repeat(4096) }, generation: ui_host::InputGeneration(index as u64) });
    }
    let mut caller=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::new(semio_framework_job::RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 });let mut source=None;for _ in 0..16{if caller.turn_funded(64,|cx|super::RuntimeDispatchSource::admit(&mut source,cx)).unwrap(){break}}let original=source.expect("the original dispatch source admits within bounded turns");
    let mut cursor = RuntimeDispatchCursor::new(events,original);
    for _ in 0..cursor.events.discrete.len() {
        assert!(!caller.turn(|cx|cursor.close_step(cx)).unwrap());
    }
    assert!(caller.turn(|cx|cursor.close_step(cx)).unwrap());
    assert!(cursor.terminal_is_empty());caller.finish();
}

#[test]
fn frame_deferred_cursor_advances_one_owned_operation_in_order() {
    let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let mut actions = FrameActionOwners::default();
    assert!(actions.try_push(ActionDescriptor { controller_id: "a".to_string(), action: "one".to_string(), args: None }).is_ok());
    assert!(actions.try_push(ActionDescriptor { controller_id: "b".to_string(), action: "two".to_string(), args: None }).is_ok());
    let mut cursor = FrameDeferredCursor::new(actions, true, true, true, true, 1, caller.alias());
    assert_eq!(cursor.checkout_site(), "frame-deferred-shell-maintenance");
    assert!(matches!(cursor.take_next(), Some(FrameDeferredWork::ShellMaintenance)));
    assert_eq!(cursor.checkout_site(), "frame-deferred-pump-sync");
    assert!(matches!(cursor.take_next(), Some(FrameDeferredWork::PumpSync)));
    assert_eq!(cursor.checkout_site(), "frame-deferred-action");
    assert!(matches!(cursor.take_next(), Some(FrameDeferredWork::Action(action)) if action.descriptor.action == "one"));
    assert_eq!(cursor.checkout_site(), "frame-deferred-action");
    assert!(matches!(cursor.take_next(), Some(FrameDeferredWork::Action(action)) if action.descriptor.action == "two"));
    assert_eq!(cursor.checkout_site(), "frame-deferred-tutorial-flush");
    assert!(matches!(cursor.take_next(), Some(FrameDeferredWork::FlushTutorial)));
    assert_eq!(cursor.checkout_site(), "frame-deferred-settle");
    assert!(matches!(cursor.take_next(), Some(FrameDeferredWork::Settle)));
    assert_eq!(cursor.checkout_site(), "frame-deferred-empty");
    assert!(cursor.take_next().is_none());
    while !caller.turn(|cx|cursor.close_step(cx)).unwrap() {}
    assert!(cursor.terminal_is_empty());caller.finish();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn renderer_input_retirement_drains_ready_handback_resident_cursor_and_staged_actions() {
    let runtime = native_reference_runtime();
    let mut interaction = frame_maintenance_test_owner(141, 0).interaction.take().unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🧾️correlated-action-receipts/🔣️.json")).unwrap();
    let rows = fixture["receipts"].as_array().unwrap();
    let mut groups = Vec::new();
    for pair in rows.chunks(2) {
        let mut batch = interaction.input.reserve_actions(pair.len(), pair.len() * 128).unwrap();
        for row in pair {
            batch
                .action("writer", row["action"].as_str().unwrap(), 128, |builder| {
                    builder.set_receipt(semio_ui_action::ActionQueueReceipt { source: semio_ui_action::ActionQueueReceiptSource::CanvasTextEditor,
                        token: std::num::NonZeroU64::new(row["token"].as_u64().unwrap()).unwrap(),
                        member: row["member"].as_u64().unwrap() as u8,
                        abort_correlation_on_error: row["abort"].as_bool().unwrap(),
                    })
                })
                .unwrap();
        }
        batch.publish().unwrap();
        let mut actions = FrameActionOwners::default();
        for _ in pair {
            assert!(matches!(transfer_frame_input_action(&mut interaction.input, &mut actions), Ok(FrameInputActionStep::Pending | FrameInputActionStep::Transferred)));
        }
        groups.push(actions);
    }
    let resident = groups.pop().unwrap();
    let handback = groups.pop().unwrap();
    let mut batch = interaction.input.reserve_actions(2, 256).unwrap();
    for member in 0..2 {
        batch
            .action("writer", "textEdit", 128, |builder| builder.set_receipt(semio_ui_action::ActionQueueReceipt { source: semio_ui_action::ActionQueueReceiptSource::CanvasTextEditor, token: std::num::NonZeroU64::new(fixture["stagedToken"].as_u64().unwrap()).unwrap(), member, abort_correlation_on_error: member == 0 }))
            .unwrap();
    }
    batch.publish().unwrap();
    let mut staged = FrameActionOwners::default();
    assert_eq!(transfer_frame_input_action(&mut interaction.input, &mut staged), Ok(FrameInputActionStep::Pending));
    {
        let mut owner = runtime.try_lock().unwrap();
        owner.interaction = Some(interaction);
        let returned = owner.check_out_interaction("receipt-retirement").unwrap();
        owner.frame_actions = staged;
        owner.pending_frame_deferred = Some(FrameDeferredCursor::new(resident, false, false, false, false, 141, semio_framework_job::root_cancel_token()));
        let mut queue = runtime.0.completions.lock().unwrap();
        assert!(queue.reserve_interaction());
        queue.finish(returned_completion(141, RuntimeApply::ResumeFrameDeferred { interaction: Some(returned), cursor: Some(FrameDeferredCursor::new(handback, false, false, false, false, 141, semio_framework_job::root_cancel_token())) }));
    }
    let mut caller=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    assert!(!caller.turn(|cx|runtime.close_input_step(cx)).unwrap());
    assert!(runtime.try_lock().unwrap().interaction_available());
    for step in 0..64 {
        if caller.turn(|cx|runtime.close_input_step(cx)).unwrap() {
            assert!(step > 3);
            break;
        }
        assert!(step < 63, "retirement must finish within its finite owner count");
    }
    let owner = runtime.try_lock().unwrap();
    assert!(owner.pending_frame_deferred.is_none());
    assert!(owner.frame_actions.is_empty());
    assert!(owner.interaction.as_ref().unwrap().input.terminal_is_empty());
    assert_eq!(runtime.0.completions.lock().unwrap().len(), 0);
    caller.finish();
}

#[test]
fn frame_deferred_cancel_retires_one_action_per_step() {
    let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let mut actions = FrameActionOwners::default();
    for index in 0..WORLD3D_DEADLINE_CAPACITY {
        assert!(actions.try_push(ActionDescriptor { controller_id: index.to_string(), action: "cancel".to_string(), args: None }).is_ok());
    }
    let mut cursor = FrameDeferredCursor::new(actions, false, true, false, false, 1, caller.alias());
    let mut turns = 0;
    while !cursor.terminal_is_empty() {
        let before = cursor.actions.len;
        caller.turn(|cx| cursor.close_step(cx)).unwrap();
        assert!(before - cursor.actions.len <= 1, "one original callback cannot discard two admitted actions");
        turns += 1;
        assert!(turns < 32768, "all descriptor scaffolds and original fields must reach paid close");
    }
    assert!(cursor.terminal_is_empty());
    caller.finish();
}

#[test]
fn catalogue_terminal_pair_never_partially_enters_the_frame_action_owner() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🛒️canvas-catalogue-terminal/🔣️.json")).unwrap();
    let frame = &fixture["frameOwner"];
    assert_eq!(WORLD3D_DEADLINE_CAPACITY, frame["capacity"].as_u64().unwrap() as usize);
    let mut actions = FrameActionOwners::default();
    for index in 0..frame["occupiedBeforePair"].as_u64().unwrap() as usize {
        actions.try_push(ActionDescriptor { controller_id: "fixture".into(), action: format!("occupied-{index}"), args: None }).unwrap();
    }
    let mut input = InputState::<ActionDescriptor>::default();
    let mut batch = input.reserve_actions(2, 512).unwrap();
    batch
        .action("layout-play", "canvasDragLeave", 256, |builder| {
            builder.begin_object(None)?;
            builder.string(Some("surfaceId"), "canvas.catalogue.terminal")?;
            builder.end_container()
        })
        .unwrap();
    batch
        .action("layout-play", "canvasDrop", 256, |builder| {
            builder.begin_object(None)?;
            builder.string(Some("surfaceId"), "canvas.catalogue.terminal")?;
            builder.string(Some("dragData"), "{\"kind\":\"rect\"}")?;
            builder.end_container()
        })
        .unwrap();
    batch.publish().unwrap();
    assert_eq!(transfer_frame_input_action(&mut input, &mut actions), Ok(FrameInputActionStep::Deferred), "expected capacity pressure defers the whole source batch without faulting the frame");
    assert_eq!(input.take_action_batch_len_step(), Ok(Some(2)), "refusal retains the complete source batch at its original owner");
    assert_eq!(actions.pop_front().unwrap().descriptor.action, "occupied-0", "the previously published FIFO remains independently drainable");
    assert_eq!(transfer_frame_input_action(&mut input, &mut actions), Ok(FrameInputActionStep::Pending), "one opportunity materializes only the first member into the staged owner");
    assert_eq!(input.take_action_batch_len_step(), Ok(Some(1)), "the unpublished drop remains source-owned between opportunities");
    assert_eq!(transfer_frame_input_action(&mut input, &mut actions), Ok(FrameInputActionStep::Transferred));
    assert_eq!(input.take_action_batch_len_step(), Ok(None));
    let mut published = Vec::new();
    while let Some(action) = actions.pop_front() {
        published.push(action.descriptor.action);
    }
    assert_eq!(published.first().map(String::as_str), Some("occupied-1"));
    assert_eq!(published[published.len() - 2..].iter().map(String::as_str).collect::<Vec<_>>(), ["canvasDragLeave", "canvasDrop"]);
    assert_eq!(frame["expectedPairAdmission"], "refusedWhole");
}

#[test]
fn a_fault_after_staging_leave_retires_the_source_drop_before_a_later_single_dispatches() {
    let mut input = InputState::<ActionDescriptor>::default();
    let mut terminal = input.reserve_actions(2, 64).unwrap();
    terminal.action("fixture", "canvasDragLeave", 32, |_| Ok(())).unwrap();
    terminal.action("fixture", "canvasDrop", 32, |_| Ok(())).unwrap();
    terminal.publish().unwrap();
    input.reserve_action("fixture", "later", 16).unwrap().publish().unwrap();
    let mut actions = FrameActionOwners::default();
    assert_eq!(transfer_frame_input_action(&mut input, &mut actions), Ok(FrameInputActionStep::Pending));
    input.record_action_fault(semio_ui_action::BoundedActionFault::ByteCredits);
    let mut faulted = false;
    for _ in 0..semio_ui_action::ACTION_BATCH_ITEM_CAPACITY * 2 + 2 {
        match transfer_frame_input_action(&mut input, &mut actions) {
            Err("bounded frame input action batch source faulted") => {
                faulted = true;
                break;
            }
            Ok(FrameInputActionStep::Pending) => {}
            other => panic!("fault retirement published or deferred a terminal member: {other:?}"),
        }
    }
    assert!(faulted, "the batch fault becomes observable after bounded staged/source retirement");
    assert!(actions.is_empty(), "no terminal prefix entered the dispatch ledger");
    assert_eq!(transfer_frame_input_action(&mut input, &mut actions), Ok(FrameInputActionStep::Transferred));
    assert_eq!(actions.pop_front().unwrap().descriptor.action, "later", "the independent successor remains the next dispatchable owner");
    assert_eq!(input.take_action_batch_len_step(), Ok(None));
}

#[test]
fn frame_deferred_cancel_token_closes_one_exact_owner_per_grant() {
    let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let mut actions = FrameActionOwners::default();
    assert!(actions.try_push(ActionDescriptor { controller_id: "cancel-owner".to_string(), action: "one".to_string(), args: None }).is_ok());
    let mut cursor = FrameDeferredCursor::new(actions, true, true, true, false, 17, caller.alias());
    caller.turn(|cx| cx.original_cancel_token().cancel_now());
    assert!(cursor.cancel.as_ref().is_some_and(|cancel| cancel.is_cancelled_now()));
    cursor.begin_close();
    let mut turns = 0;
    while !cursor.terminal_is_empty() { caller.turn(|cx| cursor.close_step(cx)).unwrap(); turns += 1; assert!(turns < 1024); }
    assert!(turns > 4, "descriptor fields, cancellation return and scalar removal have distinct original frontiers");
    assert!(cursor.terminal_is_empty());
    caller.finish();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn frame_maintenance_authority_refuses_aba_and_releases_the_exact_generation() {
    let authority = FrameMaintenanceAuthority::new();
    assert!(authority.try_reserve(41));
    assert!(authority.is_live(41));
    assert!(!authority.try_reserve(42));
    assert!(!authority.release(42));
    assert!(authority.is_live(41));
    assert!(authority.release(41));
    assert!(!authority.is_live(41));
    assert!(authority.try_reserve(42));
    assert!(authority.release(42));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn frame_maintenance_refusal_cell_recovers_exact_identity_without_blocking() {
    let owner = Box::new(73u64);
    let identity = owner.as_ref() as *const u64;
    let cell = FrameExecutionOwnerCell::new(owner);
    let Some(owner) = cell.try_take() else { panic!("exact owner admission") };
    assert_eq!(owner.as_ref() as *const u64, identity);
    assert!(cell.try_take().is_none());
    assert!(cell.try_restore(owner).is_ok());
    let Some(owner) = cell.try_take() else { panic!("exact owner handback") };
    assert_eq!(owner.as_ref() as *const u64, identity);
    assert!(cell.try_take().is_none());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn frame_maintenance_cancel_and_stale_each_close_one_populated_owner_per_grant() {
    let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let mut cancelled_actions = FrameActionOwners::default();
    assert!(cancelled_actions.try_push(ActionDescriptor { controller_id: "cancelled".to_string(), action: "one".to_string(), args: None }).is_ok());
    let mut cancelled = FrameDeferredCursor::new(cancelled_actions, false, false, false, false, 81, caller.alias());
    caller.turn(|cx| cx.original_cancel_token().cancel_now());
    assert_eq!(frame_maintenance_terminal_fault(cancelled.cancel.as_ref().is_some_and(|cancel| cancel.is_cancelled_now()), false), Some("frame maintenance cancelled"));
    cancelled.begin_close();
    let before = cancelled.actions.len;
    assert!(!caller.turn(|cx| cancelled.close_step(cx)).unwrap());
    assert_eq!(before - cancelled.actions.len, 1);
    while !caller.turn(|cx| cancelled.close_step(cx)).unwrap() {}
    assert!(cancelled.terminal_is_empty());

    let authority = FrameMaintenanceAuthority::new();
    assert!(authority.try_reserve(82));
    assert!(authority.release(82));
    let mut stale_actions = FrameActionOwners::default();
    assert!(stale_actions.try_push(ActionDescriptor { controller_id: "stale".to_string(), action: "one".to_string(), args: None }).is_ok());
    let mut stale = FrameDeferredCursor::new(stale_actions, false, false, false, false, 82, caller.alias());
    assert_eq!(frame_maintenance_terminal_fault(false, !authority.is_live(stale.generation)), Some("frame maintenance generation became stale"));
    stale.begin_close();
    let before = stale.actions.len;
    assert!(!caller.turn(|cx| stale.close_step(cx)).unwrap());
    assert_eq!(before - stale.actions.len, 1);
    while !caller.turn(|cx| stale.close_step(cx)).unwrap() {}
    assert!(stale.terminal_is_empty());
    caller.finish();
}

#[cfg(not(target_arch = "wasm32"))]
fn frame_maintenance_test_owner(generation: u64, actions: usize) -> FrameMaintenanceOwner {
    let mut action_owners = FrameActionOwners::default();
    for index in 0..actions {
        assert!(action_owners.try_push(ActionDescriptor { controller_id: format!("owner-{index}"), action: "close".to_string(), args: None }).is_ok());
    }
    let interaction = AppInteractionState {
        shell: ShellState::new(Vec::new(), "maintenance-owner".to_string(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native),
        input: InputState::default(),
        theme: Theme::default(),
        theme_dark: false,
        last_pointer_x: 0.0,
        last_pointer_y: 0.0,
        pointer_down: false,
        pointer_button: 0,
        pointer_capture: semio_renderer_wgpu_shell_input::PointerCapture::default(),
        pending_board_pointer: None,
        modifiers: PointerModifiers::default(),
        space_pressed: false,
        wheel_zoom_deadline_ms: 0.0,
        text_streams: std::array::from_fn(|_| None),
        text_fault: None,
        frame_fault: None,
        text_cancel_pending: false,
        last_sync_pump_ms: 0.0,
    };
    FrameMaintenanceOwner { interaction: Some(interaction), cursor: Some(FrameDeferredCursor::new(action_owners, true, true, true, false, generation, semio_framework_job::root_cancel_token())), deadline_ms: Some(u64::MAX), restart: true }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn exhausted_interaction_credits_defer_the_deferred_apply_without_a_frame_fault() {
    let runtime = native_reference_runtime();
    let handle = runtime.downgrade();
    let interaction = frame_maintenance_test_owner(131, 0).interaction.take().expect("interaction fixture");
    {
        let mut queue = runtime.0.completions.lock().expect("runtime completion mailbox lock");
        while queue.reserve_interaction() {}
    }
    let mut original = OriginalRendererFixture::new();
    let mut cursor = Some(FrameDeferredCursor::new(FrameActionOwners::default(), true, false, false, false, 131, semio_framework_job::root_cancel_token()));
    let mut owner = runtime.try_lock().expect("runtime owner");
    owner.interaction = Some(interaction);
    let started = original.turn(|cx| RuntimeApply::start_frame_deferred(&mut cursor, &mut *owner, &handle, cx)).unwrap();
    assert!(!started, "a full mailbox retries the apply on the next frame");
    assert!(owner.interaction_available(), "the refused checkout is returned to the runtime");
    assert!(owner.interaction.as_ref().is_some_and(|interaction| interaction.frame_fault.is_none()), "a capacity shortage is back-pressure, never a surface-closing frame fault");
    assert!(cursor.is_some(), "the deferred cursor keeps its work for the retry");
    drop(owner);
    assert!(runtime.0.frame_fault.lock().expect("runtime frame fault lock").is_none());
    cursor.take().expect("deferred cursor").begin_close();
}

#[test]
fn capacity_refusals_and_maintenance_deadlines_never_publish_a_surface_closing_frame_fault() {
    let apply = semio_renderer_wgpu_test_support::repo_text("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🔁️runtime-apply/🦀️.rs");
    assert!(!apply.contains("runtime dispatch completion credits exhausted"));
    assert!(!apply.contains("frame deferred completion credits exhausted"));
    let deadlines = semio_renderer_wgpu_test_support::repo_text("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📮️mailbox-impl/⏳️pending-work-deadlines-and-spawns/🦀️.rs");
    assert!(!deadlines.contains("frame maintenance bounded field exceeded its deadline"));
    assert!(!deadlines.contains("frame maintenance deadline expired"));
    let classifier = semio_renderer_wgpu_test_support::repo_text("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🦀️.rs");
    assert!(!classifier.contains("frame maintenance deadline expired"));
}

#[test]
fn deferred_original_source_is_scoped_to_each_returned_work() {
    let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let mut cursor = FrameDeferredCursor::new(FrameActionOwners::default(), true, false, false, false, 1, caller.alias());
    for _ in 0..16 { if caller.turn_funded(64, |cx| cursor.admit_original(cx)).unwrap() { break; } }
    assert!(cursor.original.is_some());
    caller.turn(|cx| cursor.validate_original(cx)).unwrap();
    while !caller.turn_funded(64, |cx| cursor.close_original_step(cx)).unwrap() {}
    assert!(cursor.original.is_none());
    for _ in 0..16 { if caller.turn_funded(64, |cx| cursor.admit_original(cx)).unwrap() { break; } }
    assert!(cursor.original.is_some());
    cursor.begin_close();
    while !caller.turn_funded(64, |cx| cursor.close_step(cx)).unwrap() {}
    assert!(cursor.terminal_is_empty());
    caller.finish();
}

#[test]
fn deferred_original_source_rejects_foreign_caller_and_closes_on_cancellation() {
    let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let mut cursor = FrameDeferredCursor::new(FrameActionOwners::default(), true, false, false, false, 1, caller.alias());
    for _ in 0..16 { if caller.turn_funded(64, |cx| cursor.admit_original(cx)).unwrap() { break; } }
    assert!(cursor.original.is_some());
    let mut foreign = crate::fixture_original_turn::FixtureTurnV1::with_identity(ui_contract::UI_WORKER_RETIREMENT_POLICY, semio_framework_job::OperationId(42), semio_framework_job::Generation(7));
    assert!(foreign.turn(|cx| cursor.validate_original(cx)).is_err());
    assert!(cursor.original.is_some());
    foreign.finish();
    cursor.begin_close();
    while !caller.turn_funded(64, |cx| cursor.close_step(cx)).unwrap() {}
    assert!(cursor.terminal_is_empty());
    caller.finish();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn workspace_clipboard_publishes_exactly_once_on_the_original_dispatch() {
    let mut interaction = frame_maintenance_test_owner(123, 0).interaction.take().expect("interaction fixture");
    let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let mut foreign = crate::fixture_original_turn::FixtureTurnV1::with_identity(
        ui_contract::UI_WORKER_RETIREMENT_POLICY,
        semio_framework_job::OperationId(42),
        semio_framework_job::Generation(7),
    );
    let clipboard = &mut interaction.shell.docs.native_clipboard;
    let source = caller.turn_funded(64, |cx| {
        let source = semio_ui_wgpu_input::ClipboardIntentSource {
            operation: cx.operation(),
            generation: cx.generation(),
            epoch: cx.original_source_epoch().unwrap(),
        };
        assert!(clipboard.bind(source, cx).unwrap());
        source
    });
    clipboard.wrote(true);
    let text = "é🧩日本語";
    assert!(foreign.turn(|cx| clipboard.advance(Some(text), Some(source), true, cx, |_| panic!("foreign publication"))).is_err());
    let mut published = None;
    for _ in 0..16 {
        let pending = caller.turn_funded(64, |cx| clipboard.advance(Some(text), Some(source), true, cx, |text| {
            assert!(published.replace(text).is_none());
        })).unwrap();
        if !pending { break; }
    }
    assert_eq!(published.as_deref(), Some(text));
    assert!(!clipboard.pending());

    let source = caller.turn_funded(64, |cx| {
        let source = semio_ui_wgpu_input::ClipboardIntentSource {
            operation: cx.operation(),
            generation: cx.generation(),
            epoch: cx.original_source_epoch().unwrap(),
        };
        assert!(clipboard.bind(source, cx).unwrap());
        source
    });
    clipboard.wrote(true);
    assert!(caller.turn_funded(64, |cx| clipboard.advance(Some(text), Some(source), true, cx, |_| panic!("partial publication"))).unwrap());
    assert!(caller.turn_funded(64, |cx| clipboard.close(cx)).unwrap());
    assert!(!clipboard.pending());
    foreign.finish();
    caller.finish();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn cancelled_workspace_paste_returns_the_borrowed_command_owner() {
    use semio_framework::manifest::{CommandAddress, CommandInvocation, CommandOwnerAddress};
    use semio_framework_value::DslValue;
    use semio_renderer_wgpu_shell_pointer::WorkspacePasteRequest;
    use semio_renderer_wgpu_ui_engine::retained_document_consumer::UiSurfaceToken;

    let interaction = frame_maintenance_test_owner(124, 0).interaction.take().expect("interaction fixture");
    let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let cursor = FrameDeferredCursor::new(FrameActionOwners::default(), false, false, false, false, 124, caller.alias());
    let mut owner = semio_renderer_wgpu_runtime_mailbox::FrameDeferredExecutionOwner::new(interaction, cursor, FrameDeferredWork::WorkspacePaste);
    let window = String::from("blueprint-2");
    let identity = window.as_ptr();
    let invocation = CommandInvocation {
        address: CommandAddress {
            owner: CommandOwnerAddress::App { plugin_id: "layout".into(), app_id: "editor".into() },
            command_id: "paste".into(),
        },
        arguments: [("windowId".into(), DslValue::String(window))].into(),
    };
    owner.workspace_paste_resume = Some(WorkspacePasteRequest::capture(invocation, semio_framework::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), 8, UiSurfaceToken::new(1, 4)).unwrap());
    assert!(owner.interaction.as_ref().unwrap().shell.docs.workspace_paste.is_none());
    owner.cancel_current();
    let (mut interaction, mut cursor) = owner.take_pair().expect("abandoned paste hands back the interaction");
    let mut request = interaction.shell.docs.workspace_paste.take().expect("original request returned for cancellation");
    assert_eq!(request.window_id().as_ptr(), identity);
    assert!(!request.started());
    let mut retired = false;
    for _ in 0..512 {
        if caller.turn_funded(64, |cx| request.close(&mut interaction.input, cx)).unwrap() {
            retired = true;
            break;
        }
    }
    assert!(retired);
    cursor.begin_close();
    while !caller.turn_funded(64, |cx| cursor.close_step(cx)).unwrap() {}
    caller.finish();
}


#[cfg(not(target_arch = "wasm32"))]
#[test]
fn deferred_handback_retires_original_before_returning_interaction() {
    let runtime = native_reference_runtime();
    let interaction = frame_maintenance_test_owner(122, 0).interaction.take().expect("interaction fixture");
    let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let mut cursor = FrameDeferredCursor::new(FrameActionOwners::default(), false, false, false, false, 122, caller.alias());
    for _ in 0..16 { if caller.turn_funded(64, |cx| cursor.admit_original(cx)).unwrap() { break; } }
    let mut owner = runtime.try_lock().unwrap();
    owner.interaction = Some(interaction);
    let checked_out = owner.check_out_interaction("deferred-source-return-law").unwrap();
    let mut apply = RuntimeApply::ResumeFrameDeferred { interaction: Some(checked_out), cursor: Some(cursor) };
    let handle = runtime.downgrade();
    caller.turn_funded(64, |cx| apply.apply_step(&mut *owner, &handle, cx)).unwrap();
    let mut foreign = crate::fixture_original_turn::FixtureTurnV1::with_identity(ui_contract::UI_WORKER_RETIREMENT_POLICY, semio_framework_job::OperationId(42), semio_framework_job::Generation(7));
    assert!(foreign.turn_funded(64, |cx| apply.apply_step(&mut *owner, &handle, cx)).is_err());
    foreign.finish();
    for _ in 0..32 {
        caller.turn_funded(64, |cx| apply.apply_step(&mut *owner, &handle, cx)).expect("the same original source remains valid through its paid close");
        if owner.interaction_available() { break; }
    }
    assert!(owner.interaction_available(), "the checked-out interaction returns after source retirement");
    if let RuntimeApply::ResumeFrameDeferred { cursor: Some(cursor), .. } = &mut apply {
        cursor.begin_close();
        while !caller.turn_funded(64, |cx| cursor.close_step(cx)).unwrap() {}
    }
    drop(owner);
    caller.finish();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn cancelled_deferred_handback_rejects_foreign_and_finishes_retirement() {
    let runtime = native_reference_runtime();
    let interaction = frame_maintenance_test_owner(122, 0).interaction.take().expect("interaction fixture");
    let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let mut cursor = FrameDeferredCursor::new(FrameActionOwners::default(), false, false, false, false, 122, caller.alias());
    for _ in 0..16 { if caller.turn_funded(64, |cx| cursor.admit_original(cx)).unwrap() { break; } }
    let mut owner = runtime.try_lock().unwrap();
    owner.interaction = Some(interaction);
    let checked_out = owner.check_out_interaction("deferred-source-return-law").unwrap();
    let mut apply = RuntimeApply::ResumeFrameDeferred { interaction: Some(checked_out), cursor: Some(cursor) };
    let handle = runtime.downgrade();
    caller.turn_funded(64, |cx| apply.apply_step(&mut *owner, &handle, cx)).unwrap();
    let mut foreign = crate::fixture_original_turn::FixtureTurnV1::with_identity(ui_contract::UI_WORKER_RETIREMENT_POLICY, semio_framework_job::OperationId(42), semio_framework_job::Generation(7));
    assert!(foreign.turn_funded(64, |cx| apply.close_returned_interaction_step(&mut *owner, cx)).is_err());
    foreign.finish();
    for _ in 0..32 {
        caller.turn_funded(64, |cx| apply.close_returned_interaction_step(&mut *owner, cx)).expect("the same original source remains valid through its paid close");
        if owner.interaction_available() { break; }
    }
    assert!(owner.interaction_available(), "the checked-out interaction returns after source retirement");
    if let RuntimeApply::ResumeFrameDeferred { cursor: Some(cursor), .. } = &mut apply {
        cursor.begin_close();
        while !caller.turn_funded(64, |cx| cursor.close_step(cx)).unwrap() {}
    }
    drop(owner);
    caller.finish();
}

#[test]
fn retained_fifo_head_keeps_later_input_behind_the_owned_selection() {
    let mut input = InputState::<ActionDescriptor>::default();
    let mut frame = FrameActionOwners::default();
    input.reserve_action("c", "before", 16).unwrap().publish().unwrap();
    let claim = input.reserve_ordered_owned_string_action(ActionDescriptor { controller_id: "c".into(), action: "selection".into(), args: None }, "selectionJson".into(), "x".repeat(8192)).unwrap();
    input.reserve_action("c", "after", 16).unwrap().publish().unwrap();
    assert_eq!(transfer_frame_input_action(&mut input, &mut frame), Ok(FrameInputActionStep::Transferred));
    assert_eq!(transfer_frame_input_action(&mut input, &mut frame), Ok(FrameInputActionStep::Blocked));
    assert_eq!(frame.pop_front().unwrap().descriptor.action, "before");
    input.publish_ordered_owned_string_action(claim).unwrap();
    assert_eq!(transfer_frame_input_action(&mut input, &mut frame), Ok(FrameInputActionStep::Transferred));
    assert_eq!(transfer_frame_input_action(&mut input, &mut frame), Ok(FrameInputActionStep::Transferred));
    assert_eq!(frame.pop_front().unwrap().descriptor.action, "selection");
    assert_eq!(frame.pop_front().unwrap().descriptor.action, "after");
}

#[test]
fn retained_fifo_capacity_deferral_leaves_the_head_owned_and_runnable() {
    let mut input = InputState::<ActionDescriptor>::default();
    let claim = input.reserve_ordered_owned_string_action(ActionDescriptor { controller_id: "c".into(), action: "selection".into(), args: None }, "selectionJson".into(), "x".repeat(8192)).unwrap();
    assert!(!input.queued_action_runnable());
    input.publish_ordered_owned_string_action(claim).unwrap();
    assert!(input.queued_action_runnable());
    let mut frame = FrameActionOwners::default();
    for _ in 0..WORLD3D_DEADLINE_CAPACITY { frame.try_push(ActionDescriptor { controller_id: "c".into(), action: "earlier".into(), args: None }).unwrap(); }
    assert_eq!(transfer_frame_input_action(&mut input, &mut frame), Ok(FrameInputActionStep::DeferredOwned));
    assert!(input.queued_action_runnable());
    frame.pop_front().unwrap();
    assert_eq!(transfer_frame_input_action(&mut input, &mut frame), Ok(FrameInputActionStep::Transferred));
    assert!(!input.queued_action_runnable());
}

#[test]
fn board_authority_gate_preserves_the_original_dispatch_cursor_and_order() {
    let mut events = ui_host::DrainedEvents::default();
    for (index, key) in ["A", "B"].iter().enumerate() {
        events.discrete[index] = Some(ui_host::DiscreteEvent { event: ui_render::DispatchEvent::KeyDown { key: (*key).into(), modifiers: Default::default(), repeat: false, physical: None }, generation: ui_host::InputGeneration(index as u64 + 1) });
    }
    let mut caller=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(ui_contract::UI_WORKER_RETIREMENT_POLICY, 7);
    let mut source=None;
    for _ in 0..16 { if caller.turn_funded(64, |cx| super::RuntimeDispatchSource::admit(&mut source,cx)).unwrap() { break; } }
    let cursor = RuntimeDispatchCursor::new(events, source.unwrap());
    let mut apply = RuntimeApply::DispatchEvents(Some(cursor));
    assert!(apply.waits_for_board_authority(true, true, false));
    assert!(apply.waits_for_board_authority(true, true, false));
    assert!(!apply.waits_for_board_authority(false, false, false));
    let RuntimeApply::DispatchEvents(Some(cursor)) = &mut apply else { panic!("the original cursor remains owned") };
    assert!(matches!(cursor.take_next(), Some(ui_render::DispatchEvent::KeyDown { key, .. }) if key == "A"));
    assert!(matches!(cursor.take_next(), Some(ui_render::DispatchEvent::KeyDown { key, .. }) if key == "B"));
    while !caller.turn_funded(64, |cx| cursor.close_step(cx)).unwrap() {}
    caller.finish();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn board_gate_does_not_block_returning_the_checked_out_interaction() {
    let interaction = frame_maintenance_test_owner(151, 0).interaction.take().unwrap();
    let returning = RuntimeApply::ResumeDispatch { interaction: Some(interaction), cursor: None };
    assert!(!returning.waits_for_board_authority(true, true, false));
    assert!(!RuntimeApply::DispatchEvents(None).waits_for_board_authority(true, true, false));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn board_claim_parks_mailbox_cursor_until_claim_cancellation() {
    use semio_renderer_wgpu_engine_registry::engine_surface_registry::{empty_engine_surface, ENGINE_SURFACES};
    let runtime = native_reference_runtime();
    let mut interaction = frame_maintenance_test_owner(152, 0).interaction.take().unwrap();
    let claim = interaction.input.reserve_ordered_owned_string_action(ActionDescriptor { controller_id: "c".into(), action: "selection".into(), args: None }, "selectionJson".into(), "x".into()).unwrap();
    let token = ENGINE_SURFACES.with(|cell| {
        let mut registry = cell.borrow_mut();
        let token = registry.reserve("gate-board").unwrap();
        let mut surface = empty_engine_surface(20, 20);
        surface.board_pointer_owned_claim = Some(claim);
        assert!(registry.publish_reserved(token, surface).is_ok());
        token
    });
    runtime.try_lock().unwrap().interaction = Some(interaction);
    let mut caller=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(ui_contract::UI_WORKER_RETIREMENT_POLICY, 7);
    let mut source=None;
    for _ in 0..16 { if caller.turn_funded(64, |cx| super::RuntimeDispatchSource::admit(&mut source,cx)).unwrap() { break; } }
    let mut events=ui_host::DrainedEvents::default();
    events.discrete[0]=Some(ui_host::DiscreteEvent { event: ui_render::DispatchEvent::KeyDown { key: "A".into(), modifiers: Default::default(), repeat: false, physical: None }, generation: ui_host::InputGeneration(1) });
    let cursor=RuntimeDispatchCursor::new(events,source.unwrap());
    assert!(runtime.0.completions.lock().unwrap().enqueue(RuntimeCompletion { key: None, revision: 152, requires_interaction: true, restores_interaction: false, apply: RuntimeApply::DispatchEvents(Some(cursor)) }));
    assert!(!runtime.has_runnable_applies());
    assert!(!caller.turn_funded(64, |cx| runtime.apply_pending_step(cx)).unwrap());
    assert!(!caller.turn_funded(64, |cx| runtime.apply_pending_step(cx)).unwrap());
    assert_eq!(runtime.0.completions.lock().unwrap().ready.len(), 1);
    ENGINE_SURFACES.with(|cell| { cell.borrow_mut().get_mut("gate-board").unwrap().board_pointer_owned_claim = None; });
    runtime.try_lock().unwrap().interaction.as_mut().unwrap().input.cancel_ordered_owned_string_action(claim).unwrap();
    assert!(runtime.has_runnable_applies());
    let mut completion=runtime.0.completions.lock().unwrap().take_at(0).unwrap();
    let RuntimeApply::DispatchEvents(Some(cursor))=&mut completion.apply else { panic!("the parked cursor remains owned") };
    assert!(matches!(cursor.take_next(), Some(ui_render::DispatchEvent::KeyDown { key, .. }) if key == "A"));
    while !caller.turn_funded(64, |cx| cursor.close_step(cx)).unwrap() {}
    ENGINE_SURFACES.with(|cell| { assert!(cell.borrow_mut().begin_close(token)); });
    let mut closed=false;
    for _ in 0..8192 {
        let mut runtime_owner=runtime.try_lock().unwrap();
        let input=&mut runtime_owner.interaction.as_mut().unwrap().input;
        if caller.turn_funded(64, |cx| ENGINE_SURFACES.with(|cell| cell.borrow_mut().close_step(token,cx,input))) { closed=true; break; }
    }
    assert!(closed);
    caller.finish();
}

#[test]
fn board_gate_allows_only_the_next_ordered_pointer_cancel() {
    let pointer=ui_render::PointerInfo { id: ui_render::PointerId(1), kind: ui_render::PointerKind::Mouse, pressure: None, tilt: None };
    let mut events=ui_host::DrainedEvents::default();
    events.pointer_move=Some(ui_host::PointerMoveSample { pointer, x: 1.0, y: 2.0, modifiers: Default::default(), generation: ui_host::InputGeneration(1) });
    events.discrete[0]=Some(ui_host::DiscreteEvent { event: ui_render::DispatchEvent::PointerCancel { pointer }, generation: ui_host::InputGeneration(2) });
    let mut caller=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(ui_contract::UI_WORKER_RETIREMENT_POLICY, 7);
    let mut source=None;
    for _ in 0..16 { if caller.turn_funded(64, |cx| super::RuntimeDispatchSource::admit(&mut source,cx)).unwrap() { break; } }
    let mut apply=RuntimeApply::DispatchEvents(Some(RuntimeDispatchCursor::new(events,source.unwrap())));
    assert!(apply.waits_for_board_authority(true, true, false), "the earlier pointer move cannot be overtaken");
    let RuntimeApply::DispatchEvents(Some(cursor))=&mut apply else { unreachable!() };
    assert!(matches!(cursor.take_next(), Some(ui_render::DispatchEvent::PointerMove { .. })));
    assert!(!apply.waits_for_board_authority(true, true, false), "the next cancellation can release the authority");
    assert!(apply.waits_for_board_authority(true, false, false), "a published selection waits for its guest receipt");
    let RuntimeApply::DispatchEvents(Some(cursor))=&mut apply else { unreachable!() };
    assert!(matches!(cursor.take_next(), Some(ui_render::DispatchEvent::PointerCancel { .. })));
    while !caller.turn_funded(64, |cx| cursor.close_step(cx)).unwrap() {}
    caller.finish();
}

#[test]
fn board_gate_allows_unmodified_escape_in_order() {
    let mut events=ui_host::DrainedEvents::default();
    events.discrete[0]=Some(ui_host::DiscreteEvent { event: ui_render::DispatchEvent::KeyDown { key: "Escape".into(), modifiers: Default::default(), repeat: false, physical: None }, generation: ui_host::InputGeneration(1) });
    let mut caller=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(ui_contract::UI_WORKER_RETIREMENT_POLICY, 7);
    let mut source=None;
    for _ in 0..16 { if caller.turn_funded(64, |cx| super::RuntimeDispatchSource::admit(&mut source,cx)).unwrap() { break; } }
    let mut apply=RuntimeApply::DispatchEvents(Some(RuntimeDispatchCursor::new(events,source.unwrap())));
    assert!(!apply.waits_for_board_authority(true, true, false));
    assert!(apply.waits_for_board_authority(true, false, false), "Escape waits for a published receipt");
    let RuntimeApply::DispatchEvents(Some(cursor))=&mut apply else { unreachable!() };
    assert!(matches!(cursor.take_next(), Some(ui_render::DispatchEvent::KeyDown { key, .. }) if key == "Escape"));
    while !caller.turn_funded(64, |cx| cursor.close_step(cx)).unwrap() {}
    caller.finish();
}

#[test]
fn board_receipt_stays_attached_through_owned_frame_transfer() {
    let mut input=InputState::<ActionDescriptor>::default();
    let receipt=semio_ui_action::ActionQueueReceipt { source: semio_ui_action::ActionQueueReceiptSource::BoardSelection, token: std::num::NonZeroU64::new(73).unwrap(), member: 0, abort_correlation_on_error: false };
    let claim=input.reserve_ordered_owned_string_action_with_receipt(ActionDescriptor { controller_id: "c".into(), action: "selection".into(), args: None }, "selectionJson".into(), "x".repeat(8192), Some(receipt)).unwrap();
    input.publish_ordered_owned_string_action(claim).unwrap();
    let mut frame=FrameActionOwners::default();
    assert_eq!(transfer_frame_input_action(&mut input, &mut frame), Ok(FrameInputActionStep::Transferred));
    let action=frame.pop_front().unwrap();
    assert_eq!(action.receipt,Some(receipt));
    assert!(serde_json::to_value(action.descriptor).unwrap().get("receipt").is_none());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn board_receipt_gate_releases_on_guest_success_refusal_and_retirement() {
    use semio_renderer_wgpu_engine_registry::engine_surface_registry::{empty_engine_surface, ENGINE_SURFACES};
    use semio_renderer_wgpu_engine_text::text_editor::TextEditorActionOutcome;
    let token=ENGINE_SURFACES.with(|cell| {
        let mut registry=cell.borrow_mut();
        let token=registry.reserve("receipt-board").unwrap();
        assert!(registry.publish_reserved(token,empty_engine_surface(20,20)).is_ok());
        token
    });
    let receipt=|| ENGINE_SURFACES.with(|cell| {
        let mut registry=cell.borrow_mut();
        let token=registry.reserve_board_selection_receipt("receipt-board").unwrap();
        assert!(registry.publish_board_selection_receipt(token));
        semio_ui_action::ActionQueueReceipt { source: semio_ui_action::ActionQueueReceiptSource::BoardSelection, token, member: 0, abort_correlation_on_error: false }
    });
    let pending=|| semio_renderer_wgpu_engine_board::board2d::board_selection_gate_pending();
    let mut accepted=semio_renderer_wgpu_frame_actions::FrameActionReceiptOwner { receipt: Some(receipt()) };
    assert!(pending()); accepted.settle(TextEditorActionOutcome::Accepted); assert!(!pending());
    let refused_receipt=receipt();
    let mut refused=semio_renderer_wgpu_frame_actions::FrameActionReceiptOwner { receipt: Some(refused_receipt) };
    assert!(pending()); refused.settle(TextEditorActionOutcome::Refused("fixture")); assert!(pending());
    semio_renderer_wgpu_engine_board::board2d::finish_board_selection_reconciliation(refused_receipt.token);
    assert!(!pending());
    let mut actions=FrameActionOwners::default();
    let retirement_receipt=receipt();
    actions.try_push_queued(semio_ui_action::QueuedActionDescriptor { descriptor: ActionDescriptor { controller_id: "c".into(), action: "selection".into(), args: None }, receipt: Some(retirement_receipt) }).unwrap();
    let mut caller=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(ui_contract::UI_WORKER_RETIREMENT_POLICY,7);
    for _ in 0..1024 { if caller.turn_funded(64, |cx| actions.close_step(cx)).unwrap() { break; } }
    assert!(actions.is_empty()); assert!(pending());
    semio_renderer_wgpu_engine_board::board2d::finish_board_selection_reconciliation(retirement_receipt.token);
    assert!(!pending());
    ENGINE_SURFACES.with(|cell| { assert!(cell.borrow_mut().begin_close(token)); });
    let mut input=InputState::<ActionDescriptor>::default();
    let mut closed=false;
    for _ in 0..8192 { if caller.turn_funded(64, |cx| ENGINE_SURFACES.with(|cell| cell.borrow_mut().close_step(token,cx,&mut input))) { closed=true; break; } }
    assert!(closed); caller.finish();
}

#[test]
fn failed_board_receipt_parks_later_deferred_actions_until_reconciliation() {
    let mut caller=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(ui_contract::UI_WORKER_RETIREMENT_POLICY,7);
    let mut actions=FrameActionOwners::default();
    actions.try_push(ActionDescriptor { controller_id: "c".into(), action: "later".into(), args: None }).unwrap();
    let cursor=FrameDeferredCursor::new(actions,false,false,false,false,7,caller.alias());
    let mut apply=RuntimeApply::ResumeFrameDeferred { interaction: None, cursor: Some(cursor) };
    assert!(apply.waits_for_board_authority(true,false,true));
    assert!(!apply.waits_for_board_authority(false,false,false));
    let RuntimeApply::ResumeFrameDeferred { cursor: Some(cursor), .. }=&mut apply else { unreachable!() };
    assert!(matches!(cursor.take_next(), Some(FrameDeferredWork::Action(action)) if action.descriptor.action == "later"));
    cursor.begin_close();
    while !caller.turn_funded(64, |cx| cursor.close_step(cx)).unwrap() {}
    caller.finish();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn board_receipt_gate_parks_direct_media_actions() {
    let action=RuntimeApply::MediaAction(Some("{}".into()));
    assert!(action.waits_for_board_authority(true,false,false));
    assert!(!action.waits_for_board_authority(false,false,false));
}

#[test]
fn board_receipt_keeps_prior_actions_ahead_of_deferred_maintenance() {
    let mut caller=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(ui_contract::UI_WORKER_RETIREMENT_POLICY,7);
    let mut actions=FrameActionOwners::default();
    actions.try_push(ActionDescriptor { controller_id: "c".into(), action: "before".into(), args: None }).unwrap();
    let receipt=semio_ui_action::ActionQueueReceipt { source: semio_ui_action::ActionQueueReceiptSource::BoardSelection, token: std::num::NonZeroU64::new(73).unwrap(), member: 0, abort_correlation_on_error: false };
    actions.try_push_queued(semio_ui_action::QueuedActionDescriptor { descriptor: ActionDescriptor { controller_id: "c".into(), action: "selection".into(), args: None }, receipt: Some(receipt) }).unwrap();
    let mut cursor=FrameDeferredCursor::new(actions,true,true,true,true,7,caller.alias());
    assert!(matches!(cursor.take_next(), Some(FrameDeferredWork::Action(action)) if action.descriptor.action == "before"));
    assert!(matches!(cursor.take_next(), Some(FrameDeferredWork::Action(action)) if action.descriptor.action == "selection" && action.receipt == Some(receipt)));
    assert!(matches!(cursor.take_next(), Some(FrameDeferredWork::ShellMaintenance)));
    assert!(matches!(cursor.take_next(), Some(FrameDeferredWork::PumpSync)));
    cursor.begin_close();
    while !caller.turn_funded(64, |cx| cursor.close_step(cx)).unwrap() {}
    caller.finish();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn faulted_board_recovery_does_not_request_frames_for_parked_input() {
    use semio_renderer_wgpu_engine_registry::engine_surface_registry::{empty_engine_surface, ENGINE_SURFACES};
    let runtime=native_reference_runtime();
    runtime.try_lock().unwrap().interaction=Some(frame_maintenance_test_owner(153,0).interaction.take().unwrap());
    let (surface, receipt)=ENGINE_SURFACES.with(|cell| {
        let mut registry=cell.borrow_mut();
        let surface=registry.reserve("fault-board").unwrap();
        assert!(registry.publish_reserved(surface,empty_engine_surface(20,20)).is_ok());
        let receipt=registry.reserve_board_selection_receipt("fault-board").unwrap();
        assert!(registry.publish_board_selection_receipt(receipt));
        assert!(registry.refuse_board_selection_receipt(receipt));
        registry.fault_board_selection_recovery("fault-board");
        (surface, receipt)
    });
    let mut caller=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::wide(ui_contract::UI_WORKER_RETIREMENT_POLICY,7);
    let mut source=None;
    for _ in 0..16 { if caller.turn_funded(64, |cx| super::RuntimeDispatchSource::admit(&mut source,cx)).unwrap() { break; } }
    let mut events=ui_host::DrainedEvents::default();
    events.discrete[0]=Some(ui_host::DiscreteEvent { event: ui_render::DispatchEvent::KeyDown { key: "A".into(), modifiers: Default::default(), repeat: false, physical: None }, generation: ui_host::InputGeneration(1) });
    let cursor=RuntimeDispatchCursor::new(events,source.unwrap());
    assert!(runtime.0.completions.lock().unwrap().enqueue(RuntimeCompletion { key: None, revision: 153, requires_interaction: true, restores_interaction: false, apply: RuntimeApply::DispatchEvents(Some(cursor)) }));
    assert!(runtime.has_pending_applies());
    assert!(runtime.board_recovery_faulted());
    assert!(!runtime.has_progressable_applies());
    assert!(!runtime.has_pending_board_receipt_work());
    semio_renderer_wgpu_engine_board::board2d::finish_board_selection_reconciliation(receipt);
    let mut completion=runtime.0.completions.lock().unwrap().take_at(0).unwrap();
    let RuntimeApply::DispatchEvents(Some(cursor))=&mut completion.apply else { unreachable!() };
    while !caller.turn_funded(64, |cx| cursor.close_step(cx)).unwrap() {}
    ENGINE_SURFACES.with(|cell| { assert!(cell.borrow_mut().begin_close(surface)); });
    let mut input=InputState::<ActionDescriptor>::default(); let mut closed=false;
    for _ in 0..8192 { if caller.turn_funded(64, |cx| ENGINE_SURFACES.with(|cell| cell.borrow_mut().close_step(surface,cx,&mut input))) { closed=true; break; } }
    assert!(closed); caller.finish();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn dropped_staged_future_returns_original_seed_and_receipt_through_frame_guard() {
    use std::{future::Future, sync::Arc, task::{Context, Poll, Waker}};
    use semio_framework_value::DslValue;
    use semio_renderer_wgpu_frame_actions::{FrameActionEnvelope, FrameActionReceiptOwner, FrameExecutionOwnerCell};
    use semio_renderer_wgpu_runtime_mailbox::{FrameDeferredExecutionEnvelope, FrameDeferredExecutionOwner};
    use semio_renderer_wgpu_shell_pointer::BorrowedFrameStagedInput;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("staged-seed.json")).unwrap();
    let runtime = native_reference_runtime();
    assert!(runtime.reserve_interaction_future());
    let interaction = frame_maintenance_test_owner(171, 0).interaction.take().expect("interaction fixture");
    let mut caller = crate::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let mut cursor = FrameDeferredCursor::new(FrameActionOwners::default(), false, false, false, false, 171, caller.alias());
    for _ in 0..16 { if caller.turn_funded(64, |cx| cursor.admit_original(cx)).unwrap() { break; } }
    let receipt = semio_ui_action::ActionQueueReceipt {
        source: semio_ui_action::ActionQueueReceiptSource::RetainedInput,
        token: std::num::NonZeroU64::new(fixture["receipt"].as_u64().unwrap()).unwrap(),
        member: 0, abort_correlation_on_error: false,
    };
    assert!(caller.turn_funded(64, |cx| {
        if !semio_renderer_wgpu_frame_actions::frame_action_metadata(cx)? { return Ok(false); }
        Ok(cursor.park_deferred_action_receipt(FrameActionReceiptOwner { receipt: Some(receipt) }).is_ok())
    }).unwrap());
    let entity = fixture["entityId"].as_str().unwrap().to_owned();
    let original = entity.as_ptr();
    let descriptor = ActionDescriptor {
        controller_id: fixture["controller"].as_str().unwrap().into(),
        action: fixture["action"].as_str().unwrap().into(),
        args: Some(DslValue::Object(vec![
            ("windowId".into(), DslValue::String(fixture["window"].as_str().unwrap().into())),
            ("entityId".into(), DslValue::String(entity)),
        ])),
    };
    let action = FrameActionEnvelope::from(semio_ui_action::QueuedActionDescriptor { descriptor, receipt: None });
    let owner = FrameDeferredExecutionOwner::new(interaction, cursor, FrameDeferredWork::Action(action));
    let registry = runtime.0.frame_deferred_executions.clone();
    let cell = Arc::new(FrameExecutionOwnerCell::new(owner));
    assert!(registry.try_publish(171, cell).is_ok());
    let envelope = FrameDeferredExecutionEnvelope::new(runtime.clone(), registry.clone(), 171, 171);
    let mut future = Box::pin(async move {
        let mut guard = envelope.begin().expect("original frame guard");
        let owner = guard.owner_mut().expect("guarded owner");
        let Some(FrameDeferredWork::Action(action)) = owner.work.as_ref() else { panic!("original action missing") };
        let input = BorrowedFrameStagedInput::from_action(&action.descriptor).expect("borrowed seed");
        let (_, DslValue::String(entity)) = input.seed().next().unwrap() else { panic!("entity seed") };
        assert_eq!(entity.as_ptr(), original);
        std::future::pending::<()>().await;
        assert_eq!(entity.as_ptr(), original);
    });
    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);
    assert!(matches!(future.as_mut().poll(&mut context), Poll::Pending));
    drop(future);
    let (_, returned) = registry.try_take_returned().expect("dropped guard returns its original owner");
    let mut owner = returned.try_take().expect("returned owner");
    let Some(FrameDeferredWork::Action(action)) = owner.work.as_ref() else { panic!("action was lost") };
    let input = BorrowedFrameStagedInput::from_action(&action.descriptor).unwrap();
    let (_, DslValue::String(entity)) = input.seed().next().unwrap() else { panic!("entity seed") };
    assert_eq!(entity.as_ptr(), original);
    let held = owner.cursor.as_mut().unwrap().deferred_action_receipt.as_mut().unwrap().receipt.take();
    assert_eq!(held, Some(receipt));
    owner.cancel_current();
    let (_interaction, mut cursor) = owner.take_pair().expect("original owners returned");
    returned.restore_taken(owner);
    cursor.begin_close();
    for _ in 0..32768 { if cursor.terminal_is_empty() { break; } caller.turn_funded(64, |cx| cursor.close_step(cx)).unwrap(); }
    assert!(cursor.terminal_is_empty());
    caller.finish();
}
