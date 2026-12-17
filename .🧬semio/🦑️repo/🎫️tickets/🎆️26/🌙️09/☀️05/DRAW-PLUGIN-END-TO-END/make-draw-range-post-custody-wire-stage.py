"""📮 Publish the actor's paid Ready bytes on the transferred completion."""
import json
from pathlib import Path

output=Path(".cache/drpt")
files={}
bases={}

def stage(key,suffix,changes):
    root=Path(".cache")/key
    previous=json.loads((root/"stage.json").read_bytes())["bases"]
    name,=[name for name in previous if name.endswith(suffix)]
    body=(root/"tree"/name).read_text()
    for before, after in changes:
        assert body.count(before)==1,(name,before)
        body=body.replace(before,after)
    bases[name],files[name]=previous[name],body

stage("drpc","🩺️typed-operation-faults-and-raw-input/🦀️.rs",[
    ("        original: ArtifactPreparedTreeRange,", "        original: Option<ArtifactPreparedTreeRange>,"),
])
stage("drpc","🎯️completion-and-owned-context/🦀️.rs",[
    ("ArtifactQueryCompletion::PreparedTreeRange { original, operation, generation }","ArtifactQueryCompletion::PreparedTreeRange { original: Some(original), operation, generation }"),
])
point="    /// 🎯️ Offers one actor-owned selection event"
stage("drrc","🕹️ephemeral-interaction/🦀️.rs",[
    (point,'''    /// 📮️ Moves paid Ready bytes into the already transferred completion after the actor adopts its targets.
    pub(super) fn install_prepared_tree_range_wire(
        &mut self,
        view: tree_range::TreeRangeViewCut,
        candidates: &tree_range::TreeRangeActorCandidates<PreparedTreeRangeCommand>,
        receipt: &TreeRangeReadyReceipt,
        completion: &mut semio_plugin_decl_app::tool_contract::ArtifactQueryCompletion,
        wire: &mut Option<Vec<u8>>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, Fault> {
        use semio_plugin_decl_app::tool_contract::ArtifactQueryCompletion;
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let ArtifactQueryCompletion::PreparedTreeRange { original: None, operation, generation } = completion else { return Ok(false); };
        if (*operation, *generation) != (receipt.operation, receipt.generation)
            || (cx.operation().0, cx.generation().0) != (receipt.operation, receipt.generation)
            || !self.prepared_tree_range_is_ready(view, candidates, receipt)
        {
            return Ok(false);
        }
        let Some(bytes) = wire.as_ref() else { return Ok(false); };
        if bytes.is_empty() || bytes.capacity() > semio_framework_actor::typed_operation_page::TYPED_OPERATION_RESULT_PAGE_BYTES {
            return Err(semio_plugin_ownership::sdk_fault::plugin_sdk_fault("prepared tree range Ready wire is invalid"));
        }
        if !admit_tree_range_handoff::<Option<Vec<u8>>>(cx)? { return Ok(false); }
        *completion = ArtifactQueryCompletion::Wire(wire.take().expect("bounded original Ready bytes remain available"));
        Ok(true)
    }

'''+point),
])
for name,body in files.items():
    where=output/"tree"/name
    where.parent.mkdir(parents=True,exist_ok=True)
    with where.open("x") as f:
        f.write(body)
with (output/"stage.json").open("x") as f:
    json.dump(dict(version=1,id="draw-post-custody-ready-wire",lane="agent",title="Draw Post Custody Ready Wire",bases=bases,deletes=[]),f,ensure_ascii=False,indent=2)
