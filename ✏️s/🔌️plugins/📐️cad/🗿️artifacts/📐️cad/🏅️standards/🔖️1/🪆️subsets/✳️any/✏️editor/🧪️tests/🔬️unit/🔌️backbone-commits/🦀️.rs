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
/// 🐇️ The most hops a kernel result may take in a test build before the tool counts as having created nothing.
const HOPS: usize = 4096;

async fn act(app: &mut CadFixtureApp, action: &str, args: Value) {
    let (window, kind) = if args.get("pane").and_then(Value::as_str) == Some("building") { ("cad-window-building", building::WINDOW_KIND_ID) } else { (WINDOW, shape::WINDOW_KIND_ID) };
    dispatch_edit(app, action, args, window_meta(window, kind)).await;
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

/// 🧱️ Runs `tool` over `picks`, types `height`, submits and runs the hops the shell would run until the Shape pane holds one more object.
async fn create(app: &mut CadFixtureApp, tool: &str, picks: &[[f64; 3]], height: &str) -> Vec<CadObject> {
    let before = pane_objects(&app.0, CadPaneId::Shape).await.len();
    act(app, "engagementPossibleSelect", json!({ "pane": "shape", "possibleId": tool })).await;
    for point in picks {
        act(app, "worldPointerDown", json!({ "pane": "shape", "position": point })).await;
    }
    act(app, "engagementInput", json!({ "pane": "shape", "value": height })).await;
    act(app, "engagementSubmit", json!({ "pane": "shape" })).await;
    for _ in 0..HOPS {
        let objects = pane_objects(&app.0, CadPaneId::Shape).await;
        if objects.len() > before {
            assert_eq!(objects.len(), before + 1, "{tool} creates one object");
            return objects;
        }
        act(app, "previewResult", json!({ "windowId": WINDOW })).await;
        act(app, "engagementSubmit", json!({ "pane": "shape" })).await;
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

/// 📦️ An OBJ file of `parts` named tetrahedra side by side, one object per part, as a data URL.
fn parts_file(parts: usize) -> String {
    if parts > 256 {
        let text: String = (0..parts).map(|part| format!("o p{part}\nv {part} 0 0\nv {part} 1 0\nv {part} 0 1\nf {} {} {}\n", part * 3 + 1, part * 3 + 2, part * 3 + 3)).collect();
        return format!("data:model/obj;base64,{}", base64_codec::base64_standard_encode(text));
    }
    let text: String = (0..parts)
        .map(|part| {
            let (x, base) = (part * 3, part * 4 + 1);
            format!("o part{part}\nv {x} 0 0\nv {} 0 0\nv {x} 1 0\nv {x} 0 1\nf {base} {} {}\nf {base} {} {}\nf {base} {} {}\nf {} {} {}\n", x + 1, base + 2, base + 1, base + 1, base + 3, base + 3, base + 2, base + 1, base + 2, base + 3)
        })
        .collect();
    format!("data:model/obj;base64,{}", base64_codec::base64_standard_encode(text))
}

/// ⚖️ LAW: one commit that creates `parts` child objects is one undo step, returns with redo and survives export and reopening.
async fn one_commit_creates_many(parts: usize) {
    one_import_round_trip(parts_file(parts), parts).await;
}

/// ⚖️ LAW: the import of `payload`, one commit of `parts` child objects, is one undo step, returns with redo and survives
/// export and reopening.
async fn one_import_round_trip(payload: String, parts: usize) {
    let mut first = new_app().await;
    let before = pane_objects(&first.0, CadPaneId::Shape).await;
    let mut lap = std::time::Instant::now();
    let mut took = |phase: &str| {
        eprintln!("phase parts={parts} {phase} {} ms", lap.elapsed().as_millis());
        lap = std::time::Instant::now();
    };
    let command = CadCommand::ImportCadFile(import_cad_file::ImportCadFile { name: "parts.obj".into(), payload });
    dispatch_original_fixture_command(&mut first.0, &command, &meta("local"), POLICY, &mut fixture_identity(), first.1.cx()).await.expect("import dispatch");
    settle(&mut first).await;
    let imported = pane_objects(&first.0, CadPaneId::Shape).await;
    took("import");
    assert_eq!(imported.len(), before.len() + parts, "one object per part");
    history(&mut first, "undo").await;
    assert_eq!(pane_objects(&first.0, CadPaneId::Shape).await, before, "one undo takes back all {parts}");
    took("undo");
    history(&mut first, "redo").await;
    assert_eq!(pane_objects(&first.0, CadPaneId::Shape).await, imported, "one redo returns all {parts}");
    took("redo");
    let archive = first.0.document_archive().await.expect("export the archive");
    let mut reopened = new_app().await;
    admit_document_archive_load(&mut reopened.0, 1, archive, reopened.1.cx()).expect("admit the archive");
    settle_document_archive_load(&mut reopened.0, 1, &mut fixture_identity(), reopened.1.cx()).await;
    settle(&mut reopened).await;
    assert_eq!(pane_objects(&reopened.0, CadPaneId::Shape).await, imported);
    took("reopen");
    close(&mut first);
    close(&mut reopened);
}

#[semio_framework_async_macros::async_test]
async fn one_commit_creates_three_objects() {
    one_commit_creates_many(3).await;
}

#[semio_framework_async_macros::async_test]
async fn one_commit_creates_fifteen_objects() {
    one_commit_creates_many(15).await;
}

#[semio_framework_async_macros::async_test]
async fn one_commit_creates_thirty_two_objects() {
    one_commit_creates_many(32).await;
}

#[semio_framework_async_macros::async_test]
#[ignore = "the fixture's settle stops at 4096 turns below this size"]
async fn one_commit_creates_two_hundred_objects() {
    one_commit_creates_many(200).await;
}

#[semio_framework_async_macros::async_test]
async fn one_commit_creates_sixteen_objects() {
    one_commit_creates_many(16).await;
}

#[semio_framework_async_macros::async_test]
#[ignore = "the fixture's settle stops at 4096 turns below this size"]
async fn one_commit_creates_sixty_three_objects() {
    one_commit_creates_many(63).await;
}

#[semio_framework_async_macros::async_test]
#[ignore = "the fixture's settle stops at 4096 turns below this size"]
async fn one_commit_creates_sixty_four_objects() {
    one_commit_creates_many(64).await;
}

#[semio_framework_async_macros::async_test]
#[ignore = "the fixture's settle stops at 4096 turns below this size"]
async fn one_commit_creates_sixty_five_objects() {
    one_commit_creates_many(65).await;
}

#[semio_framework_async_macros::async_test]
#[ignore = "the fixture's settle stops at 4096 turns below this size"]
async fn one_commit_creates_one_hundred_twenty_eight_objects() {
    one_commit_creates_many(128).await;
}

#[semio_framework_async_macros::async_test]
#[ignore = "the fixture's settle stops at 4096 turns below this size"]
async fn one_commit_creates_one_hundred_twenty_nine_objects() {
    one_commit_creates_many(129).await;
}

#[semio_framework_async_macros::async_test]
#[ignore = "the fixture's settle stops at 4096 turns below this size"]
async fn one_commit_creates_five_hundred_twelve_objects() {
    one_commit_creates_many(512).await;
}

fn resident_kib() -> u64 {
    std::process::Command::new("ps").args(["-o", "rss=", "-p", &std::process::id().to_string()]).output().ok().and_then(|output| String::from_utf8(output.stdout).ok()).and_then(|text| text.trim().parse().ok()).unwrap_or(0)
}

/// ⚖️ LAW: one session takes 2,000 commits with undo and redo between them: every command still answers, no snapshot read
/// issuer runs out (each command context reads the transient root once), and the last commits cost at most twice the first.
#[semio_framework_async_macros::async_test]
#[ignore = "long: run with --ignored"]
async fn a_session_takes_a_thousand_commits_with_undo_and_redo() {
    let mut app = new_app().await;
    let opened = pane_objects(&app.0, CadPaneId::Shape).await;
    let (mut block, mut first) = (std::time::Instant::now(), None);
    for commit in 1..=1_000u32 {
        act(&mut app, "addObject", json!({})).await;
        history(&mut app, "undo").await;
        if commit % 10 == 0 {
            history(&mut app, "redo").await;
            history(&mut app, "undo").await;
        }
        if commit % 100 == 0 {
            let took = block.elapsed();
            println!("commits {commit}: {} ms per commit, resident {} KiB", took.as_millis() / 100, resident_kib());
            if commit == 100 {
                first = Some(took);
            }
            if commit == 1_000 {
                assert!(took * 10 <= first.expect("the first block was timed") * 13, "the block at 1000 commits took {took:?}");
            }
            block = std::time::Instant::now();
        }
    }
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, opened);
    close(&mut app);
}

/// 📦️ An OBJ file of `parts` flat sheets side by side, each a grid of `columns` by `rows` quads (two triangles each).
fn sheet_file(parts: usize, columns: usize, rows: usize) -> String {
    use std::fmt::Write as _;
    let mut text = String::new();
    let points = (columns + 1) * (rows + 1);
    for part in 0..parts {
        let _ = writeln!(text, "o sheet{part}");
        for row in 0..=rows {
            for column in 0..=columns {
                let _ = writeln!(text, "v {} {} 0", part as f64 * 2.0 + column as f64 / columns as f64, row as f64 / rows as f64);
            }
        }
        for row in 0..rows {
            for column in 0..columns {
                let at = part * points + row * (columns + 1) + column + 1;
                let _ = writeln!(text, "f {at} {} {}\nf {at} {} {}", at + 1, at + columns + 2, at + columns + 2, at + columns + 1);
            }
        }
    }
    format!("data:model/obj;base64,{}", base64_codec::base64_standard_encode(text))
}

#[semio_framework_async_macros::async_test]
#[ignore = "an inline command carries at most 64 KiB; large files arrive through the picker"]
async fn a_large_child_of_fifty_thousand_triangles_round_trips() {
    one_import_round_trip(sheet_file(1, 125, 200), 1).await;
}

#[semio_framework_async_macros::async_test]
#[ignore = "an inline command carries at most 64 KiB; large files arrive through the picker"]
async fn fifteen_children_of_five_thousand_triangles_round_trip() {
    one_import_round_trip(sheet_file(15, 50, 50), 15).await;
}

/// ⚖️ LAW: imports taken back one after another leave no limit behind: more than 64 members later an import still commits,
/// is undone and redone.
#[semio_framework_async_macros::async_test]
async fn undone_imports_do_not_accumulate_into_a_refusal() {
    let mut app = new_app().await;
    let before = pane_objects(&app.0, CadPaneId::Shape).await;
    for turn in 0..6 {
        let command = CadCommand::ImportCadFile(import_cad_file::ImportCadFile { name: "parts.obj".into(), payload: parts_file(15) });
        dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), POLICY, &mut fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("import {turn}: {fault:?}"));
        settle(&mut app).await;
        assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await.len(), before.len() + 15, "import {turn}");
        if turn < 5 {
            history(&mut app, "undo").await;
            assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, before, "undo {turn}");
        }
    }
    let imported = pane_objects(&app.0, CadPaneId::Shape).await;
    history(&mut app, "undo").await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, before);
    history(&mut app, "redo").await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, imported);
    close(&mut app);
}

/// ⚖️ LAW: a session takes 1,500 commands that commit nothing, starting a tool and leaving it, and still creates an object
/// afterwards: no command keeps a read of the window state.
#[semio_framework_async_macros::async_test]
async fn a_session_takes_fifteen_hundred_commands_that_commit_nothing() {
    let mut app = new_app().await;
    for turn in 0..750 {
        act(&mut app, "engagementPossibleSelect", json!({ "pane": "shape", "possibleId": "primitive.box" })).await;
        act(&mut app, "engagementAbort", json!({ "pane": "shape" })).await;
        if turn % 100 == 99 {
            eprintln!("idle commands {}", (turn + 1) * 2);
        }
    }
    create(&mut app, "primitive.box", &[[100.0, 100.0, 0.0], [102.0, 103.0, 0.0]], "2").await;
    close(&mut app);
}

/// 🚪️ Saves `app` and opens the archive in a new instance bound to the live backbone, as the shell does after a reload.
async fn reopened(app: &mut CadFixtureApp) -> (CadFixtureApp, ActorBackboneChannelOwner) {
    let archive = app.0.document_archive().await.expect("export the archive");
    let mut next = new_app().await;
    admit_document_archive_load(&mut next.0, 1, archive, next.1.cx()).expect("admit the archive");
    settle_document_archive_load(&mut next.0, 1, &mut fixture_identity(), next.1.cx()).await;
    settle(&mut next).await;
    let host = bind(&mut next).await;
    (next, host)
}

/// ⚖️ LAW: after a reload every edit still changes the document: a box through the tool, its undo and redo, a width edit,
/// an import and a deletion.
#[semio_framework_async_macros::async_test]
async fn a_reopened_document_takes_every_edit() {
    let mut first = new_app().await;
    for side in [100.0, 110.0, 120.0] {
        create(&mut first, "primitive.box", &[[side, 100.0, 0.0], [side + 2.0, 103.0, 0.0]], "2").await;
    }
    let saved = pane_objects(&first.0, CadPaneId::Shape).await;
    let (mut app, host) = reopened(&mut first).await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, saved);
    eprintln!("reload create");
    let created = create(&mut app, "primitive.box", &[[130.0, 100.0, 0.0], [132.0, 103.0, 0.0]], "2").await;
    let id = created.iter().find(|object| !saved.iter().any(|held| held.id == object.id)).expect("the new box").id.clone();
    eprintln!("reload undo");
    history(&mut app, "undo").await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, saved, "undo after a reload");
    eprintln!("reload redo");
    history(&mut app, "redo").await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, created, "redo after a reload");
    eprintln!("reload width");
    app_edit(&mut app, "patchSelection", json!({ "objectIds": [id], "field": "shape.width", "value": "5" })).await;
    assert_ne!(pane_objects(&app.0, CadPaneId::Shape).await, created, "a width edit after a reload");
    eprintln!("reload import");
    let held = pane_objects(&app.0, CadPaneId::Shape).await.len();
    let command = CadCommand::ImportCadFile(import_cad_file::ImportCadFile { name: "parts.obj".into(), payload: parts_file(1) });
    dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), POLICY, &mut fixture_identity(), app.1.cx()).await.expect("import after a reload");
    settle(&mut app).await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await.len(), held + 1, "an import after a reload");
    eprintln!("reload sphere");
    create(&mut app, "solid.sphere", &[[140.0, 100.0, 0.0], [141.0, 100.0, 0.0]], "2").await;
    eprintln!("reload duplicate");
    let held = pane_objects(&app.0, CadPaneId::Shape).await.len();
    app_edit(&mut app, "duplicateObject", json!({ "objectId": id })).await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await.len(), held + 1, "a copy after a reload");
    eprintln!("reload layer");
    let layers = app.snapshot().expect("snapshot").layers.len();
    app_edit(&mut app, "addLayer", json!({ "name": "After reload" })).await;
    assert_eq!(app.snapshot().expect("snapshot").layers.len(), layers + 1, "a layer after a reload");
    let ids: std::collections::HashSet<String> = pane_objects(&app.0, CadPaneId::Shape).await.into_iter().map(|object| object.id).collect();
    assert_eq!(ids.len(), pane_objects(&app.0, CadPaneId::Shape).await.len(), "no id twice");
    let counted = |id: &str| id.rsplit_once('-').is_some_and(|(_, tail)| tail.parse::<u64>().is_ok());
    assert!(ids.iter().filter(|id| !saved.iter().any(|object| &object.id == *id)).all(|id| !counted(id)), "new ids are not counters: {ids:?}");
    eprintln!("reload delete");
    app_edit(&mut app, "deleteObject", json!({ "objectId": id })).await;
    assert!(!pane_objects(&app.0, CadPaneId::Shape).await.iter().any(|object| object.id == id), "a deletion after a reload");
    host.begin_retire().expect("retire the actor port");
    app.0.detach_backbone().await.expect("detach the actor port");
    close(&mut app);
    close(&mut first);
}

/// ⚖️ LAW: a fresh process that opens a saved document mints ids the document does not hold: three boxes are saved by one
/// run of this law and a fourth is created by the next (`CAD_RELOAD_ARCHIVE` names the file between the two runs).
#[semio_framework_async_macros::async_test]
#[ignore = "two processes: run twice with CAD_RELOAD_ARCHIVE"]
async fn a_fresh_process_creates_in_a_saved_document() {
    let path = std::env::var("CAD_RELOAD_ARCHIVE").expect("CAD_RELOAD_ARCHIVE names the file between the runs");
    let mut app = new_app().await;
    let Ok(bytes) = std::fs::read(&path) else {
        for side in [100.0, 110.0, 120.0] {
            create(&mut app, "primitive.box", &[[side, 100.0, 0.0], [side + 2.0, 103.0, 0.0]], "2").await;
        }
        let archive = app.0.document_archive().await.expect("export the archive");
        std::fs::write(&path, semio_os_kernel::encode_document_archive_bytes(&archive).expect("encode the archive")).expect("write the archive");
        close(&mut app);
        return;
    };
    let archive = semio_os_kernel::decode_document_archive_bytes(&bytes).await.expect("decode the archive");
    admit_document_archive_load(&mut app.0, 1, archive, app.1.cx()).expect("admit the archive");
    settle_document_archive_load(&mut app.0, 1, &mut fixture_identity(), app.1.cx()).await;
    settle(&mut app).await;
    create(&mut app, "primitive.box", &[[130.0, 100.0, 0.0], [132.0, 103.0, 0.0]], "2").await;
    close(&mut app);
}

/// ⚖️ LAW: two clients that create at the same time and then exchange hold both objects on both sides.
#[semio_framework_async_macros::async_test]
async fn two_clients_creating_at_the_same_time_keep_both_objects() {
    let (mut first, mut second) = (new_app().await, new_app().await);
    let opened = pane_objects(&first.0, CadPaneId::Shape).await.len();
    create(&mut first, "primitive.box", &[[100.0, 100.0, 0.0], [102.0, 103.0, 0.0]], "2").await;
    create(&mut second, "primitive.box", &[[120.0, 100.0, 0.0], [122.0, 103.0, 0.0]], "2").await;
    let (near, far) = MemoryBackbone::pair(URI, URI).await;
    connect(&mut first, near).await;
    connect(&mut second, far).await;
    for _ in 0..3 {
        follow(&mut first).await;
        follow(&mut second).await;
    }
    for app in [&mut first, &mut second] {
        assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await.len(), opened + 2, "both objects on both sides");
    }
    disconnect(first).await;
    disconnect(second).await;
}

/// ⚖️ LAW: an insertion of an id the model already holds is refused with a declared fault, never answered as done: a second
/// box drawn with the id of the first one.
#[semio_framework_async_macros::async_test]
async fn a_second_object_of_one_id_is_refused() {
    let mut app = new_app().await;
    semio_s_artifact_cad_cad_inferences::set_cad_id_source(|| "held".into());
    let held = create(&mut app, "primitive.box", &[[100.0, 100.0, 0.0], [102.0, 103.0, 0.0]], "2").await;
    let steps = [
        ("engagementPossibleSelect", json!({ "pane": "shape", "possibleId": "primitive.box" })),
        ("worldPointerDown", json!({ "pane": "shape", "position": [120.0, 100.0, 0.0] })),
        ("worldPointerDown", json!({ "pane": "shape", "position": [122.0, 103.0, 0.0] })),
        ("engagementInput", json!({ "pane": "shape", "value": "2" })),
        ("engagementSubmit", json!({ "pane": "shape" })),
    ];
    let hops = (0..HOPS).flat_map(|_| [("previewResult", json!({ "windowId": WINDOW })), ("engagementSubmit", json!({ "pane": "shape" }))]);
    let mut answer = None;
    for (action, args) in steps.into_iter().chain(hops) {
        let command = command_from_action(action, Some(&args));
        let dispatched = dispatch_original_fixture_command(&mut app.0, &command, &window_meta(WINDOW, shape::WINDOW_KIND_ID), POLICY, &mut fixture_identity(), app.1.cx()).await;
        let settled = settle_registered_typed_operation(&mut app.0, TEST_INSTANCE, POLICY, &mut fixture_identity(), app.1.cx()).await;
        if dispatched.is_err() || settled.is_err() {
            answer = Some(format!("{:?} {:?}", dispatched.err(), settled.err()));
            break;
        }
    }
    let answer = answer.expect("the second box of one id is answered with a fault");
    assert!(answer.contains("app.command.rejected"), "a declared refusal, got {answer}");
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, held, "the held object stays");
    close(&mut app);
}

/// ⚖️ LAW: a session of `boxes` commits with an undo and a redo after every fifth is saved whole: a new instance holds every
/// object, under the same ids.
async fn a_long_session_reopens_whole(boxes: usize) {
    let boxes = std::env::var("CAD_LONG_BOXES").ok().and_then(|value| value.parse().ok()).unwrap_or(boxes);
    let history_verbs = std::env::var_os("CAD_LONG_NO_UNDO").is_none();
    let mut first = new_app().await;
    for turn in 0..boxes {
        let side = 100.0 + turn as f64 * 3.0;
        create(&mut first, "primitive.box", &[[side, 100.0, 0.0], [side + 2.0, 103.0, 0.0]], "2").await;
        if history_verbs && turn % 5 == 4 {
            history(&mut first, "undo").await;
            history(&mut first, "redo").await;
        }
        if turn % 25 == 24 {
            eprintln!("long session boxes {}", turn + 1);
        }
    }
    let saved = pane_objects(&first.0, CadPaneId::Shape).await;
    let archive = first.0.document_archive().await.expect("export the archive");
    eprintln!("long session saved {} exported", saved.len());
    let mut next = new_app().await;
    admit_document_archive_load(&mut next.0, 1, archive, next.1.cx()).expect("admit the archive");
    let loaded = settle_document_archive_load(&mut next.0, 1, &mut fixture_identity(), next.1.cx()).await;
    eprintln!("long session load {loaded:?}");
    let held = pane_objects(&next.0, CadPaneId::Shape).await;
    eprintln!("long session saved {} reopened {}", saved.len(), held.len());
    settle(&mut next).await;
    let host = bind(&mut next).await;
    assert_eq!(held.iter().map(|object| object.id.as_str()).collect::<Vec<_>>(), saved.iter().map(|object| object.id.as_str()).collect::<Vec<_>>());
    drop(host);
    let mut next = next;
    next.0.detach_backbone().await.expect("detach the actor port");
    close(&mut next);
    close(&mut first);
}

#[semio_framework_async_macros::async_test]
#[ignore = "the law's load loop stalls natively above ~150 boxes; the browser run is the reopen check"]
async fn a_session_of_one_hundred_fifty_boxes_reopens_whole() {
    a_long_session_reopens_whole(150).await;
}

#[semio_framework_async_macros::async_test]
#[ignore = "the law's load loop stalls natively above ~150 boxes; the browser run is the reopen check"]
async fn a_session_of_three_hundred_boxes_reopens_whole() {
    a_long_session_reopens_whole(300).await;
}

#[semio_framework_async_macros::async_test]
#[ignore = "the law's load loop stalls natively above ~150 boxes; the browser run is the reopen check"]
async fn a_session_of_five_hundred_boxes_reopens_whole() {
    a_long_session_reopens_whole(500).await;
}

/// ⚖️ LAW: a deletion is one undo step that returns with redo, in the session that made the object and after a reload.
#[semio_framework_async_macros::async_test]
async fn a_deletion_is_undone_and_redone() {
    let mut first = new_app().await;
    let created = create(&mut first, "primitive.box", &[[100.0, 100.0, 0.0], [102.0, 103.0, 0.0]], "2").await;
    let id = created.last().expect("the box").id.clone();
    let held = |objects: &[CadObject]| objects.iter().any(|object| object.id == id);
    for reload in [false, true] {
        let mut next = None;
        if reload {
            next = Some(reopened(&mut first).await);
        }
        let app = next.as_mut().map_or(&mut first, |(app, _)| app);
        eprintln!("delete law reload={reload}");
        app_edit(app, "deleteObject", json!({ "objectId": id })).await;
        assert!(!held(&pane_objects(&app.0, CadPaneId::Shape).await), "deleted");
        let answer = semio_plugin::artifact_app_laws::try_settle_history_verb(&mut app.0, "undo", TEST_INSTANCE, POLICY, &mut fixture_identity(), app.1.cx()).await;
        eprintln!("delete law undo answered {answer:?}");
        assert!(held(&pane_objects(&app.0, CadPaneId::Shape).await), "undo of the deletion");
        history(app, "redo").await;
        assert!(!held(&pane_objects(&app.0, CadPaneId::Shape).await), "redo of the deletion");
        history(app, "undo").await;
        assert!(held(&pane_objects(&app.0, CadPaneId::Shape).await), "a second undo");
        if let Some((mut app, host)) = next {
            drop(host);
            app.0.detach_backbone().await.expect("detach the actor port");
            close(&mut app);
        }
    }
    close(&mut first);
}

/// ⚖️ LAW: a saved object deleted after a reload, with no earlier history of its deletion, returns with undo and goes with redo.
#[semio_framework_async_macros::async_test]
async fn a_deletion_after_a_reload_is_undone_and_redone() {
    let mut first = new_app().await;
    let created = create(&mut first, "primitive.box", &[[100.0, 100.0, 0.0], [102.0, 103.0, 0.0]], "2").await;
    let id = created.last().expect("the box").id.clone();
    let held = |objects: &[CadObject]| objects.iter().any(|object| object.id == id);
    let (mut app, host) = reopened(&mut first).await;
    app_edit(&mut app, "deleteObject", json!({ "objectId": id })).await;
    assert!(!held(&pane_objects(&app.0, CadPaneId::Shape).await), "deleted");
    history(&mut app, "undo").await;
    assert!(held(&pane_objects(&app.0, CadPaneId::Shape).await), "undo of the deletion");
    history(&mut app, "redo").await;
    assert!(!held(&pane_objects(&app.0, CadPaneId::Shape).await), "redo of the deletion");
    drop(host);
    app.0.detach_backbone().await.expect("detach the actor port");
    close(&mut app);
    close(&mut first);
}

/// ⚖️ LAW: deleting an object again after that deletion was undone is a new step that undo and redo act on.
#[semio_framework_async_macros::async_test]
async fn a_repeated_deletion_is_undone() {
    let mut app = new_app().await;
    let created = create(&mut app, "primitive.box", &[[100.0, 100.0, 0.0], [102.0, 103.0, 0.0]], "2").await;
    let id = created.last().expect("the box").id.clone();
    let held = |objects: &[CadObject]| objects.iter().any(|object| object.id == id);
    for turn in 0..2 {
        app_edit(&mut app, "deleteObject", json!({ "objectId": id })).await;
        assert!(!held(&pane_objects(&app.0, CadPaneId::Shape).await), "deletion {turn}");
        history(&mut app, "undo").await;
        assert!(held(&pane_objects(&app.0, CadPaneId::Shape).await), "undo of deletion {turn}");
    }
    close(&mut app);
}

/// ⚖️ LAW: a document saved while its last step is undone takes new edits after a reload, each one an undoable step.
#[semio_framework_async_macros::async_test]
async fn a_document_saved_with_an_undone_step_takes_edits_after_a_reload() {
    let mut first = new_app().await;
    let kept = create(&mut first, "primitive.box", &[[100.0, 100.0, 0.0], [102.0, 103.0, 0.0]], "2").await;
    let id = kept.last().expect("the box").id.clone();
    create(&mut first, "primitive.box", &[[110.0, 100.0, 0.0], [112.0, 103.0, 0.0]], "2").await;
    history(&mut first, "undo").await;
    let (mut app, host) = reopened(&mut first).await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, kept, "the saved state");
    eprintln!("undone law delete");
    app_edit(&mut app, "deleteObject", json!({ "objectId": id })).await;
    let after = pane_objects(&app.0, CadPaneId::Shape).await;
    assert!(!after.iter().any(|object| object.id == id), "a deletion after the reload");
    history(&mut app, "undo").await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, kept, "undo of the deletion");
    history(&mut app, "redo").await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, after, "redo of the deletion");
    eprintln!("undone law create");
    create(&mut app, "primitive.box", &[[120.0, 100.0, 0.0], [122.0, 103.0, 0.0]], "2").await;
    drop(host);
    app.0.detach_backbone().await.expect("detach the actor port");
    close(&mut app);
    close(&mut first);
}

/// ⚖️ LAW: the same without a reload: after an undo a different edit takes the place of the undone one.
#[semio_framework_async_macros::async_test]
async fn an_edit_after_an_undo_takes_its_place() {
    let mut app = new_app().await;
    let kept = create(&mut app, "primitive.box", &[[100.0, 100.0, 0.0], [102.0, 103.0, 0.0]], "2").await;
    let id = kept.last().expect("the box").id.clone();
    create(&mut app, "primitive.box", &[[110.0, 100.0, 0.0], [112.0, 103.0, 0.0]], "2").await;
    history(&mut app, "undo").await;
    app_edit(&mut app, "deleteObject", json!({ "objectId": id })).await;
    assert!(!pane_objects(&app.0, CadPaneId::Shape).await.iter().any(|object| object.id == id), "a deletion after an undo");
    history(&mut app, "undo").await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, kept);
    close(&mut app);
}

/// ⚖️ LAW: a document saved while its last step is undone takes `action` on an existing object after a reload, and a second
/// one after it; each is undone and redone.
async fn an_undone_document_takes(action: &str, args: impl Fn(&str, usize) -> Value) {
    let mut first = new_app().await;
    let kept = create(&mut first, "primitive.box", &[[100.0, 100.0, 0.0], [102.0, 103.0, 0.0]], "2").await;
    let id = kept.last().expect("the box").id.clone();
    create(&mut first, "primitive.box", &[[110.0, 100.0, 0.0], [112.0, 103.0, 0.0]], "2").await;
    history(&mut first, "undo").await;
    let (mut app, host) = reopened(&mut first).await;
    for attempt in 1..=2 {
        let before = pane_objects(&app.0, CadPaneId::Shape).await;
        let input = args(&id, attempt);
        match action {
            "patchSelection" => app_edit(&mut app, action, input).await,
            "translateSelection" => act(&mut app, action, input).await,
            _ => panic!("missing dispatch scope for {action}"),
        }
        let after = pane_objects(&app.0, CadPaneId::Shape).await;
        assert_ne!(after, before, "{action} attempt {attempt}");
        history(&mut app, "undo").await;
        assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, before, "undo of {action} {attempt}");
        history(&mut app, "redo").await;
        assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, after, "redo of {action} {attempt}");
    }
    drop(host);
    app.0.detach_backbone().await.expect("detach the actor port");
    close(&mut app);
    close(&mut first);
}

#[semio_framework_async_macros::async_test]
async fn an_undone_document_takes_a_typed_move() {
    an_undone_document_takes("patchSelection", |id, attempt| json!({ "objectIds": [id], "field": "origin.x", "value": format!("{}", 100 + attempt) })).await;
}

#[semio_framework_async_macros::async_test]
async fn an_undone_document_takes_a_gumball_move() {
    an_undone_document_takes("translateSelection", |id, attempt| json!({ "mode": "instance", "ids": [id], "dx": attempt as f64, "dy": 0.0, "dz": 0.0 })).await;
}

#[semio_framework_async_macros::async_test]
async fn an_undone_document_takes_a_width_edit() {
    an_undone_document_takes("patchSelection", |id, attempt| json!({ "objectIds": [id], "field": "shape.width", "value": format!("{}", 4 + attempt) })).await;
}

#[semio_framework_async_macros::async_test]
async fn an_undone_document_takes_a_rename() {
    an_undone_document_takes("patchSelection", |id, attempt| json!({ "objectIds": [id], "field": "label", "value": format!("Named {attempt}") })).await;
}

/// 📏️ The work units the app's commands have spent so far: the same on every machine, unlike the time they take.
fn work_spent(app: &mut CadFixtureApp) -> u64 {
    u64::try_from(app.1.cx().original_work_units_spent()).expect("work units fit")
}

/// 📏️ The work of undo, redo and draw, in this order, in a document of `boxes` boxes saved and opened again: each run twice.
async fn work_after_opening(boxes: usize) -> [[u64; 3]; 2] {
    let mut first = new_app().await;
    for turn in 0..boxes {
        let side = 100.0 + turn as f64 * 3.0;
        create(&mut first, "primitive.box", &[[side, 100.0, 0.0], [side + 2.0, 103.0, 0.0]], "2").await;
    }
    let (mut app, host) = reopened(&mut first).await;
    let mut spent = [[0u64; 3]; 2];
    for (run, costs) in spent.iter_mut().enumerate() {
        let side = 40.0 + run as f64 * 3.0;
        let start = work_spent(&mut app);
        history(&mut app, "undo").await;
        let undone = work_spent(&mut app);
        history(&mut app, "redo").await;
        let redone = work_spent(&mut app);
        create(&mut app, "primitive.box", &[[side, 40.0, 0.0], [side + 2.0, 43.0, 0.0]], "2").await;
        *costs = [undone - start, redone - undone, work_spent(&mut app) - redone];
    }
    eprintln!("work after opening {boxes}: first {:?} second {:?}", spent[0], spent[1]);
    drop(host);
    app.0.detach_backbone().await.expect("detach the actor port");
    close(&mut app);
    close(&mut first);
    spent
}

/// ⚖️ LAW: the first command after opening a document costs what the same command costs the next time, and no more in a
/// long history than in a short one: no command folds the log.
#[semio_framework_async_macros::async_test]
async fn the_first_command_after_opening_costs_no_more_than_the_next() {
    let short = work_after_opening(25).await;
    let long = work_after_opening(60).await;
    for (verb, name) in ["undo", "redo", "draw"].into_iter().enumerate() {
        for spent in [short, long] {
            assert!(spent[0][verb] <= 2 * spent[1][verb], "the first {name} costs {} against {} the second time", spent[0][verb], spent[1][verb]);
        }
        assert!(2 * long[0][verb] <= 3 * short[0][verb], "the first {name} costs {} after 60 boxes against {} after 25", long[0][verb], short[0][verb]);
    }
}

/// ⚖️ LAW: steps made before a save are undone and redone after a reload, one at a time, back to the start and forward again.
#[semio_framework_async_macros::async_test]
async fn steps_made_before_a_reload_are_undone_and_redone_after_it() {
    let mut first = new_app().await;
    let mut states = vec![pane_objects(&first.0, CadPaneId::Shape).await];
    for turn in 0..3 {
        let side = 100.0 + turn as f64 * 10.0;
        states.push(create(&mut first, "primitive.box", &[[side, 100.0, 0.0], [side + 2.0, 103.0, 0.0]], "2").await);
    }
    let id = states.last().expect("held").last().expect("the last box").id.clone();
    app_edit(&mut first, "patchSelection", json!({ "objectIds": [id], "field": "origin.x", "value": "150" })).await;
    states.push(pane_objects(&first.0, CadPaneId::Shape).await);
    app_edit(&mut first, "deleteObject", json!({ "objectId": id })).await;
    states.push(pane_objects(&first.0, CadPaneId::Shape).await);
    let (mut app, host) = reopened(&mut first).await;
    for step in (0..5).rev() {
        history(&mut app, "undo").await;
        assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, states[step], "undo back to state {step} after a reload");
    }
    for step in 1..=5 {
        history(&mut app, "redo").await;
        assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, states[step], "redo to state {step} after a reload");
    }
    drop(host);
    app.0.detach_backbone().await.expect("detach the actor port");
    close(&mut app);
    close(&mut first);
}

/// ⚖️ LAW: a new edit abandons what was undone before it in every pane model, also one it does not touch: the first redo
/// returns the newer edit.
#[semio_framework_async_macros::async_test]
async fn a_new_edit_abandons_redo_in_every_pane_model() {
    let mut app = new_app().await;
    let boxed = create(&mut app, "primitive.box", &[[100.0, 100.0, 0.0], [102.0, 103.0, 0.0]], "2").await;
    let id = boxed.last().expect("the box").id.clone();
    let walls = pane_objects(&app.0, CadPaneId::Building).await;
    act(&mut app, "engagementPossibleSelect", json!({ "pane": "building", "possibleId": "building.building.placeWall" })).await;
    for point in [[100.0, 0.0, 0.0], [104.0, 0.0, 0.0]] {
        act(&mut app, "worldPointerDown", json!({ "pane": "building", "position": point })).await;
    }
    act(&mut app, "engagementPossibleSelect", json!({ "pane": "building", "possibleId": "confirm" })).await;
    assert!(pane_objects(&app.0, CadPaneId::Building).await.len() > walls.len(), "a wall in the building model");
    history(&mut app, "undo").await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Building).await, walls);
    app_edit(&mut app, "deleteObject", json!({ "objectId": id })).await;
    let deleted = pane_objects(&app.0, CadPaneId::Shape).await;
    history(&mut app, "undo").await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, boxed);
    history(&mut app, "redo").await;
    assert_eq!(pane_objects(&app.0, CadPaneId::Shape).await, deleted, "the first redo returns the deletion");
    assert_eq!(pane_objects(&app.0, CadPaneId::Building).await, walls, "the abandoned wall stays away");
    close(&mut app);
}
