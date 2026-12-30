//! 🧱️ `change-emb-wall-mobilisation` mutation leaf: replaces `passive_mobilisation` of one embedded wall; an empty value clears the entry.

use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997EmbeddedWallsPatch, En1997EmbeddedWallsRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangeEmbWallMobilisation {
    pub id: String,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub passive_mobilisation: Option<f64>,
}

impl<Op> protocol::MutationKind<En1997Snapshot, Op> for ChangeEmbWallMobilisation where Op: protocol::Mutation<En1997Snapshot, Diff = En1997Diff> + From<Self> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "emb-wall-mobilisation", kind: "change-emb-wall-mobilisation", record: "ChangeEmbWallMobilisation" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change mobilised share of the passive pressure", "Anteil des mobilisierten Erdwiderstands ändern")
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<En1997Snapshot, Op> for ChangeEmbWallMobilisation where Op: protocol::ColdMutation<En1997Snapshot, ReferenceDiff = En1997Diff> + From<Self> {
    fn diff(&self, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
        if [self.passive_mobilisation].into_iter().flatten().any(|value| !value.is_finite()) {
            return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be finite.", Vec::<String>::new());
        }
        let Some(row) = base.embedded_walls.iter().find(|row| row.id == self.id) else {
            return protocol::MutationOutcome::error("mutation.target-missing", "Embedded wall missing.", vec![self.id.clone()]);
        };
        if row.passive_mobilisation == self.passive_mobilisation {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The embedded wall already has these values.");
        }
        let patch = En1997EmbeddedWallsPatch {
            passive_mobilisation: (row.passive_mobilisation != self.passive_mobilisation).then_some(self.passive_mobilisation).flatten(),
            clear_passive_mobilisation: (row.passive_mobilisation != self.passive_mobilisation && self.passive_mobilisation.is_none()).then_some(true),
            ..Default::default()
        };
        protocol::MutationOutcome::new(En1997Diff { embedded_walls: Some(En1997EmbeddedWallsRows::modification(&self.id, patch)), ..Default::default() })
    }
    fn inverse(&self, base: &En1997Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(base.embedded_walls.iter().find(|row| row.id == self.id).map(|row| vec![Op::from(Self { id: self.id.clone(), passive_mobilisation: row.passive_mobilisation })]).unwrap_or_default())
    }
}
