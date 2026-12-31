use super::*;

#[test]
fn gallery_quick_actions_target_the_photo_without_changing_the_cursor() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, durable_remodeling_asset, store_remodeling_asset, EXCLUDED_PHOTOS_ASSET_ID, EXCLUDED_PHOTOS_MIME};
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️quick-action.json")).unwrap();
    let stream = law["stream"].as_str().unwrap();
    let cases = law["frames"].as_array().unwrap();
    let mut scene = default_remodeling_scene();
    scene.streams.push(MediaStream { id: stream.into(), frames: cases.iter().map(|case| FrameRef { index: case["index"].as_u64().unwrap() as u32, asset_id: case["asset"].as_str().unwrap().into(), ..Default::default() }).collect(), ..Default::default() });
    let text = cases.iter().filter(|case| case["excluded"] == true).map(|case| case["asset"].as_str().unwrap()).collect::<Vec<_>>().join("\n");
    let asset = ImageAsset { mime: EXCLUDED_PHOTOS_MIME.into(), data: base64_codec::base64_standard_encode(text.as_bytes()), ..Default::default() };
    let handle = store_remodeling_asset(EXCLUDED_PHOTOS_ASSET_ID, &asset);
    scene.durable_artifacts.cold_insert(handle.child_id.clone(), durable_remodeling_asset(&asset).unwrap());
    scene.assets.cold_insert(EXCLUDED_PHOTOS_ASSET_ID.into(), handle);
    let pictures: Vec<_> = frames_on_sheet_page(&scene, 0).collect();
    for (locale, labels, language) in [(semio_plugin::Locale::En, &RemodelingLabels::NATIVE_EN, "en"), (semio_plugin::Locale::De, &RemodelingLabels::NATIVE_DE, "de")] {
        let layers = sheet_layers(&scene, 0, &pictures, &Default::default(), 0, locale, labels);
        let records: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_string(&semio_framework_pack_json::array(layers))).unwrap();
        let cards: Vec<_> = records.as_array().unwrap().iter().filter(|row| row["kind"] == "image").collect();
        for (card, case) in cards.into_iter().zip(cases) {
            assert_eq!(card["quickAction"]["label"], case[language]);
            assert_eq!(card["quickAction"]["action"], "togglePhoto");
            assert_eq!(card["quickAction"]["args"]["streamId"], stream);
            assert_eq!(card["quickAction"]["args"]["assetId"], case["asset"]);
            assert_eq!(card["activate"]["args"]["frameIndex"].as_f64(), case["index"].as_f64());
        }
    }
}

#[test]
fn the_sheet_places_every_picture_on_a_centred_grid() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🗂️sheet.json")).expect("sheet fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let number = |key: &str| case[key].as_u64().expect("number") as usize;
        let centre = [case["centre"][0].as_f64().expect("x"), case["centre"][1].as_f64().expect("y")];
        assert_eq!(sheet_cell(number("at"), number("count")), centre, "{case}");
    }
}

#[test]
fn the_gallery_pages_across_streams_without_dropping_frames() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, FrameRef};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🗂️sheet.json")).expect("sheet fixture");
    for case in fixture["pages"].as_array().expect("pages") {
        let mut scene = default_remodeling_scene();
        let mut next = 0;
        for (stream, count) in case["streams"].as_array().expect("streams").iter().enumerate() {
            let count = count.as_u64().expect("frames") as u32;
            let frames = (next..next + count).map(|index| FrameRef { index, ..Default::default() }).collect();
            scene.streams.push(MediaStream { id: format!("stream-{stream}"), frames, ..Default::default() });
            next += count;
        }
        let cursor = RemodelingFrameCursor { stream_id: Some(SHEET_STREAM.into()), frame_index: case["requested"].as_u64().expect("page") as u32 };
        let (page, _, _) = sheet_page(&scene, &cursor);
        let pictures: Vec<_> = sheet_page_frames(&scene, &cursor).collect();
        for (_, stream, frame) in &pictures {
            let selected = RemodelingFrameCursor { stream_id: Some(stream.id.clone()), frame_index: frame.index };
            assert_eq!(sheet_page_of_frame(&scene, &selected), page, "{case}");
        }
        let layers = sheet_layers(&scene, page, &pictures, &Default::default(), 0, semio_plugin::Locale::En, &RemodelingLabels::NATIVE_EN);
        let layers = semio_framework_pack_json::to_string(&semio_framework_pack_json::array(layers));
        let layers: serde_json::Value = serde_json::from_str(&layers).expect("layers");
        let indices: Vec<_> = layers.as_array().expect("records").iter().filter(|row| row["kind"] == "image").map(|row| row["activate"]["args"]["frameIndex"].as_f64().expect("frame") as u64).collect();
        assert_eq!(indices, (case["first"].as_u64().expect("first")..=case["last"].as_u64().expect("last")).collect::<Vec<_>>(), "{case}");
    }
}

#[test]
fn the_canvas_frames_the_whole_picture_and_the_whole_sheet() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("📐️framing.json")).expect("framing fixture");
    let bounds = |case: &serde_json::Value| -> Vec<f64> { case["bounds"].as_array().expect("bounds").iter().map(|value| value.as_f64().expect("number")).collect() };
    for case in fixture["pictures"].as_array().expect("pictures") {
        assert_eq!(picture_bounds(case["width"].as_f64().expect("width"), case["height"].as_f64().expect("height")).to_vec(), bounds(case), "{case}");
    }
    for case in fixture["sheets"].as_array().expect("sheets") {
        assert_eq!(sheet_bounds(case["count"].as_u64().expect("count") as usize).to_vec(), bounds(case), "{case}");
    }
}

#[test]
fn gallery_manifest_puts_cards_before_independently_addressed_previews() {
    let cards = r#"[{"kind":"meta","gallery":"All photos"},{"kind":"image","id":"s:7","label":"Photo","activate":{"action":"setFrameCursor","args":{"streamId":"s","frameIndex":7}}}]"#;
    let groups = gallery_manifest_groups(cards, 2, vec![("s:7".into(), "data:image/png;base64,AA==".into())]);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].name, "meta:cards");
    let records: serde_json::Value = serde_json::from_str(&format!("[{}]", groups[0].records)).unwrap();
    assert_eq!(records[1]["activate"]["args"]["frameIndex"], 7);
    assert!(records[1].get("dataUrl").is_none());
    let preview: serde_json::Value = serde_json::from_str(&groups[1].records).unwrap();
    assert_eq!(preview["kind"], "gallery-preview");
    assert_eq!(preview["photoId"], "s:7");
    assert_eq!(preview["dataUrl"], "data:image/png;base64,AA==");
}

#[test]
fn gallery_page_locator_matches_neutral_stream_boundaries() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, FrameRef};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️page-locator.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut scene = default_remodeling_scene();
        for (stream, count) in case["counts"].as_array().unwrap().iter().enumerate() {
            scene.streams.push(MediaStream { id: stream.to_string(), frames: (0..count.as_u64().unwrap() as u32).map(|index| FrameRef { index, ..Default::default() }).collect(), ..Default::default() });
        }
        let cursor = RemodelingFrameCursor { stream_id: Some(SHEET_STREAM.into()), frame_index: case["page"].as_u64().unwrap() as u32 };
        let observed: Vec<_> = sheet_page_frames(&scene, &cursor).map(|(_, stream, frame)| [stream.id.parse::<u32>().unwrap(), frame.index]).collect();
        let expected: Vec<[u32; 2]> = serde_json::from_value(case["expected"].clone()).unwrap();
        assert_eq!(observed, expected);
    }
}

#[test]
fn restored_frame_detail_edits_the_pose_for_the_photo_it_displays() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, CameraPose, FramePrior};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️run-status.json")).unwrap();
    let fixture = &fixture["restored"];
    let stream_id = fixture["streamId"].as_str().unwrap();
    let asset_id = fixture["assetId"].as_str().unwrap();
    let index = fixture["frameIndex"].as_u64().unwrap() as u32;
    let position: [f64; 3] = serde_json::from_value(fixture["position"].clone()).unwrap();
    let mut scene = default_remodeling_scene();
    scene.streams.push(MediaStream { id: stream_id.into(), frames: vec![FrameRef { asset_id: asset_id.into(), index, ..Default::default() }], ..Default::default() });
    let config = RemodelingFramesWindowConfig { frame_cursor: RemodelingFrameCursor { stream_id: Some(stream_id.into()), frame_index: index } };
    assert!(camera_position_measure(&scene, &config, semio_plugin::Locale::En).is_none());
    scene.frame_priors.push(FramePrior { asset_id: asset_id.into(), pose: Some(CameraPose { position, ..Default::default() }), ..Default::default() });
    let Some(WindowMeasure::Group { children, .. }) = camera_position_measure(&scene, &config, semio_plugin::Locale::En) else { panic!("camera coordinates are missing"); };
    let axes: Vec<String> = serde_json::from_value(fixture["axes"].clone()).unwrap();
    assert_eq!(children.len(), axes.len());
    for ((measure, axis), expected) in children.into_iter().zip(axes).zip(position) {
        let WindowMeasure::Number { id, value, on_change, .. } = measure else { panic!("camera coordinate is missing"); };
        assert!(id.ends_with(&format!(".{axis}")));
        assert_eq!(value, expected);
        let action = format!("{on_change:?}");
        assert!(action.contains("setCameraPosition") && action.contains(asset_id) && action.contains(stream_id));
    }
    assert!(camera_position_measure(&scene, &RemodelingFramesWindowConfig::default(), semio_plugin::Locale::En).is_none());
}

#[test]
fn frame_detail_shows_running_controls_instead_of_duplicate_start() {
    use crate::editor::remodeling::modes::model::windows::model::run_view::RunState;
    use semio_s_artifact_remodel_remodeling_session::editor::remodeling::reconstruction_session::ToolRunState;
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, FrameRef};
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️run-status.json")).unwrap();
    let mut scene = default_remodeling_scene();
    scene.streams.push(MediaStream { id: "s".into(), frames: vec![FrameRef { asset_id: "photo".into(), index: 0, ..Default::default() }], ..Default::default() });
    let cursor = RemodelingFrameCursor { stream_id: Some("s".into()), frame_index: 0 };
    let config = RemodelingFramesWindowConfig { frame_cursor: cursor };
    let chosen = RemodelingTransient::default();
    for case in fixture["cases"].as_array().unwrap() {
        let run = case["state"].as_str().map(|state| RunState { tool_id: case["tool"].as_str().unwrap(), state: ToolRunState::parse(state).unwrap(), progress: None, ending: None });
        let result = render_inspected(&scene, &config, false, &chosen, semio_plugin::Locale::En, &RemodelingLabels::NATIVE_EN, None, None, run, case["importing"].as_bool().unwrap(), case["transaction"].as_bool().unwrap()).unwrap();
        let text = format!("{result:?}");
        assert_eq!(text.contains("toolRunStart"), case["start"].as_bool().unwrap(), "{case}: {text}");
        assert!(text.contains("setCameraPoseMode"), "{case}: {text}");
        if let Some(expected) = case["contains"].as_str() { assert!(text.contains(expected), "{case}: {text}"); }
        assert_eq!(text.contains("Camera position estimation failed"), case["id"] == "faulted", "{case}: {text}");
        if let Some(expected) = case["containsDe"].as_str() {
            let german = render_inspected(&scene, &config, false, &chosen, semio_plugin::Locale::De, &RemodelingLabels::NATIVE_DE, None, None, run, false, false).unwrap();
            assert!(format!("{german:?}").contains(expected), "{case}: {german:?}");
        }
    }
}

#[test]
fn visible_shot_quality_matches_authored_and_recovered_frame_facts() {
    use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::guidance::facts_of;
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{CameraTrajectory, MediaStream, QcReportSnapshot};
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️visible-shot-quality.json")).unwrap();
    let streams: Vec<MediaStream> = serde_json::from_value(law["streams"].clone()).unwrap();
    let visible: Vec<(usize, u32)> = serde_json::from_value(law["visible"].clone()).unwrap();
    for case in law["cases"].as_array().unwrap() {
        let mut scene = RemodelingSnapshot::default();
        scene.streams = streams.clone();
        let pictures: Vec<_> = visible.iter().map(|&(ordinal, index)| {
            let stream = &scene.streams[ordinal];
            (ordinal, stream, stream.frames.iter().find(|frame| frame.index == index).unwrap())
        }).collect();
        scene.results.trajectory = Some(CameraTrajectory { poses: serde_json::from_value(case["cameras"].clone()).unwrap() });
        scene.results.qc = Some(QcReportSnapshot { warnings: serde_json::from_value(case["warnings"].clone()).unwrap(), ..Default::default() });
        let expected: Vec<[bool; 3]> = serde_json::from_value(case["expected"].clone()).unwrap();
        let selected = visible_frame_quality(&scene, &pictures);
        let complete = facts_of(&scene);
        assert_eq!(selected.len(), visible.len());
        for ((ordinal, index), expected) in visible.iter().copied().zip(expected) {
            let targeted = selected[&(scene.streams[ordinal].id.as_str(), index)];
            let stream = &complete.streams[ordinal];
            assert_eq!([targeted.blurred, targeted.unreadable, targeted.unplaced], expected, "{}", case["name"]);
            assert_eq!([stream.blurred.contains(&index), stream.unreadable.contains(&index), stream.unplaced.contains(&index)], expected, "{}", case["name"]);
        }
    }
}

#[test]
fn empty_and_gallery_keep_import_and_run_status_visible() {
    use crate::editor::remodeling::modes::model::windows::model::run_view::RunState;
    use semio_s_artifact_remodel_remodeling_session::editor::remodeling::reconstruction_session::ToolRunState;
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, FrameRef};
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️run-status.json")).unwrap();
    for case in fixture["surfaces"].as_array().unwrap() {
        let mut scene = default_remodeling_scene();
        let sheet = case["scope"] == "sheet";
        if sheet { scene.streams.push(MediaStream { id: "s".into(), frames: vec![FrameRef { asset_id: "photo".into(), index: 0, ..Default::default() }], ..Default::default() }); }
        let config = RemodelingFramesWindowConfig { frame_cursor: if sheet { RemodelingFrameCursor { stream_id: Some(SHEET_STREAM.into()), frame_index: 0 } } else { RemodelingFrameCursor::default() } };
        let state = case["state"].as_str().unwrap();
        let importing = state == "importing";
        let transaction = importing || state == "faulted-editing";
        let run = match state {
            "running" | "paused" | "complete" | "finalizing" | "aborting" | "finalized" | "aborted" | "faulted" => Some(RunState { tool_id: "reconstruction", state: ToolRunState::parse(state).unwrap(), progress: None, ending: None }),
            "faulted-editing" => Some(RunState { tool_id: "reconstruction", state: ToolRunState::Faulted, progress: None, ending: None }),
            _ => None,
        };
        let render = |locale, labels| render_inspected(&scene, &config, false, &RemodelingTransient::default(), locale, labels, None, None, run, importing, transaction).unwrap();
        let text = format!("{:?}", render(semio_plugin::Locale::En, &RemodelingLabels::NATIVE_EN));
        assert_eq!(text.contains("toolRunStart"), case["retry"].as_bool().unwrap(), "{case}: {text}");
        assert_eq!(text.contains("Retry camera position estimation"), case["retry"].as_bool().unwrap(), "{case}: {text}");
        assert_eq!(text.contains("importFrames"), case["importStarters"].as_bool().unwrap(), "{case}: {text}");
        assert_eq!(text.contains("importVideo"), case["importStarters"].as_bool().unwrap(), "{case}: {text}");
        if let Some(expected) = case["contains"].as_str() { assert!(text.contains(expected), "{case}: {text}"); }
        if let Some(absent) = case["absent"].as_str() { assert!(!text.contains(absent), "{case}: {text}"); }
        if let Some(expected) = case["containsDe"].as_str() {
            let german = format!("{:?}", render(semio_plugin::Locale::De, &RemodelingLabels::NATIVE_DE));
            assert!(german.contains(expected), "{case}: {german}");
        }
    }
}

#[test]
fn sparse_frame_slider_positions_preserve_exact_frame_ids() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️frame-position.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let frames = case["indices"].as_array().unwrap().iter().map(|index| FrameRef { index: index.as_u64().unwrap() as u32, ..Default::default() }).collect();
        let stream = MediaStream { id: "source".into(), frames, ..Default::default() };
        let mut scene = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene();
        scene.streams.push(stream);
        let index = case["from"].as_u64().unwrap() as u32;
        let config = RemodelingFramesWindowConfig { frame_cursor: RemodelingFrameCursor { stream_id: Some("source".into()), frame_index: index } };
        let measures = window_measures(&scene, &config, &RemodelingLabels::NATIVE_EN);
        let WindowMeasure::Slider { value, max, on_change, .. } = &measures[1] else { panic!("frame slider missing") };
        assert_eq!(*value as usize, scene.streams[0].frames.iter().position(|frame| frame.index == index).unwrap());
        assert_eq!(*max as usize, scene.streams[0].frames.len() - 1);
        assert!(format!("{on_change:?}").contains("frameOrdinal"));
        assert_eq!(frame_index_at(&scene.streams[0], case["position"].as_u64().unwrap() as usize), Some(case["expected"].as_u64().unwrap() as u32));
        assert_eq!(frame_index_at(&scene.streams[0], scene.streams[0].frames.len()), None);
    }
}
