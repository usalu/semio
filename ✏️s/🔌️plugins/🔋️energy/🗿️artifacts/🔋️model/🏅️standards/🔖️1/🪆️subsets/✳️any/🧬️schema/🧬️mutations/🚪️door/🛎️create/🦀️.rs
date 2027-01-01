//! 🛎️ Energy model mutation — `CreateDoor`: Adds one door to a host surface; a construction of opaque layers makes it opaque, a glazing stack glazed.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Mutation
/// 🛎️ `create-door` payload. Adds one door to a host surface; a construction of opaque layers makes it opaque, a glazing stack glazed.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_s_artifact_energy_model_native_derive::EnergyNativeMutation, semio_s_artifact_energy_model_native_derive::EnergyNativeRowBirth, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[energy_native(schema="🧬️schema/🔣️.json")]
#[energy_native_birth(schema="🧬️schema/🔣️.json")]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "create-door")]
pub struct CreateDoor {
    pub id: crate::model::EntityId,
    pub name: String,
    pub surface_id: crate::model::EntityId,
    pub construction_id: crate::model::EntityId,
    pub area_m2: f64,
    pub height_m: f64,
    pub sill_height_m: f64,
    pub vertices_m: Vec<[f64; 3]>,
    pub index: Option<u32>,
}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn create_door<Op: From<CreateDoor>>(id: crate::model::EntityId, name: String, surface_id: crate::model::EntityId, construction_id: crate::model::EntityId, area_m2: f64, height_m: f64, sill_height_m: f64, vertices_m: Vec<[f64; 3]>, index: Option<u32>) -> Op {
    CreateDoor { id, name, surface_id, construction_id, area_m2, height_m, sill_height_m, vertices_m, index }.into()
}
//#endregion 🔖️Mutation

#[cfg(test)]
#[path = "🧪️native/🦀️.rs"]
mod native_tests;
