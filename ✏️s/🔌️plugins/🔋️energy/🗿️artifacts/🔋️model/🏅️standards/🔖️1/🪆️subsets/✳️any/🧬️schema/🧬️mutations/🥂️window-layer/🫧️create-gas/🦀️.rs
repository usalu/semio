//! 🫧️ Energy model mutation — `CreateGasMaterial`: Adds one gas gap at a stated position of the model's list.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Mutation
/// 🫧️ `create-gas-material` payload. Adds one gas gap at a stated position of the model's list.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_s_artifact_energy_model_native_derive::EnergyNativeMutation, semio_framework_value::NativeReceive, semio_s_artifact_energy_model_native_derive::EnergyNativeRowBirth, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[energy_native(schema="🧬️schema/🔣️.json")]
#[energy_native_birth(schema="🧬️schema/🔣️.json")]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "create-gas-material")]
pub struct CreateGasMaterial {
    pub index: u32,
    pub id: crate::model::EntityId,
    pub name: String,
    pub thickness_m: f64,
    pub gas: crate::model::GasKind,
}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn create_gas_material<Op: From<CreateGasMaterial>>(index: u32, id: crate::model::EntityId, name: String, thickness_m: f64, gas: crate::model::GasKind) -> Op {
    CreateGasMaterial { index, id, name, thickness_m, gas }.into()
}
//#endregion 🔖️Mutation
