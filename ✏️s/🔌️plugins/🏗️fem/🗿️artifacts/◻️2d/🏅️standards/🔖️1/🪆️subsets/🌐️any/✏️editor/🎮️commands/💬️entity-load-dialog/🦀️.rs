//! 💬️ Fem2d play app command — `request-entity-load`: opens the load form that fits one node, member or region. Agents and scripts dispatch the add command with the arguments directly.

use semio_plugin::kernel::Effect;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation, RequestId};
use semio_framework_value::{DslValue, ToValue};
use semio_framework_value_derive::FromValue;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "request-entity-load")]
pub struct RequestEntityLoad {
    pub target_kind: String,
    pub target_id: String,
    pub case_id: String,
}

/// 💬️ Picks the load command of the target's kind and opens its prefilled form; it changes nothing by itself.
pub fn handle(payload: &RequestEntityLoad, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::element_id;
    let id = payload.target_id.as_str();
    let (dialog, key, known, code) = match payload.target_kind.as_str() {
        "node" => ("addNodalLoad", "nodeId", doc.snapshot.nodes.iter().any(|node| node.id.as_str() == id), "fem2d.reference.node-unknown"),
        "element" => ("addMemberUdl", "elementId", doc.snapshot.elements.iter().any(|element| element_id(element) == id), "fem2d.reference.element-unknown"),
        "region" => ("addAreaLoad", "regionId", doc.snapshot.regions.iter().any(|region| region.id == id), "fem2d.reference.region-unknown"),
        other => return Err(super::add_nodal_load::refuse("fem2d.load.target-kind", format!("'{other}' takes no load"), &[("kind", other)])),
    };
    super::add_nodal_load::require(known, code, id)?;
    let mut args = vec![(key.to_string(), payload.target_id.to_value())];
    if !payload.case_id.is_empty() {
        super::add_nodal_load::require(doc.snapshot.load_cases.iter().any(|case| case.id == payload.case_id), "fem2d.reference.load-case-unknown", &payload.case_id)?;
        args.push(("caseId".to_string(), payload.case_id.to_value()));
    }
    Ok(Emit::effect(Effect::OpenDialog { req: RequestId(165), dialog_id: dialog.into(), args: Some(DslValue::Object(args)) }))
}
