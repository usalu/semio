//! ➕️ CAD mutation — `CreateLayer` payload + `MutationKind` impl.

use semio_s_artifact_cad_cad_model::{snapshot::CadLayer, snapshot::CadSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
//#region 🔖️Mutation
/// ➕️ Brings a new [`CadLayer`] into the ordered layer list.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value_derive::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "create-layer")]
pub struct CreateLayer {
    #[dsl(block)]
    pub layer: CadLayer,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<u32>,
}

impl<Op> MutationKind<CadSnapshot, Op> for CreateLayer
where
    Op: protocol::Mutation<CadSnapshot, Diff = semio_s_artifact_cad_cad_model_diff::CadDiff> + From<crate::delete_layer::DeleteLayer>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "create", entity: "layer", kind: "create-layer", record: "CreatedLayer" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Create layer \"{}\"", self.layer.name), &format!("Ebene \"{}\" erstellen", self.layer.name))
    }
    fn target(&self) -> Vec<String> {
        vec![self.layer.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<CadSnapshot, Op> for CreateLayer
where
    Op: protocol::ColdMutation<CadSnapshot, ReferenceDiff = semio_s_artifact_cad_cad_model_diff::CadDiff> + From<crate::delete_layer::DeleteLayer>,
{
    fn diff(&self, base: &CadSnapshot) -> protocol::MutationOutcome<semio_s_artifact_cad_cad_model_diff::CadDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &CadSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Mutation
