
use semio_os_run::*;
use semio_os_kernel as protocol;
use semio_os_kernel as store;
use semio_framework_artifact_workflow_workflow as workflow;
use semio_framework::{Media, MediaClass, MediaForm, MediaPayload, MediaType, MediaPortDirection, MediaPortSpec, MediaFingerprint, MediaWireFormat, PortMultiplicity};
use semio_framework_async::{CancelToken, OperationContext};
use semio_framework_artifact_workflow_run::{RunMutation, RunNodeRecord, RunNodeStatus, RunParameterValue, SealRun, StartRun};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex};
use workflow::{WORKFLOW_SCHEMA, Workflow, WorkflowNode, WorkflowEdge, WorkflowParameterBinding, WorkflowMediaPort, placeholder_media_contract};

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
    documents: HashMap<u32, protocol::DocumentArchivePack>,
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
    document: protocol::DocumentArchivePack,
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
        AppCommand::ReadDocumentArchive { .. } => "ReadDocumentArchive",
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
                    let document = archive.clone();
                    let total = document.parent_spr.len() as u64 + 1;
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

/// 🔢️ The sequence of a command the fake guest refuses while a document load is live.
fn other_seq(command: &AppCommand) -> u64 {
    match command {
        AppCommand::SetMergePolicy { seq, .. } | AppCommand::LoadConfig { seq, .. } | AppCommand::MediaIn { seq, .. } | AppCommand::MediaOut { seq, .. } | AppCommand::MediaFingerprint { seq, .. } => *seq,
        AppCommand::ReadDocumentArchive { seq } | AppCommand::ReadConfig { seq } => *seq,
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
                        let document = archive_document(json.into_bytes(), vec![7; FAKE_MEDIA_DOCUMENT_HISTORY]);
                        let load = FakeLoad { operation: seq, total: document.parent_spr.len() as u64 + 1, document, completed: 0, state: protocol::DocumentArchiveLoadState::Pending, cancel_requested: false, fault: Vec::new() };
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
                AppCommand::ReadDocumentArchive { seq } => {
                    let archive = self.documents.get(&node).cloned().unwrap_or_default();
                    frames.push(AppFrame::DocumentArchive { in_reply_to: seq, archive });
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


fn empty_documents(_graph: &Workflow) -> BTreeMap<String, protocol::DocumentArchivePack> {
    BTreeMap::new()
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


fn prior_node_records_from(document: &semio_framework_artifact_workflow_run::RunArtifact) -> BTreeMap<String, RunNodeRecord> {
    document.node_records.iter().map(|record| (record.node_id.clone(), record.clone())).collect()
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
    assert_eq!(records["node-b"].input_fingerprints[0].target_port_id, graph.edges[0].target_port_id);
}

/// 🧪️ The neutral vector pins deterministic Many delivery and per-edge cache invalidation.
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
    documents_2.insert("artifacts/node-a".to_string(), archive_document(b"pack".to_vec(), b"edited".to_vec()));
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


fn archive_document(parent_pack: Vec<u8>, parent_spr: Vec<u8>) -> protocol::DocumentArchivePack {
    protocol::DocumentArchivePack { parent_pack, parent_spr, members: Vec::new() }
}

fn long_history_document(operations: usize) -> protocol::DocumentArchivePack {
    archive_document(b"pack".to_vec(), vec![7; operations])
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
    expected.extend(["AcknowledgeDocumentArchiveLoad", "MediaOut", "ReadDocumentArchive", "ReadConfig"]);
    assert_eq!(sent_to(&host, 1), expected, "node-a's script: admit beside its config, poll, acknowledge, then export and read back");
    assert_eq!(sent_to(&host, 2), vec!["SetMergePolicy", "LoadConfig", "MediaIn", "ReadDocumentArchive", "ReadConfig"], "a node with no stored document loads nothing");
    assert!(host.loads.is_empty(), "every load was acknowledged");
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
    assert_eq!(sink.node_artifacts.get("node-b"), Some(&archive_document(b"\"source document\"".to_vec(), vec![7; FAKE_MEDIA_DOCUMENT_HISTORY])), "node-b reads back the imported document");
    let host = runner.into_host();
    let mut expected = vec!["SetMergePolicy", "LoadConfig", "MediaIn"];
    expected.extend(std::iter::repeat("PollDocumentArchiveLoad").take((total as usize).div_ceil(16)));
    expected.extend(["AcknowledgeDocumentArchiveLoad", "ReadDocumentArchive", "ReadConfig"]);
    assert_eq!(sent_to(&host, 2), expected, "node-b's script: import, poll, acknowledge, then read back");
    assert!(host.imported.is_empty() && host.loads.is_empty(), "the whole document loaded instead of importing, and its load was acknowledged");
}

