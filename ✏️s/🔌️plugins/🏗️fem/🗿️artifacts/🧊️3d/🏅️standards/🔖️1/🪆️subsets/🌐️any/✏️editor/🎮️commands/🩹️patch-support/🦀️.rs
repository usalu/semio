//! 🩹️ Fem3d play app command — `patch-support`: one-field edit of a support (`nodeId`, `faceSolidId`, `faceIndex`, the DOF toggles `tx`…`rz`
//! or the stiffnesses `springTx`…`springRz`) → `ChangeSupport`.

use semio_s_artifact_fem_3d_boundary::standards::v1::subsets::any::schema::mutations::change_support::ChangeSupport;
use semio_s_artifact_fem_3d_diff::standards::v1::subsets::any::schema::diff::Fem3dSupportPatch;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;

use semio_plugin::ArtifactView;

use semio_plugin::ConfigView;

use semio_plugin::Emit;

use semio_plugin::Fault;

use semio_plugin::NoConfig;

use semio_plugin::NoConfigMutation;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use super::set_mesh_settings::refuse;

type Fem3dSnapshot = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;

//#region 🔖️PatchSupport
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patch-support")]
pub struct PatchSupport {
    pub id: String,
    pub field: String,
    pub value: String,
}

fn flag(value: &str) -> Result<bool, Fault> {
    match value.trim() {
        "true" | "1" | "on" => Ok(true),
        "false" | "0" | "off" | "" => Ok(false),
        _ => Err(Fault::from("fem3d.patch.support-value")),
    }
}

/// 🛡️ A DOF toggle keeps the restrained set in the canonical `Tx…Rz` order whatever order the
/// user pressed them in, so two supports restraining the same DOFs compare equal.
pub fn handle(payload: &PatchSupport, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let row = doc.snapshot.supports.iter().find(|row| row.id == payload.id).ok_or_else(|| Fault::from("fem3d.patch.support-missing"))?;
    let mut patch = Fem3dSupportPatch::default();
    let invalid = || Fault::from("fem3d.patch.support-value");
    let text = payload.value.trim();
    let restrained = || -> Result<bool, Fault> { flag(text) };
    let stiffness = || -> Result<f64, Fault> { text.parse().map_err(|_| invalid()) };
    match payload.field.as_str() {
        "nodeId" => patch.node_id = Some(text.into()),
        "tx" => patch.tx = Some(restrained()?),
        "ty" => patch.ty = Some(restrained()?),
        "tz" => patch.tz = Some(restrained()?),
        "rx" => patch.rx = Some(restrained()?),
        "ry" => patch.ry = Some(restrained()?),
        "rz" => patch.rz = Some(restrained()?),
        "springTx" => patch.spring_tx = Some(stiffness()?),
        "springTy" => patch.spring_ty = Some(stiffness()?),
        "springTz" => patch.spring_tz = Some(stiffness()?),
        "springRx" => patch.spring_rx = Some(stiffness()?),
        "springRy" => patch.spring_ry = Some(stiffness()?),
        "springRz" => patch.spring_rz = Some(stiffness()?),
        "faceSolidId" => patch.face_solid_id = Some(text.into()),
        "faceIndex" => patch.face_index = Some(text.parse().map_err(|_| invalid())?),
        _ => return Err(Fault::from("fem3d.patch.support-field")),
    }
    let candidate = patch.candidate(row);
    if candidate == *row { return Ok(Emit::default()); }
    if !candidate.face.is_none() {
        let solid = doc.snapshot.solids.iter().find(|solid| solid.id == candidate.face.solid_id);
        super::add_nodal_load::require(solid.is_some(), "fem3d.reference.solid-unknown", &candidate.face.solid_id)?;
        let count = super::add_face_load::face_count(solid.expect("checked above"));
        if candidate.face.index >= count {
            return Err(refuse("fem3d.face-load.face-unknown", format!("solid '{}' has {count} faces, not face {}", candidate.face.solid_id, candidate.face.index), &[("solid", candidate.face.solid_id.as_str()), ("face", candidate.face.index.to_string().as_str()), ("count", count.to_string().as_str())]));
        }
    }
    if let Some(reason) = candidate.violation() {
        return Err(refuse("fem3d.support.invalid", reason.clone(), &[("reason", reason.as_str())]));
    }
    Ok(Emit::mutations(vec![Fem3dMutation::ChangeSupport(ChangeSupport { id: payload.id.clone(), patch })]))
}
//#endregion 🔖️PatchSupport

//#region 🧪️Tests
//#endregion 🧪️Tests
