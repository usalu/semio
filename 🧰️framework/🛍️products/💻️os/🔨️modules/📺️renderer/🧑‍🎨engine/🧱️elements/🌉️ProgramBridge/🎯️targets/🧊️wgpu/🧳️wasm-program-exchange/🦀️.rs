//! 🧳️ Wasm program exchange: the document load cancellation constant and the native `wasm_program_exchange` module that hosts wasm C-ABI programs, with its save and handle doors. The program bridge mounts it.
#[cfg(not(target_arch = "wasm32"))]
use semio_framework::kernel::extension_routing::ExtensionAnswer;

extern crate semio_os_kernel as protocol;
#[cfg(not(target_arch = "wasm32"))]
extern crate semio_os_kernel as store;
#[cfg(not(target_arch = "wasm32"))]
use semio_framework::kernel::Effect;
#[cfg(not(target_arch = "wasm32"))]
use semio_framework::{PluginManifest, ViewModel};
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_contracts::ProgramFault;
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_kernel_pool::{serve_guest_blob, KernelClient};
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_kernel_protocol::{ExchangeOutcome, MountedProductReplayAdmission};
#[cfg(not(target_arch = "wasm32"))]
use semio_ui_declaration::layout::{WindowEngagement, WindowMeasure};
#[cfg(not(target_arch = "wasm32"))]
use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use ui_contract::{SurfaceId, UiDocumentLease, UI_DOCUMENT_LEASE_SLOTS, UI_DOCUMENT_NODES, UI_DOCUMENT_PATCH_OPS};

/// 👥️ The ephemeral state a program instance's guest last published on a command turn: the app-owned presence pack (absent while the guest never published one), its declared-broadcast selection and hover, and its tool run summary.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProgramEphemeralSnapshot {
    pub presence: Option<Vec<u8>>,
    pub interaction: Option<protocol::PresenceInteraction>,
    pub tool_run: Option<protocol::PresenceToolRun>,
    pub history_edit: Option<protocol::PresenceHistoryEdit>,
}

/// ⏹️ The refusal of a whole-document load the guest cancelled (a person's Cancel in the history body): the previous document
/// stayed.
#[cfg(not(target_arch = "wasm32"))]
const DOCUMENT_LOAD_CANCELLED: &str = "document.load-cancelled: the load was cancelled; the previous document is unchanged";

#[cfg(not(target_arch = "wasm32"))]
#[path = "💾️save/🦀️.rs"]
pub mod native_save;

#[cfg(not(target_arch = "wasm32"))]
#[path = "🎛️handle-doors/🦀️.rs"]
pub mod native_handle_doors;

#[cfg(not(target_arch = "wasm32"))]
#[path = "🎫️transaction.rs"]
pub mod native_transaction;

#[cfg(not(target_arch = "wasm32"))]
#[path = "🧾️settlements/🦀️.rs"]
pub mod native_settlements;

#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-request-pack.rs"]
mod staged_request_pack;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_request_pack::{begin_staged_request_pack, NativeStagedSeed, NativeStagedSeedCursor, StagedRequestPack};

#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-request-handoff.rs"]
mod staged_request_handoff;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_request_handoff::{NativeStagedHandoff, NativeStagedSeedHandoff, NativeStagedSeedWire, NativeStagedWire};

#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-request-owner.rs"]
mod staged_request_owner;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_request_owner::NativeStagedRequestOwner;
#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-seed-owner.rs"]
mod staged_seed_owner;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_seed_owner::NativeStagedSeedRequestOwner;

#[cfg(not(target_arch = "wasm32"))]
pub mod wasm_program_exchange {
    use super::*;
    use semio_framework_value::DslValue;
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
    use protocol::{AppCommand, AppFrame};
    use semio_framework::kernel::{AppEvent, Effect, Event, InvocationId, InvocationResult, MessageEndpoint, PluginInstanceId, UndoGroup};
    use std::sync::atomic::{AtomicU64, Ordering};
    use store::pack_rt;

    static SEQ: AtomicU64 = AtomicU64::new(1);
    pub(super) fn next_seq() -> u64 {
        SEQ.fetch_add(1, Ordering::Relaxed)
    }

    pub(super) fn encode_wire<T: ToValue>(value: &T) -> Vec<u8> {
        pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(value))
    }

    pub(super) fn decode_wire<T: FromValue>(bytes: &[u8]) -> Result<T, String> {
        let value = pack_rt::decode_wire_value(bytes).map_err(|error| error.to_string())?;
        semio_framework_value::FromValue::from_value(value).map_err(|error| error.to_string())
    }

    fn app_frame_fault_summary(fault: &[u8]) -> String {
        let decoded = pack_rt::decode_wire_value(fault).ok().and_then(|value| <semio_framework::Fault as semio_framework_value::FromValue>::from_value(value).ok());
        match decoded {
            Some(fault) => format!("{}: {}", fault.code.0, fault.message),
            None => String::from_utf8_lossy(fault).into_owned(),
        }
    }

    /// 🧾 Formats an `AppFrame::Error`'s trailing `report` (a packed `protocol::DispatchReport`,
    /// present whenever `fault.code == "app.command.rejected"` — contract-freeze.md §C8/C9) into a short
    /// `code: message [target]` list, mirroring `framework/products/os/modules/run/component.rs`'s
    /// own `dispatch_report_summary`. Empty for a pre-CHANNEL_VERSION-11 peer or a rejection whose
    /// report genuinely carries no messages.
    fn dispatch_report_summary(report: &[u8]) -> String {
        if report.is_empty() {
            return String::new();
        }
        let Ok(value) = pack_rt::decode_wire_value(report) else { return String::new() };
        let Ok(decoded) = <protocol::DispatchReport as semio_framework_value::FromValue>::from_value(value) else { return String::new() };
        decoded
            .messages
            .iter()
            .map(|message| if message.target.is_empty() { format!("{}: {}", message.code.0, message.message) } else { format!("{}: {} [{}]", message.code.0, message.message, message.target.join("/")) })
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// 🧯️ An `AppFrame::Error` as a [`ProgramFault`]: the decoded guest fault beside its full message.
    fn app_frame_program_fault(fault: &[u8], report: &[u8]) -> ProgramFault {
        let decoded = pack_rt::decode_wire_value(fault).ok().and_then(|value| <semio_framework::Fault as semio_framework_value::FromValue>::from_value(value).ok());
        ProgramFault { fault: decoded, text: app_frame_error_message(fault, report), frame: None,#[cfg(not(target_arch = "wasm32"))] kernel:None,#[cfg(not(target_arch = "wasm32"))] actor_call:None,#[cfg(not(target_arch = "wasm32"))] create_app_source:None }
    }

    /// 🧾 An `AppFrame::Error`'s full message: the generic fault summary, plus — whenever `report`
    /// carries real `mutation.*` messages — `` — code: text [target]; ...`` appended.
    pub(super) fn app_frame_error_message(fault: &[u8], report: &[u8]) -> String {
        let mut message = app_frame_fault_summary(fault);
        let summary = dispatch_report_summary(report);
        if !summary.is_empty() {
            message.push_str(&format!(" — {summary}"));
        }
        message
    }

    /// 🎠️ H3-wgpu-native — the old synchronous `WasmPluginRuntime::exchange(instance, cmds) ->
    /// Vec<AppFrame>` in-process call, replaced by a real off-thread round-trip: each `AppCommand`
    /// becomes a retained host command owner whose fixed pages are lowered one at a time through the
    /// reactor's dedicated command-page argument. `AppFrame`s the guest sends back travel as `Effect::SendMessage{
    /// target: Shell{instance}, payload: pack(AppFrame)}` and are already unpacked by
    /// `KernelClient::exchange_commands` — this fn is now a thin awaiting wrapper, not a decoder.
    pub(super) async fn exchange(client: &KernelClient, instance_id: u32, commands: Vec<AppCommand>) -> Result<ExchangeOutcome, ProgramFault> {
        let mut outcome = client.exchange_commands(instance_id, commands).await?;
        settle_guest_blobs(client, instance_id, &mut outcome).await?;
        native_settlements::observe(instance_id, &outcome.typed_results);
        observe_ephemeral(instance_id, &outcome.frames).await;
        Ok(outcome)
    }

    /// 🫙️ The native half of the guest's `blob-write` and `blob-load`: each request of a turn is served from the content
    /// store and completed on the same instance, one completion per kernel request, whose frames and remaining effects join
    /// the turn's, until none is left. Every door that hands a guest an event settles its turn here.
    async fn settle_guest_blobs(client: &KernelClient, instance_id: u32, outcome: &mut ExchangeOutcome) -> Result<(), ProgramFault> {
        let mut owed = std::collections::VecDeque::new();
        loop {
            outcome.effects.retain(|effect| match serve_guest_blob(effect) {
                Some(completion) => {
                    owed.push_back(completion);
                    false
                }
                None => true,
            });
            let Some(completion) = owed.pop_front() else { return Ok(()) };
            let next = client.exchange_events(instance_id, vec![completion]).await?;
            outcome.absorb(next).map_err(ProgramFault::from)?;
        }
    }

    /// 🔍️ Sends a pure preview to the mounted instance and retains the complete typed turn.
    pub async fn preview_command(client: &KernelClient, instance_id: u32, request: &semio_framework::kernel::PureCommandRequest) -> Result<(u64, ExchangeOutcome), ProgramFault> {
        let command = encode_wire(request);
        gateway_exchange(client, instance_id, |seq| AppCommand::PureCommand { seq, command, head: Vec::new() }).await
    }

    /// 📮️ Sends one gateway command and returns its sequence with the complete typed turn.
    pub async fn gateway_exchange(client: &KernelClient, instance_id: u32, command: impl FnOnce(u64) -> AppCommand) -> Result<(u64, ExchangeOutcome), ProgramFault> {
        let seq = next_seq();
        Ok((seq, exchange(client, instance_id, vec![command(seq)]).await?))
    }

    /// 👥️ The latest `AppFrame::Ephemeral` every native guest instance published, by instance.
    fn ephemeral_snapshots() -> &'static std::sync::Mutex<std::collections::BTreeMap<u32, ProgramEphemeralSnapshot>> {
        static SNAPSHOTS: std::sync::OnceLock<std::sync::Mutex<std::collections::BTreeMap<u32, ProgramEphemeralSnapshot>>> = std::sync::OnceLock::new();
        SNAPSHOTS.get_or_init(Default::default)
    }

    /// 👥️ Keeps the last `AppFrame::Ephemeral` of one command turn (contract-freeze §C7.6: the guest appends
    /// one to every command batch it answers), decoded: its interaction and tool run cross the presence wire
    /// typed, its presence pack verbatim.
    pub async fn observe_ephemeral(instance_id: u32, frames: &[AppFrame]) {
        let Some(AppFrame::Ephemeral { presence, presence_generation, interaction, tool_run, history_edit, .. }) = frames.iter().rev().find(|frame| matches!(frame, AppFrame::Ephemeral { .. })) else { return };
        let interaction = if interaction.is_empty() { None } else { protocol::decode_presence_interaction(interaction, &mut 0).await.ok() };
        let tool_run = if tool_run.is_empty() { None } else { protocol::decode_presence_tool_run(tool_run).ok() };
        let history_edit = if history_edit.is_empty() { None } else { protocol::decode_presence_history_edit(history_edit).ok() };
        let snapshot = ProgramEphemeralSnapshot { presence: (*presence_generation > 0).then(|| presence.clone()), interaction, tool_run, history_edit };
        ephemeral_snapshots().lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(instance_id, snapshot);
    }

    /// 👥️ The last ephemeral state one instance's guest published, if it published any.
    pub fn ephemeral_snapshot(instance_id: u32) -> Option<ProgramEphemeralSnapshot> {
        ephemeral_snapshots().lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&instance_id).cloned()
    }

    /// 🪦 Forgets a destroyed instance's ephemeral state.
    pub fn forget_ephemeral_snapshot(instance_id: u32) {
        ephemeral_snapshots().lock().unwrap_or_else(std::sync::PoisonError::into_inner).remove(&instance_id);
    }

    pub(super) fn expect_done(frames: &[AppFrame], seq: u64) -> Result<(), ProgramFault> {
        if let Some(AppFrame::Error { fault, report, .. }) = frames.iter().find(|frame| matches!(frame, AppFrame::Error { in_reply_to: Some(reply), .. } if *reply == seq)) {
            return Err((app_frame_error_message(fault, report)).into());
        }
        if frames.iter().any(|frame| matches!(frame, AppFrame::Done { in_reply_to } if *in_reply_to == seq)) {
            return Ok(());
        }
        Err((format!("plugin sent no Done for seq {seq}")).into())
    }

    /// 🎠️ H3-wgpu-native — `📓️design-abi.md` §2: `AppFrame::Effects`/`AppFrame::Events` no longer
    /// exist (channel v12). Effects now travel as real `kernel::Effect` values directly on
    /// `TurnResult.effects` (`ExchangeOutcome::effects`, already separated from the `AppFrame`s by
    /// the kernel thread); events have no ABI counterpart yet at this layer (`AppEvent` was the
    /// OLD-protocol "requested_effects"-adjacent event list a `Command`/`Action` invocation could
    /// also emit — no `kernel::Event` variant carries it back to this exchange today, so
    /// `invocation_from_frames` reports an empty list, a real but honestly-flagged gap rather than a
    /// silent guess).
    ///
    /// 🕹️ The `in_reply_to` a frame carries when it answers NO command sequence. `AppChannelClient`
    /// mints sequences from 1, so a guest that publishes `0` is naming a JOB rather than a caller —
    /// which is exactly how a framework-reserved interaction verb's real answer travels
    /// (`plugin_complete_reserved_spawned_job`, `💻️os/🔨️modules/🔌️plugin/🦀️.rs`). See
    /// `🧫️fixtures/🕹️reserved-verb-answer/🔣️.json`.
    const UNCORRELATED_REPLY_SEQUENCE: u64 = 0;

    /// 🕹️ The ONE fold this target's dispatch answers with — the correlated admission AND every
    /// settled answer that names no caller, per field, in frame order.
    ///
    /// ⚖️ `interactionSelect`/`interactionHover`/`clearSelection`/`selectAll`/`setSelectionMode`/
    /// `setGranularity` are ADMITTED with an empty `InvocationResult` plus an `Effect::SpawnJob`; the
    /// real answer — `output.interactionView` plus the app-declared refresh scope — is published by
    /// the job's completion turn as `AppFrame::Invocation { in_reply_to: 0, .. }`. Matching
    /// `in_reply_to == seq` alone therefore reads the ADMISSION's empty scope and refreshes nothing.
    /// The browser target's twin (`🎯️targets/🧊️wgpu/🐚️plugin-bridge/🟦️.ts`'s
    /// `wgpuInvocationFromFrames`) reroutes such a frame to its leftover lane and folds it there; this
    /// target has no leftover lane — `KernelClient::exchange_commands` already unpacks every
    /// `Effect::SendMessage{target: Shell{..}}` onto `ExchangeOutcome::frames` — so the SAME rule is
    /// spelt here as one guard. It was masked natively because the hardcoded `UiDirtyScope::default()`
    /// is `Full`; the scope decode that landed with this ticket removed the mask
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️wgpu-selection-roundtrip-2026-09-15.md` §7).
    ///
    /// Per field, never wholesale: an admission that carried mutations or a history patch must not be
    /// blanked by a completion frame that carries neither, and only the CORRELATED frame satisfies
    /// "the plugin answered this sequence".
    ///
    /// 🧾️ ticket 26/08/17/FINISH-HUB-SPACES-COLLABORATION-END-TO-END §C5 — `history_patch` used to
    /// be silently discarded here (the native wgpu shell tracked no history/uncommitted-edit
    /// projection at all, see `📓️w3-a-report.md`'s "reduced, honestly-scoped" section); now decoded
    /// and threaded onto `InvocationResult` so `🐚️Shell/🎯️targets/🧊️wgpu/🦀️.rs`'s check-in tracking has a real
    /// signal to fold, exactly like every other wire payload this module already decodes.
    ///
    /// 🐢️ The wire frame has always CARRIED `ui_scope` (`📡️spr/🧵️channel/🦀️.rs`'s
    /// `AppFrame::Invocation`); this decoder pattern-matched past it with `..` and handed the shell
    /// a hardcoded `UiDirtyScope::default()`, so the native shell could only ever refresh
    /// everything. An absent/undecodable field is still `Full` — the safe default the type's own
    /// `Default` names — but a scope the guest actually published now reaches the shell
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    fn retain_correlated_operation(output: &mut DslValue, correlated: &DslValue) {
        let identity = match correlated {
            DslValue::Object(entries) => entries.iter().filter(|(key, _)| key == "operationId" || key == "generation").cloned().collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        match output {
            DslValue::Object(entries) => {
                entries.retain(|(key, _)| key != "operationId" && key != "generation");
                if let DslValue::Object(original) = correlated {
                    for (key, value) in original {
                        if key != "operationId" && key != "generation" && !entries.iter().any(|(existing, _)| existing == key) {
                            entries.push((key.clone(), value.clone()));
                        }
                    }
                }
                entries.extend(identity);
            }
            _ if !identity.is_empty() => *output = correlated.clone(),
            _ => {}
        }
    }

    fn invocation_from_frames(outcome: &mut ExchangeOutcome, seq: u64) -> Result<InvocationResult, ProgramFault> {
        let mut output = semio_framework_value::DslValue::Null;
        let mut diagnostics = Vec::new();
        let events: Vec<AppEvent> = Vec::new();
        let mut mutations = Vec::new();
        let mut inverse_group = UndoGroup { invocation_id: InvocationId(String::new()), mutations: Vec::new(), inverse_mutations: Vec::new(), member_edits: Vec::new() };
        let mut saw_invocation = false;
        let mut correlated_output = DslValue::Null;
        let mut history_patch: Option<semio_framework::kernel::HistoryPatch> = None;
        let mut ui_scope = semio_framework::kernel::UiDirtyScope::default();
        for frame in &outcome.frames {
            match frame {
                AppFrame::Invocation { in_reply_to, output: out_bytes, diagnostics: diag_bytes, ui_scope: ui_scope_bytes, history_patch: history_patch_bytes, mutations: mutation_bytes, inverse_group: inverse_group_bytes, .. }
                    if *in_reply_to == seq || *in_reply_to == UNCORRELATED_REPLY_SEQUENCE =>
                {
                    if !out_bytes.is_empty() {
                        let decoded = decode_wire::<DslValue>(out_bytes)?;
                        if *in_reply_to == seq { correlated_output = decoded.clone(); }
                        output = decoded;
                    }
                    if !ui_scope_bytes.is_empty() {
                        ui_scope = decode_wire::<semio_framework::kernel::UiDirtyScope>(ui_scope_bytes).unwrap_or_default();
                    }
                    if !diag_bytes.is_empty() {
                        diagnostics = decode_wire(diag_bytes).unwrap_or_default();
                    }
                    if !history_patch_bytes.is_empty() {
                        history_patch = decode_wire::<semio_framework::kernel::HistoryPatch>(history_patch_bytes).ok();
                    }
                    match (mutation_bytes.is_empty(), inverse_group_bytes.is_empty()) {
                        (true, true) => {}
                        (false, false) => {
                            mutations = decode_wire(mutation_bytes)?;
                            inverse_group = decode_wire(inverse_group_bytes)?;
                        }
                        _ => return Err("plugin invocation published mutations and inverse group asymmetrically".into()),
                    }
                    saw_invocation = saw_invocation || *in_reply_to == seq;
                }
                AppFrame::Error { in_reply_to, fault, report } if in_reply_to == &Some(seq) => {
                    return Err((app_frame_program_fault(fault, report)).into());
                }
                _ => {}
            }
        }
        if !saw_invocation {
            return Err(format!("plugin sent no Invocation for seq {seq}").into());
        }
        retain_correlated_operation(&mut output, &correlated_output);
        Ok(InvocationResult { output, mutations, inverse_group, diagnostics, requested_effects: std::mem::take(&mut outcome.effects), events, ui_scope, history_patch })
    }

    /// 🧾️ ticket §C5 — the native twin of the React shell's `plugin.readHistory(instanceId)`: sends a
    /// real `AppCommand::ReadHistory` and decodes the `AppFrame::HistorySnapshot` reply, used once per
    /// session/document mount to seed a full projection (`replace=true` on the caller's fold) rather
    /// than waiting for the next incremental `Invocation.history_patch`. `ReadHistory` survives
    /// channel v12 unchanged (packet A4's report).
    pub async fn read_history(client: &KernelClient, instance_id: u32) -> Result<semio_framework::kernel::HistoryPatch, ProgramFault> {
        let seq = next_seq();
        let outcome = exchange(client, instance_id, vec![AppCommand::ReadHistory { seq }]).await?;
        outcome
            .frames
            .into_iter()
            .find_map(|frame| match frame {
                AppFrame::HistorySnapshot { in_reply_to, history_patch } if in_reply_to == seq => decode_wire::<semio_framework::kernel::HistoryPatch>(&history_patch).ok(),
                _ => None,
            })
            .ok_or_else(|| ProgramFault::from(format!("plugin sent no HistorySnapshot for seq {seq}")))
    }

    /// ⚔️ The native twin of the React shell's `AppCommand::ReadConflicts` seed
    /// (`🏛️ShellHost/🟦️.tsx`'s conflicts-panel bootstrap): sends the command and decodes the packed
    /// `Vec<Conflict>` the guest replies with on `AppFrame::Conflicts`. Same shape as
    /// {@link read_history} — one exchange, one reply frame, best-effort at the caller.
    pub async fn read_conflicts(client: &KernelClient, instance_id: u32) -> Result<Vec<protocol::Conflict>, ProgramFault> {
        let seq = next_seq();
        let outcome = exchange(client, instance_id, vec![AppCommand::ReadConflicts { seq }]).await?;
        outcome
            .frames
            .into_iter()
            .find_map(|frame| match frame {
                AppFrame::Conflicts { in_reply_to, conflicts } if in_reply_to == Some(seq) => decode_wire::<Vec<protocol::Conflict>>(&conflicts).ok(),
                _ => None,
            })
            .ok_or_else(|| ProgramFault::from(format!("plugin sent no Conflicts for seq {seq}")))
    }

    /// ⚔️ React's `onResolve(conflictId, resolution)` (`📌️ChromePanels/🟦️.tsx`'s Accept/Discard pair):
    /// `0` = accept, `1` = discard, matching `AppCommand::ResolveConflict`'s own wire encoding. The
    /// guest answers with the fresh `AppFrame::Conflicts` roster, which is returned so the caller
    /// never has to re-read to see the row leave.
    pub async fn resolve_conflict(client: &KernelClient, instance_id: u32, conflict_id: &str, accept: bool) -> Result<Vec<protocol::Conflict>, ProgramFault> {
        let seq = next_seq();
        let commands = vec![AppCommand::ResolveConflict { seq, conflict_id: conflict_id.to_string(), resolution: u8::from(!accept) }];
        let outcome = exchange(client, instance_id, commands).await?;
        Ok(outcome
            .frames
            .into_iter()
            .find_map(|frame| match frame {
                AppFrame::Conflicts { conflicts, .. } => decode_wire::<Vec<protocol::Conflict>>(&conflicts).ok(),
                _ => None,
            })
            .unwrap_or_default())
    }

    pub async fn handle_action(client: &KernelClient, instance_id: u32, action_json: &str, view_state: &ViewModel) -> Result<InvocationResult, ProgramFault> {
        let invocation: semio_framework::manifest::ActionInvocation = semio_framework_pack_json::from_json_str(action_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
        handle_action_invocation(client, instance_id, &invocation, view_state).await
    }

    /// 🎛️ Delivers an already-resolved action with its original Pack value types.
    pub async fn handle_action_invocation(
        client: &KernelClient,
        instance_id: u32,
        invocation: &semio_framework::manifest::ActionInvocation,
        view_state: &ViewModel,
    ) -> Result<InvocationResult, ProgramFault> {
        let seq = next_seq();
        let commands = vec![AppCommand::Command { seq, command: encode_wire(invocation), view_state: encode_wire(view_state) }];
        let admission = client.reserve_product_replay_admission(instance_id)?;
        let mut outcome = exchange(client, instance_id, commands).await?;
        let replay = match outcome.take_product_replay_authority(instance_id, admission) {
            MountedProductReplayAdmission::None => None,
            MountedProductReplayAdmission::Admitted(authority) => Some(authority),
            MountedProductReplayAdmission::Refused(refusal) => {
                let error = refusal.rejection_reason().to_string();
                client.retire_product_replay_refusal(refusal).await;
                let _ = invocation_from_frames(&mut outcome, seq);
                return Err(error.into());
            }
        };
        let result = invocation_from_frames(&mut outcome, seq)?;
        if let Some(authority) = replay {
            if let Err(authority) = client.mount_product_replay(authority).await {
                let error = authority.rejection_reason();
                client.retire_product_replay(authority).await;
                return Err(error.into());
            }
        }
        client.advance_product_replay(instance_id).await?;
        Ok(result)
    }

    pub async fn handle_command(client: &KernelClient, instance_id: u32, command_json: &str, view_state: &ViewModel) -> Result<InvocationResult, ProgramFault> {
        let invocation: semio_framework::manifest::CommandInvocation = semio_framework_pack_json::from_json_str(command_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
        handle_invocation(client, instance_id, &invocation, view_state).await
    }

    pub async fn handle_invocation(client: &KernelClient, instance_id: u32, invocation: &semio_framework::manifest::CommandInvocation, view_state: &ViewModel) -> Result<InvocationResult, ProgramFault> {
        let seq = next_seq();
        let admission = client.reserve_product_replay_admission(instance_id)?;
        let mut outcome = exchange(client, instance_id, vec![AppCommand::Command { seq, command: encode_wire(invocation), view_state: encode_wire(view_state) }]).await?;
        let replay = match outcome.take_product_replay_authority(instance_id, admission) {
            MountedProductReplayAdmission::None => None,
            MountedProductReplayAdmission::Admitted(authority) => Some(authority),
            MountedProductReplayAdmission::Refused(refusal) => {
                let error = refusal.rejection_reason().to_string();
                client.retire_product_replay_refusal(refusal).await;
                let _ = invocation_from_frames(&mut outcome, seq);
                return Err(error.into());
            }
        };
        let result = invocation_from_frames(&mut outcome, seq)?;
        if let Some(authority) = replay {
            if let Err(authority) = client.mount_product_replay(authority).await {
                let error = authority.rejection_reason();
                client.retire_product_replay(authority).await;
                return Err(error.into());
            }
        }
        client.advance_product_replay(instance_id).await?;
        Ok(result)
    }

    /// 🛰️ One thing a background operation of an instance published: its completion, a progress frame or a fault.
    pub struct PublishedOperation {
        pub completed: bool,
        pub operation: Option<u64>,
        pub ui_scope: semio_framework::kernel::UiDirtyScope,
        pub history_patch: Option<semio_framework::kernel::HistoryPatch>,
        pub fault: Option<String>,
        pub resync: bool,
        pub requested_effects: Vec<Effect>,
        pub retained_handoffs: Vec<semio_renderer_wgpu_kernel_pool::RetainedTerminalPage>,
    }

    fn published(completed: bool, ui_scope: &[u8], history_patch: &[u8]) -> PublishedOperation {
        let ui_scope = if ui_scope.is_empty() { semio_framework::kernel::UiDirtyScope::None } else { decode_wire(ui_scope).unwrap_or_default() };
        let history_patch = (!history_patch.is_empty()).then(|| decode_wire(history_patch).ok()).flatten();
        PublishedOperation { completed, operation: None, ui_scope, history_patch, fault: None, resync: false, requested_effects: Vec::new(), retained_handoffs: Vec::new() }
    }

    /// 📬️ What the background operations of `instance_id` published since the last take, oldest first.
    pub fn take_published_operations(client: &KernelClient, instance_id: u32, checkout: &semio_renderer_wgpu_kernel_pool::BackgroundCheckout) -> Vec<PublishedOperation> {
        let Some(publication) = client.take_background_publication(instance_id, checkout) else { return Vec::new() };
        if publication.resync {
            native_settlements::resync(instance_id);
        } else {
            native_settlements::observe_background(instance_id, &publication.typed_results);
        }
        let mut operations: Vec<PublishedOperation> = publication
            .frames
            .iter()
            .filter_map(|frame| match frame {
                AppFrame::OperationCompleted { operation, ui_scope, history_patch, .. } => Some(PublishedOperation { operation: Some(*operation), ..published(true, ui_scope, history_patch) }),
                AppFrame::Invocation { ui_scope, history_patch, .. } => Some(published(false, ui_scope, history_patch)),
                AppFrame::Error { fault, report, .. } => Some(PublishedOperation { fault: Some(app_frame_error_message(fault, report)), ..published(false, &[], &[]) }),
                _ => None,
            })
            .collect();
        if publication.resync || publication.fault.is_some() || !publication.effects.is_empty() || !publication.retained_handoffs.is_empty() {
            operations.push(PublishedOperation { fault: publication.fault, resync: publication.resync, requested_effects: publication.effects, retained_handoffs: publication.retained_handoffs, ..published(false, &[], &[]) });
        }
        operations
    }

    /// 🪪️ Reads exactly one typed identity reply from the app's own document store.
    pub async fn read_app_document_identity(client: &KernelClient, instance_id: u32) -> Result<protocol::AppDocumentIdentity, ProgramFault> {
        let seq = next_seq();
        let outcome = exchange(client, instance_id, vec![AppCommand::ReadDocumentIdentity { seq }]).await?;
        let mut frames = outcome.frames.into_iter();
        match (frames.next(), frames.next()) {
            (Some(AppFrame::DocumentIdentity { in_reply_to, identity }), None) if in_reply_to == seq && identity.app_instance_id == instance_id => Ok(identity),
            _ => Err((format!("plugin sent no exact DocumentIdentity for instance {instance_id} seq {seq}")).into()),
        }
    }

    pub async fn read_app_document_archive(client: &KernelClient, instance_id: u32) -> Result<protocol::DocumentArchivePack, ProgramFault> {
        let seq = next_seq();
        let outcome = exchange(client, instance_id, vec![AppCommand::ReadDocumentArchive { seq }]).await?;
        outcome
            .frames
            .into_iter()
            .find_map(|frame| match frame {
                AppFrame::DocumentArchive { in_reply_to, archive } if in_reply_to == seq => Some(archive),
                _ => None,
            })
            .ok_or_else(|| ProgramFault::from(format!("plugin sent no DocumentArchive for seq {seq}")))
    }

    /// 🗃️ One whole-document load through the shared stepped host (`protocol::DocumentArchiveLoadHost`,
    /// `📓️api-stepped-document-load.md` §2): admit, poll to the guest's terminal status, acknowledge — the same machine the MCP
    /// gateway and the `🏃️run` batch drive. A person cancels a live load from the history body (`historyEditCancelReplay`, the
    /// guest's own cancel), which the guest's `Cancelled` terminal reports with the previous document unchanged; that outcome
    /// and a `Fault` are refused by name. Progress reaches the person as the guest's `HistoryPatch.reprojection` (`kind: load`).
    pub async fn load_app_document_archive(client: &KernelClient, instance_id: u32, archive: &protocol::DocumentArchivePack) -> Result<(), ProgramFault> {
        drive_app_document_archive(client, instance_id, protocol::DocumentArchiveLoadHost::new(archive.clone())).await
    }

    pub async fn drive_app_document_archive(client: &KernelClient, instance_id: u32, host: protocol::DocumentArchiveLoadHost) -> Result<(), ProgramFault> {
        drive_observed_archive(client, instance_id, host, &|| false, &mut |_: &protocol::DocumentArchiveLoadStatus| {}).await.map(|_| ())
    }

    /// 🔎️ Distinguishes an admitted archive operation from the guest's exact unknown-operation refusal.
    pub async fn archive_operation_present(client: &KernelClient, instance_id: u32, operation: u64) -> Result<bool, ProgramFault> {
        let seq = next_seq();
        let outcome = exchange(client, instance_id, vec![AppCommand::PollDocumentArchiveLoad { seq, operation }]).await?;
        for frame in &outcome.frames {
            match frame {
                AppFrame::DocumentArchiveLoad { in_reply_to, status } if *in_reply_to == seq && status.operation == operation => return Ok(true),
                AppFrame::Error { in_reply_to: Some(reply), fault, report } if *reply == seq => {
                    let decoded = decode_wire::<semio_framework::Fault>(fault).map_err(ProgramFault::from)?;
                    if decoded.code.0 == semio_plugin::plugin_app_close_prelude::semio_plugin_decl_app::DOCUMENT_LOAD_OPERATION_UNKNOWN_CODE { return Ok(false); }
                    return Err(app_frame_error_message(fault, report).into());
                }
                _ => {}
            }
        }
        Err("document archive custody query received no exact answer".to_string().into())
    }

    /// 🔭️ The same admit, poll, cancel and acknowledge drive with the caller's cancellation read before every step and every polled status handed to `progress`; answers the events the program holds that the archive lacks (`0` for a load).
    pub async fn drive_observed_archive(client: &KernelClient, instance_id: u32, host: protocol::DocumentArchiveLoadHost, cancelled: &impl Fn() -> bool, progress: &mut impl FnMut(&protocol::DocumentArchiveLoadStatus)) -> Result<u64, ProgramFault> {
        let (outcome, ahead) = drive_archive_outcome(client, instance_id, host, cancelled, progress).await?;
        match outcome {
            protocol::DocumentArchiveLoadOutcome::Ready => Ok(ahead),
            protocol::DocumentArchiveLoadOutcome::Cancelled => Err(DOCUMENT_LOAD_CANCELLED.to_string().into()),
            protocol::DocumentArchiveLoadOutcome::Fault(fault) => Err(app_frame_error_message(&fault, &[]).into()),
        }
    }

    /// 🧾 Drives the same exact host to an acknowledged typed terminal outcome.
    pub async fn drive_archive_outcome(client: &KernelClient, instance_id: u32, mut host: protocol::DocumentArchiveLoadHost, cancelled: &impl Fn() -> bool, progress: &mut impl FnMut(&protocol::DocumentArchiveLoadStatus)) -> Result<(protocol::DocumentArchiveLoadOutcome, u64), ProgramFault> {
        loop {
            if cancelled() {
                host.request_cancel();
            }
            let (seq, command) = match host.step(next_seq) {
                protocol::DocumentArchiveLoadStep::Send { seq, command } => (seq, command),
                protocol::DocumentArchiveLoadStep::Finished(outcome) => return Ok((outcome, host.ahead())),
            };
            let outcome = exchange(client, instance_id, vec![command]).await?;
            let answer = outcome.frames.iter().find(|frame| match frame {
                AppFrame::Done { in_reply_to } | AppFrame::DocumentArchiveLoad { in_reply_to, .. } => *in_reply_to == seq,
                AppFrame::Error { in_reply_to, .. } => *in_reply_to == Some(seq),
                _ => false,
            });
            match answer.map(|frame| host.answer(seq, frame)) {
                Some(Ok(status)) => {
                    if let Some(status) = status {
                        progress(&status);
                    }
                }
                Some(Err(protocol::DocumentArchiveLoadRefusal::Refused(fault))) => return Err((app_frame_error_message(&fault, &[])).into()),
                Some(Err(protocol::DocumentArchiveLoadRefusal::Unanswered)) | None => return Err((format!("document archive load: the plugin sent no answer for seq {seq}")).into()),
            }
        }
    }

    /// 🎠️ H3-wgpu-native — now `async`: this is the plugin call `🐚️Shell/🎯️targets/🧊️wgpu/🦀️.rs`'s
    /// `pump_sync_events` makes (see `📓️terra-H3-wgpu-native-report.md`'s 3-plugin-blocking-sites
    /// section) — its ONE call site there was changed from a plain call to `.await`, the minimal
    /// "plugin-call site" edit needed to keep it off the winit thread's own CPU; the surrounding
    /// turn is driven by the renderer's app-task seam.
    pub async fn apply_mutations(client: &KernelClient, instance_id: u32, operations: &[u8]) -> Result<(), ProgramFault> {
        let envelopes = protocol::decode_envelopes(operations).map_err(|error| error.to_string())?;
        let seq = next_seq();
        let outcome = exchange(client, instance_id, vec![AppCommand::ApplyEnvelopes { seq, envelopes }]).await?;
        expect_done(&outcome.frames, seq)
    }

    /// 👥️ Native twin of the browser host's `AppChannelClient.pushPresence` (contract-freeze §C7.6 of
    /// ticket `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️17/SHARED-PRESENCE-SESSION-COLORS-AND-UNIVERSAL-ARTIFACT-
    /// CREATION`): sends the document-wide presence roster (already own-actor-dropped by the caller)
    /// as a single `AppCommand::Presence`, one `encode_presence_peer` blob per peer. A plain `Done`
    /// reply, never decoded further here.
    pub async fn push_presence(client: &KernelClient, instance_id: u32, own_color: Option<u8>, peers: &[protocol::PresencePeer]) -> Result<(), ProgramFault> {
        if peers.len() > flow::os_spr::channel::PRESENCE_ROSTER_MAXIMUM_ITEMS {
            return Err("presence roster exceeds its fixed producer admission".into());
        }
        let seq = next_seq();
        let mut peer_blobs = flow::os_spr::channel::PresenceRosterWire::empty();
        for peer in peers {
            peer_blobs.try_push(protocol::encode_presence_peer(peer).await).map_err(|rejected| rejected.reason.to_string())?;
        }
        let outcome = exchange(client, instance_id, vec![AppCommand::Presence { seq, own_color, peers: peer_blobs }]).await?;
        expect_done(&outcome.frames, seq)
    }

    async fn exchange_document_backbone_binding(client: &KernelClient, command: semio_plugin::document_backbone_binding::DocumentBackboneBindingCommandV1) -> Result<Vec<Effect>, ProgramFault> {
        let instance = command.instance_id;
        let payload = command.encode()?;
        let mut outcome = client.exchange_events(instance, vec![Event::Message { source: MessageEndpoint::Shell { instance: PluginInstanceId(instance.to_string()) }, payload }]).await?;
        settle_guest_blobs(client, instance, &mut outcome).await?;
        let candidates = outcome
            .effects
            .iter()
            .enumerate()
            .filter_map(|(index, effect)| match effect {
                Effect::SendMessage { target: MessageEndpoint::Shell { instance: target }, payload, origin: None } if target.0 == instance.to_string() => Some((index, payload)),
                _ => None,
            })
            .collect::<Vec<_>>();
        if candidates.len() != 1 {
            return Err((format!("plugin document-backbone binding returned {} shell receipts", candidates.len())).into());
        }
        semio_plugin::document_backbone_binding::require_document_backbone_binding_receipt_v1(candidates[0].1, &command)?;
        outcome.effects.remove(candidates[0].0);
        Ok(outcome.effects)
    }

    pub async fn bind_document_backbone(client: &KernelClient, instance_id: u32, binding_generation: u64, uri: &str) -> Result<Vec<Effect>, ProgramFault> {
        exchange_document_backbone_binding(
            client,
            semio_plugin::document_backbone_binding::DocumentBackboneBindingCommandV1 {
                operation: semio_plugin::document_backbone_binding::DocumentBackboneBindingOperationV1::Bind,
                instance_id,
                binding_generation,
                uri: uri.to_string(),
            },
        )
        .await
    }

    pub async fn retire_document_backbone(client: &KernelClient, instance_id: u32, binding_generation: u64, uri: &str) -> Result<Vec<Effect>, ProgramFault> {
        exchange_document_backbone_binding(
            client,
            semio_plugin::document_backbone_binding::DocumentBackboneBindingCommandV1 {
                operation: semio_plugin::document_backbone_binding::DocumentBackboneBindingOperationV1::Retire,
                instance_id,
                binding_generation,
                uri: uri.to_string(),
            },
        )
        .await
    }

    pub async fn receive_document_backbone(client: &KernelClient, instance_id: u32, uri: &str, payload: Vec<u8>) -> Result<Vec<Effect>, ProgramFault> {
        store::os_store::backbone::decode_hot_backbone_message_exact(&payload).map_err(|error| error.to_string())?;
        let mut outcome = client.exchange_events(instance_id, vec![Event::Message { source: MessageEndpoint::Backbone { uri: uri.to_string() }, payload }]).await?;
        settle_guest_blobs(client, instance_id, &mut outcome).await?;
        if let Some(AppFrame::Error { fault, report, .. }) = outcome.frames.iter().find(|frame| matches!(frame, AppFrame::Error { .. })) {
            return Err((app_frame_error_message(fault, report)).into());
        }
        Ok(outcome.effects)
    }

    /// 🖼️ H3-wgpu-native — `design-abi.md` §2: `AppFrame::UiSection` is gone; its replacement is
    /// `ui-patch`, returned in `turn-result.ui-patches` rather than as a frame at all. The kernel
    /// thread reconciles patches into one generation-qualified retained document per
    /// `(instance, surface)` and hands the lease through `ExchangeOutcome::surfaces` — this fn asks
    /// for the surface to be (re)painted via
    /// `Event::SurfaceVisible` (design-abi.md §4: "Surfaces render lazily: `surface-visible`/
    /// `hidden` replace the `RefreshUi` section-probe protocol") exactly once, then mounts bounded
    /// targeted `AdvanceRetained` requests until the fixed producer publishes. Maintenance requests
    /// never poll the guest or emit visibility twice; exhausting the exact opportunity ceiling fails
    /// closed rather than returning an empty tree.
    pub async fn render_with_document(client: &KernelClient, instance_id: u32, surface_id: &str, body_key: &str, view_state: &ViewModel, _document_dsl: Option<&str>, refresh_effects: Option<&mut Vec<Effect>>) -> Result<UiDocumentLease, ProgramFault> {
        let kernel_surface = kernel_surface_id(instance_id, surface_id);
        let surface = SurfaceId::try_from(kernel_surface.as_str()).map_err(|_| "program surface id exceeds the retained contract".to_string())?;
        let mut outcome = client.exchange_events(instance_id, vec![semio_framework::kernel::Event::SurfaceVisible { surface: kernel_surface.clone(), body_key: body_key.to_string(), view_state: encode_wire(view_state) }]).await?;
        settle_guest_blobs(client, instance_id, &mut outcome).await?;
        if let Some(sink) = refresh_effects {
            sink.append(&mut outcome.effects);
        }
        for frame in &outcome.frames {
            if let AppFrame::Error { in_reply_to: None, fault, report } = frame {
                return Err((app_frame_error_message(fault, report)).into());
            }
        }
        for _ in 0..(UI_DOCUMENT_PATCH_OPS + UI_DOCUMENT_NODES * UI_DOCUMENT_NODES + UI_DOCUMENT_LEASE_SLOTS) {
            if let Some(document) = outcome.take_surface(&kernel_surface) {
                return Ok(document);
            }
            outcome = client.advance_retained(instance_id, surface.clone()).await?;
        }
        if let Some(document) = outcome.take_surface(&kernel_surface) {
            return Ok(document);
        }
        Err((format!("plugin retained document for surface '{surface_id}' exceeded its bounded opportunity budget")).into())
    }

    /// 📝️ Transports one already-admitted staged request to its instance-qualified retained surface.
    pub async fn render_staged_document(client: &KernelClient, instance_id: u32, surface_id: &str, body_key: &str, request: Vec<u8>, pending_document: &mut Option<UiDocumentLease>, staged_effects: &mut Vec<Effect>, cancelled: impl Fn() -> bool) -> Result<(), ProgramFault> {
        if pending_document.is_some() { return Err("staging.render-owner".into()); }
        let kernel_surface = kernel_surface_id(instance_id, surface_id);
        let surface = SurfaceId::try_from(kernel_surface.as_str()).map_err(|_| "staging.surface-capacity".to_string())?;
        let event = staged_document_event(instance_id, kernel_surface.clone(), body_key, request)?;
        let mut outcome = client.exchange_events(instance_id, vec![event]).await?;
        let opportunities = UI_DOCUMENT_PATCH_OPS + UI_DOCUMENT_NODES * UI_DOCUMENT_NODES + UI_DOCUMENT_LEASE_SLOTS;
        for opportunity in 0..opportunities {
            let settled = settle_guest_blobs(client, instance_id, &mut outcome).await;
            staged_effects.append(&mut outcome.effects);
            *pending_document = outcome.take_surface(&kernel_surface);
            settled?;
            if cancelled() { return Err("staging.surface-cancelled".into()); }
            for frame in &outcome.frames {
                if let AppFrame::Error { in_reply_to: None, fault, report } = frame {
                    return Err(app_frame_error_message(fault, report).into());
                }
            }
            if pending_document.is_some() { return Ok(()); }
            if opportunity + 1 == opportunities { break; }
            outcome = client.advance_retained(instance_id, surface.clone()).await?;
        }
        Err("staging.surface-opportunity-budget".to_string().into())
    }

    /// 🛑️ Delivers a scoped hide between settled exchanges using the existing actor transport.
    pub async fn hide_staged_document(client: &KernelClient, instance_id: u32, surface_id: &str, effects: &mut Vec<Effect>) -> Result<(), ProgramFault> {
        let surface = kernel_surface_id(instance_id, surface_id);
        let hide = client.begin_surface_hide(instance_id, surface).map_err(|_| ProgramFault::from("staging.surface-authority"))?;
        let mut outcome = hide.await?;
        let settled = settle_guest_blobs(client, instance_id, &mut outcome).await;
        effects.append(&mut outcome.effects);
        settled?;
        for frame in &outcome.frames {
            if let AppFrame::Error { in_reply_to: None, fault, report } = frame {
                return Err(app_frame_error_message(fault, report).into());
            }
        }
        Ok(())
    }

    fn staged_document_event(instance: u32, surface: String, body: &str, request: Vec<u8>) -> Result<Event, ProgramFault> {
        let limit = semio_framework::action_staging::StagedFormLimits::FRAMEWORK.wire_bytes().map_err(|error| error.to_string())?;
        if instance == 0 || !surface.split_once(':').is_some_and(|(owner, name)| owner == instance.to_string() && !name.is_empty())
            || body.is_empty() || body.len() > semio_framework::MAX_SURFACE_BODY_KEY_BYTES || request.is_empty() || request.len() > limit {
            return Err("staging.transport-authority".to_string().into());
        }
        Ok(Event::StagedFormRequested { instance, surface, body_key: body.to_string(), request })
    }

    #[cfg(test)]
    mod staged_transport_tests {
        use super::*;

        #[test]
        fn native_staged_command_wire_preserves_typed_arguments_and_revision() {
            use semio_framework::manifest::{ActionAddress, ActionInvocation};
            let law: serde_json::Value = serde_json::from_str(include_str!("staged-command-payload.json")).unwrap();
            let text = |key| law[key].as_str().unwrap().to_owned();
            let address = ActionAddress {
                plugin_id: text("plugin"),
                app_id: text("app"),
                mode_id: text("mode"),
                window_kind_id: text("windowKind"),
                window_instance_id: text("window"),
                action_id: text("action"),
            };
            let rows = law["scalarCases"].as_array().unwrap();
            let mut list = Vec::new();
            for row in rows {
                let key = row[0].as_str().unwrap();
                let payload = row[1].as_str().unwrap();
                let value = match key {
                    "unsigned" | "unsignedMax" => DslValue::UInt(payload.parse().unwrap()),
                    "signed" => DslValue::Int(payload.parse().unwrap()),
                    "signedZero" => DslValue::Float(f64::from_bits(u64::from_str_radix(payload, 16).unwrap())),
                    _ => panic!("unknown typed argument"),
                };
                list.push(value);
            }
            let arguments = [("values".to_owned(), DslValue::Array(list))].into_iter().collect();
            let invocation = ActionInvocation { expected_document_revision: Some(text("revision")), address, arguments };
            let decoded: ActionInvocation = decode_wire(&encode_wire(&invocation)).unwrap();
            assert_eq!(decoded, invocation);
            let DslValue::Array(values) = &decoded.arguments["values"] else { panic!("list type changed"); };
            assert!(matches!(values.as_slice(), [DslValue::UInt(7), DslValue::Int(-3), DslValue::Float(value), DslValue::UInt(u64::MAX)] if value.to_bits() == 1u64 << 63));
        }


        #[test]
        fn staged_transport_preserves_the_original_instance_surface_and_request() {
            let cases: serde_json::Value = serde_json::from_str(include_str!("staged-transport-cases.json")).unwrap();
            for case in cases["cases"].as_array().unwrap() {
                let instance = case["instance"].as_u64().unwrap() as u32;
                let surface = case["surface"].as_str().unwrap();
                let body = case["body"].as_str().unwrap();
                let bytes: Vec<u8> = serde_json::from_value(case["request"].clone()).unwrap();
                let result = staged_document_event(instance, surface.into(), body, bytes.clone());
                if case["admitted"].as_bool().unwrap() {
                    let Event::StagedFormRequested { instance: actual, surface: actual_surface, body_key, request } = result.unwrap() else { panic!("wrong event") };
                    assert_eq!((actual, actual_surface.as_str(), body_key.as_str(), request), (instance, surface, body, bytes));
                } else { assert!(result.is_err()); }
            }
        }
    }

    /// 🪪️ The kernel's name for one instance's surface: `"<instance>:<surface>"`. A guest mounts, and
    /// its patches name, exactly this (`⚛️reactor/📨️pending`'s `parse_surface_instance`); the wasmtime
    /// host spells the same identity as the WIT `surface-ref { instance, surface }`
    /// (`🖥️host`'s `wit_surface_ref` and `📥️ui-patch`), and the owned interpreter hands the guest the
    /// kernel event verbatim, so a bare surface id reaches a guest that mounts nothing (measured on
    /// native block2d: every `SurfaceVisible` answered no patch, ticket 26/09/23 slice WG8).
    pub fn kernel_surface_id(instance_id: u32, surface_id: &str) -> String {
        format!("{instance_id}:{surface_id}")
    }

    /// 🧯️ A fault as the pack bytes a request completion carries.
    pub fn fault_to_pack(fault: &semio_framework::Fault) -> Vec<u8> {
        encode_wire(fault)
    }

    /// 🧯️ The fault a pack of fault bytes decodes to; `None` for anything else.
    pub fn fault_from_pack(bytes: &[u8]) -> Option<semio_framework::Fault> {
        decode_wire::<semio_framework::Fault>(bytes).ok()
    }

    /// 🔁️ A capability's JSON answer as the pack the requester's actor decodes (the browser's `encodePackValue(JSON.parse(..))`).
    pub fn json_to_pack(json: &str) -> Result<Vec<u8>, String> {
        let value = semio_framework_pack_json::from_json_str::<DslValue>(json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
        Ok(encode_wire(&value))
    }

    /// 📨️ One inbound `Event::Request` to the extension actor `instance` and the `Effect::Respond` the same exchange raised for it.
    pub async fn answer_extension_request(client: &KernelClient, instance: u32, origin: u32, req: semio_framework::kernel::RequestId, capability: &str, payload: Vec<u8>) -> ExtensionAnswer {
        let event = Event::Request { req, from: MessageEndpoint::Shell { instance: PluginInstanceId(origin.to_string()) }, capability: capability.to_string(), payload };
        match client.exchange_events(instance, vec![event]).await {
            Ok(outcome) => outcome
                .effects
                .into_iter()
                .find_map(|effect| match effect {
                    Effect::Respond { req: answered, result } if answered == req => Some(match result {
                        semio_framework::kernel::RequestOutcome::Ok(bytes) => ExtensionAnswer::Ok(bytes),
                        semio_framework::kernel::RequestOutcome::Err(bytes) => ExtensionAnswer::Fault(bytes),
                    }),
                    _ => None,
                })
                .unwrap_or(ExtensionAnswer::Unanswered),
            Err(error) => ExtensionAnswer::Failed(error.to_string()),
        }
    }

    /// ✅️ Delivers the one `Event::Completed` of `req` to the requesting `instance`; the answer is an empty invocation carrying the effects that turn raised (the browser's `emptyInvocation(carried)`).
    pub async fn deliver_extension_completion(client: &KernelClient, instance: u32, req: u64, result: semio_framework::kernel::RequestOutcome) -> Result<InvocationResult, ProgramFault> {
        let mut outcome = client.exchange_events(instance, vec![Event::Completed { req: semio_framework::kernel::RequestId(req), result }]).await?;
        settle_guest_blobs(client, instance, &mut outcome).await?;
        Ok(InvocationResult {
            output: DslValue::Null,
            mutations: Vec::new(),
            inverse_group: UndoGroup { invocation_id: InvocationId(String::new()), mutations: Vec::new(), inverse_mutations: Vec::new(), member_edits: Vec::new() },
            diagnostics: Vec::new(),
            requested_effects: outcome.effects,
            events: Vec::new(),
            ui_scope: semio_framework::kernel::UiDirtyScope::default(),
            history_patch: None,
        })
    }

    #[cfg(test)]
    include!("../../../🧪️tests/🕹️wgpu-reserved-verb-answer/🦀️.rs");

    #[cfg(test)]
    include!("../../../🧪️tests/🫙️wgpu-guest-blob-doors/🦀️.rs");
}
