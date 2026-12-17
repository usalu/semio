"""🔐 Stage the funded original producer handoff without editing the shared source."""
from hashlib import sha256
import json
from pathlib import Path

old = Path(".cache/drpublish")
new = Path(".cache/drhf")
stage = json.loads((old / "stage.json").read_bytes())
stage.update(id="draw-prepared-actor-handoff", title="Draw Prepared Actor Handoff")
for name, base in stage["bases"].items():
    path = Path(name)
    assert (sha256(path.read_bytes()).hexdigest() if path.exists() else None) == base, name
    body = (old / "tree" / name).read_text()
    if name.endswith("🌳️tree-range/🦀️.rs"):
        body = body.replace("    targets: Option<T>,", "    targets: Option<T>,\n    producer: Option<(u64, u64)>,")
        body = body.replace("source, targets: None }", "source, targets: None, producer: None }")
        body = body.replace("if pending.targets.is_some() {", "if pending.targets.is_some() || pending.producer.is_some() {", 1)
        body = body.replace("    pub(super) fn interaction_frontier", "    pub(super) fn matches_identity(&self, observed: &protocol::LocalInteractionIdentity) -> bool { &self.current == observed }\n\n    pub(super) fn interaction_frontier")
        point = "    /// 🎯️ Gives the existing Store commit"
        assert body.count(point) == 1
        body = body.replace(point, """    /// 🛠️ Associates the original scheduler operation with this actor's next candidate.
    pub(super) fn begin_original(&mut self, source: S, operation: u64, generation: u64) -> Option<(TreeRangeLease, Option<T>)> {
        let start = self.begin(source)?;
        self.pending.as_mut().expect("begin owns the pending candidate").producer = Some((operation, generation));
        Some(start)
    }

    /// 🧳️ Moves the original command only under its exact producer and an unchanged actor cut.
    pub(super) fn offer_original(&mut self, lease: TreeRangeLease, source: &S, operation: u64, generation: u64, original: &mut Option<T>) -> bool {
        let Some(pending) = self.pending.as_mut().filter(|pending| {
            pending.lease == lease && &pending.source == source && pending.producer == Some((operation, generation))
        }) else { return false; };
        if pending.targets.is_some() || original.is_none() { return false; }
        pending.targets = original.take();
        true
    }

""" + point)
    elif name.endswith("🕹️ephemeral-interaction/🦀️.rs"):
        point = "    /// 🎯️ Offers one actor-owned selection event"
        assert body.count(point) == 1
        body = body.replace(point, """    /// 🎫️ Reserves a candidate for the original operation only under its observed live actor cut.
    pub(super) fn begin_prepared_tree_range(
        &mut self,
        view: tree_range::TreeRangeViewCut,
        observed: &protocol::LocalInteractionIdentity,
        candidates: &mut tree_range::TreeRangeActorCandidates<PreparedTreeRangeCommand>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<Option<(tree_range::TreeRangeLease, Option<PreparedTreeRangeCommand>)>, Fault> {
        if cx.is_cancelled() || cx.should_yield() { return Ok(None); }
        let Some(source) = self.capture_tree_range_actor_source(view) else { return Ok(None); };
        if !source.matches_identity(observed) { return Ok(None); }
        if !admit_tree_range_handoff::<Option<(tree_range::TreeRangeLease, Option<PreparedTreeRangeCommand>)>>(cx)? {
            return Ok(None);
        }
        Ok(candidates.begin_original(source, cx.operation().0, cx.generation().0))
    }

    /// 🧳️ Accepts one funded producer-owned command from the exact original scheduler turn.
    pub(super) fn offer_prepared_tree_range(
        &mut self,
        view: tree_range::TreeRangeViewCut,
        lease: tree_range::TreeRangeLease,
        candidates: &mut tree_range::TreeRangeActorCandidates<PreparedTreeRangeCommand>,
        original: &mut Option<PreparedTreeRangeCommand>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, Fault> {
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let Some(source) = self.capture_tree_range_actor_source(view) else { return Ok(false); };
        if !tree_range_selection(original.as_ref()) { return Ok(false); }
        if !admit_tree_range_handoff::<Option<PreparedTreeRangeCommand>>(cx)? { return Ok(false); }
        Ok(candidates.offer_original(lease, &source, cx.operation().0, cx.generation().0, original))
    }

""" + point)
        start = body.index("        use semio_plugin_interaction::mutations::InteractionConfigMutation;", body.index("async fn publish_prepared_tree_range("))
        end = body.index("            self.stores.interaction_store.dispatch_at_live_root", start)
        body = body[:start] + """        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let Some(source) = self.capture_tree_range_actor_source(view) else { return Ok(false); };
        let (generation, revision) = source.interaction_frontier();
        let reply = candidates.publish_with(lease, &source, async |command| {
            if !tree_range_selection(command.as_ref()) {
                return Err(semio_plugin_ownership::sdk_fault::plugin_sdk_fault("prepared tree range must be one local selection event"));
            }
""" + body[end:]
        anchor = 'mod tree_range;\n'
        assert body.count(anchor) == 1
        body = body.replace(anchor, anchor + '''
type PreparedTreeRangeCommand = store::os_store::store_schema::ArtifactCommand<semio_plugin_interaction::mutations::InteractionConfigMutation>;

fn tree_range_selection(command: Option<&PreparedTreeRangeCommand>) -> bool {
    use semio_plugin_interaction::mutations::InteractionConfigMutation;
    use store::os_store::store_schema::{ArtifactCommand, HistoryLane};
    matches!(command, Some(ArtifactCommand::ApplyInLane { mutations, lane: HistoryLane::Interaction, transaction: None })
        if matches!(mutations.as_slice(), [InteractionConfigMutation::SetDomainSelection(_)]))
}

fn admit_tree_range_handoff<T>(cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, Fault> {
    use semio_framework_value::retained_clone::RetainedCloneProgress;
    let copied_bytes = 2 * std::mem::size_of::<T>() + std::mem::size_of::<tree_range::TreeRangeActorSource>();
    let grant = cx.retained_grant();
    if cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied_bytes {
        return Ok(false);
    }
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() })
        .map_err(|error| semio_plugin_ownership::sdk_fault::plugin_sdk_fault(error.into_message()))?;
    cx.consume_fuel(1);
    Ok(true)
}
''')
    output = new / "tree" / name
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(body)
(new / "stage.json").write_text(json.dumps(stage, ensure_ascii=False, indent=2) + "\n")
