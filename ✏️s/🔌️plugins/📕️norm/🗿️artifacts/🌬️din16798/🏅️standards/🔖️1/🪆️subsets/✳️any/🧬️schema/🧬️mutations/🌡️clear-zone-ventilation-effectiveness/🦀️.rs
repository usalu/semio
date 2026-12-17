//! 🌡️ `clear-zone-ventilation-effectiveness` - clears ventilation effectiveness for one zone.
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ClearZoneVentilationEffectiveness {
    pub zone_id: String,
}

impl<Op> protocol::MutationKind<Din16798Snapshot, Op> for ClearZoneVentilationEffectiveness where Op: protocol::Mutation<Din16798Snapshot, Diff = semio_s_artifact_norm_din16798_diff::Din16798Diff> + From<crate::change_zone_ventilation_effectiveness::ChangeZoneVentilationEffectiveness> + From<crate::clear_zone_ventilation_effectiveness::ClearZoneVentilationEffectiveness> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "clear", entity: "zone-ventilation-effectiveness", kind: "clear-zone-ventilation-effectiveness", record: "ClearedZoneVentilationEffectiveness" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Clear ventilation effectiveness of zone {}", self.zone_id), &format!("Lüftungseffektivität der Zone {} entfernen", self.zone_id))
    }
    fn target(&self) -> Vec<String> { vec![self.zone_id.clone()] }
}

impl<Op> protocol::ColdMutationKind<Din16798Snapshot, Op> for ClearZoneVentilationEffectiveness where Op: protocol::ColdMutation<Din16798Snapshot, ReferenceDiff = semio_s_artifact_norm_din16798_diff::Din16798Diff> + From<crate::change_zone_ventilation_effectiveness::ChangeZoneVentilationEffectiveness> + From<crate::clear_zone_ventilation_effectiveness::ClearZoneVentilationEffectiveness> {
    fn diff(&self, base: &Din16798Snapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<Din16798Snapshot>>::ReferenceDiff> { crate::clear_zone_ventilation_effectiveness::diff::diff(self, base) }
    fn inverse(&self, base: &Din16798Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        crate::clear_zone_ventilation_effectiveness::inverse::inverse(self, base)
    }
}

//#region 🪢️Mounts
#[path = "🔺️diff/🦀️.rs"]
pub mod diff;
#[path = "↩️inverse/🦀️.rs"]
pub mod inverse;
//#endregion 🪢️Mounts
