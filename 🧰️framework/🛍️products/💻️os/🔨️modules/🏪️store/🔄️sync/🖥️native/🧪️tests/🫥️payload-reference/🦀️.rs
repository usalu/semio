//! 🫥️ Laws of referenced payloads on the native client: a batch over the hub's log cut is submitted only after its payload
//! blobs are stored, a referenced frame and every later one are applied only after their blobs are verified, and a transfer
//! can be paused and resumed. Rows from the neutral payload-reference fixture; `blake3` checks every address.

use futures::StreamExt;
use semio_os_spr::{OpBinary, decode_client_frame, payload_reference::reference_payloads, ActorId, ArtifactId, ClientFrame, MutationEnvelope, MutationId, RuntimeFrontierSummary, ServerFrame};
use semio_os_store_backbone::{BackboneMessage, ChannelBackbone};
use semio_os_store_sync::{artifact_mailbox_pair, ArtifactActorConfig, ArtifactEvent};
use semio_os_store_sync_native::native_actor::ArtifactActor;
use std::collections::HashMap;
use std::io::{BufRead, Read, Write};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;
use tokio::sync::broadcast;
use tokio_tungstenite::tungstenite::Message;

const DOCUMENT: &str = "payload-document";
const LARGE: usize = 300_000;

type Blobs = Arc<Mutex<HashMap<String, Vec<u8>>>>;

fn content(length: usize) -> Vec<u8> {
    (0..length).map(|index| ((index * 31 + 7) % 251) as u8).collect()
}

fn address(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

fn fixture_address(length: usize) -> String {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🫥️payload-reference/🧫️fixtures/🔣️.json")).unwrap();
    fixture["rows"].as_array().unwrap().iter().find(|row| row["length"] == length).unwrap()["hash"].as_str().unwrap().to_owned()
}

fn envelope(id: &str, diff: Vec<u8>, inverse: Vec<u8>) -> MutationEnvelope {
    let payload = |bytes: &[u8]| semio_framework_value::paged::PagedBytes::try_from_slice(bytes).unwrap();
    MutationEnvelope {
        mutation_id: MutationId(id.into()),
        document_id: ArtifactId(DOCUMENT.into()),
        actor: ActorId("actor-remote".into()),
        dependencies: Vec::new(),
        observed: None,
        target: Vec::new(),
        diff: semio_os_spr::ArtifactDiff { schema: semio_os_spr::SchemaId("demo/v1".into()), payload: payload(&diff) },
        inverse: semio_os_spr::InverseMutation { schema: semio_os_spr::SchemaId("demo/v1".into()), payload: payload(&inverse) },
        timestamp: semio_os_spr::HybridLogicalTimestamp { actor: 3, physical_ms: 1, logical: 1 },
        transaction: None,
        verb: None,
        line: None,
        references: None,
    }
}

fn serve_blobs(blobs: Blobs) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut reader = std::io::BufReader::new(stream.unwrap());
            let mut request = String::new();
            reader.read_line(&mut request).unwrap();
            let mut words = request.split_whitespace();
            let (method, path) = (words.next().unwrap().to_owned(), words.next().unwrap().to_owned());
            let hash = path.strip_prefix("/spaces/space-a/blobs/").unwrap().to_owned();
            let mut length = 0usize;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line.trim().is_empty() {
                    break;
                }
                if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = value.trim().parse().unwrap();
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let (status, answer) = match method.as_str() {
                "PUT" => {
                    blobs.lock().unwrap().insert(hash, body);
                    ("200 OK", Vec::new())
                }
                _ => match blobs.lock().unwrap().get(&hash) {
                    Some(bytes) => ("200 OK", bytes.clone()),
                    None => ("404 Not Found", Vec::new()),
                },
            };
            let mut stream = reader.into_inner();
            let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", answer.len());
            if method != "HEAD" {
                let _ = stream.write_all(&answer);
            }
        }
    });
    origin
}

type Submitted = Arc<Mutex<Vec<(Vec<MutationEnvelope>, usize)>>>;

async fn serve_socket(blobs: Blobs) -> (String, Submitted) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let submitted = Submitted::default();
    let seen = submitted.clone();
    tokio::spawn(async move {
        let mut socket = tokio_tungstenite::accept_async(listener.accept().await.unwrap().0).await.unwrap();
        while let Some(Ok(message)) = socket.next().await {
            if let Message::Binary(bytes) = message {
                if let Ok((_, ClientFrame::Commands { envelopes, .. })) = decode_client_frame(&bytes).await {
                    let stored = blobs.lock().unwrap().len();
                    seen.lock().unwrap().push((envelopes, stored));
                }
            }
        }
    });
    (url, submitted)
}

async fn actor(origin: &str) -> (ArtifactActor, ChannelBackbone, broadcast::Receiver<ArtifactEvent>) {
    let (store, remote) = ChannelBackbone::pair(DOCUMENT).await;
    let (_, receiver) = artifact_mailbox_pair();
    let (events, observed) = broadcast::channel(256);
    let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::InteractiveNative, 2)));
    let actor_identity_grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
    let config = ArtifactActorConfig { actor_identity_grant, document_id: DOCUMENT.into(), schema: "fixture/v1".into(), bindings: vec![semio_os_store_sync::PersistenceBinding::Hub { base_url: origin.into(), space_id: "space-a".into(), surface: None }], watch_external: false, actor: "local".into() };
    let credential = semio_os_directory_client::LocalHubCredential::test(origin, &format!("session.v1.{}.{}", "a".repeat(32), "b".repeat(64)));
    let actor = ArtifactActor::new(pool, config, remote, receiver, events, Arc::new(RwLock::new(Some(Arc::new(credential)))), Arc::new(RwLock::new(None)), None, semio_framework_async::CancelToken::root_now()).await;
    (actor, store, observed)
}

async fn drive_until(actor: &mut ArtifactActor, mut done: impl FnMut(&mut ArtifactActor) -> bool) {
    for _ in 0..2_000 {
        actor.advance_blobs().await;
        if done(actor) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("the transfer did not settle");
}

fn delivered(events: &mut broadcast::Receiver<ArtifactEvent>) -> Vec<(String, Vec<u8>, Vec<u8>)> {
    let mut rows = Vec::new();
    while let Ok(event) = events.try_recv() {
        if let ArtifactEvent::DocumentBackbone { message } = event {
            if let Ok(BackboneMessage::Mutations { envelopes }) = BackboneMessage::decode_op(&message) {
                for envelope in semio_os_spr::decode_envelopes(&envelopes).unwrap() {
                    rows.push((envelope.mutation_id.0, envelope.diff.payload.to_vec_owner(), envelope.inverse.payload.to_vec_owner()));
                }
            }
        }
    }
    rows
}

fn commands(envelope: MutationEnvelope, ordinal: u64) -> ServerFrame {
    ServerFrame::Commands { envelopes: vec![envelope], origin: ActorId("actor-remote".into()), frontier: RuntimeFrontierSummary { document_id: ArtifactId(DOCUMENT.into()), head_edit_ordinal: ordinal, head_edit_id: format!("edit-{ordinal}"), last_commit_seq: ordinal, chain_hash: [ordinal as u8; 32] } }
}

/// ⬆️ LAW: the payload blobs are stored before the batch is submitted, under their BLAKE3, the batch carries their
/// references, a later edit does not overtake it, and a paused upload sends nothing until resumed.
#[tokio::test]
async fn a_large_batch_is_submitted_after_its_blobs_are_stored() {
    let blobs = Blobs::default();
    let origin = serve_blobs(blobs.clone());
    let (socket, submitted) = serve_socket(blobs.clone()).await;
    let (mut actor, _store, _events) = actor(&origin).await;
    actor.connect_test_socket(&socket, "actor-local").await;
    actor.inject_hub_frame(ServerFrame::Session { actor: "actor-local".into(), color: 1 }).await;
    actor.set_blob_upload_paused(true).await;
    actor.relay_test_envelope(envelope("edit-large", content(LARGE), content(65_537))).await;
    actor.relay_test_envelope(envelope("edit-later", vec![1], vec![2])).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(blobs.lock().unwrap().is_empty() && submitted.lock().unwrap().is_empty());
    assert_eq!(actor.status().blob_upload.map(|upload| upload.paused), Some(true));
    actor.set_blob_upload_paused(false).await;
    drive_until(&mut actor, |_| !submitted.lock().unwrap().is_empty()).await;
    let batches = submitted.lock().unwrap().clone();
    assert_eq!(batches.len(), 1);
    let (envelopes, stored) = &batches[0];
    assert_eq!(*stored, 2, "both blobs are stored before the batch arrives");
    assert_eq!(envelopes.iter().map(|envelope| envelope.mutation_id.0.as_str()).collect::<Vec<_>>(), ["edit-large", "edit-later"]);
    assert_eq!(envelopes[0].diff.schema.0, "blob-ref/v1:demo/v1");
    let stored = blobs.lock().unwrap();
    assert_eq!(stored.get(&address(&content(LARGE))), Some(&content(LARGE)));
    assert_eq!(address(&content(65_537)), fixture_address(65_537));
    assert_eq!(stored.get(&fixture_address(65_537)), Some(&content(65_537)));
    assert_eq!(actor.status().blob_upload, None);
}

/// ⬇️ LAW: a referenced frame and every later frame wait; an absent or damaged blob delivers nothing and is reported; once
/// repaired and resumed, both edits arrive once, in order, with their original payloads.
#[tokio::test]
async fn referenced_frames_are_applied_in_order_after_their_blobs_are_verified() {
    let blobs = Blobs::default();
    let origin = serve_blobs(blobs.clone());
    let (mut actor, _store, mut events) = actor(&origin).await;
    let mut large = [envelope("edit-large", content(LARGE), vec![9])];
    let referenced = reference_payloads(&mut large);
    assert_eq!(referenced.len(), 1);
    let hash = referenced[0].0.address();
    assert_eq!(hash, address(&content(LARGE)));
    let [large] = large;
    actor.inject_hub_frame(commands(large, 1)).await;
    actor.inject_hub_frame(commands(envelope("edit-later", vec![1], vec![2]), 2)).await;
    for damaged in [None, Some(content(LARGE - 1))] {
        if let Some(bytes) = damaged {
            blobs.lock().unwrap().insert(hash.clone(), bytes);
            actor.set_blob_upload_paused(false).await;
        }
        drive_until(&mut actor, |actor| actor.status().blob_download.is_some_and(|download| download.fault.is_some())).await;
        assert!(delivered(&mut events).is_empty());
        assert_eq!(actor.server_frontier, None, "a held frame does not advance the frontier");
    }
    blobs.lock().unwrap().insert(hash, content(LARGE));
    actor.set_blob_upload_paused(false).await;
    drive_until(&mut actor, |actor| actor.status().blob_download.is_none()).await;
    assert_eq!(delivered(&mut events), vec![("edit-large".to_owned(), content(LARGE), vec![9]), ("edit-later".to_owned(), vec![1], vec![2])]);
    assert_eq!(actor.server_frontier.as_ref().map(|frontier| frontier.head_edit_ordinal), Some(2));
}
