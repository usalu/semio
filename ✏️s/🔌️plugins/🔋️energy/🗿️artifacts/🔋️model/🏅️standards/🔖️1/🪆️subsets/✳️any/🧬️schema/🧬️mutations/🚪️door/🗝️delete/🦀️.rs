//! 🗝️ Energy model mutation — `DeleteDoor`: Removes one door. Nothing references a door, so it neither cascades nor restricts.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Mutation
/// 🗝️ `delete-door` payload. Removes one door. Nothing references a door, so it neither cascades nor restricts.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_s_artifact_energy_model_native_derive::EnergyNativeMutation, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[energy_native(schema="🧬️schema/🔣️.json")]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "delete-door")]
pub struct DeleteDoor {
    pub id: crate::model::EntityId,
}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn delete_door<Op: From<DeleteDoor>>(id: crate::model::EntityId) -> Op {
    DeleteDoor { id }.into()
}
//#endregion 🔖️Mutation

#[cfg(test)]
#[path = "🧪️native/🦀️.rs"]
mod native_tests;
