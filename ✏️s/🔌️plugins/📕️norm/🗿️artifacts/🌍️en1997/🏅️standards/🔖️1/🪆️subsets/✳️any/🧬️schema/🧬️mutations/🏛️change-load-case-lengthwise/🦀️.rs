//! 🏛️ `change-load-case-lengthwise` mutation leaf: replaces `horizontal_permanent_lengthwise`, `moment_permanent_lengthwise` of one footing load case; an empty value clears the entry.

use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997FootingsLoadCasesPatch, En1997FootingsLoadCasesRows, En1997FootingsPatch, En1997FootingsRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeLoadCaseLengthwise {
    pub footing_id: String,
    pub id: String,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub horizontal_permanent_lengthwise: Option<f64>,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub moment_permanent_lengthwise: Option<f64>,
}

impl<Op> protocol::MutationKind<En1997Snapshot, Op> for ChangeLoadCaseLengthwise where Op: protocol::Mutation<En1997Snapshot, Diff = En1997Diff> + From<Self> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "load-case-lengthwise", kind: "change-load-case-lengthwise", record: "ChangeLoadCaseLengthwise" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change permanent loads along the length of the footing load case", "Fundament-Lastfall: Ständige Lasten in Längsrichtung ändern")
    }
    fn target(&self) -> Vec<String> {
        vec![self.footing_id.clone(), self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<En1997Snapshot, Op> for ChangeLoadCaseLengthwise where Op: protocol::ColdMutation<En1997Snapshot, ReferenceDiff = En1997Diff> + From<Self> {
    fn diff(&self, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
        if [self.horizontal_permanent_lengthwise, self.moment_permanent_lengthwise].into_iter().flatten().any(|value| !value.is_finite()) {
            return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be finite.", Vec::<String>::new());
        }
        let Some(row) = base.footings.iter().find(|f| f.id == self.footing_id).and_then(|f| f.load_cases.iter().find(|c| c.id == self.id)) else {
            return protocol::MutationOutcome::error("mutation.target-missing", "Footing load case missing.", vec![self.footing_id.clone(), self.id.clone()]);
        };
        if row.horizontal_permanent_lengthwise == self.horizontal_permanent_lengthwise && row.moment_permanent_lengthwise == self.moment_permanent_lengthwise {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The footing load case already has these values.");
        }
        let patch = En1997FootingsLoadCasesPatch {
            horizontal_permanent_lengthwise: (row.horizontal_permanent_lengthwise != self.horizontal_permanent_lengthwise).then_some(self.horizontal_permanent_lengthwise).flatten(),
            clear_horizontal_permanent_lengthwise: (row.horizontal_permanent_lengthwise != self.horizontal_permanent_lengthwise && self.horizontal_permanent_lengthwise.is_none()).then_some(true),
            moment_permanent_lengthwise: (row.moment_permanent_lengthwise != self.moment_permanent_lengthwise).then_some(self.moment_permanent_lengthwise).flatten(),
            clear_moment_permanent_lengthwise: (row.moment_permanent_lengthwise != self.moment_permanent_lengthwise && self.moment_permanent_lengthwise.is_none()).then_some(true),
            ..Default::default()
        };
        protocol::MutationOutcome::new(En1997Diff { footings: Some(En1997FootingsRows::modification(&self.footing_id, En1997FootingsPatch { load_cases: En1997FootingsLoadCasesRows::modification(&self.id, patch), ..Default::default() })), ..Default::default() })
    }
    fn inverse(&self, base: &En1997Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(base.footings.iter().find(|f| f.id == self.footing_id).and_then(|f| f.load_cases.iter().find(|c| c.id == self.id)).map(|row| vec![Op::from(Self { footing_id: self.footing_id.clone(), id: self.id.clone(), horizontal_permanent_lengthwise: row.horizontal_permanent_lengthwise, moment_permanent_lengthwise: row.moment_permanent_lengthwise })]).unwrap_or_default())
    }
}
