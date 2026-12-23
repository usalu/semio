//! ♻️ Drawing mutation — `ReplaceLayerCompositing`: whole-value swap of one layer's `compositing`
//! facet (mask, blur, drop shadow).
use semio_s_artifact_draw_drawing_diff::DrawingDiff;

use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::compositing::DrawingCompositing;

//#region 🔖️Mutation
/// ♻️ `replace-layer-compositing` payload.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree,semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[dsl(keyword = "replace-layer-compositing")]
pub struct ReplaceLayerCompositing {
    pub layer_id: semio_framework_value::paged::PagedUtf8<{usize::MAX}>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    #[dsl(block)]
    pub compositing: Option<DrawingCompositing>,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn replace_layer_compositing<Op: From<ReplaceLayerCompositing>>(layer_id: semio_framework_value::paged::PagedUtf8<{usize::MAX}>, compositing: Option<DrawingCompositing>) -> Op {
    Op::from(ReplaceLayerCompositing { layer_id, compositing })
}

impl<Op> protocol::MutationKind<DrawingSnapshot, Op> for ReplaceLayerCompositing where Op: protocol::Mutation<DrawingSnapshot, Diff = semio_s_artifact_draw_drawing_diff::DrawingDiff> + From<ReplaceLayerCompositing> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "replace", entity: "layer", kind: "replace-layer-compositing", record: "ReplacedLayerCompositing" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Replace layer \"{}\" effects", self.layer_id), &format!("Effekte von Ebene \"{}\" ersetzen", self.layer_id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.layer_id.to_string_owner()]
    }
}

impl<Op> protocol::ColdMutationKind<DrawingSnapshot, Op> for ReplaceLayerCompositing where Op: protocol::ColdMutation<DrawingSnapshot, ReferenceDiff = semio_s_artifact_draw_drawing_diff::DrawingDiff> + From<ReplaceLayerCompositing> {
    fn diff(&self, base: &DrawingSnapshot) -> protocol::MutationOutcome<DrawingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
