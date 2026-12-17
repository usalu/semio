//! 🧱️ Fem3d play app command — `add-face-support`: a support spread over every mesh node of one face of a solid (0 the base, 1 the top, 2 and up the side walls over the footprint edges), restraining `fixed` translations (tx, ty, tz) and optionally carrying a distributed spring in N/m per m².

use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSupport;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSupportFace;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSupportSpring;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
use super::set_mesh_settings::refuse;

type Fem3dSnapshot = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;

//#region 🔖️AddFaceSupport
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "add-face-support")]
pub struct AddFaceSupport {
    pub solid_id: String,
    pub face: u32,
    pub fixed: Vec<semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof>,
    pub spring_tx: Option<f64>,
    pub spring_ty: Option<f64>,
    pub spring_tz: Option<f64>,
}

/// 🧱️ Adds one support on a face of a solid; a face the solid does not have is refused.
pub fn handle(payload: &AddFaceSupport, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let solid = doc.snapshot.solids.iter().find(|solid| solid.id == payload.solid_id);
    super::add_nodal_load::require(solid.is_some(), "fem3d.reference.solid-unknown", &payload.solid_id)?;
    let count = super::add_face_load::face_count(solid.expect("checked above"));
    if payload.face as usize >= count {
        return Err(refuse("fem3d.face-load.face-unknown", format!("solid '{}' has {count} faces, not face {}", payload.solid_id, payload.face), &[("solid", payload.solid_id.as_str()), ("face", payload.face.to_string().as_str()), ("count", count.to_string().as_str())]));
    }
    let id = doc.operation()?.entity_id("sup", "supports")?;
    let spring = FemSupportSpring { tx: payload.spring_tx.unwrap_or_default(), ty: payload.spring_ty.unwrap_or_default(), tz: payload.spring_tz.unwrap_or_default(), rx: 0.0, ry: 0.0, rz: 0.0 };
    let support = FemSupport { id, node_id: String::new(), fixed: payload.fixed.clone(), spring, face: FemSupportFace { solid_id: payload.solid_id.clone(), index: payload.face as usize } };
    if let Some(reason) = support.violation() {
        return Err(refuse("fem3d.support.invalid", reason.clone(), &[("reason", reason.as_str())]));
    }
    Ok(Emit::mutations(vec![Fem3dMutation::CreateSupport(semio_s_artifact_fem_3d_boundary::standards::v1::subsets::any::schema::mutations::create_support::CreateSupport { support, index: None })]))
}
//#endregion 🔖️AddFaceSupport
