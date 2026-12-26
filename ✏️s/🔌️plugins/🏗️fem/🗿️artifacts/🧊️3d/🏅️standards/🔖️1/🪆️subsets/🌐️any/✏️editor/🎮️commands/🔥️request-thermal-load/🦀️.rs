//! 🔥️ Fem3d play app command — `request-thermal-load`: opens the temperature load form for one solid. Agents and scripts dispatch `addThermalLoad` with the arguments directly.

use semio_plugin::kernel::Effect;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation, RequestId};
use semio_framework_value::{DslValue, ToValue};
use semio_framework_value_derive::FromValue;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "request-thermal-load")]
pub struct RequestThermalLoad {
    pub solid_id: String,
    pub case_id: String,
}

/// 🔥️ Checks the named target and opens the prefilled form; it changes nothing by itself.
pub fn handle(payload: &RequestThermalLoad, doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    super::add_nodal_load::require(doc.snapshot.solids.iter().any(|solid| solid.id == payload.solid_id), "fem3d.reference.solid-unknown", &payload.solid_id)?;
    if !payload.case_id.is_empty() {
        super::add_nodal_load::require(doc.snapshot.load_cases.iter().any(|case| case.id == payload.case_id), "fem3d.reference.load-case-unknown", &payload.case_id)?;
    }
    let mut args = vec![
        ("solidId".to_string(), payload.solid_id.to_value()),
    ];
    if !payload.case_id.is_empty() {
        args.push(("caseId".to_string(), payload.case_id.to_value()));
    }
    Ok(Emit::effect(Effect::OpenDialog { req: RequestId(159), dialog_id: "addThermalLoad".into(), args: Some(DslValue::Object(args)) }))
}
