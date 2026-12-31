use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture::windows::frames::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene;
use semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::set_active_example::SetActiveExample;
use crate::editor::remodeling::unit_tests::context::{app, dispatch, render as render_body, render_in_window};
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_frame_cursor::SetFrameCursor;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::play_frames::PlayFrames;
use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingCommand;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture::windows::frames::config::RemodelingFrameCursor;

fn render_layers(scene: &semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot, cursor: &RemodelingFrameCursor) -> String {
    let config = semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture::windows::frames::config::RemodelingFramesWindowConfig { frame_cursor: cursor.clone() };
    let node = render(scene, &config, false, semio_plugin::Locale::En, &RemodelingLabels::NATIVE_EN).expect("frames view");
    let scene = node.children.iter().find_map(|child| semio_plugin::artifact_app_laws::built_surface_scene::<semio_plugin::Canvas2dScene>(child).ok()).expect("frames scene");
    scene.layers_json
}

#[test]
fn a_document_without_media_offers_both_imports_in_every_language() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let config = semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture::windows::frames::config::RemodelingFramesWindowConfig::default();
    for (locale, labels, photos) in [(semio_plugin::Locale::En, &RemodelingLabels::NATIVE_EN, "Import photos"), (semio_plugin::Locale::De, &RemodelingLabels::NATIVE_DE, "Fotos importieren")] {
        let node = render(&default_remodeling_scene(), &config, false, locale, labels).expect("frames empty state");
        let described = node.children.iter().map(|child| format!("{child:?}")).collect::<String>();
        assert!(described.contains(photos) && described.contains("importFrames") && described.contains("importVideo"), "{described}");
        assert!(described.contains("remodeling-frames.next"), "the next step is stated: {described}");
    }
}

/// 🎞️ The orbit opens at the gallery, and its single-photo view falls back to the first frame when needed.
#[semio_framework_async_macros::async_test]
async fn an_unset_frame_cursor_shows_the_gallery() {
    let mut app = app().await;
    let loaded = dispatch(&mut app, RemodelingCommand::SetActiveExample(SetActiveExample { example_id: semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::ID.into() })).await;
    assert!(!loaded.edited_document(), "example replacement does not publish an edit");
    assert!(loaded.requested_effects.iter().any(|effect| matches!(effect, semio_plugin::kernel::Effect::LoadDocument { .. } | semio_plugin::kernel::Effect::LoadOperationDocument { .. })), "the example publishes a document load");
    let scene = app.snapshot().expect("snapshot");
    let stream = scene.streams.first().expect("the example carries a stream");
    let first = stream.frames.first().expect("the example carries frames");
    let layers = render_layers(&scene, &RemodelingFrameCursor::default());
    let gallery: serde_json::Value = serde_json::from_str(&layers).expect("gallery layers");
    let records = gallery.as_array().expect("gallery records");
    assert_eq!(records[0]["gallery"], "All photos");
    assert_eq!(records[1]["activate"]["args"]["streamId"], stream.id.as_str());
    assert_eq!(records[1]["activate"]["args"]["frameIndex"].as_f64(), Some(f64::from(first.index)));
    assert_eq!(records.iter().filter(|row| row["kind"] == "image").count(), stream.frames.len().min(24));
    let beyond = render_layers(&scene, &RemodelingFrameCursor { stream_id: Some(stream.id.clone()), frame_index: u32::MAX, ..Default::default() });
    assert!(beyond.contains(&format!("\"id\":\"{}\"", first.asset_id)), "a frame the stream lacks falls back to its first frame");
    assert_eq!(render_layers(&scene, &RemodelingFrameCursor { stream_id: Some("missing-stream".into()), frame_index: 0, ..Default::default() }), "[]", "a cursor naming a stream the document lacks stays empty");
    assert!(render_body(&mut app, REMODELING_PLAY_BODY_FRAMES).await.contains("remodeling.play.frames"));
}

#[semio_framework_async_macros::async_test]
async fn renders_a_canvas_2d_surface() {
    let mut app = app().await;
    assert!(render_body(&mut app, REMODELING_PLAY_BODY_FRAMES).await.contains("remodeling-frames.empty"), "a document without media offers the imports instead of an empty canvas");
    dispatch(&mut app, RemodelingCommand::SetActiveExample(SetActiveExample { example_id: semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::ID.into() })).await;
    assert!(render_body(&mut app, REMODELING_PLAY_BODY_FRAMES).await.contains("remodeling.play.frames"));
}

fn playback_scene() -> semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{FrameRef, MediaStream};
    let mut scene = default_remodeling_scene();
    scene.streams.push(MediaStream { id: "clip".into(), frames: [0.0, 80.0, 180.0].iter().enumerate().map(|(index, time)| FrameRef { index: index as u32, timestamp_ms: *time, ..Default::default() }).collect(), ..Default::default() });
    scene
}

#[test]
fn play_runs_to_the_last_frame_stops_there_and_ignores_stale_timers() {
    let scene = playback_scene();
    let step = |(cursor, state): &(RemodelingFrameCursor, Playback), tick| playback(&scene, cursor, *state, tick).map(|(cursor, state, delay)| ((cursor, state), delay));
    let (playing, delay) = step(&Default::default(), None).expect("plays");
    assert_eq!((playing.0.frame_index, playing.1, delay), (0, Playback { playing: true, generation: 1 }, Some(80)));
    assert!(step(&playing, Some(0)).is_none(), "the timer of an earlier press no longer counts");
    let (second, delay) = step(&playing, Some(1)).expect("advances");
    assert_eq!((second.0.frame_index, second.1.playing, delay), (1, true, Some(100)));
    let (paused, delay) = step(&second, None).expect("pauses");
    assert_eq!((paused.0.frame_index, paused.1.playing, delay), (1, false, None));
    assert!(step(&paused, Some(1)).is_none(), "a paused window ignores its timer");
    let (last, delay) = step(&second, Some(1)).expect("reaches the end");
    assert_eq!((last.0.frame_index, last.1.playing, delay), (2, false, None));
    let (again, _) = step(&last, None).expect("restarts");
    assert_eq!((again.0.frame_index, again.1), (0, Playback { playing: true, generation: 2 }));
}

/// 🎞️ Over the mounted app: a picked frame is the one drawn and the one the Report marks, a press of play
/// arms a timer for the next frame, and neither edits the document.
#[semio_framework_async_macros::async_test]
async fn the_cursor_moves_the_frame_shown_and_every_window_without_a_document_edit() {
    let mut app = app().await;
    dispatch(&mut app, RemodelingCommand::SetActiveExample(SetActiveExample { example_id: semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::ID.into() })).await;
    let scene = app.snapshot().expect("snapshot");
    let stream = scene.streams.first().expect("stream").clone();
    let third = stream.frames[2].clone();
    let picked = dispatch(&mut app, RemodelingCommand::SetFrameCursor(SetFrameCursor { frame_ordinal: None, stream_id: Some(stream.id.clone()), frame_index: third.index })).await;
    assert!(!picked.edited_document(), "{:?}", picked.lanes);
    let frames = render_in_window(&mut app, REMODELING_PLAY_BODY_FRAMES, REMODELING_PLAY_WINDOW_FRAMES).await;
    let drawn: semio_plugin::Canvas2dScene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes(&frames).expect("frames scene");
    assert!(drawn.layers_json.contains(&format!("\"id\":\"{}\"", third.asset_id)), "the picked frame is drawn");
    let report = render_in_window(&mut app, "remodeling.play.report", "remodeling-report").await;
    let table: semio_plugin::TableScene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes(&report).expect("report scene");
    let rows: serde_json::Value = serde_json::from_str(&table.rows_json).expect("rows");
    let marked: Vec<u64> = rows.as_array().expect("rows").iter().filter(|row| row["current"] == "●").filter_map(|row| row["index"].as_u64()).collect();
    assert_eq!(marked, [u64::from(third.index)], "the Report marks the frame the cursor is on");
    let played = dispatch(&mut app, RemodelingCommand::PlayFrames(PlayFrames { window_id: None, playback: None })).await;
    assert!(!played.edited_document(), "{:?}", played.lanes);
    let timer = played.requested_effects.iter().find_map(|effect| match effect { semio_plugin::kernel::Effect::DispatchAction { action, delay_ms, .. } if action == "playFrames" => Some(*delay_ms), _ => None });
    assert!(timer.is_some_and(|delay| (33..=1_000).contains(&delay)), "{:?}", played.requested_effects);
    let ticked = dispatch(&mut app, RemodelingCommand::PlayFrames(PlayFrames { window_id: Some("remodeling-test-window".into()), playback: Some(1) })).await;
    assert!(!ticked.edited_document(), "{:?}", ticked.lanes);
    let frames = render_in_window(&mut app, REMODELING_PLAY_BODY_FRAMES, REMODELING_PLAY_WINDOW_FRAMES).await;
    let drawn: semio_plugin::Canvas2dScene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes(&frames).expect("frames scene");
    assert!(drawn.layers_json.contains(&format!("\"id\":\"{}\"", stream.frames[3].asset_id)), "the timer showed the next frame");
}

#[test]
fn a_frames_window_shows_the_picture_selected_elsewhere_and_else_its_own() {
    let own = RemodelingFrameCursor { stream_id: Some("a".into()), frame_index: 2 };
    assert_eq!(followed(&own, Some("b"), 7), RemodelingFrameCursor { stream_id: Some("b".into()), frame_index: 7 });
    assert_eq!(followed(&own, None, 7), own);
    let gallery = RemodelingFrameCursor { stream_id: Some(SHEET_STREAM.into()), frame_index: 1 };
    assert_eq!(followed(&gallery, Some("b"), 7), gallery);
}

/// 🎲️ A PNG no encoder can shrink, written by the third-party `png` crate.
fn noise_png(width: u32, height: u32) -> Vec<u8> {
    let mut state = 0x2545_f491_u32;
    let pixels: Vec<u8> = (0..width * height * 4).map(|_| { state ^= state << 13; state ^= state >> 17; state ^= state << 5; (state >> 24) as u8 }).collect();
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().expect("header").write_image_data(&pixels).expect("pixels");
    bytes
}

/// 📏️ Every case of the language-neutral fixture: the real reconciler admits the whole window, the picture keeps its
/// place on the canvas, and the `png` crate reads the picture that is sent.
#[test]
fn the_frames_window_stays_within_the_surface_limits_for_any_picture_and_overlay() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{durable_remodeling_asset, store_remodeling_asset, FrameRef, GcpObservation, GroundControlPoint, ImageAsset, MediaStream};
    let _guard = semio_ui_runtime::surface_reconcile_registry_test_guard();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📏️surface-bound.json")).expect("surface bound cases");
    for case in fixture["cases"].as_array().expect("cases") {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let name = case["name"].as_str().expect("name");
        let number = |key: &str| case[key].as_u64().expect("number") as u32;
        let (width, height) = (number("width"), number("height"));
        let asset = ImageAsset { mime: "image/png".into(), data: base64_codec::base64_standard_encode(noise_png(width, height)), width, height };
        let mut scene = default_remodeling_scene();
        let handle = store_remodeling_asset("picture", &asset);
        scene.durable_artifacts.cold_insert(handle.child_id.clone(), durable_remodeling_asset(&asset).expect("durable picture"));
        scene.assets.cold_insert("picture".to_string(), handle);
        scene.streams.push(MediaStream { id: "s".into(), frames: vec![FrameRef { index: 0, asset_id: "picture".into(), ..Default::default() }], ..Default::default() });
        scene.gcps = (0..number("observations")).map(|index| GroundControlPoint { id: format!("g{index}"), name: format!("point {index}"), observations: vec![GcpObservation { stream_id: "s".into(), frame_index: 0, pixel: [1.0, 1.0] }], ..Default::default() }).collect();
        let frame_cursor = RemodelingFrameCursor { stream_id: Some("s".into()), frame_index: 0 };
        let layers: serde_json::Value = serde_json::from_str(&render_layers(&scene, &frame_cursor)).expect("layers");
        let config = semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture::windows::frames::config::RemodelingFramesWindowConfig { frame_cursor };
        let node = render(&scene, &config, false, semio_plugin::Locale::En, &RemodelingLabels::NATIVE_EN).expect(name);
        if let Err(fault) = semio_ui_runtime_reconcile::fresh_surface_reconcile_usage("1:remodeling-frames", semio_plugin::built_to_component_tree(node)) {
            panic!("{name}: {fault:?}");
        }
        let records = layers.as_array().expect("records");
        let picture = records.first().unwrap_or_else(|| panic!("{name}: no picture"));
        let observations = &records[1..];
        let maximum = fixture["maxPublishedObservations"].as_u64().expect("overlay cap");
        assert_eq!(observations.is_empty(), number("observations") == 0, "{name}");
        assert!(observations.len() as u64 <= case["observations"].as_u64().unwrap().min(maximum), "{name}");
        for (index, record) in observations.iter().enumerate() {
            assert_eq!(record["id"], format!("gcp-observation-g{index}-0"), "{name}");
        }
        assert_eq!((picture["kind"].as_str(), picture["width"].as_f64(), picture["height"].as_f64()), (Some("image"), Some(f64::from(width)), Some(f64::from(height))), "{name}");
        let sent = picture["dataUrl"].as_str().and_then(|url| url.strip_prefix("data:image/png;base64,")).expect("data url");
        let decoder = png::Decoder::new(std::io::Cursor::new(base64_codec::base64_standard_decode(sent.as_bytes()).expect("base64")));
        let reader = decoder.read_info().expect("a PNG");
        assert_eq!(sent == asset.data, case["asStored"].as_bool().expect("asStored"), "{name}: {} x {}", reader.info().width, reader.info().height);
        assert!(reader.info().width <= width && reader.info().height <= height, "{name}");
    }
}

#[test]
fn selected_unplaced_photo_offers_explicit_pose_and_joint_estimation() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{FramePrior, CameraPose};
    use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::transient::RemodelingTransient;
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut scene = playback_scene();
    scene.streams[0].frames[0].asset_id = "photo".into();
    let cursor = RemodelingFrameCursor { stream_id: Some("clip".into()), frame_index: 0 };
    let config = semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture::windows::frames::config::RemodelingFramesWindowConfig { frame_cursor: cursor };
    let selected = RemodelingTransient { stream_id: Some("clip".into()), frame_index: 0, ..Default::default() };
    let describe = |scene: &_| format!("{:?}", render_inspected(scene, &config, false, &selected, semio_plugin::Locale::En, &RemodelingLabels::NATIVE_EN, None, None, None, false, false).unwrap());
    let unplaced = describe(&scene);
    assert!(unplaced.contains("setCameraPoseMode") && unplaced.contains("initialize") && unplaced.contains("toolRunStart") && unplaced.contains("reconstruction"), "{unplaced}");
    scene.frame_priors.push(FramePrior { asset_id: "photo".into(), pose: Some(CameraPose::default()), ..Default::default() });
    let placed = describe(&scene);
    assert!(placed.contains("setCameraPoseMode") && placed.contains("clear") && !placed.contains("initialize"), "{placed}");
}
