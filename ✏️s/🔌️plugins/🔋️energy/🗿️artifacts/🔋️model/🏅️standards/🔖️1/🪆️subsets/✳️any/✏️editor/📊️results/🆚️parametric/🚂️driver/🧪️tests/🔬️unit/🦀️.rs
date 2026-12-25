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
        outcome: value["outcome"].as_array().map(|figures| Comparable { values: std::array::from_fn::<f64, COMPARED, _>(|index| figures[index].as_f64().expect("figure")) }),
    })
}

fn turn(turn: Turn) -> Value {
    serde_json::json!({ "start": turn.start, "abort": turn.abort, "dismiss": turn.dismiss, "again": turn.again })
}

#[test]
fn every_verb_leaves_the_fixture_journal_and_asks_the_host_for_the_fixture_effects() {
    let law = law();
    for script in law["scripts"].as_array().expect("scripts") {
        let mut driver = Driver::new(law["journal"].as_str().expect("journal"));
        for (step, expected) in script["steps"].as_array().expect("steps").iter().zip(script["expected"].as_array().expect("expected")) {
            let seen = seen(&step["seen"]);
            let revision = [step["revision"].as_u64().unwrap_or(1) as u8; 32];
            let answer = match step["op"].as_str().expect("op") {
                "advance" => turn(driver.advance(seen.as_ref(), revision, step["held"].as_bool().expect("held"), step["resume"].as_bool().expect("resume"))),
                "cancel" => driver.cancel(step["entry"].as_u64().map(|entry| entry as usize), seen.as_ref()).map_or_else(|_| serde_json::json!({ "refused": "settled" }), turn),
                "continue" => serde_json::json!({ "refused": driver.continue_with(revision).is_err() }),
                "discard" => serde_json::json!({ "refused": driver.discard().is_err() }),
                other => panic!("unknown fixture op {other}"),
            };
            let mut expected = expected.clone();
            assert_eq!(driver.journal(), expected.as_object_mut().expect("answer").remove("journal").expect("journal").as_str().expect("text"), "{}", script["name"]);
            assert_eq!(answer, expected, "{}", script["name"]);
            assert_eq!(&journal::read(driver.journal()), driver.queue(), "the journal alone rebuilds the queue: {}", script["name"]);
        }
    }
}
