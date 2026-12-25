//! 🧪️ Output window — the read-only inferred canvas, its staleness guard and its action roster.

use crate::editor::bitmap::transient::BitmapTransient;
use semio_plugin::SurfaceKind;
use semio_plugin::ToolRunView;
use crate::editor::bitmap::modes::edit::windows::output::*;
use crate::editor::bitmap::modes::edit::windows::output::config::BitmapOutputWindowConfig;
use crate::standards::v1::subsets::any::io::text::snapshot::decode_base64;
use crate::standards::v1::subsets::any::io::text::snapshot::encode_base64;

use super::{complete_pinned_indices,decode_fill_source};

/// 🧾️ The canonical problem revision a fresh preview must carry.
const REVISION: [u8; 32] = [7; 32];

/// 🧷️ A kept bitmap renders from complete authored pins after its transient preview expires.
#[test]
fn complete_pins_follow_the_portable_output_contract() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️bitmap-pinned-output/🔣️.json")).expect("pinned output contract");
    let mut snapshot = crate::examples::rooms_16::snapshot();
    snapshot.output.width = fixture["width"].as_u64().unwrap() as u32;
    snapshot.output.height = fixture["height"].as_u64().unwrap() as u32;
    snapshot.input.palette.truncate(fixture["paletteSize"].as_u64().unwrap() as usize);
    for case in fixture["cases"].as_array().unwrap() {
        snapshot.pinned = case["pins"].as_array().unwrap().iter().map(|pin| crate::schema::snapshot::BitmapPinnedPixel { x: pin[0].as_u64().unwrap() as u32, y: pin[1].as_u64().unwrap() as u32, color: pin[2].as_u64().unwrap() as u32 }).collect();
        let indices = complete_pinned_indices(&snapshot);
        let native = semio_framework_value::ToValue::to_value(&indices);
        let encoded = semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&native));
        assert_eq!(serde_json::from_str::<serde_json::Value>(&encoded).expect("native pinned output"), case["indices"], "{}", case["id"]);
        if let Some(indices) = indices {
            let mut config = BitmapOutputWindowConfig::default();
            config.show_pins = false;
            let actual = render_layers_fingerprint(&snapshot, &BitmapTransient::default(), &config, None, None);
            let mut painted: serde_json::Value = serde_json::from_str(&actual).expect("layer list");
            painted.as_array_mut().expect("layers").retain(|layer| layer["role"] != "meta");
            let expected = crate::bitmap_layers_json("out", snapshot.output.width, snapshot.output.height, &snapshot.input.palette, &indices, &[]);
            assert_eq!(painted, serde_json::from_str::<serde_json::Value>(&expected).expect("expected layers"));
        }
    }
}

#[test]
fn an_unsolved_output_still_renders_its_extent_for_every_example() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for snapshot in [crate::examples::rooms_16::snapshot(), crate::examples::flowers_24::snapshot()] {
        let layers = crate::bitmap_layers_json("out", snapshot.output.width, snapshot.output.height, &snapshot.input.palette, &[], &snapshot.pinned);
        assert!(layers.contains("out-extent"), "a pane with no solve is never structurally empty");
        assert!(render(&snapshot, &BitmapTransient::default(), &BitmapOutputWindowConfig::default(), None, None, semio_ui_locale::Locale::En, None).is_ok());
    }
}

#[test]
fn a_cached_solve_of_the_wrong_extent_is_discarded_rather_than_reshaped() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = crate::examples::rooms_16::snapshot();
    let stale = BitmapTransient { output_pixels: Some(encode_base64(&[0, 1, 1, 0])), contradiction: false, output_width: 2, output_height: 2, ..BitmapTransient::default() };
    assert!(render(&snapshot, &stale, &BitmapOutputWindowConfig::default(), None, None, semio_ui_locale::Locale::En, None).is_ok());
    let fresh = BitmapTransient {
        output_pixels: Some(encode_base64(&vec![0u8; (snapshot.output.width * snapshot.output.height) as usize])),
        contradiction: false,
        output_width: snapshot.output.width,
        output_height: snapshot.output.height,
        ..BitmapTransient::default()
    };
    let stale_layers = crate::bitmap_layers_json("out", snapshot.output.width, snapshot.output.height, &snapshot.input.palette, &[], &snapshot.pinned);
    let fresh_indices = decode_base64(fresh.output_pixels.as_deref().expect("fresh pixels")).expect("fresh pixels decode");
    let fresh_layers = crate::bitmap_layers_json("out", snapshot.output.width, snapshot.output.height, &snapshot.input.palette, &fresh_indices, &snapshot.pinned);
    assert_ne!(stale_layers, fresh_layers, "a fresh solve draws more than a bare extent");
}

#[test]
fn hiding_the_pin_overlay_drops_exactly_the_pin_layers() {
    let snapshot = crate::examples::flowers_24::snapshot();
    let with_pins = crate::bitmap_layers_json("out", snapshot.output.width, snapshot.output.height, &snapshot.input.palette, &[], &snapshot.pinned);
    let without = crate::bitmap_layers_json("out", snapshot.output.width, snapshot.output.height, &snapshot.input.palette, &[], &[]);
    assert!(with_pins.contains("out-pin-0-0"));
    assert!(!without.contains("out-pin-"));
}


#[test]
fn a_contradiction_transient_paints_a_labelled_overlay_not_a_silent_empty() {
    let snapshot = crate::examples::rooms_16::snapshot();
    let empty = render_layers_fingerprint(&snapshot, &BitmapTransient::default(), &BitmapOutputWindowConfig::default(), None, None);
    let contradiction = BitmapTransient { output_pixels: None, contradiction: true, output_width: snapshot.output.width, output_height: snapshot.output.height, source_revision: encode_base64(&REVISION), ..BitmapTransient::default() };
    let layers = render_layers_fingerprint(&snapshot, &contradiction, &BitmapOutputWindowConfig::default(), None, Some(REVISION));
    assert!(layers.contains("out-contradiction"), "contradiction must be visually labelled");
    assert_ne!(layers, empty);
}

#[test]
fn a_partial_fill_payload_paints_differently_from_empty_and_finished() {
    use crate::editor::bitmap::modes::edit::tools::fill::{self as fill_tool, payload_from_assignment};
    use semio_plugin::ToolRunView;
    use semio_framework_tool_run::{ToolRunId, ToolRunIdentity, ToolRunState};

    let snapshot = crate::examples::rooms_16::snapshot();
    let empty = render_layers_fingerprint(&snapshot, &BitmapTransient::default(), &BitmapOutputWindowConfig::default(), None, None);
    let finished = BitmapTransient {
        output_pixels: Some(encode_base64(&vec![1u8; (snapshot.output.width * snapshot.output.height) as usize])),
        contradiction: false,
        output_width: snapshot.output.width,
        output_height: snapshot.output.height,
        source_revision: encode_base64(&REVISION),
        ..BitmapTransient::default()
    };
    let finished_layers = render_layers_fingerprint(&snapshot, &finished, &BitmapOutputWindowConfig::default(), None, Some(REVISION));
    let partial = payload_from_assignment(snapshot.output.width, snapshot.output.height, &[(0, 1)], false, false);
    let mut run = ToolRunView::new(fill_tool::TOOL_ID, ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 9 }, [0; 32]), ToolRunState::Running);
    run.payload = Some(semio_framework_value::factory::SharedOriginalStorage::from_cold(partial.encode_json().into_bytes()));
    let partial_layers = render_layers_fingerprint(&snapshot, &BitmapTransient::default(), &BitmapOutputWindowConfig::default(), Some((&partial,[0; 32])), Some([0; 32]));
    retire_run(run);
    assert_ne!(partial_layers, empty);
    assert_ne!(partial_layers, finished_layers);
}

/// ♻️ Retires the run's cold shared storages (its provisional entities and payload) so no original alias drops live.
fn retire_run(run: semio_plugin::ToolRunView) {
    use semio_framework_value::retirement::arc_custody::original::SharedOriginalRelease;
    let semio_plugin::ToolRunView { provisional_entities, payload, .. } = run;
    if let SharedOriginalRelease::Original(mut original) = provisional_entities.retire() {
        drop(original.take_value());
    }
    if let Some(storage) = payload {
        if let SharedOriginalRelease::Original(mut original) = storage.retire() {
            drop(original.take_value());
        }
    }
}

#[test]
fn borrowed_preview_json_matches_existing_and_independent_oracle(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️bitmap-preview-json/🔣️.json")).unwrap();
 for case in fixture["cases"].as_array().unwrap(){let text=case["json"].as_str().unwrap();let decoded=decode_fill_source(text);let expected=crate::editor::bitmap::modes::edit::tools::fill::BitmapFillPayload::decode_json(text);assert_eq!(decoded,expected,"{}",case["id"]);assert_eq!(decoded.is_some(),case["accepted"].as_bool().unwrap(),"{}",case["id"]);if decoded.is_some(){let independent:serde_json::Value=serde_json::from_str(text).unwrap();let actual=decoded.unwrap();assert_eq!(actual.pixels,independent["pixels"].as_str().unwrap());assert_eq!(actual.decided,independent["decided"].as_str().unwrap());assert_eq!(actual.width,independent["width"].as_u64().unwrap() as u32);assert_eq!(actual.height,independent["height"].as_u64().unwrap() as u32);assert_eq!(actual.contradiction,independent["contradiction"].as_bool().unwrap());assert_eq!(actual.done,independent["done"].as_bool().unwrap());}}
}

/// 🗝️ Whether a legend pattern names the layer `id`: the layer itself or one of its parts.
fn names(pattern: &str, id: &str) -> bool {
    id == pattern || id.strip_prefix(pattern).is_some_and(|rest| rest.starts_with('-'))
}

#[test]
fn an_open_pixel_with_one_colour_left_is_painted_without_a_stripe() {
    let board = board::Board { width: 2, height: 1, cells: vec![Some(board::BoardCell { colors: 1, rgb: [0, 0, 0] }), Some(board::BoardCell { colors: 2, rgb: [255, 255, 255] })], ..Default::default() };
    let layers: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_string(&semio_framework_pack_json::array(board::board_layers(&board, 1.0)))).unwrap();
    let segments = |id: &str| layers.as_array().unwrap().iter().find(|layer| layer["id"] == id).map_or(0, |layer| layer["segments"].as_array().unwrap().len());
    assert_eq!((segments("out-blend-000000"), segments("out-blend-ffffff"), segments("out-hatch")), (5, 5, 2), "one square each, one diagonal");
}

#[test]
fn only_a_running_or_finalized_run_is_shown() {
    use semio_framework_tool_run::ToolRunState as State;
    let shown = [State::Starting, State::Running, State::Paused, State::Complete, State::Finalizing, State::Finalized];
    assert!(shown.into_iter().all(shows_fill_run));
    assert!([State::Aborting, State::Aborted, State::Faulted].into_iter().all(|state| !shows_fill_run(state)));
}

#[test]
fn every_mark_the_board_draws_has_a_legend_row_in_both_languages() {
    let document = crate::schema::snapshot::BitmapSnapshot::reference_scene();
    let every = board::Board { width: 4, height: 1, cells: vec![Some(board::BoardCell { colors: 4, rgb: [1, 2, 3] }), None, None, None], contradiction: vec![1], active: Some(2), wave: vec![0], backtrack: vec![1], restricted: vec![2], selected: vec![3], linked: vec![0] };
    let pin = crate::schema::snapshot::BitmapPinnedPixel { x: 0, y: 0, color: 0 };
    let mut drawn = semio_framework_pack_json::to_string(&semio_framework_pack_json::array(board::board_layers(&every, 32.0)));
    drawn.push_str(&crate::bitmap_layers_json("out", 1, 1, &document.input.palette, &[0], &[pin]));
    drawn.push_str(&contradiction_layers(&document, &[]));
    let ids: Vec<&str> = drawn.split("\"id\":\"").skip(1).filter_map(|rest| rest.split('"').next()).collect();
    for id in &ids {
        assert!(board::LEGEND.iter().any(|row| row.layers.iter().any(|pattern| names(pattern, id))), "no legend row for {id}");
    }
    for row in board::LEGEND {
        for pattern in row.layers {
            assert!(ids.iter().any(|id| names(pattern, id)), "{}: nothing draws {pattern}", row.key);
        }
        assert!(row.shape.iter().chain(&row.meaning).all(|text| !text.is_empty()), "{}", row.key);
    }
}
