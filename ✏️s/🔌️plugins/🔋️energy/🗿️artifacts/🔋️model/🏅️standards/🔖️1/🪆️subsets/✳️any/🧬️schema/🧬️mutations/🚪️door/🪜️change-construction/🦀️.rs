//! 🪜️ Energy model mutation — `ChangeDoorConstruction`: Assigns another construction to one door, which also decides whether it is opaque or glazed.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Mutation
/// 🪜️ `change-door-construction` payload. Assigns another construction to one door, which also decides whether it is opaque or glazed.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_s_artifact_energy_model_native_derive::EnergyNativeMutation, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[energy_native(schema="🧬️schema/🔣️.json")]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "change-door-construction")]
pub struct ChangeDoorConstruction {
    pub id: crate::model::EntityId,
    pub new_construction_id: crate::model::EntityId,
}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn change_door_construction<Op: From<ChangeDoorConstruction>>(id: crate::model::EntityId, new_construction_id: crate::model::EntityId) -> Op {
    ChangeDoorConstruction { id, new_construction_id }.into()
}
//#endregion 🔖️Mutation
