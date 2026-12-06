//! 🔺️ The sparse delta of the shared Norm Results-window configuration: the one field a mutation sets, with its new value.

use crate::schema::NormResultsWindowConfig;

/// 🎯️ The new selected compliance check by its stable id (`None` clears the selection).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct SelectedCheck {
    pub id: Option<String>,
}

/// 🔺️ Sparse field delta over [`NormResultsWindowConfig`].
#[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase", default))]
#[value(rename_all = "camelCase", default)]
pub struct NormResultsWindowConfigDiff {
    pub selected_check: Option<SelectedCheck>,
}

impl protocol::MutationDiff<NormResultsWindowConfig> for NormResultsWindowConfigDiff {}

impl protocol::ColdMutationDiff<NormResultsWindowConfig> for NormResultsWindowConfigDiff {
    fn absorb(&mut self, other: Self) {
        if other.selected_check.is_some() {
            self.selected_check = other.selected_check;
        }
    }

    fn apply(&self, unpublished: &mut NormResultsWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        *unpublished = NormResultsWindowConfig { selected_check_id: self.selected_check.as_ref().map_or_else(|| base.selected_check_id.clone(), |selected| selected.id.clone()) };
        Ok(())
    }
}

impl protocol::DiffAlgebra<NormResultsWindowConfig> for NormResultsWindowConfigDiff {
    fn is_empty(&self) -> bool {
        self.selected_check.is_none()
    }
}

impl protocol::ColdDiffAlgebra<NormResultsWindowConfig> for NormResultsWindowConfigDiff {
    fn inverse(&self, base: &NormResultsWindowConfig) -> Self {
        Self { selected_check: self.selected_check.as_ref().map(|_| SelectedCheck { id: base.selected_check_id.clone() }) }
    }
}
