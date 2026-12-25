//! 🌦️ Energy model mutation — `SetWeatherColumn`: one deflated column of the imported weather. One operation per column
//! keeps every operation under the guest's block size; all columns of an import are written, so concurrent imports never mix.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Mutation
/// 🌦️ `set-weather-column` payload.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "set-weather-column")]
pub struct SetWeatherColumn {
    pub column: String,
    pub data: Vec<u8>,
}

/// 🏗️ Builder.
pub fn set_weather_column<Op: From<SetWeatherColumn>>(column: &str, data: Vec<u8>) -> Op {
    SetWeatherColumn { column: column.into(), data }.into()
}
//#endregion 🔖️Mutation
