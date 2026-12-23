//! 🧱️ Pair_tests of the hub-remote crate: Hub remote binding, component assets and the native binding driver.

use semio_framework_async::CancelToken;
use semio_framework_async::OperationContext;
use semio_framework_async::TraceId;
use semio_os_kernel::os_directory::ArtifactFrontier;
use semio_os_kernel::os_directory::ArtifactHash;
use semio_os_kernel::os_directory::DirectorySpaceKind;
use semio_os_kernel::os_directory::DirectorySpaceRole;
use semio_os_kernel::os_directory::DirectorySpaceVisibility;
use semio_os_kernel::os_directory::DocumentDescriptor;
use semio_os_kernel::os_directory::DocumentFrontier;
use semio_os_kernel::os_directory::DocumentOwner;
use semio_os_kernel::os_directory::DocumentScope;
use semio_os_kernel::os_directory::DocumentView;
use semio_os_kernel::os_directory::MemberSpaceViewV1;
use semio_os_kernel::os_directory::MemberView;
use semio_os_kernel::os_directory::RebootstrapRequired;
use semio_framework_test_fixtures::fixture_text;
use std::collections::HashMap;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use crate::remote::{AuthorizedDescriptorSnapshot, AuthorizedDocumentView, HubRemoteBinding, HubStreamObservation, base64_encode_exact, canonical_checkpoint_resource_text, checked_base64_length, checkpoint_resource_uri, parse_checkpoint_resource_uri};
use semio_os_mcp_hub_pair::binding_errors::HubBindingError;
use semio_os_mcp_hub_pair::pair::{CanonicalPairActorState, CanonicalPairBody, CanonicalPairFetchRequest, CanonicalPairHttpResponse, CanonicalPairMountError, CanonicalPairMountIdentity, CanonicalPairTransport, HUB_PAIR_CACHE_MAX_ENTRIES, HUB_PAIR_MAX_VERIFIED_BYTES, HUB_PAIR_MEDIA_TYPE, PairBegin, PairCompletion, canonical_etag, checkpoint, maximum_wire_bytes, wait_for_published_receipt};
use semio_os_mcp_schema::schema::UNTRUSTED_CONTENT_NOTICE;
#[cfg(test)]
use semio_os_mcp_hub_pair::pair::{decode_fixture_for_test, test_wiped_bytes};

/// 🧪️ Reads a committed fixture from the package directory at run time instead of embedding it in the test binary.


fn fixture() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../🏠️workspace/🔗️remote/🧩️pair/🧪️tests/🧫️fixtures/🔣️.json")).expect("canonical pair cache fixture")
}

fn decode_hex(value: &str) -> Vec<u8> {
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let digit = |byte| match byte {
                b'0'..=b'9' => byte - b'0',
                b'a'..=b'f' => byte - b'a' + 10,
                _ => panic!("fixture hex"),
            };
            digit(pair[0]) << 4 | digit(pair[1])
        })
        .collect()
}

fn context(deadline_ms: u64) -> OperationContext {
    OperationContext { actor: 7, generation: 1, trace: TraceId(9), lane: 1, deadline_ms: Some(deadline_ms), cancel: CancelToken::root_now(), capability: None }
}

fn ready_binding(expires_at_ms: i64) -> Arc<HubRemoteBinding> {
    let contract = fixture();
    let scope = DocumentScope::new(contract["binding"]["spaceId"].as_str().unwrap(), contract["binding"]["documentId"].as_str().unwrap());
    let digest = contract["binding"]["descriptorDigest"].as_str().unwrap().to_string();
    let view = DocumentView {
        descriptor: DocumentDescriptor {
            space_id: scope.space_id.clone(),
            document_id: scope.document_id.clone(),
            artifact_kind: "note.document".into(),
            artifact_schema: "note.document@1".into(),
            owner: DocumentOwner { plugin_id: "note".into(), package_id: "note".into(), version: "1".into(), package_hash: "44".repeat(32) },
            pack_schema_hash: "55".repeat(32),
            bootstrap_version: 1,
            bootstrap_frontier: DocumentFrontier { head_seq: 0, commit_seq: 0, epoch: 1 },
            bootstrap_snapshot_hash: "66".repeat(32),
        },
        head_seq: 0,
        commit_seq: 0,
        epoch: 1,
    };
    let authorized = AuthorizedDocumentView { scope: scope.clone(), descriptor_digest_v1: digest, view };
    let membership = MemberView { user_id: "user-a".into(), email: "a@example.invalid".into(), display_name: "A".into(), role: DirectorySpaceRole::Author };
    let snapshot = AuthorizedDescriptorSnapshot {
        authenticated_user_id: membership.user_id.clone(),
        session_expires_at_ms: expires_at_ms,
        space: MemberSpaceViewV1 {
            id: scope.space_id.clone(),
            name: "A".into(),
            kind: DirectorySpaceKind::Studio,
            visibility: DirectorySpaceVisibility::Private,
            owner_user_id: membership.user_id.clone(),
            role: membership.role,
            member_count: 1,
            document_count: 1,
            active_connections: 0,
            created_at_ms: 1,
            updated_at_ms: 1,
        },
        membership,
        observed_event_seq: 0,
        documents: HashMap::from([(scope, authorized)]),
    };
    let binding = Arc::new(HubRemoteBinding::new("https://HUB.invalid/", contract["binding"]["spaceId"].as_str().unwrap()).unwrap());
    binding.install_snapshot_for_test(snapshot);
    binding
}

fn frame_ranges(wire: &[u8]) -> Result<Vec<(usize, usize, usize)>, CanonicalPairMountError> {
    let mut cursor = 0usize;
    let mut ranges = Vec::new();
    while cursor < wire.len() {
        let length_bytes: [u8; 4] = wire.get(cursor..cursor + 4).ok_or(CanonicalPairMountError::InvalidResponse("frame length"))?.try_into().unwrap();
        let length = u32::from_be_bytes(length_bytes) as usize;
        let end = cursor.checked_add(4).and_then(|value| value.checked_add(length)).ok_or(CanonicalPairMountError::ResourceLimit)?;
        if length == 0 || end > wire.len() {
            return Err(CanonicalPairMountError::InvalidResponse("frame payload"));
        }
        ranges.push((cursor, cursor + 4, end));
        cursor = end;
    }
    Ok(ranges)
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> usize {
    haystack.windows(needle.len()).position(|window| window == needle).expect("fixture mutation target")
}

fn mutated(name: &str, valid: &[u8], contract: &serde_json::Value) -> (Vec<u8>, String) {
    let ranges = frame_ranges(valid).unwrap();
    let mut wire = valid.to_vec();
    match name {
        "truncated" => {
            wire.pop();
        }
        "reordered" => wire = [valid[ranges[0].0..ranges[0].2].to_vec(), valid[ranges[2].0..ranges[2].2].to_vec(), valid[ranges[1].0..ranges[1].2].to_vec(), valid[ranges[3].0..].to_vec()].concat(),
        "duplicate" => wire.splice(ranges[2].0..ranges[2].0, valid[ranges[1].0..ranges[1].2].iter().copied()).for_each(drop),
        "oversize-record" => wire[ranges[1].1 + 14..ranges[1].1 + 18].copy_from_slice(&4_097u32.to_be_bytes()),
        "wrong-scope" | "same-document-other-space" => {
            let index = find_bytes(&wire, b"space:alpha") + 6;
            wire[index] ^= if name == "wrong-scope" { 1 } else { 2 };
        }
        "wrong-digest" => {
            let digest = decode_hex(contract["binding"]["descriptorDigest"].as_str().unwrap());
            let index = find_bytes(&wire, &digest);
            wire[index] ^= 1;
        }
        "wrong-checkpoint" => {
            let checkpoint = decode_hex(contract["binding"]["checkpointId"].as_str().unwrap());
            let index = find_bytes(&wire, &checkpoint);
            wire[index..index + 32].fill(0);
        }
        "malformed-utf8" => {
            let index = find_bytes(&wire, b"edit:7");
            wire[index] = 0xff;
        }
        "control-character" => {
            let index = find_bytes(&wire, b"edit:7");
            wire[index] = 0x01;
        }
        "bad-pack-hash" => {
            let hash = decode_hex(contract["valid"]["packSha256"].as_str().unwrap());
            let index = find_bytes(&wire, &hash);
            wire[index] ^= 1;
        }
        "bad-aggregate" => {
            let hash = decode_hex(contract["valid"]["aggregateSha256"].as_str().unwrap());
            let index = find_bytes(&wire, &hash);
            wire[index] ^= 1;
        }
        "bad-etag" => {}
        "missing-terminal" => wire.truncate(ranges.last().unwrap().0),
        "trailing-data" => wire.push(0),
        _ => panic!("unknown fixture mutation {name}"),
    }
    let changed_ranges = frame_ranges(&wire).ok();
    let etag = if name == "bad-etag" {
        format!("\"{}\"", "0".repeat(64))
    } else if let Some(changed) = changed_ranges.as_ref().and_then(|frames| frames.first()) {
        canonical_etag(&wire[changed.1..changed.2])
    } else {
        contract["valid"]["etag"].as_str().unwrap().to_string()
    };
    (wire, etag)
}

struct TestBody {
    bytes: Vec<u8>,
    offset: usize,
    delay_ms: u64,
    cancel_on_read: bool,
    reads: Arc<AtomicUsize>,
    wiped: Arc<AtomicU64>,
}

impl Drop for TestBody {
    fn drop(&mut self) {
        let length = self.bytes.len();
        self.bytes.fill(0);
        self.wiped.fetch_add(length as u64, Ordering::SeqCst);
    }
}

impl CanonicalPairBody for TestBody {
    async fn read(&mut self, context: &OperationContext, output: &mut [u8]) -> Result<usize, CanonicalPairMountError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        if self.delay_ms != 0 {
            tokio::time::sleep(std::time::Duration::from_millis(self.delay_ms)).await;
        }
        if self.cancel_on_read {
            context.cancel.cancel_now();
        }
        if context.cancel.is_cancelled_now() {
            return Err(CanonicalPairMountError::Cancelled);
        }
        let length = output.len().min(self.bytes.len().saturating_sub(self.offset));
        output[..length].copy_from_slice(&self.bytes[self.offset..self.offset + length]);
        self.offset += length;
        Ok(length)
    }
}

struct ResponseSpec {
    status: u16,
    content_type: String,
    etag: String,
    declared_length: u64,
    body: Vec<u8>,
    delay_ms: u64,
    cancel_on_read: bool,
}

struct TestTransport {
    responses: Mutex<VecDeque<ResponseSpec>>,
    requests: Mutex<Vec<CanonicalPairFetchRequest>>,
    reads: Arc<AtomicUsize>,
    wiped: Arc<AtomicU64>,
}

impl TestTransport {
    fn new(responses: Vec<ResponseSpec>) -> Self {
        Self { responses: Mutex::new(responses.into()), requests: Mutex::new(Vec::new()), reads: Arc::new(AtomicUsize::new(0)), wiped: Arc::new(AtomicU64::new(0)) }
    }
}

impl CanonicalPairTransport for TestTransport {
    type Body = TestBody;

    async fn fetch(&self, _context: &OperationContext, request: &CanonicalPairFetchRequest) -> Result<CanonicalPairHttpResponse<Self::Body>, CanonicalPairMountError> {
        self.requests.lock().unwrap().push(request.clone());
        let response = self.responses.lock().unwrap().pop_front().ok_or(CanonicalPairMountError::Unavailable)?;
        Ok(CanonicalPairHttpResponse {
            status: response.status,
            content_type: response.content_type,
            etag: response.etag,
            content_length: response.declared_length,
            body: TestBody { bytes: response.body, offset: 0, delay_ms: response.delay_ms, cancel_on_read: response.cancel_on_read, reads: self.reads.clone(), wiped: self.wiped.clone() },
        })
    }
}

fn response(wire: Vec<u8>, etag: String) -> ResponseSpec {
    ResponseSpec { status: 200, content_type: HUB_PAIR_MEDIA_TYPE.into(), etag, declared_length: wire.len() as u64, body: wire, delay_ms: 0, cancel_on_read: false }
}

#[tokio::test]
async fn canonical_pair_neutral_receiver_rejects_all_malformed_vectors_and_wipes_candidates() {
    let contract = fixture();
    let wire = decode_hex(contract["valid"]["wireHex"].as_str().unwrap());
    let scope = DocumentScope::new(contract["binding"]["spaceId"].as_str().unwrap(), contract["binding"]["documentId"].as_str().unwrap());
    let descriptor = contract["binding"]["descriptorDigest"].as_str().unwrap();
    let ctx = context(10_000);
    let identity = decode_fixture_for_test(wire.clone(), &scope, descriptor, contract["valid"]["etag"].as_str().unwrap(), &ctx).unwrap();
    assert_eq!(identity.scope, scope);
    assert_eq!(identity.active_checkpoint_id, contract["binding"]["checkpointId"].as_str().unwrap());
    let before = test_wiped_bytes();
    for name in contract["negativeVectors"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()) {
        let (candidate, etag) = mutated(name, &wire, &contract);
        assert!(decode_fixture_for_test(candidate, &scope, descriptor, &etag, &ctx).is_err(), "negative vector {name} must fail closed");
    }
    assert!(test_wiped_bytes() > before, "malformed wire and partial part candidates must be wiped on every error path");

    let edit = find_bytes(&wire, b"edit:7");
    let length = edit - 4;
    let ordinal = length - 8;
    let mut initial = wire.clone();
    initial[ordinal..ordinal + 8].fill(0);
    initial[length..length + 4].copy_from_slice(&0u32.to_be_bytes());
    initial.drain(edit..edit + 6);
    initial[length + 4..length + 12].fill(0);
    initial[length + 12..length + 44].fill(0);
    let header_length = u32::from_be_bytes(initial[0..4].try_into().unwrap()) - 6;
    initial[0..4].copy_from_slice(&header_length.to_be_bytes());
    let ranges = frame_ranges(&initial).unwrap();
    let initial_etag = canonical_etag(&initial[ranges[0].1..ranges[0].2]);
    assert!(decode_fixture_for_test(initial.clone(), &scope, descriptor, &initial_etag, &ctx).is_ok(), "exact scope-bound genesis baseline must decode");
    for (name, offset, value) in [("genesis-ordinal", ordinal, 1u64), ("genesis-commit", length + 4, 1u64)] {
        let mut partial = initial.clone();
        partial[offset..offset + 8].copy_from_slice(&value.to_be_bytes());
        let ranges = frame_ranges(&partial).unwrap();
        let partial_etag = canonical_etag(&partial[ranges[0].1..ranges[0].2]);
        assert!(decode_fixture_for_test(partial, &scope, descriptor, &partial_etag, &ctx).is_err(), "partial frontier {name} must fail before pair allocation");
    }
    let mut partial_chain = initial;
    partial_chain[length + 12] = 1;
    let ranges = frame_ranges(&partial_chain).unwrap();
    let partial_etag = canonical_etag(&partial_chain[ranges[0].1..ranges[0].2]);
    assert!(decode_fixture_for_test(partial_chain, &scope, descriptor, &partial_etag, &ctx).is_err(), "genesis with a nonzero chain must fail before pair allocation");
}

#[tokio::test]
async fn canonical_pair_actor_keys_cache_and_mount_to_one_binding_and_evicts_by_fixed_credits() {
    let contract = fixture();
    let valid = decode_hex(contract["valid"]["wireHex"].as_str().unwrap());
    let valid_etag = contract["valid"]["etag"].as_str().unwrap().to_string();
    let scope = DocumentScope::new(contract["binding"]["spaceId"].as_str().unwrap(), contract["binding"]["documentId"].as_str().unwrap());
    let binding = ready_binding(i64::MAX);
    let transport = TestTransport::new(vec![response(valid.clone(), valid_etag)]);
    let ctx = context(10_000);
    let first = binding.mount_canonical_pair(&transport, &scope, Some(9), None, &ctx, 1, 1).await.unwrap();
    assert_eq!(first.identity().hub_origin, "https://hub.invalid");
    assert_eq!(first.baseline().document_id, scope.document_id);
    assert_eq!(
        transport.requests.lock().unwrap().as_slice(),
        &[CanonicalPairFetchRequest { hub_origin: "https://hub.invalid".into(), path: "/spaces/space%3Aalpha/documents/doc%3Atokyo/active-checkpoint/pair".into(), accept: HUB_PAIR_MEDIA_TYPE, maximum_response_bytes: maximum_wire_bytes() }]
    );
    let cached = binding.mount_canonical_pair(&transport, &scope, Some(9), Some(first.identity()), &ctx, 1, 1).await.unwrap();
    assert_eq!(cached.opaque_id(), first.opaque_id());
    assert_eq!(transport.requests.lock().unwrap().len(), 1, "an exact full-identity hit must not reach HTTP");
    let (_, loadings, entries, bytes, hits, misses) = binding.canonical_pair_test_stats();
    assert_eq!((loadings, entries, bytes, hits, misses), (0, 1, 8, 1, 1));

    let mut responses = Vec::new();
    for value in 3u8..8 {
        let mut next = valid.clone();
        let checkpoint = decode_hex(contract["binding"]["checkpointId"].as_str().unwrap());
        let checkpoint_offset = find_bytes(&next, &checkpoint);
        next[checkpoint_offset] = value;
        let ranges = frame_ranges(&next).unwrap();
        let next_etag = canonical_etag(&next[ranges[0].1..ranges[0].2]);
        responses.push(response(next, next_etag));
    }
    let eviction_transport = TestTransport::new(responses);
    for _ in 0..5 {
        binding.mount_canonical_pair(&eviction_transport, &scope, Some(9), None, &ctx, 1, 1).await.unwrap();
    }
    let (_, _, entries, bytes, _, misses) = binding.canonical_pair_test_stats();
    assert_eq!((entries, bytes, misses), (HUB_PAIR_CACHE_MAX_ENTRIES, 32, 6));

    let other = ready_binding(i64::MAX);
    assert_ne!(binding.authority_generation.load(Ordering::SeqCst), other.authority_generation.load(Ordering::SeqCst));
    assert!(matches!(other.mount_canonical_pair(&TestTransport::new(Vec::new()), &scope, Some(9), Some(first.identity()), &ctx, 1, 1).await, Err(CanonicalPairMountError::InvalidResponse(_))));
    binding.revoke(HubBindingError::MembershipRequired);
    let (state, loadings, entries, bytes, _, _) = binding.canonical_pair_test_stats();
    assert_eq!(state, CanonicalPairActorState::Revoked);
    assert_eq!((loadings, entries, bytes), (0, 0, 0));
}

#[tokio::test]
async fn elapsed_projection_fence_keeps_owned_output_for_paid_retirement() {
    use semio_framework_job::{OriginalJobFixtureCaller, OriginalNativeRetirement, Generation, allocate_operation_id};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    use crate::pair_binding::PaidPairProjection;
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/projection-expiry.json")).unwrap();
    let fixture = fixture();
    let wire = decode_hex(fixture["valid"]["wireHex"].as_str().unwrap());
    let etag = fixture["valid"]["etag"].as_str().unwrap().to_string();
    let scope = DocumentScope::new(fixture["binding"]["spaceId"].as_str().unwrap(), fixture["binding"]["documentId"].as_str().unwrap());
    let grant = RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 1048576, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
    for row in rows.as_array().unwrap() {
        let expiry = row["expiresMs"].as_i64().unwrap();
        let start = row["startMs"].as_i64().unwrap();
        let end = start + row["elapsedMs"].as_i64().unwrap();
        let binding = ready_binding(expiry);
        let mount = binding.mount_canonical_pair(&TestTransport::new(vec![response(wire.clone(), etag.clone())]), &scope, Some(9), None, &context(10_000), 1, 1).await.unwrap();
        let mut caller = OriginalJobFixtureCaller::admit(allocate_operation_id(), Generation(1), grant, || Some(1000), 1500, 1000000);
        let mut recipient = None;
        caller.turn(grant, |cx| { recipient = PaidPairProjection::<Vec<u8>>::admit(cx)?; Ok(()) }).unwrap();
        let mut recipient = recipient.expect("Source-owned projection recipient");
        let reads = std::cell::Cell::new(0);
        let cancel = caller.cancel().clone();
        let mut actual = None;
        caller.turn(grant, |cx| {
            actual = Some(recipient.project_with_clock(&binding, &mount,
                || { let n = reads.get(); reads.set(n+1); if n==0 { start } else { end } }, cx,
                |_, _, pack, _, output, cx| {
                    let bytes = pack.len();
                    let demand = semio_framework_value::RetirementDemand { copy_bytes: bytes, capacity_bytes: bytes, depth: 1, ..Default::default() };
                    if !cx.admit_work_step(demand).map_err(|_| CanonicalPairMountError::ResourceLimit)? { return Err(CanonicalPairMountError::ResourceLimit) }
                    let funded = cx.with_original_source_effect(cx.retained_grant(), |_, effect| {
                        if !effect.performed(1)? { return Ok::<_, semio_framework_value::ValueError>(None) }
                        let mut value = Vec::new();
                        value.try_reserve_exact(bytes).map_err(|_| semio_framework_value::ValueError::invariant("test recipient allocation failed"))?;
                        value.extend_from_slice(pack);
                        Ok(Some(value))
                    }).map_err(|_| CanonicalPairMountError::ResourceLimit)?;
                    let Some((result, work)) = funded else { return Err(CanonicalPairMountError::ResourceLimit) };
                    cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
                    let Some(value) = result.map_err(|_| CanonicalPairMountError::ResourceLimit)? else { return Err(CanonicalPairMountError::ResourceLimit) };
                    *output = Some(value);
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: bytes, ..Default::default() }).map_err(|_| CanonicalPairMountError::ResourceLimit)?;
                    if row["callbackFails"].as_bool().unwrap_or(false) { return Err(CanonicalPairMountError::ResourceLimit) }
                    if row["cancelDuring"].as_bool().unwrap_or(false) { cancel.cancel_now(); }
                    Ok(())
                }));
            Ok(())
        }).unwrap();
        assert_eq!(actual.as_ref().unwrap().is_ok(), row["publish"].as_bool().unwrap(), "{}", row["name"]);
        caller.turn(grant, |cx| {
            assert_eq!(recipient.value(cx)?.is_some(), row["publish"].as_bool().unwrap());
            Ok(())
        }).unwrap();
        if start < expiry { assert!(!recipient.terminal_is_empty(), "post-projection refusal must retain the actual recipient"); } else { assert!(recipient.terminal_is_empty()); }
        for _ in 0..10000 {
            if recipient.terminal_is_empty() { break; }
            caller.turn(grant, |cx| recipient.close_on_source(cx)).unwrap();
        }
        assert!(recipient.terminal_is_empty());
        caller.return_alias(cancel, grant);
        caller.fund_closure(65536, 0); caller.retire(grant);
    }
}

#[tokio::test]
async fn authenticated_hub_checkpoint_resource_projects_exact_verified_pair_and_never_crosses_scope() {
    let contract = fixture();
    let resource_contract: serde_json::Value = serde_json::from_str(fixture_text!("../../../🏠️workspace/🧪️tests/🧫️fixtures/🔐️canonical-checkpoint-resource/🔣️.json")).unwrap();
    let wire = decode_hex(contract["valid"]["wireHex"].as_str().unwrap());
    let etag = contract["valid"]["etag"].as_str().unwrap().to_string();
    let scope = DocumentScope::new(contract["binding"]["spaceId"].as_str().unwrap(), contract["binding"]["documentId"].as_str().unwrap());
    assert_eq!(checkpoint_resource_uri(&scope), resource_contract["resource"]["uri"]);
    assert_eq!(parse_checkpoint_resource_uri(resource_contract["resource"]["uri"].as_str().unwrap()), Some(scope.clone()));

    let binding = ready_binding(i64::MAX);
    let transport = TestTransport::new(vec![response(wire.clone(), etag.clone())]);
    let mount = binding.mount_canonical_pair(&transport, &scope, Some(9), None, &context(10_000), 1, 1).await.unwrap();
    let text = binding.project_mounted_canonical_pair(&mount, 1, canonical_checkpoint_resource_text).unwrap();
    let actual: serde_json::Value = serde_json::from_str(&text).unwrap();
    let mut expected = resource_contract["resource"]["value"].clone();
    expected["authorityGeneration"] = mount.identity.authority_generation.into();
    assert_eq!(actual, expected);
    let pack = decode_hex(contract["valid"]["packHex"].as_str().unwrap());
    let spr = decode_hex(contract["valid"]["sprHex"].as_str().unwrap());
    assert_eq!(actual["untrusted"]["content"]["historyBasePackBase64"], base64_encode_exact(&pack, checked_base64_length(pack.len()).unwrap()).unwrap());
    assert_eq!(actual["untrusted"]["content"]["sprBase64"], base64_encode_exact(&spr, checked_base64_length(spr.len()).unwrap()).unwrap());
    assert_eq!(actual["untrusted"]["provenance"]["revision"]["contentSha256"], framework_hash::sha256_hex(&[pack.as_slice(), spr.as_slice()].concat()));
    assert_eq!(actual["untrusted"]["notice"], UNTRUSTED_CONTENT_NOTICE);

    let other_scope = DocumentScope::new(contract["binding"]["sameDocumentOtherSpace"].as_str().unwrap(), scope.document_id.clone());
    let denied_transport = TestTransport::new(Vec::new());
    assert_eq!(binding.mount_canonical_pair(&denied_transport, &other_scope, Some(9), None, &context(10_000), 1, 1).await.unwrap_err(), CanonicalPairMountError::DescriptorUnavailable);
    assert!(denied_transport.requests.lock().unwrap().is_empty(), "cross-space scope must fail before transport or body allocation");

    for revoke in [false, true] {
        let binding = ready_binding(i64::MAX);
        let transport = TestTransport::new(vec![response(wire.clone(), etag.clone())]);
        let mount = binding.mount_canonical_pair(&transport, &scope, Some(9), None, &context(10_000), 1, 1).await.unwrap();
        let reached = Arc::new(std::sync::Barrier::new(2));
        let release = Arc::new(std::sync::Barrier::new(2));
        binding.pause_next_canonical_pair_mount_return(reached.clone(), release.clone());
        let contender = binding.clone();
        let projected = std::thread::spawn(move || contender.project_mounted_canonical_pair(&mount, 1, canonical_checkpoint_resource_text));
        reached.wait();
        let wiped_before = test_wiped_bytes();
        if revoke {
            binding.revoke(HubBindingError::MembershipRequired);
        } else {
            binding.invalidate("descriptor refresh began before checkpoint resource publication");
        }
        release.wait();
        assert_eq!(projected.join().unwrap().unwrap_err(), CanonicalPairMountError::StaleCompletion);
        assert!(test_wiped_bytes() >= wiped_before + pack.len() as u64 + spr.len() as u64, "invalidated retained pair bytes must be wiped before no resource content is published");
    }

    let identity = CanonicalPairMountIdentity {
        hub_origin: "https://hub.invalid".into(),
        authority_generation: 7,
        scope: scope.clone(),
        descriptor_digest_v1: contract["binding"]["descriptorDigest"].as_str().unwrap().into(),
        active_checkpoint_id: contract["binding"]["checkpointId"].as_str().unwrap().into(),
        etag,
        catalog_generation: Some(9),
    };
    let frontier = ArtifactFrontier { document_id: scope.document_id, head_edit_ordinal: 0, head_edit_id: String::new(), last_commit_seq: 0, chain_hash: ArtifactHash::new([0; 32]) };
    assert_eq!(canonical_checkpoint_resource_text(&identity, &frontier, &vec![0; HUB_PAIR_MAX_VERIFIED_BYTES + 1], &[]).unwrap_err(), CanonicalPairMountError::ResourceLimit);
}

#[tokio::test]
async fn canonical_pair_cache_hit_never_returns_after_binding_revocation() {
    let contract = fixture();
    let wire = decode_hex(contract["valid"]["wireHex"].as_str().unwrap());
    let etag = contract["valid"]["etag"].as_str().unwrap().to_string();
    let scope = DocumentScope::new(contract["binding"]["spaceId"].as_str().unwrap(), contract["binding"]["documentId"].as_str().unwrap());
    let binding = ready_binding(i64::MAX);
    let transport = TestTransport::new(vec![response(wire, etag)]);
    let mounted = binding.mount_canonical_pair(&transport, &scope, Some(9), None, &context(10_000), 1, 1).await.unwrap();
    let expected = mounted.identity().clone();
    let reached = Arc::new(std::sync::Barrier::new(2));
    let release = Arc::new(std::sync::Barrier::new(2));
    binding.pause_next_canonical_pair_mount_return(reached.clone(), release.clone());
    let contender = binding.clone();
    let thread = std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        runtime.block_on(contender.mount_canonical_pair(&TestTransport::new(Vec::new()), &scope, Some(9), Some(&expected), &context(10_000), 1, 1))
    });
    reached.wait();
    binding.revoke(HubBindingError::MembershipRequired);
    release.wait();
    assert_eq!(thread.join().unwrap().unwrap_err(), CanonicalPairMountError::StaleCompletion);
    assert_eq!(binding.canonical_pair_test_stats().0, CanonicalPairActorState::Revoked);
}

#[tokio::test]
async fn canonical_pair_receipt_preflights_streams_cancels_expires_and_never_resurrects_after_invalidation() {
    let contract = fixture();
    let wire = decode_hex(contract["valid"]["wireHex"].as_str().unwrap());
    let etag = contract["valid"]["etag"].as_str().unwrap().to_string();
    let scope = DocumentScope::new(contract["binding"]["spaceId"].as_str().unwrap(), contract["binding"]["documentId"].as_str().unwrap());
    let ctx = context(10_000);

    let binding = ready_binding(i64::MAX);
    let mut oversized = response(Vec::new(), etag.clone());
    oversized.declared_length = maximum_wire_bytes() as u64 + 1;
    let transport = TestTransport::new(vec![oversized]);
    assert_eq!(binding.mount_canonical_pair(&transport, &scope, None, None, &ctx, 1, 1).await.unwrap_err(), CanonicalPairMountError::ResourceLimit);
    assert_eq!(transport.reads.load(Ordering::SeqCst), 0, "Content-Length must be refused before a body read or pair allocation");

    let binding = ready_binding(i64::MAX);
    let mut cancelled = response(wire.clone(), etag.clone());
    cancelled.cancel_on_read = true;
    let transport = TestTransport::new(vec![cancelled]);
    assert_eq!(binding.mount_canonical_pair(&transport, &scope, None, None, &ctx, 1, 1).await.unwrap_err(), CanonicalPairMountError::Cancelled);
    assert_eq!(binding.canonical_pair_test_stats().0, CanonicalPairActorState::DescriptorReady);
    assert!(transport.wiped.load(Ordering::SeqCst) >= wire.len() as u64);

    let binding = ready_binding(i64::MAX);
    let mut delayed = response(wire.clone(), etag.clone());
    delayed.delay_ms = 5;
    let transport = TestTransport::new(vec![delayed]);
    assert_eq!(binding.mount_canonical_pair(&transport, &scope, None, None, &context(2), 1, 1).await.unwrap_err(), CanonicalPairMountError::DeadlineExceeded);
    assert_eq!(binding.canonical_pair_test_stats().1, 0);

    let binding = ready_binding(2);
    let mut expiring = response(wire.clone(), etag.clone());
    expiring.delay_ms = 5;
    let transport = TestTransport::new(vec![expiring]);
    assert_eq!(binding.mount_canonical_pair(&transport, &scope, None, None, &context(10_000), 1, 1).await.unwrap_err(), CanonicalPairMountError::StaleCompletion);
    let (state, loadings, entries, bytes, _, _) = binding.canonical_pair_test_stats();
    assert_eq!(state, CanonicalPairActorState::Revoked);
    assert_eq!((loadings, entries, bytes), (0, 0, 0));

    let binding = ready_binding(i64::MAX);
    let authority = binding.authority_generation.load(Ordering::SeqCst);
    let expected = CanonicalPairMountIdentity {
        hub_origin: "https://hub.invalid".into(),
        authority_generation: authority,
        scope: scope.clone(),
        descriptor_digest_v1: contract["binding"]["descriptorDigest"].as_str().unwrap().into(),
        active_checkpoint_id: contract["binding"]["checkpointId"].as_str().unwrap().into(),
        etag: etag.clone(),
        catalog_generation: Some(9),
    };
    let owner = match binding.pair_actor.lock().unwrap().begin(authority, &scope, Some(&expected), &ctx.cancel).unwrap() {
        PairBegin::Owner(owner) => owner,
        PairBegin::Join(_) => panic!("first receipt owns"),
    };
    let joined = match binding.pair_actor.lock().unwrap().begin(authority, &scope, Some(&expected), &ctx.cancel).unwrap() {
        PairBegin::Join(joined) => joined,
        PairBegin::Owner(_) => panic!("equal receipt joins"),
    };
    binding.invalidate_stream();
    assert_eq!(wait_for_published_receipt(joined, &ctx, 1, std::time::Instant::now()).await.unwrap_err(), CanonicalPairMountError::StaleCompletion);
    binding.pair_actor.lock().unwrap().cancel_receipt(&owner);
    assert_eq!(binding.canonical_pair_test_stats().0, CanonicalPairActorState::Refreshing, "stale cleanup must not resurrect DescriptorReady after invalidation");
    assert_eq!(binding.canonical_pair_test_stats().1, 0);

    let binding = ready_binding(i64::MAX);
    let control = RebootstrapRequired {
        scope: scope.clone(),
        checkpoint_id: ArtifactHash::new([2; 32]),
        descriptor_digest_v1: ArtifactHash::new([1; 32]),
        baseline_frontier: ArtifactFrontier { document_id: scope.document_id.clone(), head_edit_ordinal: 0, head_edit_id: String::new(), last_commit_seq: 0, chain_hash: ArtifactHash::new([3; 32]) },
    };
    assert_eq!(binding.observe_stream_message(&semio_os_kernel::os_directory::DirectoryStreamMessage::RebootstrapRequired { control }), HubStreamObservation::RefreshRequired);
    assert_eq!(binding.canonical_pair_test_stats().0, CanonicalPairActorState::Refreshing);
}

/// ⏳️ A joined reader waits on the framework executor with no Tokio reactor — where the gateway drives every mount — and
/// learns the owner's publication, or its own cancel at once (live quartet on 7800/p33: the Tokio-timer poll panicked there).
#[test]
fn a_joined_reader_waits_without_a_tokio_reactor_and_learns_the_publication_or_its_own_cancel() {
    let contract = fixture();
    let scope = DocumentScope::new(contract["binding"]["spaceId"].as_str().unwrap(), contract["binding"]["documentId"].as_str().unwrap());
    let binding = ready_binding(i64::MAX);
    let authority = binding.authority_generation.load(Ordering::SeqCst);
    let published = CanonicalPairMountIdentity {
        hub_origin: "https://hub.invalid".into(),
        authority_generation: authority,
        scope: scope.clone(),
        descriptor_digest_v1: contract["binding"]["descriptorDigest"].as_str().unwrap().into(),
        active_checkpoint_id: contract["binding"]["checkpointId"].as_str().unwrap().into(),
        etag: contract["valid"]["etag"].as_str().unwrap().into(),
        catalog_generation: Some(9),
    };
    let owner_ctx = context(10_000);
    let PairBegin::Owner(owner) = binding.pair_actor.lock().unwrap().begin(authority, &scope, None, &owner_ctx.cancel).unwrap() else { panic!("the first reader owns its receipt") };
    let PairBegin::Join(joined) = binding.pair_actor.lock().unwrap().begin(authority, &scope, None, &owner_ctx.cancel).unwrap() else { panic!("a second reader joins") };
    let publisher = {
        let binding = Arc::clone(&binding);
        let (scope, published) = (scope.clone(), published.clone());
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(50));
            binding.pair_actor.lock().unwrap().loadings.get(&scope).unwrap().completion.send_replace(PairCompletion::Published(published));
        })
    };
    assert_eq!(semio_framework_async::block_on(wait_for_published_receipt(joined, &owner_ctx, 1, std::time::Instant::now())).unwrap(), published);
    publisher.join().unwrap();
    let PairBegin::Join(cancelled) = binding.pair_actor.lock().unwrap().begin(authority, &scope, None, &owner_ctx.cancel).unwrap() else { panic!("the scope is still loading") };
    binding.pair_actor.lock().unwrap().loadings.get(&scope).unwrap().completion.send_replace(PairCompletion::Pending);
    let reader_ctx = context(10_000);
    let token = reader_ctx.cancel.clone();
    let canceller = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(50));
        token.cancel_now();
    });
    assert_eq!(semio_framework_async::block_on(wait_for_published_receipt(cancelled, &reader_ctx, 1, std::time::Instant::now())).unwrap_err(), CanonicalPairMountError::Cancelled);
    canceller.join().unwrap();
    binding.pair_actor.lock().unwrap().cancel_receipt(&owner);
}

#[tokio::test]
async fn every_reader_of_a_loading_scope_joins_its_one_receipt_and_learns_what_it_published() {
    let contract = fixture();
    let scope = DocumentScope::new(contract["binding"]["spaceId"].as_str().unwrap(), contract["binding"]["documentId"].as_str().unwrap());
    let ctx = context(10_000);
    let binding = ready_binding(i64::MAX);
    let authority = binding.authority_generation.load(Ordering::SeqCst);
    let identity = |checkpoint: &str| CanonicalPairMountIdentity {
        hub_origin: "https://hub.invalid".into(),
        authority_generation: authority,
        scope: scope.clone(),
        descriptor_digest_v1: contract["binding"]["descriptorDigest"].as_str().unwrap().into(),
        active_checkpoint_id: checkpoint.into(),
        etag: contract["valid"]["etag"].as_str().unwrap().into(),
        catalog_generation: Some(9),
    };
    let published = identity(contract["binding"]["checkpointId"].as_str().unwrap());
    let other = identity(&"f".repeat(64));
    let begin = |expected: Option<&CanonicalPairMountIdentity>| binding.pair_actor.lock().unwrap().begin(authority, &scope, expected, &ctx.cancel).unwrap();
    let PairBegin::Owner(owner) = begin(None) else { panic!("the first reader of a scope owns its receipt") };
    let PairBegin::Join(unexpecting) = begin(None) else { panic!("a reader with no expectation joins the loading receipt") };
    let PairBegin::Join(expecting) = begin(Some(&other)) else { panic!("a reader expecting another identity joins too, and checks it after") };
    binding.pair_actor.lock().unwrap().loadings.get(&scope).unwrap().completion.send_replace(PairCompletion::Published(published.clone()));
    assert_eq!(wait_for_published_receipt(unexpecting, &ctx, 1, std::time::Instant::now()).await.unwrap(), published);
    assert_eq!(wait_for_published_receipt(expecting, &ctx, 1, std::time::Instant::now()).await.unwrap(), published);
    binding.pair_actor.lock().unwrap().cancel_receipt(&owner);
    assert_eq!(binding.canonical_pair_test_stats().1, 0);
}
