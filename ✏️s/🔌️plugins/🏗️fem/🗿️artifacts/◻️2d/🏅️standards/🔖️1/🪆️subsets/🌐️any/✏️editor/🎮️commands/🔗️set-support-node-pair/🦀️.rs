//! 🔗️ Fem2d play app command — `set-support-node-pair`: lays one support along the straight segment between two document nodes, replacing its node or region edge.

use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_fem_2d_boundary::standards::v1::subsets::any::schema::mutations::change_support::ChangeSupport;
use semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dSupportPatch;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use super::add_nodal_load::{refuse, require};

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "set-support-node-pair")]
pub struct SetSupportNodePair {
    pub support_id: String,
    pub start_node_id: String,
    pub end_node_id: String,
}

/// 🔗️ Changes the support in one undoable mutation; an unchanged pair emits nothing.
pub fn handle(payload: &SetSupportNodePair, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let row = doc.snapshot.supports.iter().find(|row| row.id == payload.support_id);
    require(row.is_some(), "fem2d.reference.support-unknown", &payload.support_id)?;
    let row = row.expect("checked above");
    for id in [&payload.start_node_id, &payload.end_node_id] {
        require(doc.snapshot.nodes.iter().any(|node| node.id.as_str() == *id), "fem2d.reference.node-unknown", id)?;
    }
    let patch = Fem2dSupportPatch { node_id: Some(payload.start_node_id.clone()), edge_region_id: Some(String::new()), edge_index: Some(0), edge_end_node_id: Some(payload.end_node_id.clone()), ..Default::default() };
    let candidate = patch.candidate(row);
    if candidate == *row {
        return Ok(Emit::default());
    }
    if let Some(reason) = candidate.violation() {
        return Err(refuse("fem2d.support.invalid", reason.clone(), &[("reason", reason.as_str())]));
    }
    Ok(Emit::mutations(vec![Fem2dMutation::ChangeSupport(ChangeSupport { id: payload.support_id.clone(), patch })]))
}
