//! 🌉️ Genuine GIS component cold-pair, render-patch, and addressed mutation acceptance.

#[path = "../../../🧪️tests/♻️cold-retirement/🦀️.rs"]
mod cold_retirement;

use semio_framework::kernel::{
    ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt, ActorInstanceLifetime, ActorInstanceOpenRequest, ActorUiPatchReceipt, Budget, ColdDocumentPairApplied, ColdDocumentPairFrontier, ColdDocumentPairHeader, ColdDocumentPairPage,
    ColdPairIngressStatus, CommandBatch, CommandBatchDriver, CommandBatchProgress, CommandEnvelope, CommandEnvelopeSet, Event, QuotaSchema, TurnResult, UiTurnPatchTransportLease, COLD_PAIR_PAGE_MAXIMUM_BYTES, COMMAND_PAGE_MAXIMUM_BYTES,
};
use semio_framework::manifest::{ActionAddress, ActionInvocation, ViewModel, ViewWindowInstance};
use semio_framework_actor::ActorId;
use semio_os_kernel::os_spr::channel::{encode_app_command, AppCommand};
use semio_plugin::AppInstanceId;
use semio_plugin_host::{shard, GuestInstance, GuestRuntime, PackageHash, PackageId, PackageRef, SharedEngineConfig, WasmtimeRuntime};
use semio_ui_contract::{Component, SurfaceKind, UiNodeId, UiPatch, UiPatchOp};
use semio_ui_scene::{SceneDoc, TiledMapScene};
use semio_s_artifact_gis_gismap::standards::v1::subsets::any::schema::mutations::GisMapMutation;
use semio_s_artifact_gis_gismap::{gis_map_snapshot_with_derived_children, GisMapSnapshot, MapFeature, GIS_MAP_SCHEMA};
use std::collections::BTreeMap;

const INSTANCE: u32 = 1;
const ACTIVATION_GENERATION: u64 = 41;
const OPEN_SEQUENCE: u64 = 7;
const TRANSFER_GENERATION: u64 = 51;
const COMMAND_GENERATION: u64 = 91;
const COMMAND_SEQUENCE: u64 = 11;
const SURFACE: &str = "1:gis2d-main";

fn fixture() -> serde_json::Value {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌉️component-cold-map-patch/🔣️.json")).expect("schema-owned GIS component fixture");
    assert_eq!(fixture["authority"]["activationGeneration"].as_u64(),Some(ACTIVATION_GENERATION));
    assert_eq!(fixture["authority"]["requestSequence"].as_u64(),Some(OPEN_SEQUENCE));
    assert_eq!(fixture["authority"]["transferGeneration"].as_u64(),Some(TRANSFER_GENERATION));
    fixture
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
    let bytes = std::fs::read(std::env::var_os("SEMIO_GIS_COMPONENT_WASM").expect("receipt-bound GIS component path")).expect("read receipt-bound GIS component");
    assert_eq!(hex32(std::env::var("SEMIO_GIS_COMPONENT_SHA256").expect("receipt-bound component hash")), semio_framework_hash::Sha256::digest(&bytes));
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
    let package = PackageRef { package: PackageId("semio:gis".into()), hash: PackageHash(*semio_framework_hash::hash(bytes).as_bytes()) };
    let compiled = runtime.compile(&package, bytes).await.expect("genuine GIS component compiles");
    let mut instance = runtime.instantiate(&compiled, ActorId(1), &[], &budget()).await.expect("genuine GIS component instantiates");
    let identity = semio_plugin_host::shard::OriginalShardIdentity::issue(semio_plugin_host::shard::ShardIdentityPolicy { maximum_bytes: 64 * 1024 * 1024, grant: grant() }, Box::new(|_| true)).expect("original receiving identity");
    let runtime = TestRuntime { guest: runtime, identity: std::cell::RefCell::new(identity) };
    let open = Event::InstanceOpen {
        purpose: semio_framework::kernel::ActorInstanceOpenPurpose::Ordinary,
        request: ActorInstanceOpenRequest { activation_generation: ACTIVATION_GENERATION, instance_id: INSTANCE, request_sequence: OPEN_SEQUENCE },
        app_id: AppInstanceId("s.gis.gismap@1/*#editor".into()),
        actor: "component-cold-map-patch".into(),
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
    use pack::snapshot::ArtifactPack;

    let snapshot = gis_map_snapshot_with_derived_children(GisMapSnapshot { positions: vec![MapFeature { id: value["id"].as_str().expect("position id").into(), data: semio_os_kernel::DslValue::from(value) }], ..Default::default() });
    let document=fixture();
    let envelope = semio_os_kernel::os_store::document_materialize::create_document_envelope::<GisMapSnapshot, GisMapMutation>(GIS_MAP_SCHEMA, document["document"]["id"].as_str().expect("fixture document id"), snapshot, None, &semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let files = semio_os_kernel::os_store::text_format::print_document_pack(&envelope).await.expect("canonical GIS pack pair");
    assert_eq!(files.pack, envelope.vcs.genesis.pack().to_vec());
    cold_retirement::close_envelope(semio_s_artifact_gis_gismap::host::owned::gis_map_envelope_decode_owner_bundle().retire_envelope(envelope), semio_os_kernel::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES);
    assert!(!files.pack.is_empty() && !files.spr.is_empty());
    (files.pack, files.spr)
}

fn cold_header(pack: &[u8], spr: &[u8], lifetime: ActorInstanceLifetime) -> ColdDocumentPairHeader {
    let fixture=fixture();let authority=&fixture["authority"];
    let mut aggregate = semio_framework_hash::Sha256::new();
    aggregate.update(pack);
    aggregate.update(spr);
    ColdDocumentPairHeader {
        lifetime,
        transfer_generation: TRANSFER_GENERATION,
        descriptor_sha256: hex32(std::env::var("SEMIO_GIS_DESCRIPTOR_SHA256").expect("receipt-bound descriptor hash")),
        baseline_frontier: ColdDocumentPairFrontier { document_id: fixture["document"]["id"].as_str().expect("fixture document id").into(), head_edit_ordinal: authority["headEditOrdinal"].as_u64().expect("fixture head ordinal"), head_edit_id: authority["headEditId"].as_str().expect("fixture head id").into(), last_commit_seq: authority["lastCommitSeq"].as_u64().expect("fixture commit sequence"), chain_sha256: hex32(authority["chainSha256"].as_str().expect("fixture chain hash").into()) },
        pack_sha256: semio_framework_hash::Sha256::digest(pack),
        spr_sha256: semio_framework_hash::Sha256::digest(spr),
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
    let applied = applied.expect("terminal page applies canonical GIS pair");
    assert_eq!(applied.lifetime, lifetime);
    assert_eq!(applied.transfer_generation, TRANSFER_GENERATION);
    assert_eq!(applied.baseline_frontier, header.baseline_frontier);
    assert_eq!(applied.aggregate_sha256, header.aggregate_sha256);
    applied
}

/// 🩹️ The RETAINED receiver of this surface, the way every render host holds one: a revision and an
/// id-keyed node table folded from the published patches. A plugin publishes the surface ONCE in
/// full and every later render as a delta — the addressed `patchPositions` render is two
/// `SetComponent` ops (the lane's packed text leaf and the surface spine) against nodes the first
/// patch installed — so a reader that decodes one patch in isolation sees no surface at all from the
/// second render onwards.
#[derive(Default)]
struct RetainedSurface {
    revision: u64,
    nodes: Vec<semio_ui_contract::UiNodeRecord>,
}

impl RetainedSurface {
    /// 🩹️ Folds one published patch in. `base_revision` must be exactly the revision this receiver
    /// already holds, so a skipped or replayed publication is a refusal rather than a silent gap.
    fn apply(&mut self, patch: &UiPatch) {
        assert_eq!(patch.base_revision.0, self.revision, "GIS patch publishes against the retained revision");
        for operation in patch.ops.iter() {
            match operation {
                UiPatchOp::Upsert(record) => {
                    let record = record.credited_clone().expect("retained GIS node record");
                    match self.nodes.iter_mut().find(|current| current.id == record.id) {
                        Some(current) => *current = record,
                        None => self.nodes.push(record),
                    }
                }
                UiPatchOp::SetComponent { id, component } => {
                    self.node_mut(*id).component = component.credited_clone().expect("retained GIS component");
                }
                UiPatchOp::SetChildren { id, children } => self.node_mut(*id).children = children.clone(),
                UiPatchOp::Remove { id } => self.remove_subtree(*id),
                _ => {}
            }
        }
        self.revision = patch.revision.0;
    }

    fn node_mut(&mut self, id: UiNodeId) -> &mut semio_ui_contract::UiNodeRecord {
        self.nodes.iter_mut().find(|record| record.id == id).expect("retained GIS node the patch mutates")
    }

    fn remove_subtree(&mut self, id: UiNodeId) {
        let mut frontier = vec![id];
        while let Some(current) = frontier.pop() {
            let Some(index) = self.nodes.iter().position(|record| record.id == current) else { continue };
            let record = self.nodes.swap_remove(index);
            frontier.extend(record.children.iter().copied());
        }
    }

    /// 🚚️ The ASSEMBLED tiled-map scene: the spine decoded out of the fixed-capacity
    /// `SurfaceProps.doc`, plus every out-of-doc payload lane (`SceneDoc::split_lanes`) that rides
    /// beside it as a `paged_text_carrier` child of the same node. `map_descriptor_json` IS such a lane
    /// (`framework.scene.tiledmap.mapDescriptor`), so a bare `semio_ui_scene::decode` reads it
    /// as the empty spine field — this is the Rust twin of the React Interpreter's `sceneFromLanes`
    /// and of the framework's own `built_surface_scene`.
    fn scene(&self) -> Option<TiledMapScene> {
        let surface = self.nodes.iter().find(|record| match &record.component {
            Component::Surface(props) => props.kind == SurfaceKind::TiledMap && props.doc_schema.as_str() == "tiled-map@1",
            _ => false,
        })?;
        let Component::Surface(props) = &surface.component else { return None };
        let mut scene: TiledMapScene = semio_ui_scene::decode(props).ok()?;
        for child in surface.children.iter() {
            let Some(carrier) = self.nodes.iter().find(|record| record.id == *child) else { continue };
            scene.merge_lane(carrier.key.as_str(), self.carrier_text(carrier));
        }
        Some(scene)
    }

    /// 🚚️ Depth-first concatenation of every `Component::Text` leaf under one lane carrier — the exact
    /// inverse of `paged_text_carrier`, read through the retained id table.
    fn carrier_text(&self, root: &semio_ui_contract::UiNodeRecord) -> String {
        let mut payload = String::new();
        let mut frontier = vec![root];
        let mut order = Vec::new();
        while let Some(current) = frontier.pop() {
            order.push(current);
            for child in current.children.iter().rev() {
                if let Some(record) = self.nodes.iter().find(|record| record.id == *child) {
                    frontier.push(record);
                }
            }
        }
        for current in order {
            if let Component::Text(text) = &current.component {
                payload.push_str(&text.packed_payload());
            }
        }
        payload
    }
}

async fn retain_patch(result: TurnResult, expected_lifetime: ActorInstanceLifetime, session: u64, retained: &mut RetainedSurface) -> (ActorUiPatchReceipt, String, u64, Option<TiledMapScene>) {
    let receipt = result.ui_patch_receipt.expect("one exact GIS patch receipt");
    assert_eq!(receipt.lifetime, expected_lifetime);
    assert_eq!(result.ui_patches.len(), 1);
    let bridged = shard::to_actor_turn_result(result, session, 0, 0).await.expect("GIS patch enters retained shard owner");
    let lease = UiTurnPatchTransportLease::try_from_token(&bridged.ui_patches, session).expect("one exact GIS patch transport token");
    assert!(UiTurnPatchTransportLease::try_from_token(&bridged.ui_patches, session).is_err());
    let mut owner = lease.take_owner().unwrap_or_else(|_| panic!("one GIS patch owner"));
    assert_eq!(owner.len(), 1);
    let patch = owner.iter().next().expect("one delivered GIS patch");
    assert_eq!(patch.surface.as_ref(), SURFACE);
    retained.apply(patch);
    let scene = retained.scene();
    let surface = patch.surface.as_ref().to_string();
    let revision = patch.revision.0;
    while !owner.close_step() {}
    (receipt, surface, revision, scene)
}

async fn render_until_scene(runtime: &TestRuntime, instance: &mut GuestInstance, lifetime: ActorInstanceLifetime, marker: &str, session: &mut u64, retained: &mut RetainedSurface) -> (TiledMapScene, u64) {
    use semio_os_kernel::ToValue;
    let mut event = Event::SurfaceVisible { surface: SURFACE.into(), body_key: "gis2d.play.composite".into(), view_state: semio_os_kernel::pack_rt::encode_wire_value(&gis_view().to_value()) };
    let mut matched = None;
    for _ in 0..256 {
        let result = runtime.execute_turn(instance, &mut [event], budget()).await;
        event = Event::Wake;
        if result.ui_patches.is_empty() {
            if let Some(scene) = matched.take() {
                return scene;
            }
            continue;
        }
        let (receipt, surface, revision, scene) = retain_patch(result, lifetime, *session, retained).await;
        *session += 1;
        event = Event::PatchAck { receipt, surface, revision };
        if let Some(scene) = scene {
            assert!(scene.map_descriptor_json.contains(marker), "map scene omits {marker}");
            matched = Some((scene, revision));
        }
    }
    panic!("genuine GIS component did not render a tiled-map patch within 256 turns")
}

fn gis_view() -> ViewModel {
    ViewModel {
        active_mode_id: Some("edit".into()),
        active_window_kind_id: Some("gis2d-main".into()),
        window_id: Some("gis2d-main".into()),
        window_instances: vec![ViewWindowInstance { id: "gis2d-main".into(), window_kind_id: "gis2d-main".into() }],
        ..ViewModel::new(semio_framework::Locale::En, semio_framework::Terminology::Native)
    }
}

async fn dispatch_patch_positions(runtime: &TestRuntime, instance: &mut GuestInstance, position: &serde_json::Value) {
    use semio_os_kernel::ToValue;

    let mut arguments = BTreeMap::new();
    arguments.insert("positionsJson".into(), semio_os_kernel::DslValue::String(serde_json::to_string(&[position]).expect("position JSON")));
    let invocation = ActionInvocation {
        expected_document_revision: None,
        address: ActionAddress { plugin_id: "gis".into(), app_id: "s.gis.gismap@1/*#editor".into(), mode_id: "edit".into(), window_kind_id: "gis2d-main".into(), window_instance_id: "gis2d-main".into(), action_id: "patchPositions".into() },
        arguments,
    };
    let view = gis_view();
    let command = AppCommand::Command { seq: COMMAND_SEQUENCE, command: semio_os_kernel::pack_rt::encode_wire_value(&invocation.to_value()), view_state: semio_os_kernel::pack_rt::encode_wire_value(&view.to_value()) };
    let command = encode_app_command(&command).await.expect("encode addressed GIS mutation");
    let mut envelopes = CommandEnvelopeSet::try_new().expect("fixed command owners");
    envelopes.try_push(CommandEnvelope { instance: INSTANCE, seq: COMMAND_SEQUENCE, command }).unwrap_or_else(|(fault, _)| panic!("admit GIS command: {fault:?}"));
    let batch = CommandBatch::try_new(COMMAND_GENERATION, envelopes).unwrap_or_else(|(fault, _)| panic!("admit GIS command batch: {fault:?}"));
    let mut driver = CommandBatchDriver::new(COMMAND_GENERATION, batch);
    for _ in 0..256 {
        let event = driver.next_page().expect("retained GIS command page").map(|(cursor, bytes)| Event::CommandIngressPage { cursor, bytes }).unwrap_or(Event::Wake);
        let result = runtime.execute_turn(instance, &mut [event], budget()).await;
        assert!(result.ui_patches.is_empty(), "command mutation publishes only after an explicit surface render turn");
        match driver.observe(&result.command_ingress, COMMAND_PAGE_MAXIMUM_BYTES).expect("exact GIS command acknowledgement") {
            CommandBatchProgress::Complete => return,
            CommandBatchProgress::Faulted => panic!("genuine GIS patchPositions command faulted"),
            CommandBatchProgress::PageReady | CommandBatchProgress::Waiting => {}
        }
    }
    panic!("genuine GIS patchPositions command did not reach terminal acknowledgement")
}

#[semio_framework_async_macros::async_test]
#[ignore = "receipt-bound: only its producer `🌉️component-cold-map-patch/🟦️.ts` can bind SEMIO_GIS_COMPONENT_WASM; it selects this law by exact name"]
async fn genuine_gis_component_cold_loads_and_patches_the_exact_tiled_map_surface() {
    let fixture = fixture();
    let component = component_bytes();
    let (runtime, mut instance, lifetime) = open_live(&component).await;
    let (pack, spr) = canonical_pair(&fixture["document"]["before"]).await;
    let applied = load_pair(&runtime, &mut instance, lifetime, &pack, &spr).await;
    assert_ne!(applied.aggregate_sha256, [0; 32]);
    let mut session = 940_051;
    let mut retained = RetainedSurface::default();
    let (before, before_revision) = render_until_scene(&runtime, &mut instance, lifetime, "cold-before", &mut session, &mut retained).await;
    assert!(!before.map_descriptor_json.contains("patched-after"));
    dispatch_patch_positions(&runtime, &mut instance, &fixture["document"]["after"]).await;
    let (after, after_revision) = render_until_scene(&runtime, &mut instance, lifetime, "patched-after", &mut session, &mut retained).await;
    assert!(!after.map_descriptor_json.contains("cold-before"));
    assert!(after_revision > before_revision);
}

#[semio_framework_async_macros::async_test]
#[ignore = "receipt-bound: only its producer `🌉️component-cold-map-patch/🟦️.ts` can bind SEMIO_GIS_COMPONENT_WASM; it selects this law by exact name"]
async fn genuine_gis_component_rejects_stale_cold_authority_before_loading() {
    let fixture = fixture();
    let component = component_bytes();
    let (runtime, mut instance, lifetime) = open_live(&component).await;
    let (pack, spr) = canonical_pair(&fixture["document"]["before"]).await;
    let mut header = cold_header(&pack, &spr, lifetime);
    header.lifetime.guest_lifetime += 1;
    let result = runtime.execute_turn(&mut instance, &mut [Event::ColdDocumentPairPage(cold_page(&header, &pack, &spr, 0))], budget()).await;
    assert!(matches!(result.cold_pair_ingress, ColdPairIngressStatus::Fault { ref fault, .. } if fault == b"cold-pair.not-live"));
    assert!(result.ui_patches.is_empty());
}
