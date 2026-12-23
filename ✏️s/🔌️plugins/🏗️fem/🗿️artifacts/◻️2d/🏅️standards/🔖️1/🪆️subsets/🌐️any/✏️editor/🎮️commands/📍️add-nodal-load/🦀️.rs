//! 🏋️ 🏋️ Fem2d play app commands command — `add-nodal-load`.

use semio_plugin::NoConfig;

use semio_plugin::NoConfigMutation;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_s_artifact_fem_2d_load::standards::v1::subsets::any::schema::mutations::add_load;
use semio_s_artifact_fem_2d_load::standards::v1::subsets::any::schema::mutations::create_load_case;

use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemLoad;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemLoadCase;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;

type Fem2dSnapshot = semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;

/// 🪪️ Refuses an id the document does not hold with a coded fault whose `id` param fills the editor's `reference` notice, so an action never silently drops a dangling reference.
pub(super) fn require(known: bool, code: &'static str, id: &str) -> Result<(), Fault> {
    match known {
        true => Ok(()),
        false => Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), format!("'{id}' is not in this document")).with_param("id", id)),
    }
}

/// 📣️ A coded refusal whose params fill its EN/DE notice in the editor's `fault_notices` table.
pub(super) fn refuse(code: &'static str, message: String, params: &[(&str, &str)]) -> Fault {
    params.iter().fold(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message), |fault, (name, value)| fault.with_param(*name, *value))
}

/// 🏋️ Resolves a named case exactly, or seeds one case from the admitted command authority.
pub(super) fn add_load_mutation(doc: &ArtifactView<'_, Fem2dSnapshot>, case_id: Option<&str>, load: FemLoad) -> Result<Fem2dMutation, Fault> {
    if let Some(id) = case_id {
        require(doc.snapshot.load_cases.iter().any(|case| case.id == id), "fem2d.reference.load-case-unknown", id)?;
    }
    let target = case_id.or_else(|| doc.snapshot.load_cases.first().map(|case| case.id.as_str()));
    Ok(match target {
        Some(id) => Fem2dMutation::AddLoad(semio_s_artifact_fem_2d_load::standards::v1::subsets::any::schema::mutations::add_load::AddLoad { case_id: id.into(), load: Box::new(load), index: None }),
        None => Fem2dMutation::CreateLoadCase(semio_s_artifact_fem_2d_load::standards::v1::subsets::any::schema::mutations::create_load_case::CreateLoadCase { load_case: FemLoadCase { id: doc.operation()?.entity_id("case", "load_cases")?, name: "Load Case 1".into(), loads: vec![load], self_weight: false }, index: None }),
    })
}

//#region 🔖️AddNodalLoad
//#endregion 🔖️AddNodalLoad

//#region 🔖️AddMemberUdl
//#endregion 🔖️AddMemberUdl

//#region 🔖️AddAreaLoad
//#endregion 🔖️AddAreaLoad

//#region 🔖️AddLoadCase
//#endregion 🔖️AddLoadCase

//#region 🔖️AddCombination
//#endregion 🔖️AddCombination

//#region 🔖️SetSelfWeight
//#endregion 🔖️SetSelfWeight

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "add-nodal-load")]
pub struct AddNodalLoad {
    pub node_id: String,
    pub dof: FemDof,
    pub value: f64,
    pub case_id: Option<String>,
}

pub fn handle(payload: &AddNodalLoad, doc: &ArtifactView<'_, Fem2dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    require(doc.snapshot.nodes.iter().any(|node| node.id.as_str() == payload.node_id), "fem2d.reference.node-unknown", &payload.node_id)?;
    let load_id = doc.operation()?.entity_id("l", "loads")?;
    let load = FemLoad::Nodal { id: load_id, node_id: payload.node_id.clone(), dof: payload.dof, value: payload.value };
    Ok(Emit::mutations(vec![add_load_mutation(doc, payload.case_id.as_deref(), load)?]))
}

//#region 🧪️Tests
//#endregion 🧪️Tests
