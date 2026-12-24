//! 🧬️ Energy results window-config mutations: one verb, `set-view`.

use super::{EnergyResultsWindowConfig, EnergyResultsWindowConfigDiff, ResultsViewState};
#[path = "🎚️set-view/🦀️.rs"]
mod set_view;
pub use set_view::SetView;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(tag = "kind", rename_all = "kebab-case")]
#[mutations(snapshot = EnergyResultsWindowConfig, diff = EnergyResultsWindowConfigDiff, schema = "energy.resultswindowconfig", reference = EnergyResultsWindowConfig, reference_diff = EnergyResultsWindowConfigDiff)]
pub enum EnergyResultsWindowConfigMutation {
    #[dsl(key = "set-view")]
    SetView(SetView),
}
