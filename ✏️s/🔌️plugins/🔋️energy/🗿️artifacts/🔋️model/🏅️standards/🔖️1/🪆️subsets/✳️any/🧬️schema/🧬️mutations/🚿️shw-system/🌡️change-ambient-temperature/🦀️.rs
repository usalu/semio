//! 🌡️ Energy model mutation — `ChangeShwSystemAmbientTemperature`: Change temperature around the tank of one service hot water system, addressed by id.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Mutation
/// 🌡️ `change-shw-system-ambient-temperature` payload. Change temperature around the tank of one service hot water system, addressed by id.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_s_artifact_energy_model_native_derive::EnergyNativeMutation, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[energy_native(schema="🧬️schema/🔣️.json")]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "change-shw-system-ambient-temperature")]
pub struct ChangeShwSystemAmbientTemperature {
    pub id: crate::model::EntityId,
    pub new_ambient_temperature_c: f64,
}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn change_shw_system_ambient_temperature<Op: From<ChangeShwSystemAmbientTemperature>>(id: crate::model::EntityId, new_ambient_temperature_c: f64) -> Op {
    ChangeShwSystemAmbientTemperature { id, new_ambient_temperature_c }.into()
}
//#endregion 🔖️Mutation
