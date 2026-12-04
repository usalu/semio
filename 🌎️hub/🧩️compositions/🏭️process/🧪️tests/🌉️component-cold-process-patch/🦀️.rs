//! 🌉️ Receipt-bound Process component cold-pair ingress laws.

#[path = "../../../🧪️tests/♻️cold-retirement/🦀️.rs"]
mod cold_retirement;

use semio_framework::kernel::{ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt, ActorInstanceLifetime, ActorInstanceOpenRequest, Budget, ColdDocumentPairApplied, ColdDocumentPairFrontier, ColdDocumentPairHeader, ColdDocumentPairPage, ColdPairIngressStatus, Event, QuotaSchema, COLD_PAIR_PAGE_MAXIMUM_BYTES};
use semio_framework_actor::ActorId;
use semio_plugin::AppInstanceId;
use semio_plugin_host::{GuestInstance, GuestRuntime, PackageHash, PackageId, PackageRef, SharedEngineConfig, WasmtimeRuntime};
use semio_s_artifact_process_process3d_model::snapshot::{Process3dSnapshot, PROCESS_3D_SCHEMA};
use semio_s_artifact_process_process3d_mutations::Process3dMutation;

const INSTANCE: u32 = 1;
const ACTIVATION_GENERATION: u64 = 41;
const OPEN_SEQUENCE: u64 = 7;
const TRANSFER_GENERATION: u64 = 51;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🌉️component-cold-process-patch/🔣️.json")).expect("Process component fixture")
}

fn grant() -> semio_os_kernel::os_store::RetainedCloneGrant {
    semio_os_kernel::os_store::RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 64 * 1024 * 1024, maximum_capacity_bytes: 64 * 1024 * 1024, maximum_release_bytes: 64 * 1024 * 1024, maximum_depth: 4096 }
}

fn budget() -> Budget {
    Budget::original(grant(), 2_000_000_000, semio_framework_job::default_now_us().expect("host clock"), 120_000, 64, 4 * 1024 * 1024, 64)
}

struct TestRuntime {
    guest: WasmtimeRuntime,
    identity: std::cell::RefCell<semio_plugin_host::shard::OriginalShardIdentity>,
}

impl TestRuntime {
    async fn execute_turn(&self, instance: &mut GuestInstance, events: &mut [Event], budget: Budget) -> semio_framework::kernel::TurnResult {
        self.identity.borrow_mut().with_identity(async |identity| self.guest.execute_turn(instance, events, budget, identity).await).expect("original receiving identity").expect("guest turn")
    }
}


fn component_bytes() -> Vec<u8> {
    let bytes = std::fs::read(std::env::var_os("SEMIO_PROCESS_COMPONENT_WASM").expect("receipt-bound Process component path")).expect("read receipt-bound Process component");
    assert_eq!(hex32(std::env::var("SEMIO_PROCESS_COMPONENT_SHA256").expect("receipt-bound component hash")), framework_hash::Sha256::digest(&bytes));
    bytes
}

fn hex32(value: String) -> [u8; 32] {
    assert_eq!(value.len(), 64);
    let mut bytes = [0; 32];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&value[index * 2..index * 2 + 2], 16).expect("lowercase SHA-256");
    }
    bytes
}

async fn open_live(bytes: &[u8]) -> (TestRuntime, GuestInstance, ActorInstanceLifetime) {
    let runtime = WasmtimeRuntime::new(SharedEngineConfig::default(),semio_framework_job::default_now_us).await.expect("shared Wasmtime engine");
    let package = PackageRef { package: PackageId("semio:process".into()), hash: PackageHash(*framework_hash::hash(bytes).as_bytes()) };
    let compiled = runtime.compile(&package, bytes).await.expect("genuine Process component compiles");
    let mut instance = runtime.instantiate(&compiled, ActorId(1), &[], &budget()).await.expect("genuine Process component instantiates");
    let identity = semio_plugin_host::shard::OriginalShardIdentity::issue(semio_plugin_host::shard::ShardIdentityPolicy { maximum_bytes: 64 * 1024 * 1024, grant: grant() }, Box::new(|_| true)).expect("original receiving identity");
    let runtime = TestRuntime { guest: runtime, identity: std::cell::RefCell::new(identity) };
    let open = Event::InstanceOpen {
        purpose: semio_framework::kernel::ActorInstanceOpenPurpose::Ordinary,
        request: ActorInstanceOpenRequest { activation_generation: ACTIVATION_GENERATION, instance_id: INSTANCE, request_sequence: OPEN_SEQUENCE },
        app_id: AppInstanceId("s.process.process3d@1/*#editor".into()),
        actor: "component-cold-process-patch".into(),
        config: Vec::new(),
        assets: Vec::new(),
        capabilities: Vec::new(),
        quotas: QuotaSchema::default(),
    };
    let captured = runtime.execute_turn(&mut instance, &mut [open], budget()).await.lifecycle_receipt.expect("captured lifecycle receipt");
    let lifetime = match captured {
        ActorInstanceLifecycleReceipt::Captured { lifetime, request_sequence } => {
            assert_eq!(request_sequence, OPEN_SEQUENCE);
            assert_eq!(lifetime.activation_generation, ACTIVATION_GENERATION);
            assert_eq!(lifetime.instance_id, INSTANCE);
            lifetime
        }
        _ => panic!("first lifecycle receipt must be Captured"),
    };
    let acknowledged = runtime.execute_turn(&mut instance, &mut [Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: captured })], budget()).await;
    assert!(acknowledged.ui_patches.is_empty());
    assert_eq!(acknowledged.ui_patch_receipt, None);
    (runtime, instance, lifetime)
}

async fn canonical_pair(value: &serde_json::Value) -> (Vec<u8>, Vec<u8>) {
    use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_to_snapshot, Pose, ProcessMeasure, ProcessStep, ProcessWorkingScene, Stock, Workshop, WorkingSolid};
    let stock = &value["stock"];
    let dimension = |v: &serde_json::Value, key: &str| v[key].as_f64().expect("fixture dimension");
    let steps = value["steps"].as_array().expect("fixture steps").iter().map(|step| ProcessStep {
        id: step["id"].as_str().expect("step id").into(),
        label: step["label"].as_str().expect("step label").into(),
        enabled: true,
        origin: None,
        measure: ProcessMeasure::Cut { tool: WorkingSolid::Box { width: dimension(step, "width"), depth: dimension(step, "depth"), height: dimension(step, "height") }, pose: Pose::default() },
    }).collect();
    let scene = ProcessWorkingScene { stock: Stock { id: stock["id"].as_str().expect("stock id").into(), label: stock["label"].as_str().expect("stock label").into(), solid: WorkingSolid::Box { width: dimension(stock, "width"), depth: dimension(stock, "depth"), height: dimension(stock, "height") }, pose: Pose::default() }, steps };
    let snapshot = process_working_scene_to_snapshot(&scene, Workshop::default());
    let envelope = semio_os_kernel::os_store::document_materialize::create_document_envelope::<Process3dSnapshot, Process3dMutation>(PROCESS_3D_SCHEMA, "shared-process", snapshot, None, &semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let files = semio_os_kernel::os_store::text_format::print_document_pack(&envelope).await.expect("canonical Process pack pair");
    assert_eq!(files.pack, envelope.vcs.genesis.pack().to_vec());
    cold_retirement::close_envelope(semio_s_artifact_process_process3d_host::process3d_envelope_decode_owner_bundle().retire_envelope(envelope), semio_os_kernel::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES);
    assert!(!files.pack.is_empty() && !files.spr.is_empty());
    (files.pack, files.spr)
}

fn cold_header(pack: &[u8], spr: &[u8], lifetime: ActorInstanceLifetime) -> ColdDocumentPairHeader {
    let mut aggregate = framework_hash::Sha256::new();
    aggregate.update(pack);
    aggregate.update(spr);
    ColdDocumentPairHeader {
        lifetime,
        transfer_generation: TRANSFER_GENERATION,
        descriptor_sha256: hex32(std::env::var("SEMIO_PROCESS_DESCRIPTOR_SHA256").expect("receipt-bound descriptor hash")),
        baseline_frontier: ColdDocumentPairFrontier { document_id: "shared-process".into(), head_edit_ordinal: 7, head_edit_id: "edit-7".into(), last_commit_seq: 5, chain_sha256: [0x22; 32] },
        pack_sha256: framework_hash::Sha256::digest(pack),
        spr_sha256: framework_hash::Sha256::digest(spr),
        aggregate_sha256: aggregate.finalize(),
        pack_length: pack.len() as u64,
        spr_length: spr.len() as u64,
        page_count: (pack.len() + spr.len()).div_ceil(COLD_PAIR_PAGE_MAXIMUM_BYTES) as u32,
    }
}

fn cold_page(header: &ColdDocumentPairHeader, pack: &[u8], spr: &[u8], page_index: u32) -> ColdDocumentPairPage {
    let offset = page_index as usize * COLD_PAIR_PAGE_MAXIMUM_BYTES;
    let length = header.page_length(page_index).expect("admitted page");
    let mut bytes = Vec::with_capacity(length);
    if offset < pack.len() {
        let count = length.min(pack.len() - offset);
        bytes.extend_from_slice(&pack[offset..offset + count]);
    }
    if bytes.len() < length {
        let spr_offset = offset + bytes.len() - pack.len();
        bytes.extend_from_slice(&spr[spr_offset..spr_offset + length - bytes.len()]);
    }
    ColdDocumentPairPage { header: header.clone(), page_index, bytes }
}

async fn load_pair(runtime: &TestRuntime, instance: &mut GuestInstance, lifetime: ActorInstanceLifetime, pack: &[u8], spr: &[u8]) -> ColdDocumentPairApplied {
    let header = cold_header(pack, spr, lifetime);
    let mut applied = None;
    let mut loading = false;
    for page_index in 0..header.page_count {
        let result = runtime.execute_turn(instance, &mut [Event::ColdDocumentPairPage(cold_page(&header, pack, spr, page_index))], budget()).await;
        match result.cold_pair_ingress {
            ColdPairIngressStatus::PageAccepted(cursor) => {
                assert_eq!(cursor, header.cursor(page_index));
                assert!(page_index + 1 < header.page_count);
            }
            ColdPairIngressStatus::Loading(cursor) => {
                assert_eq!(page_index + 1, header.page_count);
                assert_eq!(cursor, header.cursor(header.page_count - 1));
                loading = true;
            }
            ColdPairIngressStatus::Applied(receipt) => {
                assert_eq!(page_index + 1, header.page_count);
                applied = Some(receipt);
            }
            other => panic!("unexpected cold ingress status: {other:?}"),
        }
    }
    if loading {
        for _ in 0..256 {
            let result = runtime.execute_turn(instance, &mut [Event::Wake], budget()).await;
            match result.cold_pair_ingress {
                ColdPairIngressStatus::Loading(cursor) => assert_eq!(cursor, header.cursor(header.page_count - 1)),
                ColdPairIngressStatus::Applied(receipt) => {
                    applied = Some(receipt);
                    break;
                }
                other => panic!("unexpected cold load continuation: {other:?}"),
            }
        }
    }
    let applied = applied.expect("terminal page applies canonical Process pair");
    assert_eq!(applied.lifetime, lifetime);
    assert_eq!(applied.transfer_generation, TRANSFER_GENERATION);
    assert_eq!(applied.baseline_frontier, header.baseline_frontier);
    assert_eq!(applied.aggregate_sha256, header.aggregate_sha256);
    applied
}

#[derive(Default)]
struct RetainedSurface {
    root: Option<semio_ui_contract::UiNodeId>,
    revision: u64,
    nodes: Vec<semio_ui_contract::UiNodeRecord>,
}

impl RetainedSurface {
    fn apply(&mut self, patch: &semio_ui_contract::UiPatch) {
        use semio_ui_contract::UiPatchOp;
        assert_eq!(patch.base_revision.0, self.revision);
        for operation in patch.ops.iter() {
            match operation {
                UiPatchOp::Upsert(record) => {
                    let record = record.credited_clone().expect("retained node");
                    match self.nodes.iter_mut().find(|current| current.id == record.id) {
                        Some(current) => *current = record,
                        None => self.nodes.push(record),
                    }
                }
                UiPatchOp::SetRoot { id } => self.root = Some(*id),
                UiPatchOp::SetComponent { id, component } => self.node_mut(*id).component = component.credited_clone().expect("retained component"),
                UiPatchOp::SetChildren { id, children } => self.node_mut(*id).children = children.clone(),
                UiPatchOp::Remove { id } => {
                    let mut frontier = vec![*id];
                    while let Some(current) = frontier.pop() {
                        if let Some(index) = self.nodes.iter().position(|record| record.id == current) {
                            frontier.extend(self.nodes.swap_remove(index).children.iter().copied());
                        }
                    }
                }
                _ => {}
            }
        }
        self.revision = patch.revision.0;
    }

    fn node_mut(&mut self, id: semio_ui_contract::UiNodeId) -> &mut semio_ui_contract::UiNodeRecord {
        self.nodes.iter_mut().find(|record| record.id == id).expect("patched node")
    }

    fn ordered_keys(&self, wanted: &[&str]) -> Vec<String> {
        let mut found = Vec::new();
        let mut pending = self.root.into_iter().collect::<Vec<_>>();
        while let Some(id) = pending.pop() {
            let node = self.nodes.iter().find(|node| node.id == id).expect("reachable retained node");
            if wanted.contains(&node.key.as_str()) { found.push(node.key.as_str().to_owned()); }
            pending.extend(node.children.iter().rev().copied());
        }
        found
    }
}

fn process_view() -> semio_framework::manifest::ViewModel {
    use semio_framework::manifest::{ViewModel, ViewWindowInstance};
    ViewModel { active_mode_id: Some("edit".into()), active_window_kind_id: Some("process-workpiece".into()), window_id: Some("process-workpiece".into()), window_instances: vec![ViewWindowInstance { id: "process-workpiece".into(), window_kind_id: "process-workpiece".into() }], ..ViewModel::new(semio_framework::Locale::En, semio_framework::Terminology::Native) }
}

async fn render_timeline(runtime: &TestRuntime, instance: &mut GuestInstance, lifetime: ActorInstanceLifetime, retained: &mut RetainedSurface, expected: &[&str], session: &mut u64) {
    use semio_os_kernel::ToValue;
    let mut event = Event::SurfaceVisible { surface: "1:process-document".into(), body_key: "process.play.artifact".into(), view_state: semio_os_kernel::pack_rt::encode_wire_value(&process_view().to_value()) };
    for _ in 0..256 {
        let result = runtime.execute_turn(instance, &mut [event], budget()).await;
        event = Event::Wake;
        if result.ui_patches.is_empty() { continue; }
        let receipt = result.ui_patch_receipt.expect("one patch receipt");
        assert_eq!(receipt.lifetime, lifetime);
        assert_eq!(result.ui_patches.len(), 1);
        let bridged = semio_plugin_host::shard::to_actor_turn_result(result, *session, 0, 0).await.expect("patch enters shard owner");
        let lease = semio_framework::kernel::UiTurnPatchTransportLease::try_from_token(&bridged.ui_patches, *session).expect("exact patch lease");
        assert!(semio_framework::kernel::UiTurnPatchTransportLease::try_from_token(&bridged.ui_patches, *session).is_err());
        *session += 1;
        let mut owner = lease.take_owner().unwrap_or_else(|_| panic!("one patch owner"));
        assert_eq!(owner.len(), 1);
        let patch = owner.iter().next().expect("one delivered patch");
        assert_eq!(patch.surface.as_ref(), "1:process-document");
        retained.apply(patch);
        let revision = patch.revision.0;
        let surface = patch.surface.as_ref().to_string();
        let matched = retained.ordered_keys(expected) == expected;
        while !owner.close_step() {}
        event = Event::PatchAck { receipt, surface, revision };
        if matched {
            runtime.execute_turn(instance, &mut [event], budget()).await;
            return;
        }
    }
    panic!("Process timeline did not render the expected order");
}

async fn move_step(runtime: &TestRuntime, instance: &mut GuestInstance, fixture: &serde_json::Value) {
    use semio_framework::kernel::{CommandBatch, CommandBatchDriver, CommandBatchProgress, CommandEnvelope, CommandEnvelopeSet, COMMAND_PAGE_MAXIMUM_BYTES};
    use semio_framework::manifest::{ActionAddress, ActionInvocation};
    use semio_os_kernel::{os_spr::channel::{encode_app_command, AppCommand}, ToValue};
    let mut arguments = std::collections::BTreeMap::new();
    arguments.insert("id".into(), semio_os_kernel::DslValue::String(fixture["action"]["stepId"].as_str().expect("step id").into()));
    arguments.insert("index".into(), semio_os_kernel::DslValue::uint(fixture["action"]["index"].as_u64().expect("step index")));
    let invocation = ActionInvocation { expected_document_revision: None, address: ActionAddress { plugin_id: "process".into(), app_id: "s.process.process3d@1/*#editor".into(), mode_id: "edit".into(), window_kind_id: "process-workpiece".into(), window_instance_id: "process-workpiece".into(), action_id: "moveStep".into() }, arguments };
    let command = AppCommand::Command { seq: 11, command: semio_os_kernel::pack_rt::encode_wire_value(&invocation.to_value()), view_state: semio_os_kernel::pack_rt::encode_wire_value(&process_view().to_value()) };
    let command = encode_app_command(&command).await.expect("encode Process action");
    let mut envelopes = CommandEnvelopeSet::try_new().expect("command owners");
    envelopes.try_push(CommandEnvelope { instance: INSTANCE, seq: 11, command }).unwrap_or_else(|(fault, _)| panic!("admit Process command: {fault:?}"));
    let batch = CommandBatch::try_new(91, envelopes).unwrap_or_else(|(fault, _)| panic!("admit Process batch: {fault:?}"));
    let mut driver = CommandBatchDriver::new(91, batch);
    for _ in 0..256 {
        let event = driver.next_page().expect("Process command page").map(|(cursor, bytes)| Event::CommandIngressPage { cursor, bytes }).unwrap_or(Event::Wake);
        let result = runtime.execute_turn(instance, &mut [event], budget()).await;
        assert!(result.ui_patches.is_empty());
        match driver.observe(&result.command_ingress, COMMAND_PAGE_MAXIMUM_BYTES).expect("Process command acknowledgement") {
            CommandBatchProgress::Complete => return,
            CommandBatchProgress::Faulted => panic!("Process moveStep faulted"),
            CommandBatchProgress::PageReady | CommandBatchProgress::Waiting => {}
        }
    }
    panic!("Process moveStep did not complete");
}

#[semio_framework_async_macros::async_test]
#[ignore = "receipt-bound: requires exact retained Process component and descriptor"]
async fn genuine_process_component_accepts_the_exact_canonical_cold_pair() {
    let fixture = fixture();
    let component = component_bytes();
    let (runtime, mut instance, lifetime) = open_live(&component).await;
    let (pack, spr) = canonical_pair(&fixture).await;
    let applied = load_pair(&runtime, &mut instance, lifetime, &pack, &spr).await;
    assert_ne!(applied.aggregate_sha256, [0; 32]);
    let before: Vec<&str> = fixture["steps"].as_array().expect("fixture steps").iter().map(|step| step["id"].as_str().expect("step id")).collect();
    let after: Vec<&str> = fixture["expectedOrder"].as_array().expect("expected order").iter().map(|id| id.as_str().expect("step id")).collect();
    let mut retained = RetainedSurface::default();
    let mut session = 940_051;
    render_timeline(&runtime, &mut instance, lifetime, &mut retained, &before, &mut session).await;
    let previous_revision = retained.revision;
    move_step(&runtime, &mut instance, &fixture).await;
    render_timeline(&runtime, &mut instance, lifetime, &mut retained, &after, &mut session).await;
    assert!(retained.revision > previous_revision);
    runtime.guest.drop_instance(instance).await;
}

#[semio_framework_async_macros::async_test]
#[ignore = "receipt-bound: requires exact retained Process component and descriptor"]
async fn genuine_process_component_rejects_stale_cold_authority() {
    let component = component_bytes();
    let (runtime, mut instance, lifetime) = open_live(&component).await;
    let (pack, spr) = canonical_pair(&fixture()).await;
    let mut header = cold_header(&pack, &spr, lifetime);
    header.lifetime.guest_lifetime += 1;
    let result = runtime.execute_turn(&mut instance, &mut [Event::ColdDocumentPairPage(cold_page(&header, &pack, &spr, 0))], budget()).await;
    assert!(matches!(result.cold_pair_ingress, ColdPairIngressStatus::Fault { ref fault, .. } if fault == b"cold-pair.not-live"));
    assert!(result.ui_patches.is_empty());
    runtime.guest.drop_instance(instance).await;
}
