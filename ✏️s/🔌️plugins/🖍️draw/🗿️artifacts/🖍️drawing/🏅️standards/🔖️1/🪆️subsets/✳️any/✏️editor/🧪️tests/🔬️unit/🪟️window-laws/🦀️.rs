//! 🪟️ Drawing editor unit laws over windows: direct pick, selection opacity, labels, window status and the declared io.

use super::*;
use semio_framework_test_fixtures::fixture_text;
use semio_plugin::{ArtifactEditor, ArtifactView};
use semio_framework::{MediaError, MediaPayload};

#[semio_framework_async_macros::async_test]
async fn canvas_pointer_up_direct_pick_selects_inline() {
    let (mut app, meta) = inline_selection_app().await;
    // 🔖 The default document's one layer is an empty-segment path (no bounds to hit-test against
    let initial_id = first_layer_id(&app);
    settled(&mut app, DrawingCommand::DeleteLayer(delete_layer::DeleteLayer { layer_id: initial_id }), &meta).await;
    settled(&mut app, DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() }), &meta).await;
    let rect_id = last_layer_id(&app);
    settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }), &meta).await;
    let (result, receipt) = settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 110.0, y: 110.0, width: 200.0, height: 200.0, shift: false, ctrl: false, meta: false, cancelled: false }), &meta).await;
    assert!(result.mutations.is_empty(), "a direct pick is not a document operation");
    assert!(!receipt.effects.iter().any(|effect| matches!(effect, Effect::ReplayShellCommand { .. })), "interactionSelect is folded in-reactor, never handed to the host: {:?}", receipt.effects);
    assert_eq!(selected_strokes(&app).await, vec![rect_id], "the picked rect is selected inside the carrying operation");
    artifact_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}

#[semio_framework_async_macros::async_test]
async fn set_selected_opacity_reads_the_framework_interaction_selection() {
    let (mut app, meta) = inline_selection_app().await;
    let id = first_layer_id(&app);
    let targets = serde_json::to_string(&vec![serde_json::json!({ "granularity": DRAWING_INTERACTION_GRANULARITY, "id": id })]).unwrap();
    let admission = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::INTERACTION_SELECT_ACTION_ID, Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "domainId": DRAWING_INTERACTION_DOMAIN, "targets": targets, "merge": "replace", "method": "pick" }))), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("select");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.expect("selection publication settles");
    assert_eq!(selected_strokes(&app).await, vec![id.clone()], "the retained opacity command reads the framework-owned selection published for its canvas window");
    let (result, receipt) = settled(&mut app, DrawingCommand::SetSelectedOpacity(set_selected_opacity::SetSelectedOpacity { value: 0.25 }), &meta).await;
    assert!(result.mutations.is_empty(), "the migrated route retains its operation until publication");
    assert_artifact_publication_units(&receipt, 2);
    assert!((semio_s_artifact_draw_drawing_model::layer_base(&app.snapshot().unwrap().layers[0]).opacity - 0.25).abs() < f64::EPSILON);
}

#[semio_framework_async_macros::async_test]
async fn drawing_labels_resolve_native_by_default() {
    let mut app = drawing_app().await;
    let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, DRAWING_PLAY_BODY_LAYERS, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.expect("retire semantic tree");
    assert!(!json.contains("Add Path"));
    assert!(!json.contains("Add Rectangle"));
    assert!(!json.contains("Pfad hinzufügen"));
}

#[semio_framework_async_macros::async_test]
async fn drawing_labels_translate_panels_in_german() {
    let mut app = drawing_app().await;
    let view_state = ViewModel { locale: semio_ui_locale::Locale::De, ..ViewModel::new(semio_ui_locale::Locale::De, semio_ui_locale::Terminology::Native) };
    let layers_json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, DRAWING_PLAY_BODY_LAYERS, &view_state, app.1.cx()).await.expect("retire layers tree");
    assert!(!layers_json.contains("Pfad hinzufügen"));
    assert!(!layers_json.contains("Rechteck hinzufügen"));
    assert!(!layers_json.contains("Ebenen hier ablegen"), "the empty hint belongs to an empty document only; the fixture document has a layer");
    assert!(layers_json.contains("drawing-play-layers"));
    let catalogue_json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, DRAWING_PLAY_BODY_CATALOGUE, &view_state, app.1.cx()).await.expect("retire catalogue tree");
    assert!(catalogue_json.contains("\"Ellipse\""));
    assert!(catalogue_json.contains("Nachzeichnung"));
}

#[semio_framework_async_macros::async_test]
async fn drawing_window_status_tracks_live_selection_in_both_explicit_locales() {
    let law:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🧮️status/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut witnesses=0;
    for locale in [semio_ui_locale::Locale::En,semio_ui_locale::Locale::De] {
        let language=if locale==semio_ui_locale::Locale::En {"en"} else {"de"};
        let labels=law["labels"].as_array().unwrap().iter().find(|row|row["locale"]==language).unwrap();
        for terminology in [semio_ui_locale::Terminology::Native,semio_ui_locale::Terminology::Reuse] {
            for row in law["cases"].as_array().unwrap() {
                let (mut app,mut meta)=inline_selection_app().await;
                let view=std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap());view.locale=locale;view.terminology=terminology;
                let layers=(0..row["layers"].as_u64().unwrap()).map(|index|{let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Status")).to_string().into()).expect("nonempty authored identity"), "Status");semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).id=format!("layer-{index}").into();layer}).collect::<Vec<_>>();
                let snapshot=DrawingSnapshot{id:"selection-status".into(),layers:layers.into_iter().collect(),..Default::default()};load_drawing_fixture(&mut app,&snapshot).await;
                for (step,selection) in row["selections"].as_array().unwrap().iter().enumerate() {
                    let targets=selection.as_array().unwrap().iter().map(|index|serde_json::json!({"granularity":DRAWING_INTERACTION_GRANULARITY,"id":format!("layer-{}",index.as_u64().unwrap())})).collect::<Vec<_>>();
                    let args=semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({"domainId":DRAWING_INTERACTION_DOMAIN,"targets":serde_json::to_string(&targets).unwrap(),"merge":"replace","method":"pick"}));
                    let admission=semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::INTERACTION_SELECT_ACTION_ID, Some(args.clone()), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap();
                    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.unwrap();
                    assert_eq!(selected_strokes(&app).await.len(),selection.as_array().unwrap().len());
                    let engagements=app.window_engagements(meta.view_state.as_ref().unwrap()).await;
                    let engagement=engagements.get("drawing-canvas").expect("addressed canvas chrome");
                    assert_eq!(engagement.status.as_ref().unwrap()[0].text,row["expected"][language][step].as_str().unwrap(),"{}:{language}:{step}",row["id"]);
                    assert_eq!(engagement.input.as_ref().unwrap().placeholder.as_deref(),labels["layerName"].as_str());
                    assert_eq!(app.snapshot().unwrap(),snapshot);
                    witnesses+=1;
                }
                let unaddressed=ViewModel::new(locale,terminology);
                assert!(app.window_engagements(&unaddressed).await.is_empty());
                artifact_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");assert!(app.close_terminal_is_empty());
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn drawing_io_declares_vector_out_and_export_media_covers_both_ports() {
    let mut app = drawing_app().await;
    let meta = artifact_laws::meta("local");
    let (_, receipt) = settled(&mut app, DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() }), &meta).await;
    assert_one_artifact_publication(&receipt);
    settle_drawing_geometry(&mut app, meta.view_state.as_deref()).await;
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::with_render_context(
        app.snapshot_ref(),
        &history,
        semio_plugin::ChildContentView::EMPTY,
        app.fixture_original_render_operation(),
        app.fixture_original_document_identity(),
        None,
    ).await;
    let vector = DrawingPlayApp::export_media("vector:out", &doc).expect("vector:out");
    let MediaPayload::Structured { schema, json } = vector.payload else { panic!("expected structured svg payload") };
    assert_eq!(schema, "2d.drawing");
    assert!(json.starts_with("<svg"));
    assert!(DrawingPlayApp::export_media("artifact:out", &doc).is_ok());
    assert!(matches!(DrawingPlayApp::export_media("unknown:out", &doc), Err(MediaError::NotImplemented)));
}


#[test]
fn vector_out_from_a_screen_plan_embeds_the_exact_imported_file() {
    use semio_s_artifact_draw_drawing_model::{create_drawing_image_layer, default_drawing_document, identity::DrawingIdentity, picture_pixels};
    use semio_s_artifact_draw_drawing_scene::preparation::testkit;

    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🎬️scene/🧹️retire/📏️physical/🔣️.json")).unwrap();
    let source = &fixture["originalIndexedPng"];
    let hex = source["originalHex"].as_str().unwrap();
    let imported: Vec<u8> = (0..hex.len()).step_by(2).map(|from| u8::from_str_radix(&hex[from..from+2], 16).unwrap()).collect();
    let mut document = default_drawing_document("vector-image", None);
    document.assets.insert("photo", serde_json::from_value(serde_json::json!({
        "width": source["width"], "height": source["height"], "mediaType": "image/png",
        "source": {"kind": "inline", "hash": picture_pixels::content_hash(&imported), "data": semio_framework_value::bytes::encode_base64(&imported)},
    })).unwrap());
    document.layers = vec![create_drawing_image_layer(DrawingIdentity::admit("photo-layer".to_owned().into()).unwrap(), "Photo", "photo")].into();

    let screen = testkit::scene_plan(&document);
    assert!(screen.assets[0].picture.as_ref().unwrap().file.is_none());
    let media = semio_s_artifact_draw_drawing_editor::drawing_vector_media(Some(&screen), &document).unwrap();
    let MediaPayload::Structured { json, .. } = media.payload else { panic!("expected structured svg payload") };
    let (_, uri) = json.split_once("data:image/png;base64,").unwrap();
    let (encoded, _) = uri.split_once('"').unwrap();
    assert_eq!(semio_framework_value::bytes::decode_base64(encoded).unwrap(), imported);
    testkit::scene_wallet().close_owned(screen);
}

/// 🎯️ The status line counts the selection, so every verb that moves it refreshes the engagements; a hover repaints the canvas alone.
#[test]
fn a_moved_selection_refreshes_the_status_line() {
    use semio_framework::kernel::UiDirtyScope;
    use semio_plugin::InteractionVerb;
    for domain in [DRAWING_INTERACTION_DOMAIN, DRAWING_POINT_DOMAIN] {
        for verb in [InteractionVerb::Select, InteractionVerb::ClearSelection, InteractionVerb::SelectAll, InteractionVerb::Hover] {
            let Some(UiDirtyScope::Partial { engagements, panel_bodies, window_bodies, .. }) = <DrawingPlayApp as ArtifactEditor>::interaction_scope(verb, &[domain]) else { panic!("{verb:?} declares its scope") };
            assert_eq!(engagements, verb != InteractionVerb::Hover);
            assert_eq!(panel_bodies.is_empty(), verb == InteractionVerb::Hover);
            assert_eq!(window_bodies.len(), 1);
        }
    }
    assert!(<DrawingPlayApp as ArtifactEditor>::interaction_scope(InteractionVerb::Select, &["other"]).is_none());
}

/// ⌨️ Eight nudges admitted before any of them settles all reach their terminal witness and move the selection by eight steps: concurrent typed operations on one instance never strand a later one behind an earlier one's worker session.
#[semio_framework_async_macros::async_test]
async fn eight_concurrently_admitted_nudges_all_settle_and_move_eight_steps() {
    let (mut app, meta) = inline_selection_app().await;
    let id = first_layer_id(&app);
    let targets = serde_json::to_string(&vec![serde_json::json!({ "granularity": DRAWING_INTERACTION_GRANULARITY, "id": id })]).unwrap();
    let admission = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::INTERACTION_SELECT_ACTION_ID, Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "domainId": DRAWING_INTERACTION_DOMAIN, "targets": targets, "merge": "replace", "operation": "none" }))), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("select");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.expect("selection publication settles");
    assert_eq!(selected_strokes(&app).await, vec![id.clone()]);
    settle_drawing_geometry(&mut app, meta.view_state.as_deref()).await;
    let before = semio_s_artifact_draw_drawing_model::layer_base(&app.snapshot().unwrap().layers[0]).transform.x;
    let command = DrawingCommand::NudgeSelectionRightFast(nudge_selection_right_fast::NudgeSelectionRightFast::default());
    let mut admitted_ids = std::collections::BTreeSet::new();
    for _ in 0..8 {
        let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("admit one nudge before any settles");
        let operation = result.output.get("operationId").and_then(semio_framework_value::DslValue::as_str).expect("the admission answers with its decimal operation identity");
        admitted_ids.insert(operation.parse::<u64>().expect("the operation identity fits u64"));
    }
    assert_eq!(admitted_ids.len(), 8, "eight dispatches before any settle are eight distinct admitted operations: {admitted_ids:?}");
    assert!(semio_plugin::PluginApp::has_pending_typed_operations(&app.0), "the admitted nudges are pending, none settled yet");
    let receipt = artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("eight concurrent nudges settle");
    let witnessed = receipt.completion_operations.iter().copied().collect::<std::collections::BTreeSet<_>>();
    assert!(admitted_ids.is_subset(&witnessed), "every nudge reaches its own terminal witness: admitted {admitted_ids:?}, witnessed {witnessed:?}");
    let after = semio_s_artifact_draw_drawing_model::layer_base(&app.snapshot().unwrap().layers[0]).transform.x;
    assert!((after - before - 80.0).abs() < 1e-9, "eight fast nudges move the layer by 80: {before} to {after}");
    artifact_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}
