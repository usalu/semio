use semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot;
use semio_s_artifact_raster_raster_model::{flatten_raster_layers, layer_node_id};
use std::collections::BTreeMap;

/// 🤝️ Two Raster editors share one document, each publishes distinct pixel edits over the document backbone, a relay interruption cuts them apart and both converge on the identical full RGBA and history. Scenario fixture: `🧫️fixtures/🤝️two-client-collaboration`, the language-agnostic twin of the Hub `🤝️two-client-document` scenario.
const COLLAB_FIXTURE: &str = include_str!("../../🧫️fixtures/🤝️two-client-collaboration/🔣️.json");

/// 📜️ The shared scenario fixture.
fn collab_fixture() -> serde_json::Value {
    serde_json::from_str(COLLAB_FIXTURE).expect("two-client collaboration fixture parses")
}

/// 🧱️ The printed base document both clients open: the fixture's blank square pixel layers.
async fn collab_base(fixture: &serde_json::Value) -> store::os_store::serialization::ArtifactPackFiles {
    let size = fixture["layerSize"].as_u64().expect("layer size") as u32;
    let mut base = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    base.layers = fixture["layers"].as_array().expect("layers").iter().map(|id| RasterLayerNode::Pixel { id: id.as_str().expect("layer id").into(), name: id.as_str().expect("layer id").into(), visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: Default::default(), transform: semio_s_artifact_raster_raster_model::RasterTransform::default(), mask: None, width: Some(size), height: Some(size), image_key: None, content: None, style: None }).collect();
    let envelope = store::os_store::document_materialize::create_document_envelope::<RasterSnapshot, RasterMutation>(RASTER_DOCUMENT_SCHEMA, "raster", base, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let files = store::os_store::text_format::print_document_pack(&envelope).await.expect("print document pack");
    context::retire_raster_envelope(envelope);
    files
}

/// 👤️ One client: its own registered mounted app under its own actor, holding the shared base document.
async fn collab_client(actor: &str, files: &store::os_store::serialization::ArtifactPackFiles) -> RasterAppFixture {
    let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = artifact_app_laws::new_app_with_registry::<EditorApp<RasterPlayApp>>(context::raster_app_manifest_for_tests, semio_os_kernel::ActorId(actor.into()), raster_mounted_owner_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(artifact_app_laws::meta(actor).instance_id).await;
    let mut client = RasterAppFixture(app, scope);
    semio_plugin::artifact_app_laws::load_document(&mut client.0, files, &mut semio_plugin::artifact_app_laws::fixture_identity(), client.1.cx()).await.expect("the client opens the shared document");
    client
}

/// 🔌️ Joins both clients over one fresh document backbone, announcing each log to the other.
async fn collab_join(a: &mut RasterAppFixture, b: &mut RasterAppFixture, channel: &str) {
    let (end_a, end_b) = MemoryBackbone::pair(channel, channel).await;
    a.attach_backbone(store::os_store::backbone::Backbones::Memory(end_a)).await.expect("a attaches");
    b.attach_backbone(store::os_store::backbone::Backbones::Memory(end_b)).await.expect("b attaches");
}

/// ✏️ One command of `actor`, settled until its publication retired.
async fn collab_act(client: &mut RasterAppFixture, actor: &str, command: RasterCommand) {
    let mut action = artifact_app_laws::meta(actor);
    action.view_state = Some(context::raster_view_state().into());
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut client.0, &command, &action, raster_mounted_owner_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), client.1.cx()).await.expect("dispatch");
    artifact_app_laws::settle_registered_typed_operation(&mut client.0, action.instance_id, raster_mounted_owner_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), client.1.cx()).await.expect("settle the typed operation");
}

/// 🪣️ One bucket edit: the session colour flooded into the whole blank layer.
async fn collab_paint(client: &mut RasterAppFixture, edit: &serde_json::Value) {
    let actor = edit["author"].as_str().expect("author");
    collab_act(client, actor, RasterCommand::SetBrushColor(semio_s_artifact_raster_raster_editor::commands::set_brush_color::SetBrushColor { value: edit["color"].as_str().expect("colour").into() })).await;
    collab_act(client, actor, RasterCommand::FillRegion(semio_s_artifact_raster_raster_editor::commands::fill_region::FillRegion { layer_id: edit["layer"].as_str().expect("layer").into(), x: 0.5, y: 0.5, press: None })).await;
}

/// 📡️ Folds whatever the other client published, as the relay delivers it.
async fn collab_fold(client: &mut RasterAppFixture) {
    client.0.tick_backbone(&mut semio_plugin::artifact_app_laws::fixture_identity(), client.1.cx()).await.expect("the client folds the other's events");
}

/// 🔁️ Both clients fold until the relay has nothing left in either direction.
async fn collab_settle(a: &mut RasterAppFixture, b: &mut RasterAppFixture) {
    for _ in 0..3 {
        collab_fold(a).await;
        collab_fold(b).await;
    }
}

/// 🖼️ The full RGBA of every pixel layer, by layer id; a layer never painted holds no image.
fn collab_pixels(client: &RasterAppFixture) -> BTreeMap<String, Vec<u8>> {
    let snapshot = client.snapshot().expect("snapshot");
    let rows: BTreeMap<String, Vec<u8>> = flatten_raster_layers(&snapshot.layers).into_iter().map(|layer| {
        let rgba = match layer {
            RasterLayerNode::Pixel { image_key: Some(key), .. } => snapshot.assets.get(key).and_then(|asset| asset.local_owner::<semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot>()).map(|image| image.frames[0].rgba8.clone()).expect("materialized image"),
            _ => Vec::new(),
        };
        (layer_node_id(layer).to_string(), rgba)
    }).collect();
    retire_raster_snapshot(snapshot);
    rows
}

/// 🧾️ The identity of every document mutation in the client's history, sorted.
async fn collab_history(client: &mut RasterAppFixture) -> Vec<String> {
    let mut ids: Vec<String> = client.history_snapshot().await.expect("history").upserts.into_iter().filter(|entry| entry.edit_id.is_some() && !entry.mutations.is_empty()).flat_map(|entry| entry.mutations.into_iter().map(|mutation| format!("{:?}", mutation.mutation_id))).collect();
    ids.sort();
    ids
}

/// 🎯️ The RGBA the fixture's edits up to and including `phase` must have painted, by layer id.
fn collab_expected(fixture: &serde_json::Value, phase: usize, size: usize) -> BTreeMap<String, Vec<u8>> {
    let mut expected: BTreeMap<String, Vec<u8>> = fixture["layers"].as_array().expect("layers").iter().map(|id| (id.as_str().expect("layer id").to_string(), Vec::new())).collect();
    for edits in fixture["phases"].as_array().expect("phases")[..=phase].iter().map(|phase| phase["edits"].as_array().expect("edits")) {
        for edit in edits {
            let pixel: Vec<u8> = edit["expectedRgba"].as_array().expect("rgba").iter().map(|channel| channel.as_u64().expect("channel") as u8).collect();
            expected.insert(edit["layer"].as_str().expect("layer").into(), pixel.repeat(size * size));
        }
    }
    expected
}

/// ⚖️ Both clients hold the identical document, the identical full RGBA (`expected`) and the identical history.
async fn collab_assert_converged(a: &mut RasterAppFixture, b: &mut RasterAppFixture, expected: &BTreeMap<String, Vec<u8>>, what: &str) {
    assert_eq!(&collab_pixels(a), expected, "{what}: A holds the expected full RGBA");
    assert_eq!(&collab_pixels(b), expected, "{what}: B holds the expected full RGBA");
    let (document_a, document_b) = (a.snapshot().expect("snapshot a"), b.snapshot().expect("snapshot b"));
    assert_eq!(document_a, document_b, "{what}: both clients hold the identical document");
    retire_raster_snapshot(document_a);
    retire_raster_snapshot(document_b);
    let (history_a, history_b) = (collab_history(a).await, collab_history(b).await);
    assert_eq!(history_a, history_b, "{what}: both clients hold the identical history");
    assert_eq!(history_a.len(), expected.values().filter(|rgba| !rgba.is_empty()).count(), "{what}: one history mutation per distinct edit");
}

/// 🧑‍🤝‍🧑️ Plays one fixture phase: every edit lands on its author's client.
async fn collab_phase(fixture: &serde_json::Value, phase: usize, a: &mut RasterAppFixture, b: &mut RasterAppFixture) {
    for edit in fixture["phases"][phase]["edits"].as_array().expect("edits") {
        collab_paint(if edit["author"] == fixture["authors"][0] { &mut *a } else { &mut *b }, edit).await;
    }
}

/// 🚧️ During the cut each client sees its own edit at once and not the other's.
fn collab_assert_diverged(fixture: &serde_json::Value, a: &RasterAppFixture, b: &RasterAppFixture, expected: &BTreeMap<String, Vec<u8>>) {
    let (pixels_a, pixels_b) = (collab_pixels(a), collab_pixels(b));
    for edit in fixture["phases"][1]["edits"].as_array().expect("edits") {
        let layer = edit["layer"].as_str().expect("layer");
        let (own, other) = if edit["author"] == fixture["authors"][0] { (&pixels_a, &pixels_b) } else { (&pixels_b, &pixels_a) };
        assert_eq!(own[layer], expected[layer], "the author sees their edit on {layer} while the relay is cut");
        assert!(other[layer].is_empty(), "the other client must not see {layer} before the relay returns");
    }
    assert_ne!(pixels_a, pixels_b, "the clients diverge while the relay is cut");
}

/// 🤝️ A relay interruption that only HOLDS frames: edits made during the cut stay queued and both clients converge on delivery.
#[semio_framework_async_macros::async_test]
async fn two_raster_clients_converge_after_a_held_relay_cut() {
    let fixture = collab_fixture();
    let size = fixture["layerSize"].as_u64().expect("layer size") as usize;
    let files = collab_base(&fixture).await;
    let (mut a, mut b) = (collab_client("author-a", &files).await, collab_client("author-b", &files).await);
    collab_join(&mut a, &mut b, "mem://raster-collab-held").await;

    collab_phase(&fixture, 0, &mut a, &mut b).await;
    collab_settle(&mut a, &mut b).await;
    collab_assert_converged(&mut a, &mut b, &collab_expected(&fixture, 0, size), "connected").await;

    collab_phase(&fixture, 1, &mut a, &mut b).await;
    collab_assert_diverged(&fixture, &a, &b, &collab_expected(&fixture, 1, size));

    collab_settle(&mut a, &mut b).await;
    collab_assert_converged(&mut a, &mut b, &collab_expected(&fixture, 1, size), "after the cut").await;
    a.detach_backbone().await.expect("a releases its backbone");
    b.detach_backbone().await.expect("b releases its backbone");
}

/// 🔌️ A relay interruption that DESTROYS the connection: A's unsent frame is lost with it and B edits while detached; a fresh connection's announce catches both up.
#[semio_framework_async_macros::async_test]
async fn two_raster_clients_converge_after_a_dropped_connection() {
    let fixture = collab_fixture();
    let size = fixture["layerSize"].as_u64().expect("layer size") as usize;
    let files = collab_base(&fixture).await;
    let (mut a, mut b) = (collab_client("author-a", &files).await, collab_client("author-b", &files).await);
    collab_join(&mut a, &mut b, "mem://raster-collab-first").await;

    collab_phase(&fixture, 0, &mut a, &mut b).await;
    collab_settle(&mut a, &mut b).await;
    collab_assert_converged(&mut a, &mut b, &collab_expected(&fixture, 0, size), "connected").await;

    let cut = fixture["phases"][1]["edits"].as_array().expect("edits");
    collab_paint(&mut a, &cut[0]).await;
    a.detach_backbone().await.expect("the connection dies under a with its frame unsent");
    b.detach_backbone().await.expect("the connection dies under b");
    collab_paint(&mut b, &cut[1]).await;
    collab_assert_diverged(&fixture, &a, &b, &collab_expected(&fixture, 1, size));

    collab_join(&mut a, &mut b, "mem://raster-collab-second").await;
    collab_settle(&mut a, &mut b).await;
    collab_assert_converged(&mut a, &mut b, &collab_expected(&fixture, 1, size), "after reconnecting").await;
    a.detach_backbone().await.expect("a releases its backbone");
    b.detach_backbone().await.expect("b releases its backbone");
}
