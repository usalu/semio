//! 🧮️ 🧵️ Flow play app commands command — `flow-eval-tick`.

use crate::{FlowMutation, FlowSnapshot};
use flow::FlowEvalSession;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Constants
/// 🧵️ The self-chaining action id of the off-main-thread evaluation loop — dispatched as a
/// `Effect` by `evaluate_result`, the retained evaluation job and `FlowPlayApp::pending_effects`.
pub const FLOW_EVAL_TICK_ACTION: &str = "flowEvalTick";

/// 🪪️ The request id every hop of the chain carries; the hop's own payload is its address, exactly
/// as in generation2d's `🧵️preview-eval` (`PREVIEW_EVAL_HOP_REQUEST`). Three call sites used to mint
/// three different ids (105/106/107) for one chain, which correlated nothing and only hid that the
/// hop was unaddressed.
pub const FLOW_EVAL_HOP_REQUEST: u64 = 107;

/// 🪟️ The one argument object every hop carries, on the redispatch and on the extension request
/// alike — `reactor::extension_response_args` echoes an invocation request's own fields onto the
/// response action, so `flowEvalResolve` finds the window its answer belongs to.
pub fn window_args(window_id: &str, window_kind_id: &str) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::object([
        ("windowId".to_string(), semio_framework_value::DslValue::String(window_id.to_string())),
        ("windowKindId".to_string(), semio_framework_value::DslValue::String(window_kind_id.to_string())),
    ])
}

/// 🧶️ The `Effect` that arms/continues the off-main-thread `flowEvalTick` chain, addressed at ONE
/// window. An `Effect::DispatchAction` carries no window of its own — the shell redispatches it
/// under whichever window is current — so the address rides on the payload.
pub fn eval_tick_effect(window_id: &str, window_kind_id: &str) -> Effect {
    Effect::DispatchAction { req: semio_plugin::RequestId(FLOW_EVAL_HOP_REQUEST), action: FLOW_EVAL_TICK_ACTION.into(), args: Some(window_args(window_id, window_kind_id)), delay_ms: 0 }
}

/// 🧭️ The typed requests that park a document on its unserved kinds: one [`Effect::PublishEvent`] on [`flow::ON_DEMAND_REQUEST_TOPIC`] per namespace, carrying the UTF-8 JSON `{"kind":"node-kind","nodeKind":…}` the host's on-demand activator admits. The window stays parked; the activated extension's contributions push moves the registry generation and re-arms it (`FlowEvalSession::invalidate_for_flow_extension_registry`), and an extension that stays unavailable leaves its nodes faulted as unknown kinds.
pub fn on_demand_effects(unserved: &[String]) -> Vec<Effect> {
    flow::on_demand_node_kind_requests(unserved).into_iter().map(|request| Effect::PublishEvent { topic: flow::ON_DEMAND_REQUEST_TOPIC.into(), payload: request.into_bytes() }).collect()
}
//#endregion 🔖️Constants

//#region 🔖️Arm
// 🧵️ The arm probe is owned by `commands::evaluate::evaluate_result`.
//#endregion 🔖️Arm

//#region 🔖️Evaluate
//#endregion 🔖️Evaluate

//#region 🔖️FlowEvalTick
//#endregion 🔖️FlowEvalTick

//#region 🔖️FlowEvalResolve
//#endregion 🔖️FlowEvalResolve

/// ⏱️ One evaluation hop, naming the window whose tick latch it discharges. The field-less payload
/// this replaces could not: every hop landed on whichever window was current, nothing discharged a
/// latch, and `FlowPlayApp::pending_effects` re-armed on the unchanged snapshot at the host's own
/// refresh cadence — 2015 `transient read registry is busy or exhausted` lines in ~3 s, measured on
/// :6016 (ticket 26/09/18 §5.3).
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[derive(semio_framework_value::RetireOwned)]
pub struct FlowEvalTick {
    pub window_id: String,
    pub window_kind_id: String,
}

pub fn handle(_payload: &FlowEvalTick, _doc: &ArtifactView<'_, FlowSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    Err(Fault::from("flow-eval-tick-requires-original-job"))
}

//#region 🧪️Tests

//#endregion 🧪️Tests
