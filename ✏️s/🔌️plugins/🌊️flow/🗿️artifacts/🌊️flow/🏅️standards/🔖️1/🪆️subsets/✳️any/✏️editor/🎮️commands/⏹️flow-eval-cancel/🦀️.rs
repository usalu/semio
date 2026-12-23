//! ⏹️ Flow play app commands command — `flow-eval-cancel`: stops the running evaluation. Finished values stay published,
//! unfinished nodes are not computed until `evaluate` runs again or the graph changes. Session state only: no document edit.

use crate::editor::flow::host::host_from_snapshot;
use crate::editor::flow::modes::edit::windows::main::config::FlowMainWindowConfig;
use crate::{FlowMutation, FlowSnapshot};
use flow::FlowEvalSession;
use semio_framework::kernel::UiDirtyScope;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[derive(semio_framework_value::RetireOwned)]
pub struct FlowEvalCancel {}

/// ⏹️ Halts the session's evaluation of the graph `snapshot` holds and asks for a republication.
pub fn cancel_evaluation(snapshot: &FlowSnapshot, config: &FlowMainWindowConfig, session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    let host = host_from_snapshot(snapshot, config, session);
    let graph = flow::flow_evaluation_fingerprint(&host.host_snapshot);
    host.retire_cold().or_else(|refusal|refusal.resolve()).map_err(crate::editor::flow::host::value_fault)?;
    session.halt_evaluation(graph);
    Ok(Emit { ui_scope: UiDirtyScope::Full, ..Default::default() })
}

pub fn handle(_payload: &FlowEvalCancel, doc: &ArtifactView<'_, FlowSnapshot>, cfg: &ConfigView<'_, NoConfig>, session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    cancel_evaluation(&crate::flow_composed_snapshot(doc.snapshot, &doc.children)?, &crate::editor::flow::modes::edit::windows::main::config::current(cfg), session)
}
