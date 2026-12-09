use semio_s_artifact_layout_layout_editor_panels::focus_preflight_issue::*;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::config_record::LayoutFraming;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::zoom::{frame_extent, PADDING};
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_WINDOW_BLUEPRINT;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::config::{LayoutWindowConfigMutation, LayoutWindowConfigPatch};
use semio_plugin::{ArtifactView, ConfigView};
use semio_s_artifact_layout_layout_editor::unit_tests::context::{dispatch, layout_app, layout_app_with_registry};
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::config::LayoutBlueprintWindowConfigOwner;
use semio_s_artifact_layout_layout_editor::LayoutCommand;
use semio_s_artifact_layout_layout_editor_commands::LAYOUT_INTERACTION_ELEMENTS;
use semio_framework::kernel::Effect;
use semio_s_artifact_layout_layout_model::LayoutBounds;
use semio_plugin::{artifact_app_laws, ActionMeta, PluginApp, ViewModel, ViewWindowInstance, WindowConfigOwner};

/// 🕹️ Ticket 26/09/16/INPUT-CAUSALITY-LEDGER §2 C: the `interactionSelect` this command emits as an
/// `Effect::DispatchAction` is folded in-reactor by the typed-operation ladder, so the witness is
/// the selection state once the retained publication settles. That needs everything the plugin
/// host supplies and the bare `dispatch` helper does not: the manifest registry (the verb is a
/// `Migrated` row there), a bound live instance, a `ViewModel` naming the Blueprint window the
/// command addresses (the retained work's `extent` refuses a command without one), and the host's
/// settle protocol (`settle_registered_typed_operation`) — exactly `🧪️tests/🔬️window`'s
/// recipe. Fails-before: the effect rode the receipt's `effects` to the host and selection landed
/// one guest round trip later.
#[semio_framework_async_macros::async_test]
async fn focus_preflight_issue_selects_the_object_inline_and_sets_active_page() {
    let mut app = layout_app_with_registry().await;
    let view = ViewModel { window_instances: vec![ViewWindowInstance { id: "layout-blueprint".into(), window_kind_id: LayoutBlueprintWindowConfigOwner::WINDOW_KIND_ID.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let meta = ActionMeta { view_state: view.for_window_instance("layout-blueprint").map(std::sync::Arc::new), ..artifact_app_laws::meta("local") };
    app.bind_instance_id(meta.instance_id).await;
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &LayoutCommand::FocusPreflightIssue(FocusPreflightIssue { object_id: Some("frame-1".into()), page_id: Some("page-2".into()) }), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
    let receipt = artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("retained publication settles");
    assert!(!receipt.effects.iter().any(|effect| matches!(effect, Effect::DispatchAction { .. })), "interactionSelect is folded in-reactor, never handed to the host: {:?}", receipt.effects);
    let selected = app.interaction_state().await.selection.get(LAYOUT_INTERACTION_ELEMENTS).map(|selection| selection.ids.clone()).unwrap_or_default();
    assert_eq!(selected, vec!["frame-1".to_string()], "the focused object is selected inside the carrying operation");
    app.close_fixture();
}

#[semio_framework_async_macros::async_test]
async fn focus_preflight_issue_without_an_object_id_only_sets_active_page() {
    let mut app = layout_app().await;
    let result = dispatch(&mut app, LayoutCommand::FocusPreflightIssue(FocusPreflightIssue { object_id: None, page_id: Some("page-2".into()) })).await;
    assert!(result.requested_effects.is_empty(), "no object id means no select effect");
}

#[test]
fn an_issue_that_names_no_frame_or_page_is_a_coded_fault() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let config = semio_s_artifact_layout_layout_editor_commands::config::LayoutConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    for (object_id, page_id) in [(None, None), (Some("missing"), None), (None, Some("missing")), (Some("missing"), Some("missing"))] {
        let payload = FocusPreflightIssue { object_id: object_id.map(Into::into), page_id: page_id.map(Into::into) };
        assert_eq!(handle(&payload, &doc, &cfg).err().expect("no target").code.as_str(), "layout.preflight.issue-unknown");
    }
    assert!(handle(&FocusPreflightIssue { object_id: Some("frame-1".into()), page_id: None }, &doc, &cfg).is_ok());
}

#[test]
fn rotated_issue_framing_matches_the_python_oracle_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️fit-camera.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let bounds = &case["bounds"];
        let extent = frame_extent(&LayoutBounds { x: number(&bounds["x"]), y: number(&bounds["y"]), width: number(&bounds["width"]), height: number(&bounds["height"]), rotation: number(&bounds["rotation"]) });
        let framing = LayoutFraming::request(extent, PADDING, case["revision"].as_u64().unwrap() as u32);
        let expected = &case["framing"];
        assert_eq!(framing.revision as u64, expected["revision"].as_u64().unwrap());
        for (actual, key) in [(framing.min_x, "minX"), (framing.min_y, "minY"), (framing.max_x, "maxX"), (framing.max_y, "maxY"), (framing.padding, "padding")] {
            assert!((actual - number(&expected[key])).abs() < 1e-9, "{key} of {bounds}: {actual} != {}", expected[key]);
        }
        let framing = semio_plugin::Canvas2dFraming { revision: framing.revision, bounds: [framing.min_x, framing.min_y, framing.max_x, framing.max_y], padding: framing.padding };
        let viewport = &case["viewport"];
        let camera = framing.fit(number(&viewport[0]), number(&viewport[1])).unwrap();
        let expected = &case["camera"];
        for (actual, key) in [(camera.x, "x"), (camera.y, "y"), (camera.zoom, "zoom")] {
            assert!((actual - number(&expected[key])).abs() < 1e-9, "camera {key} of {bounds}: {actual} != {}", expected[key]);
        }
    }
}

#[test]
fn issue_target_prefers_the_frame_then_the_page() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let page = &document.pages[0];
    let frame = page.frames.first().expect("frame");
    let named = |object_id: Option<&str>, page_id: Option<&str>| issue_target(&document, &FocusPreflightIssue { object_id: object_id.map(Into::into), page_id: page_id.map(Into::into) });
    assert_eq!(named(Some(frame.id()), Some(&page.id)), Some((page.id.clone(), frame_extent(frame.bounds()))));
    assert_eq!(named(Some(frame.id()), None), Some((page.id.clone(), frame_extent(frame.bounds()))));
    assert_eq!(named(Some("missing"), Some(&page.id)), Some((page.id.clone(), [0.0, 0.0, page.width, page.height])));
    assert_eq!(named(None, None), None);
    assert_eq!(named(Some("missing"), Some("missing")), None);
}

#[test]
fn every_mounted_blueprint_window_is_framed_and_nothing_else() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let frame_id = document.pages[0].frames[0].id().to_string();
    let instance = |id: &str, kind: &str| ViewWindowInstance { id: id.into(), window_kind_id: kind.into() };
    let view = ViewModel { window_instances: vec![instance("blueprint-a", LAYOUT_PLAY_WINDOW_BLUEPRINT), instance("preview-a", semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::LAYOUT_PLAY_WINDOW_PREVIEW), instance("blueprint-b", LAYOUT_PLAY_WINDOW_BLUEPRINT)], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let mutations = frame_in_blueprint_windows(&FocusPreflightIssue { object_id: Some(frame_id), page_id: None }, &document, &view, 6);
    assert_eq!(mutations.iter().map(|mutation| mutation.window_id.as_str()).collect::<Vec<_>>(), ["blueprint-a", "blueprint-b"]);
    assert!(mutations.iter().all(|mutation| mutation.window_kind_id == LAYOUT_PLAY_WINDOW_BLUEPRINT));
    let framed = frame_extent(document.pages[0].frames[0].bounds());
    let Some(LayoutWindowConfigMutation::Update { patch }) = mutations[0].mutation.as_any().downcast_ref::<LayoutWindowConfigMutation>() else { panic!("blueprint update") };
    assert_eq!(patch.framing.as_ref().map(|framing| (framing.revision, framing.min_x, framing.max_x)), Some((6, framed[0], framed[0] + framed[2])));
    assert!(frame_in_blueprint_windows(&FocusPreflightIssue { object_id: None, page_id: None }, &document, &view, 6).is_empty());
}
