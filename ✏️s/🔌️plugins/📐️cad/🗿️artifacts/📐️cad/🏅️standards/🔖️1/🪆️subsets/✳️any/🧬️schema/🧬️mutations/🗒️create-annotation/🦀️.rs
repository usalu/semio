//! 🗒️ Adds one dimension or text note to the document, at `index` or at the end.
use semio_s_artifact_cad_cad_model::{snapshot::CadSnapshot, snapshot::CadAnnotation};
use semio_s_artifact_cad_cad_model_diff::{CadDiff, CadAnnotationsDelta};
use protocol::MutationKind;

/// 🗒️ Adds one dimension or text note to the document, at `index` or at the end.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value_derive::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "create-annotation")]
pub struct CreateAnnotation {
    #[dsl(block)]
    pub annotation: CadAnnotation,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<u32>,
}

impl<Op> MutationKind<CadSnapshot, Op> for CreateAnnotation
where
    Op: protocol::Mutation<CadSnapshot, Diff = CadDiff> + From<crate::delete_annotation::DeleteAnnotation>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "create", entity: "annotation", kind: "create-annotation", record: "CreatedAnnotation" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Create {} annotation", self.annotation.kind), "Bemaßung oder Notiz erstellen")
    }
    fn target(&self) -> Vec<String> {
        vec![self.annotation.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<CadSnapshot, Op> for CreateAnnotation
where
    Op: protocol::ColdMutation<CadSnapshot, ReferenceDiff = CadDiff> + From<crate::delete_annotation::DeleteAnnotation>,
{
    fn diff(&self, base: &CadSnapshot) -> protocol::MutationOutcome<CadDiff> {
        if base.annotations.iter().any(|row| row.id == self.annotation.id) {
            return protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("Annotation \"{}\" already exists.", self.annotation.id), [self.annotation.id.clone()]);
        }
        let index = self.index.map_or(base.annotations.len(), |index| index as usize);
        if let Some(reason) = crate::create_annotation::refusal(&self.annotation).or_else(|| (index > base.annotations.len()).then(|| format!("Insertion index {index} exceeds the {} annotations.", base.annotations.len()))) {
            return protocol::MutationOutcome::fatal("mutation.invariant", reason, [self.annotation.id.clone()]);
        }
        protocol::MutationOutcome::new(CadDiff { annotations: Some(CadAnnotationsDelta::insertion(index, self.annotation.clone())), ..Default::default() })
    }
    fn inverse(&self, _base: &CadSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(crate::delete_annotation::DeleteAnnotation { annotation_id: self.annotation.id.clone() })])
    }
}

/// 🛡️ Why `annotation` cannot be part of a document: an empty id, an unknown kind, a wrong anchor count, a non-finite number or a note without text.
pub fn refusal(annotation: &CadAnnotation) -> Option<String> {
    let Some(&(_, anchors)) = semio_s_artifact_cad_cad_model::snapshot::CAD_ANNOTATION_KINDS.iter().find(|(kind, _)| *kind == annotation.kind) else {
        return Some(format!("Unknown annotation kind \"{}\".", annotation.kind));
    };
    if annotation.id.is_empty() || annotation.model_definition_id.is_empty() {
        return Some("An annotation names itself and its model.".into());
    }
    if annotation.anchors.len() != anchors {
        return Some(format!("A {} annotation takes {anchors} anchors, not {}.", annotation.kind, annotation.anchors.len()));
    }
    let finite = |vector: &[f64; 3]| vector.iter().all(|component| component.is_finite());
    if !finite(&annotation.offset) || !finite(&annotation.axis) || !annotation.anchors.iter().all(|anchor| finite(&anchor.point) && finite(&anchor.fraction)) {
        return Some("Annotation numbers must be finite.".into());
    }
    (annotation.kind == "note" && annotation.text.trim().is_empty()).then(|| "A note needs text.".into())
}
