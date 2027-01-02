use super::*;
use crate::variation::Parameter;
use serde_json::Value;

fn law() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("queue fixture")
}

fn state(name: &str) -> ToolRunState {
    match name {
        "running" => ToolRunState::Running,
        "paused" => ToolRunState::Paused,
        "complete" => ToolRunState::Complete,
        "finalized" => ToolRunState::Finalized,
        "faulted" => ToolRunState::Faulted,
        "aborted" => ToolRunState::Aborted,
        other => panic!("unknown fixture state {other}"),
    }
}

fn revision(value: u64) -> [u8; 32] {
    [value as u8; 32]
}

fn tag(value: &Value) -> Option<VariantTag> {
    value.as_array().map(|tag| VariantTag { queue: tag[0].as_u64().expect("queue"), round: tag[1].as_u64().expect("round") as u32, entry: tag[2].as_u64().expect("entry") as u32 })
}

fn fold(queue: &mut RunQueue<u64>, events: Vec<QueueEvent<u64>>) {
    events.into_iter().for_each(|event| queue.apply(event));
}

fn command(queue: &mut RunQueue<u64>, verb: &str) {
    let (verb, value) = verb.split_once(':').unwrap_or((verb, "0"));
    let value: u64 = value.parse().expect("value");
    let events = match verb {
        "cancel" => queue.cancel(),
        "skip" => queue.skip(value as usize),
        "supersede" => queue.supersede(revision(value)),
        "continue" => queue.continue_with(revision(value)).unwrap_or_default(),
        "discard" => queue.discard().unwrap_or_default(),
        "resume" => queue.resume(Some(value).filter(|run| *run > 0)),
        "beat" => queue.beat(value as u32),
        other => panic!("unknown fixture verb {other}"),
    };
    fold(queue, events);
}

fn view(queue: &RunQueue<u64>) -> Value {
    let status: Vec<&str> = queue
        .runs()
        .iter()
        .map(|run| match run {
            RunStatus::Waiting => "waiting",
            RunStatus::Requested => "requested",
            RunStatus::Running { .. } => "running",
            RunStatus::Done(_) => "done",
            RunStatus::Failed(RunFailure::Faulted) => "faulted",
            RunStatus::Failed(RunFailure::Unreadable) => "unreadable",
            RunStatus::Failed(RunFailure::Unstarted) => "unstarted",
            RunStatus::Cancelled => "cancelled",
        })
        .collect();
    let stale: Vec<usize> = (0..status.len()).filter(|index| queue.stale(*index)).collect();
    serde_json::json!({ "status": status, "stale": stale, "end": queue.end().map(QueueEnd::code), "requested": queue.requested(), "running": queue.running() })
}

#[test]
fn every_scripted_step_folds_to_the_fixture_state() {
    let law = law();
    let count = law["runs"].as_u64().expect("runs");
    let plan = std::iter::once(Vec::new()).chain((1..count).map(|value| vec![Setting {
        parameter: crate::variation::Parameter::NorthAxis, target: None, value: value as f64,
    }])).collect::<Vec<_>>();
    for script in law["scripts"].as_array().expect("scripts") {
        let mut queue = RunQueue::<u64>::default();
        let events = queue.start(plan.clone(), revision(law["baseRevision"].as_u64().expect("base"))).expect("an idle queue starts");
        fold(&mut queue, events);
        for (step, expected) in script["steps"].as_array().expect("steps").iter().zip(script["expected"].as_array().expect("expected")) {
            if let Some(verb) = step.as_str() {
                command(&mut queue, verb);
            } else {
                let events = queue.observe(&Sighting {
                    run: step["run"].as_u64().expect("run"),
                    tag: tag(&step["tag"]),
                    state: state(step["state"].as_str().expect("state")),
                    completed: step["completed"].as_u64().expect("completed"),
                    total: step["total"].as_u64(),
                    outcome: step["outcome"].as_u64(),
                });
                fold(&mut queue, events);
            }
            let mut actual = view(&queue);
            let share = queue.progress().2;
            assert!((share - expected["share"].as_f64().expect("share")).abs() < 1e-12, "{}: share {share}", script["name"]);
            actual["share"] = expected["share"].clone();
            assert_eq!(&actual, expected, "{}", script["name"]);
        }
    }
}

#[test]
fn a_queue_refuses_a_second_start_and_every_queue_has_its_own_tags() {
    let mut queue = RunQueue::<u64>::default();
    assert_eq!(queue.start(Vec::new(), revision(1)), Err(QueueRefusal::Empty));
    assert!(queue.cancel().is_empty() && queue.ticket().is_none());
    let events = queue.start(vec![Vec::new()], revision(1)).expect("start");
    fold(&mut queue, events);
    assert_eq!(queue.start(vec![Vec::new()], revision(1)), Err(QueueRefusal::Busy));
    assert_eq!(queue.discard(), Err(QueueRefusal::Busy));
    let first = queue.ticket().expect("a ticket").0;
    let events = queue.cancel();
    fold(&mut queue, events);
    let events = queue.discard().expect("an ended queue is discarded");
    fold(&mut queue, events);
    let events = queue.start(vec![Vec::new()], revision(2)).expect("start");
    fold(&mut queue, events);
    assert_ne!(queue.ticket().expect("a ticket").0, first);
}

#[test]
fn exhausted_identity_refuses_without_mutating_the_queue() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/identity-boundary.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let previous = case["previous"].as_str().unwrap().parse::<u64>().unwrap();
        let mut queue = RunQueue::<u64>::default();
        queue.apply(QueueEvent::Discarded { queue: previous });
        let before = queue.clone();
        let result = queue.start(vec![Vec::new()], revision(1));
        match case["next"].as_str() {
            Some(next) => {
                let events = result.unwrap();
                assert!(matches!(events.first(), Some(QueueEvent::Queued { queue, .. }) if *queue == next.parse::<u64>().unwrap()));
            }
            None => assert_eq!(result, Err(QueueRefusal::IdentityExhausted)),
        }
        assert_eq!(queue, before);
    }
}

fn fixture_settings(count: usize) -> Vec<Setting> {
    [Parameter::NorthAxis, Parameter::LightingPower, Parameter::InfiltrationRate, Parameter::EquipmentPower]
        .into_iter().take(count).map(|parameter| Setting { parameter, target: None, value: 1.0 }).collect()
}

#[test]
fn round_and_plan_admission_preserve_queue_on_refusal() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/admission-boundary.json")).unwrap();
    for case in fixture["rounds"].as_array().unwrap() {
        let mut queue = RunQueue::<u64>::default();
        let events = queue.start(vec![Vec::new()], revision(1)).unwrap();
        fold(&mut queue, events);
        queue.apply(QueueEvent::Ended { end: QueueEnd::Superseded });
        queue.round = case["before"].as_u64().unwrap() as u32;
        let before = queue.clone();
        let result = queue.continue_with(revision(2));
        if let Some(after) = case["after"].as_u64() {
            fold(&mut queue, result.unwrap());
            assert_eq!(queue.round, after as u32);
            assert_eq!(queue.ticket().unwrap().0.round, after as u32);
        } else {
            assert_eq!(result, Err(QueueRefusal::RoundExhausted));
            assert_eq!(queue, before);
            queue.apply(QueueEvent::Continued { base_revision: revision(2) });
            assert_eq!(queue, before);
        }
    }
    for case in fixture["plans"].as_array().unwrap() {
        let count = case["runs"].as_u64().unwrap() as usize;
        let axes = case["axes"].as_u64().unwrap() as usize;
        let mut plan = vec![fixture_settings(axes); count];
        if count > 1 { plan[0].clear(); }
        let mut queue = RunQueue::<u64>::default();
        let before = queue.clone();
        let result = queue.start(plan.clone(), revision(1));
        if case["admitted"].as_bool().unwrap() {
            let events = result.unwrap();
            assert!(matches!(events.first(), Some(QueueEvent::Queued { plan: actual, .. }) if actual == &plan));
        } else {
            assert_eq!(result, Err(QueueRefusal::PlanTooLarge));
            assert_eq!(queue, before);
            queue.apply(QueueEvent::Queued { plan, base_revision: revision(1), queue: 1 });
            assert_eq!(queue, before);
        }
    }
}

#[test]
fn persisted_binding_requires_the_current_requested_entry() {
    let fixture = law();
    let script = fixture["scripts"].as_array().unwrap().iter()
        .find(|script| script["name"] == "duplicateCurrentRunCannotRebind").unwrap();
    let first = script["steps"][0]["run"].as_u64().unwrap();
    let duplicate = script["steps"][1]["run"].as_u64().unwrap();
    let mut queue = RunQueue::<u64>::default();
    let initial = queue.start(vec![Vec::new()], revision(1)).unwrap();
    for event in initial {
        assert!(queue.can_replay(&event));
        queue.apply(event);
    }
    let bound = QueueEvent::Bound { index: 0, run: first };
    assert!(queue.can_replay(&bound));
    queue.apply(bound);
    let advance = QueueEvent::Advanced { index: 0, completed: 2, total: Some(4) };
    queue.apply(advance);
    let duplicate_binding = QueueEvent::Bound { index: 0, run: duplicate };
    assert!(!queue.can_replay(&duplicate_binding));
    queue.apply(duplicate_binding.clone());
    assert_eq!(queue.runs(), &[RunStatus::Running { run: first, completed: 2, total: Some(4) }]);
    assert!(queue.resume(Some(duplicate)).is_empty());
    let resumed = queue.resume(None);
    assert_eq!(resumed, vec![QueueEvent::Resumed { index: 0 }]);
    assert!(queue.can_replay(&resumed[0]));
    fold(&mut queue, resumed);
    assert!(queue.can_replay(&duplicate_binding));
    queue.apply(duplicate_binding);
    assert_eq!(queue.running(), Some(duplicate));
}

#[test]
fn start_and_replay_agree_on_exact_plan_shape() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/admission-boundary.json")).unwrap();
    for row in fixture["shapes"].as_array().unwrap() {
        let plan = row["rowSizes"].as_array().unwrap().iter()
            .map(|axes| fixture_settings(axes.as_u64().unwrap() as usize)).collect::<Vec<_>>();
        let mut queue = RunQueue::<u64>::default();
        let initial = queue.clone();
        let raw = QueueEvent::Queued { plan: plan.clone(), base_revision: revision(1), queue: 1 };
        let started = queue.start(plan, revision(1));
        match row["error"].as_str() {
            None => {
                for event in started.unwrap() {
                    assert!(queue.can_replay(&event), "{}", row["name"]);
                    queue.apply(event);
                }
                assert_eq!(queue.requested(), Some(0));
            }
            Some(refusal) => {
                let expected = match refusal {
                    "Empty" => QueueRefusal::Empty,
                    "InvalidPlan" => QueueRefusal::InvalidPlan,
                    other => panic!("unknown plan refusal {other}"),
                };
                assert_eq!(started, Err(expected), "{}", row["name"]);
                assert!(!queue.can_replay(&raw));
                queue.apply(raw);
                assert_eq!(queue, initial);
            }
        }
    }
}


#[test]
fn every_variant_must_have_safe_settings_before_the_baseline_can_start() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/admission-boundary.json")).unwrap();
    for row in fixture["variantSettings"].as_array().unwrap() {
        let settings = row["settings"].as_array().unwrap().iter().map(|setting| Setting {
            parameter: Parameter::from_id(setting["parameter"].as_str().unwrap()).unwrap(),
            target: setting["target"].as_u64().map(|id| crate::model::EntityId(u32::try_from(id).expect("fixture entity ID"))),
            value: setting["value"].as_f64().unwrap(),
        }).collect();
        let plan = vec![Vec::new(), fixture_settings(1), settings];
        let mut queue = RunQueue::<u64>::default();
        let initial = queue.clone();
        let raw = QueueEvent::Queued { plan: plan.clone(), base_revision: revision(1), queue: 1 };
        let request = queue.start(plan, revision(1));
        if row["admitted"].as_bool().unwrap() {
            assert!(request.is_ok() && queue.can_replay(&raw), "{}", row["name"]);
            queue.apply(raw);
            assert_eq!(queue.plan().len(), 3);
        } else {
            assert_eq!(request, Err(QueueRefusal::InvalidPlan), "{}", row["name"]);
            assert!(!queue.can_replay(&raw));
            queue.apply(raw);
            assert_eq!(queue, initial);
        }
    }
}
