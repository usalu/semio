//! 🔌️ Laws of creating objects in a document the shell has bound to a live backbone, as every document in the running editor
//! is: the composed commit publishes over it, announces the parent's edit and stays one undo step. See [`super`].

use super::*;
use super::context::*;
use semio_plugin::artifact_app_laws::{fixture_identity, load_published_documents, settle_registered_typed_operation};
use semio_plugin::PluginApp;
use store::os_store::backbone::{ActorBackboneChannelOwner, Backbones, MemoryBackbone, PortBackbone};

const POLICY: semio_plugin::MountedOwnerPolicyV1 = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
const URI: &str = "actor://cad-backbone-commits";
const WINDOW: &str = "cad-window-shape";

async fn act(app: &mut CadFixtureApp, action: &str, args: Value) {
    let (window, kind) = if args.get("pane").and_then(Value::as_str) == Some("building") { ("cad-window-building", building::WINDOW_KIND_ID) } else { (WINDOW, shape::WINDOW_KIND_ID) };
    let command = command_from_action(action, Some(&args));
    dispatch_original_fixture_command(&mut app.0, &command, &window_meta(window, kind), POLICY, &mut fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
    settle(app).await;
}

async fn open_house(app: &mut CadFixtureApp) {
    let command = CadCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: semio_s_artifact_cad_cad_examples::house::ID.into() });
    dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), POLICY, &mut fixture_identity(), app.1.cx()).await.expect("open the house");
    let receipt = settle_registered_typed_operation(&mut app.0, TEST_INSTANCE, POLICY, &mut fixture_identity(), app.1.cx()).await.expect("publish the house");
    assert_eq!(load_published_documents(&mut app.0, &receipt.effects, &mut fixture_identity(), app.1.cx()).await.expect("load the house"), 1);
}

/// 🔌️ Binds the actor port the shell binds a live document to and keeps the host's end.
async fn bind(app: &mut CadFixtureApp) -> ActorBackboneChannelOwner {
    let (channel, host) = ActorBackboneChannelOwner::pair(URI);
    app.0.attach_hot_backbone(Backbones::Port(PortBackbone::with_channel(URI, channel).await)).await.expect("bind the live document");
    host
}

fn drain(host: &ActorBackboneChannelOwner) -> usize {
    std::iter::from_fn(|| host.take_outbound().expect("take an outbound frame")).count()
}

async fn history(app: &mut CadFixtureApp, verb: &str) {
    settle_history_verb(&mut app.0, verb, TEST_INSTANCE, POLICY, &mut fixture_identity(), app.1.cx()).await;
}

/// 🧱️ Runs `tool` over `picks`, types `height` and submits until the Shape pane holds one more object.
async fn create(app: &mut CadFixtureApp, tool: &str, picks: &[[f64; 3]], height: &str) -> Vec<CadObject> {
    let before = pane_objects(&app.0, CadPaneId::Shape).await.len();
    act(app, "engagementPossibleSelect", json!({ "pane": "shape", "possibleId": tool })).await;
    for point in picks {
        act(app, "worldPointerDown", json!({ "pane": "shape", "position": point })).await;
    }
    act(app, "engagementInput", json!({ "pane": "shape", "value": height })).await;
    for _ in 0..3 {
        act(app, "engagementSubmit", json!({ "pane": "shape" })).await;
        let objects = pane_objects(&app.0, CadPaneId::Shape).await;
        if objects.len() > before {
            assert_eq!(objects.len(), before + 1, "{tool} creates one object");
            return objects;
        }
    }
    panic!("{tool} created no object")
}

/// ⚖️ LAW: over the live backbone of a freshly opened house, a box and a cone are committed, each is one undo step, and
/// undo and redo return exactly the objects held before and after.
#[semio_framework_async_macros::async_test]
async fn a_box_and_a_cone_are_created_in_a_live_document_and_undone() {
    let mut app = new_app().await;
    open_house(&mut app).await;
    let host = bind(&mut app).await;
    drain(&host);
    let opened = pane_objects(&app.0, CadPaneId::Shape).await;
    let boxed = create(&mut app, "primitive.box", &[[100.0, 100.0, 0.0], [102.0, 103.0, 0.0]], "2").await;
    let coned = create(&mut app, "solid.cone", &[[110.0, 100.0, 0.0], [111.0, 100.0, 0.0]], "2").await;
    history(&mut app, "undo").await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, boxed, "one undo takes back the cone");
    history(&mut app, "undo").await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, opened, "a second takes back the box");
    history(&mut app, "redo").await;
    history(&mut app, "redo").await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, coned);
    host.begin_retire().expect("retire the actor port");
    app.0.detach_backbone().await.expect("detach the actor port");
    close(&mut app);
}

/// ⚖️ LAW: a commit that writes the parent document and its children (a door cutting its wall) announces the parent's edit
/// over the live backbone.
#[semio_framework_async_macros::async_test]
async fn a_composed_parent_edit_is_announced() {
    let mut app = new_app().await;
    let host = bind(&mut app).await;
    for possible in ["building.building.placeWall", "confirm", "building.building.placeDoor"] {
        if possible == "confirm" {
            for point in [[100.0, 0.0, 0.0], [104.0, 0.0, 0.0]] {
                act(&mut app, "worldPointerDown", json!({ "pane": "building", "position": point })).await;
            }
        }
        act(&mut app, "engagementPossibleSelect", json!({ "pane": "building", "possibleId": possible })).await;
    }
    let uncut = app.snapshot().expect("snapshot");
    drain(&host);
    for _ in 0..2 {
        act(&mut app, "worldPointerDown", json!({ "pane": "building", "position": [101.0, 0.0, 0.0] })).await;
    }
    assert_ne!(app.snapshot().expect("snapshot"), uncut, "the door records its cut in the parent");
    assert!(drain(&host) > 0, "the parent's edit reaches the host");
    history(&mut app, "undo").await;
    assert_eq!(app.snapshot().expect("snapshot"), uncut);
    host.begin_retire().expect("retire the actor port");
    app.0.detach_backbone().await.expect("detach the actor port");
    close(&mut app);
}

const CONE: [[f64; 3]; 2] = [[110.0, 100.0, 0.0], [111.0, 100.0, 0.0]];

async fn connect(app: &mut CadFixtureApp, backbone: MemoryBackbone) {
    app.0.attach_backbone(Backbones::Memory(backbone)).await.expect("attach a client");
}

async fn follow(app: &mut CadFixtureApp) {
    app.0.tick_backbone(&mut fixture_identity(), app.1.cx()).await.expect("fold the other client's events");
    settle(app).await;
}

async fn assert_same(first: &mut CadFixtureApp, second: &mut CadFixtureApp) {
    assert_eq!(second.snapshot().expect("snapshot"), first.snapshot().expect("snapshot"));
    assert_eq!(pane_objects(&second.0, CadPaneId::Shape).await, pane_objects(&first.0, CadPaneId::Shape).await);
}

async fn disconnect(mut app: CadFixtureApp) {
    app.0.detach_backbone().await.expect("detach a client");
    close(&mut app);
}

/// ⚖️ LAW: a second client on the same backbone sees the object a composed commit creates, its topology included, and
/// follows its undo and redo.
#[semio_framework_async_macros::async_test]
async fn a_second_client_sees_a_created_object_and_its_undo() {
    let (mut first, mut second) = (new_app().await, new_app().await);
    let (near, far) = MemoryBackbone::pair(URI, URI).await;
    connect(&mut first, near).await;
    connect(&mut second, far).await;
    let opened = pane_objects(&second.0, CadPaneId::Shape).await;
    let created = create(&mut first, "solid.cone", &CONE, "2").await;
    follow(&mut second).await;
    assert_eq!(pane_objects(&second.0, CadPaneId::Shape).await, created);
    assert_same(&mut first, &mut second).await;
    history(&mut first, "undo").await;
    follow(&mut second).await;
    assert_eq!(pane_objects(&second.0, CadPaneId::Shape).await, opened);
    assert_same(&mut first, &mut second).await;
    history(&mut first, "redo").await;
    follow(&mut second).await;
    assert_eq!(pane_objects(&second.0, CadPaneId::Shape).await, created);
    disconnect(first).await;
    disconnect(second).await;
}

/// ⚖️ LAW: a client that connects after the commit reaches the same state.
#[semio_framework_async_macros::async_test]
async fn a_late_client_reaches_the_same_state() {
    let (mut first, mut second) = (new_app().await, new_app().await);
    let (near, far) = MemoryBackbone::pair(URI, URI).await;
    connect(&mut first, near).await;
    create(&mut first, "solid.cone", &CONE, "2").await;
    connect(&mut second, far).await;
    follow(&mut second).await;
    assert_same(&mut first, &mut second).await;
    disconnect(first).await;
    disconnect(second).await;
}

/// ⚖️ LAW: what was committed without a connection, parent and children together, arrives once the client connects, and
/// folding it again changes nothing.
#[semio_framework_async_macros::async_test]
async fn a_commit_made_offline_arrives_on_connection_once() {
    let (mut first, mut second) = (new_app().await, new_app().await);
    create(&mut first, "solid.cone", &CONE, "2").await;
    let (near, far) = MemoryBackbone::pair(URI, URI).await;
    connect(&mut second, far).await;
    connect(&mut first, near).await;
    follow(&mut second).await;
    assert_same(&mut first, &mut second).await;
    follow(&mut second).await;
    assert_same(&mut first, &mut second).await;
    disconnect(first).await;
    disconnect(second).await;
}

/// ⚖️ LAW: a document with a created object, its member transitions included, is exported and opened again with the object.
#[semio_framework_async_macros::async_test]
async fn a_created_box_survives_export_and_reopening() {
    let mut first = new_app().await;
    let created = create(&mut first, "primitive.box", &[[100.0, 100.0, 0.0], [102.0, 103.0, 0.0]], "2").await;
    let archive = first.0.document_archive().await.expect("export the archive");
    let mut reopened = new_app().await;
    admit_document_archive_load(&mut reopened.0, 1, archive, reopened.1.cx()).expect("admit the archive");
    settle_document_archive_load(&mut reopened.0, 1, &mut fixture_identity(), reopened.1.cx()).await;
    settle(&mut reopened).await;
    assert_eq!(pane_objects(&reopened.0, CadPaneId::Shape).await, created);
    close(&mut first);
    close(&mut reopened);
}
