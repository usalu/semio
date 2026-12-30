
use super::*;
use semio_framework::{MediaPortDirection, MediaPortSpec};
use workflow::{WORKFLOW_SCHEMA, WorkflowMediaPort, placeholder_media_contract};

//#region 🔖️TestMediaCache
/// 🧪️ Test-local map-backed `MediaCache` for exercising cached runner outputs.
#[derive(Default)]
struct TestMediaCache {
    entries: HashMap<String, Media>,
    capacity: Option<usize>,
}

impl MediaCache for TestMediaCache {
    fn get(&self, fingerprint: &MediaFingerprint) -> Option<Media> {
        self.entries.get(&fingerprint.0).cloned()
    }

    fn put(&mut self, fingerprint: &MediaFingerprint, media: &Media) {
        if self.capacity.is_some_and(|capacity| self.entries.len() >= capacity) {
            self.entries.clear();
        }
        self.entries.insert(fingerprint.0.clone(), media.clone());
    }
}
//#endregion 🔖️TestMediaCache

/// 🧪️ A fake `AppChannelHost` for tests: no wasm at all, just a per-instance document/config, a
/// fixed structured output per port, and an in-process `InMemoryBlobStore` — enough to interpret
/// the exact `AppCommand`/`AppFrame` frame script `SpaceRunner::compute_node` sends, so
/// `SpaceRunner`'s dirty/clean bookkeeping can be exercised without a real program.
/// 🧪️ Outputs are keyed by app id, not by handle — a real app's export is a function of its
/// document/logic, not of the ephemeral instance handle a host happens to mint this call, and a
/// node genuinely does get re-opened (a fresh handle) on every dirty re-run.
///
/// 🗃️ Whole-document loads follow the guest's stepped archive protocol (`📓️api-stepped-document-load.md` §2–§3): an
/// admission keyed by its own sequence that needs both pack and spr, `fold_per_poll` history operations folded per poll
/// (`total` = one per `.spr` byte plus the commit), a cancel restoring the previous document with zero trace, an
/// acknowledgement releasing the terminal, and every other command refused `document.loading` while a load is live.
/// A structured media input of [`FAKE_DOCUMENT_SCHEMA`] is a whole document of the node's own schema: the fake guest admits it as
/// such a load under the import's own sequence and answers its pending status, like `consume_media` does.
/// `sent` records every command each handle received, so a law can name exactly what a node was sent.
#[derive(Default)]
struct FakeHost {
    documents: HashMap<u32, (Vec<u8>, Vec<u8>)>,
    configs: HashMap<u32, (Vec<u8>, Vec<u8>)>,
    handle_app: HashMap<u32, String>,
    outputs: HashMap<(String, String), Media>,
    blob_store: InMemoryBlobStore,
    next: u32,
    imported: Vec<(u32, String, Media)>,
    loads: HashMap<u32, FakeLoad>,
    fold_per_poll: u64,
    polls: usize,
    cancel_at_poll: Option<usize>,
    run_cancel: Arc<Mutex<Option<CancelToken>>>,
    fault_at_poll: Option<usize>,
    sent: Vec<(u32, &'static str)>,
}

/// 🎞️ The document schema every [`FakeHost`] node owns: a structured media input of it replaces the node's whole document.
const FAKE_DOCUMENT_SCHEMA: &str = "fake.document";

/// 📜️ History operations the whole document a media input carries stands for in [`FakeHost`]'s fold model.
const FAKE_MEDIA_DOCUMENT_HISTORY: usize = 40;

/// 🗃️ One live archive load inside [`FakeHost`].
struct FakeLoad {
    operation: u64,
    document: (Vec<u8>, Vec<u8>),
    completed: u64,
    total: u64,
    state: protocol::DocumentArchiveLoadState,
    cancel_requested: bool,
    fault: Vec<u8>,
}

impl FakeLoad {
    fn terminal(&self) -> bool {
        matches!(self.state, protocol::DocumentArchiveLoadState::Ready | protocol::DocumentArchiveLoadState::Cancelled | protocol::DocumentArchiveLoadState::Fault)
    }

    fn status(&self) -> protocol::DocumentArchiveLoadStatus {
        protocol::DocumentArchiveLoadStatus { operation: self.operation, state: self.state, completed: self.completed, total: self.total, ahead: 0, fault: self.fault.clone() }
    }
}

/// 🏷️ The command name a law compares a node's sent script against.
fn command_name(command: &AppCommand) -> &'static str {
    match command {
        AppCommand::SetMergePolicy { .. } => "SetMergePolicy",
        AppCommand::LoadConfig { .. } => "LoadConfig",
        AppCommand::LoadDocumentArchive { .. } => "LoadDocumentArchive",
        AppCommand::InspectDocumentArchive { .. } => "InspectDocumentArchive",
        AppCommand::PollDocumentArchiveLoad { .. } => "PollDocumentArchiveLoad",
        AppCommand::CancelDocumentArchiveLoad { .. } => "CancelDocumentArchiveLoad",
        AppCommand::AcknowledgeDocumentArchiveLoad { .. } => "AcknowledgeDocumentArchiveLoad",
        AppCommand::MediaIn { .. } => "MediaIn",
        AppCommand::MediaOut { .. } => "MediaOut",
        AppCommand::MediaFingerprint { .. } => "MediaFingerprint",
        AppCommand::ReadDocument { .. } => "ReadDocument",
        AppCommand::ReadState { .. } => "ReadState",
        AppCommand::ReadConfig { .. } => "ReadConfig",
        _ => "other",
    }
}

impl FakeHost {
    fn set_output(&mut self, app_id: &str, port: &str, json: &str) {
        self.outputs.insert((app_id.to_string(), port.to_string()), Media { media_type: fake_media_type(), payload: MediaPayload::Structured { schema: "test".into(), json: json.into() } });
    }

    /// 🎞️ Makes `port` of `app_id` export a whole document of [`FAKE_DOCUMENT_SCHEMA`].
    fn set_document_output(&mut self, app_id: &str, port: &str, json: &str) {
        self.outputs.insert((app_id.to_string(), port.to_string()), Media { media_type: fake_media_type(), payload: MediaPayload::Structured { schema: FAKE_DOCUMENT_SCHEMA.into(), json: json.into() } });
    }

    /// 🗃️ Answers one archive-load command the way the guest does, or `None` for every other command.
    fn archive_frame(&mut self, node: u32, command: &AppCommand) -> Option<AppFrame> {
        let refuse = |seq: u64, code: &str| AppFrame::Error { in_reply_to: Some(seq), fault: run_fault_bytes(code, "refused by the fake guest"), report: Vec::new() };
        Some(match command {
            AppCommand::LoadDocumentArchive { seq, archive } => {
                if self.loads.contains_key(&node) {
                    refuse(*seq, "document.loading")
                } else if archive.parent_pack.is_empty() || archive.parent_spr.is_empty() {
                    refuse(*seq, "plugin.sdk")
                } else {
                    let document = (archive.parent_pack.clone(), archive.parent_spr.clone());
                    let total = document.1.len() as u64 + 1;
                    self.loads.insert(node, FakeLoad { operation: *seq, document, completed: 0, total, state: protocol::DocumentArchiveLoadState::Pending, cancel_requested: false, fault: Vec::new() });
                    AppFrame::Done { in_reply_to: *seq }
                }
            }
            AppCommand::PollDocumentArchiveLoad { seq, operation } => {
                self.polls += 1;
                let polls = self.polls;
                if self.cancel_at_poll == Some(polls) {
                    if let Some(token) = self.run_cancel.lock().expect("run cancel slot").as_ref() {
                        token.cancel_now();
                    }
                }
                let fault_now = self.fault_at_poll == Some(polls);
                let fold = self.fold_per_poll.max(1);
                let Some(load) = self.loads.get_mut(&node).filter(|load| load.operation == *operation) else { return Some(refuse(*seq, "plugin.sdk")) };
                if !load.terminal() {
                    if load.cancel_requested {
                        load.state = protocol::DocumentArchiveLoadState::Cancelled;
                    } else if fault_now {
                        load.state = protocol::DocumentArchiveLoadState::Fault;
                        load.fault = run_fault_bytes("document.archive-rejected", "the fake guest rejected the archive");
                    } else {
                        load.completed = (load.completed + fold).min(load.total);
                        load.state = if load.completed == load.total { protocol::DocumentArchiveLoadState::Ready } else { protocol::DocumentArchiveLoadState::Running };
                    }
                }
                let status = load.status();
                if status.state == protocol::DocumentArchiveLoadState::Ready {
                    self.documents.insert(node, load.document.clone());
                }
                AppFrame::DocumentArchiveLoad { in_reply_to: *seq, status }
            }
            AppCommand::CancelDocumentArchiveLoad { seq, operation } => match self.loads.get_mut(&node).filter(|load| load.operation == *operation) {
                Some(load) if !load.terminal() || load.state == protocol::DocumentArchiveLoadState::Cancelled => {
                    load.cancel_requested = true;
                    AppFrame::Done { in_reply_to: *seq }
                }
                _ => refuse(*seq, "plugin.sdk"),
            },
            AppCommand::AcknowledgeDocumentArchiveLoad { seq, operation } => match self.loads.get(&node).filter(|load| load.operation == *operation) {
                Some(load) if load.terminal() => {
                    self.loads.remove(&node);
                    AppFrame::Done { in_reply_to: *seq }
                }
                _ => refuse(*seq, "plugin.sdk"),
            },
            other if self.loads.contains_key(&node) => refuse(other_seq(other), "document.loading"),
            _ => return None,
        })
    }
}

/// 🪓️ The piece of a fake node's document a `ReadState` command asks for.
fn document_state(seq: u64, query: &[u8], pack: &[u8], spr: &[u8]) -> AppFrame {
    let query: serde_json::Value = serde_json::from_slice(query).expect("document read query");
    let mut held = protocol::ChunkedValue::new("files".into(), 0, protocol::encode_document_files(pack, spr));
    let (state, _) = held.answer(query["offset"].as_u64().expect("offset"), query["length"].as_u64().expect("length"));
    AppFrame::State { in_reply_to: seq, state }
}

/// 🔢️ The sequence of a command the fake guest refuses while a document load is live.
fn other_seq(command: &AppCommand) -> u64 {
    match command {
        AppCommand::SetMergePolicy { seq, .. } | AppCommand::LoadConfig { seq, .. } | AppCommand::MediaIn { seq, .. } | AppCommand::MediaOut { seq, .. } | AppCommand::MediaFingerprint { seq, .. } => *seq,
        AppCommand::ReadState { seq, .. } | AppCommand::ReadConfig { seq } => *seq,
        other => panic!("the fake guest is never sent {other:?}"),
    }
}

fn fake_media_type() -> MediaType {
    MediaType { class: MediaClass::Data, form: MediaForm::Value }
}

impl AppChannelHost for FakeHost {
    async fn open(&mut self, _plugin_id: &str, app_id: &str, _artifact_ref: &str) -> Result<u32, RunError> {
        self.next += 1;
        self.handle_app.insert(self.next, app_id.to_string());
        Ok(self.next)
    }

    async fn exchange(&mut self, _ctx: &OperationContext, node: u32, commands: Vec<AppCommand>) -> Result<Vec<AppFrame>, RunError> {
        let app_id = self.handle_app.get(&node).cloned().unwrap_or_default();
        let mut frames = Vec::new();
        for command in commands {
            self.sent.push((node, command_name(&command)));
            if let Some(frame) = self.archive_frame(node, &command) {
                frames.push(frame);
                continue;
            }
            match command {
                AppCommand::LoadConfig { seq, pack, spr } => {
                    self.configs.insert(node, (pack, spr));
                    frames.push(AppFrame::Done { in_reply_to: seq });
                }
                AppCommand::MediaIn { seq, port, descriptor, data } => match media_from_document(&descriptor, data, &self.blob_store).await {
                    Ok(Media { payload: MediaPayload::Structured { schema, json }, .. }) if schema == FAKE_DOCUMENT_SCHEMA => {
                        let document = (json.into_bytes(), vec![7; FAKE_MEDIA_DOCUMENT_HISTORY]);
                        let load = FakeLoad { operation: seq, total: document.1.len() as u64 + 1, document, completed: 0, state: protocol::DocumentArchiveLoadState::Pending, cancel_requested: false, fault: Vec::new() };
                        frames.push(AppFrame::DocumentArchiveLoad { in_reply_to: seq, status: load.status() });
                        self.loads.insert(node, load);
                    }
                    Ok(media) => {
                        self.imported.push((node, port, media));
                        frames.push(AppFrame::Done { in_reply_to: seq });
                    }
                    Err(error) => frames.push(AppFrame::Error { in_reply_to: Some(seq), fault: run_fault_bytes("handler", error.to_string()), report: Vec::new() }),
                },
                AppCommand::MediaOut { seq, port, .. } => match self.outputs.get(&(app_id.clone(), port.clone())) {
                    Some(media) => match media_to_artifact(media, &self.blob_store).await {
                        Ok((descriptor, data)) => frames.push(AppFrame::Media { in_reply_to: seq, port, descriptor, data }),
                        Err(error) => frames.push(AppFrame::Error { in_reply_to: Some(seq), fault: run_fault_bytes("handler", error.to_string()), report: Vec::new() }),
                    },
                    None => frames.push(AppFrame::Error { in_reply_to: Some(seq), fault: run_fault_bytes("handler", "no output"), report: Vec::new() }),
                },
                AppCommand::MediaFingerprint { seq, port } => match self.outputs.get(&(app_id.clone(), port)) {
                    Some(media) => {
                        let fingerprint = MediaFingerprint::of(media);
                        let value = semio_framework_value::ToValue::to_value(&fingerprint);
                        frames.push(AppFrame::MediaFingerprint { in_reply_to: seq, port: String::new(), fingerprint: store::pack_rt::encode_wire_value(&value) });
                    }
                    None => frames.push(AppFrame::Error { in_reply_to: Some(seq), fault: run_fault_bytes("handler", "no output"), report: Vec::new() }),
                },
                AppCommand::ReadState { seq, query } => {
                    let (pack, spr) = self.documents.get(&node).cloned().unwrap_or_default();
                    frames.push(document_state(seq, &query, &pack, &spr));
                }
                AppCommand::ReadConfig { seq } => {
                    let (pack, spr) = self.configs.get(&node).cloned().unwrap_or_default();
                    frames.push(AppFrame::Config { in_reply_to: seq, pack, spr, ops: String::new() });
                }
                AppCommand::SetMergePolicy { seq, .. } => {
                    frames.push(AppFrame::Done { in_reply_to: seq });
                }
                _ => {}
            }
        }
        Ok(frames)
    }
}

fn media_port(node_id: &str, spec_id: &str, direction: MediaPortDirection, kind_id: &str, multiplicity: PortMultiplicity, required: bool) -> WorkflowMediaPort {
    let direction_word = match direction {
        MediaPortDirection::In => "in",
        MediaPortDirection::Out => "out",
    };
    WorkflowMediaPort { id: format!("{node_id}:{spec_id}:{direction_word}"), spec: MediaPortSpec { id: spec_id.into(), label: semio_ui_locale::LocalizedLabel::data(spec_id), direction, media_type: fake_media_type(), kind_id: Some(kind_id.into()), required, multiplicity } }
}

fn workflow_node(id: &str, outputs: Vec<WorkflowMediaPort>, inputs: Vec<WorkflowMediaPort>) -> WorkflowNode {
    WorkflowNode {
        id: id.into(),
        plugin_id: "program".into(),
        app_id: format!("app-{id}"),
        label: id.into(),
        yields: String::new(),
        artifact_ref: format!("artifacts/{id}"),
        config_ref: format!("config/{id}"),
        x: 0.0,
        y: 0.0,
        width: 220.0,
        height: 100.0,
        inputs,
        outputs,
    }
}

async fn two_node_graph() -> Workflow {
    let source = workflow_node("node-a", vec![media_port("node-a", "out", MediaPortDirection::Out, "data.value", PortMultiplicity::One, true)], Vec::new());
    let target = workflow_node("node-b", Vec::new(), vec![media_port("node-b", "in", MediaPortDirection::In, "data.value", PortMultiplicity::One, true)]);
    let edge =
        WorkflowEdge { id: "edge-1".into(), source_node_id: "node-a".into(), source_port_id: "node-a:out:out".into(), target_node_id: "node-b".into(), target_port_id: "node-b:in:in".into(), contract: placeholder_media_contract("data.value").await };
    Workflow { schema: WORKFLOW_SCHEMA.into(), nodes: vec![source, target], edges: vec![edge] }
}

#[semio_framework_async_macros::async_test]
async fn selected_target_retains_only_its_transitive_upstream_graph() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🎯️target-closure.json")).expect("target closure cases");
    for row in rows.as_array().expect("cases") {
        let mut graph = two_node_graph().await;
        graph.nodes.push(workflow_node("node-c", Vec::new(), Vec::new()));
        graph.edges.push(WorkflowEdge { id: "edge-2".into(), source_node_id: "node-b".into(), source_port_id: "out".into(), target_node_id: "node-c".into(), target_port_id: "in".into(), contract: placeholder_media_contract("data.value").await });
        let result = select_workflow_target(&mut graph, row["target"].as_str().expect("target"));
        if row["nodes"].is_null() { assert!(matches!(result, Err(RunError::UnknownNode(_)))); continue; }
        result.expect("selected graph");
        let nodes: Vec<&str> = graph.nodes.iter().map(|node| node.id.as_str()).collect();
        let edges: Vec<&str> = graph.edges.iter().map(|edge| edge.id.as_str()).collect();
        assert_eq!(serde_json::to_value(nodes).unwrap(), row["nodes"]);
        assert_eq!(serde_json::to_value(edges).unwrap(), row["edges"]);
    }
}

#[test]
fn node_source_fingerprints_cover_pack_and_spr_with_unambiguous_boundaries() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("📸️source-fingerprints.json")).expect("fingerprint cases");
    let oracle = |kind: &[u8], parts: &[&[u8]]| {
        let mut hash = blake3::Hasher::new();
        hash.update(kind);
        for part in parts { hash.update(&(part.len() as u64).to_le_bytes()); hash.update(part); }
        hash.finalize().to_hex().to_string()
    };
    let mut found = Vec::new();
    for row in rows.as_array().expect("cases") {
        let bytes = |key| row[key].as_str().expect("source bytes").as_bytes();
        let (document, config) = super::run_context::node_fingerprints("node-a", (bytes("documentPack"), bytes("documentSpr")), (bytes("configPack"), bytes("configSpr")), &[], &[]);
        assert_eq!(document, oracle(b"semio.os-run.document.v1", &[bytes("documentPack"), bytes("documentSpr")]));
        assert_eq!(config, oracle(b"semio.os-run.config.v1", &[bytes("configPack"), bytes("configSpr"), b""]));
        found.push((document, config));
    }
    assert_ne!(found[0].0, found[1].0); assert_ne!(found[0].0, found[2].0);
    assert_ne!(found[0].1, found[3].1); assert_ne!(found[0].1, found[4].1);
    assert_ne!(found[5].0, found[6].0); assert_ne!(found[5].1, found[6].1);
}

#[semio_framework_async_macros::async_test]
async fn studio_watch_scope_ignores_outputs_and_tracks_selected_sources() {
    let graph = two_node_graph().await;
    let scope = StudioWatchScope::from_workflow(&graph).expect("scope");
    let rows: serde_json::Value = serde_json::from_str(include_str!("👁️watch-events.json")).expect("watch cases");
    for row in rows.as_array().expect("cases") {
        let event: StudioWatchEvent = serde_json::from_value(row["event"].clone()).expect("event");
        assert_eq!(scope.affected(&event).expect("valid event"), row["affected"].as_bool().expect("affected"));
    }
    let invalid = StudioWatchEvent { version: 1, overflow: false, paths: vec![StudioWatchPath { path: "../outside".into(), directory: false }] };
    assert!(scope.affected(&invalid).is_err());
    let mut empty = graph.clone();
    empty.nodes[0].artifact_ref.clear(); empty.nodes[0].config_ref.clear();
    assert!(StudioWatchScope::from_workflow(&empty).is_ok());
}

#[semio_framework_async_macros::async_test]
async fn studio_watch_coalesces_events_retries_and_cancellation() {
    let graph = two_node_graph().await;
    let mut watch = StudioWatchCoordinator::new(StudioWatchScope::from_workflow(&graph).expect("scope"));
    let rows: serde_json::Value = serde_json::from_str(include_str!("👁️watch-events.json")).expect("watch cases");
    let event = |index: usize| serde_json::from_value::<StudioWatchEvent>(rows[index]["event"].clone()).expect("event");
    assert!(watch.begin()); assert!(!watch.begin());
    let fence = watch.snapshot_revision();
    assert!(!watch.observe(&event(4)).expect("output event"));
    assert!(watch.snapshot_is_current(fence));
    assert!(!watch.observe(&event(3)).expect("unselected source event"));
    assert!(!watch.snapshot_is_current(fence));
    watch.finish(false).expect("first run"); assert!(!watch.begin());
    assert!(watch.observe(&event(1)).expect("source event")); assert!(watch.begin());
    assert!(watch.observe(&event(5)).expect("overflow"));
    watch.finish(false).expect("second run"); assert!(watch.begin());
    watch.finish(true).expect("retryable partial pair"); assert!(watch.begin()); watch.finish(false).expect("retry completed");
    let mut changed = graph.clone(); changed.nodes[0].artifact_ref = "new-source".into();
    watch.set_scope(StudioWatchScope::from_workflow(&changed).expect("changed scope")); assert!(watch.begin());
    let fence = watch.snapshot_revision();
    watch.cancel(); assert!(!watch.snapshot_is_current(fence)); watch.finish(true).expect("cancelled run"); assert!(!watch.begin());
}

#[test]
fn studio_watch_receiver_bounds_and_frames_independent_events() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("👁️watch-events.json")).expect("watch cases");
    let event = serde_json::to_string(&rows[0]["event"]).unwrap();
    let mut reader = std::io::Cursor::new(format!("{event}\n{event}\n"));
    assert!(receive_studio_watch_event(&mut reader).unwrap().is_some());
    assert!(receive_studio_watch_event(&mut reader).unwrap().is_some());
    assert!(receive_studio_watch_event(&mut reader).unwrap().is_none());
    assert!(receive_studio_watch_event(&mut std::io::Cursor::new(event)).is_err());
    assert!(receive_studio_watch_event(&mut std::io::Cursor::new(vec![b'x'; STUDIO_WATCH_MAX_FRAME_BYTES + 1])).is_err());
    assert!(receive_studio_watch_ready(&mut std::io::Cursor::new(b"{\"version\":1,\"ready\":true}\n")).is_ok());
    assert!(receive_studio_watch_ready(&mut std::io::Cursor::new(b"{\"version\":1,\"ready\":false}\n")).is_err());
    assert!(receive_studio_watch_ready(&mut std::io::Cursor::new(b"")).is_err());
}

#[test]
fn studio_watch_scope_retries_changes_across_pairs() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("📚️watch-scope.json")).expect("scope cases");
    for row in rows.as_array().expect("cases") {
        let members = |name| row[name].as_object().unwrap().iter().map(|(key, value)| (key.clone(), value.as_str().map(|text| text.as_bytes().to_vec()))).collect();
        let required = row["required"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
        let result = super::watch::confirm_studio_watch_scope(members("first"), members("second"), &required);
        assert_eq!(result.is_ok(), row["accepted"].as_bool().unwrap());
        if let Ok(pairs) = result { assert_eq!(pairs["artifacts/node"].pack, Vec::<u8>::new()); }
    }
}

#[test]
fn studio_watch_pairs_reject_missing_or_changing_members_but_admit_explicit_empty_pack() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("📸️watch-pairs.json")).expect("pair cases");
    for row in rows.as_array().expect("cases") {
        let bytes = |key| row[key].as_str().map(|value| value.as_bytes().to_vec());
        let first = (bytes("firstPack"), bytes("firstSpr"));
        let second = (bytes("secondPack"), bytes("secondSpr"));
        assert_eq!(super::watch::confirm_studio_watch_pair(first, second, row["historyRequired"].as_bool().expect("history requirement")).is_ok(), row["accepted"].as_bool().expect("accepted"));
    }
}

#[semio_framework_async_macros::async_test]
async fn studio_watch_retries_an_incomplete_workflow_archive() {
    let pair = StudioWatchPair { pack: b"partial".to_vec(), spr: None };
    assert!(matches!(parse_studio_watch_workflow(&pair).await, Err(StudioWatchSnapshotError::Retry(_))));
}

fn empty_documents(graph: &Workflow) -> BTreeMap<String, (Vec<u8>, Vec<u8>)> {
    graph.nodes.iter().map(|node| (node.artifact_ref.clone(), (Vec::new(), Vec::new()))).collect()
}

fn empty_configs(graph: &Workflow) -> BTreeMap<String, (Vec<u8>, Vec<u8>)> {
    graph.nodes.iter().map(|node| (node.config_ref.clone(), (Vec::new(), Vec::new()))).collect()
}

/// 🧪️ A fresh, unsealed `RunSink` with `Start` already recorded — every test below emits
/// `NodeStarted`/`NodeFinished` through `SpaceRunner::run` on top of this, then (where memoization
/// across two runs matters) seals it and extracts `prior_node_records_from` for the second `run()`.
async fn fresh_sink() -> RunSink {
    let mut sink = RunSink::new(semio_framework_artifact_workflow_run::empty_run_document().await);
    sink.record(RunMutation::StartRun(StartRun {
        workflow_ref: "test.workflow".into(),
        workflow_checkpoint_id: String::new(),
        input_collection_ref: String::new(),
        input_snapshot_id: String::new(),
        parameter_values: Vec::new(),
        output_collection_ref: String::new(),
        trigger: semio_framework_artifact_workflow_run::RunTrigger::Manual { actor: "test".into() },
    }))
    .await
    .expect("Start on a fresh sink always applies");
    sink
}

#[semio_framework_async_macros::async_test]
async fn run_sink_preserves_typed_admission_rejection_without_recording_it() {
    let mut sink = fresh_sink().await;
    let document = sink.document.clone();
    let mutations = sink.mutations.clone();
    let duplicate = RunMutation::StartRun(StartRun {
        workflow_ref: "test.workflow".into(),
        workflow_checkpoint_id: String::new(),
        input_collection_ref: String::new(),
        input_snapshot_id: String::new(),
        parameter_values: Vec::new(),
        output_collection_ref: String::new(),
        trigger: semio_framework_artifact_workflow_run::RunTrigger::Manual { actor: "test".into() },
    });
    let error = sink.record(duplicate).await.expect_err("a second Start must be rejected");
    match error {
        RunError::MutationRefused(messages) => {
            assert_eq!(messages.iter().map(|message| (message.code.0.as_str(), message.level)).collect::<Vec<_>>(), [("mutation.apply.conflicting-target", semio_framework_diagnostic::Severity::Fatal)]);
            assert_eq!(messages[0].target, vec!["status"]);
        }
        other => panic!("expected typed mutation rejection, got {other:?}"),
    }
    assert_eq!(sink.document, document);
    assert_eq!(sink.mutations, mutations);
}

/// 🧪️ `semio_framework_artifact_workflow_run::RunArtifact.node_records`, keyed by node id — the shape `SpaceRunner::run`'s
/// `prior_node_records` parameter takes, built from a (test-)sealed prior run's document.
fn prior_node_records_from(document: &semio_framework_artifact_workflow_run::RunArtifact) -> BTreeMap<String, RunNodeRecord> {
    document.node_records.iter().map(|record| (record.node_id.clone(), record.clone())).collect()
}

#[semio_framework_async_macros::async_test]
async fn topological_order_respects_edges() {
    let graph = two_node_graph().await;
    let order = topological_order(&graph).expect("acyclic");
    assert_eq!(order, vec!["node-a".to_string(), "node-b".to_string()]);
}

#[semio_framework_async_macros::async_test]
async fn detects_cycles() {
    let mut graph = two_node_graph().await;
    graph.edges.push(WorkflowEdge { id: "edge-2".into(), source_node_id: "node-b".into(), source_port_id: "b-out".into(), target_node_id: "node-a".into(), target_port_id: "a-in".into(), contract: placeholder_media_contract("data.value").await });
    assert!(matches!(topological_order(&graph), Err(RunError::Cycle(_))));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_media_exchange_reaches_node_resolution_and_respects_cancellation() {
    std::thread::Builder::new()
        .stack_size(8 * 1024 * 1024)
        .spawn(|| semio_framework_async::block_on(exercise_native_media_exchange()))
        .unwrap()
        .join()
        .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
}

#[cfg(not(target_arch = "wasm32"))]
async fn exercise_native_media_exchange() {
    let identity_policy = serde_json::from_str(include_str!("../../../🔌️plugin/🖥️host/🧵️shard/🪪️identity/⚙️configuration/🔣️.json")).unwrap();
    let policy = semio_framework_pack_json::from_json_str(
        include_str!("../../../🔌️plugin/🖥️host/🔔️wake/📃️policy/🧪️tests/🧫️fixtures/🔣️.json"),
        semio_framework_pack_json::JsonMemberPolicy::Reject,
    ).unwrap();
    let cancel = CancelToken::root_now();
    let identity = semio_plugin_host::shard::native_identity_issuer(identity_policy, |_| Box::new(|_| true));
    let blobs = Arc::new(InMemoryBlobStore::default());
    let mut host = WasmtimeNodeHost::new(HashMap::new(), HashMap::new(), blobs, identity, policy, semio_framework_job::default_now_us, cancel.clone()).await.unwrap();
    let context = OperationContext { actor: 1, generation: 0, trace: TraceId(1), lane: 0, deadline_ms: None, cancel: cancel.clone(), capability: None };
    let command = || AppCommand::MediaOut { seq: 1, port: "rule:out".into(), request: Vec::new() };

    assert!(matches!(host.exchange(&context, 1, vec![command()]).await, Err(RunError::Host(detail)) if detail == "unknown node handle 1"));
    cancel.cancel().await;
    assert!(matches!(host.exchange(&context, 1, vec![command()]).await, Err(RunError::Cancelled)));
    for command in [
        AppCommand::CancelDocumentArchiveLoad { seq: 2, operation: 1 },
        AppCommand::PollDocumentArchiveLoad { seq: 3, operation: 1 },
        AppCommand::AcknowledgeDocumentArchiveLoad { seq: 4, operation: 1 },
    ] {
        assert!(matches!(host.exchange(&context, 1, vec![command]).await, Err(RunError::Host(detail)) if detail == "unknown node handle 1"));
    }
}

#[semio_framework_async_macros::async_test]
async fn workflow_transfers_selected_media_using_guest_port_names() {
    let vector: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let source = vector["sourcePort"].as_str().unwrap();
    let target = vector["targetPort"].as_str().unwrap();
    let unused = vector["unusedPort"].as_str().unwrap();
    let external = vector["externalPort"].as_str().unwrap();
    let schema = vector["schema"].as_str().unwrap();
    let mut graph = two_node_graph().await;
    graph.nodes[0].outputs = [source, unused, external].into_iter()
        .map(|port| media_port("node-a", port, MediaPortDirection::Out, schema, PortMultiplicity::Many, false)).collect();
    graph.nodes[0].inputs.push(media_port("node-a", "artifact:in", MediaPortDirection::In, schema, PortMultiplicity::One, true));
    graph.nodes[1].inputs = vec![media_port("node-b", target, MediaPortDirection::In, schema, PortMultiplicity::One, false)];
    let media_type = MediaType { class: MediaClass::Computation, form: MediaForm::Value };
    graph.nodes[0].outputs[0].spec.media_type = media_type;
    graph.nodes[1].inputs[0].spec.media_type = media_type;
    graph.edges[0].source_port_id = graph.nodes[0].outputs[0].id.clone();
    graph.edges[0].target_port_id = graph.nodes[1].inputs[0].id.clone();
    let contract = semio_os::negotiate_media_contract(&graph.nodes[0].outputs[0], &graph.nodes[1].inputs[0]).unwrap();
    assert_eq!(contract.wire, MediaWireFormat::Intrinsic { schema: schema.into() });
    assert_eq!(contract.conversion, None);
    graph.edges[0].contract = contract;
    let external_output = workflow::WorkflowOutputBinding {
        node_id: "node-a".into(), port_id: graph.nodes[0].outputs[2].id.clone(), path_template: "report.json".into(),
    };
    let invocation = Media { media_type, payload: MediaPayload::Intrinsic {
        schema: schema.into(), value: semio_framework_value::DslValue::String(vector["value"].as_str().unwrap().into()),
    } };
    let mut host = FakeHost::default();
    host.outputs.insert(("app-node-a".into(), source.into()), invocation.clone());
    host.set_output("app-node-a", external, "\"report\"");
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(), semio_framework_async::CancelToken::root_now());
    let mut sink = fresh_sink().await;
    runner.run(&graph, &empty_documents(&graph), &empty_configs(&graph), &[], &[], &[external_output], &BTreeMap::new(), &mut TestMediaCache::default(), &mut sink).await.unwrap();
    assert_eq!(runner.into_host().imported, vec![(2, target.to_owned(), invocation)]);
    let records = prior_node_records_from(&sink.document);
    let source_record = &records["node-a"];
    assert_eq!(
        source_record.output_fingerprints.iter().map(|entry| entry.port_id.as_str()).collect::<BTreeSet<_>>(),
        BTreeSet::from([graph.nodes[0].outputs[0].id.as_str(), graph.nodes[0].outputs[2].id.as_str()]),
    );
    assert_eq!(records["node-b"].input_fingerprints[0].port_id, graph.edges[0].target_port_id);
}

#[semio_framework_async_macros::async_test]
async fn first_run_recomputes_every_node_second_run_is_a_no_operation() {
    let graph = two_node_graph().await;
    let mut host = FakeHost::default();
    host.set_output("app-node-a", "out", "\"hello\"");
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(),semio_framework_async::CancelToken::root_now());
    let mut cache = TestMediaCache::default();
    let documents = empty_documents(&graph);
    let configs = empty_configs(&graph);

    let mut sink_1 = fresh_sink().await;
    let report_1 = runner.run(&graph, &documents, &configs, &[], &[], &[], &BTreeMap::new(), &mut cache, &mut sink_1).await.expect("first run");
    assert_eq!(report_1.recomputed, vec!["node-a".to_string(), "node-b".to_string()]);
    assert!(report_1.clean.is_empty());
    sink_1.record(RunMutation::SealRun(SealRun { status: semio_framework_artifact_workflow_run::RunStatus::Succeeded })).await.expect("seal first run");

    assert_eq!(documents, empty_documents(&graph), "run() must never mutate its source documents map");
    assert_eq!(configs, empty_configs(&graph), "run() must never mutate its source configs map");

    let prior = prior_node_records_from(&sink_1.document);
    let mut sink_2 = fresh_sink().await;
    let report_2 = runner.run(&graph, &documents, &configs, &[], &[], &[], &prior, &mut cache, &mut sink_2).await.expect("second run");
    assert!(report_2.recomputed.is_empty(), "unchanged documents must not re-trigger recompute: {:?}", report_2.recomputed);
    assert_eq!(report_2.clean, vec!["node-a".to_string(), "node-b".to_string()]);
    assert!(sink_2.document.node_records.iter().all(|record| record.status == RunNodeStatus::CacheHit), "every node on the second run must be a CacheHit: {:?}", sink_2.document.node_records);
}

#[semio_framework_async_macros::async_test]
async fn evicted_intermediate_output_recomputes_with_inputs_and_retains_media_until_consumed() {
    let vector: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let case = &vector["cacheEviction"];
    let mut graph = two_node_graph().await;
    graph.nodes[1].outputs = ["out", "unused"].into_iter()
        .map(|port| media_port("node-b", port, MediaPortDirection::Out, "data.value", PortMultiplicity::One, true)).collect();
    graph.nodes.push(workflow_node("node-c", Vec::new(), vec![media_port("node-c", "in", MediaPortDirection::In, "data.value", PortMultiplicity::One, true)]));
    graph.edges.push(WorkflowEdge {
        id: "edge-2".into(), source_node_id: "node-b".into(), source_port_id: "node-b:out:out".into(),
        target_node_id: "node-c".into(), target_port_id: "node-c:in:in".into(), contract: placeholder_media_contract("data.value").await,
    });
    let mut host = FakeHost::default();
    host.set_output("app-node-a", "out", &case["upstream"].to_string());
    host.set_output("app-node-b", "out", &case["evicted"].to_string());
    host.set_output("app-node-b", "unused", &case["unconnected"].to_string());
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(), CancelToken::root_now());
    let mut cache = TestMediaCache::default();
    let documents = empty_documents(&graph);
    let configs = empty_configs(&graph);
    let mut first = fresh_sink().await;
    runner.run(&graph, &documents, &configs, &[], &[], &[], &BTreeMap::new(), &mut cache, &mut first).await.expect("first run");
    first.record(RunMutation::SealRun(SealRun { status: semio_framework_artifact_workflow_run::RunStatus::Succeeded })).await.expect("seal first run");
    let prior = prior_node_records_from(&first.document);
    let old_fingerprint = &prior["node-b"].output_fingerprints[0].fingerprint;
    assert!(cache.entries.remove(old_fingerprint).is_some());
    cache.capacity = Some(1);

    let mut host = runner.into_host();
    host.imported.clear();
    host.set_output("app-node-b", "out", &case["recomputed"].to_string());
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(), CancelToken::root_now());
    let mut second = fresh_sink().await;
    let report = runner.run(&graph, &documents, &configs, &[], &[], &[], &prior, &mut cache, &mut second).await.expect("run after eviction");
    assert_eq!(report.clean, ["node-a"]);
    assert_eq!(report.recomputed, ["node-b", "node-c"]);
    let records = prior_node_records_from(&second.document);
    let fresh_fingerprint = &records["node-b"].output_fingerprints[0].fingerprint;
    assert_ne!(fresh_fingerprint, old_fingerprint);
    assert_eq!(&records["node-c"].input_fingerprints[0].fingerprint, fresh_fingerprint);
    assert!(!cache.entries.contains_key(fresh_fingerprint), "the last unconnected output evicted the connected output");

    let host = runner.into_host();
    let imports: Vec<_> = host.imported.iter().map(|(handle, _, media)| {
        let MediaPayload::Structured { json, .. } = &media.payload else { panic!("expected structured media") };
        let payload: serde_json::Value = serde_json::from_str(json).expect("wire payload");
        (host.handle_app[handle].as_str(), payload)
    }).collect();
    assert_eq!(imports, [("app-node-b", case["upstream"].clone()), ("app-node-c", case["recomputed"].clone())]);
}

#[semio_framework_async_macros::async_test]
async fn editing_upstream_document_dirties_downstream_only_through_the_wire() {
    let graph = two_node_graph().await;
    let mut host = FakeHost::default();
    host.set_output("app-node-a", "out", "\"hello\"");
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(),semio_framework_async::CancelToken::root_now());
    let mut cache = TestMediaCache::default();
    let documents = empty_documents(&graph);
    let configs = empty_configs(&graph);
    let mut sink_1 = fresh_sink().await;
    runner.run(&graph, &documents, &configs, &[], &[], &[], &BTreeMap::new(), &mut cache, &mut sink_1).await.expect("first run");
    sink_1.record(RunMutation::SealRun(SealRun { status: semio_framework_artifact_workflow_run::RunStatus::Succeeded })).await.expect("seal first run");

    let mut documents_2 = documents.clone();
    documents_2.insert("artifacts/node-a".to_string(), (b"pack".to_vec(), b"edited".to_vec()));
    let prior = prior_node_records_from(&sink_1.document);
    let mut sink_2 = fresh_sink().await;
    let report_2 = runner.run(&graph, &documents_2, &configs, &[], &[], &[], &prior, &mut cache, &mut sink_2).await.expect("second run");
    assert_eq!(report_2.recomputed, vec!["node-a".to_string()], "node-a's own document changed, so node-a must recompute");
    assert_eq!(report_2.clean, vec!["node-b".to_string()], "node-a's FakeHost output is fixed, so its output fingerprint is unchanged — node-b must stay clean (the early-cutoff this whole design exists for)");
}

/// 🧪️ Changing a node's own effective config — document and resolved inputs held constant — must
/// dirty exactly that node on the very next `plan()`/`run()`, mirroring
/// `editing_upstream_document_dirties_downstream_only_through_the_wire`'s shape but on the config
/// dimension instead of the document one.
#[semio_framework_async_macros::async_test]
async fn changing_a_nodes_config_alone_dirties_it_without_touching_document_or_inputs() {
    let graph = two_node_graph().await;
    let mut host = FakeHost::default();
    host.set_output("app-node-a", "out", "\"hello\"");
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(),semio_framework_async::CancelToken::root_now());
    let mut cache = TestMediaCache::default();
    let documents = empty_documents(&graph);
    let configs_1 = empty_configs(&graph);
    let mut sink_1 = fresh_sink().await;
    runner.run(&graph, &documents, &configs_1, &[], &[], &[], &BTreeMap::new(), &mut cache, &mut sink_1).await.expect("first run");
    sink_1.record(RunMutation::SealRun(SealRun { status: semio_framework_artifact_workflow_run::RunStatus::Succeeded })).await.expect("seal first run");
    let prior = prior_node_records_from(&sink_1.document);

    let plan_unchanged = plan(&graph, &documents, &configs_1, &[], &[], &[], &prior).await.expect("plan with unchanged config");
    assert!(plan_unchanged.recomputed.is_empty(), "nothing changed, plan must report every node clean: {:?}", plan_unchanged.recomputed);

    let mut configs_2 = configs_1.clone();
    configs_2.insert("config/node-a".to_string(), (Vec::new(), b"threshold=2".to_vec()));
    let plan_changed = plan(&graph, &documents, &configs_2, &[], &[], &[], &prior).await.expect("plan with changed config");
    assert_eq!(plan_changed.recomputed, vec!["node-a".to_string()], "only node-a's own config changed, so only node-a should be recomputed by the plan");

    let mut sink_2 = fresh_sink().await;
    let report_2 = runner.run(&graph, &documents, &configs_2, &[], &[], &[], &prior, &mut cache, &mut sink_2).await.expect("second run with changed config");
    assert_eq!(report_2.recomputed, vec!["node-a".to_string()], "node-a's config changed, so node-a must recompute even though its document and inputs did not");
    assert_eq!(report_2.clean, vec!["node-b".to_string()], "node-a's FakeHost output is fixed regardless of config, so node-b must stay clean");
}

/// 🧪️ A `--param` override bound onto a node's config field must dirty that node purely through the
/// fingerprint overlay (`node_parameter_overlay_bytes`) even though the raw config `.spr` bytes this
/// crate sends the app are byte-identical — see this crate's module doc on why the override isn't
/// patched into the opaque config bytes directly.
#[semio_framework_async_macros::async_test]
async fn parameter_overlay_alone_dirties_its_bound_node_without_changing_raw_config_bytes() {
    let graph = two_node_graph().await;
    let mut host = FakeHost::default();
    host.set_output("app-node-a", "out", "\"hello\"");
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(),semio_framework_async::CancelToken::root_now());
    let mut cache = TestMediaCache::default();
    let documents = empty_documents(&graph);
    let configs = empty_configs(&graph);
    let bindings = vec![WorkflowParameterBinding { parameter_id: "p1".into(), node_id: "node-a".into(), field_path: "/threshold".into() }];

    let mut sink_1 = fresh_sink().await;
    runner.run(&graph, &documents, &configs, &[], &bindings, &[], &BTreeMap::new(), &mut cache, &mut sink_1).await.expect("first run");
    sink_1.record(RunMutation::SealRun(SealRun { status: semio_framework_artifact_workflow_run::RunStatus::Succeeded })).await.expect("seal first run");
    let prior = prior_node_records_from(&sink_1.document);

    let plan_unchanged = plan(&graph, &documents, &configs, &[], &bindings, &[], &prior).await.expect("plan with no parameter values yet");
    assert!(plan_unchanged.recomputed.is_empty(), "no bound parameter value yet — nothing should be dirty: {:?}", plan_unchanged.recomputed);

    let parameter_values = vec![RunParameterValue { parameter_id: "p1".into(), value: "42".into() }];
    let plan_changed = plan(&graph, &documents, &configs, &parameter_values, &bindings, &[], &prior).await.expect("plan with a parameter value bound");
    assert_eq!(plan_changed.recomputed, vec!["node-a".to_string()], "the bound node's fingerprint must change purely from the parameter overlay: {:?}", plan_changed);

    let mut sink_2 = fresh_sink().await;
    let report_2 = runner.run(&graph, &documents, &configs, &parameter_values, &bindings, &[], &prior, &mut cache, &mut sink_2).await.expect("second run with a param override");
    assert_eq!(report_2.recomputed, vec!["node-a".to_string()]);
    assert_eq!(sink_2.node_configs.get("node-a"), Some(&configs["config/node-a"]), "raw config bytes sent to the app are untouched by the overlay — only the fingerprint changes");
}

//#region 🔖️ExchangeOrderingTests
/// 🧪️ `AppChannelHost::exchange`'s own doc promises no second `exchange` for the same `node`
/// handle overlaps the first. `SpaceRunner` enforces that structurally today (it owns `H` and
/// calls through `&mut self`, so two `exchange` futures against the SAME owned host could never
/// even be POLLED concurrently — the borrow checker forbids it). `RecorderHost` proves the
/// DETECTOR below actually catches overlap when nothing prevents it, so
/// `space_runner_never_overlaps_exchange_for_the_same_node_across_a_real_run`'s "never overlaps"
/// isn't a vacuous pass: it shares its bookkeeping through an `Rc<RefCell<_>>`, so cloning it
/// (unlike sharing one owned `H`) genuinely CAN be driven concurrently, and `exchange` yields
/// once mid-call (`semio_framework_async::yield_once`) so an interleaving executor has a real
/// chance to expose overlap.
#[derive(Default)]
struct RecorderState {
    next_handle: u32,
    in_flight: std::collections::HashSet<u32>,
    overlap_detected: bool,
    completed_in_order: Vec<u32>,
}

#[derive(Clone, Default)]
struct RecorderHost(std::rc::Rc<std::cell::RefCell<RecorderState>>);

/// 🧪️ Every `AppCommand` variant `RecorderHost`'s own test graphs ever send (no media ports —
/// see `two_independent_solo_nodes`) mapped to the SPECIFIC `AppFrame` reply `compute_node`
/// expects for it — `ReadState`/`ReadConfig` each demand their own typed frame
/// (`AppFrame::State`/`AppFrame::Config`), not a generic `Done` (see `compute_node`'s own
/// `reply_to`/pattern-match).
fn reply_for(command: &AppCommand) -> AppFrame {
    match command {
        AppCommand::SetMergePolicy { seq, .. } => AppFrame::Done { in_reply_to: *seq },
        AppCommand::LoadConfig { seq, .. } => AppFrame::Done { in_reply_to: *seq },
        AppCommand::ReadState { seq, query } => document_state(*seq, query, &[], &[]),
        AppCommand::ReadConfig { seq } => AppFrame::Config { in_reply_to: *seq, pack: Vec::new(), spr: Vec::new(), ops: String::new() },
        other => panic!("RecorderHost's test graphs never send {other:?}"),
    }
}

impl AppChannelHost for RecorderHost {
    async fn open(&mut self, _plugin_id: &str, _app_id: &str, _artifact_ref: &str) -> Result<u32, RunError> {
        let mut state = self.0.borrow_mut();
        state.next_handle += 1;
        Ok(state.next_handle)
    }

    async fn exchange(&mut self, _ctx: &OperationContext, node: u32, commands: Vec<AppCommand>) -> Result<Vec<AppFrame>, RunError> {
        {
            let mut state = self.0.borrow_mut();
            if !state.in_flight.insert(node) {
                state.overlap_detected = true;
            }
        }
        semio_framework_async::yield_once().await;
        let frames = commands.iter().map(reply_for).collect();
        {
            let mut state = self.0.borrow_mut();
            state.in_flight.remove(&node);
            state.completed_in_order.push(node);
        }
        Ok(frames)
    }
}

fn two_independent_solo_nodes() -> Workflow {
    Workflow { schema: WORKFLOW_SCHEMA.into(), nodes: vec![workflow_node("node-a", Vec::new(), Vec::new()), workflow_node("node-b", Vec::new(), Vec::new())], edges: Vec::new() }
}

fn root_ctx() -> OperationContext {
    OperationContext { actor: 0, generation: 0, trace: TraceId(0), lane: 0, deadline_ms: None, cancel: CancelToken::root_now(), capability: None }
}

/// 🧪️ Sanity check for `RecorderHost` itself: two callers racing the SAME node id, with nothing
/// serializing them (unlike `SpaceRunner`, which owns its host exclusively), DO overlap once
/// interleaved — proves the detector the next test relies on would actually catch a real
/// regression rather than passing no matter what.
#[test]
fn recorder_host_detects_genuine_overlap_when_nothing_prevents_it() {
    let recorder = RecorderHost::default();
    let mut a = recorder.clone();
    let mut b = recorder.clone();
    let ctx = root_ctx();
    let fut_a = a.exchange(&ctx, 7, vec![AppCommand::ReadConfig { seq: 1 }]);
    let fut_b = b.exchange(&ctx, 7, vec![AppCommand::ReadConfig { seq: 2 }]);
    let (_a, _b) = semio_framework_async::block_on(semio_framework_async::join2(fut_a, fut_b));
    assert!(recorder.0.borrow().overlap_detected, "two callers racing the same node id with no ownership guard must overlap");
}

/// 🧪️ The actual ordering property this ticket asks for: `SpaceRunner::run`'s own call pattern
/// (strictly sequential, one node at a time, in topological order) never overlaps two `exchange`
/// calls for the same node — even against `RecorderHost`'s yield point, which would expose an
/// accidental `join`/`spawn` introduced by a later refactor as `overlap_detected`.
#[semio_framework_async_macros::async_test]
async fn space_runner_never_overlaps_exchange_for_the_same_node_across_a_real_run() {
    let graph = two_independent_solo_nodes();
    let host = RecorderHost::default();
    let recorder = host.clone();
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(),semio_framework_async::CancelToken::root_now());
    let mut cache = TestMediaCache::default();
    let documents = empty_documents(&graph);
    let configs = empty_configs(&graph);
    let mut sink = fresh_sink().await;

    runner.run(&graph, &documents, &configs, &[], &[], &[], &BTreeMap::new(), &mut cache, &mut sink).await.expect("both solo nodes compute cleanly against RecorderHost");

    let state = recorder.0.borrow();
    assert!(!state.overlap_detected, "SpaceRunner must never issue two exchange calls for the same node concurrently");
    assert_eq!(state.completed_in_order, vec![1, 1, 2, 2], "node-a's (handle 1) two exchanges complete strictly before node-b's (handle 2) — sequential topological order preserved");
}

/// 🧪️ `compute_node` checks `self.cancel` BEFORE `open`/`exchange` (see `RunError::Cancelled`'s
/// doc) — cancelling `SpaceRunner`'s own token stops the run before its NEXT node. Node-a's own
/// `exchange` still completes (cancellation is checked between nodes, not preemptible mid-call —
/// the same honest limitation `semio-os-services::ComputePool` documents), so this
/// asserts node-b specifically never runs.
#[semio_framework_async_macros::async_test]
async fn cancelling_the_run_token_stops_the_run_before_the_next_node() {
    let graph = two_independent_solo_nodes();
    let host = RecorderHost::default();
    let recorder = host.clone();
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(),semio_framework_async::CancelToken::root_now());
    let cancel = runner.cancel_token();
    let mut cache = TestMediaCache::default();
    let documents = empty_documents(&graph);
    let configs = empty_configs(&graph);
    let mut sink = fresh_sink().await;

    cancel.cancel().await;
    let result = runner.run(&graph, &documents, &configs, &[], &[], &[], &BTreeMap::new(), &mut cache, &mut sink).await;
    assert!(matches!(result, Err(RunError::Cancelled)), "a run cancelled before its first node must fail with RunError::Cancelled, got {result:?}");
    assert!(recorder.0.borrow().completed_in_order.is_empty(), "no node's exchange should run once the token is cancelled before the run starts");
}
//#endregion 🔖️ExchangeOrderingTests

//#region 🔖️SteppedDocumentLoad
/// 📜️ A node document whose `.spr` stands for `operations` history operations in [`FakeHost`]'s fold model.
fn long_history_document(operations: usize) -> (Vec<u8>, Vec<u8>) {
    (b"pack".to_vec(), vec![7; operations])
}

/// 🧾️ The commands one handle was sent, in order.
fn sent_to(host: &FakeHost, handle: u32) -> Vec<&'static str> {
    host.sent.iter().filter(|(node, _)| *node == handle).map(|(_, name)| *name).collect()
}

/// 🗃️ LAW (S3-LOAD, `📓️api-stepped-document-load.md` §6.4): a node's document loads only through the stepped archive load —
/// admitted beside its config, polled one exchange at a time with monotonic progress reaching the run's observer, acknowledged,
/// and only then imported, exported and read back. A node with no stored document loads nothing, and no other load command is
/// ever sent.
#[semio_framework_async_macros::async_test]
async fn a_long_history_node_document_loads_through_polls_before_any_import() {
    let graph = two_node_graph().await;
    let mut host = FakeHost { fold_per_poll: 16, ..FakeHost::default() };
    host.set_output("app-node-a", "out", "\"hello\"");
    let progress = Arc::new(Mutex::new(Vec::new()));
    let observer = Arc::clone(&progress);
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(),semio_framework_async::CancelToken::root_now()).with_document_load_progress(move |step: &NodeDocumentLoadProgress| observer.lock().expect("progress").push(step.clone()));
    let mut cache = TestMediaCache::default();
    let mut documents = empty_documents(&graph);
    let document = long_history_document(240);
    documents.insert("artifacts/node-a".to_string(), document.clone());
    let configs = empty_configs(&graph);
    let mut sink = fresh_sink().await;
    runner.run(&graph, &documents, &configs, &[], &[], &[], &BTreeMap::new(), &mut cache, &mut sink).await.expect("the run loads node-a's long document and computes both nodes");

    let progress = progress.lock().expect("progress").clone();
    assert!(progress.len() >= 2 && progress.iter().all(|step| step.node_id == "node-a"), "only node-a loads, over several polls: {progress:?}");
    assert!(progress[0].completed < progress[0].total, "the first poll does not fold the whole history: {progress:?}");
    assert!(progress.windows(2).all(|pair| pair[0].completed <= pair[1].completed && pair[0].total == pair[1].total), "load progress is monotonic: {progress:?}");
    assert_eq!(progress.last().map(|step| (step.completed, step.total)), Some((241, 241)), "the load ends complete");
    assert_eq!(sink.node_artifacts.get("node-a"), Some(&document), "node-a reads back the loaded document");
    let host = runner.into_host();
    let mut expected = vec!["SetMergePolicy", "LoadConfig", "LoadDocumentArchive"];
    expected.extend(std::iter::repeat("PollDocumentArchiveLoad").take(241usize.div_ceil(16)));
    expected.extend(["AcknowledgeDocumentArchiveLoad", "MediaOut", "MediaFingerprint", "ReadState", "ReadConfig"]);
    assert_eq!(sent_to(&host, 1), expected, "node-a's script: admit beside its config, poll, acknowledge, then export and read back");
    assert_eq!(sent_to(&host, 2), vec!["SetMergePolicy", "LoadConfig", "MediaIn", "ReadState", "ReadConfig"], "a node with no stored document loads nothing");
    assert!(host.loads.is_empty(), "every load was acknowledged");
}

/// 🪓️ LAW: a node document larger than one channel answer is read back in pieces and lands whole.
#[semio_framework_async_macros::async_test]
async fn a_node_document_over_one_answer_is_read_back_in_pieces() {
    let graph = two_node_graph().await;
    let mut host = FakeHost { fold_per_poll: u64::MAX, ..FakeHost::default() };
    host.set_output("app-node-a", "out", "\"hello\"");
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(), semio_framework_async::CancelToken::root_now());
    let mut cache = TestMediaCache::default();
    let mut documents = empty_documents(&graph);
    let document = long_history_document(2 * protocol::CHUNKED_READ_BYTES as usize + 5);
    documents.insert("artifacts/node-a".to_string(), document.clone());
    let configs = empty_configs(&graph);
    let mut sink = fresh_sink().await;
    runner.run(&graph, &documents, &configs, &[], &[], &[], &BTreeMap::new(), &mut cache, &mut sink).await.expect("the run reads node-a's large document back");
    assert_eq!(sink.node_artifacts.get("node-a"), Some(&document));
    assert_eq!(sent_to(&runner.into_host(), 1).iter().filter(|name| **name == "ReadState").count(), 3);
}

/// 🛑️ LAW: cancelling the run while a node's long document loads cancels the load in the guest and keeps polling until the
/// guest restored the node's previous document — zero trace: no document change, the operation acknowledged, nothing exported
/// or read back, no later node opened — and the run stops with `RunError::Cancelled`.
#[semio_framework_async_macros::async_test]
async fn cancelling_the_run_during_a_document_load_restores_the_node_document_and_stops_the_run() {
    let graph = two_node_graph().await;
    let slot = Arc::new(Mutex::new(None));
    let mut host = FakeHost { fold_per_poll: 16, cancel_at_poll: Some(1), run_cancel: Arc::clone(&slot), ..FakeHost::default() };
    host.set_output("app-node-a", "out", "\"hello\"");
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(),semio_framework_async::CancelToken::root_now());
    *slot.lock().expect("run cancel slot") = Some(runner.cancel_token());
    let mut cache = TestMediaCache::default();
    let mut documents = empty_documents(&graph);
    documents.insert("artifacts/node-a".to_string(), long_history_document(240));
    let configs = empty_configs(&graph);
    let mut sink = fresh_sink().await;
    let result = runner.run(&graph, &documents, &configs, &[], &[], &[], &BTreeMap::new(), &mut cache, &mut sink).await;
    assert!(matches!(result, Err(RunError::Cancelled)), "a run cancelled mid-load stops with RunError::Cancelled, got {result:?}");
    assert!(sink.node_artifacts.is_empty(), "nothing was read back");
    let host = runner.into_host();
    assert_eq!(
        sent_to(&host, 1),
        vec!["SetMergePolicy", "LoadConfig", "LoadDocumentArchive", "PollDocumentArchiveLoad", "CancelDocumentArchiveLoad", "PollDocumentArchiveLoad", "AcknowledgeDocumentArchiveLoad"],
        "the cancel is sent once and polled to its restore, then acknowledged"
    );
    assert!(host.documents.get(&1).is_none(), "zero trace: node-a still holds its previous document");
    assert!(host.loads.is_empty(), "the cancelled operation was acknowledged");
    assert!(sent_to(&host, 2).is_empty(), "the run stopped before node-b");
}

/// ⚠️ LAW: a guest that faults a node's document load restores the previous document, the load is acknowledged, and the run
/// fails with the guest's own fault code in the node's error.
#[semio_framework_async_macros::async_test]
async fn a_faulted_document_load_restores_the_node_document_and_surfaces_the_guest_code() {
    let graph = two_node_graph().await;
    let mut host = FakeHost { fold_per_poll: 16, fault_at_poll: Some(2), ..FakeHost::default() };
    host.set_output("app-node-a", "out", "\"hello\"");
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(),semio_framework_async::CancelToken::root_now());
    let mut cache = TestMediaCache::default();
    let mut documents = empty_documents(&graph);
    documents.insert("artifacts/node-a".to_string(), long_history_document(240));
    let configs = empty_configs(&graph);
    let mut sink = fresh_sink().await;
    let result = runner.run(&graph, &documents, &configs, &[], &[], &[], &BTreeMap::new(), &mut cache, &mut sink).await;
    let message = match result {
        Err(RunError::Host(message)) => message,
        other => panic!("a faulted load fails the run with the node's host error, got {other:?}"),
    };
    assert!(message.contains("app-node-a") && message.contains("document.archive-rejected"), "{message}");
    let host = runner.into_host();
    assert_eq!(sent_to(&host, 1), vec!["SetMergePolicy", "LoadConfig", "LoadDocumentArchive", "PollDocumentArchiveLoad", "PollDocumentArchiveLoad", "AcknowledgeDocumentArchiveLoad"]);
    assert!(host.documents.get(&1).is_none() && host.loads.is_empty(), "the faulted load left no trace and was acknowledged");
}

/// 🎞️ LAW (S4-LOAD, `📓️api-stepped-document-load.md` §4): a media input that is a whole document of the node's own schema never
/// folds inside its import — the guest admits it as a stepped archive load under the import's own sequence, the runner polls it
/// one exchange at a time (progress reaches the observer), acknowledges it, and only then exports and reads the node back, which
/// answers the imported document.
#[semio_framework_async_macros::async_test]
async fn a_whole_document_input_loads_through_polls_before_any_export_or_read() {
    let graph = two_node_graph().await;
    let mut host = FakeHost { fold_per_poll: 16, ..FakeHost::default() };
    host.set_document_output("app-node-a", "out", "\"source document\"");
    let progress = Arc::new(Mutex::new(Vec::new()));
    let observer = Arc::clone(&progress);
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(),semio_framework_async::CancelToken::root_now()).with_document_load_progress(move |step: &NodeDocumentLoadProgress| observer.lock().expect("progress").push(step.clone()));
    let mut cache = TestMediaCache::default();
    let documents = empty_documents(&graph);
    let configs = empty_configs(&graph);
    let mut sink = fresh_sink().await;
    runner.run(&graph, &documents, &configs, &[], &[], &[], &BTreeMap::new(), &mut cache, &mut sink).await.expect("node-b loads node-a's whole document through polls");

    let total = FAKE_MEDIA_DOCUMENT_HISTORY as u64 + 1;
    let progress = progress.lock().expect("progress").clone();
    assert!(progress.len() >= 2 && progress.iter().all(|step| step.node_id == "node-b" && step.total == total), "only node-b loads, over several polls: {progress:?}");
    assert!(progress.windows(2).all(|pair| pair[0].completed <= pair[1].completed), "load progress is monotonic: {progress:?}");
    assert_eq!(progress.last().map(|step| step.completed), Some(total), "the load ends complete");
    assert_eq!(sink.node_artifacts.get("node-b"), Some(&(b"\"source document\"".to_vec(), vec![7; FAKE_MEDIA_DOCUMENT_HISTORY])), "node-b reads back the imported document");
    let host = runner.into_host();
    let mut expected = vec!["SetMergePolicy", "LoadConfig", "MediaIn"];
    expected.extend(std::iter::repeat("PollDocumentArchiveLoad").take((total as usize).div_ceil(16)));
    expected.extend(["AcknowledgeDocumentArchiveLoad", "ReadState", "ReadConfig"]);
    assert_eq!(sent_to(&host, 2), expected, "node-b's script: import, poll, acknowledge, then read back");
    assert!(host.imported.is_empty() && host.loads.is_empty(), "the whole document loaded instead of importing, and its load was acknowledged");
}

/// 🛑️ LAW: cancelling the run while a whole-document input loads cancels it in the guest, polls it to the restore and
/// acknowledges it — zero trace: node-b keeps its previous document and reads nothing back — and the run stops `Cancelled`.
#[semio_framework_async_macros::async_test]
async fn cancelling_the_run_during_a_whole_document_input_restores_the_node_document() {
    let graph = two_node_graph().await;
    let slot = Arc::new(Mutex::new(None));
    let mut host = FakeHost { fold_per_poll: 16, cancel_at_poll: Some(1), run_cancel: Arc::clone(&slot), ..FakeHost::default() };
    host.set_document_output("app-node-a", "out", "\"source document\"");
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(),semio_framework_async::CancelToken::root_now());
    *slot.lock().expect("run cancel slot") = Some(runner.cancel_token());
    let mut cache = TestMediaCache::default();
    let documents = empty_documents(&graph);
    let configs = empty_configs(&graph);
    let mut sink = fresh_sink().await;
    let result = runner.run(&graph, &documents, &configs, &[], &[], &[], &BTreeMap::new(), &mut cache, &mut sink).await;
    assert!(matches!(result, Err(RunError::Cancelled)), "a run cancelled mid-import stops with RunError::Cancelled, got {result:?}");
    assert!(!sink.node_artifacts.contains_key("node-b"), "node-b read nothing back");
    let host = runner.into_host();
    assert_eq!(sent_to(&host, 2), vec!["SetMergePolicy", "LoadConfig", "MediaIn", "PollDocumentArchiveLoad", "CancelDocumentArchiveLoad", "PollDocumentArchiveLoad", "AcknowledgeDocumentArchiveLoad"]);
    assert!(host.documents.get(&2).is_none() && host.loads.is_empty(), "zero trace: node-b keeps its previous document, the cancelled load was acknowledged");
}
/// 🎞️ LAW (S4-LOAD wave 4): the whole-document carrier a guest's `artifact:out` answers (`Document` wire, `pk:` base64 text of the
/// recursive archive) crosses a run edge byte for byte — `media_from_document` keeps it as `Structured` text and `media_to_artifact`
/// hands the downstream node the identical wire and bytes.
#[semio_framework_async_macros::async_test]
async fn a_whole_document_carrier_crosses_a_run_edge_byte_for_byte() {
    let archive = protocol::DocumentArchivePack { parent_pack: vec![0x89, 0, 255, 7], parent_spr: vec![1, 2, 3], members: Vec::new() };
    let carrier = store::pack_rt::pack_value_to_base64(&protocol::encode_document_archive_bytes(&archive).expect("archive bytes")).into_bytes();
    let descriptor = semio_plugin::app::MediaArtifactDescriptor { edge_id: None, port_id: Some("artifact:out".into()), kind_id: None, media_type: None, wire: MediaWireFormat::Document { schema: FAKE_DOCUMENT_SCHEMA.into() }, blob_hash: None };
    let descriptor_bytes = store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&descriptor));
    let blobs = InMemoryBlobStore::default();
    let media = super::media_from_document_with_type(&descriptor_bytes, carrier.clone(), &blobs, Some(fake_media_type())).await.expect("an implicit artifact output uses its declared media type");
    assert!(matches!(&media.payload, MediaPayload::Structured { schema, .. } if schema == FAKE_DOCUMENT_SCHEMA));
    let (wire_descriptor, data) = media_to_artifact(&media, &blobs).await.expect("the edge hands it on");
    assert_eq!(data, carrier, "the carrier arrives byte for byte");
    let wire: semio_plugin::app::MediaArtifactDescriptor = semio_framework_value::FromValue::from_value(store::pack_rt::decode_wire_value(&wire_descriptor).expect("descriptor")).expect("typed descriptor");
    assert_eq!(wire.wire, MediaWireFormat::Document { schema: FAKE_DOCUMENT_SCHEMA.into() });
    assert_eq!(semio_plugin::app::whole_document_archive(&data).await.expect("the downstream guest decodes it"), archive);
}
//#endregion 🔖️SteppedDocumentLoad

#[semio_framework_async_macros::async_test]
async fn rejects_incompatible_edge_media_types() {
    let mut graph = two_node_graph().await;
    graph.nodes[1].inputs[0].spec.media_type = MediaType { class: MediaClass::Text, form: MediaForm::Document };
    let host = FakeHost::default();
    let mut runner = SpaceRunner::new(host, Arc::new(InMemoryBlobStore::default()), protocol::MergePolicy::default(),semio_framework_async::CancelToken::root_now());
    let mut cache = TestMediaCache::default();
    let documents = empty_documents(&graph);
    let configs = empty_configs(&graph);
    let mut sink = fresh_sink().await;
    let result = runner.run(&graph, &documents, &configs, &[], &[], &[], &BTreeMap::new(), &mut cache, &mut sink).await;
    assert!(matches!(result, Err(RunError::Incompatible { .. })));
}

#[semio_framework_async_macros::async_test]
async fn validate_rejects_missing_required_input() {
    let node = workflow_node("solo", Vec::new(), vec![media_port("solo", "in", MediaPortDirection::In, "data.value", PortMultiplicity::One, true)]);
    let graph = Workflow { schema: WORKFLOW_SCHEMA.into(), nodes: vec![node], edges: Vec::new() };
    assert!(matches!(validate_edge_kinds(&graph).await, Err(RunError::MissingRequiredInput { .. })));
}

#[semio_framework_async_macros::async_test]
async fn validate_rejects_multiplicity_one_input_with_two_incoming_edges() {
    let source_a = workflow_node("src-a", vec![media_port("src-a", "out", MediaPortDirection::Out, "data.value", PortMultiplicity::One, true)], Vec::new());
    let source_b = workflow_node("src-b", vec![media_port("src-b", "out", MediaPortDirection::Out, "data.value", PortMultiplicity::One, true)], Vec::new());
    let target = workflow_node("target", Vec::new(), vec![media_port("target", "in", MediaPortDirection::In, "data.value", PortMultiplicity::One, false)]);
    let graph = Workflow {
        schema: WORKFLOW_SCHEMA.into(),
        nodes: vec![source_a, source_b, target],
        edges: vec![
            WorkflowEdge { id: "e1".into(), source_node_id: "src-a".into(), source_port_id: "src-a:out:out".into(), target_node_id: "target".into(), target_port_id: "target:in:in".into(), contract: placeholder_media_contract("data.value").await },
            WorkflowEdge { id: "e2".into(), source_node_id: "src-b".into(), source_port_id: "src-b:out:out".into(), target_node_id: "target".into(), target_port_id: "target:in:in".into(), contract: placeholder_media_contract("data.value").await },
        ],
    };
    assert!(matches!(validate_edge_kinds(&graph).await, Err(RunError::MultiplicityViolation { .. })));
}

#[semio_framework_async_macros::async_test]
async fn validate_rejects_unregistered_conversion() {
    let mut graph = two_node_graph().await;
    graph.nodes[0].outputs[0].spec.media_type = MediaType { class: MediaClass::ThreeD, form: MediaForm::Brep };
    let accepted = MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh };
    graph.nodes[1].inputs[0].spec.media_type = accepted;
    graph.edges[0].contract.media_type = accepted;
    graph.edges[0].contract.conversion = Some((MediaForm::Brep, MediaForm::Mesh));
    assert!(matches!(validate_edge_kinds(&graph).await, Err(RunError::UnregisteredConversion { .. })));
}

#[semio_framework_async_macros::async_test]
async fn validate_rejects_missing_or_mismatched_negotiated_conversion() {
    register_builtin_converters();
    let mut graph = two_node_graph().await;
    let vector = MediaType { class: MediaClass::TwoD, form: MediaForm::Vector };
    let raster = MediaType { class: MediaClass::TwoD, form: MediaForm::Raster };
    graph.nodes[0].outputs[0].spec.media_type = vector;
    graph.nodes[1].inputs[0].spec.media_type = raster;
    graph.edges[0].contract.media_type = raster;
    assert!(matches!(validate_edge_kinds(&graph).await, Err(RunError::InvalidMediaContract { .. })));

    graph.edges[0].contract.conversion = Some((MediaForm::Vector, MediaForm::Raster));
    graph.edges[0].contract.media_type = vector;
    assert!(matches!(validate_edge_kinds(&graph).await, Err(RunError::InvalidMediaContract { .. })));

    graph.edges[0].contract.media_type = raster;
    validate_edge_kinds(&graph).await.expect("the stored conversion matches the ports");
}

#[semio_framework_async_macros::async_test]
async fn convert_media_is_identity_when_contract_has_no_conversion() {
    let contract = placeholder_media_contract("data.value").await;
    let media = Media { media_type: fake_media_type(), payload: MediaPayload::Structured { schema: "test".into(), json: "\"hi\"".into() } };
    let converted = convert_media(&contract, media.clone()).expect("identity conversion never fails");
    assert_eq!(converted, media);
}

#[semio_framework_async_macros::async_test]
async fn media_converter_registry_applies_registered_converter() {
    register_media_converter(MediaClass::Kit, MediaForm::Design, MediaForm::Sequence, |media| Ok(Media { media_type: media.media_type, payload: MediaPayload::Structured { schema: "converted".into(), json: "\"converted\"".into() } }));
    let mut contract = placeholder_media_contract("kit.design").await;
    contract.media_type = MediaType { class: MediaClass::Kit, form: MediaForm::Sequence };
    contract.conversion = Some((MediaForm::Design, MediaForm::Sequence));
    let media = Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Design }, payload: MediaPayload::Structured { schema: "design".into(), json: "\"raw\"".into() } };
    let converted = convert_media(&contract, media).expect("registered converter applies");
    assert_eq!(converted.payload, MediaPayload::Structured { schema: "converted".into(), json: "\"converted\"".into() });
}

#[test]
fn vector_to_raster_rasterizes_svg_to_a_2d_image_media() {
    let svg = Media {
        media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector },
        payload: MediaPayload::Structured { schema: "2d.drawing".into(), json: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 4 4" width="4" height="4"><rect width="4" height="4" fill="#ff0000"/></svg>"##.into() },
    };
    let raster = vector_to_raster(&svg).expect("rasterizes real svg text");
    assert_eq!(raster.media_type, MediaType { class: MediaClass::TwoD, form: MediaForm::Raster });
    let MediaPayload::Structured { schema, json } = raster.payload else { panic!("expected structured payload") };
    assert_eq!(schema, "2d.image");
    assert!(!json.is_empty(), "png_base64 must be non-empty for real svg content");
}

#[test]
fn vector_to_raster_rejects_non_structured_payload() {
    let media = Media { media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector }, payload: MediaPayload::Binary { format_kind: "png".into(), blob_hash: "hash".into() } };
    assert!(vector_to_raster(&media).is_err());
}

#[semio_framework_async_macros::async_test]
async fn register_builtin_converters_wires_vector_to_raster_through_convert_media() {
    register_builtin_converters();
    let mut contract = placeholder_media_contract("2d.drawing").await;
    contract.media_type = MediaType { class: MediaClass::TwoD, form: MediaForm::Raster };
    contract.conversion = Some((MediaForm::Vector, MediaForm::Raster));
    let media = Media {
        media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector },
        payload: MediaPayload::Structured { schema: "2d.drawing".into(), json: r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2 2" width="2" height="2"><rect width="2" height="2" fill="#00ff00"/></svg>"##.into() },
    };
    let converted = convert_media(&contract, media).expect("builtin vector->raster converter is registered");
    assert_eq!(converted.media_type, MediaType { class: MediaClass::TwoD, form: MediaForm::Raster });
}




#[semio_framework_async_macros::async_test]
async fn intrinsic_media_wire_runner_preserves_owned_tags_words_octets_and_occurrences(){
 use semio_framework_value::{DslValue,Number};
 let store=InMemoryBlobStore::default();
 let value=DslValue::Object(vec![
 ("same".into(),DslValue::Null),("same".into(),DslValue::Bool(false)),
 ("nul\0😀".into(),DslValue::Array(vec![DslValue::Number(Number::Int(i64::MIN)),DslValue::Number(Number::UInt(u64::MAX)),DslValue::Number(Number::Float(f64::from_bits(0x7ff8000000000011))),DslValue::Number(Number::Float(f64::from_bits(0x8000000000000000))),DslValue::String("\0引用😀".into()),DslValue::Bytes(vec![0,255,17])]))
 ]);
 let expected=Media{media_type:fake_media_type(),payload:MediaPayload::Intrinsic{schema:"\0form.dictionary😀".into(),value}};
 let fingerprint=MediaFingerprint::of(&expected);
 let(descriptor,data)=media_to_artifact(&expected,&store).await.unwrap();
 let restored=media_from_document(&descriptor,data,&store).await.unwrap();
 assert_eq!(MediaFingerprint::of(&restored),fingerprint);
 let MediaPayload::Intrinsic{schema,value}=restored.payload else{panic!("intrinsic payload")};
 assert_eq!(schema,"\0form.dictionary😀");
 let DslValue::Object(object)=value else{panic!("object owner")};let entries=object;
 assert_eq!(entries.len(),3);assert_eq!(entries[0].0,"same");assert!(matches!(entries[0].1,DslValue::Null));assert_eq!(entries[1].0,"same");assert!(matches!(entries[1].1,DslValue::Bool(false)));
 let DslValue::Array(values)=&entries[2].1 else{panic!("array owner")};assert_eq!(values.len(),6);
 assert!(matches!(values[0],DslValue::Number(Number::Int(i64::MIN))));assert!(matches!(values[1],DslValue::Number(Number::UInt(u64::MAX))));
 assert!(matches!(values[2],DslValue::Number(Number::Float(value))if value.to_bits()==0x7ff8000000000011));assert!(matches!(values[3],DslValue::Number(Number::Float(value))if value.to_bits()==0x8000000000000000));
 assert!(matches!(&values[4],DslValue::String(value)if value=="\0引用😀"));assert!(matches!(&values[5],DslValue::Bytes(value)if value==&[0,255,17]));
}

//#region 🤝️AdmissionRefusal
/// 🤝️ LAW (audit F1, caller half): an activation the guest itself was refused at reaches the runner's caller as that
/// structured fault — its code and `guest`/`host` params intact for the localized notice — while a refusal the host
/// raised stays its reason in words.
#[test]
fn an_admission_refusal_reaches_the_runner_as_the_guests_structured_fault() {
    use semio_plugin_host::activation::ActivationRefusal;
    let fault = protocol::admit_guest_channel_version(20, 21).expect_err("a guest of another channel version is refused");
    let refused = activation_refusal_error(ActivationRefusal::instantiation(semio_plugin_guest_contract::PluginHostError::Refused(Box::new(fault.clone()))));
    assert!(matches!(&refused, RunError::Refused(kept) if *kept == fault), "the guest's fault is kept whole: {refused:?}");
    assert_eq!(refused.to_string(), format!("{}: {}", protocol::CHANNEL_MISMATCH_CODE, fault.message));
    let host = activation_refusal_error(ActivationRefusal::host("Kernel activation refused: Saturated"));
    assert!(matches!(&host, RunError::Host(reason) if reason == "Kernel activation refused: Saturated"), "a host refusal stays words: {host:?}");
}
//#endregion 🤝️AdmissionRefusal
