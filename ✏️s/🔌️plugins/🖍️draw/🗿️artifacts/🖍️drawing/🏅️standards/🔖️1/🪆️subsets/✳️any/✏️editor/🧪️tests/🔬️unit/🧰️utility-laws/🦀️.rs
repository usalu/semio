//! 🧰️ Drawing editor unit laws over utilities: marquee selection, camera, undo round trips, the utility registry, initial utility maps and armed canvas utilities.

use super::*;
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_draw_drawing_geometry::editing::SegmentType;
use semio_framework::{ActionKind, HierarchyProvider, SelectionMethod};
use semio_plugin::UtilityCategory;

fn with_utility(meta: &semio_plugin::ActionMeta, utility: &str) -> semio_plugin::ActionMeta {
    let mut meta = meta.clone();
    let view = meta.view_state.get_or_insert_with(|| ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native).into());
    let view = std::sync::Arc::make_mut(view);
    let authoring = semio_s_artifact_draw_drawing_editor_interaction::DRAWING_AUTHORING_TOOLS.contains(&utility);
    view.active_utility_id = (!authoring).then(|| utility.into());
    view.active_tool_id = authoring.then(|| utility.into());
    meta
}

#[semio_framework_async_macros::async_test]
async fn marquee_select_covers_contained_layer_only() {
    // 🔖 Built through dispatched commands (`add-layer` + `patch-layer` transform fields), never
    let (mut app, meta) = inline_selection_app().await;
    let utility_meta = with_utility(&meta, "selectDirect");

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
    settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 460.0, y: 360.0, width: 800.0, height: 600.0, samples: Vec::new() }), &utility_meta).await;
    let (result, receipt) = settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 460.0, y: 360.0, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled: false }), &utility_meta).await;
    assert!(result.mutations.is_empty(), "a pure marquee-select gesture is not a document operation");
    assert!(!receipt.effects.iter().any(|effect| matches!(effect, Effect::ReplayShellCommand { .. })), "interactionSelect is folded in-reactor, never handed to the host: {:?}", receipt.effects);
    assert_eq!(selected_strokes(&app).await, vec![rect_a_id.clone()], "only the contained rect is selected, not the outside ellipse");
    for (field, start, end) in [("shift adds with a second frame", [560.0, 460.0], [780.0, 680.0])] {
        settled(&mut app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: start[0], y: start[1], width: 800.0, height: 600.0, shift: true, ..Default::default() }), &utility_meta).await;
        settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: true, alt: false, x: end[0], y: end[1], width: 800.0, height: 600.0, samples: Vec::new() }), &utility_meta).await;
        settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: end[0], y: end[1], width: 800.0, height: 600.0, shift: true, ctrl: false, meta: false, cancelled: false }), &utility_meta).await;
        let mut selected = selected_strokes(&app).await;
        let mut both = vec![rect_a_id.clone(), ellipse_b_id.clone()];
        selected.sort();
        both.sort();
        assert_eq!(selected, both, "{field}");
    }
    let down = |at: [f64; 2]| DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: at[0], y: at[1], width: 800.0, height: 600.0, ..Default::default() });
    let drag = |at: [f64; 2]| DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: at[0], y: at[1], width: 800.0, height: 600.0, samples: Vec::new() });
    let up = |at: [f64; 2], cancelled: bool| DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: at[0], y: at[1], width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled });
    for command in [down([400.0, 300.0]), drag([401.0, 300.0]), up([401.0, 300.0], false)] {
        settled(&mut app, command, &utility_meta).await;
    }
    assert!(selected_strokes(&app).await.is_empty(), "a press on empty paper that hardly moves is a click and clears");
    for command in [down([400.0, 300.0]), drag([460.0, 360.0]), up([460.0, 360.0], false), down([560.0, 460.0]), drag([780.0, 680.0])] {
        settled(&mut app, command, &utility_meta).await;
    }
    for command in [DrawingCommand::CanvasEscape(canvas_escape::CanvasEscape {}), up([780.0, 680.0], true)] {
        settled(&mut app, command, &utility_meta).await;
    }
    assert_eq!(selected_strokes(&app).await, vec![rect_a_id.clone()], "Escape drops the frame and the old selection stands");
    artifact_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}

/// 🖼️ A frame selects what a click would: the outermost group, and with Ctrl or ⌘ the single paths inside it.
#[semio_framework_async_macros::async_test]
async fn a_frame_with_ctrl_reaches_through_groups_as_a_click_does() {
    for (ctrl, expected) in [(false, "parent"), (true, "child")] {
        let (mut app, meta) = inline_selection_app().await;
        let meta = with_utility(&meta, "selectDirect");
        let mut child = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("child".to_string().into()).expect("nonempty authored identity"), "child");
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut child).id = "child".into();
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut child).attributes.fill = Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid { color: [1.0, 0.0, 0.0, 1.0] });
        let mut group = semio_s_artifact_draw_drawing_model::create_layer_by_kind(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("group".to_string().into()).expect("nonempty authored identity"), "group");
        if let DrawingLayerNode::Group(group) = &mut group {
            group.base.id = "parent".into();
            group.children = vec![child].into();
        }
        load_drawing_fixture(&mut app, &DrawingSnapshot { id: "deep-frame".into(), layers: vec![group].into(), ..Default::default() }).await;
        settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }), &meta).await;
        settled(&mut app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: 0.0, y: 0.0, width: 800.0, height: 600.0, ctrl, ..Default::default() }), &meta).await;
        settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl, meta: false, space: false, shift: false, alt: false, x: 800.0, y: 600.0, width: 800.0, height: 600.0, samples: Vec::new() }), &meta).await;
        settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 800.0, y: 600.0, width: 800.0, height: 600.0, shift: false, ctrl, meta: false, cancelled: false }), &meta).await;
        assert_eq!(selected_strokes(&app).await, vec![expected.to_string()], "ctrl={ctrl}");
    }
}

/// 🪢️ One lasso as the host sends it, each command on its own: a press at the first corner, a move to each further one and the release at the last.
async fn lasso(app: &mut DrawingAppFixture, meta: &semio_plugin::ActionMeta, corners: &[[f64; 2]], shift: bool) -> bool {
    let at = |world: [f64; 2]| [world[0] + 400.0, world[1] + 300.0];
    let [x, y] = at(corners[0]);
    settled(app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x, y, width: 800.0, height: 600.0, shift, ..Default::default() }), meta).await;
    for corner in &corners[1..] {
        let [x, y] = at(*corner);
        settled(app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift, alt: false, x, y, width: 800.0, height: 600.0, samples: Vec::new() }), meta).await;
    }
    let [x, y] = at(corners[corners.len() - 1]);
    let (_, receipt) = settled(app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x, y, width: 800.0, height: 600.0, shift, ctrl: false, meta: false, cancelled: false }), meta).await;
    receipt.effects.iter().any(|effect| matches!(effect, Effect::Notify { .. }))
}

/// 🪢️ The lasso takes what lies wholly inside, Shift adds, taking nothing is said, a quick lasso is no fault and the selection outlives the change to Select.
#[semio_framework_async_macros::async_test]
async fn a_lasso_takes_what_lies_wholly_inside_and_its_selection_outlives_the_tool() {
    let (mut app, meta) = inline_selection_app().await;
    let layers: Vec<_> = [("left", -200.0), ("right", 100.0)].into_iter().map(|(id, x)| {
        let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(id.to_string().into()).expect("nonempty authored identity"), id);
        let base = semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer);
        base.id = id.into();
        base.transform.x = x;
        base.attributes.fill = Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid { color: [1.0, 0.0, 0.0, 1.0] });
        layer
    }).collect();
    load_drawing_fixture(&mut app, &DrawingSnapshot { id: "lasso".into(), layers: layers.into(), ..Default::default() }).await;
    settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }), &meta).await;
    let lassoing = with_utility(&meta, "selectLasso");
    let around = |left: f64, right: f64| [[left, -30.0], [right, -30.0], [right, 80.0], [left, 80.0]];
    assert!(!lasso(&mut app, &lassoing, &around(-230.0, -100.0), false).await);
    assert_eq!(selected_strokes(&app).await, ["left"]);
    assert!(!lasso(&mut app, &lassoing, &around(70.0, 200.0), true).await);
    let mut both = selected_strokes(&app).await;
    both.sort();
    assert_eq!(both, ["left", "right"], "Shift adds");
    let selecting = with_utility(&meta, "selectDirect");
    let before = app.snapshot().unwrap();
    lasso(&mut app, &selecting, &[[-168.0, 24.0], [-138.0, 24.0]], false).await;
    let after = app.snapshot().unwrap();
    for at in 0..2 {
        let x = |snapshot: &DrawingSnapshot| semio_s_artifact_draw_drawing_model::layer_base(&snapshot.layers[at]).transform.x;
        assert_eq!(x(&after), x(&before) + 30.0, "a drag under Select moves the whole lassoed selection");
    }
    assert!(lasso(&mut app, &lassoing, &around(-230.0, -175.0), false).await, "a lasso that only crosses a shape says what it takes");
    assert!(selected_strokes(&app).await.is_empty());
    lasso(&mut app, &lassoing, &[[0.0, 150.0], [60.0, 200.0]], false).await;
    assert!(selected_strokes(&app).await.is_empty(), "a lasso of two points encloses nothing and is no fault");
}

/// 🧰️ No tool without an action: one drag from a shape changes the drawing, the selection or the picture, or asks the host for something.
/// Pan is the host's own and Trace needs a picture, which its own law gives it.
#[semio_framework_async_macros::async_test]
async fn every_declared_tool_does_something_with_one_drag() {
    let definition = create_drawing_app();
    let tools: Vec<String> = definition.utilities.iter().map(|utility| utility.id.clone()).chain(definition.tools.iter().map(|tool| tool.id.clone())).filter(|id| !["transformMove", "trace", "editNodes"].contains(&id.as_str())).collect();
    for tool in tools {
        let (mut app, meta) = inline_selection_app().await;
        let layers: Vec<_> = [("source", 0.0, [1.0, 0.0, 0.0, 1.0]), ("target", 200.0, [0.0, 0.0, 1.0, 1.0])].into_iter().map(|(id, x, color)| {
            let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(id.to_string().into()).expect("nonempty authored identity"), id);
            let base = semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer);
            base.id = id.into();
            base.transform.x = x;
            base.attributes.fill = Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid { color });
            layer
        }).collect();
        load_drawing_fixture(&mut app, &DrawingSnapshot { id: "every-tool".into(), layers: layers.into(), ..Default::default() }).await;
        settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }), &meta).await;
        let targets = serde_json::to_string(&vec![serde_json::json!({ "granularity": DRAWING_INTERACTION_GRANULARITY, "id": "target" })]).unwrap();
        let admission = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::INTERACTION_SELECT_ACTION_ID, Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "domainId": DRAWING_INTERACTION_DOMAIN, "targets": targets, "merge": "replace", "method": "pick" }))), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap();
        semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.unwrap();
        let meta = with_utility(&meta, &tool);
        let painted = |scene: &semio_plugin::Canvas2dScene| format!("{}{:?}", scene.folded_layers_json(), scene.overlay_layers_json);
        let before = (app.snapshot().unwrap(), selected_strokes(&app).await, painted(&canvas_scene(rendered_drawing_canvas(&mut app, None, meta.view_state.as_ref().unwrap()).await.unwrap())));
        let mut asked = false;
        for command in [
            DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: 410.0, y: 310.0, width: 800.0, height: 600.0, ..Default::default() }),
            DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 470.0, y: 370.0, width: 800.0, height: 600.0, samples: Vec::new() }),
            DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: 470.0, y: 370.0, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled: false }),
        ] {
            let (_, receipt) = settled(&mut app, command, &meta).await;
            asked |= !receipt.effects.is_empty();
        }
        let after = (app.snapshot().unwrap(), selected_strokes(&app).await, painted(&canvas_scene(rendered_drawing_canvas(&mut app, None, meta.view_state.as_ref().unwrap()).await.unwrap())));
        assert!(asked || after != before, "{tool}: a drag does nothing");
    }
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
    assert_eq!(utility_ids, ["selectLasso", "selectDirect", "editNodes", "eyedropper", "transformMove"]);
    let tool_ids: Vec<&str> = definition.tools.iter().map(|tool| tool.id.as_str()).collect();
    assert_eq!(tool_ids, semio_s_artifact_draw_drawing_editor_interaction::DRAWING_AUTHORING_TOOLS);
    assert_eq!(definition.modes.iter().find(|mode| mode.id == "edit").unwrap().tools.iter().map(|tool| tool.as_str()).collect::<Vec<_>>(), tool_ids);
    let selects: Vec<&str> = definition.utilities.iter().filter(|utility| utility.category == Some(UtilityCategory::Selection)).map(|utility| utility.id.as_str()).collect();
    assert_eq!(selects, ["selectLasso", "selectDirect", "editNodes"]);
    let scene = definition.window_kinds.iter().find(|window| window.id == DRAWING_PLAY_WINDOW_CANVAS).expect("canvas window");
    assert_eq!(scene.utilities.len(), definition.utilities.len(), "every utility is scoped to the canvas window kind");
    let set_active_utility = definition.actions.iter().find(|action| action.id == SET_ACTIVE_UTILITY_ACTION_ID).expect("setActiveUtility app action");
    assert!(matches!(set_active_utility.kind, ActionKind::View));
    assert!(semio_framework::window_kind_actions(&definition, scene).iter().any(|action| action.id == SET_ACTIVE_UTILITY_ACTION_ID));
    assert!(!scene.actions.iter().any(|action| action.id == SET_ACTIVE_UTILITY_ACTION_ID), "app action stays canonical instead of being copied into the canvas window");
}

/// 🎚️ App tools expose their options without attaching them to a window utility.
#[semio_framework_async_macros::async_test]
async fn authoring_tool_measures_are_scoped_to_the_tool() {
    let (mut app, meta) = inline_selection_app().await;
    let meta = with_utility(&meta, "brush");
    let view = meta.view_state.as_deref().unwrap();
    let tools = semio_plugin::PluginApp::tool_measures(&mut app.0, view).await;
    let brush = tools.get("brush").expect("brush measures");
    assert!(tools.contains_key("text"));
    assert!(matches!(brush.as_slice(), [semio_plugin::WindowMeasure::Group { active_utility_id: None, children, .. }] if children.iter().any(|measure| matches!(measure, semio_plugin::WindowMeasure::Number { id, .. } if id.ends_with("brushSize")))));
    let windows = semio_plugin::PluginApp::window_measures(&mut app.0, view).await;
    assert!(!windows.get("drawing-canvas").unwrap().iter().any(|measure| matches!(measure, semio_plugin::WindowMeasure::Group { id, .. } if id == "drawing-play-measures.shape")));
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
                owned.active_utility_by_window_id.insert("other-canvas".into(), Some("selectLasso".into()));
                owned.active_utility_id = Some("editNodes".into());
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
        };
        let actual = semio_framework::resolve_initial_window_utility(input).unwrap();
        assert_eq!(serde_json::json!({"write":actual.write,"utilityId":actual.utility_id}), row["expected"], "{}", row["id"]);
    }
}

/// 🌄️ The canvas starts unarmed so an app tool is not masked.
#[semio_framework_async_macros::async_test]
async fn initial_canvas_utility_is_unarmed_in_the_manifest() {
    let definition = create_drawing_app();
    let canvas = definition.window_kinds.iter().find(|window| window.id == DRAWING_PLAY_WINDOW_CANVAS).unwrap();
    assert!(canvas.initial_utility_id.is_none());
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
    assert_eq!(serde_json::to_value(definition.tools.iter().map(|tool| &tool.id).collect::<Vec<_>>()).unwrap(), policy["tools"]);
}

/// ⌨️ An arrow key is a hold of several commands: its steps paint the moved selection without writing, the release writes it as one undo step and a cancel leaves no trace.
#[semio_framework_async_macros::async_test]
async fn a_held_arrow_key_paints_its_steps_and_commits_them_as_one_edit() {
    for end in ["commit", "cancel"] {
        let (mut app, mut meta) = inline_selection_app().await;
        std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_utility_id = Some("selectDirect".into());
        let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Held")).to_string().into()).expect("nonempty authored identity"), "Held");
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).id = "held".into();
        let before = DrawingSnapshot { id: "held-arrow".into(), layers: vec![layer].into(), ..Default::default() };
        load_drawing_fixture(&mut app, &before).await;
        settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }), &meta).await;
        let targets = serde_json::to_string(&vec![serde_json::json!({ "granularity": DRAWING_INTERACTION_GRANULARITY, "id": "held" })]).unwrap();
        let admission = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::INTERACTION_SELECT_ACTION_ID, Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "domainId": DRAWING_INTERACTION_DOMAIN, "targets": targets, "merge": "replace", "method": "pick" }))), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap();
        semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.unwrap();
        let held = |hold: &str| DrawingCommand::NudgeSelectionRight(nudge_selection_right::NudgeSelectionRight { hold: Some(hold.into()), times: Some(2) });
        let mut painted = [0.0; 2];
        for (step, painted) in painted.iter_mut().enumerate() {
            settled(&mut app, held("step"), &meta).await;
            let scene = canvas_scene(rendered_drawing_canvas(&mut app, None, meta.view_state.as_ref().unwrap()).await.unwrap());
            let records: Vec<serde_json::Value> = serde_json::from_str(&scene.folded_layers_json()).unwrap();
            *painted = records.iter().find(|record| record["id"] == "held").unwrap()["transform"][4].as_f64().unwrap();
            assert_eq!(app.snapshot().unwrap(), before, "{end}: step {step} writes nothing");
        }
        assert!(painted[0] > 0.0 && painted[1] == 2.0 * painted[0], "{end}: every step is painted: {painted:?}");
        settled(&mut app, held(end), &meta).await;
        let moved = semio_s_artifact_draw_drawing_model::layer_base(&app.snapshot().unwrap().layers[0]).transform.x;
        if end == "cancel" {
            assert_eq!(app.snapshot().unwrap(), before, "a cancelled hold leaves no trace");
            continue;
        }
        assert_eq!(moved, painted[1], "the release writes what was painted");
        assert_eq!(app.history_snapshot().await.unwrap().edit_count, 1, "the whole hold is one edit");
        artifact_laws::settle_history_verb_as(&mut app.0, "undo", &meta, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
        assert_eq!(semio_s_artifact_draw_drawing_model::layer_base(&app.snapshot().unwrap().layers[0]).transform.x, 0.0, "one undo takes the whole hold back");
    }
}

/// 🟦️ An app holding one rectangle per `(id, locked)`, all of them selected under `selectDirect`.
async fn arrow_app(layers: &[(&str, bool)]) -> (DrawingAppFixture, semio_plugin::ActionMeta) {
    let (mut app, mut meta) = inline_selection_app().await;
    std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_utility_id = Some("selectDirect".into());
    let layers: Vec<_> = layers.iter().map(|&(id, locked)| {
        let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(id.to_string().into()).expect("nonempty authored identity"), id);
        let base = semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer);
        base.id = id.into();
        base.locked = locked;
        layer
    }).collect();
    let ids: Vec<_> = layers.iter().map(|layer| layer_id(layer).to_string()).collect();
    load_drawing_fixture(&mut app, &DrawingSnapshot { id: "arrow-keys".into(), layers: layers.into(), ..Default::default() }).await;
    let targets = serde_json::to_string(&ids.iter().map(|id| serde_json::json!({ "granularity": DRAWING_INTERACTION_GRANULARITY, "id": id })).collect::<Vec<_>>()).unwrap();
    let admission = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::INTERACTION_SELECT_ACTION_ID, Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "domainId": DRAWING_INTERACTION_DOMAIN, "targets": targets, "merge": "replace", "method": "pick" }))), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap();
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.unwrap();
    (app, meta)
}

/// ⌨️ One command of a held press, as the shell sends it.
fn arrow(verb: &str, hold: &str, times: Option<u32>) -> DrawingCommand {
    let hold = Some(hold.to_string());
    match verb {
        "nudgeSelectionLeft" => DrawingCommand::NudgeSelectionLeft(nudge_selection_left::NudgeSelectionLeft { hold, times }),
        "nudgeSelectionRight" => DrawingCommand::NudgeSelectionRight(nudge_selection_right::NudgeSelectionRight { hold, times }),
        "nudgeSelectionRightFast" => DrawingCommand::NudgeSelectionRightFast(nudge_selection_right_fast::NudgeSelectionRightFast { hold, times }),
        "nudgeSelectionDown" => DrawingCommand::NudgeSelectionDown(nudge_selection_down::NudgeSelectionDown { hold, times }),
        other => panic!("the hold fixture names no command {other}"),
    }
}

fn place(app: &DrawingAppFixture, at: usize) -> [f64; 2] {
    let snapshot = app.snapshot().unwrap();
    let transform = &semio_s_artifact_draw_drawing_model::layer_base(&snapshot.layers[at]).transform;
    [transform.x, transform.y]
}

async fn undo(app: &mut DrawingAppFixture, meta: &semio_plugin::ActionMeta) {
    artifact_laws::settle_history_verb_as(&mut app.0, "undo", meta, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

/// ⌨️ The shared rows of the held press, each command run by the app on its own: two arrows together, a fast arrow, a lost focus and Escape.
#[semio_framework_async_macros::async_test]
async fn the_commands_of_a_held_press_add_up_when_the_app_runs_each_on_its_own() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🎮️commands/🕹️nudge-selection/🧪️tests/🧫️fixtures/⏸️hold.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let (mut app, meta) = arrow_app(&[("held", false)]).await;
        for sent in case["sent"].as_array().unwrap() {
            settled(&mut app, arrow(sent[0].as_str().unwrap(), sent[1].as_str().unwrap(), sent[2].as_u64().map(|times| times as u32)), &meta).await;
        }
        let moved = [case["moved"][0].as_f64().unwrap(), case["moved"][1].as_f64().unwrap()];
        assert_eq!(place(&app, 0), moved, "{}", case["name"]);
        assert_eq!(app.history_snapshot().await.unwrap().edit_count as u64, u64::from(moved != [0.0, 0.0]), "{}", case["name"]);
    }
}

/// ↩️ Undo during a held press takes back the edit before it; the press is relative and still lands. A locked layer in the selection stays where it is.
#[semio_framework_async_macros::async_test]
async fn a_held_press_lands_after_an_undo_and_leaves_a_locked_layer() {
    let (mut app, meta) = arrow_app(&[("free", false), ("locked", true)]).await;
    settled(&mut app, DrawingCommand::NudgeSelectionDown(nudge_selection_down::NudgeSelectionDown::default()), &meta).await;
    assert_eq!([place(&app, 0), place(&app, 1)], [[0.0, 1.0], [0.0, 0.0]]);
    settled(&mut app, arrow("nudgeSelectionRight", "step", Some(3)), &meta).await;
    undo(&mut app, &meta).await;
    assert_eq!(place(&app, 0), [0.0, 0.0], "undo takes back the earlier nudge");
    settled(&mut app, arrow("nudgeSelectionRight", "commit", None), &meta).await;
    assert_eq!([place(&app, 0), place(&app, 1)], [[3.0, 0.0], [0.0, 0.0]]);
    undo(&mut app, &meta).await;
    assert_eq!(place(&app, 0), [0.0, 0.0], "the whole press is one step");
}

/// 🔎️ The row `id` anywhere in the menu; rows over the row budget sit in submenus.
fn menu_row<'a>(rows: &'a [semio_plugin::ContextMenuItemSpec], id: &str) -> Option<&'a semio_plugin::ContextMenuItemSpec> {
    rows.iter().find_map(|row| if row.id == id { Some(row) } else { menu_row(row.children.as_deref().unwrap_or_default(), id) })
}

/// 🔗️ Two selected shapes offer the combine group on the canvas menu; its union row combines them as one undo step. One selected shape offers no group.
#[semio_framework_async_macros::async_test]
async fn the_menu_combines_two_selected_shapes_as_one_edit() {
    for (locale, group) in [(semio_ui_locale::Locale::En, "Combine"), (semio_ui_locale::Locale::De, "Kombinieren")] {
        let request = semio_plugin::ContextMenuRequest {
            menu: semio_plugin::UiMenuRef { id: "window".into(), args: None },
            surface: Some(semio_plugin::ContextMenuSurfaceTarget { surface_id: DRAWING_PLAY_WINDOW_CANVAS.into(), kind: "canvas2d".into(), hits: Vec::new(), selection: Vec::new(), text: None }),
            window_instance_id: None,
            point: None,
        };
        let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
        let (mut single, _) = arrow_app(&[("first", false)]).await;
        let menu = single.0.context_menu(&request, &view).await;
        assert!(menu_row(&menu, "combine").is_none(), "{menu:?}");
        let (mut app, meta) = arrow_app(&[("first", false), ("second", false)]).await;
        let menu = app.0.context_menu(&request, &view).await;
        let combine = menu_row(&menu, "combine").unwrap_or_else(|| panic!("{menu:?}"));
        assert_eq!(combine.label.as_deref(), Some(group));
        let rows = combine.children.as_ref().unwrap();
        assert_eq!(rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["combine.union", "combine.difference", "combine.intersection", "combine.xor"]);
        let command = semio_s_artifact_draw_drawing_editor::args_bridge::command_from_action(rows[0].action.as_deref().unwrap(), rows[0].args.as_ref()).expect("the row decodes");
        settled(&mut app, command, &meta).await;
        {
            let snapshot = app.snapshot().unwrap();
            assert_eq!(snapshot.layers.len(), 1);
            assert!(matches!(&snapshot.layers[0], semio_s_artifact_draw_drawing_model::DrawingLayerNode::Boolean(boolean) if boolean.operation.to_string_owner() == "union"));
        }
        assert_eq!(app.history_snapshot().await.unwrap().edit_count, 1);
        undo(&mut app, &meta).await;
        assert_eq!(app.snapshot().unwrap().layers.len(), 2);
    }
}

/// 〰️ A wide stroked path and a filled, stroked rectangle, all deselected, under `selectDirect` with the camera at the origin.
async fn lined_app() -> (DrawingAppFixture, semio_plugin::ActionMeta) {
    use semio_s_artifact_draw_drawing_model as model;
    let (mut app, mut meta) = inline_selection_app().await;
    std::sync::Arc::make_mut(meta.view_state.as_mut().unwrap()).active_utility_id = Some("selectDirect".into());
    let identity = |id: &str| model::identity::DrawingIdentity::admit(id.to_string().into()).expect("nonempty authored identity");
    let stroke = model::StrokeStyle { color: [0.0, 0.0, 0.0, 1.0], width: 12.0, cap: model::stroke::StrokeCap::Butt, join: model::stroke::StrokeJoin::Miter, dash: None, paint: None, miter_limit: None, dash_offset: None, align: None, start_arrow: None, end_arrow: None };
    let mut line = model::create_drawing_path_layer(identity("line"), "line", vec![model::PathSegment::Move { to: [-150.0, -60.0] }, model::PathSegment::Line { to: [-50.0, -60.0] }, model::PathSegment::Line { to: [-50.0, 40.0] }].into_iter().collect());
    model::layer_base_mut(&mut line).id = "line".into();
    model::layer_base_mut(&mut line).attributes.stroke = Some(stroke.clone());
    let mut both = model::create_drawing_shape_layer_rect(identity("both"), "both");
    let base = model::layer_base_mut(&mut both);
    base.id = "both".into();
    base.transform.x = 40.0;
    base.transform.y = -20.0;
    base.attributes.fill = Some(model::FillStyle::Solid { color: [1.0, 0.0, 0.0, 1.0] });
    base.attributes.stroke = Some(stroke);
    load_drawing_fixture(&mut app, &DrawingSnapshot { id: "lined".into(), layers: vec![line, both].into(), ..Default::default() }).await;
    settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }), &meta).await;
    (app, meta)
}

/// 🖱️ One drag between two world points as the host sends it; equal points are a click.
async fn dragged(app: &mut DrawingAppFixture, meta: &semio_plugin::ActionMeta, from: [f64; 2], to: [f64; 2]) -> Vec<String> {
    let ([x, y], [end_x, end_y]) = ([from[0] + 400.0, from[1] + 300.0], [to[0] + 400.0, to[1] + 300.0]);
    settled(app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x, y, width: 800.0, height: 600.0, ..Default::default() }), meta).await;
    if from != to {
        settled(app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: end_x, y: end_y, width: 800.0, height: 600.0, samples: Vec::new() }), meta).await;
    }
    settled(app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: end_x, y: end_y, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled: false }), meta).await;
    selected_strokes(app).await
}

/// 🎯️ A click takes a stroked path on its stroke only, and a filled and stroked shape on either.
#[semio_framework_async_macros::async_test]
async fn a_click_takes_a_stroke_on_its_width_and_a_filled_shape_on_fill_or_stroke() {
    for (at, expected) in [([-100.0, -60.0], vec!["line"]), ([-100.0, -30.0], vec![]), ([37.0, 20.0], vec!["both"]), ([100.0, 20.0], vec!["both"])] {
        let (mut app, meta) = lined_app().await;
        assert_eq!(dragged(&mut app, &meta, at, at).await, expected, "{at:?}");
    }
}

/// ⬛️ A frame drawn to the left takes a stroked path it touches, and not one whose angle it only lies in.
#[semio_framework_async_macros::async_test]
async fn a_crossing_frame_takes_a_stroke_it_touches() {
    for (from, to, expected) in [([-80.0, -40.0], [-110.0, -80.0], vec!["line"]), ([-70.0, -10.0], [-130.0, -40.0], vec![])] {
        let (mut app, meta) = lined_app().await;
        assert_eq!(dragged(&mut app, &meta, from, to).await, expected, "{from:?} to {to:?}");
    }
}

/// 🪢️ A lasso takes a stroked path whose whole width it holds, and not one it cuts.
#[semio_framework_async_macros::async_test]
async fn a_lasso_takes_a_stroke_it_holds_whole() {
    for (bottom, expected) in [(60.0, vec!["line"]), (10.0, vec![])] {
        let (mut app, meta) = lined_app().await;
        let meta = with_utility(&meta, "selectLasso");
        lasso(&mut app, &meta, &[[-170.0, -80.0], [-30.0, -80.0], [-30.0, bottom], [-170.0, bottom]], false).await;
        assert_eq!(selected_strokes(&app).await, expected, "down to {bottom}");
    }
}

/// 🎨️ The painted record of the layer `held`.
async fn painted_record(app: &mut DrawingAppFixture, meta: &semio_plugin::ActionMeta) -> serde_json::Value {
    let scene = canvas_scene(rendered_drawing_canvas(app, None, meta.view_state.as_ref().unwrap()).await.unwrap());
    let records: Vec<serde_json::Value> = serde_json::from_str(&scene.folded_layers_json()).unwrap();
    records.into_iter().find(|record| record["id"] == "held").expect("the held layer is painted")
}

/// 🎚️ One press of the control of `field`: two values held, then the release or Escape.
async fn a_press_paints_then_writes_once_or_not_at_all(field: &str, first: &str, last: &str) {
    for end in ["commit", "escape"] {
        let (mut app, meta) = arrow_app(&[("held", false)]).await;
        let before = app.snapshot().unwrap();
        let base = painted_record(&mut app, &meta).await;
        let send = |value: &str, commit: bool| semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "field": field, "layerIds": vec!["held"], "value": value, "gesture": "press:1", "commit": commit }));
        for value in [first, last] {
            held_control(&mut app, &meta, send(value, false)).await;
            assert_eq!(app.snapshot().unwrap(), before, "{field}: a held value writes nothing");
        }
        let shown = painted_record(&mut app, &meta).await;
        assert_ne!(shown, base, "{field}: the held value is painted");
        if end == "escape" {
            held_control(&mut app, &meta, semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "field": field, "layerIds": vec!["held"], "gesture": "press:1", "abort": "blur" }))).await;
            assert_eq!(app.snapshot().unwrap(), before, "{field}: Escape writes nothing");
            assert_eq!(painted_record(&mut app, &meta).await, base, "{field}: Escape paints the old value again");
            assert_eq!(app.history_snapshot().await.unwrap().edit_count, 0, "{field}: a cancelled press is no edit");
            continue;
        }
        held_control(&mut app, &meta, send(last, true)).await;
        assert_eq!(painted_record(&mut app, &meta).await, shown, "{field}: the release writes what was painted");
        assert_eq!(app.history_snapshot().await.unwrap().edit_count, 1, "{field}: the press is one edit");
        undo(&mut app, &meta).await;
        assert_eq!(app.snapshot().unwrap(), before, "{field}: one undo takes the press back");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_held_colour_or_stroke_width_paints_without_writing_and_releases_as_one_edit() {
    for (field, first, last) in [("fillColor", "#00ff00", "#0000ff"), ("strokeColor", "#00ff00", "#0000ff"), ("strokeWidth", "4", "8")] {
        a_press_paints_then_writes_once_or_not_at_all(field, first, last).await;
    }
}

#[semio_framework_async_macros::async_test]
async fn a_held_opacity_paints_without_writing_and_releases_as_one_edit() {
    a_press_paints_then_writes_once_or_not_at_all("opacity", "0.5", "0.25").await;
}

/// ⌫️ The table is the manifest: under every tool but node editing an arrow moves the selection and Delete removes it.
#[semio_framework_async_macros::async_test]
async fn the_arrow_keys_and_delete_act_on_the_selection_under_every_tool() {
    let definition = create_drawing_app();
    let tools: Vec<String> = definition.utilities.iter().map(|utility| utility.id.clone()).chain(definition.tools.iter().map(|tool| tool.id.clone())).filter(|id| id != "editNodes").collect();
    for tool in tools {
        let (mut app, meta) = arrow_app(&[("held", false)]).await;
        let meta = with_utility(&meta, &tool);
        settled(&mut app, DrawingCommand::NudgeSelectionRight(nudge_selection_right::NudgeSelectionRight::default()), &meta).await;
        assert_eq!(place(&app, 0), [1.0, 0.0], "{tool}: an arrow moves the selection");
        settled(&mut app, DrawingCommand::DeleteSelection(delete_selection::DeleteSelection {}), &meta).await;
        assert!(app.snapshot().unwrap().layers.is_empty(), "{tool}: Delete removes the selection");
    }
}

/// 🖊️ While a pen draft is open the keys are the draft's; Escape ends and selects the path, which the keys then act on.
#[semio_framework_async_macros::async_test]
async fn an_open_pen_draft_keeps_delete_and_the_arrow_keys_from_the_selection() {
    let (mut app, meta) = arrow_app(&[("held", false)]).await;
    settled(&mut app, DrawingCommand::SetCamera(set_camera::SetCamera { camera: store::Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } }), &meta).await;
    let meta = with_utility(&meta, "pen");
    for x in [600.0, 650.0] {
        settled(&mut app, DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x, y: 500.0, width: 800.0, height: 600.0, ..Default::default() }), &meta).await;
        settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x, y: 500.0, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled: false }), &meta).await;
    }
    let before = app.snapshot().unwrap();
    settled(&mut app, DrawingCommand::NudgeSelectionRight(nudge_selection_right::NudgeSelectionRight::default()), &meta).await;
    settled(&mut app, DrawingCommand::DeleteSelection(delete_selection::DeleteSelection {}), &meta).await;
    assert_eq!(app.snapshot().unwrap(), before, "the draft owns the keys");
    settled(&mut app, DrawingCommand::CanvasEscape(canvas_escape::CanvasEscape {}), &meta).await;
    assert_eq!(app.snapshot().unwrap().layers.len(), 2, "the two drawn points stay as a path");
    let drawn = place(&app, 1);
    settled(&mut app, DrawingCommand::NudgeSelectionRight(nudge_selection_right::NudgeSelectionRight::default()), &meta).await;
    assert_eq!([place(&app, 0), place(&app, 1)], [[0.0, 0.0], [drawn[0] + 1.0, drawn[1]]], "without a draft the arrow moves the new path");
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
    let mut after = edit_fill(before.as_ref(), &edit).unwrap();
    let Some(semio_s_artifact_draw_drawing_model::FillStyle::LinearGradient { x1, y1, x2, y2, .. }) = after.as_mut() else { panic!("a linear gradient") };
    (*x1, *y1, *x2, *y2) = (0.0, 48.0, 128.0, 48.0);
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
    for row in fixture["tools"].as_array().unwrap() {
        let tool = definition.tools.iter().find(|tool| Some(tool.id.as_str()) == row["tool"].as_str()).unwrap();
        assert_eq!(tool.keys.as_deref(), row["keys"].as_str());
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
    const OPEN: [(&str, &str, &str); 1] = [("editSelection:operation=toggleBold", "ui.shell.panelAnchor.topLeft", "undecided whether mod+b stays Bold or opens the shell's top left panel")];
    for apple in [false, true] {
        let mut conflicts = shortcut_conflicts(&rows, apple);
        conflicts.retain(|conflict| !OPEN.iter().any(|(first, second, _)| conflict.first == *first && conflict.second == *second));
        assert_eq!(conflicts, [], "apple: {apple}");
    }
}

/// 🖌️ Stroke paint is one undoable edit and the mounted owner closes after redo.
#[semio_framework_async_macros::async_test]
async fn edit_stroke_paint_undo_redo_and_close() {
    let source:serde_json::Value=serde_json::from_str(include_str!("../../../🎮️commands/🖌️edit-stroke-paint/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let original:serde_json::Value=serde_json::from_str(include_str!("../../../../🧬️schema/✅️validation/🧪️.json")).unwrap();
    let document:DrawingSnapshot=serde_json::from_value(original["base"].clone()).unwrap();
    let case=&source["cases"][0];let id=case["layerId"].as_str().unwrap().to_string();
    let before=semio_s_artifact_draw_drawing_model::find_drawing_layer(&document,&id).unwrap().clone();
    let mut after=before.clone();
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut after).attributes.stroke.as_mut().unwrap().paint=Some(serde_json::from_value(case["paint"].clone()).unwrap());
    let edit=serde_json::from_value(case["edit"].clone()).unwrap();
    let mut app=drawing_app().await;load_drawing_fixture(&mut app,&document).await;
    artifact_laws::assert_undo_redo_round_trip(&mut app.0,DrawingCommand::EditStrokePaint(semio_s_artifact_draw_drawing_editor_commands::edit_stroke_paint::EditStrokePaint{layer_id:id.clone(),edit:Box::new(edit)}),|app|semio_s_artifact_draw_drawing_model::find_drawing_layer(&app.snapshot().unwrap(),&id).unwrap().clone(),before,after,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx()).await;
    artifact_laws::close_registered_fixture_app(&mut app.0,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,app.1.cx()).expect("stroke paint owner closes");
    assert!(app.close_terminal_is_empty());
}
