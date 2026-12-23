/// 🏁️ Child heads, hub commit and probe pack: composed child heads as inference dependencies, the guest JSON decoder round trip, the isolated compile worker, the hub commit status and the cancelled owners of the original probe pack.

/// 🪆️ LAW (design §20.15, W-b): the `ChildHeads` a session guest answers become the inference request's dependencies one per owned
/// child, keyed `child:<slot>/<childId>` — the exact key the guest's request validation parses back — with the child's head pack.
#[test]
fn a_composed_documents_child_heads_become_child_keyed_inference_dependencies() {
    let entries = vec![
        store::ChildHeadPackEntry { slot: "content".into(), child_id: "flow-1".into(), dialect: "s.flow@1/*".into(), head_pack: vec![1, 2, 3], owner: String::new() },
        store::ChildHeadPackEntry { slot: "content".into(), child_id: "flow-2".into(), dialect: "s.flow@1/*".into(), head_pack: vec![4], owner: String::new() },
    ];
    let dependencies = child_head_dependencies(entries);
    assert_eq!(dependencies, vec![("child:content/flow-1".to_string(), vec![1, 2, 3]), ("child:content/flow-2".to_string(), vec![4])]);
    assert!(dependencies.iter().all(|(key, _)| semio_plugin::inference_child_dependency_parts(key).is_some()), "the guest parses every key back");
    assert!(child_head_dependencies(Vec::new()).is_empty(), "a document without children sends no dependencies");
}

/// 🧊️ The isolated compile worker of a unit-test process (see [`ISOLATED_COMPILE_TEST_ENTRY`]): a
/// no-op in an ordinary test run, the whole worker when its inputs are set.
#[test]
fn isolated_compile_worker_entry() {
    let (Some(engine), Some(out)) = (std::env::var_os(ISOLATED_COMPILE_TEST_ENGINE), std::env::var_os(ISOLATED_COMPILE_TEST_OUT)) else { return };
    let component_bytes = std::env::var(ISOLATED_COMPILE_TEST_BYTES).unwrap().parse().unwrap();
    let result = semio_plugin_host::compile_component_isolated(&engine.to_string_lossy(), std::io::stdin().lock(), component_bytes, Path::new(&out));
    if let Err(error) = &result {
        eprintln!("{error}");
    }
    std::process::exit(semio_plugin_host::isolated_compile_exit_code(result));
}

/// 📮️ Hub commit acknowledgement requires a document actor status newer than its relayed batch.
#[test]
fn a_hub_commit_is_acknowledged_only_by_a_live_status_reported_after_its_relay() {
    let head = semio_os_kernel::os_directory::EditedArtifactFrontierV1 { document_id: "doc".to_string(), head_edit_ordinal: 1, head_edit_id: "edit".to_string(), last_commit_seq: 1, chain_sha256: "0".repeat(64) };
    let live = |pending: usize, acknowledged: bool| store::sync::ArtifactSyncStatus { persisted: true, pending_mutations: pending, remote: store::sync::RemoteState::Live { peer_count: 1 }, acknowledged_head: acknowledged.then(|| head.clone()), write_failure: None, blob_upload: None, blob_download: None, local_only: None };
    let relay = HubRelay::default();
    relay.record(Some(live(0, true)), None);
    let since = relay.version();
    let stale = relay.await_acknowledged(since, 20);
    assert!(!stale.acknowledged, "an acknowledgement from before the relay does not cover it: {stale:?}");
    relay.record(Some(live(1, false)), None);
    assert!(!relay.await_acknowledged(since, 20).acknowledged, "a pending mutation is not acknowledged");
    relay.record(Some(store::sync::ArtifactSyncStatus { persisted: true, pending_mutations: 1, remote: store::sync::RemoteState::Backoff { retry_in_ms: 4_000 }, acknowledged_head: None, write_failure: None, blob_upload: None, blob_download: None, local_only: None }), Some("document.link.expired: the link to the hub expired".to_string()));
    let backoff = relay.await_acknowledged(since, 20);
    assert!(!backoff.acknowledged && backoff.detail.contains("backoff") && backoff.detail.contains("document.link.expired"), "{backoff:?}");
    let waiter = std::thread::scope(|scope| {
        let handle = scope.spawn(|| relay.await_acknowledged(since, 5_000));
        std::thread::sleep(std::time::Duration::from_millis(50));
        relay.record(Some(live(0, true)), None);
        handle.join().expect("waiter")
    });
    assert!(waiter.acknowledged, "a later live, fully acknowledged status wakes the waiting commit: {waiter:?}");
    assert_eq!(relay.report()["remote"], "live");
    assert_eq!(relay.report()["lastFault"], "document.link.expired: the link to the hub expired");
}
