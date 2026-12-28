//! 🧪️ The progress gate and the Escape target against the shared cases.
use super::*;

#[test]
fn repaints_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for run in fixture["runs"].as_array().unwrap() {
        let mut gate = ProgressGate::default();
        for offer in run["offers"].as_array().unwrap() {
            let shown = Shown { done: offer["done"].as_u64().unwrap(), total: offer["total"].as_u64(), stage: offer["stage"].as_str().unwrap(), cancelling: offer["cancelling"].as_bool().unwrap() };
            assert_eq!(gate.offer(offer["atUs"].as_u64().unwrap(), shown), offer["paint"].as_bool().unwrap(), "{} {offer}", run["name"]);
        }
        assert_eq!(gate.visible(), run["visible"].as_bool().unwrap(), "{}", run["name"]);
    }
}

#[test]
fn escape_targets_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["escape"].as_array().unwrap() {
        let targets: Vec<Target> = row["targets"].as_array().unwrap().iter().map(|target| Target { operation_id: target["operationId"].as_u64().unwrap(), window: target["window"].as_str().map(str::to_string), visible: target["visible"].as_bool().unwrap(), cancelling: target["cancelling"].as_bool().unwrap() }).collect();
        assert_eq!(escape_target(&targets, row["window"].as_str()), row["expected"].as_u64(), "{}", row["name"]);
    }
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

#[test]
fn previews_match_the_shared_cases() {
    for run in fixture()["previews"].as_array().unwrap() {
        let mut gate = ProgressGate::default();
        for offer in run["offers"].as_array().unwrap() {
            assert_eq!(gate.offer_preview(offer["atUs"].as_u64().unwrap(), offer["sequence"].as_u64().unwrap()), offer["paint"].as_bool().unwrap(), "{offer}");
        }
        assert!(gate.painted() && !gate.visible(), "{}", run["name"]);
    }
}

fn word(said: Option<(Announcement, String)>) -> Option<String> {
    said.map(|said| format!("{:?}", said.0).to_lowercase())
}

#[test]
fn announcements_match_the_shared_cases() {
    for run in fixture()["announcer"].as_array().unwrap() {
        let mut announcer = Announcer::default();
        for step in run["events"].as_array().unwrap() {
            let id = step["id"].as_str().unwrap().parse().unwrap();
            let said = match step["event"].as_str().unwrap() {
                "seen" => announcer.seen(step["atUs"].as_u64().unwrap(), id, "Divide", step["cancelling"].as_bool().unwrap()),
                "gone" => announcer.gone(id),
                _ => announcer.completed(id, step["failed"].as_bool().unwrap()),
            };
            assert_eq!(word(said).as_deref(), step["said"].as_str(), "{} {step}", run["name"]);
        }
    }
}

#[test]
fn announcement_sentences_match_the_shared_cases() {
    for row in fixture()["texts"].as_array().unwrap() {
        let said = match row["said"].as_str().unwrap() { "started" => Announcement::Started, "running" => Announcement::Running, "finished" => Announcement::Finished, "cancelled" => Announcement::Cancelled, _ => Announcement::Failed };
        for (german, locale) in [(false, "en"), (true, "de")] {
            assert_eq!(announcement_text(german, said, row["label"].as_str().unwrap()), row[locale].as_str().unwrap());
        }
    }
}

#[test]
fn the_escape_order_matches_the_shared_cases() {
    for row in fixture()["order"].as_array().unwrap() {
        let state = EscapeState { control: row["control"].as_bool().unwrap(), job: row["job"].as_bool().unwrap(), preview: row["preview"].as_bool().unwrap() };
        assert_eq!(format!("{:?}", escape_step(state)).to_lowercase(), row["expected"].as_str().unwrap(), "{}", row["name"]);
    }
}

#[test]
fn cancel_targets_match_the_shared_cases() {
    for row in fixture()["cancel"].as_array().unwrap() {
        let targets: Vec<&str> = row["operations"].as_array().unwrap().iter().filter(|each| cancellable(each["inputOnly"].as_bool().unwrap(), each["shown"].as_bool().unwrap())).map(|each| each["verb"].as_str().unwrap()).collect();
        assert_eq!(serde_json::json!(targets), row["targets"], "{}", row["name"]);
    }
}
