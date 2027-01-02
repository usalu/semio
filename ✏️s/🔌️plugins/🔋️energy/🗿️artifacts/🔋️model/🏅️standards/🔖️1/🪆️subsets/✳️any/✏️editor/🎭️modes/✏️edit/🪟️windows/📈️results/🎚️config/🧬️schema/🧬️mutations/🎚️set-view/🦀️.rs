//! 🎚️ Sets the view of ONE addressed `energy.results` window.

use super::{EnergyResultsWindowConfig, EnergyResultsWindowConfigDiff, EnergyResultsWindowConfigMutation, ResultsViewState};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[dsl(keyword = "set-view")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetView {
    #[dsl(block)]
    pub view: ResultsViewState,
}

impl protocol::MutationKind<EnergyResultsWindowConfig, EnergyResultsWindowConfigMutation> for SetView {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "view", kind: "set-view", record: "SetView" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set results view", "Ergebnisansicht setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["view".into()]
    }
}

impl protocol::ColdMutationKind<EnergyResultsWindowConfig, EnergyResultsWindowConfigMutation> for SetView {
    fn diff(&self, base: &EnergyResultsWindowConfig) -> protocol::MutationOutcome<EnergyResultsWindowConfigDiff> {
        if !self.view.is_valid() { return protocol::MutationOutcome::error("mutation.invalid-view", "The results view contains invalid or oversized values.", ["view"]); }
        if base.view == self.view {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The results window already holds this view.");
        }
        protocol::MutationOutcome::new(EnergyResultsWindowConfigDiff { view: Some(self.view.clone()) })
    }
    fn inverse(&self, base: &EnergyResultsWindowConfig) -> Result<Vec<EnergyResultsWindowConfigMutation>, semio_framework_value::ValueError> {
        Ok((base.view != self.view).then(|| EnergyResultsWindowConfigMutation::SetView(SetView { view: base.view.clone() })).into_iter().collect())
    }
}

#[cfg(test)]
#[path = "🧪️tests/⚖️law/🦀️.rs"]
mod law_tests;
