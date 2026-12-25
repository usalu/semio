//! 🚏️ Energy model mutation — `ChangeDoorArea`: Sets one door's area in square metres.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Mutation
/// 🚏️ `change-door-area` payload. Sets one door's area in square metres.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_s_artifact_energy_model_native_derive::EnergyNativeMutation, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[energy_native(schema="🧬️schema/🔣️.json")]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "change-door-area")]
pub struct ChangeDoorArea {
    pub id: crate::model::EntityId,
    pub new_area_m2: f64,
}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn change_door_area<Op: From<ChangeDoorArea>>(id: crate::model::EntityId, new_area_m2: f64) -> Op {
    ChangeDoorArea { id, new_area_m2 }.into()
}
//#endregion 🔖️Mutation
