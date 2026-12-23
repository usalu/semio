//! 🎛️ `change-paint-layer-blend-mode` — sets a paint layer's compositing blend mode.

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
pub struct ChangePaintLayerBlendMode {
    pub object_id: String,
    pub index: usize,
    pub new_blend_mode: String,
    /// 🪪️ The id of the layer at the author's `index`, so the edit follows that layer wherever it moves; absent addresses by index.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
}

impl<Op> protocol::MutationKind<LowpolySnapshot, Op> for ChangePaintLayerBlendMode
where
    Op: protocol::Mutation<LowpolySnapshot, Diff = semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff> + From<crate::change_paint_layer_blend_mode::ChangePaintLayerBlendMode>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "paint-layer", kind: "change-paint-layer-blend-mode", record: "ChangedPaintLayerBlendMode" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Set paint layer blend mode to \"{}\"", self.new_blend_mode), &format!("Füllmethode der Malebene auf \"{}\" setzen", self.new_blend_mode))
    }
    fn target(&self) -> Vec<String> {
        vec![self.object_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LowpolySnapshot, Op> for ChangePaintLayerBlendMode
where
    Op: protocol::ColdMutation<LowpolySnapshot, ReferenceDiff = semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff> + From<crate::change_paint_layer_blend_mode::ChangePaintLayerBlendMode>,
{
    fn diff(&self, base: &LowpolySnapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<LowpolySnapshot>>::ReferenceDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        super::inverse::inverse(self, base)?
    
    })
}
}
//#endregion 🔖️Payload
