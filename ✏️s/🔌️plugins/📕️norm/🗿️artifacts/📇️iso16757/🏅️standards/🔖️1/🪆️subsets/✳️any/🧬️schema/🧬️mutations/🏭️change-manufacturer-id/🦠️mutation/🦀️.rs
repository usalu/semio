//! 🏭️ `change-manufacturer-id` — renames the catalogue's manufacturer identity field.

use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeManufacturerId {
    pub new_id: String,
}

impl<Op> protocol::MutationKind<Iso16757Snapshot, Op> for ChangeManufacturerId where Op: protocol::Mutation<Iso16757Snapshot, Diff = semio_s_artifact_norm_iso16757_diff::Iso16757Diff> + From<crate::change_manufacturer_id::mutation::ChangeManufacturerId> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "manufacturer-id", kind: "change-manufacturer-id", record: "ChangedManufacturerId" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change manufacturer ID to \"{}\"", self.new_id), &format!("Hersteller-ID in \"{}\" umbenennen", self.new_id))
    }
}

impl<Op> protocol::ColdMutationKind<Iso16757Snapshot, Op> for ChangeManufacturerId where Op: protocol::ColdMutation<Iso16757Snapshot, ReferenceDiff = semio_s_artifact_norm_iso16757_diff::Iso16757Diff> + From<crate::change_manufacturer_id::mutation::ChangeManufacturerId> {
    fn diff(&self, base: &Iso16757Snapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<Iso16757Snapshot>>::ReferenceDiff> {
        crate::change_manufacturer_id::diff::diff(self, base)
    }
    fn inverse(&self, base: &Iso16757Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        crate::change_manufacturer_id::inverse::inverse(self, base)?
    
    })
}
}
//#endregion 🔖️Payload
