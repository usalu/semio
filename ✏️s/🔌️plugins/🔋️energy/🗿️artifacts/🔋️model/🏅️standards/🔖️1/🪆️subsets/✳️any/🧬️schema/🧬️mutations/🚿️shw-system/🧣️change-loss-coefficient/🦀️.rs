//! 🧣️ Energy model mutation — `ChangeShwSystemLossCoefficient`: Change tank heat loss coefficient of one service hot water system, addressed by id.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Mutation
/// 🧣️ `change-shw-system-loss-coefficient` payload. Change tank heat loss coefficient of one service hot water system, addressed by id.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_s_artifact_energy_model_native_derive::EnergyNativeMutation, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[energy_native(schema="🧬️schema/🔣️.json")]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "change-shw-system-loss-coefficient")]
pub struct ChangeShwSystemLossCoefficient {
    pub id: crate::model::EntityId,
    pub new_ua_w_per_k: f64,
}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn change_shw_system_loss_coefficient<Op: From<ChangeShwSystemLossCoefficient>>(id: crate::model::EntityId, new_ua_w_per_k: f64) -> Op {
    ChangeShwSystemLossCoefficient { id, new_ua_w_per_k }.into()
}
//#endregion 🔖️Mutation
