//! ⏯️ The read-only `previewEval` tool run (`📋️tool-run-contract.md` §2.4, §3.7): its declaration, the
//! observation and scheduling laws over the retained [`FlowEvalSession`], the surface-owned run link and
//! the run job. The hop and status transport it drives lives in the parent `🧵️preview-eval` module.

use semio_framework_job_publication::{RetainedJobPublication,JobPublicationKind};
use super::*;

/// ⏯️ The tool id of the read-only preview evaluation run on both surfaces.
pub const PREVIEW_EVAL_TOOL_ID: &str = "previewEval";

/// 🚪️ The refusal code of a preview-evaluation hop that reaches a session already closing.
pub const PREVIEW_EVAL_SESSION_CLOSING: &str = "generation3d.preview.session-closing";

/// 📣️ The localized notices of the preview evaluation's refusals (design §20.12), declared by the editor.
pub fn preview_eval_fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 1]> = std::sync::LazyLock::new(|| [(PREVIEW_EVAL_SESSION_CLOSING, LocalizedLabel::native("The preview is closing; try again.", "Die Vorschau wird geschlossen; bitte erneut versuchen."))]);
    &*NOTICES
}

fn preview_eval_session_closing() -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(PREVIEW_EVAL_SESSION_CLOSING), "the preview evaluation session is closing")
}

/// 📜️ Source of record of the run's declaration (`🔣️.json` beside this file).
pub const PREVIEW_EVAL_RUN_RECORD_JSON: &str = include_str!("../🔣️.json");

/// 🪜️ The two stages of one preview evaluation, in declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewEvalRunStage {
    Evaluate,
    Tessellate,
}

impl PreviewEvalRunStage {
    pub const ALL: [Self; 2] = [Self::Evaluate, Self::Tessellate];

    pub fn index(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Evaluate => "evaluate",
            Self::Tessellate => "tessellate",
        }
    }
}

/// 🔢️ The run's counters, in declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewEvalRunCounter {
    Evaluated,
    Failed,
    Blocked,
    Tessellated,
    Hops,
}

impl PreviewEvalRunCounter {
    pub const ALL: [Self; 5] = [Self::Evaluated, Self::Failed, Self::Blocked, Self::Tessellated, Self::Hops];

    pub fn index(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Evaluated => "evaluated",
            Self::Failed => "failed",
            Self::Blocked => "blocked",
            Self::Tessellated => "tessellated",
            Self::Hops => "hops",
        }
    }
}

/// 🗒️ Why a node carries its verdict, and the settle steps; `code` is the declaration index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PreviewEvalRunReason {
    Queued,
    Computing,
    Evaluated,
    Blocked,
    Failed,
    Tessellating,
    Tessellated,
    MeshDiagnostics,
    MeshMissing,
    Settled,
    SettledWithFailures,
    ExtensionFault,
}

impl PreviewEvalRunReason {
    pub const ALL: [Self; 12] = [Self::Queued, Self::Computing, Self::Evaluated, Self::Blocked, Self::Failed, Self::Tessellating, Self::Tessellated, Self::MeshDiagnostics, Self::MeshMissing, Self::Settled, Self::SettledWithFailures, Self::ExtensionFault];

    pub fn code(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Computing => "computing",
            Self::Evaluated => "evaluated",
            Self::Blocked => "blocked",
            Self::Failed => "failed",
            Self::Tessellating => "tessellating",
            Self::Tessellated => "tessellated",
            Self::MeshDiagnostics => "meshDiagnostics",
            Self::MeshMissing => "meshMissing",
            Self::Settled => "settled",
            Self::SettledWithFailures => "settledWithFailures",
            Self::ExtensionFault => "extensionFault",
        }
    }

    pub fn verdict(self) -> ToolRunVerdict {
        match self {
            Self::Queued | Self::Computing | Self::Tessellating => ToolRunVerdict::Testing,
            Self::Evaluated | Self::Tessellated | Self::Settled => ToolRunVerdict::Success,
            Self::Blocked | Self::MeshDiagnostics | Self::MeshMissing | Self::SettledWithFailures => ToolRunVerdict::Warning,
            Self::Failed | Self::ExtensionFault => ToolRunVerdict::Danger,
        }
    }
}

fn preview_eval_run_record() -> serde_json::Value {
    serde_json::from_str(PREVIEW_EVAL_RUN_RECORD_JSON).expect("the preview evaluation run record is valid JSON")
}

/// ⏯️ The run declaration, deserialized from the source of record: read-only; a document or settings
/// change restarts it, because an evaluation of a moved graph is a different result and the session's
/// incremental baseline makes the restart cost only the dirty nodes.
pub fn preview_eval_run_definition() -> ToolRunDefinition {
    serde_json::from_value(preview_eval_run_record()["definition"].clone()).expect("the preview evaluation run definition matches the tool run schema")
}

/// 🛠️ The `previewEval` tool: declared on the app, referenced by no mode, started by the surface.
pub fn preview_eval_tool_definition() -> ToolDefinition {
    let record = preview_eval_run_record();
    let label: LocalizedLabel = serde_json::from_value(record["label"].clone()).expect("the preview evaluation tool label is a localized label");
    let icon = record["iconId"].as_str().unwrap_or_default().to_string();
    ToolDefinition { run: Some(preview_eval_run_definition()), ..::semio_framework_async::poll::resolve_ready(ToolDefinition::new(PREVIEW_EVAL_TOOL_ID, label, icon.as_str())) }
}

/// 🪪️ The trace entity of one flow node: FNV-1a 64 of its id's UTF-8 bytes, so a node graph in any
/// language highlights the node a trace record names without a lookup table.
pub fn preview_eval_node_entity(node_id: &str) -> u64 {
    node_id.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// 🧊️ What the session holds for one preview geometry handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewEvalMeshState {
    Ready,
    Diagnostics,
    Pending,
}

/// 🔎️ One observation of the evaluation: every node's reason plus the preview mesh census.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PreviewEvalObservation {
    pub nodes: BTreeMap<String, PreviewEvalRunReason>,
    pub meshes: u64,
    pub tessellated: u64,
    pub clean: bool,
}

impl PreviewEvalObservation {
    pub fn count(&self, reason: PreviewEvalRunReason) -> u64 {
        self.nodes.values().filter(|candidate| **candidate == reason).count() as u64
    }

    /// 🪜️ The stage the run is IN: nodes are still being evaluated while any of them is queued or
    /// computing, or while the evaluation has produced no preview mesh at all; anything else has
    /// reached tessellation and stays there.
    ///
    /// ⚖️ `meshes == tessellated` used to answer `Evaluate`, which is true of a run that has not
    /// reached a mesh yet (`0 == 0`) and equally true of a run whose every mesh is DONE — so the
    /// stage fell back to the first one at the exact moment the run converged, and the Tool runs
    /// pill read `Finalized · Evaluating nodes (1/2)` over a finished evaluation on 6027 at 23:06
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). A terminal run shows its TERMINAL stage.
    pub fn stage(&self) -> PreviewEvalRunStage {
        if self.nodes.values().any(|reason| matches!(reason, PreviewEvalRunReason::Queued | PreviewEvalRunReason::Computing)) || self.meshes == 0 {
            PreviewEvalRunStage::Evaluate
        } else {
            PreviewEvalRunStage::Tessellate
        }
    }

    /// 📊️ Settled nodes plus tessellated meshes of all nodes plus all known meshes.
    pub fn progress(&self) -> (u64, u64) {
        let settled = self.nodes.values().filter(|reason| !matches!(reason, PreviewEvalRunReason::Queued | PreviewEvalRunReason::Computing)).count() as u64;
        (settled + self.tessellated, self.nodes.len() as u64 + self.meshes)
    }
}

/// 🔎️ Reads one observation off the session's published per-widget status and evaluation — pure, so
/// the verdict law is a fixture table. A preview widget that evaluated refines into its meshes:
/// diagnostics warn, all ready succeed, otherwise it is still tessellating, or missing once `settled`.
///
/// ⚖️ The census counts EVERY geometry-bearing channel item, because the preview publishes exactly one
/// mesh per such item ([`preview_mesh_role`]). An inline point or vector marker carries no kernel
/// handle — [`collect_preview_channel_items`] mints it with an empty one and [`point_marker_mesh`]
/// builds it without a kernel round-trip — so it is READY the moment it is observed. Skipping the
/// handle-less items made the pill disagree with the geometry on screen: the hex column delivers a
/// wire, a vector and a solid and the pill counted `2 meshes tessellated` on 6027 at 23:06
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
pub fn observe_preview_eval(status_json: &str, eval_json: &str, preview_widget_ids: &[String], mesh_state: impl Fn(&str) -> PreviewEvalMeshState, settled: bool) -> PreviewEvalObservation {
    let mut observation = PreviewEvalObservation::default();
    let Ok(status) = semio_framework_pack_json::parse(status_json, semio_framework_pack_json::JsonMemberPolicy::Reject) else { return observation };
    let Some(widgets) = status.as_object() else { return observation };
    let eval = semio_framework_pack_json::parse(eval_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|_| semio_framework_pack_json::Value::Object(semio_framework_pack_json::Object::new()));
    let mut clean = true;
    for (widget_id, entry) in widgets.iter() {
        let mut reason = match entry.get("status").and_then(semio_framework_pack_json::Value::as_str) {
            Some("ok") => PreviewEvalRunReason::Evaluated,
            Some("computing") => PreviewEvalRunReason::Computing,
            Some("error") => PreviewEvalRunReason::Failed,
            Some("blocked") => PreviewEvalRunReason::Blocked,
            _ => PreviewEvalRunReason::Queued,
        };
        if reason == PreviewEvalRunReason::Evaluated && preview_widget_ids.iter().any(|id| id == widget_id) {
            let states: Vec<PreviewEvalMeshState> = preview_viewport_items_for_widget(&eval, widget_id).into_iter().map(|item| if item.handle.is_empty() { PreviewEvalMeshState::Ready } else { mesh_state(&item.handle) }).collect();
            observation.meshes += states.len() as u64;
            observation.tessellated += states.iter().filter(|state| **state == PreviewEvalMeshState::Ready).count() as u64;
            reason = if states.is_empty() {
                reason
            } else if states.contains(&PreviewEvalMeshState::Diagnostics) {
                PreviewEvalRunReason::MeshDiagnostics
            } else if states.iter().all(|state| *state == PreviewEvalMeshState::Ready) {
                PreviewEvalRunReason::Tessellated
            } else if settled {
                PreviewEvalRunReason::MeshMissing
            } else {
                PreviewEvalRunReason::Tessellating
            };
        }
        clean &= matches!(reason, PreviewEvalRunReason::Evaluated | PreviewEvalRunReason::Tessellated);
        observation.nodes.insert(widget_id.to_string(), reason);
    }
    observation.clean = clean && !observation.nodes.is_empty();
    observation
}

fn preview_eval_mesh_state(session: &FlowEvalSession, handle: &str) -> PreviewEvalMeshState {
    if session.preview_diagnostics(handle).is_some() || session.preview_tessellate_current_failed(handle) {
        PreviewEvalMeshState::Diagnostics
    } else if session.preview_tessellate_current_ready(handle) {
        PreviewEvalMeshState::Ready
    } else {
        PreviewEvalMeshState::Pending
    }
}

/// 🦶️ What the run does next with the attached preview windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewEvalHop {
    /// ⏱️ The window at this roster index owes an evaluation hop nothing is chasing.
    Dispatch(usize),
    /// ⏳️ A dispatched hop or an extension answer is still outstanding.
    Wait,
    /// 🏁️ No window owes or awaits anything.
    Settled,
}

/// 🦶️ The scheduling law, read off the per-window latches the hops and answers maintain.
pub fn next_preview_eval_hop(session: &FlowEvalSession, windows: &[(String, &'static str)]) -> PreviewEvalHop {
    if let Some(index) = windows.iter().position(|(window_id, _)| session.window_tick_owed(window_id)) {
        return PreviewEvalHop::Dispatch(index);
    }
    if windows.iter().any(|(window_id, _)| session.window_tick_is_armed(window_id) || session.window_extensions_in_flight(window_id) > 0) {
        PreviewEvalHop::Wait
    } else {
        PreviewEvalHop::Settled
    }
}

/// 🔗 The surface-owned half of the run, held by the instance operation owner beside the session: the
/// attached preview roster the job schedules over, the live job's port its folds wake, and the run
/// generation the last evaluation settled under.
#[derive(Default)]
pub struct PreviewEvalRunLink {
    pub(crate) windows: Vec<(String, &'static str)>,
    pub(crate) port: Option<ToolRunJobPort>,
    pub(crate) settled: Option<(u64, u32)>,
    pub(crate) restart_owed: bool,
    cancellation_work: PreviewCancellationWork,
    /// ⏯️ The run action this link has asked for and not yet seen answered, with the run identity it
    /// named. A run action is a REQUEST — the host takes several `pending_effects` polls to turn one
    /// into a run state — so without this latch a surface re-reads the same unpaid debt on every
    /// refresh and asks again, which is how one quiet boot spent three starts in 500 ms and one busy
    /// session spent 1 053. The identity is what keeps the latch from becoming a deadlock: an action
    /// that named a generation the ledger has already moved past is refused as stale, and only a
    /// request addressed to the CURRENT identity is still worth waiting for
    /// (`📓️preview-rearm-after-inspector-edit-2026-09-14.md`).
    pub(crate) requested: Option<(PreviewEvalRunRequest, Option<(u64, u32)>)>,
    /// 🧹️ The run whose job currently OWNS this link. A start retires the previous entry, so the old
    /// job's `close_step` runs AFTER the new job has already installed its own port and reset
    /// [`Self::settled`] — and a closing job that reads the new run's markers as its own quiesces the
    /// session it was never running, which paints the fresh preview `cancelled` and empties it. The
    /// closing job compares its own run id against this before touching anything
    /// (`📓️preview-rearm-after-inspector-edit-2026-09-14.md`).
    pub(crate) job_run: Option<u64>,
    pub(crate) job_identity: Option<ToolRunIdentity>,
    /// 🧾️ The document the previews were last owed for. `None` until the first poll, so a boot owes
    /// nothing extra; a move owes every attached window exactly one fresh evaluation, whichever route
    /// moved it.
    pub(crate) document: Option<PreviewEvalDocumentStamp>,
    /// 🧭️ The unserved node kinds the host was last asked to activate extensions for, with the flow registry generation that answered them. A poll that finds the same kinds under the same generation asks nothing, so a parked document costs one request per generation instead of one per refresh; a moved generation (an extension mounted, another still missing) or a changed kind set asks again, and a servable graph clears it.
    pub(crate) activation_asked: Option<(u64, Vec<String>)>,
}

/// 🧾️ What an evaluation is computed from, read off the poll's committed inputs and independent of the
/// route that changed them: the content revision of the applied document-edit stack, and the
/// provisional (scrub) generation.
///
/// 🐛️ `undo` and `redo` are FRAMEWORK-RESERVED, intercepted before `dispatch_action` reaches the app,
/// so the emit route ([`owe_attached_previews_for_mutations`](super::owe_attached_previews_for_mutations))
/// never sees them: `mod+z` rewound the document and the preview kept the undone geometry
/// (`📓️react-final-sweep-2026-09-15.md` §7.1). The content revision folds exactly the applied edit
/// ids and the checkpoint, so a gesture's edit, an undo, a redo, `revertToCommand` and a checkpoint
/// checkout all move it, and a poll — which carries no history projection — can still read it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PreviewEvalDocumentStamp {
    pub content_revision: [u8; 32],
    pub provisional_generation: u64,
}

/// ⏯️ A run action a surface has asked the host for, and the reading of the document's `ToolRunView`
/// that answers it. Deliberately not "the view changed": an unrelated generation bump would clear a
/// latch whose request is still outstanding, and the point of the latch is to survive exactly that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PreviewEvalRunRequest {
    /// ▶️ Answered once the view reports a run that is no longer startable.
    Start,
    /// 🏁️ Answered once the view reports the complete run it named is complete no longer.
    Finalize,
}

impl PreviewEvalRunRequest {
    fn answered_by(self, state: Option<ToolRunState>) -> bool {
        match self {
            Self::Start => !matches!(state, None | Some(ToolRunState::Finalized | ToolRunState::Aborted | ToolRunState::Faulted)),
            Self::Finalize => state != Some(ToolRunState::Complete),
        }
    }
}

/// 🧯️ The parked extension work a run's release hop owes a cancellation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PreviewCancellationWork {
    pub brep_evaluation: bool,
    pub brep_tessellation: bool,
    pub math: bool,
}

impl PreviewEvalRunLink {
    /// 🧮️ Records work actually emitted by this preview run for its release hop.
    pub fn note_evaluation_invocations(&mut self, invocations: &[semio_plugin::ExtensionInvocation]) {
        if invocations.is_empty() { return; }
        let installed = semio_os_flow::registry::installed_flow_extensions_shared();
        let address = |id: &str| installed.iter().find(|info| info.id == id).and_then(|info| info.plugin_id.as_deref());
        let (brep, math) = (address("brep"), address("math"));
        for invocation in invocations {
            let actor = Some(invocation.extension_id.as_str());
            self.cancellation_work.brep_evaluation |= actor == brep && invocation.capability == "evaluate";
            self.cancellation_work.brep_tessellation |= actor == brep && invocation.capability == "tessellate";
            self.cancellation_work.math |= actor == math && invocation.capability == "evaluate";
        }
    }

    /// 🪪️ Returns the full run identity that currently owns this link.
    pub fn active_identity(&self) -> Option<ToolRunIdentity> { self.job_identity }

    pub fn attach_port(&mut self, port: ToolRunJobPort) { self.port = Some(port); }

    pub fn windows(&self) -> &[(String, &'static str)] {
        &self.windows
    }

    /// ⏰️ Wakes the live run job, if any — every fold that changed the session calls it.
    pub fn wake(&self) {
        if let Some(port) = self.port.as_ref() {
            port.wake();
        }
    }

    /// 🧹️ Whether the job of `run` is still the one this link belongs to.
    pub(crate) fn owned_by(&self, run: u64) -> bool {
        self.job_run == Some(run)
    }

    fn attach_windows(&mut self, windows: &[(&str, &'static str)]) -> bool {
        let moved = self.windows.len() != windows.len() || self.windows.iter().zip(windows).any(|(held, attached)| held.0 != attached.0 || held.1 != attached.1);
        if moved { self.windows = windows.iter().map(|(window_id, kind)| ((*window_id).to_string(), *kind)).collect(); }
        moved
    }
}

/// 🧳️ What the run needs from a surface's retained instance operation owner.
pub trait PreviewEvalRunOwner: std::any::Any + Send {
    fn preview_eval_parts(&mut self) -> Option<(&mut FlowEvalSession, &mut PreviewEvalRunLink)>;
    fn preview_eval_proof_bytes() -> usize;
    fn preview_eval_started(&mut self);
    fn preview_eval_awaiting(&self, revision: [u8; 32], run: (u64, u32)) -> bool;
    fn preview_eval_settled(&mut self, revision: [u8; 32], run: (u64, u32), successful: bool);
}

/// 🎟️ The grant the run's latch bookkeeping runs under outside a job turn (the poll and the run start).
pub(crate) const PREVIEW_EVAL_BOOKKEEPING_GRANT: semio_framework_value::RetainedCloneGrant = semio_framework_value::RetainedCloneGrant { maximum_items: 8, maximum_copy_bytes: 65_536, maximum_capacity_bytes: 65_536, maximum_release_bytes: 65_536, maximum_depth: 64 };

pub(crate) fn run_action_effect(action: &str, args: semio_framework_value::DslValue) -> Effect {
    Effect::DispatchAction { req: semio_plugin::RequestId(PREVIEW_EVAL_HOP_REQUEST), action: action.into(), args: Some(args), delay_ms: 0 }
}

/// 🧭️ The typed requests that park a document on its unserved kinds: one [`Effect::PublishEvent`] on [`semio_os_flow::ON_DEMAND_REQUEST_TOPIC`] per namespace, carrying the UTF-8 JSON `{"kind":"node-kind","nodeKind":…}` the host's on-demand activator admits (`$defs.onDemandRequest`). The Rust twin of the kernel's `nodeKindRequests`; the flow editor's `on_demand_effects` is the same projection for its own surface.
pub fn on_demand_effects(unserved: &[String]) -> Vec<Effect> {
    semio_os_flow::on_demand_node_kind_requests(unserved).into_iter().map(|request| Effect::PublishEvent { topic: semio_os_flow::ON_DEMAND_REQUEST_TOPIC.into(), payload: request.into_bytes() }).collect()
}

/// 🧭️ What a surface's `pending_effects` owes the host while an attached preview parks on `unserved` node kinds (empty when no window is attached or the graph is servable): the activation requests of [`on_demand_effects`], once per registry generation and kind set ([`PreviewEvalRunLink::activation_asked`]). The window stays parked, never faulted; the activated extension's contributions push moves the generation, owes every attached preview an evaluation and the run starts by itself.
pub fn on_demand_run_effects(link: &mut PreviewEvalRunLink, unserved: Vec<String>) -> Vec<Effect> {
    let asked = (!unserved.is_empty()).then(|| (semio_os_flow::flow_extension_registry_generation(), unserved));
    if link.activation_asked == asked {
        return Vec::new();
    }
    link.activation_asked = asked.clone();
    asked.map(|(_, unserved)| on_demand_effects(&unserved)).unwrap_or_default()
}

/// 🚦️ What a surface's `pending_effects` owes the run: a start once a window owes an evaluation, a finalize of a complete run whose inputs moved. Only a moved roster, document or owed window wakes a parked job.
pub fn preview_eval_run_effects(session: &mut FlowEvalSession, link: &mut PreviewEvalRunLink, windows: &[(&str, &'static str)], run: Option<semio_plugin::ToolRunPollView<'_>>, servable: bool, document: PreviewEvalDocumentStamp) -> Vec<Effect> {
    let identifiers = windows.iter().map(|(window_id, _)| *window_id).collect::<Vec<_>>();
    let mut cursor = 0;
    let mut retained = false;
    for _ in 0..=identifiers.len().saturating_mul(4).saturating_add(8) {
        match session.retain_window_tick_latches(&identifiers, &mut cursor, PREVIEW_EVAL_BOOKKEEPING_GRANT) {
            Ok(semio_framework_value::retained_clone::RetainedCloneStep::Complete(_)) => {
                retained = true;
                break;
            }
            Ok(semio_framework_value::retained_clone::RetainedCloneStep::Progress(_)) => {}
            Err(_) => return Vec::new(),
        }
    }
    if !retained {
        return Vec::new();
    }
    let roster_moved = link.attach_windows(windows);
    if roster_moved || windows.iter().any(|(window_id, _)| session.window_tick_owed(window_id)) {
        link.wake();
    }
    if windows.is_empty() || !servable {
        link.document = Some(document);
        return Vec::new();
    }
    if link.document.is_some_and(|held| held != document) {
        for (window_id, _) in windows {
            if session.note_window_tick_outcome(window_id, true, PREVIEW_EVAL_BOOKKEEPING_GRANT).is_err() {
                return Vec::new();
            }
        }
        link.wake();
    }
    link.document = Some(document);
    let owed = windows.iter().any(|(window_id, _)| session.window_tick_owed(window_id));
    let run = run.filter(|run| run.tool_id == PREVIEW_EVAL_TOOL_ID);
    let state = run.map(|run| run.state);
    let identity = run.map(|run| (run.identity.id.run, run.identity.generation));
    if link.requested.is_some_and(|(requested, asked)| requested.answered_by(state) || asked.is_some_and(|asked| Some(asked) != identity)) {
        link.requested = None;
    }
    if link.requested.is_some() {
        return Vec::new();
    }
    let (request, effects) = match state {
        Some(ToolRunState::Complete) => {
            let run = run.expect("a complete run is present");
            link.restart_owed = owed;
            (Some((PreviewEvalRunRequest::Finalize, identity)), vec![run_action_effect(TOOL_RUN_FINALIZE_ACTION_ID, semio_framework_value::DslValue::object([(TOOL_RUN_ARG_RUN_ID.to_string(), semio_framework_value::DslValue::String(run.identity.id.run.to_string())), (TOOL_RUN_ARG_GENERATION.to_string(), semio_framework_value::DslValue::uint(u64::from(run.identity.generation)))]))])
        }
        None | Some(ToolRunState::Finalized | ToolRunState::Aborted | ToolRunState::Faulted) if owed || link.restart_owed => {
            link.restart_owed = false;
            (Some((PreviewEvalRunRequest::Start, identity)), vec![run_action_effect(TOOL_RUN_START_ACTION_ID, semio_framework_value::DslValue::object([(TOOL_RUN_ARG_TOOL_ID.to_string(), semio_framework_value::DslValue::String(PREVIEW_EVAL_TOOL_ID.into()))]))])
        }
        _ => (None, Vec::new()),
    };
    link.requested = request;
    effects
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PreviewEvalRunPhase {
    Running,
    Complete,
}

/// ⏯️ The `previewEval` run job (contract §3.7). One unit of fuel is one evaluation hop handed to the
/// host; between hops the job waits on its port, so a paused run's single step advances exactly one
/// hop and a run waiting on the geometry kernel costs no turn. Each step re-observes the session and
/// upserts a trace record for every node whose reason changed; the run completes once no attached
/// window owes or awaits anything. Closing quiesces the session and releases outstanding kernel work.
pub struct PreviewEvalRunJob<O: PreviewEvalRunOwner> {
    owner: ArtifactInstanceOperationOwnerHandle,
    port: ToolRunJobPort,
    identity: ToolRunIdentity,
    writer: ToolRunTickWriter,
    preview_widget_ids: Vec<String>,
    observed: BTreeMap<String, PreviewEvalRunReason>,
    observation: PreviewEvalObservation,
    hops: u64,
    faulted: bool,
    proof_started: bool,
    proof_pending: bool,
    phase: PreviewEvalRunPhase,
    closing: bool,
    released: bool,
    cancellation_drained: bool,
    publication: semio_framework_job_publication::RetainedJobPublication,
    publishing: Option<semio_framework_job_publication::JobPublicationKind>,
    source: Vec<u8>,
    delivered: bool,
    owner_type: std::marker::PhantomData<fn() -> O>,
}

fn preview_cancellation_demand(session: &FlowEvalSession, body: usize) -> Result<Option<semio_framework_value::RetirementDemand>, semio_framework_value::ValueError> {
    if session.preview_cancellation_terminal_is_empty() { Ok(None) } else { session.next_preview_cancellation_demands(body).map(Some) }
}

impl<O: PreviewEvalRunOwner> PreviewEvalRunJob<O> {
    /// 🧳️ Attaches the job's port to the owner's link and owes every attached window one evaluation, so a
    /// fresh or restarted run always evaluates the document it was started on.
    pub fn new(owner: ArtifactInstanceOperationOwnerHandle, port: ToolRunJobPort, identity: ToolRunIdentity, preview_widget_ids: Vec<String>) -> Result<Self, Fault> {
        owner.with_mut::<O, _>(|held| {
            let (session, link) = held.preview_eval_parts().ok_or_else(preview_eval_session_closing)?;
            session.resume_preview_evaluation();
            for (window_id, _) in &link.windows {
                session.note_window_tick_outcome(window_id, true, PREVIEW_EVAL_BOOKKEEPING_GRANT).map_err(|error| Fault::from(error.to_string()))?;
            }
            link.port = Some(port.clone());
            link.settled = None;
            link.job_run = Some(identity.id.run);
            link.job_identity = Some(identity);
            Ok(())
        })?;
        Ok(Self {
            owner,
            port,
            identity,
            writer: ToolRunTickWriter::new(identity),
            preview_widget_ids,
            observed: BTreeMap::new(),
            observation: PreviewEvalObservation::default(),
            hops: 0,
            faulted: false,
            proof_started: O::preview_eval_proof_bytes() == 0,
            proof_pending: false,
            phase: PreviewEvalRunPhase::Running,
            closing: false,
            released: false,
            cancellation_drained: false,
            publication: semio_framework_job_publication::RetainedJobPublication::new(),
            publishing: None,
            source: Vec::new(),
            delivered: false,
            owner_type: std::marker::PhantomData,
        })
    }

    fn record(&mut self, observation: PreviewEvalObservation) {
        for key in self.observed.keys().filter(|widget_id| !observation.nodes.contains_key(*widget_id)).map(|widget_id| preview_eval_node_entity(widget_id)).collect::<Vec<_>>() {
            self.writer.retire(key);
        }
        for (widget_id, reason) in &observation.nodes {
            if self.observed.get(widget_id) != Some(reason) {
                let entity = preview_eval_node_entity(widget_id);
                self.writer.upsert(entity, reason.verdict(), reason.code(), ToolRunTraceSubject::Entity { entity });
            }
        }
        self.observed.clone_from(&observation.nodes);
        self.observation = observation;
    }

    fn progress(&self, state: ToolRunState) -> ToolRunProgress {
        let (completed, total) = self.observation.progress();
        let values = [
            self.observation.count(PreviewEvalRunReason::Evaluated) + self.observation.count(PreviewEvalRunReason::Tessellated) + self.observation.count(PreviewEvalRunReason::Tessellating) + self.observation.count(PreviewEvalRunReason::MeshDiagnostics) + self.observation.count(PreviewEvalRunReason::MeshMissing),
            self.observation.count(PreviewEvalRunReason::Failed),
            self.observation.count(PreviewEvalRunReason::Blocked),
            self.observation.tessellated,
            self.hops,
        ];
        ToolRunProgress {
            identity: self.identity,
            sequence: 0,
            state,
            stage: self.observation.stage().index(),
            completed,
            total: Some(total),
            counters: PreviewEvalRunCounter::ALL.iter().zip(values).map(|(counter, value)| ToolRunCounter { counter: counter.index(), value }).collect(),
            units_per_second: 0.0,
            conflicts: 0,
            steps: ToolRunStepRing::new(),
        }
    }

    fn settle(&mut self) {
        let failed = self.observation.count(PreviewEvalRunReason::Failed) + self.observation.count(PreviewEvalRunReason::Blocked) + self.observation.count(PreviewEvalRunReason::MeshMissing) + self.observation.count(PreviewEvalRunReason::MeshDiagnostics);
        let stage = self.observation.stage().index();
        let nodes = self.observation.nodes.len() as u64;
        let _ = if failed > 0 {
            self.writer.step(ToolRunStepKind::Warning, stage, PreviewEvalRunReason::SettledWithFailures.code(), None, &[ToolRunStepArg::Unsigned(failed), ToolRunStepArg::Unsigned(nodes)])
        } else {
            self.writer.step(ToolRunStepKind::Success, stage, PreviewEvalRunReason::Settled.code(), None, &[ToolRunStepArg::Unsigned(nodes), ToolRunStepArg::Unsigned(self.observation.tessellated)])
        };
        self.phase = PreviewEvalRunPhase::Complete;
    }

    fn stage_fault(&mut self, detail: &[u8]) {
        self.source.clear();
        self.source.extend_from_slice(detail);
        self.publishing = Some(semio_framework_job_publication::JobPublicationKind::Fault);
    }

    fn stage_emit(&mut self, state: ToolRunState) {
        self.writer.progress(self.progress(state));
        match self.writer.finish().and_then(|tick| tick.encode().ok()) {
            Some(bytes) => {
                self.source = bytes;
                self.publishing = Some(semio_framework_job_publication::JobPublicationKind::Preview);
            }
            None => self.stage_fault(b"generation-preview-eval.tick-encode"),
        }
    }

    fn close_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if self.released && !self.cancellation_drained {
            return match self.owner.with_mut::<O, _>(|held| {
                let (session, _) = held.preview_eval_parts().ok_or_else(preview_eval_session_closing)?;
                Ok(preview_cancellation_demand(session, body))
            }) {
                Ok(Ok(Some(demand))) => Ok(demand),
                Ok(Err(error)) => Err(error),
                Ok(Ok(None)) => Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() }),
                Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() }),
                Err(_) => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled, "preview evaluation owner unavailable during close")),
            };
        }
        if !self.publication.terminal_is_empty() {
            return self.publication.retirement_demands();
        }
        if self.delivered || !self.released {
            return Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() });
        }
        if self.source.capacity() != 0 {
            return Ok(semio_framework_value::RetirementDemand { release_bytes: self.source.capacity(), depth: 1, ..Default::default() });
        }
        Ok(Default::default())
    }
}

impl<O: PreviewEvalRunOwner> PreviewEvalRunJob<O> {
    /// 🛑️ Advances the session's preview cancellation one admitted step; `true` while it still drains. Nothing else drives it, so a cancelled preview never owed or dispatched another hop.
    fn drain_cancellation(&self, cx: &mut StepContext<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_job::OriginalTurnFailure> {
        let drained = self.owner.with_mut::<O, _>(|held| {
            let (session, _) = held.preview_eval_parts().ok_or_else(preview_eval_session_closing)?;
            if session.preview_cancellation_terminal_is_empty() {
                return Ok(Ok(None));
            }
            let demand = session.next_preview_cancellation_demands(cx.retained_grant().maximum_copy_bytes).map_err(|error| Fault::from(error.to_string()))?;
            Ok(semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| session.preview_cancellation_step(effect)).map(|step| Some(step.progress())))
        });
        match drained {
            Ok(step) => step,
            Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => Ok(Some(Default::default())),
            Err(_) => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled, "preview evaluation owner unavailable during cancellation").into()),
        }
    }
}

impl<O: PreviewEvalRunOwner> PreviewEvalRunJob<O> {
    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary.
    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        if !self.closing && self.drain_cancellation(cx)?.is_some() {
            return Ok(None);
        }
        if self.delivered {
            let demand = self.publication.retirement_demands()?;
            let publication = &mut self.publication;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| semio_framework_value::RetainedWorkPoll::Complete(publication.close_step(effect)))?;
            if self.publication.terminal_is_empty() {
                self.delivered = false;
                self.source = Vec::new();
            }
            return Ok(None);
        }
        if self.closing || cx.is_cancelled() {
            return JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into);
        }
        if !self.proof_started || self.proof_pending {
            let grant = cx.retained_grant();
            let copy = O::preview_eval_proof_bytes() + std::mem::size_of::<bool>() + std::mem::size_of::<Option<(u64, u32)>>();
            if cx.should_yield() || grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 { return Ok(None); }
            cx.consume_fuel(1);
            cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?;
            let identity = self.identity;
            let run = (identity.id.run, identity.generation);
            if !self.proof_started {
                let started = self.owner.with_mut::<O, _>(|held| {
                    let Some((_, link)) = held.preview_eval_parts() else { return Ok(false) };
                    if link.active_identity() != Some(identity) { return Ok(false); }
                    held.preview_eval_started();
                    Ok(true)
                });
                match started {
                    Ok(true) => self.proof_started = true,
                    Ok(false) => { self.proof_started = true; self.stage_fault(b"generation-preview-eval.owner-replaced"); },
                    Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => {},
                    Err(_) => { self.proof_started = true; self.stage_fault(b"generation-preview-eval.owner-fault"); },
                }
                return Ok(None);
            }
            let checked = self.owner.with_mut::<O, _>(|held| {
                let Some((_, link)) = held.preview_eval_parts() else { return Ok((false, None)) };
                if link.active_identity() != Some(identity) { return Err(Fault::from("generation3d-preview-run-replaced")); }
                if held.preview_eval_awaiting(identity.base_revision, run) { return Ok((true, None)); }
                let Some((session, link)) = held.preview_eval_parts() else { return Ok((false, None)) };
                if next_preview_eval_hop(session, &link.windows) != PreviewEvalHop::Settled { return Ok((false, None)); }
                let observation = observe_preview_eval(session.status_json(), session.eval_json(), &self.preview_widget_ids, |handle| preview_eval_mesh_state(session, handle), true);
                let fault = session.extension_evaluate_fault().is_some();
                let successful = observation.clean && observation.meshes > 0 && observation.meshes == observation.tessellated && !fault
                    && !session.preview_chain_status().working && session.preview_eval_status().in_flight == 0 && session.preview_tessellate_status().in_flight == 0;
                link.settled = Some(run);
                link.cancellation_work = PreviewCancellationWork::default();
                held.preview_eval_settled(identity.base_revision, run, successful);
                Ok((false, Some((observation, fault))))
            });
            match checked {
                Ok((false, Some((observation, fault)))) => {
                    self.proof_pending = false; self.record(observation); self.faulted = fault; self.settle(); self.stage_emit(ToolRunState::Complete);
                }
                Ok((true, None)) => self.port.wait(),
                Ok((false, None)) => self.proof_pending = false,
                Ok((true, Some(_))) => unreachable!("waiting cannot publish proof"),
                Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => {},
                Err(_) => { self.proof_pending = false; self.stage_fault(b"generation-preview-eval.owner-fault"); },
            }
            return Ok(None);
        }
        if let Some(kind) = self.publishing {
            let result = self.publication.advance_from_source(kind, &self.source, cx)?;
            if result.is_some() {
                self.delivered = true;
                self.publishing = None;
            }
            return Ok(result);
        }
        if self.phase == PreviewEvalRunPhase::Complete {
            return JobOutcomeBorrow::admit_complete(cx, None, None).map_err(Into::into);
        }
        let (port, preview_widget_ids, identity) = (self.port.clone(), &self.preview_widget_ids, self.identity);
        let grant = cx.retained_grant();
        let turn = self.owner.with_mut::<O, _>(|held| {
            let (session, link) = held.preview_eval_parts().ok_or_else(preview_eval_session_closing)?;
            let lifted = session.preview_cancelled();
            let resumed = session.resume_preview_evaluation();
            if lifted && resumed {
                for (window_id, _) in &link.windows {
                    session.note_window_tick_outcome(window_id, true, grant).map_err(|error| Fault::from(error.to_string()))?;
                }
            }
            let hop = if resumed { next_preview_eval_hop(session, &link.windows) } else { PreviewEvalHop::Wait };
            match hop {
                PreviewEvalHop::Dispatch(index) => {
                    let (window_id, kind) = &link.windows[index];
                    if session.arm_window_tick(window_id, grant).map_err(|error| Fault::from(error.to_string()))?.0 {
                        port.dispatch(tick_effect(window_id, kind));
                    }
                }
                PreviewEvalHop::Wait => port.wait(),
                PreviewEvalHop::Settled if O::preview_eval_proof_bytes() == 0 => {
                    link.settled = Some((identity.id.run, identity.generation));
                    link.cancellation_work = PreviewCancellationWork::default();
                }
                PreviewEvalHop::Settled => {}
            }
            if hop == PreviewEvalHop::Settled && O::preview_eval_proof_bytes() != 0 { return Ok((hop, None, false)); }
            let observation = observe_preview_eval(session.status_json(), session.eval_json(), preview_widget_ids, |handle| preview_eval_mesh_state(session, handle), hop == PreviewEvalHop::Settled);
            Ok((hop, Some(observation), session.extension_evaluate_fault().is_some()))
        });
        let (hop, observation, extension_fault) = match turn {
            Ok(turn) => turn,
            Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => return Ok(None),
            Err(_) => {
                self.stage_fault(b"generation-preview-eval.owner-fault");
                return Ok(None);
            }
        };
        if let Some(observation) = observation { self.record(observation); }
        if extension_fault && !self.faulted {
            let _ = self.writer.step(ToolRunStepKind::Danger, self.observation.stage().index(), PreviewEvalRunReason::ExtensionFault.code(), None, &[]);
        }
        self.faulted = extension_fault;
        match hop {
            PreviewEvalHop::Dispatch(_) => {
                self.hops += 1;
                cx.consume_fuel(1);
                self.stage_emit(ToolRunState::Running);
                Ok(None)
            }
            PreviewEvalHop::Settled => {
                if O::preview_eval_proof_bytes() != 0 { self.proof_pending = true; }
                else { self.settle(); self.stage_emit(ToolRunState::Complete); }
                Ok(None)
            }
            PreviewEvalHop::Wait if self.writer.is_empty() => Ok(None),
            PreviewEvalHop::Wait => {
                self.stage_emit(ToolRunState::Running);
                Ok(None)
            }
        }
    }
}

impl<O: PreviewEvalRunOwner> InteractiveJob for PreviewEvalRunJob<O> {
    fn step<'a>(&'a mut self,cx:&mut semio_framework_job::StepContext<'_>,_:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(cx))}

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, semio_framework_value::ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(None, None),
            _ => self.publication.borrow_outcome(descriptor),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands(0)?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, body: usize) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands(body)?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands(0)?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(self.close_demands(0)?.depth)
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        if cx.should_yield(){return Ok(semio_framework_job::InteractiveJobCloseStep::Pending{progress:Default::default()})}
        if !self.closing{return Ok(semio_framework_job::InteractiveJobCloseStep::Blocked)}
        if self.released && !self.cancellation_drained {
            if let Some(progress) = self.drain_cancellation(cx)? { return Ok(InteractiveJobCloseStep::Pending { progress }); }
            self.cancellation_drained = true;
        }
        if self.terminal_is_empty(){return Ok(semio_framework_job::InteractiveJobCloseStep::Complete{progress:Default::default()})}
        if !self.publication.terminal_is_empty() {
            let demand = self.publication.retirement_demands()?;
            let publication = &mut self.publication;
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| semio_framework_value::RetainedWorkPoll::Complete(publication.close_step(effect)));
        }
        let demand=self.close_demands(cx.retained_grant().maximum_copy_bytes)?;
        let step=semio_framework_job::close_original_retained_step(cx,demand,|grant|{let mut work=1;let result=(
            ||->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_value::ValueError>{
        use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
        self.closing = true;
        let demand = match self.close_demands(grant.maximum_copy_bytes) {
            Ok(demand) => demand,
            Err(error) => return Err(error),
        };
        if demand == Default::default() {
            return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() });
        }
        if grant.maximum_depth < demand.depth {
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "preview evaluation run close exceeds its admitted depth"));
        }
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes {
            return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() });
        }
        let item = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        if self.delivered {
            self.delivered = false;
            return Ok(InteractiveJobCloseStep::Pending { progress: item });
        }
        if !self.released {
            let (port, identity) = (self.port.clone(), self.identity);
            let released = self.owner.with_mut::<O, _>(|held| {
                let (session, link) = held.preview_eval_parts().ok_or_else(preview_eval_session_closing)?;
                if !link.owned_by(identity.id.run) {
                    return Ok(());
                }
                if link.settled.is_none() {
                    let first = link.windows.first().cloned();
                    session.cancel_preview_evaluation(first.as_ref().map_or("", |(window_id, _)| window_id.as_str()), grant).map_err(|error| Fault::from(error.to_string()))?;
                    let work = std::mem::take(&mut link.cancellation_work);
                    if let Some((window_id, kind)) = first.filter(|_| work != PreviewCancellationWork::default()) {
                        port.dispatch(release_effect(&window_id, kind, work));
                    }
                }
                link.port = None;
                link.job_run = None;
                link.job_identity = None;
                Ok(())
            });
            return match released {
                Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }),
                Err(_) => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled, "preview evaluation owner unavailable during release")),
                Ok(()) => {
                    self.released = true;
                    Ok(InteractiveJobCloseStep::Pending { progress: item })
                }
            };
        }
        let released_bytes = std::mem::take(&mut self.source).capacity();
        Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() } })
    })().map(|step|semio_framework_value::RetainedCloneStep::Progress(step.progress()));semio_framework_value::RetainedWorkOutcome{result,work}})?;
        Ok(if self.terminal_is_empty(){semio_framework_job::InteractiveJobCloseStep::Complete{progress:step.progress()}}else{step})
    }


    fn terminal_is_empty(&self) -> bool {
        self.closing && self.released && self.cancellation_drained && self.publication.terminal_is_empty() && !self.delivered && self.source.capacity() == 0
    }
}

#[cfg(test)]
mod cancellation_close_tests {
    use super::*;

    #[test]
    fn pending_cancellation_exposes_its_retirement_demand() {
        let mut session = FlowEvalSession::new();
        assert!(preview_cancellation_demand(&session, 0).unwrap().is_none());
        let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        session.cancel_preview_evaluation("preview", grant).unwrap();
        assert_eq!(preview_cancellation_demand(&session, 0).unwrap().unwrap(), session.next_preview_cancellation_demands(0).unwrap());
        session.begin_close();
        while !session.terminal_is_empty() {
            let copy = session.next_close_copy_byte_demand().unwrap();
            let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: session.next_close_capacity_byte_demand(copy).unwrap(), maximum_release_bytes: session.next_close_release_byte_demand().unwrap(), maximum_depth: session.next_close_depth_demand().unwrap().max(1) };
            session.close_step_cold(grant).unwrap();
        }
    }
}
