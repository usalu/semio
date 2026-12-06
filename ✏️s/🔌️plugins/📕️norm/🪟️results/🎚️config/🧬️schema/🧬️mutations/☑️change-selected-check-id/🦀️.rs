//! ☑️ Changes the selected compliance result by its stable check id without replacing unrelated config.

use crate::diff::NormResultsWindowConfigDiff;
use crate::schema::NormResultsWindowConfig;
use crate::mutations::NormResultsWindowConfigMutation;

#[path = "🔺️diff/🦀️.rs"]
mod diff;
#[path = "↩️inverse/🦀️.rs"]
mod inverse;

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "change-selected-check-id")]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangeSelectedCheckId {
    pub id: Option<String>,
}

impl protocol::MutationKind<NormResultsWindowConfig, NormResultsWindowConfigMutation> for ChangeSelectedCheckId {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "selected-check-id", kind: "change-selected-check-id", record: "ChangedSelectedCheckId" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&{
        match &self.id {
            Some(id) => format!("Select compliance check {id}"),
            None => "Clear selected compliance check".into(),
        }
        }, &{
        match &self.id {
            Some(id) => format!("Konformitätsprüfung {id} auswählen"),
            None => "Auswahl der Konformitätsprüfung aufheben".into(),
        }
        })
    }
}

impl protocol::ColdMutationKind<NormResultsWindowConfig, NormResultsWindowConfigMutation> for ChangeSelectedCheckId {
    fn diff(&self, base: &NormResultsWindowConfig) -> protocol::MutationOutcome<NormResultsWindowConfigDiff> {
        diff::diff(self, base)
    }
    fn inverse(&self, base: &NormResultsWindowConfig) -> Result<Vec<NormResultsWindowConfigMutation>, semio_framework_value::ValueError> {
        inverse::inverse(self, base)
    }
}

#[cfg(test)]
#[path = "🧪️tests/✅apply/🦀️.rs"]
mod named_test;
