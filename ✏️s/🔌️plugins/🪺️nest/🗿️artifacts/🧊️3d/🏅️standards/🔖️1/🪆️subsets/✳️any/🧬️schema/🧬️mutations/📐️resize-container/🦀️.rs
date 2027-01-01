//! 📐️ A conditional, shape-only container edit.
use crate::diff::{Nest3dContainerPatch, Nest3dContainersModification, Nest3dDiff};
use crate::schema::snapshot::{ContainerShape3d, Nest3dSnapshot};
use crate::schema::mutations::{invalid, missing, no_op, outcome};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📐️ Resizes a target when every changed axis still matches the grabbed shape.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct ResizeContainer { pub id: String, pub expected: ContainerShape3d, pub shape: ContainerShape3d }

fn primitive_resize(expected: &ContainerShape3d, shape: &ContainerShape3d) -> bool {
    matches!((expected, shape), (ContainerShape3d::Box { .. }, ContainerShape3d::Box { .. }) | (ContainerShape3d::Cylinder { .. }, ContainerShape3d::Cylinder { .. }))
}

impl<Op> MutationKind<Nest3dSnapshot, Op> for ResizeContainer
where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + From<ResizeContainer> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "resize", entity: "container", kind: "resize-container", record: "ResizedContainer" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native(&format!("Resize container \"{}\"", self.id), &format!("Behälter \"{}\" skalieren", self.id)) }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}
impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for ResizeContainer
where Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + From<ResizeContainer> {
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        let Some(old) = base.container(&self.id) else { return missing("container", &self.id) };
        if !primitive_resize(&self.expected, &self.shape) { return invalid("resize requires the same primitive shape".into(), &self.id); }
        let Some(merged) = ContainerShape3d::merge_primitive_resize(&self.expected, &self.shape, &old.shape) else { return invalid("container shape changed".into(), &self.id) };
        if let Err(reason) = old.validate_with_shape(&merged) { return invalid(reason, &self.id); }
        if old.shape == merged { return no_op(format!("Container \"{}\" already has this shape.", self.id)); }
        let mut diff = Nest3dDiff::default();
        diff.containers.modified.push(Nest3dContainersModification { id: self.id.clone(), patch: Nest3dContainerPatch { shape: Some(merged), ..Default::default() } });
        outcome(diff)
    }
    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if !primitive_resize(&self.expected, &self.shape) { return Ok(Vec::new()); }
        let Some(old) = base.container(&self.id) else { return Ok(Vec::new()) };
        let Some(merged) = ContainerShape3d::merge_primitive_resize(&self.expected, &self.shape, &old.shape) else { return Ok(Vec::new()) };
        if old.shape == merged || old.validate_with_shape(&merged).is_err() { return Ok(Vec::new()); }
        Ok(vec![ResizeContainer { id: self.id.clone(), expected: merged, shape: old.shape.clone() }.into()])
    }
}
