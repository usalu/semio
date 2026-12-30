//! 🔁️ A short edit that another editor's change overtakes lands on the shell's rerun: the same command again, against the
//! new document, once.

use super::*;
use artifact_laws::{fixture_identity, meta, OriginalFixtureScope};

const POLICY: semio_plugin::MountedOwnerPolicyV1 = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;

async fn window(actor: &str) -> DrawingAppFixture {
    let mut app = artifact_laws::new_app_with_registry::<semio_plugin::EditorApp<DrawingPlayApp>>(|| semio_plugin::App { definition: create_drawing_app(), examples: Vec::new() }, semio_os_kernel::ActorId(actor.into()), POLICY, &mut fixture_identity()).await;
    app.bind_instance_id(meta("local").instance_id).await;
    DrawingAppFixture(app, OriginalFixtureScope::admit())
}

fn author(actor: &str, utility: &str) -> semio_plugin::ActionMeta {
    let mut action = meta(actor);
    let authoring = semio_s_artifact_draw_drawing_editor_interaction::DRAWING_AUTHORING_TOOLS.contains(&utility);
    action.view_state = Some(ViewModel { window_id: Some("drawing-canvas".into()), window_instances: vec![semio_plugin::ViewWindowInstance { id: "drawing-canvas".into(), window_kind_id: "drawing-composite".into() }], active_utility_id: (!authoring).then(|| utility.into()), active_tool_id: authoring.then(|| utility.into()), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.into());
    action
}

async fn exchange(a: &mut DrawingAppFixture, b: &mut DrawingAppFixture) {
    for _ in 0..3 {
        a.0.tick_backbone(&mut fixture_identity(), a.1.cx()).await.expect("a folds b's events");
        b.0.tick_backbone(&mut fixture_identity(), b.1.cx()).await.expect("b folds a's events");
    }
}

fn down(x: f64, y: f64) -> DrawingCommand {
    DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { x, y, width: 1000.0, height: 800.0, ..Default::default() })
}

fn travel(x: f64, y: f64) -> DrawingCommand {
    DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, shift: false, alt: false, x, y, width: 1000.0, height: 800.0, samples: Vec::new() })
}

fn up(x: f64, y: f64) -> DrawingCommand {
    DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x, y, width: 1000.0, height: 800.0, shift: false, ctrl: false, meta: false, cancelled: false })
}

fn position(app: &DrawingAppFixture, id: &str) -> (f64, f64) {
    let document = app.snapshot().expect("materialize projection");
    let transform = &semio_s_artifact_draw_drawing_model::layer_base(semio_s_artifact_draw_drawing_model::find_drawing_layer(&document, id).expect("the layer")).transform;
    (transform.x, transform.y)
}

/// 🏁️ Dispatches `command`, lets `a`'s edit arrive before it publishes, and reruns it as the shell does after
/// `interactive-job.stale`.
async fn overtaken(a: &mut DrawingAppFixture, b: &mut DrawingAppFixture, command: DrawingCommand, meta: &semio_plugin::ActionMeta) {
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut b.0, &command, meta, POLICY, &mut fixture_identity(), b.1.cx()).await.expect("admitted");
    settled(a, DrawingCommand::NudgeSelectionRight(nudge_selection_right::NudgeSelectionRight::default()), &author("user:ueli#first", "selectDirect")).await;
    exchange(a, b).await;
    let first = artifact_laws::settle_registered_typed_operation(&mut b.0, meta.instance_id, POLICY, &mut fixture_identity(), b.1.cx()).await;
    if first.is_err() {
        settled(b, command, meta).await;
    }
    exchange(a, b).await;
}

async fn shared_rectangle(channel: &str) -> (DrawingAppFixture, DrawingAppFixture, String) {
    let _boot = drawing_app().await;
    let (mut a, mut b) = (window("user:ueli#first").await, window("user:ueli#second").await);
    let (near, far) = store::os_store::backbone::MemoryBackbone::pair(channel, channel).await;
    a.0.attach_backbone(store::os_store::backbone::Backbones::Memory(near)).await.expect("attach a");
    b.0.attach_backbone(store::os_store::backbone::Backbones::Memory(far)).await.expect("attach b");
    let draw = author("user:ueli#first", "shapeRect");
    settled(&mut a, down(500.0, 400.0), &draw).await;
    settled(&mut a, travel(600.0, 500.0), &draw).await;
    settled(&mut a, up(600.0, 500.0), &draw).await;
    exchange(&mut a, &mut b).await;
    let id = last_layer_id(&a);
    let select = author("user:ueli#second", "selectDirect");
    settled(&mut b, down(550.0, 450.0), &select).await;
    settled(&mut b, up(550.0, 450.0), &select).await;
    (a, b, id)
}

async fn part(mut a: DrawingAppFixture, mut b: DrawingAppFixture) {
    a.0.detach_backbone().await.expect("release a");
    b.0.detach_backbone().await.expect("release b");
}

#[semio_framework_async_macros::async_test]
async fn a_finished_drag_overtaken_by_another_edit_still_lands_once() {
    let (mut a, mut b, id) = shared_rectangle("mem://draw-rerun-drag").await;
    let drag = author("user:ueli#second", "selectDirect");
    let start = position(&b, &id);
    settled(&mut b, down(550.0, 450.0), &drag).await;
    settled(&mut b, travel(550.0, 490.0), &drag).await;
    overtaken(&mut a, &mut b, up(550.0, 490.0), &drag).await;
    let end = position(&b, &id);
    assert!(end.1 > start.1, "the drag is not lost: {start:?} {end:?}");
    assert_eq!(position(&a, &id), end);
    part(a, b).await;
}

#[semio_framework_async_macros::async_test]
async fn a_menu_command_overtaken_by_another_edit_lands_once() {
    let (mut a, mut b, id) = shared_rectangle("mem://draw-rerun-menu").await;
    let start = position(&b, &id);
    overtaken(&mut a, &mut b, DrawingCommand::NudgeSelectionDown(nudge_selection_down::NudgeSelectionDown::default()), &author("user:ueli#second", "selectDirect")).await;
    let once = position(&b, &id);
    assert!(once.1 > start.1);
    settled(&mut b, DrawingCommand::NudgeSelectionDown(nudge_selection_down::NudgeSelectionDown::default()), &author("user:ueli#second", "selectDirect")).await;
    let twice = position(&b, &id);
    assert!(((twice.1 - once.1) - (once.1 - start.1)).abs() < 1e-9, "the overtaken command applied exactly once");
    part(a, b).await;
}

#[semio_framework_async_macros::async_test]
async fn a_typed_value_overtaken_by_another_edit_lands() {
    let (mut a, mut b, id) = shared_rectangle("mem://draw-rerun-typed").await;
    let typed = DrawingCommand::PatchLayer(patch_layer::PatchLayer { layer_id: id.clone(), field: "opacity".into(), value: "0.5".into() });
    overtaken(&mut a, &mut b, typed, &author("user:ueli#second", "selectDirect")).await;
    let opacity = |app: &DrawingAppFixture| semio_s_artifact_draw_drawing_model::layer_base(semio_s_artifact_draw_drawing_model::find_drawing_layer(&app.snapshot().expect("projection"), &id).expect("the layer")).attributes.opacity;
    assert_eq!(opacity(&b), 0.5);
    assert_eq!(opacity(&a), 0.5);
    part(a, b).await;
}

#[semio_framework_async_macros::async_test]
async fn a_pen_path_finished_by_enter_and_overtaken_is_not_lost() {
    let (mut a, mut b, _) = shared_rectangle("mem://draw-rerun-pen").await;
    let pen = author("user:ueli#second", "pen");
    for point in [[100.0, 100.0], [200.0, 120.0], [220.0, 220.0]] {
        settled(&mut b, down(point[0], point[1]), &pen).await;
        settled(&mut b, up(point[0], point[1]), &pen).await;
    }
    let before = b.snapshot().expect("projection").layers.len();
    overtaken(&mut a, &mut b, DrawingCommand::CanvasCommitDraft(canvas_commit_draft::CanvasCommitDraft {}), &pen).await;
    assert_eq!(b.snapshot().expect("projection").layers.len(), before + 1);
    assert_eq!(a.snapshot().expect("projection").layers.len(), before + 1);
    part(a, b).await;
}

/// 🖐️ A press, a travel and a release with the platform modifier `held`.
async fn gesture(app: &mut DrawingAppFixture, from: [f64; 2], to: [f64; 2], held: bool, meta: &semio_plugin::ActionMeta) -> DrawingCommand {
    settled(app, down(from[0], from[1]), meta).await;
    settled(app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: held, meta: false, shift: false, alt: false, x: to[0], y: to[1], width: 1000.0, height: 800.0, samples: Vec::new() }), meta).await;
    DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x: to[0], y: to[1], width: 1000.0, height: 800.0, shift: false, ctrl: held, meta: false, cancelled: false })
}

async fn select(app: &mut DrawingAppFixture, id: &str, meta: &semio_plugin::ActionMeta) {
    let targets = serde_json::to_string(&[serde_json::json!({"granularity": DRAWING_INTERACTION_GRANULARITY, "id": id})]).unwrap();
    let admission = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, semio_framework::INTERACTION_SELECT_ACTION_ID, Some(semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({"domainId": DRAWING_INTERACTION_DOMAIN, "targets": targets, "merge": "replace", "method": "pick"}))), meta, &mut fixture_identity(), app.1.cx(), POLICY.close).await.expect("select");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admission, app.1.cx()).await.expect("selected");
}

/// 🏁️ `b`'s release is overtaken by `a` setting the opacity of `edited`; answers whether the rerun was accepted.
async fn overtaken_by(a: &mut DrawingAppFixture, b: &mut DrawingAppFixture, edited: &str, release: DrawingCommand, meta: &semio_plugin::ActionMeta) -> bool {
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut b.0, &release, meta, POLICY, &mut fixture_identity(), b.1.cx()).await.expect("admitted");
    let edit = DrawingCommand::PatchLayer(patch_layer::PatchLayer { layer_id: edited.into(), field: "opacity".into(), value: "0.5".into() });
    settled(a, edit, &author("user:ueli#first", "selectDirect")).await;
    exchange(a, b).await;
    let mut accepted = artifact_laws::settle_registered_typed_operation(&mut b.0, meta.instance_id, POLICY, &mut fixture_identity(), b.1.cx()).await.is_ok();
    if !accepted {
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut b.0, &release, meta, POLICY, &mut fixture_identity(), b.1.cx()).await.expect("admitted again");
        accepted = artifact_laws::settle_registered_typed_operation(&mut b.0, meta.instance_id, POLICY, &mut fixture_identity(), b.1.cx()).await.is_ok();
    }
    exchange(a, b).await;
    accepted
}

fn layer(app: &DrawingAppFixture, id: &str) -> DrawingLayerNode {
    semio_s_artifact_draw_drawing_model::find_drawing_layer(&app.snapshot().expect("projection"), id).expect("the layer").clone()
}

/// 📐️ Two editors, a layer of `a`'s and, last and selected by `b`, a rectangle or a pen path of `b`'s.
async fn two_layers(channel: &str, utility: &str) -> (DrawingAppFixture, DrawingAppFixture, String, String) {
    let (mut a, mut b, other) = shared_rectangle(channel).await;
    let draw = author("user:ueli#second", utility);
    if utility == "pen" {
        for point in [[200.0, 200.0], [260.0, 200.0], [260.0, 260.0]] {
            settled(&mut b, down(point[0], point[1]), &draw).await;
            settled(&mut b, up(point[0], point[1]), &draw).await;
        }
        settled(&mut b, DrawingCommand::CanvasCommitDraft(canvas_commit_draft::CanvasCommitDraft {}), &draw).await;
    } else {
        settled(&mut b, down(200.0, 200.0), &draw).await;
        settled(&mut b, travel(300.0, 250.0), &draw).await;
        settled(&mut b, up(300.0, 250.0), &draw).await;
    }
    exchange(&mut a, &mut b).await;
    let own = last_layer_id(&b);
    select(&mut b, &own, &author("user:ueli#second", "selectDirect")).await;
    (a, b, own, other)
}

async fn skew(channel: &str, edit_own: bool) {
    let (mut a, mut b, own, other) = two_layers(channel, "shapeRect").await;
    let meta = author("user:ueli#second", "selectDirect");
    let before = layer(&b, &own);
    let release = gesture(&mut b, [250.0, 200.0], [275.0, 200.0], true, &meta).await;
    let accepted = overtaken_by(&mut a, &mut b, if edit_own { &own } else { &other }, release, &meta).await;
    let sheared = semio_s_artifact_draw_drawing_model::layer_base(&layer(&b, &own)).transform != semio_s_artifact_draw_drawing_model::layer_base(&before).transform;
    assert_eq!((accepted, sheared), (!edit_own, !edit_own));
    assert_eq!(layer(&a, &own), layer(&b, &own));
    part(a, b).await;
}

async fn node_drag(channel: &str, edit_own: bool) {
    let (mut a, mut b, own, other) = two_layers(channel, "pen").await;
    let meta = author("user:ueli#second", "editNodes");
    let segments = |node: DrawingLayerNode| match node {
        DrawingLayerNode::Path(path) => path.segments,
        _ => panic!("a pen path"),
    };
    let before = segments(layer(&b, &own));
    let release = gesture(&mut b, [260.0, 200.0], [280.0, 220.0], false, &meta).await;
    let accepted = overtaken_by(&mut a, &mut b, if edit_own { &own } else { &other }, release, &meta).await;
    let moved = segments(layer(&b, &own)) != before;
    assert_eq!((accepted, moved), (!edit_own, !edit_own));
    assert_eq!(layer(&a, &own), layer(&b, &own));
    part(a, b).await;
}

#[semio_framework_async_macros::async_test]
async fn a_shear_lands_when_another_layer_was_edited_meanwhile() {
    skew("mem://draw-rerun-skew-other", false).await;
}

#[semio_framework_async_macros::async_test]
async fn a_shear_is_refused_when_its_layer_was_edited_meanwhile() {
    skew("mem://draw-rerun-skew-own", true).await;
}

#[semio_framework_async_macros::async_test]
async fn a_node_drag_lands_when_another_layer_was_edited_meanwhile() {
    node_drag("mem://draw-rerun-node-other", false).await;
}

#[semio_framework_async_macros::async_test]
async fn a_node_drag_is_refused_when_its_layer_was_edited_meanwhile() {
    node_drag("mem://draw-rerun-node-own", true).await;
}
