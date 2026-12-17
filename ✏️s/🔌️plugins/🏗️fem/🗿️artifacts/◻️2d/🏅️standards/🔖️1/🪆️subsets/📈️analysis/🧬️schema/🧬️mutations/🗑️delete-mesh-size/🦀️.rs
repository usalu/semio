//! 🗑️ Removes one local mesh-size control by its id.

use protocol::{ColdMutationKind, MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dDiff;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::{Fem2dSnapshot, Fem2dSnapshotValue};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemMeshSettings;
use super::create_mesh_size::CreateMeshSize;

/// 🧹️ Removes just the addressed size control.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "delete-mesh-size")]
pub struct DeleteMeshSize { pub id: String }

impl DeleteMeshSize {
    fn row<'a>(&self, base: &'a Fem2dSnapshotValue) -> Option<(&'a FemMeshSettings, usize)> {
        let mesh = base.mesh.as_ref()?;
        let index = mesh.sizes.iter().position(|row| row.id == self.id)?;
        Some((mesh, index))
    }
}

impl<Op> MutationKind<Fem2dSnapshot, Op> for DeleteMeshSize
where
    Op: protocol::Mutation<Fem2dSnapshot, Diff = Fem2dDiff> + From<Self>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "delete", entity: "mesh-size", kind: "delete-mesh-size", record: "DeletedMeshSize" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Delete mesh size", "Netzweite löschen")
    }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}

impl<Op> ColdMutationKind<Fem2dSnapshotValue, Op> for DeleteMeshSize
where
    Op: protocol::ColdMutation<Fem2dSnapshotValue, ReferenceDiff = Fem2dDiff> + From<Self> + From<CreateMeshSize>,
{
    fn diff(&self, base: &Fem2dSnapshotValue) -> protocol::MutationOutcome<Fem2dDiff> {
        let Some((before, index)) = self.row(base) else {
            return protocol::MutationOutcome::error("mutation.target-missing", format!("Mesh size {:?} does not exist.", self.id), [self.id.clone()]);
        };
        let mut mesh = before.clone();
        mesh.sizes.remove(index);
        protocol::MutationOutcome::new(Fem2dDiff { mesh: Some(mesh), ..Default::default() })
    }

    fn inverse(&self, base: &Fem2dSnapshotValue) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(self.row(base).map(|(before, index)| vec![Op::from(CreateMeshSize { mesh_size: before.sizes[index].clone(), index: Some(index) })]).unwrap_or_default())
    }
}
