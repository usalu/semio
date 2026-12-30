//! 🕳️ `remove-stated-zero` — withdraws the statement that an entry's 0 is meant; the checks that rest on it open again.

use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct RemoveStatedZero {
    pub path: String,
}

impl<Op> protocol::MutationKind<Din18599Snapshot, Op> for RemoveStatedZero where Op: protocol::Mutation<Din18599Snapshot, Diff = semio_s_artifact_norm_din18599_diff::Din18599Diff> + From<crate::change_stated_zero::ChangeStatedZero> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "remove", entity: "stated-zero", kind: "remove-stated-zero", record: "RemovedStatedZero" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Withdraw the statement that the 0 at {} is meant", self.path), &format!("Bestätigung der 0 bei {} zurücknehmen", self.path))
    }
    fn target(&self) -> Vec<String> {
        vec![self.path.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Din18599Snapshot, Op> for RemoveStatedZero where Op: protocol::ColdMutation<Din18599Snapshot, ReferenceDiff = semio_s_artifact_norm_din18599_diff::Din18599Diff> + From<crate::change_stated_zero::ChangeStatedZero> {
    fn diff(&self, base: &Din18599Snapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<Din18599Snapshot>>::ReferenceDiff> {
        crate::remove_stated_zero::diff::diff(self, base)
    }
    fn inverse(&self, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        crate::remove_stated_zero::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Payload

//#region 🪢️Mounts
#[path = "🔺️diff/🦀️.rs"]
pub mod diff;
#[path = "↩️inverse/🦀️.rs"]
pub mod inverse;
//#endregion 🪢️Mounts
