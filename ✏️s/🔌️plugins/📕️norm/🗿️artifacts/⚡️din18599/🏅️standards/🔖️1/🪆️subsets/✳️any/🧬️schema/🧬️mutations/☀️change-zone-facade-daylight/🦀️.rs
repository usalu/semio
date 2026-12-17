//! 🕰️ Explicit facade daylight evidence selection for a zone.

use semio_s_artifact_norm_din18599_diff::Din18599Diff;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeZoneFacadeDaylight {
    pub zone_id: String,
    pub new_facade_daylight: Option<semio_s_artifact_norm_din18599_model::FacadeDaylightEvidence>,
}

impl<Op> protocol::MutationKind<Din18599Snapshot, Op> for ChangeZoneFacadeDaylight where Op: protocol::Mutation<Din18599Snapshot, Diff = Din18599Diff> + From<ChangeZoneFacadeDaylight> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "zone-facade-daylight", kind: "change-zone-facade-daylight", record: "ChangedZoneFacadeDaylight" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change zone facade daylight evidence", "Fassadentageslicht der Zone ändern") }
}

impl<Op> protocol::ColdMutationKind<Din18599Snapshot, Op> for ChangeZoneFacadeDaylight where Op: protocol::ColdMutation<Din18599Snapshot, ReferenceDiff = Din18599Diff> + From<ChangeZoneFacadeDaylight> {
    fn diff(&self, base: &Din18599Snapshot) -> protocol::MutationOutcome<Din18599Diff> { diff::diff(self, base) }
    fn inverse(&self, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> { inverse::inverse(self, base) }
}

#[path = "🔺️diff/🦀️.rs"]
pub mod diff;
#[path = "↩️inverse/🦀️.rs"]
pub mod inverse;
