//! 📏️ Conditional absolute scaling of an mesh target.
use crate::diff::{Nest3dContainerPatch, Nest3dContainersModification, Nest3dDiff};
use crate::schema::snapshot::{merge_target_axes, Nest3dSnapshot};
use crate::schema::mutations::{invalid, missing, no_op, outcome};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📏️ Changes scale axes that still match the expected authored mesh.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct ScaleMeshContainer { pub id: String, pub expected_source_id: String, pub expected_scale: [f64; 3], pub scale: [f64; 3] }

impl<Op> MutationKind<Nest3dSnapshot, Op> for ScaleMeshContainer
where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + From<ScaleMeshContainer> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "scale", entity: "mesh container", kind: "scale-mesh-container", record: "ScaledMeshContainer" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native(&format!("Scale mesh container \"{}\"", self.id), &format!("Netzbehälter \"{}\" skalieren", self.id)) }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}
impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for ScaleMeshContainer
where Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + From<ScaleMeshContainer> {
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        let Some(old) = base.container(&self.id) else { return missing("container", &self.id) };
        let Some((source, current)) = old.shape.mesh_scale_source() else { return invalid("mesh source or scale changed, or scale is invalid".into(), &self.id) };
        let Some(merged) = merge_target_axes(self.expected_scale, self.scale, current) else { return invalid("mesh source or scale changed, or scale is invalid".into(), &self.id) };
        if source != self.expected_source_id || !old.accepts_mesh_scale(&source, current, merged) { return invalid("mesh source or scale changed, or scale is invalid".into(), &self.id); }
        if current == merged { return no_op(format!("Container \"{}\" already has this scale.", self.id)); }
        let mut diff = Nest3dDiff::default();
        diff.containers.modified.push(Nest3dContainersModification { id: self.id.clone(), patch: Nest3dContainerPatch { mesh_scale: Some(merged), ..Default::default() } });
        outcome(diff)
    }
    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        let Some(old) = base.container(&self.id) else { return Ok(Vec::new()) };
        let Some((source, current)) = old.shape.mesh_scale_source() else { return Ok(Vec::new()) };
        let Some(merged) = merge_target_axes(self.expected_scale, self.scale, current) else { return Ok(Vec::new()) };
        if source != self.expected_source_id || current == merged || !old.accepts_mesh_scale(&source, current, merged) { return Ok(Vec::new()); }
        Ok(vec![ScaleMeshContainer { id: self.id.clone(), expected_source_id: source, expected_scale: merged, scale: current }.into()])
    }
}
