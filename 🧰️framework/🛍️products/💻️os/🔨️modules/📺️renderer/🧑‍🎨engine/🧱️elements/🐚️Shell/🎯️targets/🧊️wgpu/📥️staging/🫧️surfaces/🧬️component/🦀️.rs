//! 🫧️ `shell-surfaces` component structs: `SurfaceState`, `TutorialState`, `SettleState` (RENDERER-WP4 step T1).
//!
//! Fields are cut from the former `ShellState` in declaration order and keep their names.

use super::*;

/// 🫧️ `SurfaceState`: the surfaces the shell hosts: world3d, node graph, tiled map, icon render and board2d states with their retirement ledger.
///
/// Fields keep the names they had on the former `ShellState`; the composer owns one value of this struct as `surfaces`.
pub struct SurfaceState {
    pub world3d_states: AdmittedSurfaceMap<World3dState>,
    pub world3d_window_ids: HashMap<String, String>,
    /// 🪦 Closed World3d owners, detached from input immediately and drained one bounded step per
    /// frame before Drop. Keys include a shell epoch so reopening the same window id is independent.
    pub retired_world3d_states: VecDeque<(String, World3dState)>,
    /// 🧯️ Closed World3d owners whose `cancel(CaptureLost)` waits for one drive of their world authority before they retire,
    /// with the sightings so far ([`ShellState::world3d_close_cancel_settled`]).
    pub world3d_close_cancels: BTreeMap<String, u8>,
    pub component_world3d_retirement: Option<Box<semio_renderer_wgpu_contracts::AdmittedSurfaceCloseOwner<World3dState>>>,
    pub world3d_retirement_epoch: u64,
    pub world3d_retirement_fault: Option<infinite_world::world::WorldDynamicFault>,
    /// 🛑️ Per-World3d-surface compute status, mirrored out of the scene by the same per-frame attach
    /// walk that mirrors bounds. The CANCEL CONTRACT (`cancellable` + `cancelAction`) is read from
    /// here and from nowhere else, so the shell offers a stop affordance without ever learning a
    /// domain verb from code — see `world3d_cancel_affordance`.
    pub world3d_status: HashMap<String, String>,
    /// ⏳️ The last compute-status pill label announced per World3d surface, so the trace prints once
    /// per CHANGE rather than once per frame — the pill itself is recomputed from `world3d_status`
    /// every grant and holds no state of its own.
    pub world3d_status_pill_trace: HashMap<String, String>,
    /// 🛟️ The boxes of shell chrome lying over each node graph, surface-local `[x0, y0, x1, y1]`, as the last chrome pass placed them.
    pub node_graph_obscured: HashMap<String, Vec<[f64; 4]>>,
    pub node_graph_states: AdmittedSurfaceMap<NodeGraphSurface>,
    pub tiled_map_states: AdmittedSurfaceMap<TiledMapSurface>,
    pub icon_render_states: HashMap<String, World3dState>,
    pub board2d_states: AdmittedSurfaceMap<Board2dSurface>,
}

/// 🎓️ `TutorialState`: the tutorial runtime and its deferred document operations.
///
/// Fields keep the names they had on the former `ShellState`; the composer owns one value of this struct as `tutorial`.
pub struct TutorialState {
    /// 🎬️ Active tutorial playback/recording runtime, if any — see `//#region 🎬️Tutorial` (below
    /// `ShellChrome`) for `TutorialRuntime`'s full shape, lifecycle, and the player/recorder it drives.
    pub tutorial: Option<TutorialRuntime>,
    /// 🎬️ Document-track operations queued by a tutorial tick/seek this frame, drained and applied
    /// asynchronously right after `render_chrome` returns (mirrors how `AppRuntime::frame` already defers
    /// `scene_events`/wheel actions through `spawn_app_task` for the same reason: the plugin bridge's
    /// `apply_mutations`/`handle_action` calls are async, but chrome rendering isn't).
    pub tutorial_pending_document_ops: Vec<TutorialPendingDocOp>,
}

/// 🪢️ Binds a pending effect batch to the session that emitted it.
pub struct DeferredHostEffects {
    pub operation: Option<u64>,
    pub command_receipt: Option<(u64, u64)>,
    pub backbone_binding: Option<u64>,
    pub backbone_retry: Option<semio_framework::kernel::Effect>,
    pub session: Option<(String, u32)>,
    pub action_owner: Option<(String, u32)>,
    pub dialog_origin: Option<semio_renderer_wgpu_shell_chrome_state::ChromeDialogOrigin>,
    pub controller_id: String,
    pub effects: std::vec::IntoIter<semio_framework::kernel::Effect>,
    pub cause: Option<u64>,
}

/// 📥️ Per replacement these effects ask for, the typed operation that carries it.
pub fn replacement_origins(effects: &[semio_framework::kernel::Effect]) -> Vec<Option<u64>> {
    use semio_framework::kernel::Effect;
    effects.iter().filter_map(|effect| match effect {
        Effect::LoadDocument { .. } => Some(None),
        Effect::LoadOperationDocument { origin, .. } => Some(origin.operation.parse().ok()),
        _ => None,
    }).collect()
}

/// 🚪️ Whether a shell verb loads a document itself, outside the guest's effects.
pub fn loads_outside_effects(controller_id: &str, action: &str) -> bool {
    let action = action.strip_prefix("command:").unwrap_or(action);
    matches!(action, "openArtifactFile" | "importArtifactDocument") || (controller_id == "framework.sync" && matches!(action, "attach" | "reconnectFolder" | "openKeptFile"))
}

/// 🛂️ Holds a replacement an agent's run would cause and tells the person.
pub fn holds_agent_replacement(chrome: &mut ChromeState, locale: semio_ui_locale::Locale, plugin_id: &str, instance_id: u32, origins: &[Option<u64>], now_ms: u64) -> bool {
    let held = chrome.chrome_build.agent.hold_agent_replacement(plugin_id, instance_id, origins, now_ms);
    if held {
        let text = chrome.chrome_build.agent.replacement_guard.held_text(locale);
        chrome.show_transient_notice(text, semio_framework::Severity::Warning, Some("agent.replacement.held"));
    }
    held
}

/// 🏗️ The typed operation a dispatch's answer says it started.
pub fn started_operation(output: &DslValue) -> Option<u64> {
    output.get("operationId").and_then(DslValue::as_str).and_then(|operation| operation.parse().ok())
}

/// 🪪️ A host document load's original operation and owning app instance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentLoadOperation {
    pub plugin: String,
    pub instance: u32,
    pub operation: u64,
    pub generation: u64,
}

/// 🛑️ Bounded pending cancels and confirmed document-load outcomes.
#[derive(Default)]
pub struct DocumentLoadOperations {
    pub owner: Option<(String, u32)>,
    pub active: Vec<(DocumentLoadOperation, std::sync::Arc<std::sync::atomic::AtomicBool>)>,
    pub committed: VecDeque<DocumentLoadOperation>,
}

impl DocumentLoadOperations {
    /// 🛑️ Discards the exact cancelled load carried by its cancellation response.
    pub fn discard_cancelled_handoff(&self, operation: &DocumentLoadOperation, effects: &mut Vec<semio_framework::kernel::Effect>) {
        if self.owner.as_ref().is_none_or(|(plugin, instance)| plugin != &operation.plugin || *instance != operation.instance) { return; }
        let id = operation.operation.to_string();
        let generation = operation.generation.to_string();
        effects.retain(|effect| !matches!(effect, semio_framework::kernel::Effect::LoadOperationDocument { origin, .. } if origin.receiver == operation.instance && origin.operation == id && origin.generation == generation));
    }

    /// 🧹️ Retires receipts and requests when the active instance changes.
    pub fn bind(&mut self, owner: Option<(String, u32)>) {
        if self.owner == owner { return; }
        for (_, cancel) in &self.active { cancel.store(true, std::sync::atomic::Ordering::Release); }
        self.active.clear();
        self.committed.clear();
        self.owner = owner;
    }

    /// 📥️ Reserves an exact operation cancellation or its running load.
    pub fn reserve(&mut self, operation: DocumentLoadOperation) -> Result<std::sync::Arc<std::sync::atomic::AtomicBool>, &'static str> {
        if self.owner.as_ref().is_none_or(|(plugin, instance)| plugin != &operation.plugin || *instance != operation.instance) { return Err("wgpu-document-load.owner"); }
        if let Some((_, cancel)) = self.active.iter().find(|(key, _)| *key == operation) { return Ok(cancel.clone()); }
        if self.active.len() >= 64 { return Err("wgpu-document-load.capacity"); }
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.active.push((operation, cancel.clone()));
        Ok(cancel)
    }

    /// 🏁️ Retires one load and records only a confirmed successful result.
    pub fn finish(&mut self, operation: &DocumentLoadOperation, committed: bool) -> bool {
        let Some(index) = self.active.iter().position(|(key, _)| key == operation) else { return false; };
        let cancelled = self.active.remove(index).1.load(std::sync::atomic::Ordering::Acquire);
        if committed {
            if self.committed.len() == 64 { self.committed.pop_front(); }
            self.committed.push_back(operation.clone());
        }
        cancelled
    }
}

/// 📥️ Holds the unprocessed effects until this exact document load completes.
pub enum DeferredDocumentLoad {
    Queued {
        pack: Vec<u8>,
        spr: Vec<u8>,
        origin: Option<semio_framework::kernel::HostEffectOrigin>,
        following: DeferredHostEffects,
    },
    Loading {
        completion: std::sync::mpsc::Receiver<Result<(), semio_renderer_wgpu_program_bridge::ProgramFault>>,
        operation: Option<DocumentLoadOperation>,
        following: DeferredHostEffects,
    },
}

/// 📮️ One queued action and the exact instance that emitted it, when it has a guest owner.
#[derive(Clone, Debug)]
pub struct DeferredAction { pub action: ActionDescriptor, pub owner: Option<(String, u32)>, pub cause: Option<u64>, pub world_nudge: Option<WorldNudgeWitness>, pub window_blur: Option<WindowBlurWitness>, pub dialog_origin: Option<semio_renderer_wgpu_shell_chrome_state::ChromeDialogOrigin> }

/// 🪟️ The exact mounted window and program that accepted focus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowBlurWitness { pub window_id: String, pub mount: String, pub owner: (String, u32, String), pub controller: String }

/// 🪪️ The retained scene and concrete control mount that accepted a keyboard move.
#[derive(Clone, Debug)]
pub struct WorldNudgeWitness { pub scene: semio_renderer_wgpu_contracts::ScenePointerTarget, pub window_id: String, pub mount: String }

/// ⏱️ The trailing edge of one keyboard selection move.
pub const WORLD_NUDGE_BURST_MS: f64 = 300.0;

/// ⏱️ One selection-bound trailing-edge keyboard move.
#[derive(Clone, Debug)]
pub struct WorldNudgeBurst { pub witness: WorldNudgeWitness, pub owner: (String, u32), pub controller: String, pub mode: String, pub ids: Vec<String>, pub delta: [f64; 3], pub due_ms: f64 }

impl WorldNudgeBurst {
    pub fn same_target(&self, other: &Self) -> bool {
        self.witness.scene.same_component_host(&other.witness.scene) && self.witness.window_id == other.witness.window_id && self.witness.mount == other.witness.mount && self.owner == other.owner && self.controller == other.controller && self.mode == other.mode && self.ids == other.ids
    }
    pub fn into_deferred(self) -> Option<DeferredAction> {
        if self.delta.iter().all(|value| *value == 0.0) { return None; }
        let action = ActionDescriptor { controller_id: self.controller, action: "translateSelection".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "surfaceId": self.witness.scene.surface_id.clone(), "windowId": self.witness.window_id.clone(), "mode": self.mode, "ids": self.ids, "dx": self.delta[0], "dy": self.delta[1], "dz": self.delta[2] }) };
        Some(DeferredAction { action, owner: Some(self.owner), cause: None, world_nudge: Some(self.witness), window_blur: None, dialog_origin: None })
    }
}

/// 📬️ Ordered shell actions, retaining guest ownership until dispatch; delayed ones wait apart until they are due.
#[derive(Default)]
pub struct DeferredActions(Vec<DeferredAction>, Vec<(f64, DeferredAction)>, Option<WorldNudgeBurst>);
impl DeferredActions {
    pub fn push(&mut self, action: ActionDescriptor) { self.push_caused(action, None, None); }
    pub fn push_owned(&mut self, action: ActionDescriptor, owner: (String, u32)) { self.push_caused(action, Some(owner), None); }
    pub fn push_window_blur(&mut self, action: ActionDescriptor, witness: WindowBlurWitness) {
        let owner = Some((witness.owner.0.clone(), witness.owner.1));
        self.0.push(DeferredAction { action, owner, cause: None, world_nudge: None, window_blur: Some(witness), dialog_origin: None });
    }
    pub fn push_dialog(&mut self, action: ActionDescriptor, origin: Option<semio_renderer_wgpu_shell_chrome_state::ChromeDialogOrigin>) {
        let owner = origin.as_ref().map(|origin| origin.owner.clone());
        self.0.push(DeferredAction { action, owner, cause: None, world_nudge: None, window_blur: None, dialog_origin: origin });
    }
    pub fn push_caused(&mut self, action: ActionDescriptor, owner: Option<(String, u32)>, cause: Option<u64>) { self.0.push(DeferredAction { action, owner, cause, world_nudge: None, window_blur: None, dialog_origin: None }); }
    pub fn extend(&mut self, actions: impl IntoIterator<Item = ActionDescriptor>) { for action in actions { self.push(action); } }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn len(&self) -> usize { self.0.len() }
    pub fn clear(&mut self) { self.0.clear(); self.1.clear(); self.2 = None; }
    /// ⏲️ Holds an action back until the wall clock reaches `due_ms`.
    pub fn push_at(&mut self, due_ms: f64, action: ActionDescriptor, owner: Option<(String, u32)>, cause: Option<u64>) { self.1.push((due_ms, DeferredAction { action, owner, cause, world_nudge: None, window_blur: None, dialog_origin: None })); }
    /// 📤️ Takes the queued actions for dispatch; delayed ones stay.
    pub fn take_ready(&mut self) -> Vec<DeferredAction> { std::mem::take(&mut self.0) }
    /// ⏰️ When the earliest delayed action is due.
    pub fn next_due_ms(&self) -> Option<f64> { self.1.iter().map(|(due, _)| *due).chain(self.2.iter().map(|burst| burst.due_ms)).min_by(f64::total_cmp) }
    pub fn push_world_nudge(&mut self, next: WorldNudgeBurst) -> bool {
        let flushed = if self.2.as_ref().is_some_and(|current| !current.same_target(&next) || current.due_ms <= next.due_ms - WORLD_NUDGE_BURST_MS || current.delta.iter().zip(next.delta).any(|(value, delta)| !(value + delta).is_finite())) { self.flush_world_nudge() } else { false };
        if let Some(current) = &mut self.2 {
            for (value, delta) in current.delta.iter_mut().zip(next.delta) { *value += delta; }
            current.due_ms = next.due_ms;
        } else { self.2 = Some(next); }
        flushed
    }
    pub fn flush_world_nudge(&mut self) -> bool {
        if let Some(action) = self.2.take().and_then(WorldNudgeBurst::into_deferred) { self.0.push(action); true } else { false }
    }
    /// 🛎️ Queues every delayed action that is due at `now_ms`, in the order they were raised.
    pub fn promote_due(&mut self, now_ms: f64) {
        if self.2.as_ref().is_some_and(|burst| burst.due_ms <= now_ms) { self.flush_world_nudge(); }
        let (due, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut self.1).into_iter().partition(|(due, _)| *due <= now_ms);
        self.0.extend(due.into_iter().map(|(_, action)| action));
        self.1 = waiting;
    }
    pub fn pop(&mut self) -> Option<DeferredAction> { self.0.pop() }
    pub fn first(&self) -> Option<&ActionDescriptor> { self.0.first().map(|entry| &entry.action) }
    pub fn last(&self) -> Option<&ActionDescriptor> { self.0.last().map(|entry| &entry.action) }
    pub fn iter(&self) -> impl Iterator<Item = &ActionDescriptor> { self.0.iter().map(|entry| &entry.action) }
}
impl IntoIterator for DeferredActions {
    type Item = DeferredAction;
    type IntoIter = std::vec::IntoIter<DeferredAction>;
    fn into_iter(self) -> Self::IntoIter { self.0.into_iter() }
}
impl std::ops::Index<usize> for DeferredActions {
    type Output = ActionDescriptor;
    fn index(&self, index: usize) -> &Self::Output { &self.0[index].action }
}

/// 🪟️ A close waits for the mounted guest to receive retirement for this exact pane.
pub struct DeferredWindowClose {
    pub window_id: String,
    pub window_kind_id: String,
    pub mount_id: String,
    pub owner: (String, u32, String),
    pub control_id: String,
}

/// 🫀️ `SettleState`: the settle lane: deferred actions, owed refresh scope, the pump and pending shell I/O.
///
/// Fields keep the names they had on the former `ShellState`; the composer owns one value of this struct as `settle`.
pub struct SettleState {
    pub deferred_actions: DeferredActions,
    pub deferred_window_closes: std::collections::VecDeque<DeferredWindowClose>,
    pub deferred_document_load: Option<DeferredDocumentLoad>,
    pub held_host_continuation: Option<DeferredHostEffects>,
    pub held_host_effects: VecDeque<DeferredHostEffects>,
    #[cfg(not(target_arch = "wasm32"))]
    pub background_checkouts: Vec<semio_renderer_wgpu_program_bridge::NativeBackgroundCheckout>,
    pub document_load_operations: DocumentLoadOperations,
    /// 🖐️ Touch gestures the frame recognised on its own clock (a held finger reached its long-press deadline): offered to the plugin and answered on the settle lane, because the frame build cannot await.
    pub touch_gestures: Vec<(semio_renderer_wgpu_contracts::ScenePointerTarget, semio_framework::ShellTouchGesture, f32, f32)>,
    /// 🌪️ Held fingers of a world surface that reached the vortex-suggestions hold (React's `createLongPressV1`): answered on the settle lane.
    pub suggestion_holds: Vec<(semio_renderer_wgpu_contracts::ScenePointerTarget, f32, f32)>,
    /// ✊️ Retained canvas owners and their held points, each still owing its context menu.
    pub context_holds: Vec<(semio_renderer_wgpu_contracts::ScenePointerTarget, f32, f32)>,
    /// 🔁️ Guards `flush_deferred_actions`'s convergence loop against re-entry: a nested flush (one a
    /// dispatched action itself asks for) stays a plain drain so the outer loop keeps the single
    /// authority over how many times the window bodies are re-entered.
    pub settling: bool,
    /// 🐢️ The union of every [`UiDirtyScope`] declared since the last refresh pass drained it — this
    /// shell's half of React's `createUiRefreshCoalescerV1` owed slot. Producers (a dispatched
    /// action's `InvocationResult::ui_scope`, a command's, an extension answer's, plus whatever the
    /// HOST dirtied by applying that pass's own effects) only DECLARE dirt here. A refresh takes
    /// its scope at admission. Starts [`UiDirtyScope::None`], so a refresh nobody owes anything to
    /// re-renders nothing at all.
    pub owed_refresh_scope: UiDirtyScope,
    /// 🫀️ The runtime-owned settle lane's shell half — see [`ShellSettlePump`]. Producers only ARM it
    /// ([`Self::owe_settle`]); the frame loop is the one caller of [`Self::settle_pump_step`].
    pub settle_pump: ShellSettlePump,
    #[cfg(not(target_arch = "wasm32"))]
    pub shell_io_pending: std::collections::VecDeque<PendingShellIo>,
}
