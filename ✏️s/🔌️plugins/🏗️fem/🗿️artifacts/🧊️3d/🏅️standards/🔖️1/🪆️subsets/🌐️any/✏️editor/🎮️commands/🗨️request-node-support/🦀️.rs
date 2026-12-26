//! 🗨️ Fem3d play app command — `request-node-support`: opens the support form for one node. Agents and scripts dispatch `addSupport` with the arguments directly.

use semio_plugin::kernel::Effect;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation, RequestId};
use semio_framework_value::{DslValue, ToValue};
use semio_framework_value_derive::FromValue;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "request-node-support")]
pub struct RequestNodeSupport {
    pub node_id: String,
}

/// 🗨️ Checks the named target and opens the prefilled form; it changes nothing by itself.
pub fn handle(payload: &RequestNodeSupport, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    super::add_nodal_load::require(doc.snapshot.nodes.iter().any(|node| node.id.as_str() == payload.node_id), "fem3d.reference.node-unknown", &payload.node_id)?;
    let args = vec![
        ("nodeId".to_string(), payload.node_id.to_value()),
    ];
    Ok(Emit::effect(Effect::OpenDialog { req: RequestId(162), dialog_id: "addSupport".into(), args: Some(DslValue::Object(args)) }))
}
