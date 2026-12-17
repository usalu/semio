//! 🧩️ Creates one local mesh-size control.

use protocol::{ColdMutationKind, MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dDiff;
use semio_s_artifact_fem_2d_guards::standards::v1::subsets::any::schema::guards::mesh_size_reference;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::{Fem2dSnapshot, Fem2dSnapshotValue};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemMeshSize;
use super::delete_mesh_size::DeleteMeshSize;

/// 🆕️ Inserts an exact size at the supplied position, or appends to the live list.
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

impl CreateMeshSize {
    fn insertion(&self, base: &Fem2dSnapshotValue) -> Result<usize, protocol::MutationOutcome<Fem2dDiff>> {
        let row = &self.mesh_size;
        if let Some(message) = row.violation() {
            return Err(protocol::MutationOutcome::fatal("mutation.invariant", message, [row.id.clone()]));
        }
        let sizes = base.mesh.as_ref().map(|mesh| mesh.sizes.as_slice()).unwrap_or_default();
        if sizes.iter().any(|existing| existing.id == row.id) {
            return Err(protocol::MutationOutcome::error("mutation.target-mismatch", format!("Mesh size {:?} already exists.", row.id), [row.id.clone()]));
        }
        let index = self.index.unwrap_or(sizes.len());
        if index > sizes.len() {
            return Err(protocol::MutationOutcome::error("mutation.target-missing", "Mesh size insertion position exceeds the current list.", [row.id.clone()]));
        }
        if let Some(rejection) = mesh_size_reference(row, base) { return Err(rejection); }
        Ok(index)
    }
}

impl<Op> MutationKind<Fem2dSnapshot, Op> for CreateMeshSize
where
    Op: protocol::Mutation<Fem2dSnapshot, Diff = Fem2dDiff> + From<Self>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "create", entity: "mesh-size", kind: "create-mesh-size", record: "CreatedMeshSize" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Create mesh size", "Netzweite erstellen")
    }
    fn target(&self) -> Vec<String> { vec![self.mesh_size.id.clone()] }
}

impl<Op> ColdMutationKind<Fem2dSnapshotValue, Op> for CreateMeshSize
where
    Op: protocol::ColdMutation<Fem2dSnapshotValue, ReferenceDiff = Fem2dDiff> + From<Self> + From<DeleteMeshSize>,
{
    fn diff(&self, base: &Fem2dSnapshotValue) -> protocol::MutationOutcome<Fem2dDiff> {
        let index = match self.insertion(base) {
            Ok(index) => index,
            Err(rejection) => return rejection,
        };
        let mut mesh = base.mesh.clone().unwrap_or_default();
        mesh.sizes.insert(index, self.mesh_size.clone());
        protocol::MutationOutcome::new(Fem2dDiff { mesh: Some(mesh), ..Default::default() })
    }

    fn inverse(&self, base: &Fem2dSnapshotValue) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(if self.insertion(base).is_ok() { vec![Op::from(DeleteMeshSize { id: self.mesh_size.id.clone() })] } else { Vec::new() })
    }
}
