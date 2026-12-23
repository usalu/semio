//! 🧪️ One language-neutral blob scenario run against every CAS backend, plus the laws each backend alone can break.

use super::*;
use crate::{AuthorityLimits, AuthorityOperationControl};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const FIXTURE: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🫧️artifact-blob-cas/🔣️.json");

#[derive(Default)]
struct TestControl {
    cancelled: AtomicBool,
    examined: AtomicU64,
}

impl AuthorityOperationControl for TestControl {
    fn now_ms(&self) -> u64 {
        1
    }
    fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
    fn report(&self, progress: AuthorityProgress) {
        if progress.stage == AuthorityProgressStage::CasBlobExamined {
            self.examined.fetch_add(1, Ordering::SeqCst);
        }
    }
}

fn context(control: &TestControl) -> OperationContext<'_> {
    OperationContext::new(10, AuthorityLimits::maximum(), control)
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("blob fixture")
}

fn pattern(length: usize, seed: usize) -> Vec<u8> {
    (0..length).map(|index| ((index * 31 + index / 251 + seed) % 256) as u8).collect()
}

fn blob(fixture: &serde_json::Value, name: &str) -> (Vec<u8>, ArtifactHash) {
    let entry = fixture["blobs"].as_array().expect("blobs").iter().find(|entry| entry["name"] == name).expect("named blob");
    let hexadecimal = entry["address"].as_str().expect("address");
    let mut address = [0; 32];
    for (index, byte) in address.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hexadecimal[index * 2..index * 2 + 2], 16).expect("address hex");
    }
    (pattern(entry["length"].as_u64().expect("length") as usize, entry["seed"].as_u64().expect("seed") as usize), ArtifactHash(address))
}

fn unique(label: &str) -> String {
    format!("{label}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("clock").as_nanos())
}

async fn scenario<S: ArtifactBlobCasStorage>(storage: S) {
    let fixture = fixture();
    assert_eq!(fixture["limits"]["maximumBytes"].as_u64(), Some(ARTIFACT_CAS_BLOB_MAX_BYTES as u64));
    assert_eq!(fixture["limits"]["queryMaximum"].as_u64(), Some(ARTIFACT_CAS_BLOB_QUERY_MAX as u64));
    let service = ArtifactBlobService::new(storage, fixture["quotaBytes"].as_u64().expect("quota"));
    let run = unique("run");
    for (index, step) in fixture["steps"].as_array().expect("steps").iter().enumerate() {
        let control = TestControl::default();
        control.cancelled.store(step["cancelled"].as_bool().unwrap_or(false), Ordering::SeqCst);
        let context = context(&control);
        let space = format!("{}-{run}", step["space"].as_str().expect("space"));
        let grant = ArtifactBlobGrant { space_id: &space, may_read: step["read"].as_bool().unwrap_or(true), may_write: step["write"].as_bool().unwrap_or(true) };
        let (bytes, mut address) = blob(&fixture, step["blob"].as_str().expect("blob"));
        if let Some(other) = step["addressOf"].as_str() {
            address = blob(&fixture, other).1;
        }
        let outcome = match step["op"].as_str().expect("op") {
            "put" => service.put(grant, address, &bytes, &context).await.map(|inserted| if inserted { "inserted" } else { "present" }),
            "get" => service.get(grant, address, &context).await.map(|found| match found {
                Some(found) => {
                    assert_eq!(found, bytes, "step {index}");
                    "bytes"
                }
                None => "absent",
            }),
            "missing" => service.missing(grant, &[address], &context).await.map(|missing| if missing.is_empty() { "held" } else { "missing" }),
            other => panic!("unknown step {other}"),
        };
        let outcome = match outcome {
            Ok(outcome) => outcome,
            Err(ArtifactBlobFault::Authority(AuthorityError::Cancelled)) => "cancelled",
            Err(fault) => fault.code(),
        };
        assert_eq!(outcome, step["expect"].as_str().expect("expect"), "step {index}");
        let calm = TestControl::default();
        assert_eq!(service.storage.blob_usage_bytes(&space, &self::context(&calm)).await.expect("usage"), step["usage"].as_u64().expect("usage"), "step {index}");
    }
}

async fn racing_quota_law<S: ArtifactBlobCasStorage + 'static>(storage: Arc<S>) {
    let fixture = fixture();
    let control = TestControl::default();
    let context = context(&control);
    let space = unique("race");
    let grant = ArtifactBlobGrant { space_id: &space, may_read: true, may_write: true };
    let service = ArtifactBlobService::new(storage, 4096);
    let (first, first_address) = blob(&fixture, "late");
    let second = pattern(4096, 9);
    let second_address = ArtifactHash(*semio_framework_hash::hash(&second).as_bytes());
    let (left, right) = tokio::join!(service.put(grant, first_address, &first, &context), service.put(grant, second_address, &second, &context));
    assert_eq!([&left, &right].iter().filter(|outcome| matches!(outcome, Ok(true))).count(), 1);
    assert_eq!([&left, &right].iter().filter(|outcome| matches!(outcome, Err(ArtifactBlobFault::QuotaExceeded { quota_bytes: 4096 }))).count(), 1);
    assert_eq!(service.storage.blob_usage_bytes(&space, &context).await.expect("usage"), 4096);
}

async fn sealed_blob_law<S: ArtifactBlobCasStorage>(storage: S) {
    let fixture = fixture();
    let control = TestControl::default();
    let context = context(&control);
    let space = unique("sealed");
    let (bytes, address) = blob(&fixture, "node");
    let key = ArtifactCasObjectKey { space_id: space, kind: ArtifactCasObjectKind::Blob, digest: address };
    assert!(storage.put_if_absent(&key, &bytes, &context).await.is_err());
    assert!(!storage.blob_present(&key, &context).await.expect("unmetered put stored nothing"));
    storage.put_blob_within_quota(&key, &bytes, 1024, &context).await.expect("metered put");
    let fence = ArtifactCasDeleteFence::new(key.clone(), 1, [7; 32], 1, [1; 32]);
    assert!(storage.delete_if_unreferenced(&key, &fence, &context).await.is_err());
    assert!(storage.blob_present(&key, &context).await.expect("blob survives"));
}

async fn every_law<S: ArtifactBlobCasStorage + 'static>(storage: Arc<S>) {
    scenario(storage.clone()).await;
    racing_quota_law(storage.clone()).await;
    sealed_blob_law(storage).await;
}

#[tokio::test]
async fn artifact_blob_cas_memory_backend() {
    every_law(Arc::new(MemoryArtifactChunkCasStorage::default())).await;
}

#[tokio::test]
async fn artifact_blob_cas_filesystem_backend_behind_the_selector() {
    let root = std::env::temp_dir().join(unique("semio-blob-cas"));
    every_law(Arc::new(ArtifactChunkCasStores::Filesystem(FsArtifactChunkCasStorage::open(&root).await.expect("open filesystem CAS")))).await;
    let storage = FsArtifactChunkCasStorage::open(&root).await.expect("reopen filesystem CAS");
    let control = TestControl::default();
    let context = context(&control);
    let space = unique("journal");
    let (bytes, address) = blob(&fixture(), "node");
    let key = ArtifactCasObjectKey { space_id: space.clone(), kind: ArtifactCasObjectKind::Blob, digest: address };
    storage.put_blob_within_quota(&key, &bytes, 1024, &context).await.expect("put");
    storage.write_blob_usage(&space, 0, address, bytes.len() as u64).expect("stop after install, before the final charge");
    assert_eq!(storage.blob_usage_bytes(&space, &context).await.expect("installed blob is charged"), bytes.len() as u64);
    storage.write_blob_usage(&space, 100, ArtifactHash([9; 32]), 50).expect("stop before install");
    assert_eq!(storage.blob_usage_bytes(&space, &context).await.expect("absent blob is not charged"), 100);
    tokio::fs::write(storage.object_path(&key).expect("blob path"), b"damaged").await.expect("damage blob");
    assert!(storage.get(&key, &context).await.is_err());
    std::fs::remove_dir_all(root).expect("remove fixture");
}

#[tokio::test]
async fn artifact_blob_cas_sqlite_backend() {
    let root = std::env::temp_dir().join(unique("semio-blob-sqlite"));
    std::fs::create_dir_all(&root).expect("sqlite directory");
    every_law(Arc::new(SqliteArtifactChunkCasStorage::open(&root.join("cas.sqlite3")).await.expect("open SQLite CAS"))).await;
    std::fs::remove_dir_all(root).expect("remove fixture");
}

#[tokio::test]
#[ignore = "needs a PostgreSQL server named by OS_HUB_DATABASE_URL"]
async fn artifact_blob_cas_postgres_backend() {
    let url = std::env::var("OS_HUB_DATABASE_URL").expect("OS_HUB_DATABASE_URL");
    every_law(Arc::new(PostgresArtifactChunkCasStorage::connect(&url).await.expect("open PostgreSQL CAS"))).await;
}

#[tokio::test]
#[ignore = "needs a Neo4j server named by OS_HUB_NEO4J_URI"]
async fn artifact_blob_cas_neo4j_backend() {
    let uri = std::env::var("OS_HUB_NEO4J_URI").expect("OS_HUB_NEO4J_URI");
    let user = std::env::var("OS_HUB_NEO4J_USER").unwrap_or_else(|_| "neo4j".into());
    let password = std::env::var("OS_HUB_NEO4J_PASSWORD").unwrap_or_default();
    every_law(Arc::new(Neo4jArtifactChunkCasStorage::connect(&uri, &user, &password).await.expect("open Neo4j CAS"))).await;
}

#[tokio::test]
async fn artifact_blob_cas_queries_are_bounded_progressive_and_typed() {
    let fixture = fixture();
    let service = ArtifactBlobService::new(MemoryArtifactChunkCasStorage::default(), ARTIFACT_CAS_BLOB_DEFAULT_SPACE_QUOTA_BYTES);
    let control = TestControl::default();
    let context = context(&control);
    let grant = ArtifactBlobGrant { space_id: "space", may_read: true, may_write: true };
    let addresses = vec![ArtifactHash([3; 32]); ARTIFACT_CAS_BLOB_QUERY_MAX];
    assert_eq!(service.missing(grant, &addresses, &context).await.expect("full batch").len(), ARTIFACT_CAS_BLOB_QUERY_MAX);
    assert_eq!(control.examined.load(Ordering::SeqCst), ARTIFACT_CAS_BLOB_QUERY_MAX as u64);
    assert_eq!(service.missing(grant, &vec![ArtifactHash([3; 32]); ARTIFACT_CAS_BLOB_QUERY_MAX + 1], &context).await, Err(ArtifactBlobFault::BatchTooLarge));
    let faults = [ArtifactBlobFault::Forbidden, ArtifactBlobFault::Size, ArtifactBlobFault::AddressMismatch, ArtifactBlobFault::BatchTooLarge, ArtifactBlobFault::QuotaExceeded { quota_bytes: 1 }, ArtifactBlobFault::Authority(AuthorityError::Cancelled)];
    assert_eq!(fixture["faults"].as_object().expect("faults").len(), faults.len());
    for fault in faults {
        assert_eq!(fixture["faults"][fault.code()]["en"], fault.notice().en);
        assert_eq!(fixture["faults"][fault.code()]["de"], fault.notice().de);
    }
}
