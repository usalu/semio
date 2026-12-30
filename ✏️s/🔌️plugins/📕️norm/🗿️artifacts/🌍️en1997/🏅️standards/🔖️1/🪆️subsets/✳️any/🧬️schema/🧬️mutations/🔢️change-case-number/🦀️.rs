//! 🔢️ `change-case-number` — sets, adds or (with an empty value) removes one number input of a design case; the diff and inverse are the shared `design_case` logic.
use semio_s_artifact_norm_en1997_model::En1997Snapshot;
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeCaseNumber {
    pub case_id: String,
    pub key: String,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub value: Option<f64>,
}
impl<Op> protocol::MutationKind<En1997Snapshot, Op> for ChangeCaseNumber where Op: protocol::Mutation<En1997Snapshot, Diff = semio_s_artifact_norm_en1997_diff::En1997Diff> + From<crate::change_case_number::ChangeCaseNumber> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "case-number", kind: "change-case-number", record: "ChangeCaseNumber" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native(&format!("Set number input {1} of case {0}", self.case_id, self.key), &format!("Zahleneingabe {1} von Fall {0} setzen", self.case_id, self.key)) }
    fn target(&self) -> Vec<String> { vec![self.case_id.clone(), self.key.clone()] }
}

impl<Op> protocol::ColdMutationKind<En1997Snapshot, Op> for ChangeCaseNumber where Op: protocol::ColdMutation<En1997Snapshot, ReferenceDiff = semio_s_artifact_norm_en1997_diff::En1997Diff> + From<crate::change_case_number::ChangeCaseNumber> {
    fn diff(&self, base: &En1997Snapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<En1997Snapshot>>::ReferenceDiff> { crate::change_case_number::diff::diff(self, base) }
    fn inverse(&self, base: &En1997Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(match crate::change_case_number::inverse::inverse(self, base) {
            Some(inverse) => vec![Op::from(inverse)],
            None => Vec::new(),
        })
    }
}

//#region 🪢️Mounts
#[path = "🔺️diff/🦀️.rs"]
pub mod diff;
#[path = "↩️inverse/🦀️.rs"]
pub mod inverse;
//#endregion 🪢️Mounts
