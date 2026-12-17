//! 🗑️ Durable removal of a local mesh size.
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::{Fem3dSnapshot, Fem3dSnapshotValue};
use semio_s_artifact_fem_3d_diff::standards::v1::subsets::any::schema::diff::Fem3dDiff;
use semio_framework_value_derive::{FromValue, ToValue};
use protocol::{MutationKind, SemanticDescriptor};
use super::create_mesh_size::CreateMeshSize;

/// ➖️ Removes exactly one local size by identity.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "delete-mesh-size")]
pub struct DeleteMeshSize { pub id: String }
impl<Op> MutationKind<Fem3dSnapshot, Op> for DeleteMeshSize where Op: protocol::Mutation<Fem3dSnapshot, Diff = Fem3dDiff> + From<DeleteMeshSize> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "delete", entity: "mesh-size", kind: "delete-mesh-size", record: "DeletedMeshSize" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Delete mesh size", "Netzgröße löschen") }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}
impl DeleteMeshSize {
    fn diff(&self, base: &Fem3dSnapshotValue) -> protocol::MutationOutcome<Fem3dDiff> {
        let mut mesh = base.mesh.clone().unwrap_or_default();
        let Some(index) = mesh.sizes.iter().position(|row| row.id == self.id) else { return protocol::MutationOutcome::error("mutation.target-missing", "Mesh size does not exist.", [self.id.clone()]); };
        mesh.sizes.remove(index);
        if let Some(breach) = semio_s_artifact_fem_3d_guards::standards::v1::subsets::any::schema::guards::mesh_breach(&mesh, base) { return protocol::MutationOutcome::fatal("mutation.invariant", breach, [self.id.clone()]); }
        protocol::MutationOutcome::new(Fem3dDiff { mesh: Some(mesh), ..Default::default() })
    }
}
impl<Op> protocol::ColdMutationKind<Fem3dSnapshotValue, Op> for DeleteMeshSize where Op: protocol::ColdMutation<Fem3dSnapshotValue, ReferenceDiff = Fem3dDiff> + From<DeleteMeshSize> + From<CreateMeshSize> {
    fn diff(&self, base: &Fem3dSnapshotValue) -> protocol::MutationOutcome<Fem3dDiff> { self.diff(base) }
    fn inverse(&self, base: &Fem3dSnapshotValue) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if self.diff(base).diff().mesh.is_none() { return Ok(Vec::new()); }
        let mesh = base.mesh.as_ref().unwrap();
        let index = mesh.sizes.iter().position(|row| row.id == self.id).unwrap();
        Ok(vec![Op::from(CreateMeshSize { mesh_size: mesh.sizes[index].clone(), index: Some(index) })])
    }
}
