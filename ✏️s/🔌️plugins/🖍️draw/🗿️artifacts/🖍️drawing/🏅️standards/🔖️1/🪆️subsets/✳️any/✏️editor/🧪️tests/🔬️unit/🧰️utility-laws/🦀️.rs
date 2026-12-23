//! 🧰️ Drawing editor unit laws over utilities: marquee selection, camera, undo round trips, the utility registry, initial utility maps and armed canvas utilities.

use super::*;
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_geometry::editing::SegmentType;
use semio_framework::{ActionKind, HierarchyProvider, SelectionMethod};
use semio_plugin::UtilityCategory;

fn with_utility(meta: &semio_plugin::ActionMeta, utility: &str) -> semio_plugin::ActionMeta {
    let mut meta = meta.clone();
    let view = meta.view_state.get_or_insert_with(|| ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native).into());
    std::sync::Arc::make_mut(view).active_utility_id = Some(utility.into());
    meta
}

#[semio_framework_async_macros::async_test]
async fn marquee_select_covers_contained_layer_only() {
    // 🔖 Built through dispatched commands (`add-layer` + `patch-layer` transform fields), never
    let (mut app, meta) = inline_selection_app().await;
    let utility_meta = with_utility(&meta, "selectMarquee");
    let initial_id = layer_id(&app.snapshot().unwrap().layers[0]).to_string();
    settled(&mut app, DrawingCommand::DeleteLayer(delete_layer::DeleteLayer { layer_id: initial_id }), &meta).await;

    settled(&mut app, DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() }), &meta).await;
    let rect_a_id = layer_id(app.snapshot().unwrap().layers.last().unwrap()).to_string();
    for (field, value) in [("transformX", "10"), ("transformY", "10"), ("transformScaleX", "0.15625"), ("transformScaleY", "0.208333")] {
        settled(&mut app, DrawingCommand::PatchLayer(patch_layer::PatchLayer { layer_id: rect_a_id.clone(), field: field.into(), value: value.into() }), &meta).await;
    }

    settled(&mut app, DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:ellipse".into() }), &meta).await;
    let ellipse_b_id = layer_id(app.snapshot().unwrap().layers.last().unwrap()).to_string();
    for (field, value) in [("transformX", "200"), ("transformY", "200")] {
        settled(&mut app, DrawingCommand::PatchLayer(patch_layer::PatchLayer { layer_id: ellipse_b_id.clone(), field: field.into(), value: value.into() }), &meta).await;
    }

    settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }), &meta).await;
    settled(
        &mut app,
        DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None,
            x: 400.0,
            y: 300.0,
            width: 800.0,
            height: 600.0,
            shift: false,
            ctrl: false,
            meta: false,
            generation: None,
            checkpoint_completed_work: None,
            checkpoint_pending_work: None,
            ..Default::default()
        }),
        &utility_meta,
    )
    .await;
    settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 460.0, y: 360.0, width: 800.0, height: 600.0, samples: Vec::new() }), &utility_meta).await;
    let (result, receipt) = settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { alt: false, x: 460.0, y: 360.0, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled: false }), &utility_meta).await;
    assert!(result.mutations.is_empty(), "a pure marquee-select gesture is not a document operation");
    assert!(!receipt.effects.iter().any(|effect| matches!(effect, Effect::ReplayShellCommand { .. })), "interactionSelect is folded in-reactor, never handed to the host: {:?}", receipt.effects);
    assert_eq!(selected_strokes(&app).await, vec![rect_a_id.clone()], "only the contained rect is selected, not the outside ellipse");
    artifact_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}

#[semio_framework_async_macros::async_test]
async fn set_camera_writes_runtime_and_emits_no_operations() {
    let (mut app, meta) = inline_selection_app().await;
    let before = app.snapshot().expect("projection");
    let (result, _) = settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 5.0, y: 5.0, zoom: 2.0 } }), &meta).await;
    assert!(result.mutations.is_empty(), "camera is a view action and emits no operations");
    assert_eq!(app.snapshot().expect("projection"), before, "camera never mutates the document");
    let scene = canvas_scene(rendered_drawing_canvas(&mut app, None, meta.view_state.as_ref().expect("addressed canvas view")).await.expect("render"));
    assert_eq!([scene.camera_x, scene.camera_y, scene.zoom], [5.0, 5.0, 2.0]);
}

#[semio_framework_async_macros::async_test]
async fn set_camera_zoom_updates_zoom_and_keeps_pan_via_runtime() {
    let (mut app, meta) = inline_selection_app().await;
    settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 4.0, y: 5.0, zoom: 1.0 } }), &meta).await;
    let (result, _) = settled(&mut app, DrawingCommand::SetCameraZoom(set_camera_zoom::SetCameraZoom { value: 3.0 }), &meta).await;
    assert!(result.mutations.is_empty(), "camera zoom is a view action and emits no operations");
    let scene = canvas_scene(rendered_drawing_canvas(&mut app, None, meta.view_state.as_ref().expect("addressed canvas view")).await.expect("render"));
    assert_eq!([scene.camera_x, scene.camera_y, scene.zoom], [4.0, 5.0, 3.0]);
}

/// 🧲️ Whether the canvas window's measures show the toggle `id` pressed.
async fn snap_toggle(app: &mut DrawingAppFixture, meta: &semio_plugin::ActionMeta, id: &str) -> bool {
    fn find(measures: &[semio_plugin::WindowMeasure], id: &str) -> Option<bool> {
        measures.iter().find_map(|measure| match measure {
            semio_plugin::WindowMeasure::Toggle { id: found, pressed, .. } if found == id => Some(*pressed),
            semio_plugin::WindowMeasure::Group { children, .. } => find(children, id),
            _ => None,
        })
    }
    let measures = semio_plugin::PluginApp::window_measures(&mut app.0, meta.view_state.as_deref().expect("addressed canvas view")).await;
    find(measures.get("drawing-canvas").expect("canvas window measures"), id).expect("snapping toggle")
}

#[semio_framework_async_macros::async_test]
async fn snapping_toggles_flip_without_touching_the_document() {
    let (mut app, meta) = inline_selection_app().await;
    let before = app.snapshot().expect("projection");
    assert!(snap_toggle(&mut app, &meta, "drawing-play-measures.snap-objects").await);
    assert!(!snap_toggle(&mut app, &meta, "drawing-play-measures.snap-grid").await);
    settled(&mut app, DrawingCommand::SetSnapObjects(set_snap_objects::SetSnapObjects { pressed: None }), &meta).await;
    settled(&mut app, DrawingCommand::SetSnapGrid(set_snap_grid::SetSnapGrid { pressed: Some(true) }), &meta).await;
    assert!(!snap_toggle(&mut app, &meta, "drawing-play-measures.snap-objects").await);
    assert!(snap_toggle(&mut app, &meta, "drawing-play-measures.snap-grid").await);
    assert_eq!(app.snapshot().expect("projection"), before);
}

#[semio_framework_async_macros::async_test]
async fn add_layer_undo_round_trip_through_wrapper() {
    let mut app = drawing_app().await;
    let before = app.snapshot().unwrap().layers.len();
    artifact_laws::assert_undo_redo_round_trip(&mut app.0, DrawingCommand::AddLayer(add_layer::AddLayer { kind: "path".into() }), |app| app.snapshot().unwrap().layers.len(), before, before + 1, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

#[semio_framework_async_macros::async_test]
async fn path_join_conversion_position_and_translation_each_undo_as_one_edit() {
    use semio_s_artifact_draw_drawing_geometry::editing::{edit_path, PathEdit, PathPoint, PathPointRef};
    for edit in [PathEdit::Join { index:1,other:2 },PathEdit::Convert { index:1,target:SegmentType::Cubic },PathEdit::Position {index:1,point:PathPoint::Anchor,to:[15.0,5.0]},PathEdit::Translate {points:vec![PathPointRef {index:0,point:PathPoint::Anchor},PathPointRef {index:1,point:PathPoint::Anchor}],delta:[3.0,-2.0]}] {
        let mut app=drawing_app().await;
        let before=vec![semio_s_artifact_draw_drawing_model::PathSegment::Move { to:[0.0,0.0] },semio_s_artifact_draw_drawing_model::PathSegment::Line { to:[10.0,0.0] },semio_s_artifact_draw_drawing_model::PathSegment::Move { to:[20.0,0.0] },semio_s_artifact_draw_drawing_model::PathSegment::Line { to:[30.0,0.0] }];
        let after=edit_path(&before,&edit).unwrap();
        let layer=semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Editable")).to_string().into()).expect("nonempty authored identity"), "Editable",before.clone().into());
        let id=layer_id(&layer).to_string();
        let snapshot=DrawingSnapshot { id:"path-history".into(),layers:vec![layer].into(),..Default::default() };
        load_drawing_fixture(&mut app,&snapshot).await;
        let command=DrawingCommand::EditPath(edit_path::EditPath { layer_id:id,edit:Box::new(edit) });
        artifact_laws::assert_undo_redo_round_trip(&mut app.0, command, |app| {
            let snapshot=app.snapshot().unwrap();
            let DrawingLayerNode::Path(path)=&snapshot.layers[0] else { panic!("Expected path") };
            path.segments.iter().cloned().collect::<Vec<_>>()
        }, before, after, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    }
}

#[semio_framework_async_macros::async_test]
async fn shape_conversion_restores_the_primitive_with_one_undo() {
    let mut app=drawing_app().await;
    let layer=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Convert me")).to_string().into()).expect("nonempty authored identity"), "Convert me");
    let id=layer_id(&layer).to_string();
    let before=DrawingSnapshot { id:"conversion-history".into(),layers:vec![layer].into(),..Default::default() };
    load_drawing_fixture(&mut app,&before).await;
    let mut after=before.clone();
    let admission = semio_s_artifact_draw_drawing_editor::identity_test::operation();
    let mut observer = |_| true;
    let mut control = semio_framework_value::NativeEncodeControl::new(1 << 20, &mut observer);
    for mutation in edit_selection::plan(&before,&[id.clone()],"toPath",&admission,&mut control).unwrap() { semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&mutation).unwrap(); }
    artifact_laws::assert_undo_redo_round_trip(&mut app.0, DrawingCommand::EditSelection(edit_selection::EditSelection { operation:"toPath".into(),ids:vec![id], value: String::new() }), |app|app.snapshot().unwrap(), before, after, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

#[semio_framework_async_macros::async_test]
async fn utility_registry_declares_all_canvas_utilities_scoped_to_the_window() {
    let definition = create_drawing_app();
    let utility_ids: Vec<&str> = definition.utilities.iter().map(|utility| utility.id.as_str()).collect();
    assert_eq!(utility_ids, ["selectMarquee", "selectLasso", "selectDirect", "editNodes", "pen", "pencil", "brush", "eraser", "text", "shapeRect", "shapeRoundedRect", "shapeEllipse", "shapeLine", "shapePolygon", "shapeRegularPolygon", "shapeStar", "shapeArc", "shapeSpiral", "eyedropper", "booleanCombine", "trace", "transformMove"],);
    let selects: Vec<&str> = definition.utilities.iter().filter(|utility| utility.category == Some(UtilityCategory::Selection)).map(|utility| utility.id.as_str()).collect();
    assert_eq!(selects, ["selectMarquee", "selectLasso", "selectDirect", "editNodes"]);
    let scene = definition.window_kinds.iter().find(|window| window.id == DRAWING_PLAY_WINDOW_CANVAS).expect("canvas window");
    assert_eq!(scene.utilities.len(), definition.utilities.len(), "every utility is scoped to the canvas window kind");
    let set_active_utility = definition.actions.iter().find(|action| action.id == SET_ACTIVE_UTILITY_ACTION_ID).expect("setActiveUtility app action");
    assert!(matches!(set_active_utility.kind, ActionKind::View));
    assert!(semio_framework::window_kind_actions(&definition, scene).iter().any(|action| action.id == SET_ACTIVE_UTILITY_ACTION_ID));
    assert!(!scene.actions.iter().any(|action| action.id == SET_ACTIVE_UTILITY_ACTION_ID), "app action stays canonical instead of being copied into the canvas window");
}

/// 🧰️ Owned guest decoding agrees with independent serde on nullable addressed arms.
#[test]
fn initial_utility_maps_preserve_clears_in_owned_and_serde_guest_contexts() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🪛️utilities/🌅️initial/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for locale in ["en", "de"] {
        for row in fixture["cases"].as_array().unwrap() {
            let input = serde_json::json!({"locale":locale,"terminology":"native","activeUtilityByWindowId":row["activeUtilityByWindowId"]});
            let owned = semio_framework_pack_json::from_json_str::<semio_framework::ViewModel>(&input.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject);
            let oracle = serde_json::from_value::<semio_framework::ViewModel>(input);
            assert!(owned.is_ok(), "{}: {:?}", row["id"], owned.err());
            assert!(oracle.is_ok(), "{}: {:?}", row["id"], oracle.err());
            let mut owned = owned.unwrap();
            let oracle = oracle.unwrap();
            assert_eq!(owned, oracle);
            assert_eq!(serde_json::to_value(&owned.active_utility_by_window_id).unwrap(), row["activeUtilityByWindowId"]);
            let address = row["windowId"].as_str().unwrap();
            if owned.active_utility_by_window_id.get(address) == Some(&None) {
                owned.window_id = Some(address.into());
                owned.focused_window_id = Some("other-canvas".into());
                owned.active_utility_by_window_id.insert("other-canvas".into(), Some("shapeRect".into()));
                owned.active_utility_id = Some("shapeEllipse".into());
                assert_eq!(semio_s_artifact_draw_drawing_editor::drawing_active_utility(&owned), semio_s_artifact_draw_drawing_editor_interaction::DRAWING_DEFAULT_UTILITY);
            }
            let mut wallet = semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_wallet();
            wallet.close_owned(owned);
            wallet.close_owned(oracle);
        }
    }
}

/// 🌅️ The window declares its actual initial arm without inferring the first utility reference.
#[test]
fn initial_window_utility_decisions_follow_the_neutral_contract() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🪛️utilities/🌅️initial/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let utilities: Vec<semio_framework::UtilityRef> = serde_json::from_value(row["utilityIds"].clone()).unwrap();
        let initial: Option<semio_framework::UtilityRef> = serde_json::from_value(row["initialUtilityId"].clone()).unwrap();
        let current = serde_json::from_value(row["activeUtilityByWindowId"].clone()).unwrap();
        let input = semio_framework::InitialWindowUtilityInput {
            window_id: row["windowId"].as_str().unwrap(),
            utility_ids: &utilities,
            initial_utility_id: initial.as_ref(),
            active_utility_by_window_id: &current,
            active_tool_id: row["activeToolId"].as_str(),
        };
        let actual = semio_framework::resolve_initial_window_utility(input).unwrap();
        assert_eq!(serde_json::json!({"write":actual.write,"utilityId":actual.utility_id}), row["expected"], "{}", row["id"]);
    }
}

/// 🌄️ The actual producer declares an accepted arm independently of toolbar ordering.
#[semio_framework_async_macros::async_test]
async fn initial_canvas_utility_is_explicit_in_the_manifest() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🪛️utilities/🌅️initial/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let row = fixture["cases"].as_array().unwrap().iter().find(|row| row["id"] == "fresh-draw-does-not-infer-first-reference").unwrap();
    let definition = create_drawing_app();
    let canvas = definition.window_kinds.iter().find(|window| window.id == DRAWING_PLAY_WINDOW_CANVAS).unwrap();
    assert_ne!(canvas.utilities[0].as_str(), row["initialUtilityId"].as_str().unwrap());
    assert_eq!(serde_json::to_value(canvas).unwrap()["initialUtilityId"], row["initialUtilityId"]);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(canvas)).unwrap(), serde_json::to_value(canvas).unwrap());
}

#[semio_framework_async_macros::async_test]
async fn strokes_interaction_domain_enumerates_document_layers_on_the_canvas_window() {
    let definition = create_drawing_app();
    let domain = definition.interactions.iter().find(|interaction| interaction.id == DRAWING_INTERACTION_DOMAIN).expect("strokes interaction domain declared");
    assert!(matches!(domain.hierarchy, HierarchyProvider::Topology));
    assert_eq!(domain.selection.methods, vec![SelectionMethod::Pick, SelectionMethod::Rectangle, SelectionMethod::Lasso]);
    let canvas_window = definition.window_kinds.iter().find(|window| window.id == DRAWING_PLAY_WINDOW_CANVAS).expect("canvas window");
    assert!(canvas_window.interactions.iter().any(|interaction_ref| interaction_ref.as_str() == DRAWING_INTERACTION_DOMAIN));
}

/// 🧰️ Armed tools preserve palette actions; genuine operation authority owns mutation exclusion.
#[semio_framework_async_macros::async_test]
async fn armed_canvas_utilities_keep_declared_document_actions_available() {
    let policy: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🪛️utilities/🎬️actions/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let definition = create_drawing_app();
    let canvas = definition.window_kinds.iter().find(|window| window.id == policy["windowKind"].as_str().unwrap()).unwrap();
    let actions = semio_framework::window_kind_actions(&definition, canvas);
    for id in policy["actions"].as_array().unwrap() {
        let id = id.as_str().unwrap();
        assert!(actions.iter().any(|action| action.id == id && action.in_palette) || definition.commands.iter().any(|command| command.id == id && command.in_palette), "{id} stays declared and in the palette while a utility is armed");
    }
    let actual: Vec<_> = definition.utilities.iter().map(|utility| serde_json::json!({"id": utility.id, "allowsActionsWhileActive": utility.allows_actions_while_active})).collect();
    assert_eq!(serde_json::Value::Array(actual), policy["utilities"]);
}

/// 🛑️ Document publication retires armed-tool previews before a stale pointer release.
#[semio_framework_async_macros::async_test]
async fn armed_canvas_utilities_retire_gestures_after_document_actions() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🪛️utilities/🎬️actions/🧪️tests/🧫️fixtures/🛑️interruption/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let utility = row["utility"].as_str().unwrap();
        let (mut app, mut meta) = inline_selection_app().await;
        std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_utility_id = Some(utility.into());
        let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Source")).to_string().into()).expect("nonempty authored identity"), "Source");
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).id = "source".into();
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).attributes.fill = Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid { color: [1.0, 0.0, 0.0, 1.0] });
        let before = DrawingSnapshot { id: "action-interruption".into(), layers: vec![layer].into(), ..Default::default() };
        load_drawing_fixture(&mut app, &before).await;
        settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }), &meta).await;
        let targets = serde_json::to_string(&vec![serde_json::json!({ "granularity": DRAWING_INTERACTION_GRANULARITY, "id": "source" })]).unwrap();
        let admission = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::INTERACTION_SELECT_ACTION_ID, Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "domainId": DRAWING_INTERACTION_DOMAIN, "targets": targets, "merge": "replace", "method": "pick" }))), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap();
        semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.unwrap();
        let press = &row["press"];
        let movement = &row["move"];
        settled(&mut app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: press[0].as_f64().unwrap(), y: press[1].as_f64().unwrap(), width: 800.0, height: 600.0, ..Default::default() }), &meta).await;
        settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, x: movement[0].as_f64().unwrap(), y: movement[1].as_f64().unwrap(), width: 800.0, height: 600.0, shift: false, alt: false, samples: vec![] }), &meta).await;
        assert_eq!(app.snapshot().unwrap(), before, "{utility}: live gesture has no document edit");
        assert_eq!(app.history_snapshot().await.unwrap().edit_count, 0, "{utility}: live preview publishes no document edit");
        let scene = canvas_scene(rendered_drawing_canvas(&mut app, None, meta.view_state.as_ref().unwrap()).await.unwrap());
        let records: Vec<serde_json::Value> = serde_json::from_str(&scene.folded_layers_json()).unwrap();
        if row["preview"] == "transform" {
            assert_eq!(records.iter().find(|record| record["id"] == "source").unwrap()["transform"], serde_json::json!([1.0, 0.0, 0.0, 1.0, 30.0, 20.0]));
        } else {
            assert!(records.iter().any(|record| record["id"] == row["preview"]), "{utility}: actual live preview is present");
        }
        let (_, publication) = settled(&mut app, DrawingCommand::AddLayer(add_layer::AddLayer { kind: fixture["layerKind"].as_str().unwrap().into() }), &meta).await;
        assert_one_artifact_publication(&publication);
        let after = app.snapshot().unwrap();
        assert_eq!(after.layers.len(), 2);
        let scene = canvas_scene(rendered_drawing_canvas(&mut app, None, meta.view_state.as_ref().unwrap()).await.unwrap());
        let records: Vec<serde_json::Value> = serde_json::from_str(&scene.folded_layers_json()).unwrap();
        assert!(!records.iter().any(|record| record["id"] == "overlay:preview" || record["id"] == "overlay:marquee"), "{utility}: stale overlay is retired");
        assert_eq!(records.iter().find(|record| record["id"] == "source").unwrap()["transform"], serde_json::json!([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]));
        settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { x: movement[0].as_f64().unwrap(), y: movement[1].as_f64().unwrap(), width: 800.0, height: 600.0, shift: false, alt: false, ctrl: false, meta: false, cancelled: false }), &meta).await;
        assert_eq!(app.snapshot().unwrap(), after, "{utility}: stale release cannot publish old geometry");
        let history = app.history_snapshot().await.unwrap();
        assert_eq!(history.edit_count, 1, "{utility}: only the palette action publishes a document edit");
        let edits: Vec<_> = history.upserts.iter().filter(|row| row.edit_id.is_some()).collect();
        assert_eq!(edits.len(), 1, "{utility}: one document edit row among the session commands: {:?}", history.upserts);
        assert_eq!(edits[0].op_count, 1);
        assert_eq!(edits[0].op_lines.len(), 1);
        assert!(edits[0].op_lines[0].starts_with("create-layer"));
        artifact_laws::settle_history_verb(&mut app.0, "undo", meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
        assert_eq!(app.snapshot().unwrap(), before);
        artifact_laws::settle_history_verb(&mut app.0, "redo", meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
        assert_eq!(app.snapshot().unwrap(), after);
        artifact_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
        assert!(app.close_terminal_is_empty(), "{utility}: interrupted gesture and document owners retire completely");
    }
}

/// 🪪️ An id is declared once: `deleteSelection` is a command of the `document` category and no action of the app carries a command's id.
#[semio_framework_async_macros::async_test]
async fn delete_selection_is_a_document_command_and_no_id_is_both_command_and_action() {
    let definition = create_drawing_app();
    let action_ids: std::collections::BTreeSet<&str> = definition.actions.iter().map(|action| action.id.as_str()).collect();
    for command in &definition.commands {
        assert!(!action_ids.contains(command.id.as_str()), "{} is declared as a command and as an action", command.id);
    }
    let delete = definition.commands.iter().find(|command| command.id == "deleteSelection").expect("deleteSelection is a command");
    assert_eq!(delete.category, "document");
    for (key, action) in [("delete", "deleteSelection"), ("backspace", "canvasDraftBackspace")] {
        let binding = definition.keybindings.iter().find(|binding| binding.keys == key).expect("the key stays bound");
        assert_eq!(binding.action.action, action, "{key}");
    }
}

/// 🗑️ `deleteLayer` removes exactly the named layer as one undoable edit and leaves the document alone for an unknown id.
#[semio_framework_async_macros::async_test]
async fn delete_layer_undoes_as_one_edit_and_ignores_an_unknown_id() {
    let (mut app, meta) = inline_selection_app().await;
    let layers = ["Keep", "Drop"].map(|name| semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(name.to_string().into()).expect("nonempty authored identity"), name));
    let ids = layers.each_ref().map(|layer| layer_id(layer).to_string());
    let snapshot = DrawingSnapshot { id: "delete-layer-history".into(), layers: layers.to_vec().into(), ..Default::default() };
    load_drawing_fixture(&mut app, &snapshot).await;
    settled(&mut app, DrawingCommand::DeleteLayer(delete_layer::DeleteLayer { layer_id: "missing-layer".into() }), &meta).await;
    assert_eq!(app.snapshot().unwrap(), snapshot, "an unknown id is a no-op");
    let layer_ids = |app: &DrawingApp| app.snapshot().unwrap().layers.iter().map(|layer| layer_id(layer).to_string()).collect::<Vec<_>>();
    artifact_laws::assert_undo_redo_round_trip(&mut app.0, DrawingCommand::DeleteLayer(delete_layer::DeleteLayer { layer_id: ids[1].clone() }), layer_ids, ids.to_vec(), vec![ids[0].clone()], semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

/// 🎨️ `editFill` replaces the fill of the named layer as one undoable edit.
#[semio_framework_async_macros::async_test]
async fn edit_fill_changes_the_fill_as_one_undoable_edit() {
    use semio_s_artifact_draw_drawing_model::fill::{edit_fill, FillEdit, FillType};
    let mut app = drawing_app().await;
    let layer = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("Filled".to_string().into()).expect("nonempty authored identity"), "Filled");
    let id = layer_id(&layer).to_string();
    let before = semio_s_artifact_draw_drawing_model::layer_base(&layer).attributes.fill.clone();
    let edit = FillEdit::Type { value: FillType::LinearGradient };
    let after = edit_fill(before.as_ref(), &edit).unwrap();
    assert_ne!(before, after, "the edit changes the fill");
    load_drawing_fixture(&mut app, &DrawingSnapshot { id: "fill-history".into(), layers: vec![layer].into(), ..Default::default() }).await;
    artifact_laws::assert_undo_redo_round_trip(&mut app.0, DrawingCommand::EditFill(edit_fill::EditFill { layer_id: id, edit: Box::new(edit) }), |app| semio_s_artifact_draw_drawing_model::layer_base(&app.snapshot().unwrap().layers[0]).attributes.fill.clone(), before, after, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

/// ⌨️ Every arrangement and tool shortcut of the neutral fixture reaches the manifest with its argument.
#[semio_framework_async_macros::async_test]
async fn arrangement_and_tool_shortcuts_are_bound_with_their_arguments() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🎮️commands/🎛️edit-selection/🧪️tests/🧫️fixtures/⌨️shortcuts/🔣️.json")).unwrap();
    let definition = create_drawing_app();
    for (rows, action, argument, field) in [("operations", "editSelection", "operation", "operation"), ("utilities", "setActiveUtility", "utilityId", "utility")] {
        for row in fixture[rows].as_array().unwrap() {
            let keys = row["keys"].as_str().unwrap();
            let binding = definition.keybindings.iter().find(|binding| binding.keys == keys).unwrap_or_else(|| panic!("{keys} is unbound"));
            assert_eq!(binding.action.action, action, "{keys}");
            assert_eq!(binding.action.args.as_ref().and_then(|args| args.get(argument)).and_then(semio_framework_value::DslValue::as_str), row[field].as_str(), "{keys}");
        }
    }
    for row in fixture["views"].as_array().unwrap() {
        let keys = row["keys"].as_str().unwrap();
        assert_eq!(definition.keybindings.iter().find(|binding| binding.keys == keys).map(|binding| binding.action.action.as_str()), row["action"].as_str(), "{keys}");
    }
    for keys in fixture["unbound"].as_array().unwrap() {
        assert!(!definition.keybindings.iter().any(|binding| Some(binding.keys.as_str()) == keys.as_str()), "{keys} stays with the browser");
    }
    assert_eq!(definition.keybindings.iter().find(|binding| binding.keys == "mod+shift+v").map(|binding| binding.action.action.as_str()), Some("paste"));
    for keys in fixture["deselect"].as_array().unwrap() {
        assert_eq!(definition.keybindings.iter().find(|binding| Some(binding.keys.as_str()) == keys.as_str()).map(|binding| binding.action.action.as_str()), Some("clearSelection"), "{keys}");
    }
}

/// 💥️ No chord reaches two controls of the draw editor, and none is lost to the shell unless the shell row yields.
#[test]
fn no_two_controls_of_the_editor_and_the_shell_share_a_chord() {
    use semio_framework::manifest::shortcuts::{ShortcutRow, ShortcutScope, ShortcutTopic, app_shortcut_rows, shortcut_conflicts};
    let shell: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🛂️manifest/⌨️shortcuts/🔣️shell.json")).unwrap();
    let mut rows = app_shortcut_rows(&create_drawing_app());
    rows.extend(shell.as_array().unwrap().iter().map(|row| {
        let control_id = row["controlId"].as_str().unwrap().to_string();
        ShortcutRow { label: semio_ui_locale::LocalizedLabel::data(control_id.clone()), control_id, keys: row["keys"].as_str().unwrap().to_string(), topic: ShortcutTopic::Application, scope: ShortcutScope::Shell, yields: row["yields"].as_bool().unwrap(), contexts: Default::default() }
    }));
    for apple in [false, true] {
        assert_eq!(shortcut_conflicts(&rows, apple), [], "apple: {apple}");
    }
}
