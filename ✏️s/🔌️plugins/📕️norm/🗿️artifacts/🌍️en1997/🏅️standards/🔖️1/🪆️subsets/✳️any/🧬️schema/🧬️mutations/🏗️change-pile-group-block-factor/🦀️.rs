//! 🏗️ `change-pile-group-block-factor` mutation leaf: replaces `block_bearing_factor` of one pile group; an empty value clears the entry.

use semio_s_artifact_norm_en1997_diff::{En1997Diff, En1997PileGroupsPatch, En1997PileGroupsRows};
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ChangePileGroupBlockFactor {
    pub id: String,
    #[value(required)]
    #[cfg_attr(any(test, feature = "test-support"), serde(deserialize_with = "serde::Deserialize::deserialize"))]
    pub block_bearing_factor: Option<f64>,
}

impl<Op> protocol::MutationKind<En1997Snapshot, Op> for ChangePileGroupBlockFactor where Op: protocol::Mutation<En1997Snapshot, Diff = En1997Diff> + From<Self> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "pile-group-block-factor", kind: "change-pile-group-block-factor", record: "ChangePileGroupBlockFactor" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change block bearing factor of the pile group", "Tragfähigkeitsbeiwert des Pfahlgruppenblocks ändern")
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<En1997Snapshot, Op> for ChangePileGroupBlockFactor where Op: protocol::ColdMutation<En1997Snapshot, ReferenceDiff = En1997Diff> + From<Self> {
    fn diff(&self, base: &En1997Snapshot) -> protocol::MutationOutcome<En1997Diff> {
        if [self.block_bearing_factor].into_iter().flatten().any(|value| !value.is_finite()) {
            return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be finite.", Vec::<String>::new());
        }
        let Some(row) = base.pile_groups.iter().find(|row| row.id == self.id) else {
            return protocol::MutationOutcome::error("mutation.target-missing", "Pile group missing.", vec![self.id.clone()]);
        };
        if row.block_bearing_factor == self.block_bearing_factor {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The pile group already has these values.");
        }
        let patch = En1997PileGroupsPatch {
            block_bearing_factor: (row.block_bearing_factor != self.block_bearing_factor).then_some(self.block_bearing_factor).flatten(),
            clear_block_bearing_factor: (row.block_bearing_factor != self.block_bearing_factor && self.block_bearing_factor.is_none()).then_some(true),
            ..Default::default()
        };
        protocol::MutationOutcome::new(En1997Diff { pile_groups: Some(En1997PileGroupsRows::modification(&self.id, patch)), ..Default::default() })
    }
    fn inverse(&self, base: &En1997Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(base.pile_groups.iter().find(|row| row.id == self.id).map(|row| vec![Op::from(Self { id: self.id.clone(), block_bearing_factor: row.block_bearing_factor })]).unwrap_or_default())
    }
}
