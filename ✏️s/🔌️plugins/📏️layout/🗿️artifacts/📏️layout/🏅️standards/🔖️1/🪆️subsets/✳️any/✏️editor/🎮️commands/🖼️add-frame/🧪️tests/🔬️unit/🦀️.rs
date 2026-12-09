#[allow(unused_imports)] use semio_s_artifact_layout_layout_model::Frame;
#[allow(unused_imports)] use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[allow(unused_imports)] use semio_framework_value_derive::{FromValue, ToValue};
#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::add_frame::{self, *};
use semio_s_artifact_layout_layout_editor_commands::{add_page::{self, AddPage}, patch_frame, patch_page, set_active_page::SetActivePage};
use semio_s_artifact_layout_layout_editor_commands::config::{LayoutConfig, LayoutConfigMutation};
use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_plugin::HistoryView;
use semio_s_artifact_layout_layout_editor::unit_tests::context::{dispatch, dispatch_in, dispatch_refused_in, layout_app, PREVIEW_WINDOW};
use semio_s_artifact_layout_layout_editor::LayoutCommand;

#[semio_framework_async_macros::async_test]
async fn add_frame_action_appends_rect() {
    let mut app = layout_app().await;
    let before = app.snapshot().expect("projection").pages[0].frames.len();
    dispatch(&mut app, LayoutCommand::AddFrame(AddFrame { kind: "rect".into(), x: None, y: None, page_id: None })).await;
    assert_eq!(app.snapshot().expect("projection").pages[0].frames.len(), before + 1);
}

#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trips_add_frame() {
    let mut app = layout_app().await;
    let before = app.snapshot().expect("projection").pages[0].frames.len();
    semio_plugin::artifact_app_laws::assert_undo_redo_round_trip(&mut app.0, LayoutCommand::AddFrame(AddFrame { kind: "rect".into(), x: None, y: None, page_id: None }), |app| app.snapshot().expect("projection").pages[0].frames.len(), before, before + 1, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}


fn authoring_view<'a>(document: &'a LayoutSnapshot, history: &'a HistoryView) -> ArtifactView<'a, LayoutSnapshot> {
    let operation = semio_plugin::AppOperationContext {
        app_instance_id: 1,
        parent_document_id: "layout-a".into(),
        operation_id: 1,
        generation: 1,
        canonical_base_revision: [0; 32],
        retained: Default::default(),
        authoring_seed: "local:clock-17".into(),
    };
    ArtifactView::with_operation(document, history, operation)
}

fn fault_code(result: Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault>) -> String {
    result.err().expect("the command is refused").code.as_str().to_owned()
}

#[test]
fn page_commands_resolve_their_page_from_payload_or_document_never_from_a_window() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("page-scope.json")).unwrap();
    let document = default_document();
    let history = HistoryView::empty();
    let doc = authoring_view(&document, &history);
    let config = LayoutConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let wanted = |row: &serde_json::Value, key: &str| row[key].as_str().map(str::to_owned);
    for row in contract["addFrame"].as_array().unwrap() {
        let result = add_frame::handle(&AddFrame { kind: "rect".into(), x: None, y: None, page_id: wanted(row, "page") }, &doc, &cfg);
        match wanted(row, "fault") {
            Some(code) => assert_eq!(fault_code(result), code, "{}", row["name"]),
            None => assert!(matches!(&result.expect("accepted").artifact_mutations[..], [.., LayoutMutation::CreateFrame(created)] if Some(&created.page_id) == wanted(row, "expectedPage").as_ref()), "{}", row["name"]),
        }
    }
    for row in contract["addPage"].as_array().unwrap() {
        let result = add_page::handle(&AddPage { after_page_id: wanted(row, "after") }, &doc, &cfg);
        match wanted(row, "fault") {
            Some(code) => assert_eq!(fault_code(result), code, "{}", row["name"]),
            None => {
                let emit = result.expect("accepted");
                let [LayoutMutation::CreatePage(created)] = &emit.artifact_mutations[..] else { panic!("one page is created: {}", row["name"]) };
                let expected = match &row["expectedIndex"] { serde_json::Value::String(_) => document.pages.len(), index => index.as_u64().unwrap() as usize };
                assert_eq!(created.index, Some(expected), "{}", row["name"]);
                let template = match row["template"].as_str().unwrap() { "last" => document.pages.last().unwrap(), id => document.pages.iter().find(|page| page.id == id).unwrap() };
                assert_eq!((created.page.width, created.page.height, &created.page.spread_id), (template.width, template.height, &template.spread_id), "{}", row["name"]);
            }
        }
    }
    for row in contract["patchPage"].as_array().unwrap() {
        let result = patch_page::handle(&patch_page::PatchPage { page_id: wanted(row, "page"), field: "width".into(), value: "300".into() }, &doc, &cfg);
        assert_eq!(fault_code(result), wanted(row, "fault").unwrap(), "{}", row["name"]);
    }
    for row in contract["patchFrame"].as_array().unwrap() {
        let result = patch_frame::handle(&patch_frame::PatchFrame { frame_id: wanted(row, "frame").unwrap(), page_id: wanted(row, "page"), field: "x".into(), value: "7".into() }, &doc, &cfg);
        match wanted(row, "fault") {
            Some(code) => assert_eq!(fault_code(result), code, "{}", row["name"]),
            None => assert!(matches!(&result.expect("accepted").artifact_mutations[..], [LayoutMutation::MoveFrame(moved)] if Some(&moved.page_id) == wanted(row, "expectedPage").as_ref()), "{}", row["name"]),
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn a_page_less_palette_or_shortcut_command_acts_on_the_page_its_invoking_window_shows() {
    let mut app = layout_app().await;
    dispatch(&mut app, LayoutCommand::SetActivePage(SetActivePage { page_id: "page-2".into() })).await;
    let before = app.snapshot().expect("projection");
    dispatch(&mut app, LayoutCommand::AddFrame(AddFrame { kind: "rect".into(), x: None, y: None, page_id: None })).await;
    let after = app.snapshot().expect("projection");
    assert_eq!(after.pages[1].frames.len(), before.pages[1].frames.len() + 1, "the shown page receives the frame");
    assert_eq!(after.pages[0].frames, before.pages[0].frames);
    dispatch(&mut app, LayoutCommand::AddFrame(AddFrame { kind: "rect".into(), x: None, y: None, page_id: Some("page-1".into()) })).await;
    let named = app.snapshot().expect("projection");
    assert_eq!(named.pages[0].frames.len(), before.pages[0].frames.len() + 1, "an explicit page wins over the window");
    dispatch(&mut app, LayoutCommand::AddPage(AddPage { after_page_id: None })).await;
    let created = app.snapshot().expect("projection");
    assert_eq!(created.pages.len(), before.pages.len() + 1);
    assert_eq!((created.pages[0].id.as_str(), created.pages[1].id.as_str()), ("page-1", "page-2"));
    dispatch(&mut app, LayoutCommand::SetActivePage(SetActivePage { page_id: "page-1".into() })).await;
    dispatch(&mut app, LayoutCommand::AddPage(AddPage { after_page_id: None })).await;
    let after_first = app.snapshot().expect("projection");
    assert_eq!(after_first.pages[1].id.as_str() == "page-2", false, "a new page follows the shown page 1");
    assert_eq!(after_first.pages[0].id, "page-1");
}

#[semio_framework_async_macros::async_test]
async fn authoring_verbs_addressed_to_a_preview_window_change_nothing() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("page-scope.json")).unwrap();
    let mut app = layout_app().await;
    let before = app.snapshot().expect("projection");
    for verb in contract["windows"]["previewRefused"].as_array().unwrap() {
        let command = match verb.as_str().unwrap() {
            "addFrame" => LayoutCommand::AddFrame(AddFrame { kind: "rect".into(), x: None, y: None, page_id: Some("page-1".into()) }),
            "addPage" => LayoutCommand::AddPage(AddPage { after_page_id: None }),
            "patchPage" => LayoutCommand::PatchPage(patch_page::PatchPage { page_id: Some("page-1".into()), field: "width".into(), value: "731".into() }),
            "patchFrame" => LayoutCommand::PatchFrame(patch_frame::PatchFrame { frame_id: "frame-1".into(), page_id: Some("page-1".into()), field: "x".into(), value: "80".into() }),
            other => panic!("unlisted verb {other}"),
        };
        dispatch_refused_in(&mut app, command, PREVIEW_WINDOW, "layout.window.blueprint-required").await;
        assert_eq!(app.snapshot().expect("projection"), before, "{verb} addressed to a preview window changes the document");
    }
}

#[test]
fn add_frame_operation_identity_agrees_with_neutral_hash_fixture() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("page-scope.json")).unwrap();
    for row in contract["ids"].as_array().unwrap() {
        let context = semio_plugin::AppOperationContext {
            app_instance_id: 1,
            parent_document_id: row["document"].as_str().unwrap().into(),
            operation_id: 1,
            generation: 1,
            canonical_base_revision: [0; 32],
            retained: Default::default(),
            authoring_seed: row["seed"].as_str().unwrap().into(),
        };
        let expected = row["expected"].as_str().unwrap();
        assert_eq!(context.entity_id("frame", "add-frame").unwrap(), expected);
    }
}

#[semio_framework_async_macros::async_test]
async fn patch_page_supports_margins_and_columns() {
    let mut app = layout_app().await;
    for (field, value) in [("marginTop", 60.0), ("marginRight", 40.0), ("marginBottom", 60.0), ("marginLeft", 40.0), ("columnsGutter", 18.0)] {
        dispatch(&mut app, LayoutCommand::PatchPage(patch_page::PatchPage { page_id: Some("page-1".into()), field: field.into(), value: value.to_string() })).await;
        let page = app.snapshot().expect("projection").pages.into_iter().find(|page| page.id == "page-1").expect("page-1");
        let applied = match field {
            "marginTop" => page.margins.top,
            "marginRight" => page.margins.right,
            "marginBottom" => page.margins.bottom,
            "marginLeft" => page.margins.left,
            "columnsGutter" => page.columns.gutter,
            other => panic!("unhandled field {other}"),
        };
        assert!((applied - value).abs() < 1e-9, "field {field} should apply, got {applied}");
    }
    dispatch(&mut app, LayoutCommand::PatchPage(patch_page::PatchPage { page_id: Some("page-1".into()), field: "columnsCount".into(), value: "3".into() })).await;
    let page = app.snapshot().expect("projection").pages.into_iter().find(|page| page.id == "page-1").unwrap();
    assert_eq!(page.columns.count, 3);
}

#[semio_framework_async_macros::async_test]
async fn patch_frame_supports_rect_fill_and_stroke() {
    let mut app = layout_app().await;
    dispatch(&mut app, LayoutCommand::AddFrame(AddFrame { kind: "rect".into(), x: None, y: None, page_id: None })).await;
    let frame_id = app.snapshot().expect("projection").pages[0].frames.last().unwrap().id().to_owned();
    dispatch(&mut app, LayoutCommand::PatchFrame(patch_frame::PatchFrame { frame_id: frame_id.clone(), page_id: Some("page-1".into()), field: "fill".into(), value: "0.5, 0.4, 0.3, 1".into() })).await;
    let doc = app.snapshot().expect("projection");
    let frame = doc.pages[0].frames.iter().find(|frame| frame.id() == frame_id).unwrap();
    let Frame::Rect { fill, .. } = frame else { panic!("expected rect frame") };
    assert_eq!(fill.unwrap(), [0.5, 0.4, 0.3, 1.0]);
}

#[semio_framework_async_macros::async_test]
async fn patch_frame_supports_text_story_content_and_wrap_mode() {
    let mut app = layout_app().await;
    dispatch(&mut app, LayoutCommand::PatchFrame(patch_frame::PatchFrame { frame_id: "frame-text-1".into(), page_id: Some("page-1".into()), field: "storyContent".into(), value: "Edited story body.".into() })).await;
    let story = app.snapshot().expect("projection").stories.into_iter().find(|story| story.id == "story-1").unwrap();
    assert_eq!(story.content, "Edited story body.");

    dispatch(&mut app, LayoutCommand::PatchFrame(patch_frame::PatchFrame { frame_id: "frame-text-1".into(), page_id: Some("page-1".into()), field: "wrapMode".into(), value: "contour".into() })).await;
    let doc = app.snapshot().expect("projection");
    let frame = doc.pages[0].frames.iter().find(|frame| frame.id() == "frame-text-1").unwrap();
    let Frame::Text { wrap_mode, .. } = frame else { panic!("expected text frame") };
    assert_eq!(wrap_mode, "contour");
}

#[semio_framework_async_macros::async_test]
async fn patch_frame_supports_image_link_path() {
    let mut app = layout_app().await;
    dispatch(&mut app, LayoutCommand::PatchFrame(patch_frame::PatchFrame { frame_id: "frame-image-1".into(), page_id: Some("page-1".into()), field: "linkPath".into(), value: "assets/updated.png".into() })).await;
    let link = app.snapshot().expect("projection").links.into_iter().find(|link| link.id == "link-missing").unwrap();
    assert_eq!(link.path, "assets/updated.png");
}
