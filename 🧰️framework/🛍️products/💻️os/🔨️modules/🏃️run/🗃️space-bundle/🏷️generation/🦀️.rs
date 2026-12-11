//! 🏷️ Immutable, versioned run generations selected by one atomic head.
use super::*;
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::sync::atomic::{AtomicU64, Ordering};

const VERSION: u32 = 1;
const MANIFEST_MAXIMUM: usize = 4 * 1024 * 1024;
static NEXT_GENERATION: AtomicU64 = AtomicU64::new(0);

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Head { version: u32, generation: String }
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Node { archive: String, config_pack: String, config_spr: String }
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Manifest { version: u32, run_pack: String, run_spr: String, nodes: BTreeMap<String, Node> }

/// 📌️ A reader holds one immutable generation even if another writer publishes a new head.
pub struct RunGeneration { run_root: PathBuf, generation: String, path: PathBuf, manifest: Manifest }

fn digest(bytes: &[u8]) -> String { super::super::run_context::run_fingerprint(b"semio.os-run.generation.v1", &[bytes]) }
fn node_key(id: &str) -> String { digest(id.as_bytes()) }
fn failure(message: impl Into<String>) -> RunError { RunError::Host(message.into()) }
fn read_bounded(path: &std::path::Path, maximum: usize) -> Result<Vec<u8>, RunError> {
    let file = std::fs::File::open(path).map_err(|source| RunError::Io { path: path.to_path_buf(), source })?;
    let mut bytes = Vec::new();
    file.take(maximum as u64 + 1).read_to_end(&mut bytes).map_err(|source| RunError::Io { path: path.to_path_buf(), source })?;
    if bytes.len() > maximum { return Err(failure(format!("generation file exceeds bound: {}", path.display()))); }
    Ok(bytes)
}
#[derive(Debug)]
enum NodeReadFailure { Invalid(RunError), Transport(RunError) }
impl NodeReadFailure {
    fn error(self) -> RunError { match self { Self::Invalid(error) | Self::Transport(error) => error } }
}
fn checkpoint(context: &pack::PackTransportContext, phase: pack::PackTransportPhase, bytes: usize) -> Result<(), NodeReadFailure> {
    context.checkpoint(phase, pack::PackTransportCategory::NativeIo, bytes).map_err(|error| NodeReadFailure::Transport(failure(format!("generation read refused: {error}"))))
}
fn read_checked(path: &std::path::Path, expected: &str, archive: bool, context: &pack::PackTransportContext) -> Result<Vec<u8>, NodeReadFailure> {
    use pack::PackTransportPhase::{BeforeOperation, AfterOperation};
    checkpoint(context, BeforeOperation, 0)?;
    let mut file = std::fs::File::open(path).map_err(|source| NodeReadFailure::Invalid(RunError::Io { path: path.to_path_buf(), source }))?;
    let mut bytes = Vec::new();
    let mut page = [0u8; 4096];
    loop {
        checkpoint(context, BeforeOperation, page.len())?;
        let count = file.read(&mut page).map_err(|source| NodeReadFailure::Invalid(RunError::Io { path: path.to_path_buf(), source }))?;
        checkpoint(context, AfterOperation, count)?;
        if count == 0 { break; }
        if archive && bytes.len().saturating_add(count) > protocol::DOCUMENT_ARCHIVE_MAXIMUM_BYTES { return Err(NodeReadFailure::Invalid(failure("generation archive exceeds bound"))); }
        bytes.extend_from_slice(&page[..count]);
    }
    let mut hash = framework_hash::Hasher::new();
    hash.update(b"semio.os-run.generation.v1");
    hash.update(&(bytes.len() as u64).to_le_bytes());
    for chunk in bytes.chunks(4096) {
        checkpoint(context, BeforeOperation, chunk.len())?;
        hash.update(chunk);
        checkpoint(context, AfterOperation, chunk.len())?;
    }
    if hash.finalize().to_hex() != expected { return Err(NodeReadFailure::Invalid(failure(format!("generation digest mismatch: {}", path.display())))); }
    Ok(bytes)
}
fn digest_cancellable(bytes: &[u8], context: &pack::PackTransportContext) -> Result<String, RunError> {
    use pack::PackTransportPhase::{BeforeOperation, AfterOperation};
    let mut hash = framework_hash::Hasher::new();
    hash.update(b"semio.os-run.generation.v1");
    hash.update(&(bytes.len() as u64).to_le_bytes());
    checkpoint(context, BeforeOperation, 0).map_err(NodeReadFailure::error)?;
    for chunk in bytes.chunks(4096) {
        checkpoint(context, BeforeOperation, chunk.len()).map_err(NodeReadFailure::error)?;
        hash.update(chunk);
        checkpoint(context, AfterOperation, chunk.len()).map_err(NodeReadFailure::error)?;
    }
    Ok(hash.finalize().to_hex())
}
async fn decode_archive(bytes: &[u8], context: &pack::PackTransportContext) -> Result<protocol::DocumentArchivePack, NodeReadFailure> {
    use pack::PackTransportPhase::{BeforeOperation, AfterOperation};
    checkpoint(context, BeforeOperation, bytes.len())?;
    let archive = protocol::decode_document_archive_bytes(bytes).await.map_err(|error| NodeReadFailure::Invalid(failure(format!("invalid generation archive: {error}"))))?;
    checkpoint(context, AfterOperation, bytes.len())?;
    Ok(archive)
}
fn write(path: &std::path::Path, bytes: &[u8], context: &pack::PackTransportContext) -> Result<(), RunError> {
    pack::write_atomic(path, bytes, context).map_err(|error| failure(format!("generation write {}: {error}", path.display())))
}
fn json<T: Serialize>(value: &T) -> Result<Vec<u8>, RunError> { serde_json::to_vec(value).map_err(|error| failure(error.to_string())) }
fn node_path(path: &std::path::Path, key: &str, suffix: &str) -> PathBuf { path.join(format!("{key}.{suffix}")) }

struct Candidate { path: PathBuf, committed: bool }
impl Drop for Candidate {
    fn drop(&mut self) { if !self.committed { let _ = std::fs::remove_dir_all(&self.path); } }
}

fn read_head(root: &std::path::Path) -> Result<Option<Head>, RunError> {
    let path = root.join("head.json");
    let bytes = match read_bounded(&path, 4096) {
        Ok(bytes) => bytes,
        Err(RunError::Io { source, .. }) if source.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let head: Head = serde_json::from_slice(&bytes).map_err(|error| failure(format!("invalid generation head: {error}")))?;
    let mut parts = head.generation.split('-');
    if head.version != VERSION || !parts.next().is_some_and(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())) || !parts.next().is_some_and(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())) || parts.next().is_some() { return Err(failure("invalid generation identity")); }
    Ok(Some(head))
}

fn create_candidate(root: &std::path::Path) -> Result<(String, Candidate), RunError> {
    let generations = root.join("generations");
    std::fs::create_dir_all(&generations).map_err(|source| RunError::Io { path: generations.clone(), source })?;
    let (id, candidate) = loop {
        let id = format!("{}-{}", std::process::id(), NEXT_GENERATION.fetch_add(1, Ordering::Relaxed));
        let path = generations.join(&id);
        match std::fs::create_dir(&path) {
        Ok(()) => break (id, Candidate { path, committed: false }),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
        Err(source) => return Err(RunError::Io { path, source }),
        }
    };
    Ok((id, candidate))
}

struct CheckedNode {
    bytes: (Vec<u8>, Vec<u8>, Vec<u8>),
    archive: protocol::DocumentArchivePack,
}
impl RunGeneration {
    /// 📖️ Reads and verifies both members from this generation's immutable run envelope.
    pub fn read_document(&self, context: &pack::PackTransportContext) -> Result<(Vec<u8>, Vec<u8>), RunError> {
        Ok((read_checked(&self.path.join("run.pack"), &self.manifest.run_pack, false, context).map_err(NodeReadFailure::error)?, read_checked(&self.path.join("run.spr"), &self.manifest.run_spr, false, context).map_err(NodeReadFailure::error)?))
    }
    async fn read_node_checked(&self, node_id: &str, context: &pack::PackTransportContext) -> Result<CheckedNode, NodeReadFailure> {
        let key = node_key(node_id);
        checkpoint(context, pack::PackTransportPhase::BeforeOperation, 0)?;
        let node = self.manifest.nodes.get(node_id).ok_or_else(|| NodeReadFailure::Invalid(failure("node absent from generation")))?;
        let bytes = read_checked(&node_path(&self.path, &key, "semio"), &node.archive, true, context)?;
        let archive = decode_archive(&bytes, context).await?;
        let pack = read_checked(&node_path(&self.path, &key, "pack"), &node.config_pack, false, context)?;
        let spr = read_checked(&node_path(&self.path, &key, "spr"), &node.config_spr, false, context)?;
        Ok(CheckedNode { bytes: (bytes, pack, spr), archive })
    }
    #[cfg(test)]
    pub(super) async fn read_node(&self, node_id: &str, context: &pack::PackTransportContext) -> Result<(Vec<u8>, Vec<u8>, Vec<u8>), RunError> {
        Ok(self.read_node_checked(node_id, context).await.map_err(NodeReadFailure::error)?.bytes)
    }
    /// 📦️ Reads a verified node archive from this already head-selected generation.
    pub async fn read_node_archive(&self, node_id: &str, context: &pack::PackTransportContext) -> Result<protocol::DocumentArchivePack, RunError> {
        Ok(self.read_node_checked(node_id, context).await.map_err(NodeReadFailure::error)?.archive)
    }

    /// 🧩️ A cache hit is usable only when its archive decodes and both config files verify.
    pub async fn has_complete_node(&self, node_id: &str, context: &pack::PackTransportContext) -> Result<bool, RunError> {
        match self.read_node_checked(node_id, context).await { Ok(_) => Ok(true), Err(NodeReadFailure::Invalid(_)) => Ok(false), Err(NodeReadFailure::Transport(error)) => Err(error) }
    }

}

impl SpaceBundle {
    fn run_generation_root(&self, run_id: &str) -> Result<PathBuf, RunError> {
        if run_id.is_empty() { return Err(failure("empty run id")); }
        Ok(self.root.join("runs").join(node_key(run_id)))
    }
    /// 📌️ Resolves the head once; committed generation directories are never reclaimed here.
    pub fn open_run_generation(&self, run_id: &str) -> Result<Option<RunGeneration>, RunError> {
        Self::open_generation_root(self.run_generation_root(run_id)?)
    }
    /// 📌️ Resolves the separate failed-run diagnostic head.
    pub fn open_run_failure(&self, run_id: &str) -> Result<Option<RunGeneration>, RunError> {
        Self::open_generation_root(self.run_generation_root(run_id)?.join("failure"))
    }
    fn open_generation_root(root: PathBuf) -> Result<Option<RunGeneration>, RunError> {
        let Some(head) = read_head(&root)? else { return Ok(None); };
        let path = root.join("generations").join(&head.generation);
        let manifest: Manifest = serde_json::from_slice(&read_bounded(&path.join("manifest.json"), MANIFEST_MAXIMUM)?).map_err(|error| failure(format!("invalid generation manifest: {error}")))?;
        if manifest.version != VERSION { return Err(failure("unsupported generation version")); }
        Ok(Some(RunGeneration { run_root: root, generation: head.generation, path, manifest }))
    }
    /// 🩺️ Publishes failed run diagnostics under a separate atomic head.
    pub fn publish_run_failure(&self, run_id: &str, pack: &[u8], spr: &[u8], context: &pack::PackTransportContext) -> Result<(), RunError> {
        let root = self.run_generation_root(run_id)?.join("failure");
        let (id, mut candidate) = create_candidate(&root)?;
        write(&candidate.path.join("run.pack"), pack, context)?;
        write(&candidate.path.join("run.spr"), spr, context)?;
        let manifest = Manifest { version: VERSION, run_pack: digest_cancellable(pack, context)?, run_spr: digest_cancellable(spr, context)?, nodes: BTreeMap::new() };
        write(&candidate.path.join("manifest.json"), &json(&manifest)?, context)?;
        write(&root.join("head.json"), &json(&Head { version: VERSION, generation: id })?, context)?;
        candidate.committed = true;
        Ok(())
    }

    /// 🚀️ Stages a complete successful run before replacing the sole generation head.
    pub async fn publish_run_generation(&self, run_id: &str, pack: &[u8], spr: &[u8], sink: &RunSink, prior: Option<&RunGeneration>, context: &pack::PackTransportContext) -> Result<(), RunError> {
        use semio_framework_artifact_workflow_run::RunStatus;
        if !sink.document.sealed || sink.document.status != RunStatus::Succeeded { return Err(failure("only sealed successful runs can be published")); }
        let root = self.run_generation_root(run_id)?;
        if prior.is_some_and(|generation| generation.run_root != root) { return Err(failure("prior generation belongs to another run")); }
        let (id, mut candidate) = create_candidate(&root)?;
        write(&candidate.path.join("run.pack"), pack, context)?;
        write(&candidate.path.join("run.spr"), spr, context)?;
        let mut nodes = BTreeMap::new();
        for record in &sink.document.node_records {
            if record.node_id.is_empty() || nodes.contains_key(&record.node_id) { return Err(failure("duplicate or empty run node id")); }
            let (archive, config_pack, config_spr) = match record.status {
                RunNodeStatus::Computed => {
                    let archive = sink.node_artifacts.get(&record.node_id).ok_or_else(|| failure("computed node archive missing"))?;
                    let (pack, spr) = sink.node_configs.get(&record.node_id).ok_or_else(|| failure("computed node config missing"))?;
                    checkpoint(context, pack::PackTransportPhase::BeforeOperation, 0).map_err(NodeReadFailure::error)?;
                    let bytes = protocol::encode_document_archive_bytes(archive).map_err(|error| failure(error.to_string()))?;
                    checkpoint(context, pack::PackTransportPhase::AfterOperation, bytes.len()).map_err(NodeReadFailure::error)?;
                    decode_archive(&bytes, context).await.map_err(NodeReadFailure::error)?;
                    (bytes, pack.clone(), spr.clone())
                }
                RunNodeStatus::CacheHit => prior.ok_or_else(|| failure("cache hit has no prior generation"))?.read_node_checked(&record.node_id, context).await.map_err(NodeReadFailure::error)?.bytes,
                RunNodeStatus::Failed => return Err(failure("failed node cannot be published")),
            };
            let key = node_key(&record.node_id);
            write(&node_path(&candidate.path, &key, "semio"), &archive, context)?;
            write(&node_path(&candidate.path, &key, "pack"), &config_pack, context)?;
            write(&node_path(&candidate.path, &key, "spr"), &config_spr, context)?;
            nodes.insert(record.node_id.clone(), Node { archive: digest_cancellable(&archive, context)?, config_pack: digest_cancellable(&config_pack, context)?, config_spr: digest_cancellable(&config_spr, context)? });
        }
        let manifest = Manifest { version: VERSION, run_pack: digest_cancellable(pack, context)?, run_spr: digest_cancellable(spr, context)?, nodes };
        let encoded = json(&manifest)?;
        if encoded.len() > MANIFEST_MAXIMUM { return Err(failure("generation manifest exceeds bound")); }
        write(&candidate.path.join("manifest.json"), &encoded, context)?;
        let lock_path = root.join("writer.lock");
        let lock = std::fs::OpenOptions::new().write(true).create(true).truncate(false).open(&lock_path).map_err(|source| RunError::Io { path: lock_path, source })?;
        lock.try_lock().map_err(|error| failure(format!("run generation writer lock unavailable: {error}")))?;
        let current = read_head(&root)?;
        if current.as_ref().map(|head| head.generation.as_str()) != prior.map(|generation| generation.generation.as_str()) { return Err(failure("run generation prior head is stale")); }
        write(&root.join("head.json"), &json(&Head { version: VERSION, generation: id })?, context)?;
        candidate.committed = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_artifact_workflow_run::{RunNodeRecord, RunStatus};
    struct Policy;
    impl pack::PackTransportPolicy for Policy {
        fn checkpoint(&self, _: pack::PackTransportProgress) -> Result<(), semio_framework_value::ValueError> { Ok(()) }
        fn progress(&self, _: pack::PackTransportProgress) {}
    }
    struct CancelAfterRead;
    impl pack::PackTransportPolicy for CancelAfterRead {
        fn checkpoint(&self, event: pack::PackTransportProgress) -> Result<(), semio_framework_value::ValueError> {
            if event.phase == pack::PackTransportPhase::AfterOperation && event.bytes > 0 { Err(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::Canceled, "cancel read")) } else { Ok(()) }
        }
        fn progress(&self, _: pack::PackTransportProgress) {}
    }
    struct CountArchivePasses(usize, std::sync::Arc<AtomicU64>);
    impl pack::PackTransportPolicy for CountArchivePasses {
        fn checkpoint(&self, event: pack::PackTransportProgress) -> Result<(), semio_framework_value::ValueError> {
            if event.phase == pack::PackTransportPhase::BeforeOperation && event.bytes == self.0 {
                self.1.fetch_add(1, Ordering::Relaxed);
            }
            Ok(())
        }
        fn progress(&self, _: pack::PackTransportProgress) {}
    }
    fn context() -> pack::PackTransportContext {
        pack::PackTransportContext::try_new(pack::TransportAdmission::new(1 << 20, 0), Policy).ok().unwrap()
    }
    async fn sink(node: &str, status: RunNodeStatus) -> RunSink {
        let mut document = semio_framework_artifact_workflow_run::empty_run_document().await;
        document.sealed = true;
        document.status = RunStatus::Succeeded;
        document.node_records.push(RunNodeRecord { node_id: node.into(), status, document_fingerprint: String::new(), config_fingerprint: String::new(), input_fingerprints: Vec::new(), output_fingerprints: Vec::new(), outputs: Vec::new(), duration_ms: 0.0 });
        RunSink::new(document)
    }
    #[semio_framework_async_macros::async_test]
    async fn generation_publication_preserves_readers_and_carries_clean_nodes() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️run-generation.json")).unwrap();
        let node = fixture["first"]["node"].as_str().unwrap();
        let first = fixture["first"]["document"].as_str().unwrap().as_bytes();
        let second = fixture["second"]["document"].as_str().unwrap().as_bytes();
        let root = std::env::temp_dir().join(format!("semio-generation-{}-{}", std::process::id(), NEXT_GENERATION.fetch_add(1, Ordering::Relaxed)));
        let bundle = SpaceBundle::open(&root);
        let active = context();
        assert!(bundle.open_run_generation("run").unwrap().is_none());
        let mut computed = sink(node, RunNodeStatus::Computed).await;
        computed.write_node_artifact(node, protocol::DocumentArchivePack::default());
        computed.write_node_config(node, b"config".to_vec(), b"spr".to_vec());
        bundle.publish_run_generation("run", first, b"one", &computed, None, &active).await.unwrap();
        let old = bundle.open_run_generation("run").unwrap().unwrap();
        assert!(old.has_complete_node(node, &active).await.unwrap());
        let archive = protocol::DocumentArchivePack::default();
        let size = protocol::encode_document_archive_bytes(&archive).unwrap().len();
        assert!((7..4096).contains(&size));
        let passes = std::sync::Arc::new(AtomicU64::new(0));
        let measured = pack::PackTransportContext::try_new(
            pack::TransportAdmission::new(1 << 20, 0), CountArchivePasses(size, passes.clone()),
        ).ok().unwrap();
        assert_eq!(old.read_node_archive(node, &measured).await.unwrap(), archive);
        let semantic = &fixture["semanticRead"];
        assert_eq!(passes.load(Ordering::Relaxed), semantic["archivePasses"].as_array().unwrap().len() as u64);
        assert_eq!(old.read_node_archive("missing", &active).await.is_err(), semantic["missingNodeRefused"].as_bool().unwrap());
        let cached = sink(node, RunNodeStatus::CacheHit).await;
        let canceled = context();
        canceled.cancel();
        assert!(old.read_document(&canceled).is_err());
        assert!(old.has_complete_node(node, &canceled).await.is_err());
        assert_eq!(old.read_node_archive(node, &canceled).await.is_err(), semantic["cancelledReadRefused"].as_bool().unwrap());
        let interrupted = pack::PackTransportContext::try_new(pack::TransportAdmission::new(1 << 20, 0), CancelAfterRead).ok().unwrap();
        assert!(old.read_document(&interrupted).is_err());
        assert!(old.has_complete_node(node, &interrupted).await.is_err());
        assert!(bundle.publish_run_generation("run", second, b"two", &cached, Some(&old), &canceled).await.is_err());
        assert_eq!(bundle.open_run_generation("run").unwrap().unwrap().read_document(&active).unwrap().0, first);
        assert_eq!(std::fs::read_dir(old.run_root.join("generations")).unwrap().count(), 1);
        bundle.publish_run_generation("run", second, b"two", &cached, Some(&old), &active).await.unwrap();
        let new = bundle.open_run_generation("run").unwrap().unwrap();
        assert_eq!(old.read_document(&active).unwrap().0, first);
        assert_eq!(new.read_document(&active).unwrap().0, second);
        assert!(new.has_complete_node(node, &active).await.unwrap());
        assert_eq!(old.read_node(node, &active).await.unwrap(), new.read_node(node, &active).await.unwrap());
        let stale = fixture["stale"]["document"].as_str().unwrap().as_bytes();
        assert!(bundle.publish_run_generation("run", stale, b"", &cached, Some(&old), &active).await.is_err());
        assert!(bundle.publish_run_generation("run", stale, b"", &computed, None, &active).await.is_err());
        assert_eq!(bundle.open_run_generation("run").unwrap().unwrap().read_document(&active).unwrap().0, second);
        assert_eq!(std::fs::read_dir(old.run_root.join("generations")).unwrap().count(), 2);
        assert!(bundle.open_run_failure("run").unwrap().is_none());
        bundle.publish_run_failure("run", b"diagnostic", b"failure-spr", &active).unwrap();
        assert_eq!(bundle.open_run_failure("run").unwrap().unwrap().read_document(&active).unwrap().0, b"diagnostic");
        assert!(bundle.publish_run_failure("run", b"canceled", b"", &canceled).is_err());
        assert_eq!(bundle.open_run_failure("run").unwrap().unwrap().read_document(&active).unwrap().0, b"diagnostic");
        assert_eq!(bundle.open_run_generation("run").unwrap().unwrap().read_document(&active).unwrap().0, second);
        let incomplete = sink("missing", RunNodeStatus::Computed).await;
        assert!(bundle.publish_run_generation("run", b"rejected", b"", &incomplete, Some(&new), &active).await.is_err());
        assert_eq!(bundle.open_run_generation("run").unwrap().unwrap().read_document(&active).unwrap().0, second);
        let failed = sink("failed", RunNodeStatus::Failed).await;
        assert!(bundle.publish_run_generation("run", b"rejected", b"", &failed, Some(&new), &active).await.is_err());
        std::fs::write(node_path(&old.path, &node_key(node), "pack"), b"corrupt").unwrap();
        assert!(!old.has_complete_node(node, &active).await.unwrap());
        assert!(bundle.publish_run_generation("run", b"rejected", b"", &cached, Some(&old), &active).await.is_err());
        assert_eq!(bundle.open_run_generation("run").unwrap().unwrap().read_document(&active).unwrap().0, second);
        std::fs::remove_dir_all(root).unwrap();
    }
}
