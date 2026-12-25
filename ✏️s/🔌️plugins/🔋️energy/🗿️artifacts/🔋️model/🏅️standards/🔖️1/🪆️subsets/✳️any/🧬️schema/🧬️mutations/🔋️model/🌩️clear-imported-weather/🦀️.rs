//! ✂️ Energy model mutation — `ClearImportedWeather`: the model no longer names an imported weather file.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Mutation
/// ✂️ `clear-imported-weather` payload.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "clear-imported-weather")]
pub struct ClearImportedWeather {}

/// 🏗️ Builder.
pub fn clear_imported_weather<Op: From<ClearImportedWeather>>() -> Op {
    ClearImportedWeather {}.into()
}
//#endregion 🔖️Mutation
