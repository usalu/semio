//! 📂️ A durable native folder record crosses the mounted CAD reactor with a paged parent.

use super::cad_io_sqlite_snapshot::{file, oracle, SqliteApps};
use semio_framework::kernel::{Effect, Event, FolderArchiveLoadEvent, MessageEndpoint};
use semio_os_kernel::channel::archive_ingress::{DocumentArchiveIngressSeal, folder_archive_load::{FolderArchiveLoadAction as Action, FolderArchiveLoadKey as Key, FolderArchiveLoadReply as Reply, FolderArchiveLoadRequest as Request}};
use semio_os_store_sync_native::{FolderEventLogStorage, FOLDER_ARCHIVE_PAGE_BYTES};
use semio_plugin::{artifact_app_laws::OriginalFixtureCaller, plugin_runtime::PluginRuntime, reactor_turn_laws::{native_host_turn, ReactorTurnState}, MountedOwnerPolicyV1, PluginApp};
use semio_s_artifact_cad_cad_model::snapshot::{empty_cad_snapshot, CadNode, CadSnapshot, CAD_DOCUMENT_SCHEMA};
use semio_s_artifact_cad_cad_mutations::CadMutation;
use semio_s_artifact_cad_cad_mut_nodes::create_node::CreateNode;

fn exchange(runtime: &PluginRuntime<SqliteApps>, state: std::pin::Pin<&ReactorTurnState>, host: &mut OriginalFixtureCaller, request: Request<'_>, maximum: usize) -> Reply {
    for _ in 0..maximum {
        let event = Event::FolderArchiveLoad(FolderArchiveLoadEvent { instance: request.key.instance, request: request.encode().expect("bounded folder request") });
        let turn = native_host_turn(runtime, state, Some(event), host);
        for effect in turn.effects {
            if let Effect::SendMessage { target: MessageEndpoint::Shell { instance }, payload } = effect {
                if instance.0 == request.key.instance.to_string() && Reply::is_wire(&payload) {
                    let reply = Reply::decode(request, &payload).expect("exact folder reply");
                    if reply != Reply::Pending { return reply; }
                }
            }
        }
    }
    panic!("folder exchange exceeded its bounded turns")
}

fn submit_folder(runtime: &PluginRuntime<SqliteApps>, state: std::pin::Pin<&ReactorTurnState>, host: &mut OriginalFixtureCaller, storage: &FolderEventLogStorage, document: &str, limit: usize, maximum: usize, sequence: u64) -> Key {
    let mut source = storage.open_archive_source(document, CAD_DOCUMENT_SCHEMA, limit, &|| false).unwrap().unwrap();
    let seal = source.seal();
    let mut key = Key { instance: 1, activation: 0, lifetime: 0, sequence };
    let begin = Request { key, action: Action::Begin { seal: DocumentArchiveIngressSeal { bytes: seal.extent, sha256: seal.sha256 }, document, schema: CAD_DOCUMENT_SCHEMA } };
    let Reply::Admitted { activation, lifetime } = exchange(runtime, state, host, begin, maximum) else { panic!("folder admission") };
    let changed = format!("{document}-changed");
    let duplicate = Request { key, action: Action::Begin { seal: DocumentArchiveIngressSeal { bytes: seal.extent, sha256: seal.sha256 }, document: &changed, schema: CAD_DOCUMENT_SCHEMA } };
    assert_eq!(exchange(runtime, state, host, duplicate, maximum), Reply::Refused, "the admitted folder identity cannot be replaced");
    key.activation = activation; key.lifetime = lifetime;
    let mut offset = 0usize;
    let mut page = [0; FOLDER_ARCHIVE_PAGE_BYTES];
    while offset < seal.extent {
        let count = source.read_next(&mut page, &|| false).unwrap();
        assert!(count > 0);
        let mut used = 0;
        while used < count {
            let request = Request { key, action: Action::Page { offset: (offset + used) as u32, bytes: &page[used..count] } };
            let Reply::Received { through } = exchange(runtime, state, host, request, maximum) else { panic!("folder page") };
            assert!((offset + used + 1..=offset + count).contains(&(through as usize)));
            used = through as usize - offset;
        }
        offset += count;
    }
    assert_eq!(exchange(runtime, state, host, Request { key, action: Action::Finish }, maximum), Reply::Verified);
    assert!(storage.archive_source_is_current(document, CAD_DOCUMENT_SCHEMA, seal, limit, &|| false).unwrap());
    assert_eq!(exchange(runtime, state, host, Request { key, action: Action::Publish }, maximum), Reply::Submitted);
    key
}

#[semio_framework_async_macros::async_test]
async fn durable_large_cad_folder_reopens_with_its_history() { check_durable_cad_folder(false).await; }

#[semio_framework_async_macros::async_test]
async fn durable_small_cad_folder_reopens_with_its_history() { check_durable_cad_folder(true).await; }

async fn check_durable_cad_folder(small: bool) {
    let mut law: serde_json::Value = serde_json::from_str(include_str!("📂️folder.json")).unwrap();
    if small { law["nodeCount"] = 12.into(); law["minimumPackBytes"] = 0.into(); }
    let maximum = law["maximumTurns"].as_u64().unwrap() as usize;
    let count = law["nodeCount"].as_u64().unwrap() as usize;
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut host = OriginalFixtureCaller::admit().unwrap();
    let runtime = PluginRuntime::<SqliteApps>::new(MountedOwnerPolicyV1::INTERACTIVE_COMPONENT).unwrap();
    let state = std::pin::pin!(ReactorTurnState::new());
    let lifetime = super::reactor::open(&runtime, state.as_ref(), &mut host, maximum).await;
    let baseline = semio_plugin::plugin_runtime::plugin_document_pack(&runtime, 1).await.unwrap();
    let mounted_document = {
        let instances = runtime.instances.borrow();
        let cell = instances.get(1).expect("live CAD instance");
        let instance = cell.host_instance().expect("available CAD instance");
        instance.app.document_identity().expect("live CAD document identity")
    };
    let document = format!("{}{}", mounted_document, law["storedSuffix"].as_str().unwrap());
    assert_ne!(document, mounted_document, "the remembered folder belongs to a different mounted identity");
    let mut snapshot = empty_cad_snapshot();
    let label_bytes = law["labelBytes"].as_u64().unwrap() as usize;
    snapshot.nodes = (0..count).map(|index| CadNode { id: format!("node-{index}"), label: format!("{index:08}{}", "a".repeat(label_bytes - 8)), kind: "solid".into() }).collect();
    let history_node = CadNode { id: law["historyNodeId"].as_str().unwrap().into(), label: law["historyNodeLabel"].as_str().unwrap().into(), kind: "solid".into() };
    let envelope = semio_os_kernel::os_store::document_materialize::create_document_envelope::<CadSnapshot, CadMutation>(CAD_DOCUMENT_SCHEMA, &document, snapshot, None, &semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut original = semio_s_artifact_cad_cad_host::new_cad_store(envelope, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into())).await.unwrap();
    original.dispatch(semio_os_kernel::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![CadMutation::CreateNode(CreateNode { node: history_node.clone(), index: None })], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.unwrap();
    assert!(!original.envelope().vcs.edits.is_empty());
    let files = semio_os_kernel::os_store::text_format::print_document_pack(original.envelope()).await.unwrap();
    assert!(files.pack.len() >= law["minimumPackBytes"].as_u64().unwrap() as usize);
    let archive = semio_os_kernel::DocumentArchivePack { parent_pack: files.pack.clone(), parent_spr: files.spr.clone(), members: Vec::new() };
    let bytes = semio_os_kernel::encode_document_archive_bytes(&archive).unwrap();
    let limit = law["maximumArchiveBytes"].as_u64().unwrap() as usize;
    assert!(bytes.len() <= limit);
    if small { assert!(bytes.len() <= semio_os_kernel::channel::archive_reopen_route::DOCUMENT_ARCHIVE_CONTIGUOUS_REOPEN_MAXIMUM_BYTES); }
    let folder = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned test output")).join(format!("cad-folder-{}-{}", std::process::id(), if small { "small" } else { "large" }));
    std::fs::create_dir_all(&folder).unwrap();
    let storage = FolderEventLogStorage::new(folder);
    storage.write_archive(&document, CAD_DOCUMENT_SCHEMA, &bytes).await.unwrap();
    let first = submit_folder(&runtime, state.as_ref(), &mut host, &storage, &document, limit, maximum, 7);
    let first_operation = first.operation().unwrap();
    let mut parked = false;
    for _ in 0..maximum {
        native_host_turn(&runtime, state.as_ref(), None, &mut host);
        let status = host.host_turn(|cx| Ok(semio_framework_async::poll::resolve_ready(semio_plugin::plugin_runtime::plugin_poll_document_archive_load(&runtime, 1, first_operation, &mut semio_plugin::artifact_app_laws::fixture_identity(), cx)))).unwrap().unwrap();
        assert!(matches!(status.state, semio_os_kernel::DocumentArchiveLoadState::Pending | semio_os_kernel::DocumentArchiveLoadState::Running), "operation finished before its active receiver was observed: {status:?}");
        let instances = runtime.instances.borrow();
        let cell = instances.get(1).unwrap();
        let instance = cell.host_instance().unwrap();
        let SqliteApps::Editor(app) = &instance.app else { panic!("expected CAD editor") };
        if let Some(load) = app.ingest.document_archive_loads.get(first_operation) {
            if load.paged_receiver_is_active() { parked = true; break; }
        }
    }
    assert!(parked, "the funded typed Pack receiver must be active before cancellation");
    assert_eq!(exchange(&runtime, state.as_ref(), &mut host, Request { key: first, action: Action::Cancel }, maximum), Reply::Closed);
    {
        let instances = runtime.instances.borrow();
        let instance = instances.get(1).unwrap().host_instance().unwrap();
        let SqliteApps::Editor(app) = &instance.app else { panic!("expected CAD editor") };
        assert!(app.ingest.document_archive_loads.get(first_operation).is_some(), "closing the folder lease cannot discard the transferred operation");
    }
    semio_plugin::plugin_runtime::plugin_cancel_document_archive_load(&runtime, 1, first_operation).await.unwrap();
    let mut cancelled = false;
    for _ in 0..maximum {
        native_host_turn(&runtime, state.as_ref(), None, &mut host);
        let status = host.host_turn(|cx| Ok(semio_framework_async::poll::resolve_ready(semio_plugin::plugin_runtime::plugin_poll_document_archive_load(&runtime, 1, first_operation, &mut semio_plugin::artifact_app_laws::fixture_identity(), cx)))).unwrap().unwrap();
        match status.state {
            semio_os_kernel::DocumentArchiveLoadState::Cancelled => { cancelled = true; break; }
            semio_os_kernel::DocumentArchiveLoadState::Ready | semio_os_kernel::DocumentArchiveLoadState::Fault => panic!("folder cancellation failed: {status:?}"),
            _ => {}
        }
    }
    assert!(cancelled, "the transferred operation must retire to Cancelled");
    semio_plugin::plugin_runtime::plugin_acknowledge_document_archive_load(&runtime, 1, first_operation).await.unwrap();
    let after_cancel = semio_plugin::plugin_runtime::plugin_document_pack(&runtime, 1).await.unwrap();
    assert_eq!((&after_cancel.pack, &after_cancel.spr), (&baseline.pack, &baseline.spr), "cancellation preserves the complete prior document and history");
    let wrong = format!("{}{}", document, law["wrongSuffix"].as_str().unwrap());
    storage.write_archive(&wrong, CAD_DOCUMENT_SCHEMA, &bytes).await.unwrap();
    let mismatched = submit_folder(&runtime, state.as_ref(), &mut host, &storage, &wrong, limit, maximum, 8).operation().unwrap();
    let mut refused = false;
    for _ in 0..maximum {
        native_host_turn(&runtime, state.as_ref(), None, &mut host);
        let status = host.host_turn(|cx| Ok(semio_framework_async::poll::resolve_ready(semio_plugin::plugin_runtime::plugin_poll_document_archive_load(&runtime, 1, mismatched, &mut semio_plugin::artifact_app_laws::fixture_identity(), cx)))).unwrap().unwrap();
        match status.state {
            semio_os_kernel::DocumentArchiveLoadState::Fault => { refused = true; break; }
            semio_os_kernel::DocumentArchiveLoadState::Ready | semio_os_kernel::DocumentArchiveLoadState::Cancelled => panic!("mismatched folder identity was accepted: {status:?}"),
            _ => {}
        }
    }
    assert!(refused, "folder receipt must refuse another document's history");
    semio_plugin::plugin_runtime::plugin_acknowledge_document_archive_load(&runtime, 1, mismatched).await.unwrap();
    let after_refusal = semio_plugin::plugin_runtime::plugin_document_pack(&runtime, 1).await.unwrap();
    assert_eq!((&after_refusal.pack, &after_refusal.spr), (&baseline.pack, &baseline.spr), "a mismatched folder leaves the current document intact");
    let key = submit_folder(&runtime, state.as_ref(), &mut host, &storage, &document, limit, maximum, 9);
    let operation = key.operation().unwrap();
    let mut ready = false;
    for _ in 0..maximum {
        native_host_turn(&runtime, state.as_ref(), None, &mut host);
        let status = host.host_turn(|cx| Ok(semio_framework_async::poll::resolve_ready(semio_plugin::plugin_runtime::plugin_poll_document_archive_load(&runtime, 1, operation, &mut semio_plugin::artifact_app_laws::fixture_identity(), cx)))).unwrap().unwrap();
        match status.state {
            semio_os_kernel::DocumentArchiveLoadState::Ready => { ready = true; break; }
            semio_os_kernel::DocumentArchiveLoadState::Cancelled | semio_os_kernel::DocumentArchiveLoadState::Fault => panic!("folder load failed: {status:?}"),
            _ => {}
        }
    }
    assert!(ready, "folder load must finish within its progress bound");
    {
        let instances = runtime.instances.borrow();
        let instance = instances.get(1).unwrap().host_instance().unwrap();
        let SqliteApps::Editor(app) = &instance.app else { panic!("expected CAD editor") };
        let load = app.ingest.document_archive_loads.get(operation).expect("ready archive remains until acknowledgement");
        assert_eq!(load.committed_frontier, Some((app.stores.store.generation_now(), app.stores.store.content_revision_now())), "ready archive retains its replacement's exact committed frontier");
    }
    let restored = semio_plugin::plugin_runtime::plugin_document_pack(&runtime, 1).await.unwrap();
    let parsed = semio_os_kernel::os_store::text_format::parse_document_pack::<CadSnapshot, CadMutation>(&restored.pack, &restored.spr, &semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.unwrap();
    assert_eq!(parsed.envelope.id, document, "the mounted document adopts the remembered folder identity");
    let restored_edits: Vec<_> = parsed.envelope.vcs.edits.iter().map(|edit| (&edit.id, &edit.forwards)).collect();
    let authored_edits: Vec<_> = original.envelope().vcs.edits.iter().map(|edit| (&edit.id, &edit.forwards)).collect();
    assert_eq!(restored_edits, authored_edits, "the restored history retains each authored edit and mutation");
    let actual = parsed.into_snapshot();
    assert_eq!(actual, original.snapshot().unwrap(), "the restored parent matches the authored model");
    assert_eq!(actual.nodes.len(), count + 1);
    assert_eq!(actual.nodes.last(), Some(&history_node));
    let script = r#"import{Database}from'bun:sqlite';const db=Database.deserialize(new Uint8Array(await Bun.stdin.arrayBuffer()));const row=db.query('SELECT count(*) AS count, sum(length(label)) AS labelBytes FROM cad_node').get();await Bun.write(Bun.stdout,JSON.stringify(row));db.close()"#;
    let independently_counted: serde_json::Value = serde_json::from_slice(&oracle(script, &file(&actual))).unwrap();
    assert_eq!(independently_counted["count"].as_u64().unwrap(), (count + 1) as u64);
    assert_eq!(independently_counted["labelBytes"].as_u64().unwrap(), (count * label_bytes + history_node.label.len()) as u64);
    semio_plugin::plugin_runtime::plugin_acknowledge_document_archive_load(&runtime, 1, operation).await.unwrap();
    super::reactor::close(&runtime, state.as_ref(), &mut host, lifetime);
    host.retire_host().unwrap();
}
