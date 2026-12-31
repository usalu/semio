//! 🧪️ Guidance laws over the language-neutral cases (`🧫️fixtures/🔣️.json`).

use super::*;
use semio_framework_value::DslValue;

fn number(value: &DslValue, key: &str) -> f64 {
    value.get(key).and_then(DslValue::as_f64).expect("number")
}

#[test]
fn every_case_gets_exactly_its_advice_in_both_languages() {
    let table: DslValue = semio_framework_pack_json::from_json_str(include_str!("../../🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    for case in table.get("cases").and_then(DslValue::as_array).expect("cases") {
        let name = case.get("name").and_then(DslValue::as_str).expect("name");
        let indices = |value: &DslValue, key: &str| value.get(key).and_then(DslValue::as_array).map(|items| items.iter().filter_map(DslValue::as_f64).map(|index| index as u32).collect::<Vec<_>>()).unwrap_or_default();
        let streams = case.get("streams").and_then(DslValue::as_array).expect("streams").iter().map(|stream| {
            let pictures = number(stream, "pictures") as u32;
            let placed = indices(stream, "placed");
            StreamFacts { name: stream.get("name").and_then(DslValue::as_str).expect("stream name").to_string(), pictures, unplaced: if placed.is_empty() { Vec::new() } else { (0..pictures).filter(|index| !placed.contains(index) && !indices(stream, "blurred").contains(index)).collect() }, blurred: indices(stream, "blurred"), unreadable: indices(stream, "unreadable") }
        });
        let run = case.get("run").filter(|run| !matches!(run, DslValue::Null)).map(|run| RunFacts { reprojection_rms_px: number(run, "reprojectionRmsPx"), mean_track_length: number(run, "meanTrackLength"), dense_coverage_ratio: number(run, "denseCoverageRatio"), filled_area_share: number(run, "filledAreaShare"), open_edge_share: run.get("openEdgeShare").and_then(DslValue::as_f64).unwrap_or(0.0), used_pictures: run.get("usedPictures").and_then(DslValue::as_f64).map_or(0, |used| used as u32), orbit_share: run.get("orbitShare").and_then(DslValue::as_f64) });
        let facts = Facts { streams: streams.collect(), has_mesh: case.get("hasMesh").and_then(DslValue::as_bool).expect("hasMesh"), run };
        let advice = advise(&facts);
        if let Some(level) = case.get("level").and_then(DslValue::as_str) {
            assert_eq!(verdict(&facts).map(|verdict| format!("{:?}", verdict.level).to_lowercase()).as_deref(), Some(level), "{name}");
        }
        let codes: Vec<&str> = case.get("codes").and_then(DslValue::as_array).expect("codes").iter().filter_map(DslValue::as_str).collect();
        assert_eq!(advice.iter().map(|advice| advice.code).collect::<Vec<_>>(), codes, "{name}");
        assert!(advice.iter().all(|advice| !advice.en.is_empty() && !advice.de.is_empty() && advice.en != advice.de), "{name}");
        if let Some(retake) = advice.iter().find(|advice| advice.code == "retake-pictures") {
            assert!(retake.en.contains(&numbers(&indices(case, "retake"))), "{name}: {}", retake.en);
        }
    }
}

#[test]
fn cameras_cover_the_share_of_the_circle_they_stand_on() {
    let table: DslValue = semio_framework_pack_json::from_json_str(include_str!("../../🧫️fixtures/🔄️orbit.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    for case in table.get("cases").and_then(DslValue::as_array).expect("cases") {
        let angles = case.get("degrees").and_then(DslValue::as_array).expect("degrees");
        let cameras: Vec<[f64; 3]> = angles.iter().filter_map(DslValue::as_f64).map(|angle| [2.0 * angle.to_radians().cos(), 2.0 * angle.to_radians().sin(), 1.0]).collect();
        let share = orbit_share([0.0; 3], &cameras).map(|share| (share * 100.0).round());
        assert_eq!(share, case.get("percent").and_then(DslValue::as_f64), "{}", case.get("name").and_then(DslValue::as_str).expect("name"));
    }
}

#[test]
fn every_refusal_states_its_reason_and_then_its_tips_in_both_languages() {
    let table: DslValue = semio_framework_pack_json::from_json_str(include_str!("../../🧫️fixtures/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    for case in table.get("refusals").and_then(DslValue::as_array).expect("refusals") {
        let count = |key: &str| case.get(key).and_then(DslValue::as_f64).map_or(0, |value| value as u64);
        let refusal = match case.get("cause").and_then(DslValue::as_str).expect("cause") {
            "sameSpot" => Refusal::SameSpot,
            "noSharedDetail" => Refusal::NoSharedDetail,
            "noTexture" => Refusal::NoTexture,
            "tooDark" => Refusal::TooDark,
            "repeatedPattern" => Refusal::RepeatedPattern,
            "blurred" => Refusal::Blurred { sharp: count("sharp"), pictures: count("pictures") },
            "tooFewPictures" => Refusal::TooFewPictures { usable: count("usable") },
            "noSurface" => Refusal::NoSurface,
            "internal" => Refusal::Internal,
            "fixedCameraConstraints" => Refusal::FixedCameraConstraints,
            other => panic!("cause {other}"),
        };
        let stated = |key: &str| case.get(key).and_then(DslValue::as_array).expect("sentences").iter().filter_map(DslValue::as_str).map(str::to_string).collect::<Vec<_>>();
        let (english, german): (Vec<String>, Vec<String>) = refusal.sentences().into_iter().unzip();
        assert_eq!((english, german), (stated("en"), stated("de")), "{refusal:?}");
    }
}

#[test]
fn a_new_document_is_told_to_add_pictures() {
    let advice = advise(&facts_of(&RemodelingSnapshot { streams: Vec::new(), ..RemodelingSnapshot::default() }));
    assert_eq!(advice.first().map(|advice| advice.code), Some("add-pictures"));
}

