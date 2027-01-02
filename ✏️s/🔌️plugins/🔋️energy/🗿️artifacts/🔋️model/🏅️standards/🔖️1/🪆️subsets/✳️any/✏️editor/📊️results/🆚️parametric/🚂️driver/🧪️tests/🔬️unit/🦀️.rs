use super::*;
use crate::report::COMPARED;
use crate::session::run_queue::VariantTag;
use serde_json::Value;

fn law() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("driver fixture")
}

fn seen(value: &Value) -> Option<Sighting<Comparable>> {
    value.is_object().then(|| Sighting {
        run: value["run"].as_u64().expect("run"),
        tag: value["tag"].as_array().map(|tag| VariantTag { queue: tag[0].as_u64().expect("queue"), round: tag[1].as_u64().expect("round") as u32, entry: tag[2].as_u64().expect("entry") as u32 }),
        state: match value["state"].as_str().expect("state") {
            "running" => ToolRunState::Running,
            "complete" => ToolRunState::Complete,
            "finalized" => ToolRunState::Finalized,
            "faulted" => ToolRunState::Faulted,
            "aborted" => ToolRunState::Aborted,
            other => panic!("unknown fixture state {other}"),
        },
        completed: value["completed"].as_u64().expect("completed"),
        total: value["total"].as_u64(),
        outcome: value["outcome"].as_array().map(|figures| Comparable { values: std::array::from_fn::<f64, COMPARED, _>(|index| figures[index].as_f64().expect("figure")), basis: None }),
    })
}

fn turn(turn: Turn) -> Value {
    serde_json::json!({ "start": turn.start, "abort": turn.abort, "dismiss": turn.dismiss, "again": turn.again })
}

#[test]
fn every_verb_leaves_the_fixture_journal_and_asks_the_host_for_the_fixture_effects() {
    let law = law();
    for script in law["scripts"].as_array().expect("scripts") {
        let mut driver = Driver::new(law["journal"].as_str().expect("journal")).unwrap();
        for (step, expected) in script["steps"].as_array().expect("steps").iter().zip(script["expected"].as_array().expect("expected")) {
            let seen = seen(&step["seen"]);
            let revision = [step["revision"].as_u64().unwrap_or(1) as u8; 32];
            let answer = match step["op"].as_str().expect("op") {
                "advance" => turn(driver.advance(seen.as_ref(), revision, step["held"].as_bool().expect("held"), step["resume"].as_bool().expect("resume")).unwrap()),
                "cancel" => driver.cancel(step["entry"].as_u64().map(|entry| entry as usize), seen.as_ref()).map_or_else(|_| serde_json::json!({ "refused": "settled" }), turn),
                "continue" => serde_json::json!({ "refused": driver.continue_with(revision).is_err() }),
                "discard" => serde_json::json!({ "refused": driver.discard().is_err() }),
                other => panic!("unknown fixture op {other}"),
            };
            let mut expected = expected.clone();
            assert_eq!(driver.journal(), expected.as_object_mut().expect("answer").remove("journal").expect("journal").as_str().expect("text"), "{}", script["name"]);
            assert_eq!(answer, expected, "{}", script["name"]);
            assert_eq!(&journal::read_checked(driver.journal()).unwrap(), driver.queue(), "the journal alone rebuilds the queue: {}", script["name"]);
        }
    }
}

#[test]
fn journal_admission_is_bounded_and_atomic() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/journal-capacity.json")).unwrap();
    let maximum = fixture["maximumBytes"].as_u64().unwrap() as usize;
    assert_eq!(maximum, journal::JOURNAL_BYTES);
    for case in fixture["cases"].as_array().unwrap() {
        let source = fixture["filler"].as_str().unwrap().repeat(case["fillerBytes"].as_u64().unwrap() as usize);
        let answer = journal::append(&source, &[QueueEvent::Requested { index: 0 }]);
        assert_eq!(answer.is_ok(), case["accepted"].as_bool().unwrap());
        if let Ok(candidate) = answer { assert_eq!(candidate.len(), maximum); }
    }
    assert!(matches!(Driver::new(&"z".repeat(maximum + 1)), Err(JournalReadRefusal::Capacity)));
}

#[test]
fn full_journal_refuses_a_whole_completion_batch_without_losing_progress() {
    let mut initial = Driver::new("").unwrap();
    initial.take(initial.queue().start(vec![Vec::new()], [7; 32]).unwrap()).unwrap();
    let remaining = journal::JOURNAL_BYTES - initial.journal().len();
    let source = format!("{}{}", initial.journal(), "|u~0".repeat((remaining - 10) / 4));
    let mut driver = Driver::new(&source).unwrap();
    let before = driver.queue().clone();
    let bound = QueueEvent::Bound { index: 0, run: 13 };
    assert!(journal::append(&source, &[bound.clone()]).is_ok());
    let outcome = Comparable { values: [f64::MAX; COMPARED], basis: None };
    assert_eq!(driver.take(vec![bound, QueueEvent::Completed { index: 0, outcome }]), Err(JournalReadRefusal::Capacity));
    assert_eq!(driver.journal(), source);
    assert_eq!(driver.queue(), &before);
    assert_eq!(&journal::read_checked(driver.journal()).unwrap(), driver.queue());
}

#[test]
fn driver_retains_currency_and_explicit_free_rate_on_fold_and_reopen() {
    let mut driver = Driver::new("").unwrap();
    let basis = crate::report::cost_basis::CostBasis::new("CHF", [Some(0.25), Some(0.0), None, None, None, None, None, None]).unwrap();
    driver.take(vec![
        QueueEvent::Queued { plan: vec![Vec::new()], base_revision: [7; 32], queue: 1 },
        QueueEvent::Requested { index: 0 },
        QueueEvent::Bound { index: 0, run: 13 },
        QueueEvent::Completed { index: 0, outcome: Comparable { values: [1.0; COMPARED], basis: Some(basis) } },
        QueueEvent::Ended { end: crate::session::run_queue::QueueEnd::Finished },
    ]).unwrap();
    assert_eq!(&journal::read_checked(driver.journal()).unwrap(), driver.queue());
    let Some(crate::session::run_queue::RunStatus::Done(outcome)) = driver.queue().runs().first() else { panic!("completed run") };
    assert_eq!(outcome.basis, Some(basis));
    let reopened = Driver::new(driver.journal()).unwrap();
    let crate::session::run_queue::RunStatus::Done(outcome) = &reopened.queue().runs()[0] else { panic!("baseline done"); };
    let saved = outcome.basis.expect("authored currency and rates");
    assert_eq!(saved.currency(), "CHF");
    assert!(saved.rate_is_present(1) && !saved.rate_is_present(2));
    assert!(basis.compatible(&saved));
    let missing = crate::report::cost_basis::CostBasis::new("CHF", [Some(0.25), None, None, None, None, None, None, None]).unwrap();
    assert!(!missing.compatible(&saved));
}

#[test]
fn a_duplicate_sighting_never_replaces_the_bound_run_or_contributes_an_outcome() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/bound-identity.json")).unwrap();
    let revision = [1; 32];
    let bound = fixture["bound"].as_u64().unwrap();
    let initial = Sighting {
        run: bound,
        tag: Some(VariantTag {
            queue: fixture["queue"].as_u64().unwrap(),
            round: fixture["round"].as_u64().unwrap() as u32,
            entry: fixture["entry"].as_u64().unwrap() as u32,
        }),
        state: ToolRunState::Running,
        completed: 1,
        total: Some(4),
        outcome: None,
    };
    for case in fixture["cases"].as_array().unwrap() {
        let mut driver = Driver::new("").unwrap();
        let start = driver.queue().start(vec![Vec::new()], revision).unwrap();
        driver.take(start).unwrap();
        driver.advance(Some(&initial), revision, true, false).unwrap();
        assert_eq!(driver.queue().running(), Some(bound));
        let before = driver.journal().to_string();
        let observed = seen(&case["seen"]).unwrap();
        let turn = driver.advance(Some(&observed), revision, true, case["resume"].as_bool().unwrap()).unwrap();
        assert_eq!(driver.queue().running(), Some(bound), "{}", case["name"]);
        assert_eq!(driver.journal() != before, case["changed"].as_bool().unwrap());
        assert_eq!(turn.abort, case["abort"].as_u64());
        assert_eq!(turn.dismiss, case["dismiss"].as_u64());
        assert!(turn.again && !turn.start);
    }
}


#[test]
fn actions_require_a_canonical_journal_and_publish_the_whole_valid_batch() {
    use JournalReadRefusal::{Malformed, Sequence};
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/journal-authority.json")).unwrap();
    let header = format!("q~{}~1~", "01".repeat(32));
    let request = format!("{header}|r~0");
    let binding = format!("{request}|b~0~13");
    for row in fixture["cases"].as_array().unwrap() {
        let source = match row["journal"].as_str().unwrap() {
            "" => String::new(),
            "header" => header.clone(),
            "request" => request.clone(),
            "binding" => binding.clone(),
            "dispatchedTwice" => format!("{request}|d~0~2"),
            "damage" => format!("{request}|damaged"),
            "unboundProgress" => format!("{request}|a~0~1~2"),
            other => panic!("unknown journal {other}"),
        };
        let expected = match row["error"].as_str() {
            None => Ok(()),
            Some("Malformed") => Err(Malformed),
            Some("Sequence") => Err(Sequence),
            Some(other) => panic!("unknown refusal {other}"),
        };
        match (Driver::new(&source), row["transition"].as_str()) {
            (opened, None) => assert_eq!(opened.map(|_| ()), expected, "{}", row["name"]),
            (Ok(mut driver), Some(action)) => {
                let binding = QueueEvent::Bound { index: 0, run: 13 };
                let progress = |index| QueueEvent::Advanced { index, completed: 1, total: Some(2) };
                let events = match action {
                    "bind" => vec![binding],
                    "progress" => vec![progress(0)],
                    "regressAttempt" => vec![QueueEvent::Dispatched { index: 0, attempt: 1 }],
                    "mismatchedProgress" => vec![binding, progress(1)],
                    "invalidOutcome" => vec![QueueEvent::Completed { index: 0, outcome: Comparable { values: [f64::INFINITY; COMPARED], basis: None } }],
                    other => panic!("unknown action {other}"),
                };
                let queue = driver.queue().clone();
                assert_eq!(driver.take(events), expected, "{}", row["name"]);
                if expected.is_err() {
                    assert_eq!(driver.journal(), source);
                    assert_eq!(driver.queue(), &queue);
                } else {
                    assert_ne!(driver.journal(), source);
                    assert_eq!(&journal::read_checked(driver.journal()).unwrap(), driver.queue());
                }
            }
            (Err(error), Some(action)) => panic!("cannot check {action}: {error:?}"),
        }
    }
}

#[test]
fn a_replacement_header_cannot_erase_an_active_queue_or_reuse_its_id() {
    let mut driver = Driver::new("").unwrap();
    let start = driver.queue().start(vec![Vec::new()], [1; 32]).unwrap();
    driver.take(start.clone()).unwrap();
    let retained = driver.journal().to_string();
    assert_eq!(driver.take(start.clone()), Err(JournalReadRefusal::Sequence));
    assert_eq!(driver.take(vec![QueueEvent::Discarded { queue: 1 }]), Err(JournalReadRefusal::Sequence));
    assert_eq!(driver.journal(), retained);
    driver.take(driver.queue().cancel()).unwrap();
    assert_eq!(driver.take(start), Err(JournalReadRefusal::Sequence));
    driver.take(driver.queue().start(vec![Vec::new()], [2; 32]).unwrap()).unwrap();
    assert_eq!(driver.queue().id(), 2);
}
