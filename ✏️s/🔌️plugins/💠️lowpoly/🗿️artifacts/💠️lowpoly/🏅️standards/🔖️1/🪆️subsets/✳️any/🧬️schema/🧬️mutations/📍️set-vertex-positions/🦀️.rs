//! 📍️ `set-vertex-positions` — writes absolute positions onto the named vertices of an object's managed mesh: the exact, accumulation-free
//! undo of every selection motion (`move-selection`, `rotate-selection`, `scale-selection`) and the concrete kind of a kernel
//! mesh edit that only repositions vertices; `channels` carries the absolute content of the Normal attribute channels the same edit rewrote. The normals are recomputed and the mesh handle re-derived by the central applier.

use semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyVertexPosition;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct SetVertexPositions {
    pub object_id: String,
    pub positions: Vec<LowpolyVertexPosition>,
    pub channels: Vec<semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshAttribute>,
    /// 🕸️ The mesh topology the vertex ids were named on ([`semio_s_artifact_lowpoly_lowpoly_model::snapshot::mesh_topology_id`]).
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub topology: Option<String>,
}

impl SetVertexPositions {
    /// 🧪️ The payload's own invariant, independent of any document: every vertex named once and every position finite.
    pub fn invariant_violation(&self) -> Option<String> {
        let ids: Vec<u32> = self.positions.iter().map(|row| row.vertex).collect();
        let mut names = std::collections::BTreeSet::new();
        semio_s_artifact_lowpoly_lowpoly_model_diff::lowpoly_selection_vertex_violation(&ids)
            .or_else(|| self.positions.iter().any(|row| row.position.iter().any(|value| !value.is_finite())).then(|| "Every position must be finite.".into()))
            .or_else(|| self.channels.iter().find(|channel| channel.semantic != semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshAttributeSemantic::Normal || !names.insert(channel.name.as_str())).map(|channel| format!("Channel \"{}\" must be a Normal channel named once.", channel.name)))
    }
}

impl<Op> protocol::MutationKind<LowpolySnapshot, Op> for SetVertexPositions
where
    Op: protocol::Mutation<LowpolySnapshot, Diff = semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff> + From<crate::set_vertex_positions::SetVertexPositions>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "vertex-positions", kind: "set-vertex-positions", record: "SetVertexPositionsDone" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let count = self.positions.len();
        semio_ui_locale::LocalizedLabel::native(&format!("Position {count} vertices of \"{}\"", self.object_id), &format!("{count} Eckpunkte von \"{}\" positionieren", self.object_id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.object_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LowpolySnapshot, Op> for SetVertexPositions
where
    Op: protocol::ColdMutation<LowpolySnapshot, ReferenceDiff = semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyDiff> + From<crate::set_vertex_positions::SetVertexPositions>,
{
    fn diff(&self, base: &LowpolySnapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<LowpolySnapshot>>::ReferenceDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &LowpolySnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Payload

//#region 🧪️Laws
//#endregion 🧪️Laws
