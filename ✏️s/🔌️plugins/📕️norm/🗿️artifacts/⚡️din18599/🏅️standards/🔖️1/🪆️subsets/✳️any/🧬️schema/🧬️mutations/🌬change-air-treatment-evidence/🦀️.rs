//! 🌬️ Explicitly replace or clear documented air-treatment evidence.
use semio_s_artifact_norm_din18599_diff::{Din18599Diff, AirTreatmentEvidencePatch};
use semio_s_artifact_norm_din18599_model::{Din18599Snapshot, AirTreatmentEvidence, WireLimits};

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeAirTreatmentEvidence {
    pub new_air_treatment_evidence: Option<AirTreatmentEvidence>,
}

impl<Op> protocol::MutationKind<Din18599Snapshot, Op> for ChangeAirTreatmentEvidence where Op: protocol::Mutation<Din18599Snapshot, Diff = Din18599Diff> + From<Self> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "air-treatment-evidence", kind: "change-air-treatment-evidence", record: "ChangedAirTreatmentEvidence" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change air treatment evidence", "Nachweis der Luftaufbereitung ändern") }
}

impl<Op> protocol::ColdMutationKind<Din18599Snapshot, Op> for ChangeAirTreatmentEvidence where Op: protocol::ColdMutation<Din18599Snapshot, ReferenceDiff = Din18599Diff> + From<Self> {
    fn diff(&self, base: &Din18599Snapshot) -> protocol::MutationOutcome<Din18599Diff> {
        if let Some(Err(refusal)) = self.new_air_treatment_evidence.as_ref().map(WireLimits::admit_limits) { return protocol::MutationOutcome::fatal("mutation.invariant", refusal.message, Vec::<String>::new()); }
        if self.new_air_treatment_evidence == base.air_treatment_evidence { return protocol::MutationOutcome::empty().warning("mutation.no-op", "air treatment evidence is unchanged"); }
        protocol::MutationOutcome::new(Din18599Diff { air_treatment_evidence: Some(AirTreatmentEvidencePatch { value: self.new_air_treatment_evidence.clone() }), ..Default::default() })
    }
    fn inverse(&self, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(Self { new_air_treatment_evidence: base.air_treatment_evidence.clone() })])
    }
}
