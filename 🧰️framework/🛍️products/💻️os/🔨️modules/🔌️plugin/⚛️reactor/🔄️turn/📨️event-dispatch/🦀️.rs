//! 📨️ Event dispatch phases of the reactor turn: the selection of the one event a turn serves, its routing, and the original receiving advance that follows it. See [`super`].

use super::*;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime;
use semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority;

/// 🎟️ Retains a completed donation and selects the one event this turn may serve under its retained grant, if any.
pub(super) fn select_turn_event<PA: PluginApp>(runtime: &PluginRuntime<PA>, events: &mut Option<Event>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Event>, semio_framework_job::OriginalTurnFailure> {
    if matches!(events.as_ref(),Some(Event::Completed { .. }|Event::DocumentOriginalCompleted { .. })) {
        original_receiving::retain_completed(runtime,events,cx)?;
    }
    if matches!(events.as_ref(),Some(Event::StagedFormRequested { .. })) {original_receiving::forms::retain(runtime,events,cx)?;}
    let selected_event = if matches!(events.as_ref(),Some(Event::Completed { .. }|Event::DocumentOriginalCompleted { .. }|Event::StagedFormRequested { .. }|Event::OriginalMediaControl(_)|Event::NaturalSourcePrepare(_)|Event::NaturalSourceControl(_)|Event::MountedDownloadControl(_)|Event::WindowSelectionControl(_)|Event::FolderArchiveLoad(_))) {
        None
    } else if events.is_some() {
        let grant=cx.retained_grant();
        let waits=events.as_ref().is_some_and(|event|semio_plugin_runtime_ops::ops_surface_render::surface_mutation_waits(event,|instance|semio_plugin_runtime_ops::ops_surface_render::plugin_surface_capture_held(runtime,instance)));
        if waits||cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_depth==0 { None } else {
            let copy_bytes = if matches!(events.as_ref(), Some(Event::InstanceOpen { purpose: semio_framework::kernel::ActorInstanceOpenPurpose::NaturalSource { .. }, .. })) {
                size_of::<(String, String, semio_framework::kernel::ActorInstanceOpenPurpose)>()
            } else { 0 };
            let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() };
            if !progress.fits(grant) { return Ok(None); }
            if let Some(Event::HttpChunk { req, bytes, done }) = events.as_ref() {
                if !append_extension_response_page(*req, bytes) {
                    let outcome = REGISTRY.with(|registry| {
                        let cap = registry.instance_of(*req).and_then(|instance| INSTANCE_METADATA.with(|metadata| metadata.borrow().get(instance).and_then(|entry| entry.quota.message_bytes))).unwrap_or(64 * 1024 * 1024) as usize;
                        registry.append_chunk(*req, bytes, *done, cap)
                    });
                    if matches!(outcome, Err(semio_plugin_actor_host::requests::ReplyDeliveryRefusal::Busy)) {
                        cx.consume_fuel(1);
                        return Ok(None);
                    }
                }
            }
            cx.consume_retained(progress)?;
            cx.consume_fuel(1);
            events.take()
        }
    } else { None };
    Ok(selected_event)
}

/// 📨️ Routes the selected event to the owner it names; dirty surfaces and document effects accumulate in the caller's owners.
///
/// 🐛️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (sdk-async): used to discard every
/// non-final chunk outright (`if done { resolve(req, Ok(bytes)) }` — every earlier
/// `bytes` was simply dropped on the floor, silent data loss for any multi-chunk
/// response). `append_chunk` accumulates instead; `cap` is the owning instance's
/// `QuotaSchema.message_bytes` (default 64 MiB when unset/unknown — matches
/// `instance_task_quota`'s own `unwrap_or` fallback idiom above).
pub(super) async fn dispatch_turn_event<PA: PluginApp>(runtime: &PluginRuntime<PA>, selected_event: Option<Event>, dirty: &mut DirtyPollOwners, document_backbone_effects: &mut Vec<Effect>, identity: &mut EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
    for event in selected_event {
        match event {
            Event::InstanceOpen { request, app_id, actor, assets, quotas, purpose, .. } => {
                let instance = request.instance_id;
                if actor.is_empty() || actor.len() > semio_plugin_reactor_lifecycle::life_instance_registry::PLUGIN_RUNTIME_ACTOR_BYTES {
                    return Err(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("plugin.instance-open-actor"), "instance open actor identity is empty or exceeds its declared byte bound").into());
                }
                let admitted = runtime.guest_lifetimes.borrow_mut().admit(request);
                let fresh = match admitted {
                    Ok(fresh) => fresh,
                    Err(reason) => return Err(reactor_close_fault(reason).into()),
                };
                if fresh {
                    semio_framework_trace::grant_guest_linear_memory(quotas.memory_bytes);
                    semio_plugin_reactor_core::admit_package_assets(assets);
                    if let Err(error) = INSTANCE_METADATA.with(|metadata| metadata.borrow_mut().insert(instance, app_id.0.clone(), quotas)) {
                        runtime.guest_lifetimes.borrow_mut().remove_uncreated(instance).map_err(reactor_close_fault)?;
                        return Err(error.into());
                    }
                    semio_plugin_runtime_instances::inst_opening::plugin_open_actor_instance(runtime,request,app_id.0,actor,purpose,identity,cx).await?;
                }
            }
            Event::InstanceClose(_) | Event::InstanceLifecycleAck(_) => {}
            Event::OriginalMediaControl(_) | Event::NaturalSourcePrepare(_) | Event::NaturalSourceControl(_) | Event::MountedDownloadControl(_)|Event::WindowSelectionControl(_)|Event::FolderArchiveLoad(_) => unreachable!("raw event uses the original command prologue"),
            Event::CommandIngressPage { .. } => {
                return Err(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("plugin.command-page-event-bypass"), "command page must use poll_kernel's dedicated owner argument").into());
            }
            Event::ColdDocumentPairPage(_) => {
                return Err(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("plugin.cold-pair-page-event-bypass"), "cold document pair page must use poll_kernel's dedicated owner argument").into());
            }
            Event::StagedFormRequested { .. } => unreachable!("staged request donation uses the original borrowed receiver"),
            Event::UiIntent { instance, intent, origin } => ui_intent_event(runtime, instance, intent, origin, dirty)?,
            Event::SurfaceVisible { surface, body_key, view_state } => {
                if let Some(instance) = parse_surface_instance(&surface) {
                    native_close_key(runtime, instance)?;
                    semio_plugin_runtime_ops::ops_surface_render::plugin_mount_surface(runtime, instance, surface.clone(), body_key, &view_state).await?;
                    let surface =
                        ui_contract::SurfaceId::try_from(surface).map_err(|_| semio_framework::Fault::new(semio_framework::FaultOrigin::Os, semio_framework::FaultCode::new("ui.surface-capacity"), "surface id exceeds fixed text capacity"))?;
                    dirty.try_surface(instance, surface).map_err(|_| semio_framework::Fault::new(semio_framework::FaultOrigin::Os, semio_framework::FaultCode::new("ui.dirty-surface-capacity"), "fixed dirty surface authority is saturated"))?;
                }
            }
            Event::SurfaceHidden { surface } => {
                if let Some(instance) = parse_surface_instance(&surface) {
                    original_receiving::forms::cancel_surface(instance,&surface);
                    if native_close_key(runtime, instance).is_ok() {
                        semio_plugin_runtime_ops::ops_surface_render::plugin_hide_surface(runtime, instance, &surface).await?;
                    }
                }
            }
            Event::SurfaceResized { .. } => {}
            Event::PatchAck { receipt, surface, revision } => {
                if !live_patch_receipt(runtime, receipt) {
                    continue;
                }
                with_pending_patches(|pending| pending.borrow_mut().apply_issued_ack(receipt, &surface, revision, semio_ui_runtime::SURFACE_RECONCILE_PAGE_BYTES, |ack| PATCHES.with(|patches| patches.mark_published_ack(ack))))
                    .map_err(|reason| semio_framework::Fault::new(semio_framework::FaultOrigin::Os, semio_framework::FaultCode::new("ui.patch-ack-authority"), reason))?;
            }
            Event::PatchRejected { receipt, surface, revision, .. } => {
                if !live_patch_receipt(runtime, receipt) {
                    continue;
                }
                with_pending_patches(|pending| pending.borrow_mut().apply_issued_rejection(receipt, &surface, revision, |generation| PATCHES.with(|patches| patches.mark_rejected(&surface, generation))));
            }
            Event::Completed { .. } | Event::DocumentOriginalCompleted { .. } => unreachable!("Completed source donation uses the original borrowed receiver"),
            Event::HttpChunk { .. } => {}
            Event::JobProgress { job, .. } => {
                if let Some(binding) = JOB_RENDER_BINDINGS.with(|bindings| bindings.borrow().accepted(job)) {
                    dirty_background_surfaces(runtime, binding.instance, &mut *dirty).await?;
                }
            }
            Event::JobCompleted { job, result } => {
                if let Some(result) = withdraw_spawned_job(job, result) {
                    job_completed_event(runtime, job, result, dirty, document_backbone_effects, identity, cx).await?;
                }
            }
            Event::RunJob { job, kind, input } => {
                if let Some(refusal) = queue_spawned_job(job, kind, input) {
                    job_completed_event(runtime, job, refusal, dirty, document_backbone_effects, identity, cx).await?;
                }
            }
            Event::Message { source: MessageEndpoint::Shell { instance }, payload } => {
                if let Some(token) = semio_plugin_job::TypedOperationResultPage::renderer_ack_token(&payload) {
                    if instance.0.parse::<u32>().ok() == Some(token.receiver) {
                        let _ = semio_plugin_runtime_ops::ops_typed_operations::plugin_acknowledge_typed_operation_result(runtime, token).await?;
                    }
                } else if let Some(effects) = semio_plugin_runtime_ops::ops_document::plugin_handle_document_backbone_binding(runtime, &instance.0, &payload).await? {
                    document_backbone_effects.extend(effects);
                }
            }
            Event::Message { source: MessageEndpoint::Backbone { uri }, payload } => {
                if semio_os_kernel::os_store::backbone::atomic_transport::AtomicBackboneInbox::recognizes_hot(&payload) {
                    semio_plugin_runtime_ops::ops_document::retains_atomic_document_backbone(runtime, &uri, payload)?;
                    continue;
                }
                let output = semio_plugin_runtime_ops::ops_document::plugin_receive_document_backbone(runtime, &uri, &payload, identity, cx).await?;
                if output.document_changed {
                    dirty_document_surfaces(runtime, output.instance_id, &mut *dirty).await?;
                } else {
                    dirty_background_surfaces(runtime, output.instance_id, &mut *dirty).await?;
                }
                for frame in output.frames {
                    route_app_frame(output.instance_id, &frame, &mut *document_backbone_effects);
                }
                document_backbone_effects.extend(output.effects);
            }
            Event::Message { .. } => {}
            Event::Timer { id } => {
                ARMED_TIMERS.with(|timers| {
                    timers.borrow_mut().remove(id);
                });
                TASK_EXECUTOR.with(|executor| executor.wake(id));
            }
            Event::Wake => {}
            Event::Request { req, from, capability, payload } => {
                let owner=RetainedExtensionInvocation::new(req,from,capability,payload);
                RETAINED_EXTENSION_INVOCATIONS.with(|owners|{let mut owners=owners.borrow_mut();let slot=owners.iter_mut().find(|slot|slot.is_none()).ok_or_else(||reactor_close_fault("original extension request slots are full"))?;*slot=Some(owner);Ok::<_,semio_framework::Fault>(())})?;
            }
            Event::SuspendRequest => semio_plugin_extension::extension_runtime_lift::extension_deactivate().await,
            Event::Activate { .. } | Event::CapabilityChanged { .. } | Event::QuotaChanged { .. } => {}
        }
    }
    Ok(())
}

/// 🎯️ Decodes one UI intent, drops it when its tree is stale and batches it per instance for the dispatch pass.
///
/// 🎯️ M1 (ticket 26/08/17 `design-unified.md`): decodes the pack-encoded
/// `ui_contract::UiIntent`, drops it if it targets a tree the user can no longer see (the
/// revision guard, at the reconciler that owns the revision — `PATCHES.revision`,
/// `ui_runtime::is_stale_intent` imported rather than reimplemented), and otherwise
/// batches it per instance for the dispatch pass below (mirrors `app_commands`'
/// batch-then-dispatch shape). Real dispatch replaces the prior packet's "decode-and-
/// mark-dirty" interim — see `📓️terra-sdk-wire-report.md`'s M1 section for the full route.
///
/// 🌳️ Deduped per instance — several intents on the same surface this turn must not queue a
/// redundant re-render (the second `diff()` would return `None` anyway, but there is no reason
/// to pay for it).
fn mounted_origin_matches(origin:Option<semio_framework::kernel::MountedUiActionOrigin>,generation:u64)->bool{origin.is_none_or(|origin|origin.activation_generation==generation&&origin.action_sequence!=0)}

fn ui_intent_event<PA: PluginApp>(runtime: &PluginRuntime<PA>, instance: semio_framework::kernel::PluginInstanceId, intent: Vec<u8>, origin: Option<semio_framework::kernel::MountedUiActionOrigin>, dirty: &mut DirtyPollOwners) -> Result<(), semio_framework_job::OriginalTurnFailure> {
    let numeric_instance = instance.0.parse::<u32>().map_err(|_| reactor_close_fault("invalid intent instance"))?;
    let key=native_close_key(runtime, numeric_instance)?;
    if !mounted_origin_matches(origin,key.lifetime.activation_generation){return Err(reactor_close_fault("mounted intent origin does not match the live activation").into())}
    if let Ok(intent_value) = store::pack_rt::decode_wire_value(&intent) {
        if let Ok(intent) = serde_json::from_value::<ui_contract::UiIntent>(intent_value.into()) {
            if parse_surface_instance(intent.surface.as_ref()) != Some(numeric_instance) {
                return Err(reactor_close_fault("intent surface names another lifetime").into());
            }
            let current_revision = PATCHES.with(|patches| patches.revision(&intent.surface.0));
            if !is_stale_intent(intent.revision, current_revision, DEFAULT_REVISION_TOLERANCE) {
                dirty
                    .try_intent(numeric_instance, RetainedUiIntent{intent,origin})
                    .map_err(|_| semio_framework::Fault::new(semio_framework::FaultOrigin::Os, semio_framework::FaultCode::new("ui.dirty-intent-capacity"), "fixed dirty intent authority is saturated"))?;
            }
        }
    }
    Ok(())
}

/// 🧬️ Completes a spawned job: resolves its render binding, hands a reserved output to its instance and resolves the parked request.
///
/// 🧬️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (J1, design-abi.md §4): a job spawned
/// through `host::jobs::spawn` (`🌐host/🦀️.rs`) allocates its `job` id from
/// THE SAME `RequestRegistry` counter as every other awaitable `host::*` call — the
/// `Effect::SpawnJob{job, ..}` this actor emitted carried `job == req.0` — so
/// `Event::JobCompleted{job, result}` resolves the identical parked `RequestFuture`
/// an `Event::Completed{req, result}` would, closing the "no `req`-per-job
/// correlation table yet" gap `📓️terra-M5-report.md` §4 named (no separate table
/// needed: the request id already IS the job id).
pub(super) async fn job_completed_event<PA: PluginApp>(runtime: &PluginRuntime<PA>, job: u64, result: semio_framework::kernel::RequestOutcome, dirty: &mut DirtyPollOwners, document_backbone_effects: &mut Vec<Effect>, identity: &mut EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
    let instance = JOB_RENDER_BINDINGS.with(|bindings| bindings.borrow().owned(job).map(|binding| binding.instance));
    if let Some(binding) = JOB_RENDER_BINDINGS.with(|bindings| bindings.borrow_mut().complete(job)) {
        dirty_background_surfaces(runtime, binding.instance, &mut *dirty).await?;
    }
    let outcome = semio_plugin_actor_host::outcome_to_result(result);
    if let Err(fault) = &outcome { semio_framework_job::notify_spawn_refused(job, fault.message.as_bytes()); }
    if let Some(instance) = instance {
        if native_close_key(runtime, instance).is_ok() {
            let reserved_output = match &outcome {
                Ok(bytes) => Ok(bytes.clone()),
                Err(fault) => Err(fault.clone()),
            };
            let output = semio_plugin_runtime_ops::ops_typed_operations::plugin_complete_reserved_spawned_job(runtime, instance, job, reserved_output, identity,cx).await?;
            route_exchange_output(instance, output, &mut *document_backbone_effects,cx)?;
        }
    }
    REGISTRY.with(|registry| registry.resolve(semio_framework::kernel::RequestId(job), outcome));
    Ok(())
}

/// 📥️ Advances the original receiving owners (intents retained, responses, intents) with the turn's context.
///
/// 🔁️ Two delivery shapes share one id space. A `RequestRegistry::request` id parks a
/// future and is woken by `resolve`; a `request_continuation` id parks NOTHING and is
/// answered by redispatching its `response_action` into the owning app instance with the
/// outcome merged onto the original request object. Before this branch existed the second
/// shape did not: a plugin that wanted an extension result had to hand-mint a `RequestId`,
/// which owns no registry slot, so `resolve` silently dropped every extension outcome.
///
/// 📄️ A host answer larger than one `GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES` page arrives
/// as PROLOGUE pages here and its terminal page rides the `Event::Completed` above, so
/// `Event::Completed` stays THE one completion door for a `req` and this arm never needs
/// a second dispatch site in the turn generator. A continuation claims its own pages;
/// everything else falls through to the parked-future accumulator.
///
/// 🎯️ M1: surviving intents dispatch through the SAME `route_app_frame`/effects/events plumbing
/// as `app_commands` above, immediately after it (so a mutation an app command made this turn is
/// already visible to the intent's own dispatch) — via `plugin_dispatch_intent` over the retained `OriginalIntentActionSource`, which
/// routes through the app's EXISTING typed command path (`PluginApp::handle_intent_frame` →
/// `ArtifactApp::command_from_intent` → `dispatch_typed_command_inner`), never a parallel path.
/// Each handled batch's surfaces feed the retained render set so the reply patch — the next `UiPatch`
/// revision bump — is produced in this SAME turn (design decision: no new reply channel).
///
/// 🚫️async: E5 executor bridge — `plugin_dispatch_intent` stays genuinely `async fn`; safe to
/// resolve synchronously here for the same reason as `plugin_exchange` above.
pub(super) async fn advance_original_receiving<PA: PluginApp>(runtime: &PluginRuntime<PA>, dirty: &mut DirtyPollOwners, effects: &mut Vec<Effect>, identity: &mut EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
    if !original_receiving::retain_intents(&mut dirty.intents,cx)? {
        return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"original intent receiving slot retains an earlier batch").into());
    }
    original_receiving::forms::advance(runtime,cx).await?;
    original_receiving::advance_responses(runtime,identity,&mut *effects,cx).await?;
    original_receiving::advance_intents(runtime,identity,&mut *effects,cx).await?;
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🧭️intent-origin/🦀️.rs"]
mod mounted_intent_origin_tests;
