//! 🌀️ Poll kernel turn of the reactor turn: the one reactor turn that polls the kernel, routes events, drives retirement, reconciliation and publication and fills the turn patch. See [`super`].

use super::*;

/// 🤲️ Lends a turn's Work to the forwarded identity the guest was handed, which holds no Work loan of its own. Whatever
/// the turn authors through it (command exchanges, intents, responses, task resumes, restored loads, cold pairs) would
/// otherwise be refused, in the browser only. A local identity passes through unchanged.
struct TurnIdentityWork<'w>(&'w mut semio_framework_job::NativeEncoderWork);

impl semio_os_kernel::os_vcs::io::binary::entity_identity::control::IdentityWorkLender for TurnIdentityWork<'_> {
    fn lend(&mut self, control: &mut semio_framework_value::NativeEncodeControl<'_>, operation: &mut dyn FnMut(&mut semio_framework_value::NativeEncodeControl<'_>) -> Result<(), semio_framework_value::ValueError>) -> Result<(), semio_framework_value::ValueError> {
        self.0.lend(control, |control| operation(control))
    }
}

/// 🌀️ Runs one reactor turn that polls the kernel: admits the retained input, drives the retirement ladders, serves the one selected event, ingresses commands and cold pairs, renders dirty surfaces, reconciles, runs the executors, settles the more-work verdict and publishes the turn result. Each phase is a function of its own child module.
///
/// 👥️ M2: once per poll — expire ages-out peer marks, then flush drains every key touched since
/// the last flush into one coalesced `PresenceUpdate` each (free burst coalescing: a hover storm
/// between polls still costs exactly one update per `(surface, node_key)`).
#[expect(clippy::result_large_err, reason = "Patch reservation and publication callbacks return the original fixed surface or patch owner on refusal; these transfers must not allocate an error wrapper.")]
pub(super) async fn poll_kernel_turn<PA: semio_plugin_reactor_app::PluginApp, T, Prepared>(
    runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,
    state: std::pin::Pin<&ReactorTurnState>,
    events: &mut Option<Event>,
    command_page: &mut Option<(semio_framework::kernel::CommandPageCursor, semio_framework::kernel::FixedCommandPage)>,
    cold_pair_page: Option<&semio_framework::kernel::ColdDocumentPairPage>,
    budget: semio_framework::kernel::Budget,
    opening_pacing: OpeningPacing,
    prepare: impl FnOnce(&semio_framework::kernel::TurnResult) -> Result<Prepared, semio_framework::Fault>,
    publish: impl FnOnce(semio_framework::kernel::TurnResult, Prepared) -> T,
    identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,
    cx:&mut semio_framework_job::StepContext<'_>,
) -> Result<T, semio_framework_job::OriginalTurnFailure> {
    if !identity.needs_forwarded_work_lender() {
        return poll_kernel_turn_under_identity(runtime, state, events, command_page, cold_pair_page, budget, opening_pacing, prepare, publish, identity, cx).await;
    }
    let mut work = cx.native_encoder_work();
    let turn = identity
        .with_forwarded_work_lender(Box::new(TurnIdentityWork(&mut work)), async |identity| poll_kernel_turn_under_identity(runtime, state, events, command_page, cold_pair_page, budget, opening_pacing, prepare, publish, identity, cx).await)
        .await;
    cx.consume_fuel(work.performed());
    turn?
}

/// 🌀️ The turn itself, under an identity that can author.
#[expect(clippy::result_large_err, reason = "Patch reservation and publication callbacks return the original fixed surface or patch owner on refusal; these transfers must not allocate an error wrapper.")]
async fn poll_kernel_turn_under_identity<PA: semio_plugin_reactor_app::PluginApp, T, Prepared>(
    runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,
    state: std::pin::Pin<&ReactorTurnState>,
    events: &mut Option<Event>,
    command_page: &mut Option<(semio_framework::kernel::CommandPageCursor, semio_framework::kernel::FixedCommandPage)>,
    cold_pair_page: Option<&semio_framework::kernel::ColdDocumentPairPage>,
    budget: semio_framework::kernel::Budget,
    opening_pacing: OpeningPacing,
    prepare: impl FnOnce(&semio_framework::kernel::TurnResult) -> Result<Prepared, semio_framework::Fault>,
    publish: impl FnOnce(semio_framework::kernel::TurnResult, Prepared) -> T,
    identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,
    cx:&mut semio_framework_job::StepContext<'_>,
) -> Result<T, semio_framework_job::OriginalTurnFailure> {
    admit_turn_entry(budget, cx)?;
    let original_progress=cx.original_call_start_progress().unwrap_or_else(||cx.retained_progress());let original_work=if cx.original_call_start_progress().is_some(){0}else{cx.original_work_units_spent()};
    let reserved_progress=cx.reserved_return_progress();let reserved_work=cx.reserved_return_work();
    let retryable_lifecycle = command_page.is_none() && cold_pair_page.is_none() && events.iter().all(|event| matches!(event, Event::InstanceOpen { .. } | Event::InstanceClose(_) | Event::InstanceLifecycleAck(_)));
    if command_page.is_none() && cold_pair_page.is_none() {
        if let Some(command_ingress) = semio_plugin_runtime_ops::ops_raw_media::drive_raw_media_preview_request(runtime, events, cx)? {
            let fuel_used = u64::try_from(cx.original_work_units_spent().checked_sub(original_work).ok_or_else(|| reactor_close_fault("original kernel work observer moved backward"))?).map_err(|_| reactor_close_fault("original turn work exceeds fixed receipt extent"))?;
            let reserved_work = cx.reserved_return_work().checked_sub(reserved_work).ok_or_else(|| reactor_close_fault("reserved kernel work observer moved backward"))?;
            let retained_receipt = kernel_work_receipt(budget.retained, original_turn_progress(original_progress, cx.retained_progress())?, fuel_used, original_turn_progress(reserved_progress, cx.reserved_return_progress())?, reserved_work)?;
            let result = semio_framework::kernel::TurnResult { retained_receipt, ui_patches: semio_framework::kernel::UiTurnPatches::default(), effects: Vec::new(), presence: Vec::new(), next_wake: ARMED_TIMERS.with(|timers| timers.borrow().first()), status: TurnStatus::MoreWork, fuel_used, command_ingress, cold_pair_ingress: semio_framework::kernel::ColdPairIngressStatus::Idle, lifecycle_receipt: None, ui_patch_receipt: None };
            return publish_turn_result(runtime, result, None, false, prepare, publish);
        }
    }
    let continuation_reserve = cx.reserve_turn_floor(semio_plugin_runtime_ops::ops_typed_operations::plugin_typed_operation_turn_reserve(runtime)?);
    let mut dirty = DirtyPollOwners::new();
    let (prior_port_retired, offer_atomic_outbound) =
        semio_plugin_runtime_ops::ops_document::prepare_atomic_document_turn(runtime, events.as_ref(), cx)?;
    let focus = if prior_port_retired { admit_lifecycle_focus(runtime, events)? } else { None };
    let close_instances: Vec<u32> = events.iter().filter_map(|event| if let Event::InstanceClose(request) = event { Some(request.lifetime.instance_id) } else { None }).collect();
    let mut effects: Vec<Effect> = Vec::new();
    let refusal_instance = focus.or_else(|| command_page.as_ref().map(|(cursor, _)| cursor.instance)).unwrap_or_else(|| first_live_instance(runtime));
    admit_turn_refusals(events.is_some() || command_page.is_some());
    trace_turn_phase_retention("lifecycle");
    let idle_ingress = events.is_none() && command_page.is_none() && cold_pair_page.is_none();
    let close_cleanup_work = drive_turn_retirement(runtime, state, cx)?;
    semio_plugin_runtime_instances::inst_opening::plugin_resume_actor_openings(runtime, identity, cx, |ready, progressed, cx| {
        opening_slice_open(opening_pacing, ready, progressed, cx.is_cancelled(), cx.should_yield(), guest_turn_executing_us())
    }).await?;
    PATCHES.with(|patches| redirty_acknowledged_deferred_surfaces(patches, &mut dirty,cx))?;
    redirty_arena_starved_surfaces(&mut dirty)?;
    let folder_archive = events.as_ref().is_some_and(semio_plugin_runtime_ops::ops_raw_media::is_folder_archive_event);
    if folder_archive && prior_port_retired {
        semio_plugin_runtime_ops::ops_raw_media::drive_folder_archive(runtime, events, &mut effects, budget.max_effects as usize, cx)?;
    }
    open_spawned_job_turn();
    let handed_back = drive_spawned_jobs(runtime, SpawnedJobShare::Step, &mut dirty, &mut effects, identity, cx).await;
    contain_turn_phase(handed_back, refusal_instance, &mut effects)?;
    let carries_command = command_page.is_some();
    let selected_event = if prior_port_retired && !folder_archive { select_turn_event(runtime, events, cx)? } else { None };
    let dispatched = dispatch_turn_event(runtime, selected_event, &mut dirty, &mut effects, identity, cx).await;
    contain_turn_phase(dispatched, refusal_instance, &mut effects)?;
    if control_response::ENABLED {
        control_response::dispatch_pending(runtime, state, cx).await?;
        state.advance_control_event(cx)?;
        if events.is_none() && state.control_event_empty() {
            let releasing = state.control_response()?.release_requested();
            if releasing { state.close_control_response(cx)?; }
            else { state.prepare_control_frame(cx)?; state.advance_control_frame(cx)?; state.publish_control_frame(&mut effects, budget.max_effects as usize, cx)?; }
        }
    }
    let extension = drive_extension_turn(runtime, &mut effects, cx).await;
    let extension_retirement_work = contain_turn_phase(extension, refusal_instance, &mut effects)?.unwrap_or(false);
    let close_cleanup_work = close_cleanup_work || extension_retirement_work;
    let cold_pair_ingress = drive_cold_pair_ingress(runtime, cold_pair_page, identity, cx).await;
    let cold_pair_loading = matches!(cold_pair_ingress, semio_framework::kernel::ColdPairIngressStatus::Loading(_));
    let document_host_bound = effects.len();
    let restored_load_work = loop {
        let before = (cx.fuel_remaining(), cx.retained_progress());
        let pending = step_restored_document_loads(runtime, &mut effects, identity, cx).await;
        if !pending || (cx.fuel_remaining(), cx.retained_progress()) == before || !quiet_slice_open(effects.len() != document_host_bound, cx.should_yield(), guest_turn_executing_us()) { break pending }
    };
    let document_load_work = restored_load_work || COLD_PAIR_DOCUMENT_LOAD.with(|slot| slot.borrow().is_some());
    let media_ingress = semio_plugin_runtime_ops::ops_raw_media::drive_raw_media(runtime, events, command_page, &close_instances, identity, cx)?;
    let media_priority = match media_ingress.as_ref() {
        Some(semio_framework::kernel::CommandIngressStatus::OriginalMediaAck(ack))
            if ack.phase == semio_framework::kernel::OriginalMediaWirePhase::Cancel => Some(ack.loan.instance_id),
        _ => close_instances.first().copied(),
    };
    let pending_media_control = matches!(events.as_ref(), Some(Event::OriginalMediaControl(_)))
        || matches!(events.as_ref(), Some(Event::MountedDownloadControl(_) | Event::WindowSelectionControl(_) | Event::NaturalSourcePrepare(_) | Event::NaturalSourceControl(_) | Event::FolderArchiveLoad(_)));
    let natural_format_runnable = command_page.is_none() && !pending_media_control
        && contain_turn_phase(semio_plugin_runtime_ops::ops_raw_media::drive_natural_source_format(runtime, &close_instances, cx).await, refusal_instance, &mut effects)?.unwrap_or(false);
    let media_format_runnable = command_page.is_none() && !pending_media_control
        && contain_turn_phase(semio_plugin_runtime_ops::ops_raw_media::drive_raw_media_format(runtime, &close_instances, media_priority, identity, cx).await, refusal_instance, &mut effects)?.unwrap_or(false);
    let media_format_runnable = media_format_runnable || natural_format_runnable;
    let command_ingress = match media_ingress {
        Some(status) => {
            drive_command_ingress(runtime, state, &mut None, close_instances, &mut effects, identity, cx).await?;
            status
        }
        None => drive_command_ingress(runtime, state, command_page, close_instances, &mut effects, identity, cx).await?,
    };
    advance_original_receiving(runtime, &mut dirty, &mut effects, identity, cx).await?;
    let job_share = if carries_command || state.has_runnable_work() { SpawnedJobShare::Step } else { SpawnedJobShare::Slice };
    let handed_back = drive_spawned_jobs(runtime, job_share, &mut dirty, &mut effects, identity, cx).await;
    contain_turn_phase(handed_back, refusal_instance, &mut effects)?;
    step_pending_patch_close(cx)?;

    let atomic_document_work = if prior_port_retired {
        let (pending, output) = semio_plugin_runtime_ops::ops_document::advance_atomic_document_backbone(runtime, offer_atomic_outbound, cx).await?;
        if let Some(output) = output {
            dirty_document_surfaces(runtime, output.instance_id, &mut dirty).await?;
            for frame in output.frames { route_app_frame(output.instance_id, &frame, &mut effects); }
            effects.extend(output.effects);
        }
        pending
    } else { true };

    trace_turn_phase_retention("ingress");
    let picker_runnable = semio_plugin_runtime_ops::ops_raw_media::continue_original_picker_effects(runtime, cx)?;
    cx.release_turn_reserve(continuation_reserve);
    let mut typed_units=0u32;let items_at_entry=cx.retained_grant().maximum_items;
    let continued = semio_plugin_runtime_ops::ops_typed_operations::plugin_continue_typed_operations(runtime, semio_plugin_runtime_ops::ops_typed_operations::TypedOperationGrant::turn(budget,cx), identity,cx).await;
    let (mut continuation, mut typed_operation_scan) = contain_turn_phase(continued, refusal_instance, &mut effects)?.unwrap_or_else(|| (None, semio_plugin_runtime_ops::ops_typed_operations::TypedOperationScan { runnable: false, contended: false }));
    while let Some((instance, output)) = continuation.take() {
        let host_bound = effects.len();
        route_exchange_output(instance, output, &mut effects,cx)?;typed_units+=1;
        if !typed_operation_scan.runnable || !quiet_slice_open(effects.len() != host_bound, cx.should_yield(), guest_turn_executing_us()) { break }
        let continued = semio_plugin_runtime_ops::ops_typed_operations::plugin_continue_typed_operations(runtime, semio_plugin_runtime_ops::ops_typed_operations::TypedOperationGrant::turn(budget,cx), identity,cx).await;
        (continuation, typed_operation_scan) = contain_turn_phase(continued, refusal_instance, &mut effects)?.unwrap_or_else(|| (None, semio_plugin_runtime_ops::ops_typed_operations::TypedOperationScan { runnable: false, contended: false }));
    }
    let typed_operation_contended = typed_operation_scan.contended;
    if typed_units!=0{semio_plugin_reactor_app::debug_runtime_line(format_args!("[TRACE] typed-operation continuation units={typed_units} items_at_entry={items_at_entry} items_left={} grant={:?} {} {}",cx.retained_grant().maximum_items,cx.retained_grant(),semio_framework_job::StepLedger::silent_gate_text(),semio_framework_job::StepLedger::silent_gate_detail_text()))}

    trace_turn_phase_retention("continuation");
    let result_pages = semio_plugin_reactor_lifecycle::result_publication::plugin_drive_result_pages(runtime,&mut effects,budget.max_effects as usize,cx);
    let result_page_work = contain_turn_phase(result_pages, refusal_instance, &mut effects)?.unwrap_or(false);
    let displaced = semio_plugin_runtime_ops::ops_surface_render::plugin_drive_displaced_surfaces(runtime,cx);
    let displaced_surface_work = contain_turn_phase(displaced, refusal_instance, &mut effects)?.unwrap_or(false);
    let now_ms = u64::try_from(semio_plugin_actor_host::now_ms().await).unwrap_or(0);

    trace_turn_phase_retention("presence-clock");
    let rendered = render_dirty_surfaces(runtime, dirty, now_ms, &mut effects, cx).await;
    contain_turn_phase(rendered, refusal_instance, &mut effects)?;
    let document_ingress_pending = |instance| {
        COLD_PAIR_DOCUMENT_LOAD.with(|slot| slot.borrow().as_ref().is_some_and(|pending| pending.cursor.lifetime.instance_id == instance))
            || RESTORED_DOCUMENT_LOADS.with(|loads| loads.borrow().iter().any(|load| load.instance == instance))
    };
    let pending = semio_plugin_runtime_ops::ops_typed_operations::plugin_drive_pending_effects(runtime, &mut |instance, effect| push_admitted_effect(&mut effects, instance, effect), document_ingress_pending, cx);
    let pending_effects_runnable = contain_turn_phase(pending, refusal_instance, &mut effects)?.unwrap_or(false);
    let deferred_retirement_runnable = semio_plugin_runtime_instances::inst_cleanup_turns::plugin_deferred_live_cleanup_runnable(runtime, !idle_ingress)?;
    let reconciled = drive_turn_reconcile(&mut effects, cx);
    let reconcile_work = contain_turn_phase(reconciled, refusal_instance, &mut effects)?.unwrap_or(false);
    let executors = drive_turn_executors(&mut effects);
    let resumes_remain = drain_task_resumes(runtime, &mut effects, 64, identity, cx);
    let drained = semio_plugin_runtime_ops::ops_document::plugin_drain_document_backbones(runtime);
    if let Some(backbones) = contain_turn_phase(drained, refusal_instance, &mut effects)? { effects.extend(backbones) }
    let document_load_work = document_load_work || semio_plugin_runtime_ops::ops_document::plugin_document_archive_maintenance_is_runnable(runtime, cx.original_source_total_grant())?;
    let more_work = settle_turn_work(runtime, state, TurnWorkInputs { events_pending: events.is_some(), executors, close_cleanup_work: close_cleanup_work || deferred_retirement_runnable, typed_operation_runnable: typed_operation_scan.runnable || result_page_work || displaced_surface_work || media_format_runnable || picker_runnable, typed_operation_contended, pending_effects_runnable, reconcile_work, resumes_remain, document_load_work, spawned_jobs_runnable: spawned_jobs_pending() }, &effects)?;

    let lifecycle_receipt = focus.map(|instance| runtime.guest_lifetimes.borrow_mut().prepare_turn(instance, &ReactorClosePeers)).transpose()?.flatten();
    let (ui_patches, ui_patch_receipt) = if cold_pair_loading { (semio_framework::kernel::UiTurnPatches::default(), None) } else {
        let page = fill_turn_patch_page(runtime, turn_patch_budget_bytes(budget));
        contain_turn_phase(page, refusal_instance, &mut effects)?.unwrap_or_default()
    };
    let presence = PRESENCE.with(|hub| {
        let mut hub = hub.borrow_mut();
        hub.expire(now_ms);
        hub.flush()
    });
    let status = if more_work || atomic_document_work { TurnStatus::MoreWork } else { TurnStatus::Idle };

    let fuel_used=u64::try_from(cx.original_work_units_spent().checked_sub(original_work).ok_or_else(||reactor_close_fault("original kernel work observer moved backward"))?).map_err(|_|reactor_close_fault("original turn work exceeds fixed receipt extent"))?;
    let reserved_work=cx.reserved_return_work().checked_sub(reserved_work).ok_or_else(||reactor_close_fault("reserved kernel work observer moved backward"))?;
    let retained_receipt=kernel_work_receipt(budget.retained,original_turn_progress(original_progress,cx.retained_progress())?,fuel_used,original_turn_progress(reserved_progress,cx.reserved_return_progress())?,reserved_work)?;
    let result = semio_framework::kernel::TurnResult { retained_receipt, ui_patches, effects, presence, next_wake: ARMED_TIMERS.with(|timers| timers.borrow().first()), status, fuel_used, command_ingress, cold_pair_ingress, lifecycle_receipt, ui_patch_receipt };
    publish_turn_result(runtime, result, focus, retryable_lifecycle, prepare, publish)
}

/// 🧮️ Keeps the nested input receipt fresh-conserved; fixed Core receipts carry the authenticated aggregate.
fn kernel_work_receipt(input:semio_framework::kernel::RetainedTurnInput,aggregate:semio_framework_value::RetainedCloneProgress,work:u64,reserved:semio_framework_value::RetainedCloneProgress,reserved_work:u64)->Result<semio_framework::kernel::RetainedTurnReceipt,semio_framework_job::OriginalTurnFailure>{
    let fresh=original_turn_progress(reserved,aggregate)?;
    let work=work.checked_sub(reserved_work).ok_or_else(||reactor_close_fault("reserved kernel work exceeds its observed aggregate"))?;
    Ok(input.return_original(fresh,work)?)
}

#[cfg(test)]
#[path = "🧪️tests/🧾️receipt/🦀️.rs"]
mod receipt_tests;
