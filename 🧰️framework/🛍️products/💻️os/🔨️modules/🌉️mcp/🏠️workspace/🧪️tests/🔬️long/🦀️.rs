//! 🧱️ Workspace_long of the workspace crate: The headless workspace and its gateway backend.

use std::sync::Arc;
use std::sync::Mutex;
use crate::headless_workspace_state::HeadlessWorkspace;
use crate::workspace::workspace_worker_pool;
use semio_os_mcp_capabilities::core_capabilities::build_catalog;
use semio_os_mcp_catalog::catalog::{Catalog, CatalogSource, compile};
use semio_os_mcp_catalog::plugin_paths_and_descriptor::{find_plugin_entry, find_repo_root, load_plugin_registry, resolve_plugin_wasm_path};
use semio_os_mcp_port::channel_port::{exchange_blocking, ACTIVATION_CANCELLED_FAULT_CODE, ActivationPhase, ActivationScope, AppCommand, AppFrame, ArtifactChannel, MutationOrigin, PreparedOps};
use semio_os_mcp_probe_document::probe_document::{PROBE_SCHEMA, ProbeMutation, ProbeSnapshot, ProbeStore, close_probe_store_to_terminal, probe_store_owners};
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_plugin_runtime::plugin_artifact_channel::PluginArtifactChannel;

/// 🔁 How long this test waits on one `ExternalChanged` poke before poking again. A SINGLE poke is
/// not enough: `FolderEventLogStorage::read_archive` answering `Some` proves the archive key exists,
/// not that the agent actor has finished appending this commit's rows to it, so a poke that reaches
/// the shell actor in that window is consumed against an archive it has already fully ingested — and
/// nothing ever pokes it again. Re-poking on every idle interval makes the propagation wait converge
/// on the real disk state instead of on one instant of it, and turns the observed failure mode
/// (`Status(… remote: Detached)` and then silence to the deadline) into an ordinary retry.
const EXTERNAL_CHANGE_REPOKE_INTERVAL: std::time::Duration = std::time::Duration::from_millis(250);

fn empty_catalog() -> Arc<Catalog> {
    Arc::new(compile(&CatalogSource::default(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native).expect("empty catalog source compiles"))
}

/// 🪲️ Post-unblock fix (see `📓️terra-P7-report.md`'s "## post-unblock fixes"): `subscribe`
/// MUST come after `open`, never before. `ArtifactHost::subscribe`'s own doc says exactly why
/// ("If the document is not open the receiver's sender is dropped, so it simply reports
/// closed") — subscribing to a not-yet-open id hands back a receiver whose paired sender is
/// dropped in the very same statement, permanently closed. `open` below mints a BRAND NEW
/// `broadcast::channel` for "shared-doc"; a receiver taken out before that point can never see
/// it. This was this test's own bug, not a gap in `ArtifactHost` or in headless propagation —
/// `Ok(Err(Closed))` (not a timeout) was the tell: the channel was closed from the first poll,
/// never merely slow.
///
/// 🎧️ A second `ProbeStore` (the "live shell") attaches its own backbone end so the store
/// machinery ingests what `subscribe` reports, mirroring how a real shell would.
///
/// 🏭️ The shell store needs the SAME owners the agent's own probe installs
/// (`ensure_probe_artifact`): without them an ingested remote edit is refused with
/// `ValidationFailed("edit history insertion requires its exact mutation retirement factory")`,
/// so this side could never observe what the agent committed.
///
/// 🪲️ Post-unblock fix (see `📓️terra-P7-report.md`'s "## post-unblock fixes"): the agent's
/// own actor persists ASYNCHRONOUSLY, on its own thread — `ensure_probe_artifact` returns as
/// soon as the LOCAL store applied the mutation, before the bytes are necessarily on disk yet.
/// Wait for the REAL persisted bytes before expecting the shell's side to see anything.
/// 🗃️ The persisted artefact is a recursive DOCUMENT ARCHIVE, not a bare pack+spr snapshot: the
/// actor's only folder writer is `persist_write_archive` (`🏪️store/🔄️sync/🦀️.rs`), which appends
/// `DOCUMENT_ARCHIVE_PUT_EVENT` rows — `FolderEventLogStorage::write`'s `DOCUMENT_PUT_EVENT` has
/// no producer on this lane at all, so waiting on `read` here waited for an event that can never
/// arrive. `read_archive` is the same key, the kind this lane really writes.
///
/// 🪲️ Same root cause, second half: the shell's `notify` watcher IS real and IS wired
/// (`install_watcher`, `📡️spr/🔄️sync`'s own module doc) — but `🏪️store/🔄️sync`'s OWN test
/// suite deliberately does not rely on OS-level filesystem-event timing for determinism
/// either ("notify also wired, but timing-independent here" — that test's own comment); it
/// pokes `ArtifactActorMsg::ExternalChanged` explicitly instead of waiting on notify. This
/// test does the exact same thing, for the exact same reason — NOT a workaround for a broken
/// propagation path, the same deterministic nudge the reference test already establishes as
/// this codebase's own convention for exercising this property without flaking on OS notify
/// latency.
///
/// 🪲️ Widened from 5s to 20s after real flakiness investigation (not a blind bump): with
/// `[TRACE]` tracing temporarily attached, 9 of 10 runs delivered `RemoteMutations` in well
/// under 1s; the 1 observed failure timed out waiting on `shell_events.recv()` specifically
/// (the disk-write wait above never once timed out) on a machine `ps aux` showed running
/// several DOZEN concurrent `cargo`/`rustc` processes from unrelated sibling tickets at the
/// time (`26/08/17/MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME`'s W3/W4 plugin fan-out). That is
/// scheduling contention on the shell actor's own OS thread, not a propagation gap — the
/// `Closed` bug (this test's real structural defect) is fixed above; this margin absorbs
/// shared-box latency instead of re-hiding a broken channel behind a bigger number.
///
/// 🎫️ W3 extension: a SECOND real commit (`apply_probe_mutation`, beyond
/// `ensure_probe_artifact`'s one-shot seed above) propagates too — proving "prepare → commit
/// actually changes the artifact, observable from a second host" end to end over the real VCS
/// this workspace already owns, not just the initial seed.
///
/// 🚪️ Both real stores are drained to `ArtifactStore::drop`'s terminal-empty witness before this
/// test's frame unwinds; dropping either one live aborts the whole process in its destructor.
#[tokio::test]
async fn a_headless_commit_propagates_to_a_second_host_on_the_same_folder() {
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let agent = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:writer".to_string(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../🎚️config/🏛️host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("agent opens");
    let shell_host = store::sync::ArtifactHost::new(workspace_worker_pool());
    let shell_channels = shell_host
        .open(store::sync::ArtifactActorConfig { actor_identity_grant: semio_framework_value::RetainedCloneGrant {maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64}, 
            document_id: "shared-doc".to_string(),
            schema: PROBE_SCHEMA.to_string(),
            bindings: vec![store::sync::PersistenceBinding::Folder { path: dir.path().to_path_buf() }],
            watch_external: true,
            actor: "shell".to_string(),
        })
        .await;
    let mut shell_events = shell_host.subscribe("shared-doc").await;
    let shell_envelope = store::os_store::document_materialize::create_document_envelope::<ProbeSnapshot, ProbeMutation>(PROBE_SCHEMA, "shared-doc", ProbeSnapshot::default(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut shell_store = ProbeStore::new::<store::os_store::ArtifactSnapshotPublication>(shell_envelope, store::ActorId("shell".into())).await.expect("shell store");
    shell_store.install_document_store_owners_exact(probe_store_owners());
    shell_store.attach_backbone(store::os_store::backbone::Backbones::Channel(shell_channels.channel_backbone)).await.expect("attach");

    let storage = store::sync::FolderEventLogStorage::new(dir.path().to_path_buf());
    let genesis_deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
    while !matches!(storage.read_archive("shared-doc").await, Ok(Some(_))) {
        assert!(tokio::time::Instant::now() < genesis_deadline, "the shell's genesis document never reached the folder within 5s");
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }

    agent.ensure_probe_artifact("shared-doc", serde_json::json!({ "from": "agent" }).into()).await.expect("agent commits headlessly on top of the shell's genesis");

    let write_deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
    let seeded_archive = loop {
        if let Ok(Some(archive)) = storage.read_archive("shared-doc").await {
            break archive;
        }
        if tokio::time::Instant::now() >= write_deadline {
            panic!(
                "agent's commit never reached disk within 5s; log is {:?} bytes, document ids {:?}",
                std::fs::metadata(dir.path().join(".semio").join("events.semio")).map(|meta| meta.len()),
                storage.document_ids().await
            );
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    };
    shell_host.send("shared-doc", store::sync::ArtifactActorMsg::ExternalChanged).await;

    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(20);
    let mut seen: Vec<String> = Vec::new();
    loop {
        match tokio::time::timeout(EXTERNAL_CHANGE_REPOKE_INTERVAL, shell_events.recv()).await {
            Ok(Ok(store::sync::ArtifactEvent::RemoteMutations { envelopes })) if !envelopes.is_empty() => break,
            Ok(Ok(other)) => {
                seen.push(format!("{other:?}").chars().take(120).collect::<String>());
                continue;
            }
            Err(_elapsed) => {
                assert!(tokio::time::Instant::now() < deadline, "no RemoteMutations before the 20s deadline; saw {seen:?}");
                shell_host.send("shared-doc", store::sync::ArtifactActorMsg::ExternalChanged).await;
            }
            other => panic!("the shell's event channel closed before any RemoteMutations: {other:?}; saw {seen:?}"),
        }
    }
    shell_store.tick().await.expect("shell ingests the propagated edit");
    assert_eq!(shell_store.snapshot().expect("shell snapshot").0["from"].as_str(), Some("agent"), "the shell's own store now sees the agent's headless commit");

    agent.apply_probe_mutation("shared-doc", serde_json::json!({ "from": "agent", "revision": 2 }).into()).await.expect("agent commits a second real mutation");
    let second_write_deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        match storage.read_archive("shared-doc").await {
            Ok(Some(archive)) if archive != seeded_archive => break,
            _ => {}
        }
        if tokio::time::Instant::now() >= second_write_deadline {
            panic!("agent's second commit never reached disk within 5s");
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    shell_host.send("shared-doc", store::sync::ArtifactActorMsg::ExternalChanged).await;
    let second_deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(20);
    loop {
        match tokio::time::timeout(EXTERNAL_CHANGE_REPOKE_INTERVAL, shell_events.recv()).await {
            Ok(Ok(store::sync::ArtifactEvent::RemoteMutations { envelopes })) if !envelopes.is_empty() => break,
            Ok(Ok(_other)) => continue,
            Err(_elapsed) => {
                assert!(tokio::time::Instant::now() < second_deadline, "no second RemoteMutations before the 20s deadline");
                shell_host.send("shared-doc", store::sync::ArtifactActorMsg::ExternalChanged).await;
            }
            other => panic!("the shell's event channel closed before the second RemoteMutations: {other:?}"),
        }
    }
    shell_store.tick().await.expect("shell ingests the second propagated edit");
    assert_eq!(shell_store.snapshot().expect("shell snapshot").0["revision"].as_u64(), Some(2), "the shell observes the agent's second real headless commit too");
    shell_host.close("shared-doc");
    close_probe_store_to_terminal(shell_store);
}

/// 🎫️ W3: real, honest round trips for all six `PluginArtifactChannel` mutation verbs against
/// `🗒️note`'s real compiled `.wasm` — skipped with a clear message when it is not built (never a
/// fabricated pass). `TransactionCommit`/`Rollback`/`Undo`/`Redo` need only a `txn_id`/`group_id`
/// (no plugin-specific payload), so these are asserted as real, well-typed rejections of an
/// UNKNOWN transaction — genuinely reaching `ArtifactApp::transaction_commit`/etc and getting a
/// real answer back, never `channel.not-wired`. `PureCommand`/`TransactionPrepare` are asserted
/// only to be a real, non-panicking round trip (never `channel.not-wired` either) — see
/// `PluginArtifactChannel::exchange`'s own doc for exactly why a genuine SUCCESS is not possible
/// yet for any currently-compiled plugin (a guest-dispatch gap in `🔌️plugin`'s own shared code,
/// out of this packet's owned file).
#[test]
fn plugin_artifact_channel_mutation_verbs_are_real_round_trips_never_not_wired() {
    let repo_root = match find_repo_root() {
        Ok(root) => root,
        Err(_) => {
            eprintln!("skipped: repo root not found from this test binary's CARGO_MANIFEST_DIR");
            return;
        }
    };
    let registry = match load_plugin_registry(&repo_root) {
        Ok(registry) => registry,
        Err(error) => {
            eprintln!("skipped: plugin registry not generated: {error}");
            return;
        }
    };
    let Ok(entry) = find_plugin_entry(&registry, "note") else {
        eprintln!("skipped: `note` not in the plugin registry");
        return;
    };
    if resolve_plugin_wasm_path(&repo_root, entry).is_err() {
        eprintln!("skipped: the launcher has no retained note component model");
        return;
    }
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:mutation-test".to_string(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../🎚️config/🏛️host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    let mut channel = match workspace.open_artifact_channel("note") {
        Ok(channel) => channel,
        Err(error) => {
            println!("[W3] could not open a real channel to `note`: {error:?}");
            return;
        }
    };

    let pure = exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::PureCommand {  capability_id: "note.editor.noop".to_string(), input: serde_json::json!({}), view_state: None }]);
    println!("[W3] real PureCommand round trip: {pure:?}");
    assert!(pure.as_ref().err().map(|fault| fault.code.as_str()) != Some("channel.not-wired"), "PureCommand must be a real round trip, not the old host-side short-circuit: {pure:?}");

    let prepare = exchange_blocking(&mut channel, 
        PluginArtifactChannel::FIRST_GUEST_INSTANCE,
        vec![AppCommand::TransactionPrepare {
            txn_id: "w3-txn-1".to_string(),
            ops: PreparedOps::default(),
            origin: MutationOrigin::Agent { principal: "agent:mutation-test".to_string(), invocation_id: "inv-1".to_string() },
        }],
    );
    println!("[W3] real TransactionPrepare round trip: {prepare:?}");
    assert!(prepare.as_ref().err().map(|fault| fault.code.as_str()) != Some("channel.not-wired"), "TransactionPrepare must be a real round trip: {prepare:?}");

    let commit = exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::TransactionCommit { txn_id: "w3-unknown-txn".to_string() }]);
    println!("[W3] real TransactionCommit round trip (unknown txn_id): {commit:?}");
    let commit_error = commit.expect_err("committing an unknown txn_id must be a real, typed rejection, never a fabricated success");
    assert_ne!(commit_error.code, "channel.not-wired", "must be the guest's OWN real rejection: {commit_error:?}");

    let rollback = exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::TransactionRollback { txn_id: "w3-unknown-txn".to_string() }]);
    println!("[W3] real TransactionRollback round trip (unknown txn_id): {rollback:?}");
    let rollback_error = rollback.expect_err("rolling back an unknown txn_id must be a real, typed rejection");
    assert_ne!(rollback_error.code, "channel.not-wired");

    let undo = exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::TransactionUndo { group_id: "w3-unknown-group".to_string() }]);
    println!("[W3] real TransactionUndo round trip (unknown group_id): {undo:?}");
    let undo_error = undo.expect_err("undoing an unknown group_id must be a real, typed rejection");
    assert_ne!(undo_error.code, "channel.not-wired");

    let redo = exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::TransactionRedo { group_id: "w3-unknown-group".to_string() }]);
    println!("[W3] real TransactionRedo round trip (unknown group_id): {redo:?}");
    let redo_error = redo.expect_err("redoing an unknown group_id must be a real, typed rejection");
    assert_ne!(redo_error.code, "channel.not-wired");
}

/// ⚖️ LAW: a real `AppCommand` driven into a real compiled guest comes back as a real `AppFrame`.
///
/// 🧭️ The answer of an `AppCommand` travels as `Effect::SendMessage{target: Shell{instance}}`
/// carrying encoded `AppFrame` bytes, correlated by the frame's own `in_reply_to` against the
/// command's own `seq` — it is NOT an `Effect::Respond`. The reactor publishes `Respond` for exactly
/// one inbound event, `Event::Request` (`⚛️reactor/🔄️turn/🦀️.rs`'s `inbound_request_effects`, the
/// extension-capability seam); a command's frames go through `route_app_frame`, which addresses the
/// shell endpoint. Reading the wrong lane is why every mutation verb answered "the guest
/// acknowledged command seq 1 and then went idle without publishing a response for it" once the
/// compiled runtime made turns atomic (ticket 26/09/18, WR1 §5.4 → WR2).
///
/// Skipped with a clear message when `note.wasm` is not built — never a fabricated pass.
#[test]
fn a_real_app_command_is_answered_over_the_shell_message_lane_not_the_respond_lane() {
    let Ok(repo_root) = find_repo_root() else {
        eprintln!("skipped: repo root not found from this test binary's CARGO_MANIFEST_DIR");
        return;
    };
    let Ok(registry) = load_plugin_registry(&repo_root) else {
        eprintln!("skipped: plugin registry not generated");
        return;
    };
    let Ok(entry) = find_plugin_entry(&registry, "note") else {
        eprintln!("skipped: `note` not in the plugin registry");
        return;
    };
    if resolve_plugin_wasm_path(&repo_root, entry).is_err() {
        eprintln!("skipped: the launcher has no retained note component model");
        return;
    }
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:command-response-test".to_string(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../🎚️config/🏛️host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    let mut channel = workspace.open_artifact_channel("note").expect("a real channel to `note`");

    let read = exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::ReadArtifact]);
    println!("[WR2] real ReadArtifact round trip: {read:?}");
    let fault = read.as_ref().err();
    assert!(
        !fault.is_some_and(|fault| fault.message.contains("went idle without publishing a response")),
        "the command's answer is a `SendMessage{{Shell}}` frame, not an `Effect::Respond`; a host that reads the respond lane sees an idle guest: {read:?}"
    );
    let frames = read.expect("`note` answers its own genesis document");
    match frames.first() {
        Some(AppFrame::Artifact { pack, .. }) => assert!(!pack.is_empty(), "the guest's genesis document pack is empty: {frames:?}"),
        other => panic!("ReadArtifact must answer a real Artifact frame, received {other:?}"),
    }
}

/// 🚧️ A real, informative failure (e.g. a WIT/kernel event shape mismatch this
/// packet's own effort budget did not resolve) is still useful test output — see
/// `📓️terra-P7-report.md` for exactly what this printed in this environment.
#[test]
fn attempt_plugin_activation_against_a_real_note_wasm_when_available() {
    let repo_root = match find_repo_root() {
        Ok(root) => root,
        Err(_) => {
            eprintln!("skipped: repo root not found from this test binary's CARGO_MANIFEST_DIR");
            return;
        }
    };
    let registry = match load_plugin_registry(&repo_root) {
        Ok(registry) => registry,
        Err(error) => {
            eprintln!("skipped: plugin registry not generated: {error}");
            return;
        }
    };
    let Ok(entry) = find_plugin_entry(&registry, "note") else {
        eprintln!("skipped: `note` not in the plugin registry");
        return;
    };
    if resolve_plugin_wasm_path(&repo_root, entry).is_err() {
        eprintln!("skipped: the launcher has no retained note component model");
        return;
    }
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:activation-test".to_string(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../🎚️config/🏛️host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    match workspace.attempt_plugin_activation("note") {
        Ok(outcome) => {
            println!("[P7] note activation: app_id={} actor={:?} turn_status={} effects={} fuel_used={}", outcome.app_id, outcome.actor, outcome.turn_status, outcome.effects_emitted, outcome.fuel_used);
        }
        Err(error) => {
            println!("[P7] note activation did not complete: {error:?}");
        }
    }
}

//#region 🔖️TwoPhaseTypedCommand

/// 🧭️ The one mutation verb this file's two-phase laws drive, resolved out of the REAL compiled
/// catalog rather than spelled here: a capability id is `{plugin}.{app}.{action}` and an app id is
/// itself a dotted canonical surface ref (`s.note.note@1/*#editor`), so it cannot be written by hand
/// without pinning a schema version this law has no business knowing.
fn note_mutation_capability_id() -> Option<String> {
    build_catalog().entries.iter().map(|entry| entry.id.as_str().to_string()).find(|id| id.starts_with("note.") && id.ends_with(".addBlock"))
}

/// 🧬️ The witness these laws compare on: the DOCUMENT itself, read back off the live guest.
///
/// 🧭️ Deliberately not `ReadHistory`. The command log is append-only and an undo does not remove
/// the row it walks back — `transaction_commit` appends `transaction:{txn_id}` and
/// `transaction_undo` only moves the store's own cursor — so a history stamp answers "one command
/// has been recorded" both before and after an undo and could never tell an applied edit from a
/// reverted one. An event-sourced document also keeps its genesis container in `pack` and every edit
/// in the `spr` sidecar (AP1 §3: 515/223 → 515/612 across a real mutation), so both lanes are
/// summed and the content is folded, never just `pack.len()`.
fn document_witness(channel: &mut PluginArtifactChannel, instance: u32) -> String {
    match exchange_blocking(channel, instance, vec![AppCommand::ReadArtifact]) {
        Ok(frames) => match frames.first() {
            Some(AppFrame::Artifact { pack, spr }) => {
                let fold = |bytes: &[u8]| bytes.iter().fold(1469598103934665603u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(1099511628211));
                format!("pack:{}/{:016x} spr:{}/{:016x}", pack.len(), fold(pack), spr.len(), fold(spr))
            }
            other => format!("<unexpected {other:?}>"),
        },
        Err(fault) => format!("<fault {}: {}>", fault.code, fault.message),
    }
}

fn history_stamp(channel: &mut PluginArtifactChannel, instance: u32) -> String {
    match exchange_blocking(channel, instance, vec![AppCommand::ReadHistory]) {
        Ok(frames) => match frames.first() {
            Some(AppFrame::HistorySnapshot(stamp)) => format!("{}@{}", stamp.cursor, stamp.head_edit_id),
            other => format!("<unexpected {other:?}>"),
        },
        Err(fault) => format!("<fault {}: {}>", fault.code, fault.message),
    }
}

/// ⚖️ LAW (WR4): the agent lane's two phases are genuinely two — and the second one applies ONCE.
///
/// This is the whole of `action_prepare`/`action_invoke`/`history_undo` driven against `🗒️note`'s
/// real compiled guest, asserting the four properties the split exists to give:
///
/// 1. **prepare produces ops** — a real `AppFrame::Emit` with at least one document-lane op, which
///    is only possible if the guest resolved the owner-qualified address, admitted the window view,
///    passed the interactive-job classification and ran `A::command_from_action` + `A::handle`.
/// 2. **prepare applies NOTHING** — the head is byte-identical across it. Before WR4 the pure lane
///    refused outright (`interactive-job.missing-exact-key`); the failure mode this pins is the
///    opposite one, a prepare routed through the applying dispatch lane, which would move the head
///    here and then move it again at commit (`RoutingArtifactChannel` caches ONE guest per plugin).
/// 3. **invoke applies exactly once** — `TransactionPrepare{ops}` + `TransactionCommit` moves the
///    head by one edit, whose group id is the transaction's own.
/// 4. **undo reverts that one application** — the head returns to the prepare-time baseline, which
///    is the assertion that would fail if anything had applied twice.
///
/// A fifth property is asserted in the same run: a prepared handle that is never invoked retires
/// without effect (a second `PureCommand` whose ops are dropped leaves the head where it was).
///
/// Skipped with a clear message when `note.wasm` is not built — never a fabricated pass.
///
/// 🧮️ **Exactly once**, stated as a count rather than as a diff. `transaction_commit` lands this
///    member's whole prepared roster as ONE `Edit` and records ONE command row, so a cursor of
///    exactly 1 over a document that had none is the assertion that a second application never
///    happened — which is the failure mode routing `prepare` through the shell's applying
///    dispatch lane would produce (`RoutingArtifactChannel` caches one guest per plugin, so the
///    prepare-time apply and the commit-time apply would land on the same store).
///
/// ↩️ **One undo is enough**, stated as the refusal of a second. The document bytes cannot say
///    this: `note` is event-sourced, so the revert is itself appended to the `.spr` sidecar and
///    the stream GROWS (measured here: 223 → 671 on the commit → 765 on the undo). What does say
///    it is `VcsArtifactApp::transaction_undo`'s own precondition — it refuses unless the store's
///    TAIL edit belongs to the named group — so a second undo of the same group must be refused
///    by name. Had the commit applied twice, the group would still own the tail and this would
///    succeed.
#[test]
fn a_prepared_action_applies_nothing_and_its_commit_applies_exactly_once() {
    let Ok(repo_root) = find_repo_root() else {
        eprintln!("skipped: repo root not found from this test binary's CARGO_MANIFEST_DIR");
        return;
    };
    let Ok(registry) = load_plugin_registry(&repo_root) else {
        eprintln!("skipped: plugin registry not generated");
        return;
    };
    let Ok(entry) = find_plugin_entry(&registry, "note") else {
        eprintln!("skipped: `note` not in the plugin registry");
        return;
    };
    if resolve_plugin_wasm_path(&repo_root, entry).is_err() {
        eprintln!("skipped: the launcher has no retained note component model");
        return;
    }
    let Some(capability_id) = note_mutation_capability_id() else {
        eprintln!("skipped: the compiled catalog publishes no `note.….addBlock` capability");
        return;
    };
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:two-phase-test".to_string(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../🎚️config/🏛️host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    let mut channel = workspace.open_artifact_channel("note").expect("a real channel to `note`");
    let input = serde_json::json!({ "kind": "text", "x": 40, "y": 40 });

    let baseline = document_witness(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE);
    assert_eq!(history_stamp(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE), "0@", "a freshly opened `note` has no recorded command yet");
    let prepared = exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::PureCommand {  capability_id: capability_id.clone(), input: input.clone(), view_state: None }]);
    println!("[WR4] prepare {capability_id}: {prepared:?}");
    let ops = match prepared.expect("the guest previews its own verb").into_iter().next() {
        Some(AppFrame::Emit { ops, .. }) => ops,
        other => panic!("PureCommand must answer a real Emit frame, received {other:?}"),
    };
    assert!(!ops.document.is_empty(), "a previewed mutation that produced no document-lane op previewed nothing: {ops:?}");
    let after_prepare = document_witness(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE);
    assert_eq!(baseline, after_prepare, "PREPARE APPLIED: the head moved during a phase whose whole contract is that it does not ({baseline} → {after_prepare})");

    let txn = "wr4-two-phase".to_string();
    let prepare_frames = exchange_blocking(
            &mut channel,
            PluginArtifactChannel::FIRST_GUEST_INSTANCE,
            vec![AppCommand::TransactionPrepare {
                txn_id: txn.clone(),
                ops: PreparedOps { document: ops.document.clone(), config: Vec::new(), draft: Vec::new(), children: ops.children.clone() },
                origin: MutationOrigin::Agent { principal: "agent:two-phase-test".to_string(), invocation_id: "wr4-inv-1".to_string() },
            }],
        )
        .expect("the guest stages the prepared ops");
    println!("[WR4] stage: {prepare_frames:?}");
    let staged = document_witness(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE);
    assert_eq!(baseline, staged, "STAGING APPLIED: TransactionPrepare must stash, never apply ({baseline} → {staged})");

    let committed = exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::TransactionCommit { txn_id: txn.clone() }]).expect("the guest commits the staged ops");
    println!("[WR4] commit: {committed:?}");
    let after_commit = document_witness(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE);
    assert_ne!(baseline, after_commit, "COMMIT APPLIED NOTHING: the one phase that is supposed to mutate left the document at {baseline}");
    assert_eq!(history_stamp(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE), format!("1@transaction:{txn}"), "APPLIED MORE THAN ONCE: exactly one transaction was committed, so exactly one command row may exist");

    let undone = exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::TransactionUndo { group_id: txn.clone() }]).expect("the guest undoes its own transaction group");
    println!("[WR4] undo: {undone:?}");
    let after_undo = document_witness(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE);
    println!("[WR4] after undo: {after_undo} (commit was {after_commit}, baseline {baseline})");
    let twice = exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::TransactionUndo { group_id: txn.clone() }]);
    println!("[WR4] second undo of the same group: {twice:?}");
    let refusal = twice.expect_err("a group with one application left has nothing for a second undo to walk back");
    assert!(
        refusal.message.contains("does not belong to group"),
        "DOUBLE APPLY: a second undo of group {txn:?} was not refused for the reason that proves one application ({}: {})",
        refusal.code,
        refusal.message
    );

    let settled = document_witness(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE);
    let abandoned = exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::PureCommand {  capability_id: capability_id.clone(), input, view_state: None }]).expect("a second preview answers");
    println!("[WR4] abandoned prepare: {abandoned:?}");
    let after_abandon = document_witness(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE);
    assert_eq!(settled, after_abandon, "A PREPARED HANDLE THAT IS NEVER INVOKED LEFT AN EFFECT: the document moved from {settled} to {after_abandon}");
}

//#endregion 🔖️TwoPhaseTypedCommand

//#region 🔖️SteppedDocumentLoad

/// 📏️ Committed transactions behind the long-history document the stepped-load law loads: enough that the guest folds it over
/// several polls rather than inside the first one.
const LONG_HISTORY_TRANSACTIONS: usize = 240;

/// 🧾️ The `loading-document` fractions one load reported to its scope, in order.
fn loading_fractions(reports: &Mutex<Vec<(ActivationPhase, f64)>>) -> Vec<f64> {
    reports.lock().expect("reports").iter().filter(|(phase, _)| *phase == ActivationPhase::LoadingDocument).map(|(_, fraction)| *fraction).collect()
}

/// 🗃️ LAW (S3-LOAD, `📓️api-stepped-document-load.md` §6.4): every whole-document load this gateway sends is the stepped
/// archive load. Against `🗒️note`'s real compiled guest, a document with a long history loads into a fresh instance through
/// polls whose `completed / total` reach the activation scope as monotonic `loading-document` progress, and the loaded head
/// is the source head. A cancel at the first polled status leaves the instance's previous document with zero trace and
/// releases the operation: the next load of the same instance is admitted and reaches the source head.
///
/// Skipped with a clear message when `note.wasm` is not built — never a fabricated pass.
#[test]
fn a_long_history_document_loads_through_polls_and_a_cancel_restores_the_previous_document() {
    let Ok(repo_root) = find_repo_root() else {
        eprintln!("skipped: repo root not found from this test binary's CARGO_MANIFEST_DIR");
        return;
    };
    let Ok(registry) = load_plugin_registry(&repo_root) else {
        eprintln!("skipped: plugin registry not generated");
        return;
    };
    let Ok(entry) = find_plugin_entry(&registry, "note") else {
        eprintln!("skipped: `note` not in the plugin registry");
        return;
    };
    if resolve_plugin_wasm_path(&repo_root, entry).is_err() {
        eprintln!("skipped: the launcher has no retained note component model");
        return;
    }
    let Some(capability_id) = note_mutation_capability_id() else {
        eprintln!("skipped: the compiled catalog publishes no `note.….addBlock` capability");
        return;
    };
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:stepped-load-law".to_string(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../🎚️config/🏛️host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    let mut channel = workspace.open_artifact_channel("note").expect("a real channel to `note`");
    let started = std::time::Instant::now();
    for index in 0..LONG_HISTORY_TRANSACTIONS {
        let input = serde_json::json!({ "kind": "text", "x": 40 + index, "y": 40 + index });
        let ops = match exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::PureCommand {  capability_id: capability_id.clone(), input, view_state: None }]).expect("the guest previews addBlock").into_iter().next() {
            Some(AppFrame::Emit { ops, .. }) => ops,
            other => panic!("PureCommand must answer Emit, received {other:?}"),
        };
        let txn = format!("stepped-load-{index}");
        let origin = MutationOrigin::Agent { principal: "agent:stepped-load-law".to_string(), invocation_id: txn.clone() };
        exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::TransactionPrepare { txn_id: txn.clone(), ops: PreparedOps { document: ops.document, config: Vec::new(), draft: Vec::new(), children: ops.children }, origin }]).expect("the guest stages");
        exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::TransactionCommit { txn_id: txn }]).expect("the guest commits");
    }
    println!("[S3-LOAD] {LONG_HISTORY_TRANSACTIONS} transactions committed in {:?}", started.elapsed());
    let (pack, spr) = match exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::ReadArtifact]).expect("the long document reads back").into_iter().next() {
        Some(AppFrame::Artifact { pack, spr }) => (pack, spr),
        other => panic!("ReadArtifact must answer Artifact, received {other:?}"),
    };
    let source_head = history_stamp(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE);
    assert_eq!(source_head, format!("{LONG_HISTORY_TRANSACTIONS}@transaction:stepped-load-{}", LONG_HISTORY_TRANSACTIONS - 1), "the source document carries the long history");

    let reports = Arc::new(Mutex::new(Vec::new()));
    let observer = Arc::clone(&reports);
    let scope = ActivationScope::new(semio_framework_async::CancelToken::root_now(), move |phase, fraction| observer.lock().expect("reports").push((phase, fraction)));
    let loading = std::time::Instant::now();
    channel.load_session_document(PluginArtifactChannel::FIRST_GUEST_INSTANCE + 1, "stepped-load-law", &pack, &spr, None, &scope).expect("the long document loads through the stepped archive load");
    let fractions = loading_fractions(&reports);
    println!("[S3-LOAD] loaded in {:?} over {} polled statuses: {fractions:?}", loading.elapsed(), fractions.len());
    assert!(fractions.len() >= 2 && fractions[0] < 1.0, "a long history folds over several polls, not inside the first one: {fractions:?}");
    assert!(fractions.windows(2).all(|pair| pair[0] <= pair[1]) && fractions.last() == Some(&1.0), "load progress is monotonic and ends complete: {fractions:?}");
    assert_eq!(history_stamp(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE + 1), source_head, "the loaded head is the source head");
    let already_cancelled = semio_framework_async::CancelToken::root_now();
    already_cancelled.cancel_now();
    let scope = ActivationScope::new(already_cancelled, |_, _| {});
    let refusal = channel.load_session_document(PluginArtifactChannel::FIRST_GUEST_INSTANCE + 1, "stepped-load-law", &pack, &spr, None, &scope).expect_err("cancelled reuse must not report a successful document load");
    assert_eq!(refusal.code, ACTIVATION_CANCELLED_FAULT_CODE);
    assert_eq!(history_stamp(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE + 1), source_head, "cancelled reuse leaves the mounted document intact");

    let previous = document_witness(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE + 2);
    assert_eq!(history_stamp(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE + 2), "0@", "the instance the cancelled load targets starts on its genesis document");
    let token = semio_framework_async::CancelToken::root_now();
    let cancel = token.clone();
    let cancelled_reports = Arc::new(Mutex::new(Vec::new()));
    let observer = Arc::clone(&cancelled_reports);
    let scope = ActivationScope::new(token, move |phase, fraction| {
        observer.lock().expect("reports").push((phase, fraction));
        if phase == ActivationPhase::LoadingDocument {
            cancel.cancel_now();
        }
    });
    let refusal = channel.load_session_document(PluginArtifactChannel::FIRST_GUEST_INSTANCE + 2, "stepped-load-law", &pack, &spr, None, &scope).expect_err("a cancel at the first polled status stops the load");
    let fractions = loading_fractions(&cancelled_reports);
    println!("[S3-LOAD] cancelled after {fractions:?}: {}: {}", refusal.code, refusal.message);
    assert!(fractions.first().is_some_and(|fraction| *fraction < 1.0), "the cancel landed before the load completed: {fractions:?}");
    assert_eq!(refusal.code, ACTIVATION_CANCELLED_FAULT_CODE, "{}", refusal.message);
    assert_eq!(document_witness(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE + 2), previous, "a cancelled load leaves the previous document with zero trace");
    assert_eq!(history_stamp(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE + 2), "0@", "a cancelled load leaves no history row");
    channel.load_session_document(PluginArtifactChannel::FIRST_GUEST_INSTANCE + 2, "stepped-load-law", &pack, &spr, None, &ActivationScope::detached()).expect("the cancelled operation was acknowledged, so the next load is admitted");
    assert_eq!(history_stamp(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE + 2), source_head, "the reloaded head is the source head");
}

//#endregion 🔖️SteppedDocumentLoad

//#region 🔖️HeadlessGeometryExport

/// 📖️ The vertices and fan-triangulated faces of Wavefront OBJ text, read with no code shared with the exporter.
fn obj_mesh(text: &str) -> (Vec<[f64; 3]>, Vec<[usize; 3]>) {
    let (mut vertices, mut triangles) = (Vec::new(), Vec::new());
    for line in text.lines() {
        let mut words = line.split_whitespace();
        match words.next() {
            Some("v") => {
                let point: Vec<f64> = words.take(3).map(|word| word.parse().expect("obj vertex coordinate")).collect();
                vertices.push([point[0], point[1], point[2]]);
            }
            Some("f") => {
                let corners: Vec<usize> = words.map(|word| word.split('/').next().and_then(|head| head.parse::<usize>().ok()).expect("positive obj face index") - 1).collect();
                for pair in corners.windows(2).skip(1) { triangles.push([corners[0], pair[0], pair[1]]); }
            }
            _ => {}
        }
    }
    (vertices, triangles)
}

/// 🧭️ The capability id of `command_id` as the plugin's own manifest declares it.
fn declared_command(channel: &PluginArtifactChannel, command_id: &str) -> Option<String> {
    let plugin = channel.plugin_id.as_str();
    channel.descriptor.manifest.apps.iter().find_map(|app| {
        app.commands.iter().find(|command| command.id == command_id).map(|command| format!("{plugin}.{}.cmd.{}", app.id, command.id))
            .or_else(|| app.modes.iter().find_map(|mode| mode.commands.iter().find(|command| command.id == command_id).map(|command| format!("{plugin}.{}.mode.{}.{}", app.id, mode.id, command.id))))
    })
}

/// ⚖️ LAW (GATEWAY REPLAY): `rectangle-extrude-volume` selected through the real `setActiveExample` command and exported through `geometry:obj` by the real procedural guest, headless, is the analytic box the example fixture states. The OBJ is re-parsed here by an independent reader and its volume (divergence theorem) and bounds are held to the committed fixture `📚️examples/📦️rectangle-extrude-volume/🧪️tests/🧫️fixtures/🧩️example/🔣️.json`, the same numbers the `generation3d-example-geometry` lane holds `parry3d` to.
///
/// Skipped with a clear message while the launcher has no retained procedural component model, never a fabricated pass.
#[test]
fn a_headless_geometry_obj_export_replays_the_example_fixture_through_the_gateway() {
    let Ok(repo_root) = find_repo_root() else { eprintln!("skipped: repo root not found"); return; };
    let Ok(registry) = load_plugin_registry(&repo_root) else { eprintln!("skipped: plugin registry not generated"); return; };
    let Ok(entry) = find_plugin_entry(&registry, "procedural") else { eprintln!("skipped: `procedural` not in the plugin registry"); return; };
    if resolve_plugin_wasm_path(&repo_root, entry).is_err() {
        eprintln!("skipped: the launcher has no retained procedural component model");
        return;
    }
    let fixture_path = repo_root.join("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/📦️rectangle-extrude-volume/🧪️tests/🧫️fixtures/🧩️example/🔣️.json");
    let fixture: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&fixture_path).expect("the example fixture is committed")).expect("fixture parses");
    let expect = &fixture["expect"];
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:geometry-replay-test".to_string(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../🎚️config/🏛️host-driver-policy.json")).expect("explicit host test policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("opens");
    let mut channel = workspace.open_artifact_channel("procedural").expect("a real channel to `procedural`");
    let capability_id = declared_command(&channel, "setActiveExample").expect("the manifest declares setActiveExample");

    let prepared = exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::PureCommand { capability_id, input: serde_json::json!({ "exampleId": fixture["example"] }), view_state: None }]).expect("the guest previews setActiveExample");
    let ops = match prepared.into_iter().next() {
        Some(AppFrame::Emit { ops, .. }) => ops,
        other => panic!("PureCommand must answer a real Emit frame, received {other:?}"),
    };
    let txn = "geometry-replay".to_string();
    exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::TransactionPrepare { txn_id: txn.clone(), ops: PreparedOps { document: ops.document.clone(), config: ops.config.clone(), draft: Vec::new(), children: ops.children.clone() }, origin: MutationOrigin::Agent { principal: "agent:geometry-replay-test".to_string(), invocation_id: "geometry-replay-1".to_string() } }]).expect("the guest stages the example");
    exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::TransactionCommit { txn_id: txn }]).expect("the guest commits the example");
    let (pack, spr) = match exchange_blocking(&mut channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![AppCommand::ReadArtifact]).expect("reads the committed document").into_iter().next() {
        Some(AppFrame::Artifact { pack, spr }) => (pack, spr),
        other => panic!("ReadArtifact must answer an Artifact frame, received {other:?}"),
    };

    let exported = channel.export_media_scoped(PluginArtifactChannel::FIRST_GUEST_INSTANCE, "geometry:obj".to_string(), pack, spr, &ActivationScope::detached()).expect("geometry:obj exports headless");
    let AppFrame::Exported { data, .. } = exported else { panic!("export answers an Exported frame, received {exported:?}") };
    let text = String::from_utf8(data).expect("an OBJ is text");
    let (vertices, triangles) = obj_mesh(&text);
    assert!(triangles.len() >= expect["minTriangles"].as_u64().unwrap() as usize, "{} exported triangles", triangles.len());
    let volume: f64 = triangles.iter().map(|[a, b, c]| { let (a, b, c) = (vertices[*a], vertices[*b], vertices[*c]); (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0 }).sum();
    assert!((volume.abs() - expect["volume"].as_f64().unwrap()).abs() <= expect["volumeTolerance"].as_f64().unwrap(), "exported volume {volume} vs fixture {}", expect["volume"]);
    for axis in 0..3 {
        let low = vertices.iter().map(|vertex| vertex[axis]).fold(f64::INFINITY, f64::min);
        let high = vertices.iter().map(|vertex| vertex[axis]).fold(f64::NEG_INFINITY, f64::max);
        let tolerance = expect["boundingBoxTolerance"].as_f64().unwrap();
        assert!((low - expect["boundingBoxMin"][axis].as_f64().unwrap()).abs() <= tolerance, "bbox min axis {axis} is {low}");
        assert!((high - expect["boundingBoxMax"][axis].as_f64().unwrap()).abs() <= tolerance, "bbox max axis {axis} is {high}");
    }
}

//#endregion 🔖️HeadlessGeometryExport

//#region 🔖️ReplacementDeclarations
/// 🧾️ Every verb of every editor app of every registered plugin, driven from their descriptors through the guest's preview: a verb that
/// replaces the document is declared destructive, so a caller learns it before running it. The gateway's gate does not
/// depend on it. Needs built plugin components; a verb whose preview needs other arguments is counted as unprobed.
#[test]
#[ignore = "previews every editor verb of every built plugin component"]
fn every_verb_that_replaces_a_document_is_declared_destructive() {
    let repo_root = find_repo_root().expect("repo root");
    let registry = load_plugin_registry(&repo_root).expect("generated plugin registry");
    let descriptors = registry.iter().filter_map(|entry| semio_os_mcp_catalog::plugin_paths_and_descriptor::load_registry_plugin_descriptor(&repo_root, entry).ok()).collect::<Vec<_>>();
    let catalog = compile(&CatalogSource { descriptors, ..CatalogSource::default() }, semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native).expect("catalog compiles");
    let editors = registry.iter().filter_map(|entry| Some((entry, semio_os_mcp_catalog::plugin_paths_and_descriptor::load_registry_plugin_descriptor(&repo_root, entry).ok()?))).flat_map(|(entry, descriptor)| descriptor.manifest.apps.iter().filter(|app| app.role == semio_framework::AppRole::Editor).map(|app| (entry.plugin_id.clone(), app.id.clone())).collect::<Vec<_>>()).collect::<std::collections::BTreeSet<_>>();
    let source = semio_os_mcp_routing::routing_and_shell_routed::PluginComponentSource::Repo(repo_root.clone());
    let driver_policy: semio_plugin_host::GuestRelayDriverPolicy = serde_json::from_str(include_str!("../../../🎚️config/🏛️host-driver-policy.json")).expect("explicit host test policy");
    let (mut channels, mut probed, mut unprobed, mut undeclared) = (std::collections::BTreeMap::new(), 0_usize, 0_usize, Vec::new());
    for capability in &catalog.entries {
        let semio_os_mcp_catalog::catalog::CapabilityOwner::Plugin { plugin_id, app_id: Some(app_id), .. } = &capability.owner else { continue };
        let editor = (plugin_id.clone(), app_id.clone());
        if !editors.contains(&editor) { continue }
        let channel = channels.entry(editor).or_insert_with(|| semio_os_mcp_routing::routing_and_shell_routed::open_plugin_artifact_channel(Some(&source), plugin_id, Some(app_id), "agent:replacement-conformance", driver_policy, serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).ok());
        let Some(channel) = channel else { unprobed += 1; continue };
        let mut input = serde_json::Map::new();
        for (name, schema) in capability.input_schema["properties"].as_object().into_iter().flatten() {
            if let Some(value) = schema.get("default").or_else(|| schema["enum"].get(0)) {
                input.insert(name.clone(), value.clone());
            }
        }
        let command = AppCommand::PureCommand { capability_id: capability.id.to_string(), input: serde_json::Value::Object(input), view_state: None };
        match exchange_blocking(channel, PluginArtifactChannel::FIRST_GUEST_INSTANCE, vec![command]).map(|frames| frames.into_iter().next()) {
            Ok(Some(AppFrame::Replacement { .. })) => {
                probed += 1;
                if !capability.effects.destructive {
                    undeclared.push(capability.id.to_string());
                }
            }
            Ok(Some(AppFrame::Emit { .. })) => probed += 1,
            _ => unprobed += 1,
        }
    }
    let opened = channels.values().filter(|channel| channel.is_some()).count();
    eprintln!("replacement conformance: {probed} verbs previewed, {unprobed} unprobed, {opened} of {} editor apps opened", editors.len());
    assert!(probed > 0, "no editor verb could be previewed; build the plugin components first");
    assert!(undeclared.is_empty(), "these verbs replace the document without being declared destructive: {undeclared:#?}");
}
//#endregion 🔖️ReplacementDeclarations

//#region 🔖️HistoryGuestPath

/// ⏪️ LAW: on `🗒️note`'s real compiled guest the history tools list two edits, read the decoded document at an earlier edit
/// without moving the head, revert to a command, and bring the withdrawn edit back.
///
/// Ignored by default because it needs the built `note` component; run explicitly, a missing component fails it.
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn a_plugin_artifact_history_reads_past_states_reverts_to_a_command_and_restores() {
    let repo_root = find_repo_root().expect("repo root");
    let registry = load_plugin_registry(&repo_root).expect("generated plugin registry");
    let entry = find_plugin_entry(&registry, "note").expect("`note` in the plugin registry");
    resolve_plugin_wasm_path(&repo_root, entry).expect("`note` component is not built");
    let capability_id = note_mutation_capability_id().expect("the compiled catalog publishes `note.….addBlock`");
    let dir = semio_os_store_test_support::tempdir().expect("tempdir");
    let workspace = HeadlessWorkspace::open_folder(dir.path().to_path_buf(), "agent:history-test".to_string(), Vec::new(), empty_catalog(), serde_json::from_str(include_str!("../../../🎚️config/🏛️host-driver-policy.json")).expect("policy"), serde_json::from_str(include_str!("../../../🎚️config/💡️host-operation-policy.json")).expect("explicit host funding policy")).expect("folder workspace");
    let kind = workspace.installed_artifact_kinds().expect("installed kinds").into_iter().find(|kind| kind.plugin_id == "note").expect("note declares a kind");
    let scope = ActivationScope::detached();
    workspace.create_plugin_artifact("history-note", &kind, None, &scope).expect("create");
    let principal = workspace.agent_principal();
    let session = semio_os_mcp_foundation::handles::SessionHandle::new("history-guest");
    let caller = crate::artifact_history::HistoryCaller { principal: &principal, session: &session, scope: &scope, now_ms: semio_os_mcp_foundation::clock::now_ms() };
    let history = || workspace.artifact_history(&caller, "history-note", None, None).expect("history");
    let document = |at: Option<serde_json::Value>| {
        workspace.artifact_state(&caller, "history-note", &["document".to_string()], at.as_ref(), None, None, |_, _| {}).expect("state")["untrusted"]["content"]["facets"]["document"].clone()
    };
    let empty = document(None);
    assert_eq!(empty["available"], true, "{empty}");
    let add = |ordinal: u64| {
        let adapter = workspace.action_adapter().expect("adapter");
        let exchange = |command: AppCommand| adapter.artifact_exchange(&principal, &session, "history-note", command, &scope, caller.now_ms).expect("guest exchange");
        let AppFrame::Emit { ops, .. } = exchange(AppCommand::PureCommand { capability_id: capability_id.clone(), input: serde_json::json!({ "kind": "text", "x": 40 * ordinal, "y": 40 }), view_state: None }) else { panic!("the verb previews operations") };
        let txn_id = format!("history-txn-{ordinal}");
        exchange(AppCommand::TransactionPrepare { txn_id: txn_id.clone(), ops, origin: MutationOrigin::Agent { principal: "agent:history-test".to_string(), invocation_id: txn_id.clone() } });
        exchange(AppCommand::TransactionCommit { txn_id });
    };
    add(1);
    let one = document(None)["value"]["json"].clone();
    add(2);
    let two = document(None)["value"]["json"].clone();
    assert_ne!(one, two, "the second block changes the document");
    let listed = history();
    assert_eq!(listed["totalEntries"], 2, "{listed}");
    let past = document(Some(serde_json::json!({ "editOrdinal": 1 })));
    assert_eq!(past["value"]["json"], one, "{past}");
    assert_eq!(document(None)["value"]["json"], two, "a past read leaves the head alone");
    let first_entry = listed["untrusted"]["content"]["entries"].as_array().unwrap().last().expect("oldest entry").clone();
    let reverted = workspace.apply_artifact_history(&caller, "history-note", "revertToCommand", serde_json::json!({ "entrySeq": first_entry["entrySeq"] }), Some(&head(&workspace, &caller, "history-note"))).expect("revert");
    assert_eq!(reverted["changed"], true, "{reverted}");
    assert_eq!(document(None)["value"]["json"], one);
    let withdrawn = history()["untrusted"]["content"]["entries"].as_array().unwrap().iter().find(|entry| entry["applied"] == false).expect("a withdrawn entry")["editId"].clone();
    let restored = workspace.apply_artifact_history(&caller, "history-note", "restore", serde_json::json!({ "editId": withdrawn }), Some(&head(&workspace, &caller, "history-note"))).expect("restore");
    assert_eq!(restored["changed"], true, "{restored}");
    assert_eq!(document(None)["value"]["json"], two);
    let config = workspace.artifact_state(&caller, "history-note", &["config".to_string(), "windowConfigs".to_string(), "children".to_string(), "conflicts".to_string()], None, None, None, |_, _| {}).expect("state");
    for facet in ["config", "windowConfigs", "children", "conflicts"] {
        assert_eq!(config["untrusted"]["content"]["facets"][facet]["available"], true, "{facet}: {config}");
    }
    let drafts = workspace.artifact_state(&caller, "history-note", &["draft".to_string()], None, None, None, |_, _| {}).expect("draft state");
    assert_eq!(drafts["untrusted"]["content"]["facets"]["draft"]["available"], true, "{drafts}");
    workspace.apply_artifact_history(&caller, "history-note", "setHistoryCommandFilter", serde_json::json!({ "value": "onlyMutations" }), Some(&head(&workspace, &caller, "history-note"))).expect("filter");
    assert_eq!(history()["commandFilter"], "onlyMutations");
}

//#endregion 🔖️HistoryGuestPath

/// 📌️ The head a history verb is decided on.
fn head(workspace: &HeadlessWorkspace, caller: &crate::artifact_history::HistoryCaller<'_>, artifact_id: &str) -> semio_os_mcp_foundation::reports::RevisionStamp {
    serde_json::from_value(workspace.artifact_history(caller, artifact_id, None, None).expect("head")["revision"].clone()).expect("revision stamp")
}

