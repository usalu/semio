//! 🔀️ Ordered Boolean operand replacement.
use semio_s_artifact_draw_drawing_diff::DrawingDiff;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

/// 🔀️ Authored operand list and its Boolean layer.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner=semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[dsl(keyword = "replace-boolean-operands")]
pub struct ReplaceBooleanOperands {
    pub layer_id: semio_framework_value::paged::PagedUtf8<{usize::MAX}>,
    pub operands: semio_framework_value_persistent::list::PagedList<semio_framework_value::paged::PagedUtf8<{usize::MAX}>,{usize::MAX}>,
}
/// 🏗️ Wraps the operand replacement in its dispatch variant.
pub fn replace_boolean_operands<Op: From<ReplaceBooleanOperands>>(layer_id: semio_framework_value::paged::PagedUtf8<{usize::MAX}>, operands: semio_framework_value_persistent::list::PagedList<semio_framework_value::paged::PagedUtf8<{usize::MAX}>,{usize::MAX}>) -> Op {
    Op::from(ReplaceBooleanOperands { layer_id, operands })
}
impl<Op> protocol::MutationKind<DrawingSnapshot, Op> for ReplaceBooleanOperands where Op: protocol::Mutation<DrawingSnapshot, Diff=DrawingDiff> + From<ReplaceBooleanOperands> {
    const SEMANTICS: protocol::SemanticDescriptor=protocol::SemanticDescriptor {verb:"replace",entity:"boolean",kind:"replace-boolean-operands",record:"ReplacedBooleanOperands"};
    fn label(&self)->semio_ui_locale::LocalizedLabel {semio_ui_locale::LocalizedLabel::native(&format!("Replace operands of Boolean layer \"{}\"",self.layer_id),&format!("Operanden der booleschen Ebene \"{}\" ersetzen",self.layer_id))}
    fn target(&self)->Vec<String>{vec![self.layer_id.to_string_owner()]}
}
impl<Op> protocol::ColdMutationKind<DrawingSnapshot, Op> for ReplaceBooleanOperands where Op: protocol::ColdMutation<DrawingSnapshot, ReferenceDiff=DrawingDiff> + From<ReplaceBooleanOperands> {
    fn diff(&self,base:&DrawingSnapshot)->protocol::MutationOutcome<DrawingDiff>{super::diff::diff(self,base)}
    fn inverse(&self,base:&DrawingSnapshot)->Result<Vec<Op>,semio_framework_value::ValueError>{super::inverse::inverse(self,base)}
}
