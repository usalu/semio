//! ↕️ `reorder-paint-layer` — moves a paint layer to another place in the object's compositing order.

use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
#[cfg(test)]
use serde::{Deserialize, Serialize};

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(Serialize, Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct ReorderPaintLayer {
    pub object_id: String,
    pub index: usize,
    pub new_index: usize,
    /// 🪪️ The id of the layer at the author's `index`, so the edit follows that layer wherever it moves; absent addresses by index.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
}

impl<Op> protocol::MutationKind<LowpolySnapshot, Op> for ReorderPaintLayer
where
    Op: protocol::Mutation<LowpolySnapshot, Diff = semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff> + From<ReorderPaintLayer>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "reorder", entity: "paint-layer", kind: "reorder-paint-layer", record: "ReorderedPaintLayer" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Move paint layer {} of object \"{}\" to {}", self.index, self.object_id, self.new_index), &format!("Malebene {} von Objekt \"{}\" nach {} verschieben", self.index, self.object_id, self.new_index))
    }
    fn target(&self) -> Vec<String> {
        vec![self.object_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LowpolySnapshot, Op> for ReorderPaintLayer
where
    Op: protocol::ColdMutation<LowpolySnapshot, ReferenceDiff = semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff> + From<ReorderPaintLayer>,
{
    fn diff(&self, base: &LowpolySnapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<LowpolySnapshot>>::ReferenceDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(super::inverse::inverse(self, base))
    }
}
//#endregion 🔖️Payload
