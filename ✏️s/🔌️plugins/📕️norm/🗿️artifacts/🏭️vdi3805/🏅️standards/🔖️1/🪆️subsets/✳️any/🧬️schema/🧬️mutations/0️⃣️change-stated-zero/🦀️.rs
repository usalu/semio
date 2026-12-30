//! 0️⃣ `change-stated-zero` — says that an entry's 0 is meant, and why; stating the same entry again replaces the reason. The checks judge the statement, so undo restores also one that contradicts its document.

use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;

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

impl<Op> protocol::MutationKind<Vdi3805Snapshot, Op> for ChangeStatedZero where Op: protocol::Mutation<Vdi3805Snapshot, Diff = semio_s_artifact_norm_vdi3805_diff::Vdi3805Diff> + From<crate::change_stated_zero::ChangeStatedZero> + From<crate::remove_stated_zero::RemoveStatedZero> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "stated-zero", kind: "change-stated-zero", record: "ChangedStatedZero" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("State that the 0 at {} is meant: {}", self.path, self.new_reason), &format!("Die 0 bei {} als gemeint bestätigen: {}", self.path, self.new_reason))
    }
    fn target(&self) -> Vec<String> {
        vec![self.path.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Vdi3805Snapshot, Op> for ChangeStatedZero where Op: protocol::ColdMutation<Vdi3805Snapshot, ReferenceDiff = semio_s_artifact_norm_vdi3805_diff::Vdi3805Diff> + From<crate::change_stated_zero::ChangeStatedZero> + From<crate::remove_stated_zero::RemoveStatedZero> {
    fn diff(&self, base: &Vdi3805Snapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<Vdi3805Snapshot>>::ReferenceDiff> {
        crate::change_stated_zero::diff::diff(self, base)
    }
    fn inverse(&self, base: &Vdi3805Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        crate::change_stated_zero::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Payload

/// ↩️ States again what `diff` withdraws from `base`. Undo applies the steps of an inverse from last to first, so the inverse of an edit that changes or removes a stated entry begins with these: the value is back before its statement, which an edit of the value would withdraw.
pub fn restating<Op: From<ChangeStatedZero>>(diff: &semio_s_artifact_norm_vdi3805_diff::Vdi3805Diff, base: &Vdi3805Snapshot) -> impl Iterator<Item = Op> {
    diff.withdrawn_zeros(base).into_iter().rev().map(|statement| Op::from(ChangeStatedZero { path: statement.path, new_reason: statement.reason }))
}

//#region 🪢️Mounts
#[path = "🔺️diff/🦀️.rs"]
pub mod diff;
#[path = "↩️inverse/🦀️.rs"]
pub mod inverse;
//#endregion 🪢️Mounts
