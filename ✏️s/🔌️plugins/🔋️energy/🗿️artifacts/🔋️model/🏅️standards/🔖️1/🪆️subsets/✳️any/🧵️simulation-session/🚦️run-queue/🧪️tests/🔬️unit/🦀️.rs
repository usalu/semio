use super::*;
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
    let plan = vec![Vec::new(); law["runs"].as_u64().expect("runs") as usize];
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
