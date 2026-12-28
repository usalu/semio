//! 🔤️ Whole-value swap of the carried font one text asks for.
use semio_s_artifact_draw_drawing_diff::DrawingDiff;
use semio_s_artifact_draw_drawing_model::fonts::DrawingTextFont;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

/// 🔤️ `replace-text-font` payload.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[dsl(keyword = "replace-text-font")]
pub struct ReplaceTextFont {
    pub layer_id: semio_framework_value::paged::PagedUtf8<{usize::MAX}>,
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(skip_serializing_if = "Option::is_none"))]
    #[dsl(block)]
    pub font: Option<DrawingTextFont>,
}

/// 🏗️ Wraps the payload in its dispatch variant.
pub fn replace_text_font<Op: From<ReplaceTextFont>>(layer_id: semio_framework_value::paged::PagedUtf8<{usize::MAX}>, font: Option<DrawingTextFont>) -> Op {
    Op::from(ReplaceTextFont { layer_id, font })
}

impl<Op> protocol::MutationKind<DrawingSnapshot, Op> for ReplaceTextFont where Op: protocol::Mutation<DrawingSnapshot, Diff = DrawingDiff> + From<ReplaceTextFont> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "replace", entity: "text", kind: "replace-text-font", record: "ReplacedTextFont" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change the font of a text", "Schrift eines Textes ändern")
    }
    fn target(&self) -> Vec<String> {
        vec![self.layer_id.to_string_owner()]
    }
}

impl<Op> protocol::ColdMutationKind<DrawingSnapshot, Op> for ReplaceTextFont where Op: protocol::ColdMutation<DrawingSnapshot, ReferenceDiff = DrawingDiff> + From<ReplaceTextFont> {
    fn diff(&self, base: &DrawingSnapshot) -> protocol::MutationOutcome<DrawingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
