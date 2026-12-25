//! 🌦️ Energy model mutation — `SelectImportedWeather`: the model's weather is an imported file; its columns are set by the
//! `set-weather-column` operations of the same edit.

use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
use crate::snapshot::imported_weather::ImportedWeatherSource;

//#region 🔖️Mutation
/// 🌦️ `select-imported-weather` payload.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "select-imported-weather")]
pub struct SelectImportedWeather {
    #[dsl(block)]
    pub source: ImportedWeatherSource,
}

/// 🏗️ Builder.
pub fn select_imported_weather<Op: From<SelectImportedWeather>>(source: ImportedWeatherSource) -> Op {
    SelectImportedWeather { source }.into()
}
//#endregion 🔖️Mutation
