//! 🔀️ CAD mutation — `ReorderLayer` payload + `MutationKind` impl.

use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
//#region 🔖️Mutation
/// 🔀️ Moves one layer to another position of the layer order.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value_derive::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "reorder-layer")]
pub struct ReorderLayer {
    pub layer_id: String,
    pub new_index: u32,
}

impl<Op> MutationKind<CadSnapshot, Op> for ReorderLayer
where
    Op: protocol::Mutation<CadSnapshot, Diff = semio_s_artifact_cad_cad_model_diff::CadDiff> + From<crate::reorder_layer::ReorderLayer>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "reorder", entity: "layer", kind: "reorder-layer", record: "ReorderedLayer" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Move layer \"{}\" to position {}", self.layer_id, self.new_index + 1), &format!("Ebene \"{}\" an Position {} verschieben", self.layer_id, self.new_index + 1))
    }
    fn target(&self) -> Vec<String> {
        vec![self.layer_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<CadSnapshot, Op> for ReorderLayer
where
    Op: protocol::ColdMutation<CadSnapshot, ReferenceDiff = semio_s_artifact_cad_cad_model_diff::CadDiff> + From<crate::reorder_layer::ReorderLayer>,
{
    fn diff(&self, base: &CadSnapshot) -> protocol::MutationOutcome<semio_s_artifact_cad_cad_model_diff::CadDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &CadSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
