//! 🖼️ Direct rewriting mutation — `EditWorkingGraph`: replaces the "before" working-graph body (a whole
//! `trinity.graph` snapshot, authored/computed as JSON).
use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

//#region 🔖️Mutation
/// 🖼️ `edit-working-graph` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "edit-working-graph")]
pub struct EditWorkingGraph {
    pub new_working_graph: semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::snapshot::JackSnapshot,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn edit_working_graph<Op>(new_working_graph: semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::snapshot::JackSnapshot) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::edit_working_graph::EditWorkingGraph>,
{
    Op::from(EditWorkingGraph { new_working_graph })
}

impl<Op> protocol::MutationKind<RewritingSnapshot, Op> for EditWorkingGraph
where
    Op: protocol::Mutation<RewritingSnapshot, Diff = RewritingDiff> + From<EditWorkingGraph>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "edit", entity: "working-graph", kind: "edit-working-graph", record: "EditedWorkingGraph" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Edit working-graph", "Ausgangszustand bearbeiten")
    }
}

impl<Op> protocol::ColdMutationKind<RewritingSnapshot, Op> for EditWorkingGraph
where
    Op: protocol::ColdMutation<RewritingSnapshot, ReferenceDiff = RewritingDiff> + From<EditWorkingGraph>,
{
    fn diff(&self, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        diff::diff(self, base)
    }
    fn inverse(&self, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        inverse::inverse(self, base)?
    
    })
}
}
//#endregion 🔖️Mutation

pub mod diff {
    //! 🔺️ Sparse diff builder for `EditWorkingGraph` — names only the working-graph document fields the new graph changes.
    use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
    use protocol::DiffAlgebra;
    use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::diff::JackDiff;
    use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::snapshot::JackSnapshot;

    //#region 🔖️Diff
    pub fn diff(payload: &super::EditWorkingGraph, base: &RewritingSnapshot) -> protocol::MutationOutcome<RewritingDiff> {
        let (next, current) = (&payload.new_working_graph, &base.working_graph);
        let patch = JackDiff {
            schema: (next.schema != current.schema).then(|| next.schema.clone()),
            name: (next.name != current.name).then(|| next.name.clone()),
            manifest_id: (next.manifest_id != current.manifest_id).then(|| next.manifest_id.clone()),
            camera: (next.camera != current.camera).then(|| next.camera.clone()),
            content: (next.content != current.content).then(|| next.content.clone()),
            root_node_id: (next.root_node_id != current.root_node_id).then(|| next.root_node_id.clone()),
            query: (next.query != current.query).then(|| next.query.clone()),
        };
        if DiffAlgebra::<JackSnapshot>::is_empty(&patch) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "Working graph is already up to date.");
        }
        protocol::MutationOutcome::new(RewritingDiff { working_graph: Some(patch), ..Default::default() })
    }
    //#endregion 🔖️Diff

}

pub mod inverse {
    //! ↩️ Inverse for `EditWorkingGraph` — the OLD body looked up from BASE.
    use crate::standards::v1::subsets::any::schema::mutations::edit_working_graph::edit_working_graph;

    use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

    //#region 🔖️Inverse
    pub fn inverse<Op>(_payload: &super::EditWorkingGraph, base: &RewritingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
    where
        Op: From<crate::standards::v1::subsets::any::schema::mutations::edit_working_graph::EditWorkingGraph>,
    {
        Ok((|| {
        vec![edit_working_graph(base.working_graph.clone())]

        })())
    }
    //#endregion 🔖️Inverse

}
