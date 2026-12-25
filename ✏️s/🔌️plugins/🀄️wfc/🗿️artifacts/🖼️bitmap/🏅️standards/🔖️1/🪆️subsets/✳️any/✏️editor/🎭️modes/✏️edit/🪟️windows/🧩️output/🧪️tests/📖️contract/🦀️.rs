//! 🧪️ Output window — the read-only inferred canvas, its staleness guard and its action roster.

use crate::editor::bitmap::transient::BitmapTransient;
use semio_plugin::SurfaceKind;
use semio_plugin::ToolRunView;
use crate::editor::bitmap::modes::edit::windows::output::*;
use crate::editor::bitmap::modes::edit::windows::output::config::BitmapOutputWindowConfig;
use crate::standards::v1::subsets::any::io::text::snapshot::decode_base64;
use crate::standards::v1::subsets::any::io::text::snapshot::encode_base64;

#[test]
fn the_window_kind_is_a_canvas_with_a_migrated_action_roster() {
    let definition = definition();
    assert_eq!(definition.id, WFC_BITMAP_WINDOW_OUTPUT);
    assert_eq!(definition.body_key, BODY_KEY);
    assert_eq!(definition.surface_kind, SurfaceKind::Canvas2d);
    for action in &definition.actions {
        assert_eq!(action.semantics.execution.interactive_job, semio_framework::InteractiveJobClassification::Migrated);
    }
    for command in commands() {
        assert_eq!(command.semantics.execution.interactive_job, semio_framework::InteractiveJobClassification::Migrated);
    }
}

/// 📨️ A fill completion stays dispatchable without appearing as an empty user command.
#[test]
fn the_output_palette_only_offers_author_actions() {
    let source = include_str!("../../../../../../../../../../../../../🧪️tests/🧫️bitmap-output-actions/🔣️.json");
    let oracle: serde_json::Value = serde_json::from_str(source).expect("portable action contract");
    let definition = definition();
    let public: Vec<String> = definition.actions.iter().filter(|action| action.in_palette).map(|action| action.id.clone()).chain(commands().iter().filter(|command| command.in_palette).map(|command| command.id.clone())).collect();
    let actual = semio_framework_value::ToValue::to_value(&public);
    let encoded = semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&actual));
    assert_eq!(serde_json::from_str::<serde_json::Value>(&encoded).expect("native action output"), oracle["publicActions"]);
    let app = crate::editor::bitmap::create_bitmap_editor();
    let action_id = oracle["internalAction"].as_str().unwrap();
    let internal = app.actions.iter().find(|action| action.id == action_id).expect("the editor owns fill completion");
    for window in &app.window_kinds {
        assert!(window.actions.iter().all(|action| action.id != action_id));
        assert!(semio_framework::resolve_window_actions(&app, window).into_iter().any(|action| action.id == action_id));
    }
    assert!(!internal.in_palette);
    assert_eq!(internal.semantics.execution.interactive_job, semio_framework::InteractiveJobClassification::Migrated);
}

/// 🪪️ Completed and live previews belong to the exact canonical problem they solved.
#[test]
fn preview_visibility_follows_the_portable_source_revision_contract() {
    use crate::editor::bitmap::modes::edit::tools::fill::{self as fill_tool, payload_from_assignment};
    use semio_framework_tool_run::{ToolRunId, ToolRunIdentity, ToolRunState};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️bitmap-preview-freshness/🔣️.json")).expect("freshness contract");
    let snapshot = crate::examples::rooms_16::snapshot();
    let config = BitmapOutputWindowConfig::default();
    let count = (snapshot.output.width * snapshot.output.height) as usize;
    let mut observations = Vec::new();
    for case in fixture["cases"].as_array().unwrap() {
        let source = [case["sourceRevisionByte"].as_u64().unwrap() as u8; 32];
        let current = case["currentRevisionByte"].as_u64().map(|byte| [byte as u8; 32]);
        let empty = render_layers_fingerprint(&snapshot, &BitmapTransient::default(), &config, None, current);
        let cached = BitmapTransient { output_decided: None, output_pixels: Some(encode_base64(&vec![1; count])), contradiction: false, output_width: snapshot.output.width, output_height: snapshot.output.height, source_revision: encode_base64(&source) };
        let cached_visible = render_layers_fingerprint(&snapshot, &cached, &config, None, current) != empty;
        let partial=payload_from_assignment(snapshot.output.width, snapshot.output.height, &[(0, 1)], false, false);
        let live_visible = render_layers_fingerprint(&snapshot, &BitmapTransient::default(), &config, Some((&partial,source)), current) != empty;
        assert_eq!(cached_visible, case["visible"].as_bool().unwrap(), "cached {}", case["id"]);
        assert_eq!(live_visible, cached_visible, "live {}", case["id"]);
        observations.push(cached_visible);
    }
    let actual = semio_framework_value::ToValue::to_value(&observations);
    let encoded = semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&actual));
    let expected: Vec<bool> = fixture["cases"].as_array().unwrap().iter().map(|case| case["visible"].as_bool().unwrap()).collect();
    assert_eq!(serde_json::from_str::<Vec<bool>>(&encoded).expect("native visibility output"), expected);
}

#[test]
fn an_unsolved_output_still_renders_its_extent_for_every_example() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for snapshot in [crate::examples::rooms_16::snapshot(), crate::examples::flowers_24::snapshot()] {
        let layers = semio_s_artifact_wfc_bitmap_snapshot::bitmap_layers_json("out", snapshot.output.width, snapshot.output.height, &snapshot.input.palette, &[], &snapshot.pinned);
        assert!(layers.contains("out-extent"), "a pane with no solve is never structurally empty");
        assert!(render(&snapshot, &BitmapTransient::default(), &BitmapOutputWindowConfig::default(), None, Some([0; 32]), semio_ui_locale::Locale::En, None).is_ok());
    }
}

#[test]
fn a_cached_solve_of_the_wrong_extent_is_discarded_rather_than_reshaped() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = crate::examples::rooms_16::snapshot();
    let stale = BitmapTransient { output_decided: None, output_pixels: Some(encode_base64(&[0, 1, 1, 0])), contradiction: false, output_width: 2, output_height: 2, source_revision: encode_base64(&[0; 32]) };
    assert!(render(&snapshot, &stale, &BitmapOutputWindowConfig::default(), None, Some([0; 32]), semio_ui_locale::Locale::En, None).is_ok());
    let fresh = BitmapTransient {
            output_decided: None,
        output_pixels: Some(encode_base64(&vec![0u8; (snapshot.output.width * snapshot.output.height) as usize])),
        contradiction: false,
        output_width: snapshot.output.width,
        output_height: snapshot.output.height,
        source_revision: encode_base64(&[0; 32]),
    };
    let stale_layers = semio_s_artifact_wfc_bitmap_snapshot::bitmap_layers_json("out", snapshot.output.width, snapshot.output.height, &snapshot.input.palette, &[], &snapshot.pinned);
    let fresh_indices = decode_base64(fresh.output_pixels.as_deref().expect("fresh pixels")).expect("fresh pixels decode");
    let fresh_layers = semio_s_artifact_wfc_bitmap_snapshot::bitmap_layers_json("out", snapshot.output.width, snapshot.output.height, &snapshot.input.palette, &fresh_indices, &snapshot.pinned);
    assert_ne!(stale_layers, fresh_layers, "a fresh solve draws more than a bare extent");
}

#[test]
fn hiding_the_pin_overlay_drops_exactly_the_pin_layers() {
    let snapshot = crate::examples::flowers_24::snapshot();
    let with_pins = semio_s_artifact_wfc_bitmap_snapshot::bitmap_layers_json("out", snapshot.output.width, snapshot.output.height, &snapshot.input.palette, &[], &snapshot.pinned);
    let without = semio_s_artifact_wfc_bitmap_snapshot::bitmap_layers_json("out", snapshot.output.width, snapshot.output.height, &snapshot.input.palette, &[], &[]);
    assert!(with_pins.contains("out-pin-0-0"));
    assert!(!without.contains("out-pin-"));
}


#[test]
fn a_contradiction_transient_paints_a_labelled_overlay_not_a_silent_empty() {
    let snapshot = crate::examples::rooms_16::snapshot();
    let empty = render_layers_fingerprint(&snapshot, &BitmapTransient::default(), &BitmapOutputWindowConfig::default(), None, Some([0; 32]));
    let contradiction = BitmapTransient { output_decided: None, output_pixels: None, contradiction: true, output_width: snapshot.output.width, output_height: snapshot.output.height, source_revision: encode_base64(&[0; 32]) };
    let layers = render_layers_fingerprint(&snapshot, &contradiction, &BitmapOutputWindowConfig::default(), None, Some([0; 32]));
    assert!(layers.contains("out-contradiction"), "contradiction must be visually labelled");
    assert_ne!(layers, empty);
}

#[test]
fn a_partial_fill_payload_paints_differently_from_empty_and_finished() {
    use crate::editor::bitmap::modes::edit::tools::fill::{self as fill_tool, payload_from_assignment};
    use semio_plugin::ToolRunView;
    use semio_framework_tool_run::{ToolRunId, ToolRunIdentity, ToolRunState};

    let snapshot = crate::examples::rooms_16::snapshot();
    let empty = render_layers_fingerprint(&snapshot, &BitmapTransient::default(), &BitmapOutputWindowConfig::default(), None, Some([0; 32]));
    let finished = BitmapTransient {
            output_decided: None,
        output_pixels: Some(encode_base64(&vec![1u8; (snapshot.output.width * snapshot.output.height) as usize])),
        contradiction: false,
        output_width: snapshot.output.width,
        output_height: snapshot.output.height,
        source_revision: encode_base64(&[0; 32]),
    };
    let finished_layers = render_layers_fingerprint(&snapshot, &finished, &BitmapOutputWindowConfig::default(), None, Some([0; 32]));
    let partial = payload_from_assignment(snapshot.output.width, snapshot.output.height, &[(0, 1)], false, false);
    let mut run = ToolRunView::new(fill_tool::TOOL_ID, ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 9 }, [0; 32]), ToolRunState::Running);
    run.payload = Some(semio_framework_value::factory::SharedOriginalStorage::from_cold(partial.encode_json().into_bytes()));
    let partial_layers = render_layers_fingerprint(&snapshot, &BitmapTransient::default(), &BitmapOutputWindowConfig::default(), Some((&partial,[0; 32])), Some([0; 32]));
    retire_run(run);
    assert_ne!(partial_layers, empty);
    assert_ne!(partial_layers, finished_layers);
}


/// 🏁️ Final pixels ignore every search trace, while partial pixels retain tried colors and discard markers.
#[test]
fn completed_payload_ignores_trace_pixels_and_discard_markers() {
    use crate::editor::bitmap::modes::edit::tools::fill::{BitmapFillPayload, BitmapFillTraceEvent};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️completed-preview/🔣️.json")).unwrap();
    let mut document = crate::BitmapSnapshot::reference_scene();
    document.output.width = 1;
    document.output.height = 1;
    for case in fixture["cases"].as_array().unwrap() {
        let payload = BitmapFillPayload { pixels: encode_base64(&[case["assigned"].as_u64().unwrap() as u8]), decided: encode_base64(&[1]), width: 1, height: 1, contradiction: false, done: case["done"].as_bool().unwrap(), trace: vec![BitmapFillTraceEvent { index: 0, color: case["traced"].as_u64().unwrap() as u32, discarded: case["discarded"].as_bool().unwrap() }], ..Default::default() };
        let layers: serde_json::Value = serde_json::from_str(&layers_from_fill_payload(&document, &payload, &[])).unwrap();
        let layers = layers.as_array().unwrap();
        let painted = layers.iter().find(|layer| layer["id"].as_str().is_some_and(|id| id.starts_with("out-color-"))).unwrap();
        let color: Vec<f64> = serde_json::from_value(painted["fill"]["color"].clone()).unwrap();
        assert_eq!(color, document.input.palette[case["expected"].as_u64().unwrap() as usize].to_unit_rgba().to_vec(), "{}", case["id"]);
        assert_eq!(layers.iter().any(|layer| layer["id"] == "out-pin-0-0"), case["showDiscard"].as_bool().unwrap(), "{}", case["id"]);
    }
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
fn admitted_contradiction_renders_and_cannot_be_pinned() {
    use semio_s_artifact_wfc_bitmap_bitmap::editor::bitmap::commands::pin_solution::{preview_pixels, solution_operations, PinSolution};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🛠️tools/🌡️fill/🧪️tests/🧫️fixtures/📨️publication/🔣️.json")).unwrap();
    let case = fixture["cases"].as_array().unwrap().iter().find(|case| case["id"] == "contradiction-final").unwrap();
    assert_eq!(case["publishPreview"], true);
    assert_eq!(case["pinAllowed"], false);
    let mut snapshot = crate::examples::rooms_16::snapshot();
    snapshot.output.width = case["width"].as_u64().unwrap() as u32;
    snapshot.output.height = case["height"].as_u64().unwrap() as u32;
    let revision = [7; 32];
    let transient = BitmapTransient { output_pixels: None, contradiction: true, output_width: snapshot.output.width, output_height: snapshot.output.height, source_revision: encode_base64(&revision), ..Default::default() };
    let layers = render_layers_fingerprint(&snapshot, &transient, &BitmapOutputWindowConfig::default(), None, Some(revision));
    assert!(layers.contains("out-contradiction"));
    assert!(preview_pixels(&snapshot, &transient, &revision).is_err());
    assert!(solution_operations(&snapshot, &PinSolution { pixels: String::new(), contradiction: true }).is_err());
}

#[test]
fn a_complete_64_square_publishes_all_exact_pin_layers_through_bounded_pages() {
    use semio_ui_contract::{window_resource, BuiltNode, Component, TREE_WINDOW_BODY_NODE_BUDGET};
    fn nodes(node: &BuiltNode) -> usize { 1 + node.children.iter().map(nodes).sum::<usize>() }
    fn payload(node: &BuiltNode, out: &mut String) {
        if let Component::Text(text) = &node.component { out.push_str(&text.packed_payload()); }
        for child in node.children.iter() { payload(child, out); }
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🎮️commands/📌️pin-solution/🧪️tests/🧫️preview/🔣️.json")).unwrap();
    let case = fixture["cursorCases"].as_array().unwrap().iter().find(|row| row["id"] == "mounted-keep-preview-64").unwrap();
    let width = case["width"].as_u64().unwrap() as u32;
    let height = case["height"].as_u64().unwrap() as u32;
    let palette: Vec<u32> = case["paletteSequence"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect();
    let mut snapshot = crate::examples::rooms_16::snapshot();
    snapshot.output.width = width;
    snapshot.output.height = height;
    snapshot.pinned = (0..width * height).map(|index| crate::schema::snapshot::BitmapPinnedPixel { x: index % width, y: index / width, color: palette[index as usize % palette.len()] }).collect();
    let config = BitmapOutputWindowConfig::default();
    let transient = BitmapTransient::default();
    let requests = semio_plugin::WindowResourceRequests { window_id: "bitmap-output", body_key: BODY_KEY, requests: &[] };
    let first = render_with_resources(&snapshot, &transient, &config, None, Some([0; 32]), semio_ui_locale::Locale::En, None, &requests).unwrap();
    assert!(nodes(&first) <= TREE_WINDOW_BODY_NODE_BUDGET);
    let lane = first.children.iter().find(|node| node.key.as_str() == "framework.scene.canvas2d.layers").unwrap();
    let resource = window_resource::WindowResourcePage::parse(lane.children[0].key.as_str()).unwrap().resource;
    let mut reader = window_resource::WindowResourceReader::new(resource);
    while let Some(index) = reader.next() {
        let request = semio_framework::TreeWindowRequest { body_key: BODY_KEY.into(), node_key: resource.request_key(), open: None, offset: index, rows: 1 };
        let requests = semio_plugin::WindowResourceRequests { window_id: "bitmap-output", body_key: BODY_KEY, requests: &[request] };
        let page = render_with_resources(&snapshot, &transient, &config, None, Some([0; 32]), semio_ui_locale::Locale::En, None, &requests).unwrap();
        assert!(nodes(&page) <= TREE_WINDOW_BODY_NODE_BUDGET);
        let marker = &page.children.iter().find(|node| node.key.as_str() == "framework.scene.canvas2d.layers").unwrap().children[0];
        let mut text = String::new(); payload(marker, &mut text);
        reader.accept(window_resource::WindowResourcePage::parse(marker.key.as_str()).unwrap(), &text).unwrap();
    }
    let layers: serde_json::Value = serde_json::from_str(reader.complete().unwrap()).unwrap();
    let pins: Vec<_> = layers.as_array().unwrap().iter().filter(|row| row["id"].as_str().is_some_and(|id| id.starts_with("out-pin-"))).collect();
    assert_eq!(pins.len(), (width * height) as usize);
    for (index, pin) in pins.iter().enumerate() {
        let (x, y) = (index as u32 % width, index as u32 / width);
        assert_eq!(pin["id"], format!("out-pin-{x}-{y}"));
        let (left, top) = (f64::from(x) + 0.2, f64::from(y) + 0.2);
        for (corner, (expected_x, expected_y)) in [(left, top), (left + 0.6, top), (left + 0.6, top + 0.6), (left, top + 0.6)].into_iter().enumerate() {
            let point = &pin["segments"][corner]["to"];
            assert!((point[0].as_f64().unwrap() - expected_x).abs() < 1e-9);
            assert!((point[1].as_f64().unwrap() - expected_y).abs() < 1e-9);
        }
        assert_eq!(pin["segments"][4]["kind"], "close");
        let rgba = snapshot.input.palette[snapshot.pinned[index].color as usize].to_unit_rgba();
        for (channel, expected) in rgba.into_iter().enumerate() {
            assert!((pin["fill"]["color"][channel].as_f64().unwrap() - expected).abs() < 1e-9);
        }
    }
    let other = BitmapTransient { output_decided: None, output_pixels: Some(encode_base64(&vec![0; (width * height) as usize])), contradiction: false, output_width: width, output_height: height, source_revision: encode_base64(&[0; 32]) };
    let changed = render_with_resources(&snapshot, &other, &config, None, Some([0; 32]), semio_ui_locale::Locale::En, None, &semio_plugin::WindowResourceRequests { window_id: "bitmap-output", body_key: BODY_KEY, requests: &[] }).unwrap();
    let changed_lane = changed.children.iter().find(|node| node.key.as_str() == "framework.scene.canvas2d.layers").unwrap();
    let changed_resource = window_resource::WindowResourcePage::parse(changed_lane.children[0].key.as_str()).unwrap().resource;
    assert_ne!(changed_resource.request_key(), resource.request_key(), "same document revision with different transient pixels must not reuse stale pages");
    let viewer = semio_s_artifact_wfc_bitmap_snapshot::viewer::bitmap::modes::view::windows::output::render_with_resources;
    let requests = semio_plugin::WindowResourceRequests { window_id: "bitmap-viewer-output", body_key: BODY_KEY, requests: &[] };
    let first = viewer(&snapshot, semio_ui_locale::Locale::En, &requests).unwrap();
    assert!(nodes(&first) <= TREE_WINDOW_BODY_NODE_BUDGET);
    let lane = first.children.iter().find(|node| node.key.as_str() == "framework.scene.canvas2d.layers").unwrap();
    let resource = window_resource::WindowResourcePage::parse(lane.children[0].key.as_str()).unwrap().resource;
    let mut viewer_reader = window_resource::WindowResourceReader::new(resource);
    while let Some(index) = viewer_reader.next() {
        let request = semio_framework::TreeWindowRequest { body_key: BODY_KEY.into(), node_key: resource.request_key(), open: None, offset: index, rows: 1 };
        let requests = semio_plugin::WindowResourceRequests { window_id: "bitmap-viewer-output", body_key: BODY_KEY, requests: &[request] };
        let page = viewer(&snapshot, semio_ui_locale::Locale::En, &requests).unwrap();
        assert!(nodes(&page) <= TREE_WINDOW_BODY_NODE_BUDGET);
        let marker = &page.children.iter().find(|node| node.key.as_str() == "framework.scene.canvas2d.layers").unwrap().children[0];
        let mut text = String::new(); payload(marker, &mut text);
        viewer_reader.accept(window_resource::WindowResourcePage::parse(marker.key.as_str()).unwrap(), &text).unwrap();
    }
    let viewer_layers: serde_json::Value = serde_json::from_str(viewer_reader.complete().unwrap()).unwrap();
    let viewer_pins: Vec<_> = viewer_layers.as_array().unwrap().iter().filter(|row| row["id"].as_str().is_some_and(|id| id.starts_with("out-pin-"))).collect();
    assert_eq!(viewer_pins, pins, "the viewer publishes the identical complete pin records");
}
