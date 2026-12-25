//! 🧮️ A history fold quoted exactly as the hydration quotes it finishes with no slack, and batching its retained items changes only its turn count.

use semio_os_spr::{HistoryEdit, HistoryFoldJobStep, HistoryLog, HistoryShape, OpPayload};
use std::sync::Arc;

fn log(edits: usize) -> HistoryLog {
    let mut log = HistoryLog::default();
    log.doc_id = "doc-1".into();
    log.schema = "org.semio.demo.v1".into();
    for index in 0..edits {
        log.edits.push(HistoryEdit { line: None, id: format!("edit-{index}"), actor: Some("alice".into()), started_at: "2024-01-15T10:30:00Z".into(), finished_at: None, verb: None, ops: vec![OpPayload { text: Some("set foo=1".into()), binary: None }].into(), inverse: Default::default(), meta: None, lane: None });
    }
    log
}

struct Folded {
    turns: u64,
    output: String,
}

/// 🧮️ Drives one fold job with `items` retained items per step; a fold that stalls with finished work but no output fails on its idle run.
fn fold(fixture: &serde_json::Value, edits: usize, body: usize, items: usize, label: &str) -> Folded {
    let limit = |key: &str| fixture[key].as_u64().unwrap();
    let mut job = HistoryLog::fold_job(Arc::new(log(edits)), HistoryShape::Document);
    let (mut idle, mut turns) = (0, 0);
    for turn in 0..limit("maximumTurns") {
        turns = turn + 1;
        assert!(job.original_step_items() <= items.max(1), "{label} body {body} turn {turn}: a step needs more retained items at once than the quote grants");
        let grant = job.batched_step_grant(items, body).unwrap();
        match job.step(grant, body, &mut || false).unwrap() {
            HistoryFoldJobStep::Pending { progress, .. } => {
                idle = if progress == Default::default() { idle + 1 } else { 0 };
                if idle > limit("maximumIdleTurns") { let text = format!("{label} body {body} turn {turn}: {idle} silent turns, completed={} output_ready={} rejection_ready={} grant={grant:?}", job.completed(), job.original_output_ready(), job.original_rejection_ready()); std::mem::forget(job); panic!("{text}"); }
            }
            HistoryFoldJobStep::Ready { value, .. } => {
                assert!(job.completed() >= 1, "{label} body {body}: no fold work was counted");
                return Folded { turns, output: format!("{value:?}") };
            }
            HistoryFoldJobStep::Rejected { .. } => panic!("{label} body {body}: {:?}", job.rejection()),
        }
    }
    let completed = job.completed();
    std::mem::forget(job);
    panic!("{label} body {body}: never produced its output after {completed} completed units")
}

/// 🧮️ The reference path (one retained item per step) finishes every fixture log at every page size and hands over its output.
#[test]
fn an_exactly_quoted_fold_finishes_and_hands_over_its_output() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixtures/original-quote-fold.json")).unwrap();
    for case in fixture["logs"].as_array().unwrap() {
        for body in fixture["bodies"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let folded = fold(&fixture, case["edits"].as_u64().unwrap() as usize, body.as_u64().unwrap() as usize, fixture["referenceItems"].as_u64().unwrap() as usize, name);
            assert!(folded.turns >= 1 && !folded.output.is_empty(), "{name}");
        }
    }
}

/// 🚀️ Batching retained items per receiving step yields the identical fold in at least an order of magnitude fewer turns, for every log and page size.
#[test]
fn a_batched_fold_equals_the_one_item_fold_in_far_fewer_turns() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixtures/original-quote-fold.json")).unwrap();
    let minimum = fixture["minimumReduction"].as_u64().unwrap();
    for case in fixture["logs"].as_array().unwrap() {
        for body in fixture["bodies"].as_array().unwrap() {
            let (name, edits, body) = (case["name"].as_str().unwrap(), case["edits"].as_u64().unwrap() as usize, body.as_u64().unwrap() as usize);
            let reference = fold(&fixture, edits, body, fixture["referenceItems"].as_u64().unwrap() as usize, name);
            assert!(reference.output.contains(&format!("edit-{}", edits.saturating_sub(1))) || edits == 0, "{name} body {body}: the reference output does not carry its edits");
            for items in fixture["batchItems"].as_array().unwrap() {
                let items = items.as_u64().unwrap() as usize;
                let batched = fold(&fixture, edits, body, items, name);
                assert_eq!(batched.output, reference.output, "{name} body {body} items {items}: the batched fold differs from the one-item fold");
                assert!(batched.turns * minimum <= reference.turns, "{name} body {body} items {items}: {} turns against {} one-item turns is not {minimum}x fewer", batched.turns, reference.turns);
            }
        }
    }
}
