use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;
use semio_os_flow::neural::{channel_output, Atom, ColdRetire, Dictionary, Value};
use std::collections::BTreeSet;

fn stock() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 256 }
}

#[test]
fn original_text_candidates_and_cancellation_follow_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️cases.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut channels = EvalChannels::default();
        for (index, output) in case["outputs"].as_array().unwrap().iter().enumerate() {
            let drawing = Dictionary::with_schema(output["schema"].as_str().unwrap())
                .insert("kind", Value::Atom(Atom::String(output["kind"].as_str().unwrap().into())))
                .insert("handle", Value::Atom(Atom::String(output["handle"].as_str().unwrap().into())));
            channels.outputs.insert(format!("node-{index:04}"), channel_output("drawing", drawing));
        }
        let mut scan = TextEvaluationScan::default();
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), stock(), || Some(1), u64::MAX, 1 << 30);
        caller.renew_each_turn(1024, u64::MAX);
        let mut found = BTreeSet::new();
        let existing: BTreeSet<_> = case["existing"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
        let cancelled = case["cancelBeforePublish"].as_bool().unwrap();
        let mut complete = false;
        for _ in 0..100_000 {
            match caller.bare_turn(stock(), |cx| scan.step(&channels, cx)) {
                Ok(TextEvaluationTurn::Progress) => {},
                Ok(TextEvaluationTurn::Handle(handle)) => {
                    let handle = std::str::from_utf8(&handle).unwrap().to_owned();
                    if !existing.contains(&handle) { found.insert(handle); }
                    if cancelled {
                        caller.cancel().cancel_now();
                        assert!(caller.bare_turn(stock(), |cx| scan.step(&channels, cx)).is_err());
                        break;
                    }
                }
                Ok(TextEvaluationTurn::Complete) => { complete = true; break; },
                Err(error) => panic!("original Text candidate scan failed: {error:?}"),
            }
        }
        if cancelled {
            assert!(!complete);
            assert!(!found.is_empty());
            assert!(case["published"].as_array().unwrap().is_empty());
        } else {
            assert!(complete);
            let expected: BTreeSet<_> = case["expected"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
            assert_eq!(found, expected);
        }
        caller.retire(stock());
        channels.retire_cold();
    }
}
