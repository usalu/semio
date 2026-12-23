//! 🧵️ The ONE read-only `previewEval` tool run of the generation2d editor (`📋️tool-run-contract.md` §2,
//! §3.7; ticket 26/09/13/INTERACTIVE-TOOLS-VISIBLE-PROCESS), the twin of generation3d's `🧵️preview-eval`.
//!
//! ⏯️ The framework owns the lifecycle: the editor's `pending_effects` starts the run once an attached
//! preview window owes an evaluation, and start, pause, single step, abort and finalize are the
//! framework-reserved actions. [`PreviewEvalRunJob`] owns the scheduling: each algorithm unit is ONE
//! `flowEvalTick` hop addressed at a preview window, handed to the host through its [`ToolRunJobPort`],
//! after which the job waits until the hop settles. The hop advances the retained [`FlowEvalSession`]
//! its window kind evaluates ([`PreviewEvalTarget`]) and parks an [`semio_plugin::ExtensionInvocation`]
//! for a contributed operator; `flowEvalResolve` folds the answer and wakes the job. Every observed node
//! transition becomes a trace record keyed by the node's entity id. Abort is host-driven by construction:
//! the job's close quiesces the sessions. No kernel release hop exists, because generation2d requests no
//! budgeted kernel job an extension could retain.
//!
//! 🪆️ Mounted at the subset level beside `✏️editor`, exactly where generation3d mounts its twin, so the
//! two artifacts' run modules stay one diff apart.
#![allow(clippy::result_large_err)]

use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, StepContext};
use semio_s_artifact_procedural_2d_model::host_with_session;
use semio_os_flow::{FlowEvalPublication, FlowEvalSession};
use semio_os_infinite_directed_presentation::DagHostSnapshot;
use semio_ui_declaration::ui::{NodeGraphEdgeRecord, NodeGraphNodeRecord, NodeGraphPortRecord};
use semio_plugin::ArtifactInstanceOperationOwnerHandle;
use semio_plugin::Effect;
use semio_plugin::ExtensionInvocation;

#[path = "📝️text/🦀️.rs"]
pub mod text_read;
use semio_plugin::Fault;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ToolDefinition;
use semio_plugin::ToolRunJobPort;
use semio_plugin::ToolRunView;
use semio_plugin::ViewModel;
use semio_framework_tool_run::{ToolRunCounter, ToolRunDefinition, ToolRunIdentity, ToolRunProgress, ToolRunState, ToolRunStepArg, ToolRunStepKind, ToolRunStepRing, ToolRunTickWriter, ToolRunTraceSubject, ToolRunVerdict, TOOL_RUN_ARG_GENERATION, TOOL_RUN_ARG_RUN_ID, TOOL_RUN_ARG_TOOL_ID, TOOL_RUN_FINALIZE_ACTION_ID, TOOL_RUN_START_ACTION_ID};
use semio_framework_value_derive::{FromValue, ToValue};
use std::collections::BTreeMap;

//#region 🪟️Addressing
/// ⏱️ One evaluation hop, naming the preview window whose target session it advances. An
/// `Effect::DispatchAction` carries no window of its own — the shell redispatches it under whichever
/// window is current — so the address rides on the payload.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "flow-eval-tick")]
pub struct FlowEvalTick {
    pub window_id: String,
    pub window_kind_id: String,
}

/// ✅️ One `evaluate` answer, echoed back onto the response action by `reactor::extension_response_args`
/// together with the window address the request carried.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "flow-eval-resolve")]
pub struct FlowEvalResolve {
    pub window_id: String,
    pub window_kind_id: String,
    pub node_hash: u64,
    pub output: semio_framework_value::DslValue,
    #[value(default)]
    pub fault: Option<semio_framework_value::DslValue>,
    #[value(default)]
    pub extension_id: String,
    #[value(default)]
    pub ok: bool,

    #[value(default)]
    pub original_input:Option<semio_framework_value::DslValue>,
    pub input_valid:bool,
}

impl FlowEvalResolve {
    /// 📥️ Moves the host reply into the retained command, including malformed input that needs retirement.
    pub fn from_original_reply(args: &mut semio_framework_value::DslValue, fault: &mut Option<semio_plugin::Fault>) -> Self {
        use semio_framework_value::DslValue;

        let mut reply = Self {
            window_id: String::new(),
            window_kind_id: String::new(),
            node_hash: 0,
            output: DslValue::Null,
            fault: fault.take().map(|fault| semio_framework_value::ToValue::to_value(&fault)),
            extension_id: String::new(),
            ok: false,
            original_input: None,
            input_valid: false,
        };
        reply.ok = reply.fault.is_none();
        if let DslValue::Object(rows) = args {
            let unique = |key| {
                let mut fields = rows.iter().filter(|(name, _)| name == key);
                let value = fields.next().map(|(_, value)| value);
                if fields.next().is_none() { value } else { None }
            };
            let window_valid = ["windowId", "windowKindId"].iter().all(|key| unique(*key).and_then(DslValue::as_str).is_some_and(|text| !text.is_empty()));
            let extension_valid = !rows.iter().any(|(key, _)| key == "extensionId") || unique("extensionId").and_then(DslValue::as_str).is_some();
            if let Some(node_hash) = unique("nodeHash").and_then(DslValue::as_u64).filter(|_| window_valid && extension_valid && unique("output").is_some()) {
                let mut take = |key| rows.iter_mut().find(|(name, _)| name == key).map_or(DslValue::Null, |(_, value)| std::mem::replace(value, DslValue::Null));
                let string = |value| if let DslValue::String(text) = value { text } else { String::new() };
                reply.window_id = string(take("windowId"));
                reply.window_kind_id = string(take("windowKindId"));
                reply.extension_id = string(take("extensionId"));
                reply.node_hash = node_hash;
                reply.output = take("output");
                reply.input_valid = true;
            }
        }
        reply.original_input = Some(std::mem::replace(args, DslValue::Null));
        reply
    }
}

/// 🪪️ The request id every hop effect of the run carries; the hop's own payload is its address.
const PREVIEW_EVAL_HOP_REQUEST: u64 = 103;

/// 🎯️ Which retained session a preview window's hop evaluates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PreviewEvalTarget {
    /// 📄️ The document itself, into the session the flow and edit preview windows render.
    Document,
    /// 🧬️ The selected generation's patched fixture, into a session of its own.
    Generation,
}

impl PreviewEvalTarget {
    pub fn id(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Generation => "generation",
        }
    }
}

/// 🪟️ One attached preview window: its instance id, its kind and the session it evaluates.
pub type PreviewEvalWindow<'a> = (&'a str, &'static str, PreviewEvalTarget);

/// 🏃️ The evaluation hop the run job hands the host, addressed to ONE preview window.
pub fn tick_effect(window_id: &str, window_kind_id: &str) -> Effect {
    Effect::DispatchAction { req: semio_plugin::RequestId(PREVIEW_EVAL_HOP_REQUEST), action: "flowEvalTick".into(), args: Some(window_args(window_id, window_kind_id)), delay_ms: 0 }
}

/// 🚧️ Whether an evaluation of `host_snapshot` may start or continue at all: an operator kind no contributed
/// extension serves faults identically on every hop, and only `setContributions` can change that.
pub fn may_rearm(host_snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot) -> bool {
    unserved_kinds(host_snapshot).is_empty()
}

/// 🧭️ The operator kinds of `host_snapshot` the live flow extension registry cannot serve, ascending: what a route hands [`owe_attached_previews_carrying`] and [`owe_attached_previews_for_mutations`] so an unservable graph parks its preview and asks the host to activate the deferred extensions. Empty means servable.
pub fn unserved_kinds(host_snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot) -> Vec<String> {
    semio_os_flow::unserved_flow_operator_kinds(host_snapshot, &semio_os_flow::flow_operator_registry())
}

/// 🙏️ The one argument object every hop carries, on the redispatch and on the extension request alike.
pub fn window_args(window_id: &str, window_kind_id: &str) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::object([
        ("windowId".to_string(), semio_framework_value::DslValue::String(window_id.to_string())),
        ("windowKindId".to_string(), semio_framework_value::DslValue::String(window_kind_id.to_string())),
    ])
}

/// 🌬️ Every attached preview window, in roster order, with the target its kind evaluates; `targets`
/// is the surface's own kind table.
pub fn attached_preview_windows<'a>(view: Option<&'a ViewModel>, targets: &[(&'static str, PreviewEvalTarget)]) -> Vec<PreviewEvalWindow<'a>> {
    view.map(|view| view.window_instances.iter().filter_map(|window| targets.iter().find(|(kind, _)| *kind == window.window_kind_id).map(|(kind, target)| (window.id.as_str(), *kind, *target))).collect()).unwrap_or_default()
}

/// ⏰️ Marks every attached preview window as owing an evaluation and wakes the live run job.
pub fn owe_attached_previews(sessions: PreviewEvalSessions<'_>, link: &mut PreviewEvalRunLink, windows: &[PreviewEvalWindow<'_>], grant: semio_framework_value::RetainedCloneGrant) -> Result<(), semio_framework_value::ValueError> {
    let PreviewEvalSessions { document, generation } = sessions;
    for (window_id, _, target) in windows {
        match target {
            PreviewEvalTarget::Document => document.note_window_tick_outcome(window_id, true, grant)?,
            PreviewEvalTarget::Generation => generation.note_window_tick_outcome(window_id, true, grant)?,
        };
    }
    link.requested = None;
    link.wake();
    Ok(())
}

/// 🩹️ What a LANDED GESTURE owes the attached previews, read off its own emit: artifact mutations moved
/// the document every evaluation reads, so each attached window owes one fresh evaluation; a gesture
/// that authored none owes a settled run nothing. Answers whether it owed.
pub fn owe_attached_previews_for_mutations<M, C, D>(sessions: PreviewEvalSessions<'_>, link: &mut PreviewEvalRunLink, windows: &[PreviewEvalWindow<'_>], unserved: &[String], emit: &mut semio_plugin::Emit<M, C, D>, grant: semio_framework_value::RetainedCloneGrant) -> Result<bool, semio_framework_value::ValueError> {
    if emit.artifact_mutations.is_empty() {
        link.wake();
        return Ok(false);
    }
    owe_attached_previews_carrying(sessions, link, windows, unserved, emit, grant)?;
    Ok(true)
}

/// 🚦️ Owes every attached preview window an evaluation AND puts on `emit` whatever asks for it: a live,
/// unsettled run is woken through its port, a surface with no such run carries the run start itself —
/// the host polls `pending_effects` only on activity, so a debt nobody asks about is never paid.
pub fn owe_attached_previews_carrying<M, C, D>(sessions: PreviewEvalSessions<'_>, link: &mut PreviewEvalRunLink, windows: &[PreviewEvalWindow<'_>], unserved: &[String], emit: &mut semio_plugin::Emit<M, C, D>, grant: semio_framework_value::RetainedCloneGrant) -> Result<(), semio_framework_value::ValueError> {
    owe_attached_previews(sessions, link, windows, grant)?;
    let servable = unserved.is_empty();
    if !windows.is_empty() {
        emit.effects.extend(on_demand_run_effects(link, unserved.to_vec()));
    }
    let woken = link.port.is_some() && link.settled.is_none();
    if !windows.is_empty() && servable && !woken && link.requested.is_none() {
        link.requested = Some((PreviewEvalRunRequest::Start, None));
        emit.effects.push(run_action_effect(TOOL_RUN_START_ACTION_ID, semio_framework_value::DslValue::object([(TOOL_RUN_ARG_TOOL_ID.to_string(), semio_framework_value::DslValue::String(PREVIEW_EVAL_TOOL_ID.into()))])));
    }
    Ok(())
}
//#endregion 🪟️Addressing

//#region ⏱️Tick
/// 🌀️ What one evaluation hop owes its caller: the extension work it parked and whether the target
/// session's evaluation text changed.
pub struct FlowEvalTickOutcome {
    pub extension_invocations: Vec<ExtensionInvocation>,
    pub publication: FlowEvalPublication,
}

/// 🏁️ Whether the hop that just ran leaves its window UNFINISHED: the evaluation said so, or it parked
/// answers it still waits for.
pub fn tick_is_unfinished(more: bool, parked_extension_invocations: usize) -> bool {
    more || parked_extension_invocations > 0
}

/// 📨️ The `evaluate` request one parked extension evaluation crosses to its plugin with, addressed back at the window that owes the answer.
pub fn extension_invocation(pending: semio_framework_artifact_flow_flow::neural::PendingExtensionEval, resume: bool, dependency_json: String, window_id: &str, window_kind_id: &str) -> ExtensionInvocation {
    let origin=semio_os_flow::FlowInvocationOrigin{
        window_id:window_id.into(),window_kind_id:window_kind_id.into(),neuron_id:pending.neuron_id,
        extension_id:pending.extension_id,operator_id:pending.operator_id,node_hash:pending.node_hash,
        input_json:pending.input_json,dependency_json,
        operator_version:format!("registry:{};geometry:1;policy:1",semio_os_flow::flow_extension_registry_generation()),
        outer_node_hash:None,
    };
    let request_json=origin.request_json_cold(resume);
    let semio_os_flow::FlowInvocationOrigin{extension_id,..}=origin;
    ExtensionInvocation::new(extension_id,"evaluate",request_json,"flowEvalResolve")
}

/// 🧮️ ONE evaluation hop over `host_snapshot` into `session`, for the window it names. `retained_eval` is
/// the evaluation text the caller already published, so an unmoved evaluation republishes nothing.
pub fn evaluate_tick(window_id: &str, window_kind_id: &str, host_snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot, session: &mut FlowEvalSession, retained_eval: Option<&str>, retained_grant: semio_framework_value::RetainedCloneGrant) -> Result<FlowEvalTickOutcome, semio_framework_value::ValueError> {
    evaluate_tick_with_seeds(window_id, window_kind_id, host_snapshot, session, retained_eval, retained_grant, |_| {})
}

pub fn evaluate_tick_with_seeds(window_id: &str, window_kind_id: &str, host_snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot, session: &mut FlowEvalSession, retained_eval: Option<&str>, retained_grant: semio_framework_value::RetainedCloneGrant, project: impl FnOnce(&mut std::collections::HashMap<String, semio_framework_artifact_flow_flow::neural::Dictionary>)) -> Result<FlowEvalTickOutcome, semio_framework_value::ValueError> {
    let (extension_invocations, _) = run_window_tick(window_id, window_kind_id, host_snapshot, session, retained_grant, project)?;
    Ok(FlowEvalTickOutcome { extension_invocations, publication: session.eval_publication_for(retained_eval) })
}

/// 🖼️ Advances a preview that renders directly from its retained session.
pub fn evaluate_session_tick(window_id: &str, window_kind_id: &str, host_snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot, session: &mut FlowEvalSession, retained_grant: semio_framework_value::RetainedCloneGrant) -> Result<(Vec<ExtensionInvocation>, bool), semio_framework_value::ValueError> {
    run_window_tick(window_id, window_kind_id, host_snapshot, session, retained_grant, |_| {})
}

fn run_window_tick(window_id: &str, window_kind_id: &str, host_snapshot: &semio_framework_artifact_flow_flow::FlowHostSnapshot, session: &mut FlowEvalSession, retained_grant: semio_framework_value::RetainedCloneGrant, project: impl FnOnce(&mut std::collections::HashMap<String, semio_framework_artifact_flow_flow::neural::Dictionary>)) -> Result<(Vec<ExtensionInvocation>, bool), semio_framework_value::ValueError> {
    session.begin_window_tick(window_id, retained_grant)?;
    let mut host = match host_with_session(host_snapshot, session, retained_grant) {
        Ok(host) => host,
        Err((error, host)) => {
            semio_s_artifact_procedural_2d_model::close_host(host)?;
            return Err(error);
        }
    };
    let (more, changed) = session.tick_cold_with_paint_change(&mut host, None, project);
    let pending_extension_evals = host.take_pending_extension_evals();
    semio_s_artifact_procedural_2d_model::close_host(host)?;
    let mut extension_invocations: Vec<ExtensionInvocation> = pending_extension_evals.into_iter().map(|pending| {
        let resume=session.has_evaluation_progress(pending.node_hash);
        let dependency=if resume{String::new()}else{semio_os_flow::flow_inference_dependency_json(host_snapshot,&pending.neuron_id)};
        extension_invocation(pending,resume,dependency,window_id,window_kind_id)
    }).collect();
    session.note_window_tick_outcome(window_id, tick_is_unfinished(more, extension_invocations.len()), retained_grant)?;
    if !extension_invocations.is_empty() {
        session.note_window_extensions_in_flight(window_id, extension_invocations.len(), retained_grant)?;
    } else if more && !may_rearm(host_snapshot) {
        session.abandon_window_tick(window_id, retained_grant)?;
    }
    if !more && extension_invocations.is_empty() {
        extension_invocations.extend(session.claim_request().map(|request| ExtensionInvocation::notify("", semio_plugin::kernel::extension_routing::EXTENSION_CLAIMS_CAPABILITY, request)));
        semio_os_flow::retry_refused_drawing_scenes(session.eval_json());
        extension_invocations.extend(semio_os_flow::next_drawing_scene_request(session.eval_json(), true).map(|(handle, from)| scene_read_invocation(window_id, window_kind_id, &handle, from)));
    }
    Ok((extension_invocations, changed))
}

/// 📨️ The request of one page of a drawing from the component that owns it; its answer returns on the evaluation's
/// response route.
pub fn scene_read_invocation(window_id: &str, window_kind_id: &str, handle: &str, from: usize) -> ExtensionInvocation {
    ExtensionInvocation::new("flow-extension-draw", "readScene", semio_os_flow::drawing_scene_request_json(window_id, window_kind_id, handle, from), "flowEvalResolve")
}

/// 🪪️ The request id of a page deadline; its payload names the overdue request.
const PREVIEW_EVAL_SCENE_DEADLINE_REQUEST: u64 = 106;

/// ⏲️ One deadline per page request among `invocations`, so that a lost answer is asked for again.
pub fn scene_read_deadlines(invocations: &[ExtensionInvocation]) -> Vec<Effect> {
    invocations
        .iter()
        .filter(|invocation| invocation.capability == "readScene")
        .filter_map(|invocation| semio_os_flow::drawing_scene_deadline(&invocation.request_json))
        .map(|args| Effect::DispatchAction { req: semio_plugin::RequestId(PREVIEW_EVAL_SCENE_DEADLINE_REQUEST), action: "flowEvalResolve".into(), args: Some(args), delay_ms: semio_os_flow::DRAWING_SCENE_PAGE_DEADLINE_MS })
        .collect()
}

/// 📬️ What one answered page or expired deadline leaves to do: at most one further request, and the exports that
/// waited for the drawing.
pub struct SceneReadStep {
    pub invocation: Option<ExtensionInvocation>,
    pub exports: Vec<String>,
}

fn reply_field<'a>(payload: &'a FlowEvalResolve, key: &str) -> Option<&'a semio_framework_value::DslValue> {
    payload.original_input.as_ref().and_then(|input| input.get(key))
}

/// 🔎️ Whether a response is about a drawing page rather than an operator evaluation.
pub fn is_scene_reply(payload: &FlowEvalResolve) -> bool {
    reply_field(payload, "drawScene").is_some()
}

/// 🗜️ Keeps one answered page, or handles its overdue deadline, and asks for what follows. A drawing the evaluation
/// no longer names is not continued, so a newer evaluation cancels the old read.
pub fn resolve_scene_read(payload: &FlowEvalResolve, eval_json: &str) -> SceneReadStep {
    let Some(handle) = reply_field(payload, "drawScene").and_then(semio_framework_value::DslValue::as_str) else { return SceneReadStep { invocation: None, exports: Vec::new() } };
    let fault = payload.fault.as_ref().map(|fault| fault.get("message").and_then(semio_framework_value::DslValue::as_str).unwrap_or("no page was answered"));
    let next = semio_os_flow::answer_drawing_scene_read(handle, &payload.output, fault, eval_json);
    SceneReadStep { invocation: next.map(|(handle, from)| scene_read_invocation(&payload.window_id, &payload.window_kind_id, &handle, from)), exports: semio_os_flow::take_drawing_exports(handle, eval_json) }
}

/// 👆️ The hop a generate preview owes while no generation is selected: it ran, it has nothing to
/// evaluate, and it clears the evaluation it would otherwise keep showing.
pub fn settle_empty_tick(window_id: &str, session: &mut FlowEvalSession, grant: semio_framework_value::RetainedCloneGrant, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<bool, semio_framework_value::ValueError> {
    session.begin_window_tick(window_id, grant)?;
    session.note_window_tick_outcome(window_id, false, grant)?;
    if !session.eval_json().is_empty() {
        return Ok(session.set_eval_json(&mut None, effect)?.is_some());
    }
    Ok(true)
}

/// 🗜️ Folds one `evaluate` answer into `session` and settles the window's outstanding answer. An
/// answer that cannot fold (a faulted invocation, a cancelled envelope) gives the window up rather than
/// parking the identical request again.
pub fn resolve_eval(payload:&FlowEvalResolve,receiver:&mut semio_os_flow::FlowEvaluationReplyReceiver,session:&mut FlowEvalSession,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
    let address=semio_os_flow::FlowEvaluationReplyAddress{node_hash:payload.node_hash,window_id:&payload.window_id,window_kind_id:&payload.window_kind_id};receiver.step(session,&address,cx)
}

/// 🔢️ A digest of the text a target evaluates, recorded by the hop that evaluated it and compared by
/// the next poll, so an undo, a redo or a remote edit owes the previews an evaluation no local gesture
/// announced.
pub fn preview_eval_digest(parts: &[&str]) -> u64 {
    parts.iter().fold(0xcbf2_9ce4_8422_2325, |hash, part| part.bytes().chain(std::iter::once(0x1f)).fold(hash, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)))
}
//#endregion ⏱️Tick

#[path = "🏠️instance-owner/🦀️.rs"]
mod instance_owner;
pub use instance_owner::PreviewEvalInstanceOwner;

//#region ⏯️Run
#[path = "⏯️tool-run/🦀️.rs"]
mod tool_run;
pub use tool_run::*;
//#endregion ⏯️Run

//#region 🧪️Tests
//#endregion 🧪️Tests

pub fn split_endpoint(endpoint: &str) -> (String, String) {
    semio_os_infinite_directed_presentation::split_dag_endpoint(endpoint)
}

pub fn dag_host_snapshot_to_workflow(host_snapshot: &DagHostSnapshot) -> (Vec<NodeGraphNodeRecord>, Vec<NodeGraphEdgeRecord>) {
    let nodes: Vec<NodeGraphNodeRecord> = host_snapshot
        .nodes
        .iter()
        .map(|node| NodeGraphNodeRecord {
            id: node.id.clone(),
            label: Some(if node.name.is_empty() { node.id.clone() } else { node.name.clone() }),
            x: node.x,
            y: node.y,
            width: node.width,
            height: node.height,
            inputs: node.inputs().iter().filter(|port| port.visible).map(|port| NodeGraphPortRecord { id: port.id.clone(), label: Some(port.label.clone()), value_type: port.value_type.clone(), ..Default::default() }).collect(),
            outputs: node.outputs().iter().filter(|port| port.visible).map(|port| NodeGraphPortRecord { id: port.id.clone(), label: Some(port.label.clone()), value_type: port.value_type.clone(), ..Default::default() }).collect(),
            ..Default::default()
        })
        .collect();
    let edges: Vec<NodeGraphEdgeRecord> = host_snapshot
        .edges
        .iter()
        .map(|edge| {
            let (source_node_id, source_port_id) = split_endpoint(&edge.source);
            let (target_node_id, target_port_id) = split_endpoint(&edge.target);
            NodeGraphEdgeRecord { id: edge.id.clone(), source_node_id, source_port_id, target_node_id, target_port_id, label: None }
        })
        .collect();
    (nodes, edges)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️cancellation/🦀️.rs"]
mod cancellation_tests;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/📨️scene-replies/🦀️.rs"]
mod scene_reply_tests;

#[cfg(test)]
#[path = "🧪️tests/🚨️operator-fault/🦀️.rs"]
mod operator_fault_tests;
