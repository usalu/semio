//! 0️⃣ `change-stated-zero` — says that an entry's 0 is meant, and why; stating the same entry again replaces the reason. The checks judge the statement, so undo restores also one that contradicts its document.

use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeStatedZero {
    pub path: String,
    pub new_reason: String,
}

impl<Op> protocol::MutationKind<Din18599Snapshot, Op> for ChangeStatedZero where Op: protocol::Mutation<Din18599Snapshot, Diff = semio_s_artifact_norm_din18599_diff::Din18599Diff> + From<crate::change_stated_zero::ChangeStatedZero> + From<crate::remove_stated_zero::RemoveStatedZero> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "stated-zero", kind: "change-stated-zero", record: "ChangedStatedZero" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("State that the 0 at {} is meant: {}", self.path, self.new_reason), &format!("Die 0 bei {} als gemeint bestätigen: {}", self.path, self.new_reason))
    }
    fn target(&self) -> Vec<String> {
        vec![self.path.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Din18599Snapshot, Op> for ChangeStatedZero where Op: protocol::ColdMutation<Din18599Snapshot, ReferenceDiff = semio_s_artifact_norm_din18599_diff::Din18599Diff> + From<crate::change_stated_zero::ChangeStatedZero> + From<crate::remove_stated_zero::RemoveStatedZero> {
    fn diff(&self, base: &Din18599Snapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<Din18599Snapshot>>::ReferenceDiff> {
        crate::change_stated_zero::diff::diff(self, base)
    }
    fn inverse(&self, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        crate::change_stated_zero::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Payload

/// ↩️ States again what `diff` withdraws from `base`; undo applies the last step first, so the inverse of an edit that changes or removes a stated entry begins with these steps, the last statement first, and ends with the value.
pub fn restating<Op: From<ChangeStatedZero>>(diff: &semio_s_artifact_norm_din18599_diff::Din18599Diff, base: &Din18599Snapshot) -> impl Iterator<Item = Op> {
    diff.withdrawn_zeros(base).into_iter().rev().map(|statement| Op::from(ChangeStatedZero { path: statement.path, new_reason: statement.reason }))
}

//#region 🪢️Mounts
#[path = "🔺️diff/🦀️.rs"]
pub mod diff;
#[path = "↩️inverse/🦀️.rs"]
pub mod inverse;
//#endregion 🪢️Mounts
