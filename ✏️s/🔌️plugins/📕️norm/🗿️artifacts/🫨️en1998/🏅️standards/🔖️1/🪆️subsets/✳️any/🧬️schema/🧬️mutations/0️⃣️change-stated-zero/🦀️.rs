//! 0️⃣ `change-stated-zero` — says that an entry's 0 is meant, and why; stating the same entry again replaces the reason. The checks judge the statement, so undo restores also one that contradicts its document.

use semio_s_artifact_norm_en1998_model::En1998Snapshot;

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeStatedZero {
    pub path: String,
    pub new_reason: String,
}

impl<Op> protocol::MutationKind<En1998Snapshot, Op> for ChangeStatedZero where Op: protocol::Mutation<En1998Snapshot, Diff = semio_s_artifact_norm_en1998_diff::En1998Diff> + From<crate::change_stated_zero::ChangeStatedZero> + From<crate::remove_stated_zero::RemoveStatedZero> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "stated-zero", kind: "change-stated-zero", record: "ChangedStatedZero" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("State that the 0 at {} is meant: {}", self.path, self.new_reason), &format!("Die 0 bei {} als gemeint bestätigen: {}", self.path, self.new_reason))
    }
    fn target(&self) -> Vec<String> {
        vec![self.path.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<En1998Snapshot, Op> for ChangeStatedZero where Op: protocol::ColdMutation<En1998Snapshot, ReferenceDiff = semio_s_artifact_norm_en1998_diff::En1998Diff> + From<crate::change_stated_zero::ChangeStatedZero> + From<crate::remove_stated_zero::RemoveStatedZero> {
    fn diff(&self, base: &En1998Snapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<En1998Snapshot>>::ReferenceDiff> {
        crate::change_stated_zero::diff::diff(self, base)
    }
    fn inverse(&self, base: &En1998Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        crate::change_stated_zero::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Payload

/// ↩️ States again what `diff` withdraws from `base`; the inverse of an edit that changes or removes a stated entry begins with these steps, because undo applies its steps from the last to the first.
pub fn restating<Op: From<ChangeStatedZero>>(diff: &semio_s_artifact_norm_en1998_diff::En1998Diff, base: &En1998Snapshot) -> impl Iterator<Item = Op> {
    diff.withdrawn_zeros(base).into_iter().map(|statement| Op::from(ChangeStatedZero { path: statement.path, new_reason: statement.reason }))
}

//#region 🪢️Mounts
#[path = "🔺️diff/🦀️.rs"]
pub mod diff;
#[path = "↩️inverse/🦀️.rs"]
pub mod inverse;
//#endregion 🪢️Mounts
