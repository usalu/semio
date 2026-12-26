#!/usr/bin/env python3
"""🏭️ The bounded preview law once more under the production turn grant: the preview finishes with the right result.

Usage: production-preview-law.py --root <tree> [--check]
"""
import argparse
import pathlib

LAW = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/↩️retraction-and-bounded-history-read-laws/🦀️.rs"
TEST = """
/// 🏭️ The preview of the neutral law under the fixture's production turn grant finishes with the right result. The bounds that do not depend on the grant still apply: no digest scan, the head untouched, planning and prefix operations yielding apart. The small cleanup grant of the other form (one item, 4,096 released bytes) is that form's subject and is not judged here. A step may poll its deadline twice and no more: the derived operation polls, then lends the same deadline to the preparation task, which polls again for the same one action.
#[semio_framework_async_macros::async_test]
async fn bounded_history_read_cursors_obey_the_neutral_law_under_the_production_grant() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🧫️supersede-replay/🔣️.json")).unwrap();
    let law = &corpus["boundedHistoryRead"];
    let axis = |name: &str| usize::try_from(corpus["productionHydrationGrant"][name].as_u64().unwrap()).unwrap();
    let grant = RetainedCloneGrant { maximum_items: axis("items"), maximum_copy_bytes: axis("copyBytes"), maximum_capacity_bytes: axis("capacityBytes"), maximum_release_bytes: axis("releaseBytes"), maximum_depth: axis("depth") };
    let mut store = demo_store("bounded-history-read-production", Some(law["initial"]["n"].as_i64().unwrap() as i32)).await;
    for edit in law["edits"].as_array().unwrap() {
        apply(&mut store, edit.as_array().unwrap().iter().map(|op| DemoMutation::from_value(op.clone().into()).unwrap()).collect()).await;
    }
    let ids = store.mutation_ops().unwrap();
    let id_of = |position: &serde_json::Value| ids.iter().find(|op| op.position == position["edit"].as_u64().unwrap() as usize && op.op_index == position["op"].as_u64().unwrap() as u32).unwrap().mutation_id.clone();
    let accepted: protocol::HistoryInputDrafts = law["accepted"].as_array().unwrap().iter().map(|input| (id_of(input), draft(Some(DemoMutation::from_value(input["replacement"].clone().into()).unwrap())))).collect();
    let head = store.snapshot_ref().n;
    hot_path_census::take();
    let mut preview = Some(store.begin_derived_history_preview(id_of(&law["target"]), accepted).unwrap());
    let mut receiving = semio_os_store_testing_prelude::FixtureStoreReceiving::new(grant);
    let mut pending_steps = 0;
    let (mut highest, mut highest_at, mut over) = (0usize, String::new(), 0usize);
    loop {
        let mut work = 0;
        let phase = preview.as_ref().map(|p| format!("cursor={} operation={} plan={} derived={} source={} input={} issuer={} displaced={} closing={} adopted={} replacing={}", p.cursor, p.operation, p.plan.is_some(), p.derived_operation.is_some(), p.history_source.is_some(), p.history_input.is_some(), p.history_issuer.is_some(), p.displaced_operation.is_some(), p.operation_close.is_some(), p.operation_adopted, p.replacement.operation.is_some())).unwrap_or_default();
        let step = receiving.receive_with_work(|control| store.step_derived_history_preview(preview.as_mut().unwrap(), grant, control, 64, &mut || { work += 1; false })).unwrap();
        over += usize::from(work > 1);
        if work > highest {
            (highest, highest_at) = (work, format!("step {pending_steps}: {phase}"));
        }
        assert_eq!(hot_path_census::take().digested, 0);
        assert_eq!(store.snapshot_ref().n, head);
        if matches!(step, ReplayStep::Finished(_)) {
            break;
        }
        pending_steps += 1;
        assert!(pending_steps < 100_000, "the preview made no progress in {pending_steps} steps; last step {step:?}");
    }
    assert!(pending_steps > 2, "planning and same-edit prefix operations yield separately");
    let before = store.finish_derived_history_preview(&mut preview).unwrap();
    assert_eq!(before.snapshot().n, Some(law["expected"]["before"].as_i64().unwrap() as i32));
    let replacement = DemoMutation::from_value(law["replacement"].clone().into()).unwrap();
    let (next, _) = store.derive_reference_history_snapshot(&before, &replacement).unwrap();
    assert_eq!(next.as_ref().unwrap().snapshot().n, Some(law["expected"]["preview"].as_i64().unwrap() as i32));
    assert_eq!(store.snapshot_ref().n, head);
    assert!(highest <= usize::try_from(law["maximumPollsPerNestedStep"].as_u64().unwrap()).unwrap(), "{over} of {pending_steps} steps polled the deadline more often than a nested step may, at most {highest} at {highest_at}");
    std::mem::forget(next);
    std::mem::forget(before);
    std::mem::forget(preview);
    std::mem::forget(receiving);
    std::mem::forget(store);
}
"""

CORPUS = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧫️fixtures/🧫️supersede-replay/🔣️.json"
ROW = '"boundedHistoryRead": {'

parser = argparse.ArgumentParser()
parser.add_argument("--root", required=True)
parser.add_argument("--check", action="store_true")
arguments = parser.parse_args()
path = pathlib.Path(arguments.root) / LAW
text = path.read_text()
if "obey_the_neutral_law_under_the_production_grant" not in text:
    text += TEST
corpus = pathlib.Path(arguments.root) / CORPUS
data = corpus.read_text()
if "maximumPollsPerNestedStep" not in data:
    assert data.count(ROW) == 1
    data = data.replace(ROW, ROW + '\n    "maximumPollsPerNestedStep": 2,')
if not arguments.check:
    path.write_text(text)
    corpus.write_text(data)
print("checked" if arguments.check else "applied")
