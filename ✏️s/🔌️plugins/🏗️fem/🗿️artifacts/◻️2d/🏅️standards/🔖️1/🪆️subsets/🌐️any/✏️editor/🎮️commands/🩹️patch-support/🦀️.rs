//! 🩹️ Fem2d play app command — `patch-support`: re-targets a support (`nodeId`, `endNodeId`, `regionId`, `edgeIndex`), toggles one restrained DOF (`tx`, `ty`, `rz`) or sets one spring stiffness (`springTx`, `springTy`, `springRz`) → `ChangeSupport`.

use semio_s_artifact_fem_2d_boundary::standards::v1::subsets::any::schema::mutations::change_support::ChangeSupport;
use semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dSupportPatch;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;

use semio_plugin::ArtifactView;

use semio_plugin::ConfigView;

use semio_plugin::Emit;

use semio_plugin::Fault;

use semio_plugin::NoConfig;

use semio_plugin::NoConfigMutation;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use super::add_nodal_load::refuse;

type Fem2dSnapshot = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;

//#region 🔖️PatchSupport
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patch-support")]
pub struct PatchSupport {
    pub id: String,
    pub field: String,
    pub value: String,
}

/// 🩹️ Each inspector control emits only its owned reference, DOF membership or spring stiffness.
pub fn handle(payload: &PatchSupport, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let row = doc.snapshot.supports.iter().find(|row| row.id == payload.id).ok_or_else(|| Fault::from("fem2d.patch.support-missing"))?;
    let mut patch = Fem2dSupportPatch::default();
    let stiffness = || -> Result<f64, Fault> { payload.value.trim().parse().map_err(|_| Fault::from("fem2d.patch.support-value")) };
    match payload.field.as_str() {
        "nodeId" => patch.node_id = Some(payload.value.clone()),
        "endNodeId" => patch.edge_end_node_id = Some(payload.value.clone()),
        "regionId" => patch.edge_region_id = Some(payload.value.clone()),
        "edgeIndex" => patch.edge_index = Some(payload.value.trim().parse().map_err(|_| Fault::from("fem2d.patch.support-value"))?),
        "springTx" => patch.spring_tx = Some(stiffness()?),
        "springTy" => patch.spring_ty = Some(stiffness()?),
        "springRz" => patch.spring_rz = Some(stiffness()?),
        "tx" => patch.tx = Some(payload.value.trim().parse().map_err(|_| Fault::from("fem2d.patch.support-value"))?),
        "ty" => patch.ty = Some(payload.value.trim().parse().map_err(|_| Fault::from("fem2d.patch.support-value"))?),
        "rz" => patch.rz = Some(payload.value.trim().parse().map_err(|_| Fault::from("fem2d.patch.support-value"))?),
        _ => return Err(Fault::from("fem2d.patch.support-field")),
    }
    let candidate = patch.candidate(row);
    if candidate == *row { return Ok(Emit::default()); }
    if let Some(region) = doc.snapshot.regions.iter().find(|region| region.id == candidate.edge.region_id) {
        let (count, index) = (region.edges().count(), candidate.edge.index);
        if index >= count {
            return Err(refuse("fem2d.edge-load.edge-unknown", format!("region '{}' has {count} edges, not edge {index}", region.id), &[("region", region.id.as_str()), ("edge", index.to_string().as_str()), ("count", count.to_string().as_str())]));
        }
    }
    if let Some(reason) = candidate.violation() {
        return Err(refuse("fem2d.support.invalid", reason.clone(), &[("reason", reason.as_str())]));
    }
    Ok(Emit::mutations(vec![Fem2dMutation::ChangeSupport(ChangeSupport { id: payload.id.clone(), patch })]))
}
//#endregion 🔖️PatchSupport

//#region 🧪️Tests
//#endregion 🧪️Tests
