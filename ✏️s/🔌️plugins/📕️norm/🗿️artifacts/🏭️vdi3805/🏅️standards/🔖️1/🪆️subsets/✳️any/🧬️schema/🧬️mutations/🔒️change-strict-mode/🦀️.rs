//! 🔐️ `change-strict-mode` — toggles the document root's strict-mode flag.

use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeStrictMode {
    pub new_strict_mode: bool,
}

impl<Op> protocol::MutationKind<Vdi3805Snapshot, Op> for ChangeStrictMode where Op: protocol::Mutation<Vdi3805Snapshot, Diff = semio_s_artifact_norm_vdi3805_diff::Vdi3805Diff> + From<crate::change_strict_mode::ChangeStrictMode> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "strict-mode", kind: "change-strict-mode", record: "ChangedStrictMode" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        if self.new_strict_mode {
            semio_ui_locale::LocalizedLabel::native("Turn the strict mode on", "Strengen Modus einschalten")
        } else {
            semio_ui_locale::LocalizedLabel::native("Turn the strict mode off", "Strengen Modus ausschalten")
        }
    }
}

impl<Op> protocol::ColdMutationKind<Vdi3805Snapshot, Op> for ChangeStrictMode where Op: protocol::ColdMutation<Vdi3805Snapshot, ReferenceDiff = semio_s_artifact_norm_vdi3805_diff::Vdi3805Diff> + From<crate::change_strict_mode::ChangeStrictMode> {
    fn diff(&self, base: &Vdi3805Snapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<Vdi3805Snapshot>>::ReferenceDiff> {
        crate::change_strict_mode::diff::diff(self, base)
    }
    fn inverse(&self, base: &Vdi3805Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        crate::change_strict_mode::inverse::inverse(self, base)?
    
    })
}
}
//#endregion 🔖️Payload

//#region 🪢️Mounts
#[path = "🔺️diff/🦀️.rs"]
pub mod diff;
#[path = "↩️inverse/🦀️.rs"]
pub mod inverse;
//#endregion 🪢️Mounts
