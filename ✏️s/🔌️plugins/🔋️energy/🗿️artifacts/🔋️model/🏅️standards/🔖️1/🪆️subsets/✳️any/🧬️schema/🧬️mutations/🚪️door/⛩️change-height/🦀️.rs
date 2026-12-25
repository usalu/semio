//! ⛩️ Energy model mutation — `ChangeDoorHeight`: Sets one door's head-to-sill height in metres.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Mutation
/// ⛩️ `change-door-height` payload. Sets one door's head-to-sill height in metres.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_s_artifact_energy_model_native_derive::EnergyNativeMutation, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[energy_native(schema="🧬️schema/🔣️.json")]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "change-door-height")]
pub struct ChangeDoorHeight {
    pub id: crate::model::EntityId,
    pub new_height_m: f64,
}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn change_door_height<Op: From<ChangeDoorHeight>>(id: crate::model::EntityId, new_height_m: f64) -> Op {
    ChangeDoorHeight { id, new_height_m }.into()
}
//#endregion 🔖️Mutation
