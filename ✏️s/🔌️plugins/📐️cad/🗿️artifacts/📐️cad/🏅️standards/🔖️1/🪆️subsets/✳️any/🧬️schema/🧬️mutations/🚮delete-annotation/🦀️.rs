//! 🚮️ Removes one annotation from the document.
use semio_s_artifact_cad_cad_model::{snapshot::CadSnapshot};
use semio_s_artifact_cad_cad_model_diff::{CadDiff, CadAnnotationsDelta};
use protocol::MutationKind;

/// 🚮️ Removes one annotation from the document.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value_derive::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "delete-annotation")]
pub struct DeleteAnnotation {
    pub annotation_id: String,
}

impl<Op> MutationKind<CadSnapshot, Op> for DeleteAnnotation
where
    Op: protocol::Mutation<CadSnapshot, Diff = CadDiff> + From<crate::create_annotation::CreateAnnotation>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "delete", entity: "annotation", kind: "delete-annotation", record: "DeletedAnnotation" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Delete annotation", "Bemaßung oder Notiz löschen")
    }
    fn target(&self) -> Vec<String> {
        vec![self.annotation_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<CadSnapshot, Op> for DeleteAnnotation
where
    Op: protocol::ColdMutation<CadSnapshot, ReferenceDiff = CadDiff> + From<crate::create_annotation::CreateAnnotation>,
{
    fn diff(&self, base: &CadSnapshot) -> protocol::MutationOutcome<CadDiff> {
        let Some(index) = base.annotations.iter().position(|row| row.id == self.annotation_id) else {
            return protocol::MutationOutcome::error("mutation.target-missing", format!("Annotation \"{}\" does not exist.", self.annotation_id), [self.annotation_id.clone()]);
        };
        protocol::MutationOutcome::new(CadDiff { annotations: Some(CadAnnotationsDelta::removal(&base.annotations, index)), ..Default::default() })
    }
    fn inverse(&self, base: &CadSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(base.annotations.iter().enumerate().find(|(_, row)| row.id == self.annotation_id).map(|(index, row)| vec![Op::from(crate::create_annotation::CreateAnnotation { annotation: row.clone(), index: u32::try_from(index).ok() })]).unwrap_or_default())
    }
}
