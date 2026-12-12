from pathlib import Path
import difflib,hashlib
p=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🦀️.rs")
before=p.read_text()
addition='''
/// 🪪️ A stable, caller-owned graph node and its distinct planner name.
#[derive(semio_framework_value::RetireOwned)]
pub struct OriginalModelGraphNode {
    name: String,
    key: ModelNode,
}

/// 🔗️ An edge between planner names in the same graph source.
#[derive(semio_framework_value::RetireOwned)]
pub struct OriginalModelGraphEdge {
    parent: String,
    child: String,
}

/// 🧭️ A retained source whose rows stay fixed through planning and compute.
#[derive(semio_framework_value::RetireOwned)]
pub struct OriginalModelGraphSource {
    snapshot_identity: usize,
    nodes: Vec<OriginalModelGraphNode>,
    edges: Vec<OriginalModelGraphEdge>,
}

impl<const WANT: u64> protocol::OriginalInferredField<ModelSnapshot> for ModelGraph<WANT> {
    type Source = OriginalModelGraphSource;

    fn validate_source(snapshot: &ModelSnapshot, source: &Self::Source, cx: &semio_framework_job::StepContext<'_>) -> Result<(), protocol::InferenceWorkFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if source.snapshot_identity != std::ptr::from_ref(snapshot) as usize {
            return Err(semio_framework_value::ValueError::invariant("original model graph snapshot changed").into());
        }
        Ok(())
    }

    fn plan_source_extent(_snapshot: &ModelSnapshot, source: &Self::Source) -> Option<(usize, usize)> { Some((source.nodes.len(), source.edges.len())) }
    fn plan_source_node<'a>(_snapshot: &'a ModelSnapshot, source: &'a Self::Source, ordinal: usize) -> Option<&'a str> { source.nodes.get(ordinal).map(|row| row.name.as_str()) }
    fn plan_source_key<'a>(_snapshot: &'a ModelSnapshot, source: &'a Self::Source, ordinal: usize) -> Option<&'a Self::Key> { source.nodes.get(ordinal).map(|row| &row.key) }
    fn plan_source_link<'a>(_snapshot: &'a ModelSnapshot, source: &'a Self::Source, ordinal: usize) -> Option<(&'a str, &'a str)> { source.edges.get(ordinal).map(|edge| (edge.parent.as_str(), edge.child.as_str())) }

    fn compute_step(_snapshot: &ModelSnapshot, _source: &Self::Source, _key: &Self::Key, _parents: &[Self::Value], _pending: &mut Option<Box<dyn protocol::InferencePending>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<protocol::ComputeStep<Self::Value>, protocol::InferenceWorkFailure> {
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "original model graph node producer is not implemented").into())
    }

    fn compute_cyclic_step(_snapshot: &ModelSnapshot, _source: &Self::Source, _key: &Self::Key, _pending: &mut Option<Box<dyn protocol::InferencePending>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<protocol::ComputeStep<Self::Value>, protocol::InferenceWorkFailure> {
        Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "original model graph cyclic producer is not implemented").into())
    }
}
'''
after=before+addition
patch=''.join(difflib.unified_diff(before.splitlines(True),after.splitlines(True),fromfile='a/'+str(p),tofile='b/'+str(p)))
out=Path(__file__).parent/'🗑️generated'/'ifc-bcf-original-graph-incomplete.patch'
out.write_text(patch)
print('pre',hashlib.sha256(before.encode()).hexdigest(),'post',hashlib.sha256(after.encode()).hexdigest(),'patch',hashlib.sha256(patch.encode()).hexdigest())
