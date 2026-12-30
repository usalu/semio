//! 🧾️ Replaces the precaution evidence of one footing load case.
use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997FootingsLoadCasesPatch, En1997FootingsLoadCasesRows, En1997FootingsPatch, En1997FootingsRows};
use semio_s_artifact_norm_en1997_model::{En1997Snapshot, PrecautionConclusion};

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeLoadCasePrecautions {
    pub footing_id: String,
    pub id: String,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub reference: Option<String>,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub assessment: Option<String>,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub conclusion: Option<PrecautionConclusion>,
}

impl<Op> protocol::MutationKind<En1997Snapshot, Op> for ChangeLoadCasePrecautions where Op: protocol::Mutation<En1997Snapshot, Diff = En1997Diff> + From<Self> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "load-case-precautions", kind: "change-load-case-precautions", record: "ChangeLoadCasePrecautions" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change footing precaution evidence", "Nachweis besonderer Maßnahmen des Fundaments ändern") }
    fn target(&self) -> Vec<String> { vec![self.footing_id.clone(), self.id.clone()] }
}
impl<Op> protocol::ColdMutationKind<En1997Snapshot, Op> for ChangeLoadCasePrecautions where Op: protocol::ColdMutation<En1997Snapshot, ReferenceDiff = En1997Diff> + From<Self> {
    fn diff(&self, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
        let Some(row) = base.footings.iter().find(|f| f.id == self.footing_id).and_then(|f| f.load_cases.iter().find(|c| c.id == self.id)) else { return protocol::MutationOutcome::error("mutation.target-missing", "Footing load case missing.", vec![self.footing_id.clone(), self.id.clone()]); };
        if row.precaution_reference == self.reference && row.precaution_assessment == self.assessment && row.precaution_conclusion == self.conclusion { return protocol::MutationOutcome::empty().warning("mutation.no-op", "The precaution evidence is unchanged."); }
        let patch = En1997FootingsLoadCasesPatch {
            precaution_reference: (row.precaution_reference != self.reference).then(|| self.reference.clone()).flatten(),
            clear_precaution_reference: (row.precaution_reference != self.reference && self.reference.is_none()).then_some(true),
            precaution_assessment: (row.precaution_assessment != self.assessment).then(|| self.assessment.clone()).flatten(),
            clear_precaution_assessment: (row.precaution_assessment != self.assessment && self.assessment.is_none()).then_some(true),
            precaution_conclusion: (row.precaution_conclusion != self.conclusion).then_some(self.conclusion).flatten(),
            clear_precaution_conclusion: (row.precaution_conclusion != self.conclusion && self.conclusion.is_none()).then_some(true),
            ..Default::default()
        };
        protocol::MutationOutcome::new(En1997Diff { footings: Some(En1997FootingsRows::modification(&self.footing_id, En1997FootingsPatch { load_cases: En1997FootingsLoadCasesRows::modification(&self.id, patch), ..Default::default() })), ..Default::default() })
    }
    fn inverse(&self, base: &En1997Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(base.footings.iter().find(|f| f.id == self.footing_id).and_then(|f| f.load_cases.iter().find(|c| c.id == self.id)).map(|row| vec![Op::from(Self { footing_id: self.footing_id.clone(), id: self.id.clone(), reference: row.precaution_reference.clone(), assessment: row.precaution_assessment.clone(), conclusion: row.precaution_conclusion })]).unwrap_or_default())
    }
}
