//! ⏬️ Fem2d play app command — `add-prescribed-displacement`: a non-zero displacement in m (rad for a rotation) of a DOF that a support of the node restrains, in a load case, so a settlement is a case and combinations superpose it.

use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemLoad;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use super::set_mesh_settings::refuse;

type Fem2dSnapshot = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;

//#region 🔖️AddPrescribedDisplacement
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "add-prescribed-displacement")]
pub struct AddPrescribedDisplacement {
    pub node_id: String,
    pub dof: FemDof,
    pub value: f64,
    pub case_id: Option<String>,
}

/// ⏬️ Adds the displacement; a node whose supports do not restrain `dof` is refused.
pub fn handle(payload: &AddPrescribedDisplacement, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    super::add_nodal_load::require(doc.snapshot.nodes.iter().any(|node| node.id.as_str() == payload.node_id), "fem2d.reference.node-unknown", &payload.node_id)?;
    if !doc.snapshot.supports.iter().any(|support| support.node_id == payload.node_id && support.fixed.contains(&payload.dof)) {
        return Err(refuse("fem2d.prescribed.unrestrained", format!("no support of node '{}' restrains {:?}", payload.node_id, payload.dof), &[("node", payload.node_id.as_str()), ("dof", format!("{:?}", payload.dof).as_str())]));
    }
    let load_id = doc.operation()?.entity_id("l", "loads")?;
    let load = FemLoad::Prescribed { id: load_id, node_id: payload.node_id.clone(), dof: payload.dof, value: payload.value };
    if let Some(reason) = load.violation() {
        return Err(refuse("fem2d.load.invalid", reason.clone(), &[("reason", reason.as_str())]));
    }
    Ok(Emit::mutations(vec![super::add_nodal_load::add_load_mutation(doc, payload.case_id.as_deref(), load)?]))
}
//#endregion 🔖️AddPrescribedDisplacement
