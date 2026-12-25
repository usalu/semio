//! 🧵️ Energy model mutation — `ReplaceDoorVertices`: Replaces one door's polygon in the plane of its host; an empty polygon derives the rectangle again.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Mutation
/// 🧵️ `replace-door-vertices` payload. Replaces one door's polygon in the plane of its host; an empty polygon derives the rectangle again.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_s_artifact_energy_model_native_derive::EnergyNativeMutation, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[energy_native(schema="🧬️schema/🔣️.json")]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "replace-door-vertices")]
pub struct ReplaceDoorVertices {
    pub id: crate::model::EntityId,
    pub new_vertices_m: Vec<[f64; 3]>,
}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn replace_door_vertices<Op: From<ReplaceDoorVertices>>(id: crate::model::EntityId, new_vertices_m: Vec<[f64; 3]>) -> Op {
    ReplaceDoorVertices { id, new_vertices_m }.into()
}
//#endregion 🔖️Mutation
