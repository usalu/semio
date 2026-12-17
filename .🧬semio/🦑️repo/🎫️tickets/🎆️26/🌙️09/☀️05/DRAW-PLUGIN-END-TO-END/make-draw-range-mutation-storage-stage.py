"""🪙 Reserve the sparse mutation vector under the actual actor's original allocation effect."""
import json
from pathlib import Path

root=Path(".cache/drtb")
out=Path(".cache/drmv")
base=json.loads((root/"stage.json").read_bytes())["bases"]
name,=base
body=(root/"tree"/name).read_text()
point="fn admit_tree_range_handoff<T>"
assert body.count(point)==1
body=body.replace(point,'''/// 🪙️ Funds one native sparse event slot before the original selection can be moved.
pub(super) fn reserve_prepared_tree_range_mutation(
    mutations: &mut Vec<semio_plugin_interaction::mutations::InteractionConfigMutation>,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
    use semio_framework_value_persistent::work::RetainedWorkLedger;
    if !mutations.is_empty() { return Err(ValueError::invariant("prepared selection mutation recipient must be empty").into()); }
    if mutations.capacity() != 0 { return Ok(true); }
    let demand = RetirementDemand {
        capacity_bytes: std::mem::size_of::<semio_plugin_interaction::mutations::InteractionConfigMutation>(),
        depth: 1,
        ..Default::default()
    };
    if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
    let grant = cx.retained_grant();
    let Some((turn, _)) = cx.with_original_effect(grant, |_, effect| {
        let mut ledger = RetainedWorkLedger::new(effect.grant());
        let result = effect.performed(1).and_then(|admitted| {
            if !admitted { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let reserved = ledger.contiguous(mutations, 1, effect.actual());
            let progress = ledger.receipt();
            reserved
                .map(|_| RetainedCloneStep::Progress(progress))
                .map_err(|detail| ValueError::invariant(detail).with_retained_progress(progress))
        });
        RetainedWorkOutcome { result, work: effect.performed_work() }
    })? else { return Ok(false); };
    semio_framework_job::receive_original_retained_work(cx, turn)?;
    Ok(mutations.capacity() != 0)
}

'''+point)
where=out/"tree"/name
where.parent.mkdir(parents=True,exist_ok=True)
with where.open("x") as f:
    f.write(body)
with (out/"stage.json").open("x") as f:
    json.dump(dict(version=1,id="draw-prepared-mutation-storage",lane="agent",title="Draw Prepared Mutation Storage",bases=base,deletes=[]),f,ensure_ascii=False,indent=2)
