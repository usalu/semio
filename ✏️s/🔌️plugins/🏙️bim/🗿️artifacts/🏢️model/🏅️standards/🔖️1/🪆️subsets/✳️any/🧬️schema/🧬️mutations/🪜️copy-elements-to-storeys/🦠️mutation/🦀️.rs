//! 🪜️ `copy-elements-to-storeys` payload. Copies placed elements once per target storey (no target: once where they stand), translated by a vector, by naming them: the records
//! with their openings, sweeps, panel overrides, data and groups are read from the base, so the operation stays small however many they are. Elements keep their level offsets
//! from the lowest source storey, and tops, attachments and hosts follow their copies.

use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Point2;
use protocol::{MutationKind, SemanticDescriptor};

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct CopyElementsToStoreys {
    pub ids: Vec<String>,
    pub storeys: Vec<String>,
    pub vector: Point2,
    pub prefix: String,
}

impl<Op> MutationKind<ModelSnapshot, Op> for CopyElementsToStoreys
where
    Op: protocol::Mutation<ModelSnapshot, Diff = ModelDiff> + From<CopyElementsToStoreys> + From<semio_s_artifact_bim_model_mut_any_85::standards::v1::subsets::any::schema::mutations::delete_elements::DeleteElements>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "duplicate", entity: "elements", kind: "copy-elements-to-storeys", record: "CopyElementsToStoreys" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let (elements, storeys) = (self.ids.len(), self.storeys.len());
        if storeys == 0 {
            semio_ui_locale::LocalizedLabel::native(&format!("Paste {elements} element(s)"), &format!("{elements} Element(e) einfügen"))
        } else {
            semio_ui_locale::LocalizedLabel::native(&format!("Copy {elements} element(s) to {storeys} storey(s)"), &format!("{elements} Element(e) in {storeys} Geschoss(e) kopieren"))
        }
    }
    fn target(&self) -> Vec<String> {
        self.ids.clone()
    }
}

impl<Op> protocol::ColdMutationKind<ModelSnapshot, Op> for CopyElementsToStoreys
where
    Op: protocol::ColdMutation<ModelSnapshot, ReferenceDiff = ModelDiff> + From<CopyElementsToStoreys> + From<semio_s_artifact_bim_model_mut_any_85::standards::v1::subsets::any::schema::mutations::delete_elements::DeleteElements>,
{
    fn diff(&self, base: &ModelSnapshot) -> protocol::MutationOutcome<ModelDiff> {
        crate::standards::v1::subsets::any::schema::mutations::copy_elements_to_storeys::diff::diff(self, base)
    }
    fn inverse(&self, base: &ModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(crate::standards::v1::subsets::any::schema::mutations::copy_elements_to_storeys::inverse::inverse(self, base))
    }
}
