//! 🚪️ Host close laws of the native actor: a rejected terminal job stays retrievable, a held channel ticket delays retirement
//! until it returns, and the hub documents of two spaces never share actor or surface authority.

use semio_os_store_sync::{ArtifactActorConfig, ArtifactDocumentKey, PersistenceBinding, artifact_mailbox_pair};
use semio_os_store_sync_native::native_actor::retained_turn_fixtures::fixture_runner_handle;
use semio_os_store_sync_native::{ArtifactActorTerminalReason, ArtifactHost};
use std::sync::Arc;

#[test]
fn terminal_job_take_resume_and_close_preserve_exact_owner() {
    let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1)));
    pool.shutdown().expect("fixture pool shuts down without retained uses");
    let (_, receiver) = artifact_mailbox_pair();
    let handle = fixture_runner_handle(pool, 101, receiver.close_handle());
    handle.cancel();
    let job = handle.take_terminal_job().expect("host retrieves exact rejected terminal job");
    assert!(matches!(job.reason(), ArtifactActorTerminalReason::Pool(semio_framework_async::WorkerSubmitErrorKind::Shutdown)));
    job.resume();
    let resumed = handle.take_terminal_job().expect("failed resume hands the same job back to terminal ownership");
    resumed.close();
    while handle.close_step() {}
    assert!(handle.terminal_is_empty());
}

fn fixture_execution_target_lease(surface_id: &str) -> semio_os_directory::DocumentExecutionTargetLeaseFieldsV1 {
    semio_os_directory::DocumentExecutionTargetLeaseFieldsV1 {
        schema: "semio.os.document-execution-target-lease/v1".into(),
        version: 1,
        scope: semio_os_directory::DocumentScope::new("space-a", "shared-document"),
        descriptor_digest_v1: "11".repeat(32),
        catalog: semio_os_directory::DocumentOpenCatalogV1 { generation_id: "22".repeat(32) },
        package: semio_os_directory::DocumentOpenPackageV1 {
            plugin_id: "fixture-plugin".into(),
            package_id: "semio:fixture-plugin".into(),
            version: "1.0.0".into(),
            component_sha256: "33".repeat(32),
            component_blake3: "44".repeat(32),
            descriptor_byte_sha256: "55".repeat(32),
            execution_protocol: semio_os_directory::DocumentExecutionProtocolV1 { app_channel_version: semio_os_spr::CHANNEL_VERSION },
            component_receipt: semio_plugin_component_receipt::ComponentReceiptV1 {
                schema: semio_plugin_component_receipt::COMPONENT_RECEIPT_SCHEMA.into(),
                plugin_id: "fixture-plugin".into(),
                package_id: "semio:fixture-plugin".into(),
                profile: semio_plugin_component_receipt::ComponentProfileV1::Release,
                target: semio_plugin_component_receipt::COMPONENT_TARGET.into(),
                wasm_sha256: "33".repeat(32),
                wasm_bytes: 1024,
                semantic_descriptor_sha256: "55".repeat(32),
                toolchain: "rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)".into(),
                source_tree_digest: "3".repeat(64),
                provenance_sha256: "4".repeat(64),
            },
        },
        component: semio_os_directory::DocumentExecutionTargetComponentV1 { sha256: "33".repeat(32), blake3: "44".repeat(32), byte_length: 1024 },
        descriptor: semio_os_directory::DocumentExecutionTargetDescriptorV1 { sha256: "55".repeat(32), byte_length: 512 },
        browser_actor: semio_os_directory::schema::DocumentExecutionTargetBrowserActorV1::None,
        artifact: semio_os_directory::DocumentOpenArtifactV1 { kind: "fixture".into(), schema: "fixture/v1".into(), pack_schema_hash: "66".repeat(32) },
        parent_dialect: semio_os_directory::DocumentOpenParentDialectV1 { artifact_kind: "fixture".into(), standard: "1".into(), subset: "*".into() },
        surface: semio_os_directory::DocumentOpenSurfaceV1 {
            surface_id: surface_id.into(),
            app_id: "fixture.app".into(),
            window_kind_id: "fixture.window".into(),
            role: semio_os_directory::DocumentOpenSurfaceRoleV1::Editor,
            renderer_target: semio_os_directory::DocumentOpenRendererTargetV1::Wgpu,
        },
        grant: semio_os_directory::DocumentOpenGrantV1 { read: true, write: true, observe: true },
        checkpoint: semio_os_directory::DocumentOpenCheckpointV1 {
            checkpoint_id: "77".repeat(32),
            descriptor_digest_v1: "11".repeat(32),
            baseline_frontier: semio_os_directory::ArtifactFrontier { document_id: "shared-document".into(), head_edit_ordinal: 0, head_edit_id: String::new(), last_commit_seq: 0, chain_hash: semio_os_directory::ArtifactHash::new([0; 32]) },
            aggregate_sha256: "88".repeat(32),
        },
        revalidation: semio_os_directory::DocumentOpenRevalidationV1 { directory_revision: 7, membership_generation: 7, session_generation: Some(3), share_generation: None },
    }
}

#[semio_framework_async_macros::async_test]
async fn hub_document_actor_and_surface_authority_are_isolated_by_full_scope() {
    let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1)));
    pool.shutdown().expect("fixture pool shuts down without retained uses");
    let host = ArtifactHost::new(pool);
    let space_a = ArtifactDocumentKey::hub("space-a", "shared-document");
    let space_b = ArtifactDocumentKey::hub("space-b", "shared-document");
    let surface = fixture_execution_target_lease("fixture.editor");
    assert!(host.set_document_execution_target_lease(&space_a, surface.clone()));
    assert!(host.set_document_execution_target_lease(&space_b, surface));
    assert!(!host.set_document_execution_target_lease(&ArtifactDocumentKey::local("shared-document"), fixture_execution_target_lease("fixture.editor")));
    let channels_a = host
        .open(ArtifactActorConfig { actor_identity_grant: semio_framework_value::RetainedCloneGrant {maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64}, 
            document_id: "shared-document".into(),
            schema: "fixture/v1".into(),
            bindings: vec![PersistenceBinding::Hub { base_url: "http://127.0.0.1:1".into(), space_id: "space-a".into(), surface: Some("fixture.editor".into()) }],
            watch_external: false,
            actor: "fixture-a".into(),
        })
        .await;
    let channels_b = host
        .open(ArtifactActorConfig { actor_identity_grant: semio_framework_value::RetainedCloneGrant {maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64}, 
            document_id: "shared-document".into(),
            schema: "fixture/v1".into(),
            bindings: vec![PersistenceBinding::Hub { base_url: "http://127.0.0.1:1".into(), space_id: "space-b".into(), surface: Some("fixture.editor".into()) }],
            watch_external: false,
            actor: "fixture-b".into(),
        })
        .await;
    assert_eq!(channels_a.document_key, space_a);
    assert_eq!(channels_b.document_key, space_b);
    {
        let state = host.core.state();
        assert_eq!(state.documents.len(), 2);
        assert!(state.documents.contains_key(&space_a));
        assert!(state.documents.contains_key(&space_b));
        assert!(state.document_execution_target_leases.is_empty());
    }
    assert!(host.close_key(&space_a).is_some());
    assert!(!host.core.state().documents.contains_key(&space_a));
    assert!(host.core.state().documents.contains_key(&space_b));
    assert!(host.close_key(&space_b).is_some());
}

#[semio_framework_async_macros::async_test]
async fn host_close_registry_survives_external_ticket_until_return() {
    let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1)));
    pool.shutdown().expect("fixture pool shuts down without retained uses");
    let host = ArtifactHost::new(pool);
    let channels = host.open(ArtifactActorConfig { actor_identity_grant: semio_framework_value::RetainedCloneGrant {maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64},  document_id: "held".into(), schema: "fixture/v1".into(), bindings: Vec::new(), watch_external: false, actor: "fixture".into() }).await;
    let generation = channels.runner.generation();
    assert_eq!(host.close("held"), Some(generation));
    let control = host.closing_runner(generation).expect("closing registry owns the runner before cancellation progression");
    while control.close_step() {}
    assert!(!control.terminal_is_empty(), "held external ticket delays terminal-empty callback");
    assert!(host.closing_runner(generation).is_some());
    channels.runner.return_to_host();
    assert!(control.terminal_is_empty());
    assert!(host.closing_runner(generation).is_none(), "ticket return clears exactly the matching generation");
}

#[semio_framework_async_macros::async_test]
async fn ticket_return_before_host_close_allows_immediate_retirement() {
    let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch, 1)));
    pool.shutdown().expect("fixture pool shuts down without retained uses");
    let host = ArtifactHost::new(pool);
    let channels = host.open(ArtifactActorConfig { actor_identity_grant: semio_framework_value::RetainedCloneGrant {maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64},  document_id: "returned".into(), schema: "fixture/v1".into(), bindings: Vec::new(), watch_external: false, actor: "fixture".into() }).await;
    let generation = channels.runner.generation();
    channels.runner.return_to_host();
    assert_eq!(host.close("returned"), Some(generation));
    let control = host.closing_runner(generation).expect("host retains terminal control");
    while control.close_step() {}
    assert!(control.terminal_is_empty());
    assert!(host.closing_runner(generation).is_none());
}
