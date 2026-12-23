//! 🧮️ 🧵️ Flow play app commands command — `evaluate`.

use crate::editor::flow::commands::flow_eval_tick::{eval_tick_effect, on_demand_effects};
use crate::editor::flow::host::host_from_snapshot;
use crate::editor::flow::modes::edit::windows::main::config::FlowMainWindowConfig;
use crate::editor::flow::editor_vocabulary::FLOW_PLAY_WINDOW_MAIN;
use crate::{FlowMutation, FlowSnapshot};
use flow::FlowEvalSession;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Arm
/// 🧵️ Probes/arms `window_id`'s `flowEvalTick` chain — shared by `FlowCommand::Evaluate`, the
/// `auto-evaluate` extension effect, and `FlowPlayApp::pending_effects`. The probe host is retired,
/// never dropped: its layout `OrderedMap` aborts the guest on a bare drop.
///
/// 🔒️ `FlowEvalSession::sync` answers whether the graph has uncomputed nodes; the session's per-window
/// latch answers whether anything already owes a hop for them. BOTH are required: the probe used to be
/// the only gate, and because `pending_effects` rebuilt a throwaway session per poll the gate was
/// always open — every host refresh minted another hop for the same unchanged snapshot.
pub fn evaluate_result(snapshot: &FlowSnapshot, config: &FlowMainWindowConfig, session: &mut FlowEvalSession, window_id: &str, window_kind_id: &str) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    let host = host_from_snapshot(snapshot, config, session);
    if session.evaluation_halted() {
        session.resume_changed_evaluation(flow::flow_evaluation_fingerprint(&host.host_snapshot));
    }
    let view = config.cluster_view();
    let walking = session.request_cluster_level(&view.level_picks(), view.count);
    let pending = session.sync(&host) || walking;
    let unserved = flow::unserved_flow_operator_kinds(&host.host_snapshot, &flow::flow_operator_registry());
    host.retire_cold().or_else(|refusal|refusal.resolve()).map_err(crate::editor::flow::host::value_fault)?;
    if pending {
        session.note_window_tick_outcome(window_id, true, crate::editor::flow::host::cold_grant()).expect("flow cold session grant");
    }
    if !unserved.is_empty() {
        if !session.window_tick_owed(window_id) {
            return Ok(Emit::default());
        }
        session.abandon_window_tick(window_id, crate::editor::flow::host::cold_grant()).expect("flow cold session grant");
        return Ok(Emit { effects: on_demand_effects(&unserved), ..Default::default() });
    }
    if session.arm_owed_window_tick(window_id, crate::editor::flow::host::cold_grant()).expect("flow cold session grant").0 {
        Ok(Emit { effects: vec![eval_tick_effect(window_id, window_kind_id)], ..Default::default() })
    } else {
        Ok(Emit::default())
    }
}
//#endregion 🔖️Arm

//#region 🔖️Evaluate
//#endregion 🔖️Evaluate

//#region 🔖️FlowEvalTick
//#endregion 🔖️FlowEvalTick

//#region 🔖️FlowEvalResolve
//#endregion 🔖️FlowEvalResolve

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[derive(semio_framework_value::RetireOwned)]
pub struct Evaluate {}

pub fn handle(_payload: &Evaluate, doc: &ArtifactView<'_, FlowSnapshot>, cfg: &ConfigView<'_, NoConfig>, session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    session.resume_evaluation();
    evaluate_result(&crate::flow_composed_snapshot(doc.snapshot, &doc.children)?, &crate::editor::flow::modes::edit::windows::main::config::current(cfg), session, FLOW_PLAY_WINDOW_MAIN, FLOW_PLAY_WINDOW_MAIN)
}

//#region 🧪️Tests

//#endregion 🧪️Tests
