#[allow(unused_imports)] use semio_s_artifact_layout_layout_model::Frame;
#[allow(unused_imports)] use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[allow(unused_imports)] use semio_framework_value_derive::{FromValue, ToValue};
#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::add_frame::*;
use semio_s_artifact_layout_layout_editor_commands::{add_page::AddPage, patch_frame, patch_page, set_active_page::SetActivePage};
use semio_s_artifact_layout_layout_editor::unit_tests::context::{dispatch, dispatch_in, layout_app, PREVIEW_WINDOW};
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


#[semio_framework_async_macros::async_test]
async fn add_frame_from_preview_defaults_to_its_page_and_mints_a_fresh_identity() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("page-scope.json")).unwrap();
    let mut app = layout_app().await;
    dispatch_in(&mut app, LayoutCommand::SetActivePage(SetActivePage {
        page_id: contract["activePage"].as_str().unwrap().into(),
    }), PREVIEW_WINDOW).await;
    let mut seen: std::collections::BTreeSet<_> = app.snapshot().expect("projection")
        .pages.iter().flat_map(|page| page.frames.iter().map(|frame| frame.id().to_owned()))
        .collect();
    for row in contract["cases"].as_array().unwrap() {
        let before = app.snapshot().expect("committed projection");
        dispatch_in(&mut app, LayoutCommand::AddFrame(AddFrame {
            kind: "rect".into(), x: None, y: None,
            page_id: row["explicitPage"].as_str().map(str::to_owned),
        }), PREVIEW_WINDOW).await;
        let after = app.snapshot().expect("committed projection");
        for (old_page, page) in before.pages.iter().zip(&after.pages) {
            assert_eq!(page.id, old_page.id);
            if Some(page.id.as_str()) == row["expectedPage"].as_str() {
                assert_eq!(page.frames.len(), old_page.frames.len() + 1);
                let frame = page.frames.last().unwrap();
                assert!(frame.id().starts_with("frame-"));
                assert!(seen.insert(frame.id().to_owned()), "new frame id must be unique");
            } else {
                assert_eq!(page.frames, old_page.frames);
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn add_page_focuses_only_its_invoking_window_on_the_created_identity() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("page-scope.json")).unwrap();
    let scope = &contract["createPage"];
    let template_id = scope["templatePage"].as_str().unwrap();
    let blueprint_id = scope["blueprintPage"].as_str().unwrap();
    let mut app = layout_app().await;
    dispatch_in(&mut app, LayoutCommand::SetActivePage(SetActivePage {
        page_id: template_id.into(),
    }), PREVIEW_WINDOW).await;
    let width = scope["templateWidth"].as_f64().unwrap();
    dispatch_in(&mut app, LayoutCommand::PatchPage(patch_page::PatchPage {
        page_id: Some(template_id.into()), field: "width".into(), value: width.to_string(),
    }), PREVIEW_WINDOW).await;
    let before = app.snapshot().expect("committed projection");
    let template = before.pages.iter().find(|page| page.id == template_id).unwrap();
    assert_eq!(template.width, width);
    let blueprint = before.pages.iter().find(|page| page.id == blueprint_id).unwrap();
    dispatch_in(&mut app, LayoutCommand::AddPage(AddPage {}), PREVIEW_WINDOW).await;
    let after_create = app.snapshot().expect("committed projection");
    assert_eq!(after_create.pages.len(), before.pages.len() + 1);
    let created = after_create.pages.last().unwrap();
    assert!(created.id.starts_with(scope["idPrefix"].as_str().unwrap()));
    assert_eq!((created.width, created.height), (template.width, template.height));
    let created_id = created.id.clone();
    let unnamed_frame = || LayoutCommand::AddFrame(AddFrame {
        kind: "rect".into(), x: None, y: None, page_id: None,
    });
    dispatch_in(&mut app, unnamed_frame(), PREVIEW_WINDOW).await;
    let after_preview = app.snapshot().expect("committed projection");
    assert_eq!(after_preview.pages.iter().find(|page| page.id == created_id).unwrap().frames.len(), 1);
    assert_eq!(after_preview.pages.iter().find(|page| page.id == blueprint_id).unwrap().frames, blueprint.frames);
    dispatch(&mut app, unnamed_frame()).await;
    let after_blueprint = app.snapshot().expect("committed projection");
    assert_eq!(after_blueprint.pages.iter().find(|page| page.id == created_id).unwrap().frames.len(), 1);
    assert_eq!(after_blueprint.pages.iter().find(|page| page.id == blueprint_id).unwrap().frames.len(), blueprint.frames.len() + 1);

    dispatch(&mut app, LayoutCommand::PatchPage(patch_page::PatchPage {
        page_id: Some(template_id.into()), field: "delete".into(), value: String::new(),
    })).await;
    let after_delete = app.snapshot().expect("committed projection");
    assert!(!after_delete.pages.iter().any(|page| page.id == template_id));
    dispatch_in(&mut app, LayoutCommand::AddPage(AddPage {}), PREVIEW_WINDOW).await;
    let after_recreate = app.snapshot().expect("committed projection");
    assert_eq!(after_recreate.pages.len(), after_delete.pages.len() + 1);
    let next = after_recreate.pages.last().unwrap();
    assert_ne!(next.id, created_id);
    assert!(after_recreate.pages.iter().any(|page| page.id == created_id));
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
