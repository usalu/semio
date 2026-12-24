//! ✂️ `splice-mesh` — writes one sparse mesh delta onto an object's managed mesh: the concrete kind of a kernel edit of a
//! mesh too large to travel whole. One edit may carry several leaves, applied in order.

use semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshDelta;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct SpliceMesh {
    pub object_id: String,
    pub delta: LowpolyMeshDelta,
    /// 🕸️ The mesh this change was made on: the child id of the object's mesh handle, empty for an object without a mesh.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
}

impl<Op> protocol::MutationKind<LowpolySnapshot, Op> for SpliceMesh
where
    Op: protocol::Mutation<LowpolySnapshot, Diff = semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff> + From<crate::splice_mesh::SpliceMesh>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "splice", entity: "mesh", kind: "splice-mesh", record: "SplicedMesh" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Edit the mesh of \"{}\"", self.object_id), &format!("Das Netz von \"{}\" bearbeiten", self.object_id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.object_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LowpolySnapshot, Op> for SpliceMesh
where
    Op: protocol::ColdMutation<LowpolySnapshot, ReferenceDiff = semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff> + From<crate::splice_mesh::SpliceMesh>,
{
    fn diff(&self, base: &LowpolySnapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<LowpolySnapshot>>::ReferenceDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Payload
