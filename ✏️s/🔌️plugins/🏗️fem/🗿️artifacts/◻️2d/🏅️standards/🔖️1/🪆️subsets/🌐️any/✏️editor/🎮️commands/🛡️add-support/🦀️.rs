//! 🧱️ 🧱️ Fem2d play app commands command — `add-support`.

use semio_plugin::NoConfig;

use semio_plugin::NoConfigMutation;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemSupport;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemSupportSpring;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;

type Fem2dSnapshot = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;

//#region 🔖️AddNode
//#endregion 🔖️AddNode

//#region 🔖️AddBar
//#endregion 🔖️AddBar

//#region 🔖️AddBeam
//#endregion 🔖️AddBeam

//#region 🔖️AddMaterial
//#endregion 🔖️AddMaterial

//#region 🔖️AddSection
//#endregion 🔖️AddSection

//#region 🔖️AddSupport
//#endregion 🔖️AddSupport

//#region 🔖️AddRegion
//#endregion 🔖️AddRegion

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "add-support")]
pub struct AddSupport {
    pub node_id: String,
    pub fixed: Vec<FemDof>,
    pub spring_tx: Option<f64>,
    pub spring_ty: Option<f64>,
    pub spring_rz: Option<f64>,
}

pub fn handle(payload: &AddSupport, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    super::add_nodal_load::require(doc.snapshot.nodes.iter().any(|node| node.id.as_str() == payload.node_id), "fem2d.reference.node-unknown", &payload.node_id)?;
    let id = doc.operation()?.entity_id("sup", "supports")?;
    let spring = FemSupportSpring { tx: payload.spring_tx.unwrap_or_default(), ty: payload.spring_ty.unwrap_or_default(), rz: payload.spring_rz.unwrap_or_default() };
    let support = FemSupport { id, node_id: payload.node_id.clone(), fixed: payload.fixed.clone(), spring, edge: Default::default() };
    if let Some(reason) = support.violation() {
        return Err(super::add_nodal_load::refuse("fem2d.support.invalid", reason.clone(), &[("reason", reason.as_str())]));
    }
    Ok(Emit::mutations(vec![Fem2dMutation::CreateSupport(semio_s_artifact_fem_2d_boundary::standards::v1::subsets::any::schema::mutations::create_support::CreateSupport { support, index: None })]))
}
