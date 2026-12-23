//! 📝️ Atomic text content and size edits with preserved layer identity.
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily;
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree,semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[dsl(keyword = "update-text")]
pub struct UpdateText {
    pub layer_id: semio_framework_value::paged::PagedUtf8<{usize::MAX}>,
    pub content: semio_framework_value::paged::PagedUtf8<{usize::MAX}>,
    pub size: f64,
    pub font_family:semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily,
    #[value(default,skip_serializing_if="Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(default,skip_serializing_if="Option::is_none"))]
    #[dsl(block)]
    pub typography:Option<semio_s_artifact_draw_drawing_model::typography::DrawingTextTypography>,
}
pub fn update_text<Op: From<UpdateText>>(layer_id: semio_framework_value::paged::PagedUtf8<{usize::MAX}>, content: semio_framework_value::paged::PagedUtf8<{usize::MAX}>, size: f64,font_family:semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily,typography:Option<semio_s_artifact_draw_drawing_model::typography::DrawingTextTypography>) -> Op {
    Op::from(UpdateText { layer_id, content, size,font_family,typography })
}
impl<Op> protocol::MutationKind<DrawingSnapshot, Op> for UpdateText where Op: protocol::Mutation<DrawingSnapshot, Diff = semio_s_artifact_draw_drawing_diff::DrawingDiff> + From<UpdateText> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "update", entity: "text", kind: "update-text", record: "UpdatedText" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Edit text", "Text bearbeiten") }
    fn target(&self) -> Vec<String> { vec![self.layer_id.to_string_owner()] }
}

impl<Op> protocol::ColdMutationKind<DrawingSnapshot, Op> for UpdateText where Op: protocol::ColdMutation<DrawingSnapshot, ReferenceDiff = semio_s_artifact_draw_drawing_diff::DrawingDiff> + From<UpdateText> {
    fn diff(&self, base: &DrawingSnapshot) -> protocol::MutationOutcome<semio_s_artifact_draw_drawing_diff::DrawingDiff> { super::diff::diff(self, base) }
    fn inverse(&self, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
