//! 🗂️ `change-vent-inspection-evidence` - replaces a ventilation system’s inspection evidence.
use semio_s_artifact_norm_din16798_model::{Din16798Snapshot, VentilationInspectionEvidence};
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeVentInspectionEvidence {
    pub vent_id: String,
    pub new_inspection_evidence: VentilationInspectionEvidence,
}

impl<Op> protocol::MutationKind<Din16798Snapshot, Op> for ChangeVentInspectionEvidence where Op: protocol::Mutation<Din16798Snapshot, Diff = semio_s_artifact_norm_din16798_diff::Din16798Diff> + From<crate::change_vent_inspection_evidence::ChangeVentInspectionEvidence> + From<crate::clear_vent_inspection_evidence::ClearVentInspectionEvidence> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "vent-inspection-evidence", kind: "change-vent-inspection-evidence", record: "ChangedVentInspectionEvidence" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change inspection evidence of ventilation system {}", self.vent_id), &format!("Inspektionsnachweis der Lüftungsanlage {} ändern", self.vent_id))
    }
    fn target(&self) -> Vec<String> { vec![self.vent_id.clone()] }
}

impl<Op> protocol::ColdMutationKind<Din16798Snapshot, Op> for ChangeVentInspectionEvidence where Op: protocol::ColdMutation<Din16798Snapshot, ReferenceDiff = semio_s_artifact_norm_din16798_diff::Din16798Diff> + From<crate::change_vent_inspection_evidence::ChangeVentInspectionEvidence> + From<crate::clear_vent_inspection_evidence::ClearVentInspectionEvidence> {
    fn diff(&self, base: &Din16798Snapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<Din16798Snapshot>>::ReferenceDiff> { crate::change_vent_inspection_evidence::diff::diff(self, base) }
    fn inverse(&self, base: &Din16798Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        crate::change_vent_inspection_evidence::inverse::inverse(self, base)
    }
}

//#region 🪢️Mounts
#[path = "🔺️diff/🦀️.rs"]
pub mod diff;
#[path = "↩️inverse/🦀️.rs"]
pub mod inverse;
//#endregion 🪢️Mounts
