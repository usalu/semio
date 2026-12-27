//! 🫥️ Referenced operation payloads over the real hub: refused until stored as named, kept as references across a
//! restart, and checked in byte for byte like the inline edits; only the space they were uploaded to reads them, a
//! spectator commits nothing and a payload damaged on disk fails the check-in. The `blake3` crate is the third-party
//! address oracle.

use super::*;
use directory::os_directory::DocumentCheckInPhaseV1;
use futures::{SinkExt as _, StreamExt as _};
use protocol::payload_reference::{REFERENCED_PAYLOAD_SCHEMA_PREFIX, REFERENCED_PAYLOAD_BYTES};
use protocol::{AckStage, ApplyOutcome, ClientFrame, Lane, ServerFrame};
use semio_hub_directory_sqlite::SqliteDirectory;
use semio_hub_route_testkit::{client_binary, document_socket_request, install_document_open_catalog_for_test, issue_and_exchange_document_open_plan_for_test, next_server_frame_at, run_socket_test, spawn_restartable_server, stop_recovery_server, test_state_with_directory};
use tokio_tungstenite::connect_async;

/// 🔗️ `envelope` with both payloads replaced by references, and the bytes its sender must store.
fn referenced(envelope: &MutationEnvelope) -> (MutationEnvelope, Vec<Vec<u8>>) {
    let mut row = envelope.clone();
    let mut blobs = Vec::new();
    for (schema, payload) in [(&mut row.diff.schema, &mut row.diff.payload), (&mut row.inverse.schema, &mut row.inverse.payload)] {
        let mut reference = blake3::hash(payload).as_bytes().to_vec();
        reference.extend_from_slice(&(payload.len() as u64).to_le_bytes());
        assert_eq!(reference.len(), REFERENCED_PAYLOAD_BYTES);
        schema.0 = format!("{REFERENCED_PAYLOAD_SCHEMA_PREFIX}{}", schema.0);
        blobs.push(std::mem::replace(payload, reference));
    }
    (row, blobs)
}

async fn store(addr: SocketAddr, space_id: &str, token: &str, bytes: &[u8], address: &str) -> u16 {
    let authorization = format!("Bearer {token}");
    raw_http_request(addr, "PUT", &format!("/spaces/{space_id}/blobs/{address}"), &[("Authorization", authorization.as_str()), ("Content-Type", "application/octet-stream")], bytes).await.status
}

async fn download(addr: SocketAddr, space_id: &str, token: &str, address: &str) -> u16 {
    let authorization = format!("Bearer {token}");
    raw_http_request(addr, "GET", &format!("/spaces/{space_id}/blobs/{address}"), &[("Authorization", authorization.as_str())], &[]).await.status
}

/// 🤝️ A document socket past its hello, as the actor of its own open plan.
macro_rules! join {
    ($addr:expr, $space:expr, $document:expr, $surface:expr, $token:expr, $hello:expr) => {{
        let url = format!("ws://{}/scopes/{}%2F{}/document/ws?surface={}", $addr, $space, $document, $surface);
        let (mut socket, _) = connect_async(document_socket_request(&url, $token)).await.expect("document socket");
        socket.send(client_binary($hello, Lane::Command).await).await.expect("hello");
        while !matches!(next_server_frame_at(&mut socket, "session").await, ServerFrame::Session { .. }) {}
        socket
    }};
}

async fn submit<S>(socket: &mut S, batch: u64, envelopes: Vec<MutationEnvelope>) -> (ApplyOutcome, Vec<u8>)
where
    S: futures::Sink<tokio_tungstenite::tungstenite::Message> + futures::Stream<Item = Result<tokio_tungstenite::tungstenite::Message, tokio_tungstenite::tungstenite::Error>> + Unpin,
    <S as futures::Sink<tokio_tungstenite::tungstenite::Message>>::Error: std::fmt::Debug,
{
    socket.send(client_binary(&ClientFrame::Commands { batch_id: batch, envelopes }, Lane::Command).await).await.expect("submit");
    loop {
        if let ServerFrame::Ack { batch_id, mut stages, .. } = next_server_frame_at(socket, "referenced batch ack").await {
            assert_eq!(batch_id, batch);
            let Some(AckStage::Applied { outcome }) = stages.pop() else { panic!("batch {batch} has no applied stage") };
            let messages = match outcome.as_ref() {
                ApplyOutcome::Rejected { messages, .. } => messages.clone(),
                _ => Vec::new(),
            };
            return (*outcome, messages);
        }
    }
}

fn assert_refused(answer: (ApplyOutcome, Vec<u8>), expected: &serde_json::Value, warning: bool) {
    let (code, reason) = (expected["code"].as_str().expect("code"), expected["reason"].as_str().expect("reason"));
    let message = if warning { protocol::MutationMessage::warning(code, reason) } else { protocol::MutationMessage::error(code, reason) };
    assert!(matches!(&answer.0, ApplyOutcome::Rejected { reason: given, .. } if given == reason), "{:?}", answer.0);
    assert_eq!(answer.1, semio_hub_route_models::document_socket::encode_messages(&[message]));
}

#[test]
fn referenced_payloads_survive_a_restart_and_check_in_like_the_inline_edits() {
    run_socket_test(|| async {
        let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🫥️referenced-payload/🔣️.json")).expect("referenced payload law");
        let dir = tempdir("referenced-payload");
        std::fs::create_dir_all(&dir).expect("law directory");
        let path = dir.join("directory.sqlite");
        let directory = SqliteDirectory::connect(path.to_str().expect("path")).await.expect("file directory");
        let mut fixture = check_in_fixture_on("referenced", test_state_with_directory(dir.join("db"), directory, 1024, 256).await).await;
        let descriptor = fixture.state.directory.get_document_descriptor(&fixture.scope).await.expect("descriptor read").expect("descriptor");
        install_document_open_catalog_for_test(&mut fixture.state, &descriptor);
        let ids: Vec<&str> = law["mapPositions"].as_array().expect("positions").iter().map(|id| id.as_str().expect("id")).collect();
        let mut ledger = check_in_map_edits(&fixture, &ids).await;
        let (space_id, document_id) = (fixture.scope.space_id.clone(), fixture.scope.document_id.clone());
        let (plan, grant) = issue_and_exchange_document_open_plan_for_test(&fixture.state, &fixture.author.token, &fixture.scope, "client:referenced").await;
        for row in &mut ledger {
            row.actor = protocol::ActorId(grant.actor_id.clone());
        }
        let mut hash = [0_u8; 32];
        for (index, byte) in hash.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&descriptor.pack_schema_hash[index * 2..index * 2 + 2], 16).expect("schema hash");
        }
        let chosen: Vec<usize> = law["referencedEdits"].as_array().expect("edits").iter().map(|index| index.as_u64().expect("index") as usize).collect();
        let mut blobs = Vec::new();
        let sent: Vec<MutationEnvelope> = ledger
            .iter()
            .enumerate()
            .map(|(index, envelope)| {
                let mut row = envelope.clone();
                if chosen.contains(&index) {
                    let (next, stored) = referenced(envelope);
                    row = next;
                    blobs.extend(stored);
                }
                row.document_id = WireArtifactId(document_id.clone());
                row
            })
            .collect();

        let (addr, shutdown, server) = spawn_restartable_server(fixture.state.clone()).await;
        let hello = ClientFrame::SocketHelloV1 { wire_version: 1, protocol_version: 1, schema: descriptor.artifact_schema.clone(), pack_schema_hash: hash, resume_token: None, frontier: None };
        let mut socket = join!(addr, space_id, document_id, plan.surface.surface_id, &fixture.author.token, &hello);

        assert_refused(submit(&mut socket, 1, sent.clone()).await, &law["refusals"]["missing"], true);
        for bytes in &blobs {
            let address = blake3::hash(bytes).to_hex().to_string();
            assert_eq!(store(addr, &space_id, &fixture.spectator.token, bytes, &address).await, law["statuses"]["forbidden"], "a spectator stores nothing");
            assert_eq!(store(addr, &space_id, "not-a-session", bytes, &address).await, law["statuses"]["signedOut"], "without a session the upload asks for a sign-in");
            assert_ne!(store(addr, &space_id, &fixture.author.token, b"tampered", &address).await, 200, "other bytes are refused at this address");
        }
        assert_refused(submit(&mut socket, 2, sent.clone()).await, &law["refusals"]["missing"], true);
        let elsewhere = create_space_for_test(&fixture.state, &fixture.author.user_id, "Elsewhere", os_directory::DirectorySpaceKind::Studio, DirectorySpaceVisibility::Private).await;
        upsert_member_for_test(&fixture.state, &elsewhere, "check-in-referenced-author@example.test", DirectorySpaceRole::Author).await;
        for bytes in &blobs {
            let address = blake3::hash(bytes).to_hex().to_string();
            assert_eq!(store(addr, &elsewhere, &fixture.author.token, bytes, &address).await, 200);
            assert_eq!(download(addr, &elsewhere, &fixture.author.token, &address).await, 200);
            assert_eq!(download(addr, &space_id, &fixture.author.token, &address).await, law["statuses"]["notHeld"], "another space's upload is not readable here");
        }
        assert_refused(submit(&mut socket, 5, sent.clone()).await, &law["refusals"]["missing"], true);
        for bytes in &blobs {
            let address = blake3::hash(bytes).to_hex().to_string();
            assert_eq!(store(addr, &space_id, &fixture.author.token, bytes, &address).await, 200);
            assert_eq!(download(addr, &space_id, &fixture.author.token, &address).await, 200);
        }
        let stranger = issue_test_session(&fixture.state, "check-in-referenced-stranger@example.test").await;
        let held = blake3::hash(&blobs[0]).to_hex().to_string();
        assert_eq!(download(addr, &space_id, &stranger.token, &held).await, law["statuses"]["forbidden"], "a signed-in stranger reads nothing");
        assert_eq!(download(addr, &space_id, "not-a-session", &held).await, law["statuses"]["signedOut"]);
        assert_eq!(download(addr, &space_id, &fixture.spectator.token, &held).await, 200, "a spectator reads what the space holds");
        let (spectator_plan, spectator_grant) = issue_and_exchange_document_open_plan_for_test(&fixture.state, &fixture.spectator.token, &fixture.scope, "client:referenced-spectator").await;
        let mut spectator_socket = join!(addr, space_id, document_id, spectator_plan.surface.surface_id, &fixture.spectator.token, &hello);
        let spectated: Vec<MutationEnvelope> = sent.iter().cloned().map(|mut row| {
            row.actor = protocol::ActorId(spectator_grant.actor_id.clone());
            row
        }).collect();
        let refused = submit(&mut spectator_socket, 6, spectated).await.0;
        assert!(matches!(refused, ApplyOutcome::Rejected { .. }), "a spectator commits nothing: {refused:?}");
        spectator_socket.close(None).await.expect("spectator close");
        drop(spectator_socket);
        let mut lying = sent.clone();
        lying[chosen[0]].diff.payload[32] ^= 1;
        assert_refused(submit(&mut socket, 3, lying).await, &law["refusals"]["invalid"], false);
        assert_eq!(fixture.handle.frontier().await.expect("frontier").commit_seq, 0, "a refused batch commits nothing");
        let accepted = submit(&mut socket, 4, sent.clone()).await;
        assert!(matches!(accepted.0, ApplyOutcome::Accepted), "{:?}", accepted.0);
        socket.close(None).await.expect("close");
        drop(socket);

        let CheckInFixture { state, author, spectator, scope, handle, genesis, pack, spr, _profile } = fixture;
        let (authority, catalog) = (state.catalog_generation().artifact_authority.clone(), state.catalog_generation().verified_catalog.clone());
        drop(handle);
        stop_recovery_server(state, shutdown, server).await;
        let directory = SqliteDirectory::connect(path.to_str().expect("path")).await.expect("reopened directory");
        let mut state = test_state_with_directory(dir.join("db"), directory, 1024, 256).await;
        state.update_fixture_catalog(|generation, _| generation.artifact_authority = authority);
        state.update_fixture_catalog(|generation, _| generation.openable_catalog = catalog.clone());
        state.update_fixture_catalog(|generation, _| generation.verified_catalog = catalog);
        let handle = state.ensure_document(&db_artifact_id(&scope)).await.expect("reopened document");
        let snapshot = handle.checkpoint_publication_snapshot().await.expect("snapshot");
        let head = directory::os_directory::io::binary::artifact_hash::encode_edited_artifact_frontier_v1(&ledger_artifact_frontier(&scope, &snapshot).expect("head")).expect("wire head");
        let fixture = CheckInFixture { state, author, spectator, scope, handle, genesis, pack, spr, _profile };
        let addr = spawn_server(fixture.state.clone()).await;
        let address = blake3::hash(&blobs[0]).to_hex().to_string();
        let stored = dir.join("db").join("payload").join(&address[..2]).join(format!("{address}.bin"));
        assert_eq!(std::fs::read(&stored).expect("stored payload"), blobs[0]);
        let mut damaged = blobs[0].clone();
        damaged[0] ^= 1;
        std::fs::write(&stored, &damaged).expect("damage the stored payload");
        let (code, status) = check_in_until_terminal(addr, &fixture, &fixture.author.token, "44444444444444444444444444444444", &head).await;
        let status = status.unwrap_or_else(|| panic!("check-in refused with {code}"));
        assert_eq!(status.phase, DocumentCheckInPhaseV1::Failed, "a damaged payload is detected: {status:?}");
        std::fs::write(&stored, &blobs[0]).expect("repair the stored payload");
        let (code, status) = check_in_until_terminal(addr, &fixture, &fixture.author.token, "33333333333333333333333333333333", &head).await;
        let status = status.unwrap_or_else(|| panic!("check-in refused with {code}"));
        assert_eq!(status.phase, DocumentCheckInPhaseV1::Ready, "check-in ended {status:?}");
        let cold = check_in_cold_pair(addr, &fixture).await;
        assert_eq!((cold.pair().pack.clone(), cold.pair().spr.clone()), check_in_replica_pair(&fixture, &ledger).await, "the referenced ledger checks in like the inline one");
    });
}
