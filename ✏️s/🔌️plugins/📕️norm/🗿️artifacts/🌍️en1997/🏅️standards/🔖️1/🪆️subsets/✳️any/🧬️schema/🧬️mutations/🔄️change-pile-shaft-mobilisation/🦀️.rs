//! 🔄️ `change-pile-shaft-mobilisation` mutation leaf: replaces `shaft_mobilisation_settlement` of one pile; an empty value clears the entry.

use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997PilesPatch, En1997PilesRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangePileShaftMobilisation {
    pub id: String,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub shaft_mobilisation_settlement: Option<f64>,
}

impl<Op> protocol::MutationKind<En1997Snapshot, Op> for ChangePileShaftMobilisation where Op: protocol::Mutation<En1997Snapshot, Diff = En1997Diff> + From<Self> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "pile-shaft-mobilisation", kind: "change-pile-shaft-mobilisation", record: "ChangePileShaftMobilisation" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change settlement that mobilises the pile shaft", "Setzung bis zur vollen Mantelreibung des Pfahls ändern")
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<En1997Snapshot, Op> for ChangePileShaftMobilisation where Op: protocol::ColdMutation<En1997Snapshot, ReferenceDiff = En1997Diff> + From<Self> {
    fn diff(&self, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
        if [self.shaft_mobilisation_settlement].into_iter().flatten().any(|value| !value.is_finite()) {
            return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be finite.", Vec::<String>::new());
        }
        let Some(row) = base.piles.iter().find(|row| row.id == self.id) else {
            return protocol::MutationOutcome::error("mutation.target-missing", "Pile missing.", vec![self.id.clone()]);
        };
        if row.shaft_mobilisation_settlement == self.shaft_mobilisation_settlement {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The pile already has these values.");
        }
        let patch = En1997PilesPatch {
            shaft_mobilisation_settlement: (row.shaft_mobilisation_settlement != self.shaft_mobilisation_settlement).then_some(self.shaft_mobilisation_settlement).flatten(),
            clear_shaft_mobilisation_settlement: (row.shaft_mobilisation_settlement != self.shaft_mobilisation_settlement && self.shaft_mobilisation_settlement.is_none()).then_some(true),
            ..Default::default()
        };
        protocol::MutationOutcome::new(En1997Diff { piles: Some(En1997PilesRows::modification(&self.id, patch)), ..Default::default() })
    }
    fn inverse(&self, base: &En1997Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(base.piles.iter().find(|row| row.id == self.id).map(|row| vec![Op::from(Self { id: self.id.clone(), shaft_mobilisation_settlement: row.shaft_mobilisation_settlement })]).unwrap_or_default())
    }
}
