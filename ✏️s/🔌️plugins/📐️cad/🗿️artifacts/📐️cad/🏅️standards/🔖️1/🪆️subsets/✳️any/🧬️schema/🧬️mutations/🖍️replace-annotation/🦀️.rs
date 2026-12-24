//! 🖍️ Replaces the annotation with the same id where it stands: an edit of its text, offset or anchors.
use semio_s_artifact_cad_cad_model::{snapshot::CadSnapshot, snapshot::CadAnnotation};
use semio_s_artifact_cad_cad_model_diff::{CadDiff, CadAnnotationsDelta, CadAnnotationRemoval, CadAnnotationInsertion};
use protocol::MutationKind;

/// 🖍️ Replaces the annotation with the same id where it stands: an edit of its text, offset or anchors.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value_derive::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "replace-annotation")]
pub struct ReplaceAnnotation {
    #[dsl(block)]
    pub annotation: CadAnnotation,
}

impl<Op> MutationKind<CadSnapshot, Op> for ReplaceAnnotation
where
    Op: protocol::Mutation<CadSnapshot, Diff = CadDiff> + From<crate::replace_annotation::ReplaceAnnotation>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "replace", entity: "annotation", kind: "replace-annotation", record: "ReplacedAnnotation" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Edit annotation", "Bemaßung oder Notiz bearbeiten")
    }
    fn target(&self) -> Vec<String> {
        vec![self.annotation.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<CadSnapshot, Op> for ReplaceAnnotation
where
    Op: protocol::ColdMutation<CadSnapshot, ReferenceDiff = CadDiff> + From<crate::replace_annotation::ReplaceAnnotation>,
{
    fn diff(&self, base: &CadSnapshot) -> protocol::MutationOutcome<CadDiff> {
        let Some(index) = base.annotations.iter().position(|row| row.id == self.annotation.id) else {
            return protocol::MutationOutcome::error("mutation.target-missing", format!("Annotation \"{}\" does not exist.", self.annotation.id), [self.annotation.id.clone()]);
        };
        if let Some(reason) = crate::create_annotation::refusal(&self.annotation) {
            return protocol::MutationOutcome::fatal("mutation.invariant", reason, [self.annotation.id.clone()]);
        }
        if base.annotations[index] == self.annotation {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Annotation \"{}\" is unchanged.", self.annotation.id));
        }
        let delta = CadAnnotationsDelta { removed: vec![CadAnnotationRemoval { id: self.annotation.id.clone(), index }], inserted: vec![CadAnnotationInsertion { index, row: self.annotation.clone() }], moved: Vec::new() };
        protocol::MutationOutcome::new(CadDiff { annotations: Some(delta), ..Default::default() })
    }
    fn inverse(&self, base: &CadSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(base.annotations.iter().find(|row| row.id == self.annotation.id).map(|row| vec![Op::from(ReplaceAnnotation { annotation: row.clone() })]).unwrap_or_default())
    }
}
