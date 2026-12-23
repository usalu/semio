//! 🧱️ 🧱️ FEM 3D app commands command — `add-support`.

use semio_plugin::NoConfig;

use semio_plugin::NoConfigMutation;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "add-support")]
pub struct AddSupport {
    pub node_id: String,
    pub fixed: Vec<semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof>,
    pub spring_tx: Option<f64>,
    pub spring_ty: Option<f64>,
    pub spring_tz: Option<f64>,
    pub spring_rx: Option<f64>,
    pub spring_ry: Option<f64>,
    pub spring_rz: Option<f64>,
}

pub fn handle(payload: &AddSupport, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    super::add_nodal_load::require(doc.snapshot.nodes.iter().any(|node| node.id.as_str() == payload.node_id), "fem3d.reference.node-unknown", &payload.node_id)?;
    let id = doc.operation()?.entity_id("sup", "supports")?;
    let spring = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSupportSpring { tx: payload.spring_tx.unwrap_or_default(), ty: payload.spring_ty.unwrap_or_default(), tz: payload.spring_tz.unwrap_or_default(), rx: payload.spring_rx.unwrap_or_default(), ry: payload.spring_ry.unwrap_or_default(), rz: payload.spring_rz.unwrap_or_default() };
    let support = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSupport { id, node_id: payload.node_id.clone(), fixed: payload.fixed.clone(), spring, face: Default::default() };
    if let Some(reason) = support.violation() {
        return Err(super::set_mesh_settings::refuse("fem3d.support.invalid", reason.clone(), &[("reason", reason.as_str())]));
    }
    Ok(Emit::mutations(vec![Fem3dMutation::CreateSupport(semio_s_artifact_fem_3d_boundary::standards::v1::subsets::any::schema::mutations::create_support::CreateSupport { support, index: None })]))
}
