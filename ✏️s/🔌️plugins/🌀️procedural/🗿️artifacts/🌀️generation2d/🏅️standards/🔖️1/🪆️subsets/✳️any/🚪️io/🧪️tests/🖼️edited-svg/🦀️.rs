//! 🖼️ A committed Demo edit and history reach the registered SVG composer.

use semio_s_artifact_procedural_2d_io::generation2d_drawing;
use semio_s_artifact_procedural_2d_io_text::snapshot::default_snapshot;

fn installed() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        semio_os_flow::register_linked_flow_extension_installer("draw", semio_s_plugin_flow_draw::register);
        semio_os_flow::install_flow_extension_manifest("flow-extension-draw", &semio_s_plugin_flow_draw::extension_manifest_json()).expect("draw extension admission");
    });
}

#[semio_framework_async_macros::async_test]
async fn committed_width_edit_reaches_svg_composer() {
    use semio_os_kernel::snapshot::ArtifactDsl;
    use semio_plugin::{ArtifactBuilder, io::{ErasedComposeSource, IoPayload}};
    use semio_s_artifact_procedural_2d_io::{Generation2dBuilder, io_registry};
    type Mutation = <Generation2dBuilder as ArtifactBuilder>::Mutation;
    type Snapshot = <Generation2dBuilder as ArtifactBuilder>::Snapshot;
    let policy = semio_framework_pack_json::JsonMemberPolicy::Reject;
    let fixture = semio_framework_pack_json::parse(include_str!("🔣️.json"), policy).expect("SVG history fixture");
    let canvas_history: Vec<_> = fixture.get("canvasHistory").unwrap().as_array().unwrap().iter().map(|point| {
        let point = point.as_array().unwrap();
        (point[0].as_f64().unwrap(), point[1].as_f64().unwrap())
    }).collect();

    installed();
    let envelope = semio_os_kernel::os_store::document_materialize::create_document_envelope(
        "generation.2d", "generation2d", default_snapshot(), None,
        &semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer,
    );
    let mut store = semio_os_kernel::ArtifactStore::<Snapshot, Mutation>::new::<semio_os_kernel::os_store::ArtifactSnapshotPublication>(
        envelope, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()),
    ).await.expect("valid document store");
    store.install_document_store_owners_exact(
        semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners::<Snapshot, Mutation>().expect("document owners"),
    ).map_err(|(error, _)| error).expect("install document owners");
    let before = generation2d_drawing(store.snapshot_ref()).expect("initial drawing evaluates");
    let mutation: Mutation = semio_framework_pack_json::from_json_str(
        &semio_framework_pack_json::to_string(fixture.get("mutation").unwrap()),
        policy,
    ).expect("slider mutation");
    use semio_os_kernel::os_store::store_schema::ArtifactCommand;
    let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
    store.dispatch(ArtifactCommand::Apply { mutations: vec![mutation], transaction: None }, &mut identity).await.expect("commit width edit");
    let drawing = generation2d_drawing(store.snapshot_ref()).expect("edited drawing evaluates");
    store.dispatch(ArtifactCommand::Undo, &mut identity).await.expect("undo width edit");
    let undone = generation2d_drawing(store.snapshot_ref()).expect("undone drawing evaluates");
    store.dispatch(ArtifactCommand::Redo, &mut identity).await.expect("redo width edit");
    let redone = generation2d_drawing(store.snapshot_ref()).expect("redone drawing evaluates");
    let source = ErasedComposeSource { dialect: io_registry::GENERATION2D_DIALECT, payload: IoPayload::Text(store.snapshot_ref().print_dsl()) };
    let entry = io_registry::entries().iter().find(|entry| entry.writes.artifact_kind == "s.stdio.svg" && entry.reads.contains(&io_registry::GENERATION2D_DIALECT)).expect("registered SVG export");
    let result = (entry.compose)(&[source]).await;
    store.close_owned_unscheduled().expect("close document store");
    let observed = [before, drawing, undone, redone].map(|drawing| (drawing.canvas.width, drawing.canvas.height));
    assert_eq!(observed.as_slice(), canvas_history.as_slice());
    let result = result.expect("SVG composition");
    let IoPayload::Binary(bytes) = result.payload else { panic!("SVG composition must return bytes") };
    let svg = String::from_utf8(bytes).expect("SVG UTF-8");
    let (width, height) = canvas_history[3];
    assert!(svg.contains(&format!("width=\"{width}\"")) && svg.contains(&format!("height=\"{height}\"")), "{svg}");
    assert_eq!(svg.matches("<path").count(), 1, "{svg}");
    let path = svg.split("<path").nth(1).and_then(|path| path.split("d=\"").nth(1)).and_then(|path| path.split('"').next()).expect("path data");
    let shape = fixture.get("svg").unwrap();
    let expected: Vec<_> = shape.get("vertices").unwrap().as_array().unwrap().iter().flat_map(|point| point.as_array().unwrap()).map(|value| value.as_f64().unwrap()).collect();
    let coordinates: Vec<_> = path.split(|c: char| !c.is_ascii_digit() && c != '.' && c != '-').filter_map(|n| n.parse::<f64>().ok()).collect();
    assert_eq!(coordinates, expected, "{path}");
    assert_eq!(path.trim_end().ends_with(['Z', 'z']), shape.get("closed").unwrap().as_bool().unwrap(), "{path}");
}
