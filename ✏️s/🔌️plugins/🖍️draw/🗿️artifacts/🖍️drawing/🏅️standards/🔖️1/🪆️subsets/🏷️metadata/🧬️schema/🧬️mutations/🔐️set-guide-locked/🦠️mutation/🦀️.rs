//! 🔐️ Drawing mutation — `SetGuideLocked`: one guide event of the document.
use semio_s_artifact_draw_drawing_diff::DrawingDiff;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

//#region 🔖️Mutation
/// 🔐️ `set-guide-locked` payload.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[dsl(keyword = "set-guide-locked")]
pub struct SetGuideLocked {
    pub guide_id: semio_framework_value::paged::PagedUtf8<{usize::MAX}>,
    pub locked: bool,
}

/// 🏗️ Wraps the payload in its dispatch variant.
pub fn set_guide_locked<Op: From<SetGuideLocked>>(guide_id: semio_framework_value::paged::PagedUtf8<{usize::MAX}>, locked: bool) -> Op {
    Op::from(SetGuideLocked { guide_id, locked })
}

impl<Op> protocol::MutationKind<DrawingSnapshot, Op> for SetGuideLocked where Op: protocol::Mutation<DrawingSnapshot, Diff = DrawingDiff> + From<SetGuideLocked> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "guide", kind: "set-guide-locked", record: "SetGuideLocked" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set guide lock", "Sperre der Hilfslinie festlegen")
    }
    fn target(&self) -> Vec<String> {
        vec![self.guide_id.to_string_owner()]
    }
}

impl<Op> protocol::ColdMutationKind<DrawingSnapshot, Op> for SetGuideLocked where Op: protocol::ColdMutation<DrawingSnapshot, ReferenceDiff = DrawingDiff> + From<SetGuideLocked> {
    fn diff(&self, base: &DrawingSnapshot) -> protocol::MutationOutcome<DrawingDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &DrawingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
