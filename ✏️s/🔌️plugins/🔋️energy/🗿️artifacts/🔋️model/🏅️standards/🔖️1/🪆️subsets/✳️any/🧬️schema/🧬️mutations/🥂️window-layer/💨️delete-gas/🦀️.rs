//! 💨️ Energy model mutation — `DeleteGasMaterial`: Removes one gas gap; refused while a construction still names it as a layer.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Mutation
/// 💨️ `delete-gas-material` payload. Removes one gas gap; refused while a construction still names it as a layer.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_s_artifact_energy_model_native_derive::EnergyNativeMutation, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[energy_native(schema="🧬️schema/🔣️.json")]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "delete-gas-material")]
pub struct DeleteGasMaterial {
    pub id: crate::model::EntityId,
}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn delete_gas_material<Op: From<DeleteGasMaterial>>(id: crate::model::EntityId) -> Op {
    DeleteGasMaterial { id }.into()
}
//#endregion 🔖️Mutation
