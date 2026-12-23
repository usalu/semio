//! ⏯️ The read-only `previewEval` tool run (`📋️tool-run-contract.md` §2.4, §3.7): its declaration, the
//! observation and scheduling laws over the retained [`FlowEvalSession`]s, the surface-owned run link
//! and the run job. The hop transport it drives lives in the parent `🧵️preview-eval` module.

use semio_framework_job_publication::{RetainedJobPublication,JobPublicationKind};
use super::*;

/// ⏯️ The tool id of the read-only preview evaluation run.
pub const PREVIEW_EVAL_TOOL_ID: &str = "previewEval";

/// 🚪️ The refusal code of a preview-evaluation hop that reaches a session already closing.
pub const PREVIEW_EVAL_SESSION_CLOSING: &str = "generation2d.preview.session-closing";

/// 📣️ The localized notices of the preview evaluation's refusals (design §20.12), declared by the editor.
pub fn preview_eval_fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 2]> = std::sync::LazyLock::new(|| {
        [
            (PREVIEW_EVAL_SESSION_CLOSING, LocalizedLabel::native("The preview is closing; try again.", "Die Vorschau wird geschlossen; bitte erneut versuchen.")),
            (PREVIEW_EVAL_OPERATOR_FAULT, LocalizedLabel::native("An operator failed: {en}", "Ein Operator ist fehlgeschlagen: {de}")),
        ]
    });
    &*NOTICES
}

/// 💥️ The refusal code of a preview evaluation that an operator answered with a fault.
pub const PREVIEW_EVAL_OPERATOR_FAULT: &str = "generation2d.preview.operator-fault";

/// 🗣️ The refusal a faulted `evaluate` reply raises: the operator's own message, its `english / german` halves filling the
/// notice's `{en}` and `{de}`; a message in one language fills both.
pub fn preview_eval_operator_fault(reply: &semio_framework_value::DslValue) -> Fault {
    let message = reply.get("message").and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().trim_start_matches("invalid input: ");
    let (english, german) = match message.split(" / ").collect::<Vec<_>>()[..] {
        [""] => ("no message", "ohne Meldung"),
        [english, german] => (english, german),
        _ => (message, message),
    };
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(PREVIEW_EVAL_OPERATOR_FAULT), message).with_param("en", english).with_param("de", german)
}

fn preview_eval_session_closing() -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(PREVIEW_EVAL_SESSION_CLOSING), "the preview evaluation session is closing")
}

/// 📜️ Source of record of the run's declaration (`🔣️.json` beside this file).
pub const PREVIEW_EVAL_RUN_RECORD_JSON: &str = include_str!("../🔣️.json");

/// 🪜️ The one stage of a generation2d preview evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewEvalRunStage {
    Evaluate,
}

impl PreviewEvalRunStage {
    pub const ALL: [Self; 1] = [Self::Evaluate];

    pub fn index(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Evaluate => "evaluate",
        }
    }
}

/// 🔢️ The run's counters, in declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewEvalRunCounter {
    Evaluated,
    Failed,
    Blocked,
    Hops,
}

impl PreviewEvalRunCounter {
    pub const ALL: [Self; 4] = [Self::Evaluated, Self::Failed, Self::Blocked, Self::Hops];

    pub fn index(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Evaluated => "evaluated",
            Self::Failed => "failed",
            Self::Blocked => "blocked",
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
    Settled,
    SettledWithFailures,
    ExtensionFault,
}

impl PreviewEvalRunReason {
    pub const ALL: [Self; 8] = [Self::Queued, Self::Computing, Self::Evaluated, Self::Blocked, Self::Failed, Self::Settled, Self::SettledWithFailures, Self::ExtensionFault];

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
            Self::Settled => "settled",
            Self::SettledWithFailures => "settledWithFailures",
            Self::ExtensionFault => "extensionFault",
        }
    }

    pub fn verdict(self) -> ToolRunVerdict {
        match self {
            Self::Queued | Self::Computing => ToolRunVerdict::Testing,
            Self::Evaluated | Self::Settled => ToolRunVerdict::Success,
            Self::Blocked | Self::SettledWithFailures => ToolRunVerdict::Warning,
            Self::Failed | Self::ExtensionFault => ToolRunVerdict::Danger,
        }
    }

    /// 🔀️ How far from settled a node reason is: when two previews observe the same node, the one
    /// further from done names it.
    fn unsettledness(self) -> u8 {
        match self {
            Self::Computing => 5,
            Self::Queued => 4,
            Self::Failed | Self::ExtensionFault => 3,
            Self::Blocked | Self::SettledWithFailures => 2,
            Self::Evaluated | Self::Settled => 1,
        }
    }

    fn is_settled(self) -> bool {
        !matches!(self, Self::Queued | Self::Computing)
    }
}

fn preview_eval_run_record() -> serde_json::Value {
    serde_json::from_str(PREVIEW_EVAL_RUN_RECORD_JSON).expect("the preview evaluation run record is valid JSON")
}

/// ⏯️ The run declaration, deserialized from the source of record: read-only, because it evaluates
/// into retained sessions and never authors a document mutation; a document or settings change
/// restarts it, because an evaluation of a moved graph is a different result and each session's
/// incremental baseline makes the restart cost only the dirty nodes.
pub fn preview_eval_run_definition() -> ToolRunDefinition {
    serde_json::from_value(preview_eval_run_record()["definition"].clone()).expect("the preview evaluation run definition matches the tool run schema")
}

/// 🛠️ The `previewEval` tool: declared on the app, referenced by the modes that mount a preview.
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

/// 🔎️ One observation of the evaluation: every node's merged reason and the settled/total pair summed
/// over every observed target.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PreviewEvalObservation {
    pub nodes: BTreeMap<String, PreviewEvalRunReason>,
    pub settled: u64,
    pub total: u64,
}

impl PreviewEvalObservation {
    pub fn count(&self, reason: PreviewEvalRunReason) -> u64 {
        self.nodes.values().filter(|candidate| **candidate == reason).count() as u64
    }

    pub fn stage(&self) -> PreviewEvalRunStage {
        PreviewEvalRunStage::Evaluate
    }

    /// 📊️ Settled node evaluations of all node evaluations.
    pub fn progress(&self) -> (u64, u64) {
        (self.settled, self.total)
    }

    /// 🔎️ Folds one target's published per-widget status in — pure, so the verdict law is a fixture table.
    pub fn observe(&mut self, status_json: &str) {
        let Ok(status) = semio_framework_pack_json::parse(status_json, semio_framework_pack_json::JsonMemberPolicy::Reject) else { return };
        let Some(widgets) = status.as_object() else { return };
        for (widget_id, entry) in widgets.iter() {
            let reason = match entry.get("status").and_then(semio_framework_pack_json::Value::as_str) {
                Some("ok") => PreviewEvalRunReason::Evaluated,
                Some("computing") => PreviewEvalRunReason::Computing,
                Some("error") => PreviewEvalRunReason::Failed,
                Some("blocked") => PreviewEvalRunReason::Blocked,
                _ => PreviewEvalRunReason::Queued,
            };
            self.total += 1;
            self.settled += u64::from(reason.is_settled());
            self.nodes.entry(widget_id.to_string()).and_modify(|held| *held = if reason.unsettledness() > held.unsettledness() { reason } else { *held }).or_insert(reason);
        }
    }
}

/// 🔎️ Reads one observation off every target's published per-widget status, in order.
pub fn observe_preview_eval(status_jsons: &[&str]) -> PreviewEvalObservation {
    let mut observation = PreviewEvalObservation::default();
    for status_json in status_jsons {
        observation.observe(status_json);
    }
    observation
}

/// 🧳️ The two retained sessions a generation2d editor instance evaluates into.
pub struct PreviewEvalSessions<'a> {
    pub document: &'a mut FlowEvalSession,
    pub generation: &'a mut FlowEvalSession,
}

impl PreviewEvalSessions<'_> {
    pub fn get(&self, target: PreviewEvalTarget) -> &FlowEvalSession {
        match target {
            PreviewEvalTarget::Document => self.document,
            PreviewEvalTarget::Generation => self.generation,
        }
    }

    pub fn get_mut(&mut self, target: PreviewEvalTarget) -> &mut FlowEvalSession {
        match target {
            PreviewEvalTarget::Document => self.document,
            PreviewEvalTarget::Generation => self.generation,
        }
    }
}

pub(crate) fn preview_cancellation_demand(sessions: &mut PreviewEvalSessions<'_>, copy: usize) -> Result<Option<semio_framework_value::RetirementDemand>, semio_framework_value::ValueError> {
    for target in [PreviewEvalTarget::Document, PreviewEvalTarget::Generation] {
        let session = sessions.get(target);
        if !session.preview_cancellation_terminal_is_empty() {
            return session.next_preview_cancellation_demands(copy).map(Some);
        }
    }
    Ok(None)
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

/// 🦶️ The scheduling law, read off the per-window latches of each window's own target session.
pub fn next_preview_eval_hop(sessions: &PreviewEvalSessions<'_>, windows: &[(String, &'static str, PreviewEvalTarget)]) -> PreviewEvalHop {
    if [PreviewEvalTarget::Document, PreviewEvalTarget::Generation].into_iter().any(|target| !sessions.get(target).preview_cancellation_terminal_is_empty()) {
        return PreviewEvalHop::Wait;
    }
    if let Some(index) = windows.iter().position(|(window_id, _, target)| sessions.get(*target).window_tick_owed(window_id)) {
        return PreviewEvalHop::Dispatch(index);
    }
    if windows.iter().any(|(window_id, _, target)| sessions.get(*target).window_tick_is_armed(window_id) || sessions.get(*target).window_extensions_in_flight(window_id) > 0) {
        PreviewEvalHop::Wait
    } else {
        PreviewEvalHop::Settled
    }
}

#[derive(Default)]
pub(crate) struct EvaluatedTargets{document:Option<u64>,generation:Option<u64>}
impl EvaluatedTargets{
 fn get(&self,target:&PreviewEvalTarget)->Option<&u64>{match target{PreviewEvalTarget::Document=>self.document.as_ref(),PreviewEvalTarget::Generation=>self.generation.as_ref()}}
 fn insert(&mut self,target:PreviewEvalTarget,digest:u64){match target{PreviewEvalTarget::Document=>self.document=Some(digest),PreviewEvalTarget::Generation=>self.generation=Some(digest)}}
 fn remove(&mut self,target:PreviewEvalTarget){match target{PreviewEvalTarget::Document=>self.document=None,PreviewEvalTarget::Generation=>self.generation=None}}
}

/// 🔗 The surface-owned half of the run, held by the instance operation owner beside the sessions: the
/// attached preview roster the job schedules over, the live job's port its folds wake, the run the last
/// evaluation settled under and the digest each target last evaluated.
#[derive(Default)]
pub struct PreviewEvalRunLink {
    pub(crate) windows: Vec<(String, &'static str, PreviewEvalTarget)>,
    pub(crate) port: Option<ToolRunJobPort>,
    pub(crate) settled: Option<(u64, u32)>,
    pub(crate) restart_owed: bool,
    /// ⏯️ The run action this link has asked for and not yet seen answered, with the run identity it
    /// named: a start or a finalize is a REQUEST the host takes several polls to turn into a run state,
    /// so without the latch every refresh asks again.
    pub(crate) requested: Option<(PreviewEvalRunRequest, Option<(u64, u32)>)>,
    /// 🧹️ The run whose job currently OWNS this link: a start retires the previous entry, so the old
    /// job's close runs after the new job installed its port, and must not quiesce the fresh evaluation.
    pub(crate) job_run: Option<u64>,
    pub(crate) job_identity: Option<ToolRunIdentity>,
    /// 🔢️ The digest of the text each target's last hop evaluated ([`preview_eval_digest`]).
    pub(crate) evaluated: EvaluatedTargets,
    /// 🧭️ The unserved node kinds the host was last asked to activate extensions for, with the flow registry generation that answered them: a poll that finds the same kinds under the same generation asks nothing, a moved generation or a changed kind set asks again, and a servable graph clears it.
    pub(crate) activation_asked: Option<(u64, Vec<String>)>,
}

/// ⏯️ A run action a surface has asked the host for, and the reading of the run view that answers it.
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

impl PreviewEvalRunLink {
    pub fn windows(&self) -> &[(String, &'static str, PreviewEvalTarget)] {
        &self.windows
    }

    /// ⏰️ Wakes the live run job, if any — every fold that changed a session calls it.
    pub fn wake(&self) {
        if let Some(port) = self.port.as_ref() {
            port.wake();
        }
    }

    /// 🔢️ Records the digest of the text `target`'s hop just evaluated.
    pub fn note_evaluated(&mut self, target: PreviewEvalTarget, digest: u64) {
        self.evaluated.insert(target, digest);
    }

    /// 🧹️ Makes one changed target owe a fresh evaluation on the next poll.
    pub fn forget_evaluated(&mut self, target: PreviewEvalTarget) { self.evaluated.remove(target); self.wake(); }

    pub fn evaluated_digest(&self,target:PreviewEvalTarget)->Option<u64>{self.evaluated.get(&target).copied()}

    pub fn active_identity(&self) -> Option<ToolRunIdentity> { self.job_identity }

    /// 🧹️ Whether the job of `run` is still the one this link belongs to.
    pub(crate) fn owned_by(&self, identity: ToolRunIdentity) -> bool {
        self.job_identity == Some(identity)
    }

    fn attach_windows(&mut self, windows: &[PreviewEvalWindow<'_>]) {
        if self.windows.len() != windows.len() || self.windows.iter().zip(windows).any(|(held, attached)| held.0 != attached.0 || held.1 != attached.1 || held.2 != attached.2) {
            self.windows = windows.iter().map(|(window_id, kind, target)| ((*window_id).to_string(), *kind, *target)).collect();
        }
    }
}

/// 🧳️ What the run needs from the surface's retained instance operation owner.
pub trait PreviewEvalRunOwner: std::any::Any + Send {
    fn preview_eval_parts(&mut self) -> Option<(PreviewEvalSessions<'_>, &mut PreviewEvalRunLink)>;
    fn preview_eval_proof_bytes() -> usize;
    fn preview_eval_started(&mut self);
    fn preview_eval_awaiting(&self, identity: ToolRunIdentity) -> bool;
    fn preview_eval_settled(&mut self, identity: ToolRunIdentity, successful: bool);
}

pub(crate) fn run_action_effect(action: &str, args: semio_framework_value::DslValue) -> Effect {
    Effect::DispatchAction { req: semio_plugin::RequestId(PREVIEW_EVAL_HOP_REQUEST), action: action.into(), args: Some(args), delay_ms: 0 }
}

/// 🎟️ The grant the run's latch bookkeeping runs under outside a job turn (the poll and the run start).
pub(crate) const PREVIEW_EVAL_BOOKKEEPING_GRANT: semio_framework_value::RetainedCloneGrant = semio_framework_value::RetainedCloneGrant { maximum_items: 8, maximum_copy_bytes: 65_536, maximum_capacity_bytes: 65_536, maximum_release_bytes: 65_536, maximum_depth: 64 };

/// 🔢️ Owes every attached window whose target moved since its last evaluated digest one evaluation.
pub fn owe_moved_targets(sessions: &mut PreviewEvalSessions<'_>, link: &PreviewEvalRunLink, windows: &[PreviewEvalWindow<'_>], current: &BTreeMap<PreviewEvalTarget, u64>, grant: semio_framework_value::RetainedCloneGrant) -> Result<(), semio_framework_value::ValueError> {
    for (window_id, _, target) in windows {
        if link.evaluated.get(target) != current.get(target) {
            sessions.get_mut(*target).note_window_tick_outcome(window_id, true, grant)?;
        }
    }
    Ok(())
}

/// 🧭️ The typed requests that park a document on its unserved kinds: one [`Effect::PublishEvent`] on [`semio_os_flow::ON_DEMAND_REQUEST_TOPIC`] per namespace, carrying the UTF-8 JSON `{"kind":"node-kind","nodeKind":…}` the host's on-demand activator admits (`$defs.onDemandRequest`); the generation3d surface owns the same projection beside its own run link.
pub fn on_demand_effects(unserved: &[String]) -> Vec<Effect> {
    semio_os_flow::on_demand_node_kind_requests(unserved).into_iter().map(|request| Effect::PublishEvent { topic: semio_os_flow::ON_DEMAND_REQUEST_TOPIC.into(), payload: request.into_bytes() }).collect()
}

/// 🧭️ What a surface's `pending_effects` owes the host while an attached preview parks on `unserved` node kinds (empty when no window is attached or the graph is servable): the activation requests of [`on_demand_effects`], once per registry generation and kind set ([`PreviewEvalRunLink::activation_asked`]). The window stays parked, never faulted; the activated extension's contributions push moves the generation and owes every attached preview an evaluation.
pub fn on_demand_run_effects(link: &mut PreviewEvalRunLink, unserved: Vec<String>) -> Vec<Effect> {
    let asked = (!unserved.is_empty()).then(|| (semio_os_flow::flow_extension_registry_generation(), unserved));
    if link.activation_asked == asked {
        return Vec::new();
    }
    link.activation_asked = asked.clone();
    asked.map(|(_, unserved)| on_demand_effects(&unserved)).unwrap_or_default()
}

/// 🚦️ What the surface's `pending_effects` owes the run for the attached `windows`: owe every window
/// whose target moved under it (`current` digests), start a run once a window owes an evaluation,
/// finalize a complete run as soon as it is seen (the next poll then starts the fresh one), and wake a
/// live run so it sees a changed roster. An aborted run stays down until a gesture or a moved document
/// owes its windows again.
pub fn preview_eval_run_effects(mut sessions: PreviewEvalSessions<'_>, link: &mut PreviewEvalRunLink, windows: &[PreviewEvalWindow<'_>], current: &BTreeMap<PreviewEvalTarget, u64>, run: Option<semio_plugin::ToolRunPollView<'_>>, servable: bool) -> Vec<Effect> {
    for target in [PreviewEvalTarget::Document, PreviewEvalTarget::Generation] {
        let identifiers = windows.iter().filter(|(_, _, window_target)| *window_target == target).map(|(window_id, _, _)| *window_id).collect::<Vec<_>>();
        let mut cursor = 0;
        let mut retained = false;
        for _ in 0..=identifiers.len().saturating_mul(4).saturating_add(8) {
            match sessions.get_mut(target).retain_window_tick_latches(&identifiers, &mut cursor, PREVIEW_EVAL_BOOKKEEPING_GRANT) {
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
    }
    if owe_moved_targets(&mut sessions, link, windows, current, PREVIEW_EVAL_BOOKKEEPING_GRANT).is_err() {
        return Vec::new();
    }
    link.attach_windows(windows);
    link.wake();
    if windows.is_empty() || !servable {
        return Vec::new();
    }
    let owed = windows.iter().any(|(window_id, _, target)| sessions.get(*target).window_tick_owed(window_id));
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
/// hop. Each step re-observes the attached targets' sessions and upserts a trace record for every node
/// whose reason changed; the run completes once no attached window owes or awaits anything. Closing
/// quiesces the sessions it was running.
pub struct PreviewEvalRunJob<O: PreviewEvalRunOwner> {
    owner: ArtifactInstanceOperationOwnerHandle,
    port: ToolRunJobPort,
    identity: ToolRunIdentity,
    writer: ToolRunTickWriter,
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

impl<O: PreviewEvalRunOwner> PreviewEvalRunJob<O> {
    /// 🧳️ Attaches the job's port to the owner's link and owes every attached window one evaluation, so a
    /// fresh or restarted run always evaluates the document it was started on.
    pub fn new(owner: ArtifactInstanceOperationOwnerHandle, port: ToolRunJobPort, identity: ToolRunIdentity) -> Result<Self, Fault> {
        owner.with_mut::<O, _>(|held| {
            let (mut sessions, link) = held.preview_eval_parts().ok_or_else(preview_eval_session_closing)?;
            for (window_id, _, target) in &link.windows {
                sessions.get_mut(*target).note_window_tick_outcome(window_id, true, PREVIEW_EVAL_BOOKKEEPING_GRANT).map_err(|error| Fault::from(error.to_string()))?;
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
            observed: BTreeMap::new(),
            observation: PreviewEvalObservation::default(),
            hops: 0,
            faulted: false,
            proof_started: false,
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
        let values = [self.observation.count(PreviewEvalRunReason::Evaluated), self.observation.count(PreviewEvalRunReason::Failed), self.observation.count(PreviewEvalRunReason::Blocked), self.hops];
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
        let failed = self.observation.count(PreviewEvalRunReason::Failed) + self.observation.count(PreviewEvalRunReason::Blocked);
        let stage = self.observation.stage().index();
        let nodes = self.observation.nodes.len() as u64;
        let _ = if failed > 0 {
            self.writer.step(ToolRunStepKind::Warning, stage, PreviewEvalRunReason::SettledWithFailures.code(), None, &[ToolRunStepArg::Unsigned(failed), ToolRunStepArg::Unsigned(nodes)])
        } else {
            self.writer.step(ToolRunStepKind::Success, stage, PreviewEvalRunReason::Settled.code(), None, &[ToolRunStepArg::Unsigned(nodes)])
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
                let (mut sessions, _) = held.preview_eval_parts().ok_or_else(preview_eval_session_closing)?;
                Ok(preview_cancellation_demand(&mut sessions, body))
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
    /// 🧹️ Advances each target's retained cancellation before a new hop can use its session.
    fn drain_cancellation(&self, cx: &mut StepContext<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_job::OriginalTurnFailure> {
        let drained = self.owner.with_mut::<O, _>(|held| {
            let (mut sessions, link) = held.preview_eval_parts().ok_or_else(preview_eval_session_closing)?;
            for target in [PreviewEvalTarget::Document, PreviewEvalTarget::Generation] {
                let session = sessions.get_mut(target);
                if session.preview_cancellation_terminal_is_empty() { continue; }
                let demand = session.next_preview_cancellation_demands(cx.retained_grant().maximum_copy_bytes).map_err(|error| Fault::from(error.to_string()))?;
                let result = semio_framework_job::close_original_retained_effect_step(cx, demand, |effect| session.preview_cancellation_step(effect));
                if result.is_ok() && session.preview_cancellation_terminal_is_empty() && session.resume_preview_evaluation() {
                    for (window_id, _, window_target) in &link.windows {
                        if *window_target == target {
                            session.note_window_tick_outcome(window_id, true, PREVIEW_EVAL_BOOKKEEPING_GRANT).map_err(|error| Fault::from(error.to_string()))?;
                        }
                    }
                    link.wake();
                }
                return Ok(result.map(|step| Some(step.progress())));
            }
            Ok(Ok(None))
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
        if !self.closing && self.drain_cancellation(cx)?.is_some() { return Ok(None); }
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
        if !self.proof_started || self.proof_pending {
            let grant = cx.retained_grant();
            let copy = O::preview_eval_proof_bytes() + std::mem::size_of::<bool>() + std::mem::size_of::<Option<(u64, u32)>>();
            if cx.should_yield() || grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 { return Ok(None); }
            cx.consume_fuel(1);
            cx.consume_retained(semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?;
            let identity = self.identity;
            if !self.proof_started {
                let started = self.owner.with_mut::<O, _>(|held| {
                    let Some((_, link)) = held.preview_eval_parts() else { return Ok(false) };
                    if link.job_identity != Some(identity) { return Ok(false); }
                    held.preview_eval_started();
                    Ok(true)
                });
                match started {
                    Ok(true) => self.proof_started = true,
                    Ok(false) => self.stage_fault(b"generation-preview-eval.owner-replaced"),
                    Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => {},
                    Err(_) => self.stage_fault(b"generation-preview-eval.owner-fault"),
                }
                return Ok(None);
            }
            let settled = self.owner.with_mut::<O, _>(|held| {
                if held.preview_eval_awaiting(identity) { return Ok((true, None)); }
                let Some((sessions, link)) = held.preview_eval_parts() else { return Ok((false, None)) };
                if link.job_identity != Some(identity) || next_preview_eval_hop(&sessions, &link.windows) != PreviewEvalHop::Settled { return Ok((false, None)); }
                let mut targets: Vec<PreviewEvalTarget> = link.windows.iter().map(|(_, _, target)| *target).collect();
                targets.sort_unstable();
                targets.dedup();
                let observation = observe_preview_eval(&targets.iter().map(|target| sessions.get(*target).status_json()).collect::<Vec<_>>());
                let fault = targets.iter().any(|target| sessions.get(*target).extension_evaluate_fault().is_some());
                let successful = targets.contains(&PreviewEvalTarget::Document) && observation.total > 0
                    && observation.settled == observation.total && !fault
                    && observation.nodes.values().all(|reason| *reason == PreviewEvalRunReason::Evaluated);
                link.settled = Some((identity.id.run, identity.generation));
                held.preview_eval_settled(identity, successful);
                Ok((false, Some((observation, fault))))
            });
            match settled {
                Ok((false, Some((observation, fault)))) => {
                    self.proof_pending = false;
                    self.record(observation);
                    if fault && !self.faulted {
                        let _ = self.writer.step(ToolRunStepKind::Danger, self.observation.stage().index(), PreviewEvalRunReason::ExtensionFault.code(), None, &[]);
                    }
                    self.faulted = fault;
                    self.settle();
                    self.stage_emit(ToolRunState::Complete);
                }
                Ok((true, None)) => self.port.wait(),
                Ok((false, None)) => self.proof_pending = false,
                Ok((true, Some(_))) => unreachable!("waiting cannot publish proof"),
                Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => {},
                Err(_) => self.stage_fault(b"generation-preview-eval.owner-fault"),
            }
            return Ok(None);
        }
        let (port, identity) = (self.port.clone(), self.identity);
        let grant = cx.retained_grant();
        let turn = self.owner.with_mut::<O, _>(|held| {
            let (mut sessions, link) = held.preview_eval_parts().ok_or_else(preview_eval_session_closing)?;
            let hop = next_preview_eval_hop(&sessions, &link.windows);
            match hop {
                PreviewEvalHop::Dispatch(index) => {
                    let (window_id, kind, target) = &link.windows[index];
                    if sessions.get_mut(*target).arm_window_tick(window_id, grant).map_err(|error| Fault::from(error.to_string()))?.0 {
                        port.dispatch(tick_effect(window_id, kind));
                    }
                }
                PreviewEvalHop::Wait => port.wait(),
                PreviewEvalHop::Settled => {},
            }
            if matches!(hop, PreviewEvalHop::Settled) { return Ok((hop, PreviewEvalObservation::default(), false)); }
            let mut targets: Vec<PreviewEvalTarget> = link.windows.iter().map(|(_, _, target)| *target).collect();
            targets.sort_unstable();
            targets.dedup();
            let observation = observe_preview_eval(&targets.iter().map(|target| sessions.get(*target).status_json()).collect::<Vec<_>>());
            let extension_fault = targets.iter().any(|target| sessions.get(*target).extension_evaluate_fault().is_some());
            Ok((hop, observation, extension_fault))
        });
        let (hop, observation, extension_fault) = match turn {
            Ok(turn) => turn,
            Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => return Ok(None),
            Err(_) => {
                self.stage_fault(b"generation-preview-eval.owner-fault");
                return Ok(None);
            }
        };
        if matches!(hop, PreviewEvalHop::Settled) { self.proof_pending = true; return Ok(None); }
        self.record(observation);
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
                self.settle();
                self.stage_emit(ToolRunState::Complete);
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
        if self.released && !self.cancellation_drained {
            if let Some(progress) = self.drain_cancellation(cx)? { return Ok(InteractiveJobCloseStep::Pending { progress }); }
            self.cancellation_drained = true;
        }
        if !self.publication.terminal_is_empty() {
            self.closing = true;
            let demand = self.publication.retirement_demands()?;
            let publication = &mut self.publication;
            return semio_framework_job::close_original_effect_step(cx, demand, |effect| semio_framework_value::RetainedWorkPoll::Complete(publication.close_step(effect)));
        }
        semio_framework_job::close_original_granted_step(cx,|grant|{
            use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
            let mut work = 1;
            let result = (|| -> Result<InteractiveJobCloseStep, semio_framework_value::ValueError> {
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
                let identity = self.identity;
                let released = self.owner.with_mut::<O, _>(|held| {
                    let (mut sessions, link) = held.preview_eval_parts().ok_or_else(preview_eval_session_closing)?;
                    if !link.owned_by(identity) {
                        return Ok(());
                    }
                    if link.settled.is_none() {
                        for (window_id, _, target) in &link.windows {
                            sessions.get_mut(*target).cancel_preview_evaluation(window_id, grant).map_err(|error| Fault::from(error.to_string()))?;
                        }
                    }
                    link.port = None;
                    link.job_run = None;
                    link.job_identity = None;
                    Ok(())
                });
                return Ok(match released {
                    Err(fault) if fault.code.0 == "interactive-job.instance-owner-busy" => InteractiveJobCloseStep::Pending { progress: Default::default() },
                    Err(_) => return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled, "preview evaluation owner unavailable during release")),
                    Ok(()) => {
                        self.released = true;
                        InteractiveJobCloseStep::Pending { progress: item }
                    }
                });
            }
            let released_bytes = std::mem::take(&mut self.source).capacity();
            Ok(InteractiveJobCloseStep::Complete { progress: RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() } })
            })();
            semio_framework_value::RetainedWorkOutcome { result, work }
        })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.released && self.cancellation_drained && self.publication.terminal_is_empty() && !self.delivered && self.source.capacity() == 0
    }
}
