//! 👯️ `duplicate-paint-layer` — copies a paint layer, pixels and settings, directly above itself under a new name.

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
pub struct DuplicatePaintLayer {
    pub object_id: String,
    pub index: usize,
    pub new_name: String,
    /// 🪪️ The id of the layer at the author's `index`, so the edit follows that layer wherever it moves; absent addresses by index.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
    /// 🏷️ The id of the copy; absent mints `layer-<n>`.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub new_id: Option<String>,
}

impl<Op> protocol::MutationKind<LowpolySnapshot, Op> for DuplicatePaintLayer
where
    Op: protocol::Mutation<LowpolySnapshot, Diff = semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff> + From<crate::remove_paint_layer::RemovePaintLayer>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "duplicate", entity: "paint-layer", kind: "duplicate-paint-layer", record: "DuplicatedPaintLayer" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Duplicate paint layer {} of object \"{}\"", self.index, self.object_id), &format!("Malebene {} von Objekt \"{}\" duplizieren", self.index, self.object_id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.object_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LowpolySnapshot, Op> for DuplicatePaintLayer
where
    Op: protocol::ColdMutation<LowpolySnapshot, ReferenceDiff = semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff> + From<crate::remove_paint_layer::RemovePaintLayer>,
{
    fn diff(&self, base: &LowpolySnapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<LowpolySnapshot>>::ReferenceDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(super::inverse::inverse(self, base))
    }
}
//#endregion 🔖️Payload
