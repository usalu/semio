//! 🪢️ Fem2d play app command — `request-support-node-pair`: opens the form that lays one support along the segment between two nodes. Agents and scripts dispatch `setSupportNodePair` with the arguments directly.

use semio_plugin::kernel::Effect;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation, RequestId};
use semio_framework_value::{DslValue, ToValue};
use semio_framework_value_derive::FromValue;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "request-support-node-pair")]
pub struct RequestSupportNodePair {
    pub support_id: String,
}

/// 🪢️ Opens the form prefilled with the support's current nodes; it changes nothing by itself.
pub fn handle(payload: &RequestSupportNodePair, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let row = doc.snapshot.supports.iter().find(|row| row.id == payload.support_id);
    super::add_nodal_load::require(row.is_some(), "fem2d.reference.support-unknown", &payload.support_id)?;
    let row = row.expect("checked above");
    let args = vec![
        ("supportId".to_string(), payload.support_id.to_value()),
        ("startNodeId".to_string(), row.node_id.to_value()),
        ("endNodeId".to_string(), row.edge.end_node_id.to_value()),
    ];
    Ok(Emit::effect(Effect::OpenDialog { req: RequestId(166), dialog_id: "setSupportNodePair".into(), args: Some(DslValue::Object(args)) }))
}
