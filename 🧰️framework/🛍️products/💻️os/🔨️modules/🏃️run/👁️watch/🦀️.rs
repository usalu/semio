//! 👁️ Neutral, bounded Studio watch events and the authored inputs of one selected workflow.
use super::Workflow;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, Read};
use std::path::Path;

/// 📏️ Bounds one event frame before its JSON is decoded.
pub const STUDIO_WATCH_MAX_FRAME_BYTES: usize = 1 << 20;

/// 📍️ One path relative to the Studio bundle, with directory changes covering descendants.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct StudioWatchPath {
    pub path: String,
    pub directory: bool,
}

/// 📬️ One event from an independently supplied watcher; overflow requires a full rescan.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct StudioWatchEvent {
    pub version: u8,
    pub overflow: bool,
    pub paths: Vec<StudioWatchPath>,
}

fn valid_relative(path: &str) -> bool {
    !path.is_empty() && path.chars().count() <= 4096 && !path.chars().any(|value| matches!(value, '\\' | ':' | '\0')) && path.split('/').all(|part| !part.is_empty() && part != "." && part != "..")
}

impl StudioWatchEvent {
    /// 📥️ Decodes a bounded closed event and rejects nonportable paths.
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > STUDIO_WATCH_MAX_FRAME_BYTES { return Err("Studio watch frame exceeds its bound".into()); }
        let event: Self = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
        event.validate()?;
        Ok(event)
    }

    fn validate(&self) -> Result<(), String> {
        if self.version != 1 || self.paths.len() > 4096 || self.paths.iter().any(|entry| !valid_relative(&entry.path)) {
            return Err("Invalid Studio watch event".into());
        }
        Ok(())
    }
}

fn receive_frame(reader: &mut impl BufRead) -> Result<Option<Vec<u8>>, String> {
    let mut frame = Vec::new();
    loop {
        let chunk = reader.fill_buf().map_err(|error| error.to_string())?;
        if chunk.is_empty() {
            return if frame.is_empty() { Ok(None) } else { Err("Incomplete Studio watch frame".into()) };
        }
        let end = chunk.iter().position(|byte| *byte == b'\n');
        let length = end.unwrap_or(chunk.len());
        if frame.len().saturating_add(length) > STUDIO_WATCH_MAX_FRAME_BYTES { return Err("Studio watch frame exceeds its bound".into()); }
        frame.extend_from_slice(&chunk[..length]);
        let consumed = length + usize::from(end.is_some());
        reader.consume(consumed);
        if end.is_some() { return Ok(Some(frame)); }
    }
}

/// 🚦️ Requires the event source to subscribe before the first watched run.
pub fn receive_studio_watch_ready(reader: &mut impl BufRead) -> Result<(), String> {
    let frame = receive_frame(reader)?.ok_or("Studio watch stream closed before ready")?;
    let value: serde_json::Value = serde_json::from_slice(&frame).map_err(|error| error.to_string())?;
    if value != serde_json::json!({"version": 1, "ready": true}) { return Err("Invalid Studio watch ready frame".into()); }
    Ok(())
}

/// 📡️ Receives newline-delimited events from any buffered operating-system event source.
pub fn receive_studio_watch_event(reader: &mut impl BufRead) -> Result<Option<StudioWatchEvent>, String> {
    receive_frame(reader)?.map(|frame| StudioWatchEvent::decode(&frame)).transpose()
}

/// 🎯️ The source files a selected graph consumes; run and cache outputs are excluded.
pub struct StudioWatchScope {
    paths: BTreeSet<String>,
}

impl StudioWatchScope {
    /// 🧭️ Collects workflow Pack/SPR and selected node artifact/config Pack/SPR paths.
    pub fn from_workflow(graph: &Workflow) -> Result<Self, String> {
        let mut paths = BTreeSet::from(["space.space.pack".to_owned(), "space.space.spr".to_owned()]);
        for node in &graph.nodes {
            for reference in [&node.artifact_ref, &node.config_ref] {
                if reference.is_empty() { continue; }
                if !valid_relative(reference) { return Err("Invalid Studio artifact reference".into()); }
                paths.insert(format!("artifacts/{reference}.pack"));
                paths.insert(format!("artifacts/{reference}.spr"));
            }
        }
        Ok(Self { paths })
    }

    /// 📋️ Iterates the bundle-relative paths that must be captured.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.paths.iter().map(String::as_str)
    }

    /// 🔎️ Tests a validated event, treating overflow as a request to rescan all inputs.
    pub fn affected(&self, event: &StudioWatchEvent) -> Result<bool, String> {
        event.validate()?;
        Ok(event.overflow || event.paths.iter().any(|entry| self.paths.iter().any(|path| path == &entry.path || entry.directory && path.strip_prefix(&entry.path).is_some_and(|suffix| suffix.starts_with('/')))))
    }
}

/// 🔁️ Coalesces relevant changes without losing events that arrive during a run.
pub struct StudioWatchCoordinator {
    scope: StudioWatchScope,
    pending: bool,
    running: bool,
    cancelled: bool,
    revision: u64,
}

impl StudioWatchCoordinator {
    /// 🌱️ Requests the initial run after the event receiver is ready.
    pub fn new(scope: StudioWatchScope) -> Self {
        Self { scope, pending: true, running: false, cancelled: false, revision: 0 }
    }

    /// 📬️ Retains a relevant event until a run has observed it.
    pub fn observe(&mut self, event: &StudioWatchEvent) -> Result<bool, String> {
        let affected = self.scope.affected(event)?;
        if event.overflow || event.paths.iter().any(|entry| entry.path == "artifacts" || entry.path.starts_with("artifacts/") || entry.path == "space.space.pack" || entry.path == "space.space.spr") {
            self.revision = self.revision.checked_add(1).ok_or("Studio watch event sequence exhausted")?;
        }
        if affected && !self.cancelled { self.pending = true; }
        Ok(affected)
    }

    /// 📏️ Captures a fence before parsing the workflow and reading its selected source set.
    pub fn snapshot_revision(&self) -> u64 { self.revision }

    /// ✅️ Admits a snapshot only while no authored source or overflow crossed its fence.
    pub fn snapshot_is_current(&self, revision: u64) -> bool { !self.cancelled && revision == self.revision }

    /// ▶️ Starts at most one run, consuming the current pending notification.
    pub fn begin(&mut self) -> bool {
        if self.cancelled || self.running || !self.pending { return false; }
        self.pending = false;
        self.running = true;
        true
    }

    /// 🏁️ Retains a retry and any events received during the completed run.
    pub fn finish(&mut self, retry: bool) -> Result<(), String> {
        if !self.running { return Err("No Studio watch run is active".into()); }
        self.running = false;
        if retry && !self.cancelled { self.pending = true; }
        Ok(())
    }

    /// 🔄️ Installs the scope of the validated workflow for the next event.
    pub fn set_scope(&mut self, scope: StudioWatchScope) {
        if self.scope.paths != scope.paths && !self.cancelled { self.pending = true; }
        self.scope = scope;
    }

    /// 🛑️ Prevents new runs after the receiver or caller is cancelled.
    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.pending = false;
    }
}

/// 🚦️ Distinguishes a transient incomplete input from cancellation and a durable failure.
#[derive(Debug)]
pub enum StudioWatchSnapshotError {
    Retry(String),
    Cancelled,
    Failed(String),
}

impl std::fmt::Display for StudioWatchSnapshotError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Retry(message) | Self::Failed(message) => formatter.write_str(message),
            Self::Cancelled => formatter.write_str("Studio watch snapshot cancelled"),
        }
    }
}

impl std::error::Error for StudioWatchSnapshotError {}

/// 📦️ A Pack and its optional SPR as observed consistently in two passes.
#[derive(Debug, PartialEq, Eq)]
pub struct StudioWatchPair {
    pub pack: Vec<u8>,
    pub spr: Option<Vec<u8>>,
}

pub(super) fn confirm_studio_watch_pair(first: (Option<Vec<u8>>, Option<Vec<u8>>), second: (Option<Vec<u8>>, Option<Vec<u8>>), history_required: bool) -> Result<StudioWatchPair, StudioWatchSnapshotError> {
    if first != second { return Err(StudioWatchSnapshotError::Retry("Studio input changed while read".into())); }
    let (pack, spr) = first;
    let pack = pack.ok_or_else(|| StudioWatchSnapshotError::Retry("Studio Pack is not present".into()))?;
    if history_required && spr.is_none() { return Err(StudioWatchSnapshotError::Retry("Studio SPR is not present".into())); }
    Ok(StudioWatchPair { pack, spr })
}

fn read_member(path: &Path, maximum: u64, progress: &mut dyn FnMut(&Path, u64) -> bool) -> Result<Option<Vec<u8>>, StudioWatchSnapshotError> {
    let mut file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(StudioWatchSnapshotError::Failed(format!("{}: {error}", path.display()))),
    };
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 65536];
    loop {
        if !progress(path, bytes.len() as u64) { return Err(StudioWatchSnapshotError::Cancelled); }
        let count = file.read(&mut chunk).map_err(|error| StudioWatchSnapshotError::Failed(format!("{}: {error}", path.display())))?;
        if count == 0 { return Ok(Some(bytes)); }
        if (bytes.len() as u64).saturating_add(count as u64) > maximum { return Err(StudioWatchSnapshotError::Failed(format!("{} exceeds the Studio input bound", path.display()))); }
        bytes.extend_from_slice(&chunk[..count]);
    }
}

/// 📸️ Reads each member twice with a caller-provided byte bound and cancellation/progress port.
pub fn capture_studio_watch_pair(pack: &Path, spr: &Path, history_required: bool, maximum_member_bytes: u64, progress: &mut dyn FnMut(&Path, u64) -> bool) -> Result<StudioWatchPair, StudioWatchSnapshotError> {
    let first = (read_member(pack, maximum_member_bytes, progress)?, read_member(spr, maximum_member_bytes, progress)?);
    let second = (read_member(pack, maximum_member_bytes, progress)?, read_member(spr, maximum_member_bytes, progress)?);
    confirm_studio_watch_pair(first, second, history_required)
}

/// 📚️ Reads the entire selected source set twice before admitting any of its pairs.
pub fn capture_studio_watch_scope(scope: &StudioWatchScope, root: &Path, required_history: &BTreeSet<String>, maximum_member_bytes: u64, progress: &mut dyn FnMut(&Path, u64) -> bool) -> Result<BTreeMap<String, StudioWatchPair>, StudioWatchSnapshotError> {
    let mut read_pass = || -> Result<BTreeMap<String, Option<Vec<u8>>>, StudioWatchSnapshotError> {
        scope.paths().map(|path| Ok((path.to_owned(), read_member(&root.join(path), maximum_member_bytes, progress)?))).collect()
    };
    let first = read_pass()?;
    let second = read_pass()?;
    confirm_studio_watch_scope(first, second, required_history)
}

pub(super) fn confirm_studio_watch_scope(first: BTreeMap<String, Option<Vec<u8>>>, second: BTreeMap<String, Option<Vec<u8>>>, required_history: &BTreeSet<String>) -> Result<BTreeMap<String, StudioWatchPair>, StudioWatchSnapshotError> {
    if first != second { return Err(StudioWatchSnapshotError::Retry("Studio source set changed while read".into())); }
    let mut pairs = BTreeMap::new();
    for (path, pack) in &first {
        let Some(stem) = path.strip_suffix(".pack") else { continue };
        let spr = format!("{stem}.spr");
        let pair = confirm_studio_watch_pair((pack.clone(), first.get(&spr).cloned().flatten()), (pack.clone(), second.get(&spr).cloned().flatten()), required_history.contains(&spr))?;
        pairs.insert(stem.to_owned(), pair);
    }
    Ok(pairs)
}

/// 🧬️ Uses the canonical Pack/SPR compatibility check before a watched workflow is admitted.
pub async fn parse_studio_watch_workflow(pair: &StudioWatchPair) -> Result<semio_framework_artifact_workflow_workflow::WorkflowSnapshot, StudioWatchSnapshotError> {
    let parsed: semio_os_kernel::os_store::text_format::ParsedDocumentText<semio_framework_artifact_workflow_workflow::WorkflowSnapshot, semio_framework_artifact_workflow_workflow::WorkflowMutation> = semio_os_kernel::os_store::text_format::parse_document_pack(&pair.pack, pair.spr.as_deref().unwrap_or_default(), &semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(|error| StudioWatchSnapshotError::Retry(error.to_string()))?;
    Ok(parsed.into_snapshot())
}

/// 🧳️ The exact authored bytes and workflow selected for one watched run.
pub struct StudioWatchInputs {
    pub snapshot: semio_framework_artifact_workflow_workflow::WorkflowSnapshot,
    pub graph: Workflow,
    pub scope: StudioWatchScope,
    pub pairs: BTreeMap<String, StudioWatchPair>,
    pub documents: BTreeMap<String, (Vec<u8>, Vec<u8>)>,
    pub configs: BTreeMap<String, (Vec<u8>, Vec<u8>)>,
}

/// 🧭️ Parses the captured workflow, selects its graph, then captures every selected source.
pub async fn capture_studio_watch_inputs(root: &Path, target: Option<&str>, required_history: &BTreeSet<String>, maximum_member_bytes: u64, progress: &mut dyn FnMut(&Path, u64) -> bool) -> Result<StudioWatchInputs, StudioWatchSnapshotError> {
    let workflow_pair = capture_studio_watch_pair(&root.join("space.space.pack"), &root.join("space.space.spr"), required_history.contains("space.space.spr"), maximum_member_bytes, progress)?;
    let snapshot = parse_studio_watch_workflow(&workflow_pair).await?;
    let mut graph = snapshot.graph.clone();
    if let Some(target) = target { super::select_workflow_target(&mut graph, target).map_err(|error| StudioWatchSnapshotError::Retry(error.to_string()))?; }
    let scope = StudioWatchScope::from_workflow(&graph).map_err(StudioWatchSnapshotError::Retry)?;
    let pairs = capture_studio_watch_scope(&scope, root, required_history, maximum_member_bytes, progress)?;
    if pairs.get("space.space") != Some(&workflow_pair) { return Err(StudioWatchSnapshotError::Retry("Studio workflow changed while sources were captured".into())); }
    let source = |reference: &str| -> Result<(Vec<u8>, Vec<u8>), StudioWatchSnapshotError> {
        if reference.is_empty() { return Ok((Vec::new(), Vec::new())); }
        let pair = pairs.get(&format!("artifacts/{reference}")).ok_or_else(|| StudioWatchSnapshotError::Retry("Studio source was not captured".into()))?;
        Ok((pair.pack.clone(), pair.spr.clone().unwrap_or_default()))
    };
    let mut documents = BTreeMap::new();
    let mut configs = BTreeMap::new();
    for node in &graph.nodes {
        documents.insert(node.artifact_ref.clone(), source(&node.artifact_ref)?);
        configs.insert(node.config_ref.clone(), source(&node.config_ref)?);
    }
    Ok(StudioWatchInputs { snapshot, graph, scope, pairs, documents, configs })
}
