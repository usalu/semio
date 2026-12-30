//! 👯️ Two real Drawing editors on one document over the framework's in-memory backbone: concurrent edits of one layer, a
//! removal under the other editor's drag, undo of each author's own work, a short disconnect and the departure of presence.
//!
//! The two editors are one person's two windows: one user, two session actors (`user:{userId}#{sessionId}`). The store takes
//! edit authorship and the undo scope from the actor it was opened with, so each editor is opened with its own.

use super::*;
use artifact_laws::{fixture_identity, meta, OriginalFixtureScope};

const POLICY: semio_plugin::MountedOwnerPolicyV1 = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
const FIRST: &str = "user:ueli#first";
const SECOND: &str = "user:ueli#second";

async fn window(actor: &str) -> DrawingAppFixture {
    let mut app = artifact_laws::new_app_with_registry::<semio_plugin::EditorApp<DrawingPlayApp>>(|| semio_plugin::App { definition: create_drawing_app(), examples: Vec::new() }, semio_os_kernel::ActorId(actor.into()), POLICY, &mut fixture_identity()).await;
    app.bind_instance_id(meta("local").instance_id).await;
    DrawingAppFixture(app, OriginalFixtureScope::admit())
}

async fn two_editors(channel: &str) -> (DrawingAppFixture, DrawingAppFixture) {
    let _boot = drawing_app().await;
    let (mut a, mut b) = (window(FIRST).await, window(SECOND).await);
    let (near, far) = store::os_store::backbone::MemoryBackbone::pair(channel, channel).await;
    a.0.attach_backbone(store::os_store::backbone::Backbones::Memory(near)).await.expect("attach a");
    b.0.attach_backbone(store::os_store::backbone::Backbones::Memory(far)).await.expect("attach b");
    (a, b)
}

fn author(actor: &str, utility: &str) -> semio_plugin::ActionMeta {
    let mut action = meta(actor);
    let authoring = semio_s_artifact_draw_drawing_editor_interaction::DRAWING_AUTHORING_TOOLS.contains(&utility);
    action.view_state = Some(ViewModel { window_id: Some("drawing-canvas".into()), window_instances: vec![semio_plugin::ViewWindowInstance { id: "drawing-canvas".into(), window_kind_id: "drawing-composite".into() }], active_utility_id: (!authoring).then(|| utility.into()), active_tool_id: authoring.then(|| utility.into()), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.into());
    action
}

/// 🔁️ Both editors fold what the other one queued.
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
    DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x, y, width: 1000.0, height: 800.0, samples: Vec::new() })
}

fn up(x: f64, y: f64) -> DrawingCommand {
    DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { world_x: None, world_y: None, alt: false, x, y, width: 1000.0, height: 800.0, shift: false, ctrl: false, meta: false, cancelled: false })
}

/// 🟥️ Editor `a` draws one rectangle, both editors hold it, and `b` selects it with a click.
async fn shared_rectangle(a: &mut DrawingAppFixture, b: &mut DrawingAppFixture) -> String {
    let draw = author(FIRST, "shapeRect");
    settled(a, down(500.0, 400.0), &draw).await;
    settled(a, travel(600.0, 500.0), &draw).await;
    settled(a, up(600.0, 500.0), &draw).await;
    exchange(a, b).await;
    let id = last_layer_id(a);
    assert_eq!(last_layer_id(b), id, "b holds a's rectangle");
    let select = author(SECOND, "selectDirect");
    settled(b, down(550.0, 450.0), &select).await;
    settled(b, up(550.0, 450.0), &select).await;
    id
}

fn position(app: &DrawingAppFixture, id: &str) -> Option<(f64, f64)> {
    let document = app.snapshot().expect("materialize projection");
    semio_s_artifact_draw_drawing_model::find_drawing_layer(&document, id).map(|layer| {
        let transform = &semio_s_artifact_draw_drawing_model::layer_base(layer).transform;
        (transform.x, transform.y)
    })
}

async fn part(mut a: DrawingAppFixture, mut b: DrawingAppFixture) {
    a.0.detach_backbone().await.expect("release a");
    b.0.detach_backbone().await.expect("release b");
}

#[semio_framework_async_macros::async_test]
async fn concurrent_edits_of_one_layer_converge_and_each_author_undoes_only_their_own() {
    let (mut a, mut b) = two_editors("mem://draw-two-editors-undo").await;
    let id = shared_rectangle(&mut a, &mut b).await;
    let start = position(&a, &id).expect("the shared rectangle");
    let (left, right) = (author(FIRST, "selectDirect"), author(SECOND, "selectDirect"));
    settled(&mut a, DrawingCommand::NudgeSelectionRight(nudge_selection_right::NudgeSelectionRight::default()), &left).await;
    settled(&mut b, DrawingCommand::NudgeSelectionDown(nudge_selection_down::NudgeSelectionDown::default()), &right).await;
    exchange(&mut a, &mut b).await;
    let both = position(&a, &id).expect("the edited rectangle");
    assert_eq!(position(&b, &id), Some(both), "both editors converge");
    assert!(both.0 > start.0 && both.1 > start.1, "neither edit is lost: {start:?} {both:?}");
    artifact_laws::settle_history_verb_as(&mut a.0, "undo", &left, left.instance_id, POLICY, &mut fixture_identity(), a.1.cx()).await;
    exchange(&mut a, &mut b).await;
    assert_eq!(position(&a, &id), Some((start.0, both.1)), "a's undo takes back a's nudge only");
    assert_eq!(position(&b, &id), position(&a, &id));
    artifact_laws::settle_history_verb_as(&mut b.0, "undo", &right, right.instance_id, POLICY, &mut fixture_identity(), b.1.cx()).await;
    exchange(&mut a, &mut b).await;
    assert_eq!(position(&a, &id), Some(start), "b's undo takes back b's nudge only");
    assert_eq!(position(&b, &id), Some(start));
    part(a, b).await;
}

#[semio_framework_async_macros::async_test]
async fn a_layer_removed_under_the_other_editors_drag_ends_that_drag_with_a_notice() {
    let (mut a, mut b) = two_editors("mem://draw-two-editors-delete").await;
    let id = shared_rectangle(&mut a, &mut b).await;
    let drag = author(SECOND, "selectDirect");
    settled(&mut b, down(550.0, 450.0), &drag).await;
    settled(&mut b, travel(570.0, 470.0), &drag).await;
    settled(&mut a, DrawingCommand::DeleteSelection(delete_selection::DeleteSelection {}), &author(FIRST, "selectDirect")).await;
    exchange(&mut a, &mut b).await;
    let (_, moved) = settled(&mut b, travel(590.0, 490.0), &drag).await;
    let (_, released) = settled(&mut b, up(590.0, 490.0), &drag).await;
    assert!(moved.effects.iter().chain(&released.effects).any(|effect| matches!(effect, Effect::Notify { .. })), "b is told why the drag ended");
    exchange(&mut a, &mut b).await;
    assert_eq!(position(&a, &id), None);
    assert_eq!(position(&b, &id), None, "the release resurrects nothing");
    part(a, b).await;
}

/// 🤲️ Law: a live drag goes on whatever changes under it, one's own change or somebody else's, and lands on what the layer
/// has become; only a dragged layer that is gone ends it, without an edit.
#[semio_framework_async_macros::async_test]
async fn a_live_drag_goes_on_whatever_changes_and_ends_only_with_its_layer() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔀️carried-drag/🔣️.json")).unwrap();
    let [dx, dy]: [f64; 2] = serde_json::from_value(fixture["drag"].clone()).unwrap();
    for (index, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let name = case["name"].as_str().unwrap();
        let (mut a, mut b) = two_editors(&format!("mem://draw-two-editors-carried-{index}")).await;
        let id = shared_rectangle(&mut a, &mut b).await;
        let (drag, other) = (author(SECOND, "selectDirect"), author(FIRST, "selectDirect"));
        settled(&mut b, DrawingCommand::SetSnapObjects(set_snap_objects::SetSnapObjects { pressed: Some(false) }), &drag).await;
        settled(&mut b, down(550.0, 450.0), &drag).await;
        settled(&mut b, travel(550.0 + dx / 2.0, 450.0 + dy / 2.0), &drag).await;
        match case["change"].as_str().unwrap() {
            "add-another" => {
                settled(&mut b, DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:ellipse".into() }), &drag).await;
            }
            "nudge-dragged" => {
                settled(&mut a, down(550.0, 450.0), &other).await;
                settled(&mut a, up(550.0, 450.0), &other).await;
                settled(&mut a, DrawingCommand::NudgeSelectionRight(nudge_selection_right::NudgeSelectionRight::default()), &other).await;
            }
            _ => {
                settled(&mut a, DrawingCommand::DeleteSelection(delete_selection::DeleteSelection {}), &other).await;
            }
        }
        exchange(&mut a, &mut b).await;
        let changed = position(&b, &id);
        settled(&mut b, travel(550.0 + dx, 450.0 + dy), &drag).await;
        settled(&mut b, up(550.0 + dx, 450.0 + dy), &drag).await;
        exchange(&mut a, &mut b).await;
        let expected = match case["outcome"].as_str().unwrap() {
            "moves" => changed.map(|(x, y)| (x + dx, y + dy)),
            _ => None,
        };
        assert_eq!(position(&b, &id), expected, "{name}");
        assert_eq!(position(&a, &id), expected, "{name}: both editors converge");
        part(a, b).await;
    }
}

/// 🎚️ Somebody else moves the layer while one editor holds its opacity: the release writes the opacity and keeps the move.
#[semio_framework_async_macros::async_test]
async fn a_change_by_somebody_else_during_a_held_value_survives_the_release() {
    let (mut a, mut b) = two_editors("mem://draw-two-editors-held").await;
    let id = shared_rectangle(&mut a, &mut b).await;
    let start = position(&a, &id).expect("the shared rectangle");
    let (left, right) = (author(FIRST, "selectDirect"), author(SECOND, "selectDirect"));
    let send = |value: &str, commit: bool| semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "field": "opacity", "layerIds": vec![id.clone()], "value": value, "gesture": "press:1", "commit": commit }));
    held_control(&mut a, &left, send("0.5", false)).await;
    settled(&mut b, DrawingCommand::NudgeSelectionDown(nudge_selection_down::NudgeSelectionDown::default()), &right).await;
    exchange(&mut a, &mut b).await;
    held_control(&mut a, &left, send("0.25", false)).await;
    held_control(&mut a, &left, send("0.25", true)).await;
    exchange(&mut a, &mut b).await;
    let opacity = |app: &DrawingAppFixture| semio_s_artifact_draw_drawing_model::layer_base(semio_s_artifact_draw_drawing_model::find_drawing_layer(&app.snapshot().unwrap(), &id).unwrap()).opacity;
    let moved = position(&a, &id).expect("the edited rectangle");
    assert!(moved.1 > start.1, "b's move survives");
    assert_eq!((opacity(&a), opacity(&b), position(&b, &id)), (0.25, 0.25, Some(moved)), "both editors converge");
    artifact_laws::settle_history_verb_as(&mut a.0, "undo", &left, left.instance_id, POLICY, &mut fixture_identity(), a.1.cx()).await;
    assert_eq!((opacity(&a), position(&a, &id)), (1.0, Some(moved)), "a's undo takes back the press only");
    part(a, b).await;
}

#[semio_framework_async_macros::async_test]
async fn both_editors_keep_working_through_a_short_disconnect_and_converge_after_it() {
    let (mut a, mut b) = two_editors("mem://draw-two-editors-offline").await;
    let id = shared_rectangle(&mut a, &mut b).await;
    let start = position(&a, &id).expect("the shared rectangle");
    a.0.detach_backbone().await.expect("a loses its connection");
    b.0.detach_backbone().await.expect("b loses its connection");
    settled(&mut a, DrawingCommand::NudgeSelectionRight(nudge_selection_right::NudgeSelectionRight::default()), &author(FIRST, "selectDirect")).await;
    settled(&mut b, DrawingCommand::NudgeSelectionDown(nudge_selection_down::NudgeSelectionDown::default()), &author(SECOND, "selectDirect")).await;
    assert!(position(&a, &id).expect("a stays editable").0 > start.0 && position(&b, &id).expect("b stays editable").1 > start.1);
    let (near, far) = store::os_store::backbone::MemoryBackbone::pair("mem://draw-two-editors-back", "mem://draw-two-editors-back").await;
    a.0.attach_backbone(store::os_store::backbone::Backbones::Memory(near)).await.expect("a reconnects");
    b.0.attach_backbone(store::os_store::backbone::Backbones::Memory(far)).await.expect("b reconnects");
    exchange(&mut a, &mut b).await;
    let both = position(&a, &id).expect("the rectangle after reconnect");
    assert!(both.0 > start.0 && both.1 > start.1);
    assert_eq!(position(&b, &id), Some(both));
    part(a, b).await;
}

#[semio_framework_async_macros::async_test]
async fn a_running_drag_reaches_the_other_editor_as_presence_and_leaves_with_its_author() {
    let (mut a, mut b) = two_editors("mem://draw-two-editors-presence").await;
    shared_rectangle(&mut a, &mut b).await;
    let drag = author(SECOND, "selectDirect");
    settled(&mut b, down(550.0, 450.0), &drag).await;
    settled(&mut b, travel(570.0, 470.0), &drag).await;
    let grant = a.1.cx().original_turn_ceiling().0;
    artifact_laws::assert_presence_round_trip(&b.0, &mut a.0, SECOND, |presence| presence.transform.len(), 6, a.1.cx(), grant).await;
    settled(&mut b, up(570.0, 470.0), &drag).await;
    part(a, b).await;
}
