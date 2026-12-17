//! 🧩️ Durable creation of a local mesh size.
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::{Fem3dSnapshot, Fem3dSnapshotValue};
use semio_s_artifact_fem_3d_diff::standards::v1::subsets::any::schema::diff::Fem3dDiff;
use semio_framework_value_derive::{FromValue, ToValue};
use protocol::{MutationKind, SemanticDescriptor};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemMeshSize;
use super::delete_mesh_size::DeleteMeshSize;

/// ➕️ Inserts one size at the supplied position, or appends it.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "create-mesh-size")]
pub struct CreateMeshSize {
    #[dsl(block)]
    pub mesh_size: FemMeshSize,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<usize>,
}
impl<Op> MutationKind<Fem3dSnapshot, Op> for CreateMeshSize where Op: protocol::Mutation<Fem3dSnapshot, Diff = Fem3dDiff> + From<CreateMeshSize> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "create", entity: "mesh-size", kind: "create-mesh-size", record: "CreatedMeshSize" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Create mesh size", "Netzgröße erstellen") }
    fn target(&self) -> Vec<String> { vec![self.mesh_size.id.clone()] }
}
impl CreateMeshSize {
    fn diff(&self, base: &Fem3dSnapshotValue) -> protocol::MutationOutcome<Fem3dDiff> {
        let mut mesh = base.mesh.clone().unwrap_or_default();
        let id = self.mesh_size.id.clone();
        if mesh.sizes.iter().any(|row| row.id == id) { return protocol::MutationOutcome::error("mutation.duplicate-id", "Mesh size already exists.", [id]); }
        let index = self.index.unwrap_or(mesh.sizes.len());
        if index > mesh.sizes.len() { return protocol::MutationOutcome::error("mutation.index", "Mesh size insertion index is out of range.", [id]); }
        mesh.sizes.insert(index, self.mesh_size.clone());
        if let Some(breach) = semio_s_artifact_fem_3d_guards::standards::v1::subsets::any::schema::guards::mesh_breach(&mesh, base) { return protocol::MutationOutcome::fatal("mutation.invariant", breach, [id]); }
        protocol::MutationOutcome::new(Fem3dDiff { mesh: Some(mesh), ..Default::default() })
    }
}
impl<Op> protocol::ColdMutationKind<Fem3dSnapshotValue, Op> for CreateMeshSize where Op: protocol::ColdMutation<Fem3dSnapshotValue, ReferenceDiff = Fem3dDiff> + From<CreateMeshSize> + From<DeleteMeshSize> {
    fn diff(&self, base: &Fem3dSnapshotValue) -> protocol::MutationOutcome<Fem3dDiff> { self.diff(base) }
    fn inverse(&self, base: &Fem3dSnapshotValue) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if self.diff(base).diff().mesh.is_none() { return Ok(Vec::new()); }
        Ok(vec![Op::from(DeleteMeshSize { id: self.mesh_size.id.clone() })])
    }
}
