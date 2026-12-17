"""🎟️ Tie native readiness to the accepted original sparse selection."""
from hashlib import sha256
import json
from pathlib import Path

base=Path(".cache/drfx")
output=Path(".cache/drrc")
old=json.loads((base/"stage.json").read_bytes())["bases"]
bases={}
files={}

def stage(suffix,changes):
    name,=[name for name in old if name.endswith(suffix)]
    body=(base/"tree"/name).read_text()
    for before, after in changes:
        assert body.count(before)==1,(name,before)
        body=body.replace(before,after)
    bases[name],files[name]=old[name],body

point="    /// 🛑️ Returns cancelled targets"
stage("🌳️tree-range/🦀️.rs",[(point,'''    /// 🔍️ Confirms that the accepted original command still belongs to the newest live source.
    pub(super) fn contains_ready_original(&self, lease: TreeRangeLease, source: &S, operation: u64, generation: u64) -> bool {
        self.pending.as_ref().is_some_and(|pending| pending.lease == lease && &pending.source == source
            && pending.producer == Some((operation, generation)) && pending.targets.is_some())
    }

'''+point)])
point="fn tree_range_selection(command: Option<&PreparedTreeRangeCommand>) -> bool {"
stage("🕹️ephemeral-interaction/🦀️.rs",[
    (point,'''/// 🎟️ Issued only after the actor accepts the original funded sparse command.
#[derive(Debug, Eq, PartialEq)]
pub(super) struct TreeRangeReadyReceipt {
    lease: tree_range::TreeRangeLease,
    operation: u64,
    generation: u64,
    target_count: usize,
}

impl TreeRangeReadyReceipt {
    pub(super) fn lease(&self) -> tree_range::TreeRangeLease { self.lease }
    pub(super) fn target_count(&self) -> usize { self.target_count }
}

fn tree_range_target_count(command: Option<&PreparedTreeRangeCommand>) -> Option<usize> {
    use semio_plugin_interaction::mutations::InteractionConfigMutation;
    use store::os_store::store_schema::{ArtifactCommand, HistoryLane};
    let Some(ArtifactCommand::ApplyInLane { mutations, lane: HistoryLane::Interaction, transaction: None }) = command else { return None; };
    let [InteractionConfigMutation::SetDomainSelection(edit)] = mutations.as_slice() else { return None; };
    let count = edit.selection.as_ref()?.ids.len();
    (count != 0).then_some(count)
}

'''+point),
    ('''    ) -> Result<bool, Fault> {
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let Some(source) = self.capture_tree_range_actor_source(view) else { return Ok(false); };
        if !tree_range_selection(original.as_ref()) { return Ok(false); }
        if !admit_tree_range_handoff::<Option<PreparedTreeRangeCommand>>(cx)? { return Ok(false); }
        Ok(candidates.offer_original(lease, &source, cx.operation().0, cx.generation().0, original))
    }''','''    ) -> Result<Option<TreeRangeReadyReceipt>, Fault> {
        if cx.is_cancelled() || cx.should_yield() { return Ok(None); }
        let Some(source) = self.capture_tree_range_actor_source(view) else { return Ok(None); };
        let Some(target_count) = tree_range_target_count(original.as_ref()) else { return Ok(None); };
        if !admit_tree_range_handoff::<(Option<PreparedTreeRangeCommand>, TreeRangeReadyReceipt)>(cx)? { return Ok(None); }
        let (operation, generation) = (cx.operation().0, cx.generation().0);
        if !candidates.offer_original(lease, &source, operation, generation, original) { return Ok(None); }
        Ok(Some(TreeRangeReadyReceipt { lease, operation, generation, target_count }))
    }

    /// 🔎️ Revalidates the accepted candidate before any Ready page can leave this actor.
    pub(super) fn prepared_tree_range_is_ready(
        &mut self,
        view: tree_range::TreeRangeViewCut,
        candidates: &tree_range::TreeRangeActorCandidates<PreparedTreeRangeCommand>,
        receipt: &TreeRangeReadyReceipt,
    ) -> bool {
        self.capture_tree_range_actor_source(view).is_some_and(|source| {
            candidates.contains_ready_original(receipt.lease, &source, receipt.operation, receipt.generation)
        })
    }'''),
])
for name,body in files.items():
    where=output/"tree"/name
    where.parent.mkdir(parents=True,exist_ok=True)
    with where.open("x") as f:
        f.write(body)
with (output/"stage.json").open("x") as f:
    json.dump(dict(version=1,id="draw-actor-ready-receipt",lane="agent",title="Draw Actor Ready Receipt",bases=bases,deletes=[]),f,ensure_ascii=False,indent=2)
