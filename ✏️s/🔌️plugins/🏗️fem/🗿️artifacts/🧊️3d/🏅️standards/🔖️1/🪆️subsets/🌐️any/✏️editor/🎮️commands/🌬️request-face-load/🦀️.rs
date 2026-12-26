//! 🌬️ Fem3d play app command — `request-face-load`: opens the face load form for one face of a solid. Agents and scripts dispatch `addFaceLoad` with the arguments directly.

use semio_plugin::kernel::Effect;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation, RequestId};
use semio_framework_value::{DslValue, ToValue};
use semio_framework_value_derive::FromValue;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "request-face-load")]
pub struct RequestFaceLoad {
    pub solid_id: String,
    pub face: u32,
    pub case_id: String,
}

/// 🌬️ Checks the named target and opens the prefilled form; it changes nothing by itself.
pub fn handle(payload: &RequestFaceLoad, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let solid = doc.snapshot.solids.iter().find(|solid| solid.id == payload.solid_id);
    super::add_nodal_load::require(solid.is_some(), "fem3d.reference.solid-unknown", &payload.solid_id)?;
    let count = super::add_face_load::face_count(solid.expect("checked above"));
    if payload.face as usize >= count {
        return Err(super::set_mesh_settings::refuse("fem3d.face-load.face-unknown", format!("solid '{}' has {count} faces, not face {}", payload.solid_id, payload.face), &[("solid", payload.solid_id.as_str()), ("face", payload.face.to_string().as_str()), ("count", count.to_string().as_str())]));
    }
    if !payload.case_id.is_empty() {
        super::add_nodal_load::require(doc.snapshot.load_cases.iter().any(|case| case.id == payload.case_id), "fem3d.reference.load-case-unknown", &payload.case_id)?;
    }
    let mut args = vec![
        ("solidId".to_string(), payload.solid_id.to_value()),
        ("face".to_string(), payload.face.to_value()),
    ];
    if !payload.case_id.is_empty() {
        args.push(("caseId".to_string(), payload.case_id.to_value()));
    }
    Ok(Emit::effect(Effect::OpenDialog { req: RequestId(155), dialog_id: "addFaceLoad".into(), args: Some(DslValue::Object(args)) }))
}
