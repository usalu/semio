//! 🗯️ Fem2d play app command — `request-edge-support`: opens the line support form for one region edge. Agents and scripts dispatch `addEdgeSupport` with the arguments directly.

use semio_plugin::kernel::Effect;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation, RequestId};
use semio_framework_value::{DslValue, ToValue};
use semio_framework_value_derive::FromValue;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "request-edge-support")]
pub struct RequestEdgeSupport {
    pub region_id: String,
    pub edge: u32,
}

/// 🗯️ Checks the named target and opens the prefilled form; it changes nothing by itself.
pub fn handle(payload: &RequestEdgeSupport, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let region = doc.snapshot.regions.iter().find(|region| region.id == payload.region_id);
    super::add_nodal_load::require(region.is_some(), "fem2d.reference.region-unknown", &payload.region_id)?;
    let count = region.expect("checked above").edges().count();
    if payload.edge as usize >= count {
        return Err(super::add_nodal_load::refuse("fem2d.edge-load.edge-unknown", format!("region '{}' has {count} edges, not edge {}", payload.region_id, payload.edge), &[("region", payload.region_id.as_str()), ("edge", payload.edge.to_string().as_str()), ("count", count.to_string().as_str())]));
    }
    let args = vec![
        ("regionId".to_string(), payload.region_id.to_value()),
        ("edge".to_string(), payload.edge.to_value()),
    ];
    Ok(Emit::effect(Effect::OpenDialog { req: RequestId(154), dialog_id: "addEdgeSupport".into(), args: Some(DslValue::Object(args)) }))
}
