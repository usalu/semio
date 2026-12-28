//! 🧪️ The blob frames of document sockets over a real hub state.

use super::*;
use protocol::{ByteReference, BlobLimits, StoredReference};
use semio_hub_route_testkit::{sample_envelope, test_state};

struct File {
    reference: ByteReference,
    blobs: Vec<(BlobAddress, Vec<u8>)>,
}

fn tree(content: &[u8]) -> File {
    let mut blobs = Vec::new();
    let mut keep = |hash, bytes| blobs.push((hash, bytes));
    let mut writer = protocol::ByteTreeWriter::default();
    writer.push(content, &mut keep).expect("bytes");
    let reference = writer.finish(&mut keep).expect("root");
    File { reference, blobs }
}

fn file() -> File {
    tree(&(0..65_537u32).map(|index| (index % 251) as u8).collect::<Vec<_>>())
}

fn socket(document: &str, participant: &str) -> SocketBlobs {
    SocketBlobs::new(&DocumentScope::new("space", document), &ActorId(participant.to_owned().into()), true, true)
}

async fn open(state: &HubState, document: &str) {
    let scope = DocumentScope::new("space", document);
    state.ensure_document(&db_artifact_id(&scope)).await.expect("document");
}

async fn put(socket: &SocketBlobs, state: &HubState, hash: BlobAddress, bytes: &[u8]) -> BlobReply {
    socket.answer(state, BlobRequest::Put { hash, encoding: BlobEncoding::Raw, bytes: bytes.to_vec() }).await.remove(0)
}

async fn upload(socket: &SocketBlobs, state: &HubState, file: &File) {
    for (hash, bytes) in &file.blobs {
        assert!(matches!(put(socket, state, *hash, bytes).await, BlobReply::Ack { .. }));
    }
}

async fn shown(socket: &SocketBlobs, state: &HubState, hash: BlobAddress) -> bool {
    matches!(socket.answer(state, BlobRequest::Get { hashes: vec![hash] }).await.remove(0), BlobReply::Data { .. })
}

async fn naming(document: &str, reference: ByteReference) -> Vec<MutationEnvelope> {
    let id = db_artifact_id(&DocumentScope::new("space", document));
    let mut envelope = sample_envelope("picture", &id).await;
    envelope.references = StoredReference::line(&[StoredReference::Bytes(reference)]);
    vec![envelope]
}

#[tokio::test]
async fn bytes_that_miss_their_address_are_not_stored() {
    let state = test_state().await;
    open(&state, "one").await;
    let ada = socket("one", "ada");
    let file = file();
    let (hash, bytes) = &file.blobs[0];
    let mut damaged = bytes.clone();
    damaged[0] ^= 1;
    assert!(matches!(put(&ada, &state, *hash, &damaged).await, BlobReply::Refused { code, .. } if code == ArtifactBlobFault::AddressMismatch.code()));
    assert!(!shown(&ada, &state, *hash).await);
}

#[tokio::test]
async fn a_blob_is_shown_to_its_sender_and_after_the_commit_to_the_document_only() {
    let state = test_state().await;
    open(&state, "one").await;
    open(&state, "two").await;
    let (ada, bob, elsewhere) = (socket("one", "ada"), socket("one", "bob"), socket("two", "bob"));
    let file = file();
    let batch = naming("one", file.reference).await;
    assert!(matches!(ada.admit_references(&state, &batch).await, Err(ReferenceRefusal::Missing(_))));
    upload(&ada, &state, &file).await;
    assert!(shown(&ada, &state, file.reference.root).await);
    assert!(!shown(&bob, &state, file.reference.root).await);
    assert!(matches!(bob.admit_references(&state, &batch).await, Err(ReferenceRefusal::Missing(_))));
    ada.admit_references(&state, &batch).await.expect("admitted").expect("adds content").commit();
    for (hash, _) in &file.blobs {
        assert!(shown(&bob, &state, *hash).await);
        assert!(!shown(&elsewhere, &state, *hash).await);
    }
    assert!(bob.admit_references(&state, &batch).await.is_ok(), "naming what the document holds needs no upload");
}

#[tokio::test]
async fn an_admission_that_does_not_commit_is_taken_back_and_one_on_its_way_counts() {
    let mut state = test_state().await;
    let file = file();
    let stored: u64 = file.blobs.iter().map(|(_, bytes)| bytes.len() as u64).sum();
    state.blob_ledger = Arc::new(protocol::BlobLedger::new(BlobLimits { document_bytes: stored, ..BlobLimits::default() }));
    open(&state, "one").await;
    let ada = socket("one", "ada");
    upload(&ada, &state, &file).await;
    let batch = naming("one", file.reference).await;
    let first = ada.admit_references(&state, &batch).await.expect("admitted");
    let other = tree(&[7]);
    upload(&ada, &state, &other).await;
    let more = naming("one", other.reference).await;
    assert!(matches!(ada.admit_references(&state, &more).await, Err(ReferenceRefusal::Limit(BlobLimitRefusal::DocumentFull))));
    drop(first);
    ada.admit_references(&state, &more).await.expect("admitted after the first was taken back");
}

#[tokio::test]
async fn more_blobs_at_once_than_the_configured_transfers_are_refused() {
    let state = test_state().await;
    open(&state, "one").await;
    let ada = socket("one", "ada");
    for _ in 0..state.blob_ledger.limits().transfers {
        assert!(state.blob_ledger.begin_transfer("ada"));
    }
    let replies = ada.answer(&state, BlobRequest::Get { hashes: vec![[1; 32]] }).await;
    assert!(matches!(replies.as_slice(), [BlobReply::Refused { code, .. }] if code == BlobLimitRefusal::Busy.code()));
}
