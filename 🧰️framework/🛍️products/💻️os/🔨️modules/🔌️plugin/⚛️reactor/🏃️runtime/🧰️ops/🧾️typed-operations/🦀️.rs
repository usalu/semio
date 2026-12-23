//! 🧾️ Typed operation driving, task resume, response dispatch, intents and reserved presence.

#[path="response.rs"]
pub mod original_response;
pub use original_response::OriginalResponseActionSource;
#[path="intent.rs"]pub mod original_intent;
pub use original_intent::OriginalIntentActionSource;
use semio_plugin_decl_emission::ActionMeta;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_media::ArtifactMediaExportHandle;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_plugin_job::{EmitWire, TypedOperationLeftover, TypedOperationResultToken};
use semio_framework::{Fault, FaultFrom};
use crate::ops_ingress::{OriginalPublicationFamily, OriginalPublicationReceiving, PluginExchangeOutput, push_invocation_side_frames};
use semio_plugin_reactor_lifecycle::life_instance_registry::{PLUGIN_RUNTIME_INSTANCE_SLOTS, PluginRuntime};
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_plugin_program::{PluginProgram, encode_wire_serialized};
use semio_framework_value::retained_clone::RetainedCloneProgress;
use crate::ops_wire_limits::{find_instance, runtime_instance_cell};
use semio_plugin_runtime_instances::inst_wire_frames::{push_app_fault, with_instances_mut, with_instances_original_mut, with_instances_turn_mut};
use semio_plugin_reactor_app::app_runtime_helpers::plugin_internal_fault;
use semio_ui_contract as ui_contract;
impl PluginExchangeOutput{
    /// 🧾️ Keeps original ownership receipts ahead of the next semantic producer.
    pub fn ownership_receipt_pending(&self)->bool{self.original_receiving.is_some()||self.constructor_receipt.is_some()||self.preparation_receipt.is_some()||self.retirement_receipt.is_some()||self.history_command_receipt.is_some()||self.tool_run_receipt.is_some()}
    /// 🧾️ Takes at most one pending receipt family per collection, so each posted publication binds a unique family; the app keeps any other pending family for its own later turn.
    fn collect_original_receipts<PA:PluginApp>(&mut self,app:&mut PA)->bool{
        let mut pending_admission = false;
        self.constructor_receipt=app.take_constructor_receipt();
        if self.constructor_receipt.is_none(){
            if let Some((operation, grant, progress, admission)) = app.take_typed_operation_preparation_receipt() {
                self.preparation_receipt = Some((operation.0, grant, progress));
                pending_admission = admission;
            }
        }
        if self.constructor_receipt.is_none()&&self.preparation_receipt.is_none(){self.retirement_receipt=app.take_typed_operation_retirement_receipt().map(|(operation,grant,progress)|(operation.0,grant,progress));}
        if self.constructor_receipt.is_none()&&self.preparation_receipt.is_none()&&self.retirement_receipt.is_none(){self.history_command_receipt=app.take_history_command_receipt();}
        if self.constructor_receipt.is_none()&&self.preparation_receipt.is_none()&&self.retirement_receipt.is_none()&&self.history_command_receipt.is_none(){self.tool_run_receipt=app.take_tool_run_receipt();}
        pending_admission
    }
    fn collect_projection_receipt<PA: PluginApp>(&mut self, app: &mut PA, cx: &semio_framework_job::StepContext<'_>) {
        if let Some((operation, grant, progress, retiring)) = app.take_projection_capture_receipt(cx) {
            if retiring { self.retirement_receipt = Some((operation.0, grant, progress)); } else { self.preparation_receipt = Some((operation.0, grant, progress)); }
        }
    }
    /// 🧾️ Binds what one publication window posted straight into its recipient to the one family receipt it served; a History receipt is its own producer's progress (sources closed, previews stepped), never what the window posted, so it binds nothing; a window with no pending receipt owes no receiving, so control-metadata claims such as the command-scope lease stay direct and uncounted here. See `ops/🧪️tests/🦀️.rs`.
    pub(crate) fn bind_window_posting(&mut self,before:RetainedCloneProgress,after:RetainedCloneProgress,reserved:RetainedCloneProgress,grant:semio_framework_value::RetainedCloneGrant,recipient:usize,pending_admission:bool)->Result<(),semio_framework_value::ValueError>{
        if pending_admission || !self.ownership_receipt_pending(){return Ok(())}
        if self.original_receipt_family()==Some(OriginalPublicationFamily::History){return Ok(())}
        // Redeemed returns use their own reservation. The physical recipient records
        // both payments, while the publication family reports only its own loan.
        let before = before.checked_add(reserved)?;
        let subtract=|after:usize,before:usize|after.checked_sub(before).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original publication recipient moved backwards"));
        let posted=RetainedCloneProgress{copied_items:subtract(after.copied_items,before.copied_items)?,copied_bytes:subtract(after.copied_bytes,before.copied_bytes)?,retained_capacity_bytes:subtract(after.retained_capacity_bytes,before.retained_capacity_bytes)?,released_bytes:subtract(after.released_bytes,before.released_bytes)?};
        if posted!=RetainedCloneProgress::default(){self.original_receiving=Some(OriginalPublicationReceiving{family:self.original_receipt_family(),before,posted,grant,recipient});}
        Ok(())
    }
    fn original_receipt_family(&self)->Option<OriginalPublicationFamily>{let mut families=[self.constructor_receipt.is_some().then_some(OriginalPublicationFamily::Constructor),self.preparation_receipt.is_some().then_some(OriginalPublicationFamily::Preparation),self.retirement_receipt.is_some().then_some(OriginalPublicationFamily::Retirement),self.history_command_receipt.is_some().then_some(OriginalPublicationFamily::History),self.tool_run_receipt.is_some().then_some(OriginalPublicationFamily::Tool)].into_iter().flatten();let first=families.next()?;families.next().is_none().then_some(first)}
}
struct TypedSlotTrace {
    peak: AtomicU64,
    drain_pending: AtomicBool,
    last: AtomicU64,
}

impl TypedSlotTrace {
    const fn new() -> Self {
        Self { peak: AtomicU64::new(0), drain_pending: AtomicBool::new(false), last: AtomicU64::new(u64::MAX) }
    }

    fn observe(&self, live: u64, diagnostics: bool) -> Option<u64> {
        let previous = self.peak.fetch_max(live, Ordering::Relaxed);
        let peak = previous.max(live);
        let raised = live > previous;
        if raised { self.drain_pending.store(true, Ordering::Relaxed); }
        let drained = live == 0 && self.drain_pending.swap(false, Ordering::Relaxed);
        let changed = self.last.swap(live, Ordering::Relaxed) != live;
        (raised || drained || diagnostics && changed).then_some(peak)
    }
}

static TYPED_OPERATION_SLOT_TRACE: TypedSlotTrace = TypedSlotTrace::new();

/// 🎰️ Reports new peaks and their first drain, plus observed occupancy changes when diagnostics are enabled.
fn trace_typed_operation_slot_occupancy<PA: PluginApp>(app: &PA, instance: u32) {
    let live = app.live_typed_operation_slots() as u64;
    if let Some(peak) = TYPED_OPERATION_SLOT_TRACE.observe(live, semio_framework_trace::runtime_diagnostics_enabled()) {
        eprintln!("[TRACE] typed-operation slots instance={instance} live={live}/{} peak={peak}", semio_plugin_ownership::bounded_ownership::ARTIFACT_LIVE_OUTPUT_SLOTS);
    }
}
#[cfg(test)]
mod slot_trace_tests {
    use super::TypedSlotTrace;

    #[test]
    fn slot_trace_matches_language_neutral_cases() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️slot-trace/🔣️.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let trace = TypedSlotTrace::new();
            for step in case["steps"].as_array().unwrap() {
                let live = step["live"].as_u64().unwrap();
                let diagnostics = step["diagnostics"].as_bool().unwrap();
                let emitted = (0..step["repeat"].as_u64().unwrap()).filter(|_| trace.observe(live, diagnostics).is_some()).count();
                assert_eq!(emitted as u64, step["emitted"].as_u64().unwrap(), "{}", case["name"]);
            }
        }
    }
}
#[doc(hidden)]
pub fn advance_typed_operation_output_with_leftover<PA: PluginApp>(app: &mut PA, instance: u32, pages: &mut semio_plugin_reactor_lifecycle::result_publication::NativeResultPages, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(PluginExchangeOutput, Option<TypedOperationLeftover>), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    advance_typed_operation_output_inner(app, instance, Some(pages), identity, cx, false)
}

/// 📨️ Advances the original media command's operation while routing ordinary effects and receipts; its pages reach the shell through the instance's result pages, and the command acknowledges a page only after that presentation.
pub fn advance_original_media_operation_output<PA: PluginApp>(app: &mut PA, instance: u32, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<PluginExchangeOutput, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    advance_typed_operation_output_inner(app, instance, None, identity, cx, false).map(|(output, _)| output)
}

/// 🪞️ Advances only the selected projection worker and returns its original ownership receipts.
pub fn advance_original_projection_operation_output<PA: PluginApp>(app: &mut PA, instance: u32, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<PluginExchangeOutput, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    advance_typed_operation_output_inner(app, instance, None, identity, cx, true).map(|(output, _)| output)
}

/// 📨️ Advances paid projection acknowledgement and returns its exact worker receipt before completion.
pub fn advance_original_projection_close_output<PA: PluginApp>(app: &mut PA, operation: u64, cancel: bool, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(PluginExchangeOutput, bool), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let mut output = PluginExchangeOutput::default();
    output.collect_projection_receipt(app, cx);
    if output.ownership_receipt_pending() { return Ok((output, false)); }
    let before = cx.retained_progress(); let reserved_before = cx.reserved_return_progress(); let grant = cx.retained_grant(); let recipient = cx.original_recipient_identity();
    let done = if cancel { app.cancel_projection_capture(operation, identity, cx)? } else { app.acknowledge_projection_capture(operation, identity, cx)? };
    output.collect_projection_receipt(app, cx);
    if output.ownership_receipt_pending() {
        let reserved = semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(reserved_before, cx.reserved_return_progress())?;
        output.bind_window_posting(before, cx.retained_progress(), reserved, grant, recipient, false)?;
        return Ok((output, false));
    }
    Ok((output, done))
}

fn advance_typed_operation_output_inner<PA: PluginApp>(app: &mut PA, instance: u32, pages: Option<&mut semio_plugin_reactor_lifecycle::result_publication::NativeResultPages>, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>, projection: bool) -> Result<(PluginExchangeOutput, Option<TypedOperationLeftover>), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let mut output=PluginExchangeOutput::default();if projection { output.collect_projection_receipt(app, cx); } else { output.collect_original_receipts(app); } if output.ownership_receipt_pending(){return Ok((output,None))}
    let before=cx.retained_progress();let reserved_before=cx.reserved_return_progress();let original=cx.retained_grant();let recipient=cx.original_recipient_identity();
    if projection { app.advance_projection_capture_worker(identity, cx)?; } else { ::semio_framework_async::poll::resolve_ready(app.advance_typed_operation_publication(identity,cx))?; }
    if let Some((grant,progress))=(!projection).then(|| app.take_local_interaction_query_receipt()).flatten(){
        let remaining=cx.retained_grant();let covered=progress.fits(grant)&&progress.fits(remaining);cx.consume_retained(progress)?;
        if !covered{return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original interaction receipt exceeds its caller grant").with_retained_progress(progress).into())}
        return Ok((PluginExchangeOutput::default(),None));
    }
    trace_typed_operation_slot_occupancy(app, instance);
    let pending_admission = if projection { output.collect_projection_receipt(app, cx); false } else { output.collect_original_receipts(app) };
    if output.ownership_receipt_pending() {
        let reserved = semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(reserved_before, cx.reserved_return_progress())?;
        output.bind_window_posting(before,cx.retained_progress(),reserved,original,recipient,pending_admission)?;
        return Ok((output, None));
    }
    if projection { return Ok((output, None)); }
    match app.take_reserved_commit_outcome().or_else(|| app.take_task_resume_outcome()) {
        Some(Ok(result)) => {
            output.frames.push(::semio_framework_async::poll::resolve_ready(protocol::encode_app_frame(&protocol::AppFrame::Invocation {
                in_reply_to: 0,
                output: encode_wire_serialized(&result.output),
                diagnostics: encode_wire_serialized(&result.diagnostics),
                ui_scope: encode_wire_serialized(&result.ui_scope),
                history_patch: encode_wire_serialized(&result.history_patch),
                messages: Vec::new(),
                mutations: encode_wire_serialized(&result.mutations),
                inverse_group: encode_wire_serialized(&result.inverse_group),
            })));
            ::semio_framework_async::poll::resolve_ready(push_invocation_side_frames(&mut output.effects, &mut output.events, &result));
        }
        Some(Err(fault)) => {
            let mut frames = Vec::new();
            ::semio_framework_async::poll::resolve_ready(push_app_fault(&mut frames, None, fault));
            for frame in frames.iter() {
                output.frames.push(::semio_framework_async::poll::resolve_ready(protocol::encode_app_frame(frame)));
            }
        }
        None => {}
    }
    if let Some(pages) = pages {
        output.typed_operation_pages = pages.capture(app, instance, cx)?;
    }
    if let Some(effect) = app.take_typed_operation_effect() {
        output.effects.push(encode_wire_serialized(&effect));
    }
    if let Some(event) = app.take_typed_operation_event() {
        output.events.push(encode_wire_serialized(&event));
    }
    if let Some(completion) = ::semio_framework_async::poll::resolve_ready(app.take_typed_operation_completion())? {
        output.frames.push(::semio_framework_async::poll::resolve_ready(protocol::encode_app_frame(&protocol::AppFrame::OperationCompleted {
            operation: completion.operation,
            revision: completion.revision,
            ui_scope: encode_wire_serialized(&completion.ui_scope),
            history_patch: completion.history_patch.as_ref().map(encode_wire_serialized).unwrap_or_default(),
        })));
    }
    let mut leftover = None;
    if let Some(progress) = app.take_typed_operation_ui_progress() {
        output.frames.push(::semio_framework_async::poll::resolve_ready(protocol::encode_app_frame(&protocol::AppFrame::Invocation {
            in_reply_to: 0,
            output: progress.leftover.as_ref().map(|leftover| encode_wire_serialized(&leftover.view)).unwrap_or_default(),
            diagnostics: Vec::new(),
            ui_scope: encode_wire_serialized(&progress.ui_scope),
            history_patch: progress.history_patch.as_ref().map(encode_wire_serialized).unwrap_or_default(),
            messages: Vec::new(),
            mutations: Vec::new(),
            inverse_group: Vec::new(),
        })));
        leftover = progress.leftover;
    }
    app.publish_local_interaction_query_reply(&mut output.frames, 4);
    Ok((output, leftover))
}
#[doc(hidden)]
pub fn advance_typed_operation_output<PA: PluginApp>(app: &mut PA, instance: u32, pages: &mut semio_plugin_reactor_lifecycle::result_publication::NativeResultPages, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<PluginExchangeOutput, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    advance_typed_operation_output_with_leftover(app, instance, pages, identity,cx).map(|(output, _)| output)
}
/// 🕹️ How many extra typed-operation units `plugin_exchange` drives for the operation a command
/// of that exchange started, so the operation's inline interaction fold (and its leftover
/// `InteractionView`) lands inside the command's own reply. A pick with no durable lane folds
/// within a handful of units (worker step, install, fold); one with a document lane presents a
/// result page first and stops this drive on it.
#[doc(hidden)]
pub const TYPED_OPERATION_REPLY_LEFTOVER_PUMPS: usize = 16;
/// 🕹️ Ticket 26/09/16/INPUT-CAUSALITY-LEDGER §2 C — merges a typed operation's inline-folded
/// leftover `InteractionView` into the `Invocation` reply of the command that STARTED that
/// operation, when both are in the same exchange: the reply's `output` is the operation's
/// `{ operationId, generation }` witness, and it becomes `{ operationId, generation,
/// interactionView }` — exactly the envelope `interactionViewFromLeftoverOutput` (`🛠️ShellHelpers`)
/// peels from `response.output` in `applyLeftoverInteractionView`, so the host's leftover
/// selection overlay, Inspection tab and `INTERACTION_STATE_OBSERVED` land for a folded verb the
/// same way they landed when the verb took a host round trip. A reply that answers a different
/// operation, or no typed operation at all, is left untouched.
#[doc(hidden)]
pub fn merge_typed_operation_leftover_into_reply(frames: &mut [protocol::AppFrame], leftover: &TypedOperationLeftover) -> bool {
    let operation = leftover.operation.to_string();
    for frame in frames.iter_mut() {
        let protocol::AppFrame::Invocation { in_reply_to, output, .. } = frame else { continue };
        if *in_reply_to == 0 || output.is_empty() {
            continue;
        }
        let Ok(DslValue::Object(mut entries)) = store::pack_rt::decode_wire_value(output) else { continue };
        if !entries.iter().any(|(key, value)| key == "operationId" && value.as_str() == Some(operation.as_str())) {
            continue;
        }
        let DslValue::Object(envelope) = &leftover.view else { return false };
        entries.retain(|(key, _)| !envelope.iter().any(|(leftover_key, _)| leftover_key == key));
        entries.extend(envelope.iter().cloned());
        *output = store::pack_rt::encode_wire_value(&DslValue::Object(entries));
        return true;
    }
    false
}
/// 🔁️ What a typed-operation scan found: a runnable instance, or only a busy one.
///
/// A busy instance is NOT runnable work — it is another owner holding the same lock — and the two
/// used to fold into one `bool` that the reactor turn reported as `MoreWork` either way. An idle
/// app that answers `MoreWork` because a mounted worker session held the lock for a microsecond
/// costs the host a whole turn round trip for nothing, so the turn now weighs them separately.
/// See `📓️idle-turns-2026-09-10.md`.
#[derive(Clone, Copy, Default)]
pub struct TypedOperationScan {
    pub runnable: bool,
    pub contended: bool,
}
/// ⏱️ Floor, in wall milliseconds, of the slice one turn may spend driving typed-operation units — the reactor executor's own slice on a frame-sized turn; a longer turn scales it through [`TypedOperationGrant::slice_deadline_us`].
pub const TYPED_OPERATION_SLICE_MS: u64 = 8;
pub use semio_plugin_reactor_lifecycle::result_publication::{TYPED_OPERATION_PAGES_PER_TURN_MAXIMUM, TYPED_OPERATION_UNITS_PER_TURN};
/// 🔁️ What one turn may spend continuing typed operations, and what stops it early.
///
/// [`plugin_continue_typed_operations`] advanced EXACTLY ONE publication unit per call and the
/// reactor calls it once per turn, so every unit of a staged operation cost the host a whole turn
/// round trip. A trivial `compositeEdit` reached its terminal result in 48 turns
/// (`retained_operation_continues_after_command_admission_until_publication_and_retirement`) and a
/// 5.7 KB `registerBrushMesh` in ~84 (`📓️2026-09-12-wave-B22-brush-mesh-upload.md` §1.3). A turn
/// now drives units until one of four bounds, and every one of them is the protocol's own rather
/// than a pacing constant: a result page the host must acknowledge before the operation may
/// continue, the turn's declared frame and effect capacity, [`Self::deadline`], and [`Self::units`].
/// Ticket 26/09/02 wave B24.
#[derive(Clone, Copy)]
pub struct TypedOperationGrant {
    pub units: u32,
    pub max_frames: usize,
    pub max_effects: usize,
    pub deadline_us: Option<u64>,
    pub clock:fn()->Option<u64>,
}
impl TypedOperationGrant {
    /// 🔁️ One unit and nothing more — for a law that steps the continuation deliberately.
    #[cfg(any(test, feature = "artifact-app-testing"))]
    pub const UNIT: Self = Self { units: 1, max_frames: usize::MAX, max_effects: usize::MAX, deadline_us: None,clock:semio_framework_job::logical_now_us };
    /// 🔁️ The grant a turn's own [`semio_framework::kernel::Budget`] declares.
    pub fn turn(budget: semio_framework::kernel::Budget,cx:&semio_framework_job::StepContext<'_>) -> Self {
        Self {
            units: TYPED_OPERATION_UNITS_PER_TURN.min(u32::try_from(cx.fuel_remaining()).unwrap_or(u32::MAX)),
            max_frames: budget.max_frames as usize,
            max_effects: budget.max_effects as usize,
            deadline_us:Some(Self::slice_deadline_us((cx.clock_source())(), cx.deadline_us())),
            clock:cx.clock_source(),
        }
    }
    /// ⏱️ The wall instant a turn stops driving silent typed-operation units: [`TYPED_OPERATION_SLICE_MS`], or the shared nested-step share of what the turn has left when that is more (`semio_framework_trace::scaled_step_budget_us`), after `now_us`, never later than the turn's own `turn_deadline_us`. A lost clock keeps the turn deadline.
    pub fn slice_deadline_us(now_us: Option<u64>, turn_deadline_us: u64) -> u64 {
        now_us.map_or(turn_deadline_us, |now_us| now_us.saturating_add(semio_framework_trace::scaled_step_budget_us(TYPED_OPERATION_SLICE_MS.saturating_mul(1_000), turn_deadline_us.saturating_sub(now_us))).min(turn_deadline_us))
    }
    /// 🛑️ Whether the collected output has reached what one turn may carry. An EMPTY collection
    /// never counts as reached, so a budget declaring zero frames still drives units rather than
    /// silently restoring the one-unit-per-turn pacing this grant exists to remove.
    pub fn spent(&self, output: &PluginExchangeOutput) -> bool {
        output.original_receiving.is_some() || output.constructor_receipt.is_some() || output.preparation_receipt.is_some() || output.retirement_receipt.is_some() || output.history_command_receipt.is_some() || output.tool_run_receipt.is_some() || output.typed_operation_pages >= TYPED_OPERATION_PAGES_PER_TURN_MAXIMUM || (!output.frames.is_empty() && output.frames.len() >= self.max_frames) || (!output.effects.is_empty() && output.effects.len() >= self.max_effects)
    }
    /// ⌛️ Whether the slice is over, read through `stride` (the turn's calibrated one, see [`semio_framework_job::StepContext::clock_stride`]): per unit this was a raw clock import, one jco async task per unit inside a Wasm guest (28% of a shard worker, ticket 26/11/22 `📓️guest-clock-reads.md`). The slice now overshoots by at most [`semio_framework_job::ClockStride::TARGET_READ_INTERVAL_US`] plus one unit.
    pub fn expired(&self, stride: &mut semio_framework_job::ClockStride) -> bool {
        self.deadline_us.is_some_and(|deadline| !stride.before_deadline(self.clock, deadline))
    }
}
fn pending_typed_operation_instance<PA: PluginApp>(runtime: &PluginRuntime<PA>, start: usize) -> Result<(Option<(usize, u32)>, TypedOperationScan), Fault> {
    let instances = runtime.instances.try_borrow().map_err(|_| plugin_internal_fault("runtime instance authority is busy"))?;
    let mut cursor = start;
    let mut first = None;
    let mut contended = false;
    for _ in 0..PLUGIN_RUNTIME_INSTANCE_SLOTS {
        let Some((index, id, cell)) = instances.next_entry_from(cursor) else { break };
        if first == Some(index) {
            break;
        }
        first.get_or_insert(index);
        cursor = (index + 1) % PLUGIN_RUNTIME_INSTANCE_SLOTS;
        if runtime.guest_lifetimes.try_borrow().map_err(|_| plugin_internal_fault("lifecycle authority busy"))?.get(id).is_some_and(|slot| !slot.cell.is_live()) {
            continue;
        }
        match cell.instance.try_lock() {
            Ok(instance) if instance.app.has_runnable_typed_operations() => return Ok((Some((index, id)), TypedOperationScan { runnable: true, contended })),
            Ok(_) => {}
            Err(std::sync::TryLockError::WouldBlock) => contended = true,
            Err(std::sync::TryLockError::Poisoned(_)) => return Err(plugin_internal_fault(format!("runtime operation authority is poisoned for instance {id}"))),
        }
    }
    Ok((None, TypedOperationScan { runnable: false, contended }))
}
/// 🛟️ The floor an admitted, runnable typed-operation continuation needs the turn to keep for it before command ingress runs, so a pending command page that spends everything it is offered can never leave the continuation unable to fund ONE receiving step ([`semio_framework_job::original_receiving_step_items`]) nor to retire a backing of the release share (`MountedOwnerPolicyV1::turn_release_share`) of its own; nothing is held while no typed operation is runnable.
pub fn plugin_typed_operation_turn_reserve<PA: PluginApp>(runtime: &PluginRuntime<PA>) -> Result<semio_framework_job::TurnFloor, Fault> {
    let (_, scan) = pending_typed_operation_instance(runtime, 0)?;
    Ok(if scan.runnable { semio_framework_job::TurnFloor { items: semio_framework_job::original_receiving_step_items(), release_bytes: runtime.mounted_policy.turn_release_share() } } else { semio_framework_job::TurnFloor::default() })
}
/// ⏱️ Drives armed pending-effects owners against their latest mounted view. Document work and contention leave each owner armed. A paid poll returning `None` reports runnable work, and `Some` publishes and lowers the owner.
/// Every published effect is handed to `admit` with its owning instance, so job render bindings and timer authority see the real owner.
pub fn plugin_drive_pending_effects<PA: PluginApp>(runtime: &PluginRuntime<PA>, admit: &mut dyn FnMut(u32, semio_framework::kernel::Effect), document_ingress_pending: impl Fn(u32) -> bool, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    let armed: Vec<std::sync::Arc<semio_plugin_reactor_lifecycle::life_app_cell::RuntimeAppCell<PA>>> = {
        let instances = runtime.instances.try_borrow().map_err(|_| plugin_internal_fault("runtime instance authority is busy"))?;
        let mut armed = Vec::new();
        let mut cursor = 0;
        while let Some((index, id, cell)) = instances.next_entry_from(cursor) {
            if index < cursor { break }
            cursor = index + 1;
            if !cell.pending_effects.is_armed() { continue }
            if runtime.guest_lifetimes.try_borrow().map_err(|_| plugin_internal_fault("lifecycle authority busy"))?.get(id).is_some_and(|slot| !slot.cell.is_live()) {
                cell.pending_effects.close();
                continue;
            }
            if !document_ingress_pending(id) { armed.push(cell.clone()); }
            if cursor >= PLUGIN_RUNTIME_INSTANCE_SLOTS { break }
        }
        armed
    };
    let mut runnable = false;
    for cell in armed {
        let mut active = match cell.instance.try_lock() {
            Ok(active) => active,
            Err(std::sync::TryLockError::WouldBlock) => continue,
            Err(std::sync::TryLockError::Poisoned(_)) => return Err(plugin_internal_fault(format!("runtime operation authority is poisoned for instance {}", cell.id)).into()),
        };
        if active.app.pending_effects_waits_for_document() { continue; }
        let active = &mut *active;
        let view = active.surface_contexts.view();
        match ::semio_framework_async::poll::resolve_ready(active.app.pending_effects(view, cx))? {
            Some(polled) => {
                cell.pending_effects.publish();
                for effect in polled { admit(cell.id, effect); }
            }
            None => runnable = true,
        }
    }
    Ok(runnable)
}
thread_local!{static SILENT_TYPED_OPERATION_UNITS:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};}
/// 🩺️ Names the operations, stages and result page state a runnable typed operation is parked on when its units keep returning nothing: a `[TRACE]` line at every power of two from 64 consecutive silent units, naming the gate that returned without progress with its fuel, clock reading, deadline, grant and session step sequence, and from 256 units the Source return stock and escrow rows. Printed only with guest runtime diagnostics on.
fn trace_silent_typed_operation_unit<PA:PluginApp>(output:&PluginExchangeOutput,app:&PA,instance:u32,cx:&semio_framework_job::StepContext<'_>){
    let silent=!output.ownership_receipt_pending()&&output.frames.is_empty()&&output.effects.is_empty()&&output.events.is_empty()&&output.typed_operation_pages==0;
    let streak=SILENT_TYPED_OPERATION_UNITS.with(|units|{let next=if silent{units.get().saturating_add(1)}else{0};units.set(next);next});
    if streak>=64&&streak.is_power_of_two(){
        let claims=if streak>=256{format!(" claims=[{}]",cx.silent_gate_claims())}else{String::new()};
        semio_plugin_reactor_app::debug_runtime_line(format_args!("[TRACE] typed-operation silent units={streak} instance={instance} {}{claims} {}",semio_framework_job::StepLedger::silent_gate_text(),app.typed_operation_diagnostic()))
    }
}
/// 📮️ Publishes admitted operations without requiring another user command — as many units of ONE
/// instance as [`TypedOperationGrant`] allows, so a staged work costs the host one round trip per
/// acknowledgeable result page instead of one per unit. Units of a SECOND instance are left to the
/// next turn: the round-robin cursor is the fairness authority and one turn's output carries one
/// receiver.
pub async fn plugin_continue_typed_operations<PA: PluginApp>(runtime: &PluginRuntime<PA>, grant: TypedOperationGrant, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<(Option<(u32, PluginExchangeOutput)>, TypedOperationScan), semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let mut driven: Option<(u32, PluginExchangeOutput)> = None;
    let mut units = 0;
    let mut stride = cx.clock_stride().recalibrating();
    loop {
        let (next, scan) = pending_typed_operation_instance(runtime, runtime.typed_continuation_cursor.get())?;
        let Some((index, instance)) = next else { return Ok((driven, scan)) };
        if units >= grant.units || driven.as_ref().is_some_and(|(owner, _)| *owner != instance) || (units > 0 && grant.expired(&mut stride)) {
            return Ok((driven, scan));
        }
        runtime.typed_continuation_cursor.set((index + 1) % PLUGIN_RUNTIME_INSTANCE_SLOTS);
        let cell = runtime_instance_cell(runtime, instance)?;
        let output = match cell.instance.try_lock() {
            Ok(mut active) => {
                let mut pages=match cell.result_pages.try_lock(){Ok(pages)=>pages,Err(std::sync::TryLockError::WouldBlock)=>return Ok((driven,TypedOperationScan{runnable:false,contended:true})),Err(std::sync::TryLockError::Poisoned(_))=>return Err(plugin_internal_fault("original result receiving authority is poisoned").into())};
                let output=advance_typed_operation_output(&mut active.app, instance, &mut pages, identity,cx)?;
                trace_silent_typed_operation_unit(&output, &active.app, instance, cx);
                output
            },
            Err(std::sync::TryLockError::WouldBlock) => return Ok((driven, TypedOperationScan { runnable: false, contended: true })),
            Err(std::sync::TryLockError::Poisoned(_)) => return Err(plugin_internal_fault(format!("runtime operation authority is poisoned for instance {instance}")).into()),
        };
        units += 1;
        let collected = driven.get_or_insert((instance, PluginExchangeOutput::default()));
        assert!(collected.1.preparation_receipt.is_none()&&collected.1.retirement_receipt.is_none()&&collected.1.history_command_receipt.is_none()&&collected.1.tool_run_receipt.is_none()&&collected.1.constructor_receipt.is_none(),"an original receipt stops before another publication unit");
        collected.1.original_receiving=output.original_receiving;
        collected.1.constructor_receipt=output.constructor_receipt;
        collected.1.preparation_receipt=output.preparation_receipt;
        collected.1.retirement_receipt=output.retirement_receipt;
        collected.1.history_command_receipt=output.history_command_receipt;
        collected.1.tool_run_receipt=output.tool_run_receipt;
        collected.1.frames.extend(output.frames);
        collected.1.effects.extend(output.effects);
        collected.1.events.extend(output.events);
        collected.1.typed_operation_pages+=output.typed_operation_pages;
        if grant.spent(&collected.1) {
            let (_, scan) = pending_typed_operation_instance(runtime, runtime.typed_continuation_cursor.get())?;
            return Ok((driven, scan));
        }
    }
}
/// 🧵️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (design-abi.md §4): erased `AsyncTask` resolution
/// input for `plugin_resume_task` — mirrors `⚛️reactor`'s own (private) `TaskResumeOutcome`
/// minus its `Fault` case (a task that itself resolved `Err` never reaches `plugin_runtime` at
/// all — `⚛️reactor::drain_task_resumes` frames that straight to the shell). Kept as a SEPARATE
/// type, not a shared one, so the dependency direction stays what it already is everywhere else
/// in this file: `plugin_runtime` never imports `reactor`; `reactor` imports `plugin_runtime`.
pub enum TaskResumeInput {
    Command(Vec<u8>),
    Emit { artifact_ops: Vec<u8>, config_ops: Vec<u8>, draft_ops: Vec<u8> },
}
/// 🧵️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (design-abi.md §4): resumes ONE `AsyncTask`
/// follow-up against `instance_id`'s live `dyn PluginApp` — `Command` is QUEUED through
/// `PluginApp::queue_task_resume_command`: the instance delivers it through the SAME APPLYING
/// typed-command path a fresh command uses, against CURRENT state (Elm's Msg-from-Cmd), one funded
/// unit per publication turn, so this call answers no frames of its own and its receipt follows
/// through `PluginApp::take_task_resume_outcome` on the continuation path. `Emit` goes through
/// `PluginApp::resume_task_emit` (decode + `dispatch_emit` directly, no re-entry into `handle`)
/// and frames the result EXACTLY like `AppCommand::PureCommand` does (`AppFrame::Emit`, carrying the
/// SAME `take_last_emit_wire()` triple `dispatch_emit` always captures) rather than
/// `AppFrame::Invocation` — a task follow-up is a guest-applied store-authority mutation, not a
/// live client's reply; `in_reply_to: 0` marks it unsolicited (no seq is awaiting it). An
/// app-level `Err` becomes an `Error` frame, exactly like every other dispatch path in this
/// module — this function itself never fails. Returns the SAME `(frames, effects, events)`
/// shape `PluginExchangeOutput` carries so the caller (`⚛️reactor::drain_task_resumes`) feeds
/// `frames` through the SAME `route_app_frame` a live turn's command frames go through.
///
/// 🌉️ Rewritten from a `.map(protocol::encode_app_frame).collect()` into an explicit loop
/// (sync — `Iterator::map` cannot take an async closure, and `encode_app_frame` is genuinely async).
pub async fn plugin_resume_task<PA: PluginApp>(runtime: &PluginRuntime<PA>, instance_id: u32, meta: &ActionMeta, input: TaskResumeInput, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> PluginExchangeOutput {
    let mut frames: Vec<protocol::AppFrame> = Vec::new();
    let mut effect_bytes: Vec<Vec<u8>> = Vec::new();
    let mut event_bytes: Vec<Vec<u8>> = Vec::new();
    let dispatched = match input {
        TaskResumeInput::Command(bytes) => {
            with_instances_mut(runtime, |list| {
                let mut instance = find_instance(list, instance_id)?;
                instance.app.queue_task_resume_command(bytes, meta).map(|()| None)
            })
            .await
        }
        TaskResumeInput::Emit { artifact_ops, config_ops, draft_ops } => {
            with_instances_mut(runtime, |list| {
                let mut instance = find_instance(list, instance_id)?;
                ::semio_framework_async::poll::resolve_ready(instance.app.resume_task_emit(artifact_ops, config_ops, draft_ops, meta, identity, cx)).map(Some)
            })
            .await
        }
    };
    match dispatched {
        Ok(None) => {}
        Ok(Some(result)) => {
            let emit_wire = with_instances_mut(runtime, |list| {
                let mut instance = find_instance(list, instance_id)?;
                Ok(::semio_framework_async::poll::resolve_ready(instance.app.take_last_emit_wire()).unwrap_or_default())
            })
            .await
            .unwrap_or_default();
            let EmitWire { document: document_ops, config: config_ops, draft: draft_ops, children: child_ops } = emit_wire;
            frames.push(protocol::AppFrame::Emit { in_reply_to: 0, document_ops, config_ops, draft_ops, output: encode_wire_serialized(&result.output), diagnostics: encode_wire_serialized(&result.diagnostics), child_ops });
            push_invocation_side_frames(&mut effect_bytes, &mut event_bytes, &result).await;
        }
        Err(fault) => push_app_fault(&mut frames, None, fault).await,
    }
    let mut frame_bytes = Vec::with_capacity(frames.len());
    for frame in frames.iter() {
        frame_bytes.push(protocol::encode_app_frame(frame).await);
    }
    PluginExchangeOutput {
        original_receiving: None,
        constructor_receipt: None,
        preparation_receipt: None,
        retirement_receipt: None,
        history_command_receipt: None,
        tool_run_receipt: None,
        frames: frame_bytes,
        effects: effect_bytes,
        events: event_bytes,
        command_terminal_fault: None,
        presence_pending: None,
        presence_terminal: None,
        presence_terminal_fault: None,
        typed_operation_pages: 0,
    }
}
/// 🔁️ Dispatches one extension invocation's OUTCOME back into the instance that asked for it —
/// `⚛️reactor`'s `Event::Completed` continuation branch is this function's only caller. `action`
/// is the `response_action` the app declared on its `Emit::extension_invocations` entry and is
/// routed through the SAME owner-qualified `PluginApp::handle_command` path a live client's
/// command frame takes (kind discipline, tool proofs, the command log and undo grouping all
/// apply unchanged) — there is no second dispatch path to keep in sync. The address is
/// reconstructed rather than carried: `plugin_id` from the loaded program, `app_id` from the
/// live instance itself, so an app can never name a foreign owner through a response action.
/// Frames the result EXACTLY like `plugin_resume_task` (`AppFrame::Emit`/`Error`, `in_reply_to:
/// 0`): a continuation is guest-applied, unsolicited by any client `seq`.
///
/// 🪟️ A continuation carries the instance's LAST HOST VIEW, exactly like `pending_effects`
/// does. A response action is a window-addressed route whenever the request it answers was one
/// — `reactor::extension_response_args` echoes the request's own `windowId`/`windowKindId` back
/// onto it — and `ArtifactApp::retained_window_transient_target` validates that address against
/// the trusted roster. Dispatching it with no view made every `flowEvalResolve` fault
/// `targeted window transient capture requires an exact ViewModel roster`, so no extension
/// answer ever folded back and the preview never converged
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
pub async fn plugin_dispatch_response_action<PA: PluginApp>(runtime: &PluginRuntime<PA>, instance_id: u32, action: &str, args: &mut Option<DslValue>, original_fault: &mut Option<Fault>, source:&mut OriginalResponseActionSource, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> Result<Option<PluginExchangeOutput>,semio_framework_job::OriginalTurnFailure> {
    let mut frames: Vec<protocol::AppFrame> = Vec::new();
    let mut effect_bytes: Vec<Vec<u8>> = Vec::new();
    let mut event_bytes: Vec<Vec<u8>> = Vec::new();
    if !source.advance(runtime,cx).await?{return Ok(None)}
    let dispatched = with_instances_turn_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        ::semio_framework_async::poll::resolve_ready(instance.app.handle_response_action(action,args,original_fault,&mut source.metadata,identity,cx))
    })
    .await;
    match dispatched {
        Ok(None)=>return Ok(None),
        Ok(Some(result)) => {
            let emit_wire = with_instances_mut(runtime, |list| {
                let mut instance = find_instance(list, instance_id)?;
                Ok(::semio_framework_async::poll::resolve_ready(instance.app.take_last_emit_wire()).unwrap_or_default())
            })
            .await
            .unwrap_or_default();
            let EmitWire { document: document_ops, config: config_ops, draft: draft_ops, children: child_ops } = emit_wire;
            frames.push(protocol::AppFrame::Emit { in_reply_to: 0, document_ops, config_ops, draft_ops, output: encode_wire_serialized(&result.output), diagnostics: encode_wire_serialized(&result.diagnostics), child_ops });
            push_invocation_side_frames(&mut effect_bytes, &mut event_bytes, &result).await;
        }
        Err(failure) => return Err(failure),
    }
    let mut frame_bytes = Vec::with_capacity(frames.len());
    for frame in frames.iter() {
        frame_bytes.push(protocol::encode_app_frame(frame).await);
    }
    Ok(Some(PluginExchangeOutput {
        original_receiving: None,
        constructor_receipt: None,
        preparation_receipt: None,
        retirement_receipt: None,
        history_command_receipt: None,
        tool_run_receipt: None,
        frames: frame_bytes,
        effects: effect_bytes,
        events: event_bytes,
        command_terminal_fault: None,
        presence_pending: None,
        presence_terminal: None,
        presence_terminal_fault: None,
        typed_operation_pages: 0,
    }))
}
/// 🕰️ Host-driven completion for one framework-reserved spawn-job: the job's output joins the app's
/// reserved-commit queue and one typed-operation continuation unit runs at once. A commit that
/// needs more units (composed children, revert walks) stays runnable and the reactor's
/// continuation finishes it on this and later turns. A job the app never admitted is a no-op so
/// fill and other isolated jobs keep their existing JobCompleted path.
pub async fn plugin_complete_reserved_spawned_job<PA: PluginApp>(runtime: &PluginRuntime<PA>, instance_id: u32, job: u64, output: Result<Vec<u8>, Fault>, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<PluginExchangeOutput,semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
    let admitted = with_instances_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        instance.app.admit_reserved_spawned_job(job, output)
    })
    .await;
    match admitted {
        Ok(false) => Ok(PluginExchangeOutput::default()),
        Ok(true) => {
            with_instances_original_mut(runtime, |list| {
                let mut instance = find_instance(list, instance_id)?;
                let cell=instance.cell;let mut pages=match cell.result_pages.try_lock(){Ok(pages)=>pages,Err(std::sync::TryLockError::WouldBlock)=>return Ok(PluginExchangeOutput::default()),Err(std::sync::TryLockError::Poisoned(_))=>return Err(plugin_internal_fault("original result receiving authority is poisoned").into())};
                advance_typed_operation_output(&mut instance.app, instance_id, &mut pages, identity,cx)
            })
            .await
        }
        Err(fault) => {
            let mut frames = Vec::new();
            ::semio_framework_async::poll::resolve_ready(push_app_fault(&mut frames, None, fault));
            let mut refused = PluginExchangeOutput::default();
            for frame in &frames {
                refused.frames.push(::semio_framework_async::poll::resolve_ready(protocol::encode_app_frame(frame)));
            }
            Ok(refused)
        }
    }
}
/// 🎯️ Dispatches ONE `UiIntent` of `instance_id` through `PluginApp::handle_intent_frame`, the only intent path: it resolves a typed `Command` and routes it through the shared `dispatch_typed_command_inner`. The retained `OriginalIntentActionSource` lets a yielding turn resume next poll; the caller revision-guards the intent. The reply is the next `UiPatch` revision bump of the caller's own `dirty_render` pass.
pub async fn plugin_dispatch_intent<PA:PluginApp>(runtime:&PluginRuntime<PA>,instance_id:u32,intent:&mut ui_contract::UiIntent,source:&mut OriginalIntentActionSource,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<PluginExchangeOutput>,semio_framework_job::OriginalTurnFailure>{
    if !source.advance(runtime,intent,cx).await?{return Ok(None)}
    let dispatched=with_instances_turn_mut(runtime,|list|{let mut instance=find_instance(list,instance_id)?;let origin=source.origin;let(args,fault,meta)=source.command_inputs()?;::semio_framework_async::poll::resolve_ready(instance.app.handle_intent_frame(intent,args,fault,meta,origin,identity,cx))}).await?;
    let Some(result)=dispatched else{return Ok(None)};
    let emit_wire=with_instances_mut(runtime,|list|{let mut instance=find_instance(list,instance_id)?;Ok(::semio_framework_async::poll::resolve_ready(instance.app.take_last_emit_wire()).unwrap_or_default())}).await?;
    let EmitWire{document:document_ops,config:config_ops,draft:draft_ops,children:child_ops}=emit_wire;
    let origin = source.origin.filter(|_| {
        result.inverse_group.invocation_id.0.starts_with("operation:")
            && result.mutations.is_empty()
            && document_ops.is_empty() && config_ops.is_empty() && draft_ops.is_empty() && child_ops.is_empty()
    });
    let frame = match origin {
        Some(origin) => protocol::AppFrame::Invocation {
            in_reply_to: origin.action_sequence,
            output: encode_wire_serialized(&result.output),
            diagnostics: encode_wire_serialized(&result.diagnostics),
            ui_scope: encode_wire_serialized(&result.ui_scope),
            history_patch: encode_wire_serialized(&result.history_patch),
            messages: Vec::new(),
            mutations: encode_wire_serialized(&result.mutations),
            inverse_group: encode_wire_serialized(&result.inverse_group),
        },
        None => protocol::AppFrame::Emit {
            in_reply_to: 0, document_ops, config_ops, draft_ops,
            output: encode_wire_serialized(&result.output),
            diagnostics: encode_wire_serialized(&result.diagnostics),
            child_ops,
        },
    };
    let mut output=PluginExchangeOutput::default();
    output.frames.push(protocol::encode_app_frame(&frame).await);
    push_invocation_side_frames(&mut output.effects,&mut output.events,&result).await;
    Ok(Some(output))
}
/// 👥️ Reserves and publishes a first presence page under the same exact instance borrow.
pub fn plugin_admit_presence_page<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    incoming: &mut Option<(semio_framework::kernel::CommandPageCursor, semio_framework::kernel::FixedCommandPage)>,
    now_ms: i64,
) -> Result<u64, Fault> {
    let (cursor, _) = incoming.as_ref().ok_or_else(|| plugin_internal_fault("presence input page is absent"))?;
    let instances = runtime.instances.try_borrow_mut().map_err(|_| plugin_internal_fault("runtime instance authority is busy"))?;
    let mut instance = find_instance(&instances, cursor.instance)?;
    let admission = instance.app.reserve_presence_ingress(cursor.seq)?;
    let (cursor, page) = incoming.take().expect("reservation preserves the caller page");
    let own_color = (cursor.metadata & 0x100 != 0).then_some((cursor.metadata & 0xff) as u8);
    let generation = admission.generation();
    match protocol::PresenceCommandCursor::admit_page(admission.sequence(), own_color, cursor.item_count, page) {
        Ok(command) => instance.app.admit_presence_ingress(admission, command, now_ms),
        Err((error, rejected)) => instance.app.reject_presence_ingress(admission, rejected, error.into_fault()),
    }
    Ok(generation)
}
#[expect(clippy::result_large_err, reason = "Refusal returns the original fixed-capacity input so its caller can retry or retire that exact owner without an extra allocation.")]
pub fn plugin_push_reserved_presence_page<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    generation: u64,
    page_index: u32,
    page: semio_framework::kernel::FixedCommandPage,
) -> Result<(), (Fault, semio_framework::kernel::FixedCommandPage)> {
    let instances = match runtime.instances.try_borrow_mut() {
        Ok(instances) => instances,
        Err(_) => return Err((plugin_internal_fault("runtime instance authority is busy"), page)),
    };
    let mut instance = match find_instance(&instances, instance_id) {
        Ok(instance) => instance,
        Err(fault) => return Err((fault, page)),
    };
    instance.app.push_presence_ingress(generation, page_index, page)
}
/// 🔀️ The single bidirectional entry point behind WIT `exchange` (see `📜️wit/📜️world.wit`'s
/// `interface plugin` doc) — decodes each `protocol::AppCommand` in `commands`, dispatches it
/// against `instance_id`, and returns every produced `protocol::AppFrame`/effect/event.
///
/// 🚧️ Wave 1 scope — documented here rather than silently: `AppCommand::CommandText` is stubbed
/// (`Error{code:"unsupported"}`, a later wave wires real headless op-text scripts);
/// `AppCommand::ArtifactCommand` only accepts the six history verbs (`DOCUMENT_COMMAND_ACTION_IDS`),
/// mapped onto the existing magic action-name interception rather than a real typed
/// `store::os_store::store_schema::ArtifactCommand` wire codec; the unsolicited outbox (backbone-driven
/// `AppFrame::DocumentChanged`, a persistent per-instance frame queue surviving across calls) is
/// NOT implemented — only `pending_effects` is drained, once, at the end of the batch, whenever a
/// dispatched command mutated the document, mirroring exactly where `plugin_refresh_ui` already
/// calls it.
///
/// 🧬️ Channel v12 (A4) retired `AppCommand::{Hello, RefreshUi, AttachBackbone, DetachBackbone,
/// Bye}` — lifecycle is now `Event::InstanceOpen`/`InstanceClose` at the reactor level, surface
/// rendering is driven by `surface-visible`/`hidden` instead of `RefreshUi` probes, and the
/// backbone attach/detach commands are gone with no replacement command in this wave. Those arms
/// are deleted here rather than adapted (design-abi.md §4).
pub async fn plugin_acknowledge_typed_operation_result<PA: PluginApp>(runtime: &PluginRuntime<PA>, token: TypedOperationResultToken) -> Result<bool, Fault> {
    with_instances_mut(runtime, |list| {
        let mut instance = find_instance(list, token.receiver)?;
        instance.app.acknowledge_typed_operation_result(token)
    })
    .await
}
/// 🪟️ Enqueues the exact selection page acknowledgement on its owning app.
pub async fn plugin_enqueue_selection_ack<PA:PluginApp>(runtime:&PluginRuntime<PA>,token:TypedOperationResultToken,birth:u64,origin:semio_framework::kernel::MountedUiActionOrigin,request_id:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{
 with_instances_turn_mut(runtime,|list|{let mut instance=find_instance(list,token.receiver)?;instance.app.enqueue_selection_ack_request(token,birth,origin,request_id,cx)}).await
}
/// 🔎️ Observes the same exact selection ACK after page retirement.
pub async fn plugin_selection_ack_settled<PA:PluginApp>(runtime:&PluginRuntime<PA>,token:TypedOperationResultToken,birth:u64,origin:semio_framework::kernel::MountedUiActionOrigin,request_id:u64)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{
 with_instances_turn_mut(runtime,|list|{let mut instance=find_instance(list,token.receiver)?;Ok(instance.app.selection_ack_receipt_settled(token,birth,origin,request_id))}).await
}
/// ♻️ Returns the matching selection ACK receipt to its operation.
pub async fn plugin_release_selection_ack<PA:PluginApp>(runtime:&PluginRuntime<PA>,token:TypedOperationResultToken,birth:u64,origin:semio_framework::kernel::MountedUiActionOrigin,request_id:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
 with_instances_turn_mut(runtime,|list|{let mut instance=find_instance(list,token.receiver)?;instance.app.release_selection_ack(token,birth,origin,request_id,cx)}).await
}
/// 📥️ Enqueues the exact witness page acknowledgement on its owning app.
pub async fn plugin_enqueue_witness_ack<PA:PluginApp>(runtime:&PluginRuntime<PA>,token:TypedOperationResultToken,birth:u64,request_id:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{
 with_instances_turn_mut(runtime,|list|{let mut instance=find_instance(list,token.receiver)?;instance.app.enqueue_witness_ack_request(token,birth,request_id,cx)}).await
}
/// 🔎️ Observes the exact witness acknowledgement receipt.
pub async fn plugin_witness_ack_settled<PA:PluginApp>(runtime:&PluginRuntime<PA>,token:TypedOperationResultToken,birth:u64,request_id:u64)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{
 with_instances_turn_mut(runtime,|list|{let mut instance=find_instance(list,token.receiver)?;Ok(instance.app.witness_ack_receipt_settled(token,birth,request_id))}).await
}
/// 📤️ Releases the exact acknowledged witness page on its owner.
pub async fn plugin_enqueue_witness_ack_release<PA:PluginApp>(runtime:&PluginRuntime<PA>,token:TypedOperationResultToken,birth:u64,request_id:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
 with_instances_turn_mut(runtime,|list|{let mut instance=find_instance(list,token.receiver)?;instance.app.enqueue_witness_ack_release(token,birth,request_id,cx)}).await
}
/// 🛑️ Enqueues witness abandonment on the exact owning app.
pub async fn plugin_request_witness_abandon<PA:PluginApp>(runtime:&PluginRuntime<PA>,receiver:u32,operation:u64,generation:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
 with_instances_turn_mut(runtime,|list|{let mut instance=find_instance(list,receiver)?;instance.app.request_witness_abandon(receiver,operation,generation,cx)}).await
}
/// 🏁️ Reads the witness abandonment receipt without consuming it.
pub async fn plugin_witness_abandon_ready<PA:PluginApp>(runtime:&PluginRuntime<PA>,receiver:u32,operation:u64,generation:u64)->Result<Option<bool>,semio_framework_job::OriginalTurnFailure>{
 with_instances_turn_mut(runtime,|list|{let mut instance=find_instance(list,receiver)?;Ok(instance.app.witness_abandon_ready(receiver,operation,generation))}).await
}
/// ✅️ Acknowledges the exact terminal witness abandonment receipt.
pub async fn plugin_acknowledge_witness_abandon<PA:PluginApp>(runtime:&PluginRuntime<PA>,receiver:u32,operation:u64,generation:u64,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
 with_instances_turn_mut(runtime,|list|{let mut instance=find_instance(list,receiver)?;instance.app.acknowledge_witness_abandon(receiver,operation,generation,cx)}).await
}
pub use semio_plugin_runtime_ops_wire::drive_self_waking_ready;
#[doc(hidden)]
pub fn media_export_handle_from_wire(handle: protocol::MediaExportHandleWire) -> ArtifactMediaExportHandle {
    ArtifactMediaExportHandle {
        app_instance_id: handle.app_instance_id,
        parent_document_id: handle.parent_document_id,
        operation_id: semio_framework_job::OperationId(handle.operation_id),
        base_revision: semio_framework_job::RevisionId(handle.base_revision),
        generation: semio_framework_job::Generation(handle.generation),
    }
}
#[doc(hidden)]
pub fn media_export_handle_into_wire(handle:ArtifactMediaExportHandle)->protocol::MediaExportHandleWire{protocol::MediaExportHandleWire{app_instance_id:handle.app_instance_id,parent_document_id:handle.parent_document_id,operation_id:handle.operation_id.0,base_revision:handle.base_revision.0,generation:handle.generation.0}}

#[cfg(test)]
mod slice_deadline_laws {
    use super::{TypedOperationGrant, TYPED_OPERATION_SLICE_MS};
    #[test]
    fn a_silent_typed_operation_run_is_bounded_by_the_scaled_slice_and_never_by_the_whole_turn() {
        let slice = TYPED_OPERATION_SLICE_MS * 1_000;
        assert_eq!(TypedOperationGrant::slice_deadline_us(Some(1_000), 5_000_000), 1_000 + 4_999_000 / 16);
        assert_eq!(TypedOperationGrant::slice_deadline_us(Some(1_000), 20_000), 1_000 + slice);
        assert_eq!(TypedOperationGrant::slice_deadline_us(Some(4_999_000), 5_000_000), 5_000_000);
        assert_eq!(TypedOperationGrant::slice_deadline_us(None, 5_000_000), 5_000_000);
        assert_eq!(TypedOperationGrant::slice_deadline_us(Some(u64::MAX), 7), 7);
    }

    thread_local! { static NOW_US: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; static READS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }
    fn counted_now_us() -> Option<u64> { READS.with(|reads| reads.set(reads.get() + 1)); Some(NOW_US.with(std::cell::Cell::get)) }

    fn drive(unit_cost_us: u64, units: u32, deadline_us: u64) -> (u64, u64, u32) {
        NOW_US.with(|now| now.set(1_000_000));
        READS.with(|reads| reads.set(0));
        let grant = TypedOperationGrant { units, max_frames: usize::MAX, max_effects: usize::MAX, deadline_us: Some(deadline_us), clock: counted_now_us };
        let mut stride = semio_framework_job::ClockStride::new().recalibrating();
        let mut driven = 0;
        while driven < grant.units {
            if driven > 0 && grant.expired(&mut stride) { break }
            NOW_US.with(|now| now.set(now.get() + unit_cost_us));
            driven += 1;
        }
        (READS.with(std::cell::Cell::get), NOW_US.with(std::cell::Cell::get), driven)
    }

    #[test]
    fn a_full_typed_operation_turn_reads_the_clock_a_bounded_number_of_times() {
        let (reads, _, driven) = drive(40, super::TYPED_OPERATION_UNITS_PER_TURN, u64::MAX);
        assert_eq!(driven, super::TYPED_OPERATION_UNITS_PER_TURN);
        assert!(reads <= 255 / 4, "{reads} clock reads for 255 expiry checks");
    }

    #[test]
    fn a_typed_operation_slice_reads_once_per_stride_and_overshoots_its_deadline_by_at_most_one_interval() {
        let unit_cost_us = 40;
        let deadline_us = 1_000_000 + 8_000;
        let (reads, stopped_at_us, driven) = drive(unit_cost_us, super::TYPED_OPERATION_UNITS_PER_TURN, deadline_us);
        assert!(driven < super::TYPED_OPERATION_UNITS_PER_TURN, "the slice deadline stops the turn");
        assert!(reads <= u64::from(driven) / 4, "{reads} clock reads for {driven} units");
        assert!(stopped_at_us >= deadline_us);
        assert!(stopped_at_us - deadline_us <= semio_framework_job::ClockStride::TARGET_READ_INTERVAL_US + unit_cost_us, "overshot by {} µs", stopped_at_us - deadline_us);
    }

    #[test]
    fn a_typed_operation_slice_without_a_clock_is_expired() {
        fn lost() -> Option<u64> { None }
        let grant = TypedOperationGrant { units: 1, max_frames: 1, max_effects: 1, deadline_us: Some(1), clock: lost };
        assert!(grant.expired(&mut semio_framework_job::ClockStride::new()));
        assert!(!TypedOperationGrant { deadline_us: None, ..grant }.expired(&mut semio_framework_job::ClockStride::new()));
    }
}
