//! 🧪️ Run view laws over the language-neutral cases (`🧫️fixtures/🔣️.json`).

use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{FrameRef, MediaKind, MediaStream};
use semio_s_artifact_remodel_remodeling_session::editor::remodeling::reconstruction_session::{reconstruction_run_definition, ReconstructionRunStage};

fn table() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("fixture")
}

fn scene() -> RemodelingSnapshot {
    let mut scene = RemodelingSnapshot::default();
    scene.streams.clear();
    let frames = (0..2).map(|index| FrameRef { index, timestamp_ms: f64::from(index), asset_id: format!("photo-{index}") }).collect();
    scene.streams.push(MediaStream { id: "left".into(), name: "Left".into(), kind: MediaKind::ImageSequence, camera_id: None, sync_offset_ms: 0.0, fps_hint: 0.0, frames, source: None });
    scene
}

fn states(expected: &serde_json::Value, nodes: &[BuiltNode]) {
    let described = format!("{nodes:?}");
    for text in expected.as_array().expect("texts") {
        assert!(described.contains(text.as_str().expect("text")), "{text} in {described}");
    }
}

#[test]
fn a_preset_states_its_time_for_the_pictures_at_hand() {
    for case in table()["durations"].as_array().expect("durations") {
        let (preset, pictures) = (case["preset"].as_str().expect("preset"), case["pictures"].as_u64().expect("pictures") as usize);
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            assert_eq!(preset_duration(preset, pictures, locale), case[key].as_str().expect("duration"), "{case}");
        }
    }
}

#[test]
fn the_progress_line_states_the_share_and_both_times() {
    for case in table()["progress"].as_array().expect("progress") {
        let (percent, elapsed) = (case["percent"].as_u64().expect("percent"), case["elapsed"].as_u64().expect("elapsed"));
        assert_eq!(progress_line(percent, elapsed, Locale::En), case["en"].as_str().expect("en"));
        assert_eq!(progress_line(percent, elapsed, Locale::De), case["de"].as_str().expect("de"));
    }
}

#[test]
fn pictures_without_a_run_offer_one_button_to_create_the_model() {
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        states(&table()["idle"][key], &run_view(&scene(), None, locale).expect("view"));
    }
    assert!(run_view(&RemodelingSnapshot { streams: Vec::new(), ..RemodelingSnapshot::default() }, None, Locale::En).expect("view").is_empty());
    assert_eq!(reconstruction_run_definition().stages.len(), ReconstructionRunStage::ALL.len());
}

#[test]
fn streamed_transaction_holds_the_model_controls_until_closed() {
    for case in table()["transaction"].as_array().expect("cases") {
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
            let nodes = run_view_with_transaction(&scene(), None, locale, case["open"].as_bool().unwrap()).expect("view");
            let described = format!("{nodes:?}");
            assert!(described.contains(case[key].as_str().unwrap()), "{described}");
            assert_eq!(described.contains("remodeling-run.create"), case["create"].as_bool().unwrap());
            assert_eq!(described.contains("remodeling-run.preset.fast"), case["create"].as_bool().unwrap());
            assert_eq!(described.contains("remodeling-run.cancel-import"), case["cancel"].as_bool().unwrap());
        }
    }
}

#[test]
fn preset_buttons_share_their_row_border() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let nodes = run_view(&scene(), None, Locale::En).expect("view");
    let semio_ui_contract::LayoutSpec::Stack(layout) = &nodes[1].layout else { panic!("preset row must be a stack"); };
    let expected = &table()["presetRow"];
    assert_eq!(serde_json::to_value(layout.gap).unwrap(), expected["gap"]);
    assert_eq!(layout.wrap, expected["wrap"].as_bool().unwrap());
    assert!(nodes[1].children.len() >= expected["minimumControls"].as_u64().unwrap() as usize);
}
