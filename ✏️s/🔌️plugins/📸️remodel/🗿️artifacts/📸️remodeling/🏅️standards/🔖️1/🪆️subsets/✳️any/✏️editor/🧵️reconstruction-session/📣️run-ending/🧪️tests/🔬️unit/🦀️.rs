use super::*;
use semio_ui_locale::{AppLabels, Locale, Terminology};

#[test]
fn a_faulted_run_is_refused_for_what_its_photos_show() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("run ending vector");
    for case in fixture["refusals"].as_array().expect("refusals") {
        let reason = ReconstructionRunReason::ALL.into_iter().find(|reason| Some(reason.id()) == case["reason"].as_str());
        let facts = case["facts"].as_object().map(|facts| {
            let count = |key: &str| facts.get(key).and_then(serde_json::Value::as_u64).unwrap_or(0) as u32;
            CaptureFacts { accepted: count("accepted"), blurred: count("blurred"), featured: count("featured"), median_keypoints: count("medianKeypoints"), bare: count("bare"), pairs_tried: count("pairsTried"), verified_pairs: count("verifiedPairs"), still_pairs: count("stillPairs"), linked: count("linked"), groups: count("groups"), largest_group: count("largestGroup"), placed: count("placed"), dark: count("dark"), ..Default::default() }
        });
        let refusal = refusal_of(reason, facts.as_ref()).map(|refusal| format!("{refusal:?}"));
        assert_eq!(refusal.as_deref(), case["refusal"].as_str(), "{}", case["id"]);
    }
}

#[test]
fn an_ended_run_is_announced_once_in_the_language_of_the_view() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("run notice vector");
    for (index, case) in fixture["cases"].as_array().expect("cases").iter().enumerate() {
        for (language, locale) in [("en", Locale::En), ("de", Locale::De)] {
            let run = ToolRunId { app_instance_id: 9, run: (index * 2 + usize::from(locale == Locale::De)) as u64 + 100 };
            if let Some([placed, photos]) = case["ending"].as_array().map(|counts| [counts[0].as_u64().expect("placed"), counts[1].as_u64().expect("photos")]) {
                record_run_ending(run, RunEnding { placed, photos, refusal: None });
            }
            let state = match case["state"].as_str().expect("state") {
                "complete" => ToolRunState::Complete,
                "faulted" => ToolRunState::Faulted,
                "aborted" => ToolRunState::Aborted,
                _ => ToolRunState::Running,
            };
            let labels = RemodelingLabels::labels(locale, Terminology::Native);
            assert_eq!(announce_run_end(run, state, labels).as_deref(), case[language].as_str(), "{} {language}", case["id"]);
            assert_eq!(announce_run_end(run, state, labels), None, "{} {language} is said once", case["id"]);
        }
    }
}
