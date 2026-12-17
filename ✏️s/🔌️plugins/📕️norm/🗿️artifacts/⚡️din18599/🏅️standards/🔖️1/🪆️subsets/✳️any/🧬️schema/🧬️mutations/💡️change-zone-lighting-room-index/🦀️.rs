//! 🕰️ Explicit lighting room index evidence selection for a zone.

use semio_s_artifact_norm_din18599_diff::Din18599Diff;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeZoneLightingRoomIndex {
    pub zone_id: String,
    pub new_lighting_room_index: Option<semio_s_artifact_norm_din18599_model::LightingRoomIndexEvidence>,
}

impl<Op> protocol::MutationKind<Din18599Snapshot, Op> for ChangeZoneLightingRoomIndex where Op: protocol::Mutation<Din18599Snapshot, Diff = Din18599Diff> + From<ChangeZoneLightingRoomIndex> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "zone-lighting-room-index", kind: "change-zone-lighting-room-index", record: "ChangedZoneLightingRoomIndex" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change zone lighting room index evidence", "Raumindex der Beleuchtung ändern") }
}

impl<Op> protocol::ColdMutationKind<Din18599Snapshot, Op> for ChangeZoneLightingRoomIndex where Op: protocol::ColdMutation<Din18599Snapshot, ReferenceDiff = Din18599Diff> + From<ChangeZoneLightingRoomIndex> {
    fn diff(&self, base: &Din18599Snapshot) -> protocol::MutationOutcome<Din18599Diff> { diff::diff(self, base) }
    fn inverse(&self, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> { inverse::inverse(self, base) }
}

#[path = "🔺️diff/🦀️.rs"]
pub mod diff;
#[path = "↩️inverse/🦀️.rs"]
pub mod inverse;
