//! 🏛️ `change-variable-action-lengthwise` mutation leaf: replaces `horizontal_lengthwise`, `moment_lengthwise` of one variable action; an empty value clears the entry.

use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997FootingsLoadCasesPatch, En1997FootingsLoadCasesRows, En1997FootingsLoadCasesVariableActionsPatch, En1997FootingsLoadCasesVariableActionsRows, En1997FootingsPatch, En1997FootingsRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeVariableActionLengthwise {
    pub footing_id: String,
    pub load_case_id: String,
    pub id: String,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub horizontal_lengthwise: Option<f64>,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub moment_lengthwise: Option<f64>,
}

impl<Op> protocol::MutationKind<En1997Snapshot, Op> for ChangeVariableActionLengthwise where Op: protocol::Mutation<En1997Snapshot, Diff = En1997Diff> + From<Self> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "variable-action-lengthwise", kind: "change-variable-action-lengthwise", record: "ChangeVariableActionLengthwise" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change variable loads along the length of the footing load case", "Fundament-Lastfall: Veränderliche Lasten in Längsrichtung ändern")
    }
    fn target(&self) -> Vec<String> {
        vec![self.footing_id.clone(), self.load_case_id.clone(), self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<En1997Snapshot, Op> for ChangeVariableActionLengthwise where Op: protocol::ColdMutation<En1997Snapshot, ReferenceDiff = En1997Diff> + From<Self> {
    fn diff(&self, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
        if [self.horizontal_lengthwise, self.moment_lengthwise].into_iter().flatten().any(|value| !value.is_finite()) {
            return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be finite.", Vec::<String>::new());
        }
        let Some(row) = base.footings.iter().find(|f| f.id == self.footing_id).and_then(|f| f.load_cases.iter().find(|c| c.id == self.load_case_id)).and_then(|c| c.variable_actions.iter().find(|a| a.id == self.id)) else {
            return protocol::MutationOutcome::error("mutation.target-missing", "Variable action missing.", vec![self.footing_id.clone(), self.load_case_id.clone(), self.id.clone()]);
        };
        if row.horizontal_lengthwise == self.horizontal_lengthwise && row.moment_lengthwise == self.moment_lengthwise {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The variable action already has these values.");
        }
        let patch = En1997FootingsLoadCasesVariableActionsPatch {
            horizontal_lengthwise: (row.horizontal_lengthwise != self.horizontal_lengthwise).then_some(self.horizontal_lengthwise).flatten(),
            clear_horizontal_lengthwise: (row.horizontal_lengthwise != self.horizontal_lengthwise && self.horizontal_lengthwise.is_none()).then_some(true),
            moment_lengthwise: (row.moment_lengthwise != self.moment_lengthwise).then_some(self.moment_lengthwise).flatten(),
            clear_moment_lengthwise: (row.moment_lengthwise != self.moment_lengthwise && self.moment_lengthwise.is_none()).then_some(true),
            ..Default::default()
        };
        protocol::MutationOutcome::new(En1997Diff { footings: Some(En1997FootingsRows::modification(&self.footing_id, En1997FootingsPatch { load_cases: En1997FootingsLoadCasesRows::modification(&self.load_case_id, En1997FootingsLoadCasesPatch { variable_actions: Some(En1997FootingsLoadCasesVariableActionsRows::modification(&self.id, patch)), ..Default::default() }), ..Default::default() })), ..Default::default() })
    }
    fn inverse(&self, base: &En1997Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(base.footings.iter().find(|f| f.id == self.footing_id).and_then(|f| f.load_cases.iter().find(|c| c.id == self.load_case_id)).and_then(|c| c.variable_actions.iter().find(|a| a.id == self.id)).map(|row| vec![Op::from(Self { footing_id: self.footing_id.clone(), load_case_id: self.load_case_id.clone(), id: self.id.clone(), horizontal_lengthwise: row.horizontal_lengthwise, moment_lengthwise: row.moment_lengthwise })]).unwrap_or_default())
    }
}
