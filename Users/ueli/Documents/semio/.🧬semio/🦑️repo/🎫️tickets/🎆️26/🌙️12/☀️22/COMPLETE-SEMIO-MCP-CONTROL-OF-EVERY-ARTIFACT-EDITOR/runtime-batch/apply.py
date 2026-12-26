#!/usr/bin/env python3
"""🧺️ Several maintenance units per job-session turn (guest). Usage: apply.py live|copy|--root <tree> [--check]."""
import os, sys

ROOT = "/Users/ueli/Documents/semio"
USAGE = "usage: apply.py live|copy|--root <tree> [--check]"
args = sys.argv[1:]
CHECK = args[-1:] == ["--check"]
if CHECK:
    args = args[:-1]
if args in (["live"], ["copy"]):
    BASE, TARGET = {"live": ROOT, "copy": ROOT + "/.cache/native-mcp/src"}[args[0]], args[0]
elif len(args) == 2 and args[0] == "--root" and os.path.isdir(args[1]):
    BASE, TARGET = os.path.abspath(args[1]), args[1]
else:
    sys.exit(USAGE)
P = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
OWNERSHIP = P + "🏛️ownership/🦀️.rs"
PUMP = P + "⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🧯️cleanup-pumps/🦀️.rs"
FIXTURE = P + "🏛️ownership/🧪️tests/🧫️fixtures/lifecycle-batch.json"

HELPER_OLD = """impl semio_framework_value::RetirementReceipt for PluginLifecycleStep {"""
HELPER_NEW = """/// 🧺️ Runs maintenance units within one session turn and reports their receipts as one exact sum. A further unit starts only
/// after one that moved something, while `proceed` holds and below `maximum` units; a step that completes ends the batch with the
/// sum, and a step that only waits ends it with what was moved before, or as itself when nothing moved.
pub fn batch_lifecycle_units<C,E>(context:&mut C,maximum:usize,mut proceed:impl FnMut(&mut C)->bool,mut unit:impl FnMut(&mut C)->Result<PluginLifecycleStep,E>)->Result<PluginLifecycleStep,E>{
    let add=|total:RetainedCloneProgress,receipt:RetainedCloneProgress|RetainedCloneProgress{copied_items:total.copied_items.saturating_add(receipt.copied_items),copied_bytes:total.copied_bytes.saturating_add(receipt.copied_bytes),retained_capacity_bytes:total.retained_capacity_bytes.saturating_add(receipt.retained_capacity_bytes),released_bytes:total.released_bytes.saturating_add(receipt.released_bytes)};
    let mut total=RetainedCloneProgress::default();
    let mut units=0usize;
    loop{
        let step=unit(context)?;
        units+=1;
        match step{
            PluginLifecycleStep::Progress(receipt)=>{
                total=add(total,receipt);
                if receipt==RetainedCloneProgress::default()||units>=maximum||!proceed(context){return Ok(PluginLifecycleStep::Progress(total))}
            }
            PluginLifecycleStep::Complete(receipt)=>return Ok(PluginLifecycleStep::Complete(add(total,receipt))),
            waiting=>return Ok(if total==RetainedCloneProgress::default(){waiting}else{PluginLifecycleStep::Progress(total)}),
        }
    }
}

""" + HELPER_OLD

LAW_MARK = "mod lifecycle_batch_laws"
LAW = """
#[cfg(test)]
mod lifecycle_batch_laws {
    use super::*;

    struct Turn { script: Vec<PluginLifecycleStep>, next: usize, funds: usize, cut: usize, asked: usize }

    fn step(row: &serde_json::Value) -> PluginLifecycleStep {
        let items = row["items"].as_u64().unwrap_or(0) as usize;
        let receipt = RetainedCloneProgress { copied_items: items, copied_bytes: 3 * items, retained_capacity_bytes: 0, released_bytes: items };
        match row["step"].as_str().unwrap() { "progress" => PluginLifecycleStep::Progress(receipt), "complete" => PluginLifecycleStep::Complete(receipt), "blocked" => PluginLifecycleStep::Blocked { reason: "held" }, _ => PluginLifecycleStep::AwaitingInput { reason: "input" } }
    }

    fn drive(script: &[PluginLifecycleStep], funds: usize, cut: usize, maximum: usize) -> (PluginLifecycleStep, usize) {
        let mut turn = Turn { script: script.to_vec(), next: 0, funds, cut, asked: 0 };
        let result = batch_lifecycle_units(&mut turn, maximum, |turn| { turn.asked += 1; turn.asked < turn.cut && turn.next < turn.funds }, |turn| { let step = turn.script[turn.next]; turn.next += 1; Ok::<_, ()>(step) });
        (result.unwrap(), turn.next)
    }

    /// 🧺️ For every funding from 1 to 64 units and a cut at every position: the batch reports exactly the sum of the units it ran,
    /// runs none after one that moved nothing, and repeated batches end at the same totals as single units.
    #[test]
    fn a_batch_sums_exactly_the_units_it_ran_and_never_repeats_without_progress() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/lifecycle-batch.json")).unwrap();
        for row in law["rows"].as_array().unwrap() {
            let script: Vec<_> = row["units"].as_array().unwrap().iter().map(step).collect();
            let (result, ran) = drive(&script, usize::MAX, usize::MAX, law["maximum"].as_u64().unwrap() as usize);
            assert_eq!(ran, row["ran"].as_u64().unwrap() as usize, "{}", row["name"]);
            assert_eq!(result, step(&row["result"]), "{}", row["name"]);
        }
        let script: Vec<_> = (0..200).map(|index| PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1 + index % 5, ..Default::default() })).collect();
        let total: usize = script.iter().map(|step| step.progress().unwrap().copied_items).sum();
        for funds in 1..=64 {
            for cut in 1..=64 {
                let mut rest = &script[..];
                let mut summed = 0;
                while !rest.is_empty() {
                    let (result, ran) = drive(rest, funds.min(rest.len()), cut, 64);
                    assert!(ran >= 1 && ran <= funds.min(cut).min(64), "funds {funds} cut {cut} ran {ran}");
                    assert_eq!(result.progress().unwrap().copied_items, rest[..ran].iter().map(|step| step.progress().unwrap().copied_items).sum::<usize>());
                    summed += result.progress().unwrap().copied_items;
                    rest = &rest[ran..];
                }
                assert_eq!(summed, total, "funds {funds} cut {cut}");
            }
        }
    }
}
"""
FIXTURE_TEXT = """{"maximum": 8, "rows": [
 {"name": "zero progress ends at once", "units": [{"step": "progress", "items": 0}, {"step": "progress", "items": 4}], "ran": 1, "result": {"step": "progress", "items": 0}},
 {"name": "zero progress after work ends with the sum", "units": [{"step": "progress", "items": 2}, {"step": "progress", "items": 0}, {"step": "progress", "items": 4}], "ran": 2, "result": {"step": "progress", "items": 2}},
 {"name": "completion carries the sum", "units": [{"step": "progress", "items": 2}, {"step": "complete", "items": 3}], "ran": 2, "result": {"step": "complete", "items": 5}},
 {"name": "blocked first stays blocked", "units": [{"step": "blocked"}], "ran": 1, "result": {"step": "blocked"}},
 {"name": "blocked after work reports the work", "units": [{"step": "progress", "items": 7}, {"step": "blocked"}], "ran": 2, "result": {"step": "progress", "items": 7}},
 {"name": "awaiting input after work reports the work", "units": [{"step": "progress", "items": 1}, {"step": "awaiting"}], "ran": 2, "result": {"step": "progress", "items": 1}},
 {"name": "the unit maximum bounds one turn", "units": [{"step": "progress", "items": 1}, {"step": "progress", "items": 1}, {"step": "progress", "items": 1}, {"step": "progress", "items": 1}, {"step": "progress", "items": 1}, {"step": "progress", "items": 1}, {"step": "progress", "items": 1}, {"step": "progress", "items": 1}, {"step": "progress", "items": 1}], "ran": 8, "result": {"step": "progress", "items": 8}}
]}
"""

PUMP_OLD_1 = """        let maintenance = (|| -> Result<PluginLifecycleStep, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
            let phase = instance.app.mounted_owner_maintenance_phase()?;"""
PUMP_NEW_1 = """        let funded=|cx:&mut semio_framework_job::StepContext<'_>|{let grant=cx.retained_grant();!cx.is_cancelled()&&!cx.should_yield()&&grant.maximum_items>0&&grant.maximum_depth>0};
        let maintenance = semio_plugin_ownership::bounded_ownership::batch_lifecycle_units(cx, MAINTENANCE_UNITS_PER_TURN, funded, |cx| -> Result<PluginLifecycleStep, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
            let phase = instance.app.mounted_owner_maintenance_phase()?;"""
PUMP_OLD_2 = """            if instance.app.take_mounted_pending_effects_retry(instance_id) { cell.pending_effects.retain(); }
            Ok(step)
        })();"""
PUMP_NEW_2 = """            if instance.app.take_mounted_pending_effects_retry(instance_id) { cell.pending_effects.retain(); }
            Ok(step)
        });"""
PUMP_OLD_3 = """impl<PA: PluginApp> semio_plugin_job::reserved_job_outcomes::CleanupJob for RuntimeLiveCleanupJob<PA> {"""
PUMP_NEW_3 = """/// 🧺️ The most maintenance units one job-session turn runs before it publishes their summed checkpoint.
const MAINTENANCE_UNITS_PER_TURN: usize = 64;
""" + PUMP_OLD_3

EDITS = {OWNERSHIP: [(HELPER_OLD, HELPER_NEW)], PUMP: [(PUMP_OLD_1, PUMP_NEW_1), (PUMP_OLD_2, PUMP_NEW_2), (PUMP_OLD_3, PUMP_NEW_3)]}

def read(path):
    return open(os.path.join(BASE, path), encoding="utf-8").read()

def version():
    present = [new in read(path) for path, edits in EDITS.items() for _, new in edits]
    return "v1" if all(present) else "none" if not any(present) else "mixed"

if CHECK:
    print("version", version(), TARGET)
    sys.exit(0)
planned = {}
for path, edits in EDITS.items():
    text = read(path)
    for old, new in edits:
        if new in text:
            continue
        if text.count(old) != 1:
            sys.exit(f"anchor {text.count(old)}x in {path}: {old[:90]!r}")
        text = text.replace(old, new)
    if path == OWNERSHIP and LAW_MARK not in text:
        text = text.rstrip("\n") + "\n" + LAW
    planned[path] = text
planned[FIXTURE] = FIXTURE_TEXT
for path, text in planned.items():
    full = os.path.join(BASE, path)
    os.makedirs(os.path.dirname(full), exist_ok=True)
    if not os.path.exists(full) or read(path) != text:
        open(full, "w", encoding="utf-8").write(text)
        print("changed", path)
print("ok", TARGET, "version", version())
