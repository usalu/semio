//! ✂️ `remove-selection-constraint` — removes one property constraint by BASE-state index.

use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase", validate = "Self::admit", validate_controlled = "Self::admit_controlled")]
pub struct RemoveSelectionConstraint {
    pub index: usize,
    pub expected_id: String,
}

impl RemoveSelectionConstraint {
    /// 🛂️ Refuses the payload the schema's limits refuse.
    pub fn admit(&self) -> Result<(), semio_framework_value::ValueError> { semio_s_artifact_norm_iso16757_diff::admit_expected_id(&self.expected_id) }

    fn admit_controlled(&self, control: &mut semio_framework_value::native_decoding::NativeDecodeControl<'_>) -> Result<(), semio_framework_value::ValueError> {
        control.step()?;
        self.admit()
    }
}

impl<Op> protocol::MutationKind<Iso16757Snapshot, Op> for RemoveSelectionConstraint where Op: protocol::Mutation<Iso16757Snapshot, Diff = semio_s_artifact_norm_iso16757_diff::Iso16757Diff> + From<crate::add_selection_constraint::mutation::AddSelectionConstraint> { const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "remove", entity: "selection-constraint", kind: "remove-selection-constraint", record: "RemovedSelectionConstraint" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Remove selection constraint #{}", self.index), &format!("Auswahlbedingung #{} entfernen", self.index))
    }
}

impl<Op> protocol::ColdMutationKind<Iso16757Snapshot, Op> for RemoveSelectionConstraint where Op: protocol::ColdMutation<Iso16757Snapshot, ReferenceDiff = semio_s_artifact_norm_iso16757_diff::Iso16757Diff> + From<crate::add_selection_constraint::mutation::AddSelectionConstraint> {
    fn diff(&self, base: &Iso16757Snapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<Iso16757Snapshot>>::ReferenceDiff> {
        crate::remove_selection_constraint::diff::diff(self, base)
    }
    fn inverse(&self, base: &Iso16757Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        crate::remove_selection_constraint::inverse::inverse(self, base)?
    
    })
}
}
//#endregion 🔖️Payload
