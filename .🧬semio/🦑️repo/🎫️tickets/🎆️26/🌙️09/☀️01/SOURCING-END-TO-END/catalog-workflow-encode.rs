//! 🧪️ Produce only the Workflow Pack/SPR pair for the ticket's real Sourcing → Puzzle fixture.
use semio_framework_artifact_workflow_workflow::{validate_workflow_snapshot, WorkflowMutation, WorkflowSnapshot, S_WORKFLOW_SCHEMA};
use semio_os_kernel as protocol;
use semio_os_run::SpaceBundle;
use std::path::PathBuf;
use semio_framework_artifact_workflow_run::{RunArtifact, RunMutation, RunNodeStatus, RunStatus};
use semio_s_artifact_sourcing_curation_schema::{CurationSnapshot, SourcingMutation};
use semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dPlaySnapshot;
use semio_s_artifact_puzzle_3d_mutations::Puzzle3dMutation;
use semio_framework_artifact_reference::{ArtifactDialect, ArtifactRef};
use semio_s_artifact_stdio_semio_kit::schema::{mutations::SemioKitMutation, snapshot::SemioKitSnapshot};
use semio_s_artifact_stdio_semio_kit_member::SemioKitMember;
use protocol::os_store::{text_format::parse_document_pack, MemberFactory, OwnerRef};
use protocol::os_spr::{decode_history, DecodeOptions};
use protocol::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer;

const CATALOG_KINDS: [&str; 2] = ["beam-kvh-c24", "beam-steel-ipe200"];

fn valid_bundle_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

fn generated_root() -> Result<PathBuf, String> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let parent = manifest.parent().ok_or("Missing ticket root")?;
    if parent.file_name().and_then(|name| name.to_str()) == Some("🗑️generated") { return Ok(parent.to_path_buf()); }
    Ok(parent.join("🗑️generated"))
}

async fn encode(name: &str, genesis: bool) -> Result<(), String> {
    if !valid_bundle_name(name) {
        return Err("A simple new bundle name is required".into());
    }
    let source = if genesis { include_str!("catalog-puzzle-genesis.json") } else { include_str!("catalog-workflow.json") };
    let workflow: WorkflowSnapshot = semio_framework_pack_json::from_json_str(source, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    if !validate_workflow_snapshot(&workflow).await.ok {
        return Err("The native Workflow validator refused the fixture".into());
    }
    let envelope = protocol::os_store::document_materialize::create_document_envelope::<WorkflowSnapshot, WorkflowMutation>(
        S_WORKFLOW_SCHEMA, "catalog-fixture", workflow.clone(), None, &protocol::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer,
    );
    let mut store = protocol::ArtifactStore::new::<protocol::os_store::ArtifactSnapshotPublication>(envelope, protocol::os_spr::ActorId(protocol::os_spr::LOCAL_ACTOR_ID.into())).await.map_err(|error| error.to_string())?;
    protocol::install_unscheduled_catalog(&mut store, protocol::os_store::document_store_owners::funded_bounded_artifact_store_owners::<WorkflowSnapshot, WorkflowMutation>()).map_err(|error| error.to_string())?;
    let encoded = store.snapshot_pack().await.map_err(|error| error.to_string());
    let closed = store.close_owned_unscheduled().map_err(|error| error.to_string());
    let encoded = encoded?;
    closed?;
    let decoded: protocol::os_store::text_format::ParsedDocumentText<WorkflowSnapshot, WorkflowMutation> =
        protocol::os_store::text_format::parse_document_pack(&encoded.pack, &encoded.spr, &protocol::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(|error| error.to_string())?;
    if decoded.into_snapshot() != workflow {
        return Err("Production Workflow Pack/SPR round trip changed the fixture".into());
    }
    let generated = generated_root()?;
    std::fs::create_dir_all(&generated).map_err(|error| error.to_string())?;
    let bundle = generated.join(name);
    std::fs::create_dir(&bundle).map_err(|error| error.to_string())?;
    let space = SpaceBundle::open(&bundle);
    space.write_space_document(&encoded.pack, &encoded.spr).map_err(|error| error.to_string())?;
    let (pack, spr) = space.read_space_document().map_err(|error| error.to_string())?;
    let persisted: protocol::os_store::text_format::ParsedDocumentText<WorkflowSnapshot, WorkflowMutation> =
        protocol::os_store::text_format::parse_document_pack(&pack, &spr, &protocol::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(|error| error.to_string())?;
    if persisted.into_snapshot() != workflow {
        return Err("Persisted Workflow Pack/SPR round trip changed the fixture".into());
    }
    println!("{{\"workflowEncoded\":true,\"guestDocuments\":false}}");
    Ok(())
}

struct InspectionPolicy;
impl pack::PackTransportPolicy for InspectionPolicy {
    fn checkpoint(&self, _: pack::PackTransportProgress) -> Result<(), semio_framework_value::ValueError> { Ok(()) }
    fn progress(&self, _: pack::PackTransportProgress) {}
}

async fn inspect_baseline(name: &str, context: &pack::PackTransportContext) -> Result<(), String> {
    let bundle = SpaceBundle::open(generated_root()?.join(name));
    if bundle.read_artifact("artifacts/puzzle").await.map_err(|e| e.to_string())?.is_some() {
        return Err("The isolated Puzzle bundle must start without a source archive".into());
    }
    let generation = bundle.open_run_generation("default").map_err(|e| e.to_string())?.ok_or("Missing isolated Puzzle generation")?;
    let (pack, spr) = generation.read_document(context).map_err(|e| e.to_string())?;
    let run = parse_document_pack::<RunArtifact, RunMutation>(&pack, &spr, &ArtifactPackGenesisProducer).await.map_err(|e| e.to_string())?.into_snapshot();
    let [puzzle] = run.node_records.as_slice() else { return Err("Expected one isolated Puzzle record".into()); };
    if !run.sealed || run.status != RunStatus::Succeeded || puzzle.node_id != "puzzle" || puzzle.status != RunNodeStatus::Computed || !puzzle.input_fingerprints.is_empty() {
        return Err("Expected a sealed fresh successful Puzzle generation with no input".into());
    }
    let archive = generation.read_node_archive("puzzle", context).await.map_err(|e| e.to_string())?;
    let target = parse_document_pack::<Puzzle3dPlaySnapshot, Puzzle3dMutation>(&archive.parent_pack, &archive.parent_spr, &ArtifactPackGenesisProducer).await.map_err(|e| e.to_string())?.into_snapshot();
    if target.typed().meta.kind_catalogs.as_ref().is_some_and(|catalogs| {
        catalogs.objects.iter().any(|kind| CATALOG_KINDS.contains(&kind.id.as_str()))
    }) {
        return Err("An imported catalog kind already exists in the isolated Puzzle genesis".into());
    }
    Ok(())
}

async fn inspect(name: &str, baseline: &str, counts: [u32; 2]) -> Result<(), String> {
    if counts.contains(&0) { return Err("The admitted History counts must be positive".into()); }
    if !valid_bundle_name(name) || !valid_bundle_name(baseline) || name.eq_ignore_ascii_case(baseline) {
        return Err("Two distinct simple bundle names are required".into());
    }
    let root = generated_root()?.join(name);
    let bundle = SpaceBundle::open(root);
    let source = bundle.read_artifact("artifacts/sourcing").await.map_err(|e| e.to_string())?.ok_or("Missing Sourcing source archive")?;
    if bundle.read_artifact("artifacts/puzzle").await.map_err(|e| e.to_string())?.is_some() { return Err("Puzzle source must be absent for genesis".into()); }
    let context = pack::PackTransportContext::try_new(pack::TransportAdmission::new(1 << 20, 0), InspectionPolicy).map_err(|e| e.to_string())?;
    inspect_baseline(baseline, &context).await?;
    let generation = bundle.open_run_generation("default").map_err(|e| e.to_string())?.ok_or("No committed run generation")?;
    let (run_pack, run_spr) = generation.read_document(&context).map_err(|e| e.to_string())?;
    let run = parse_document_pack::<RunArtifact, RunMutation>(&run_pack, &run_spr, &ArtifactPackGenesisProducer).await.map_err(|e| e.to_string())?.into_snapshot();
    let nodes: std::collections::BTreeSet<_> = run.node_records.iter().filter(|row| row.status == RunNodeStatus::Computed).map(|row| row.node_id.as_str()).collect();
    if !run.sealed || run.status != RunStatus::Succeeded || run.node_records.len() != 2 || nodes != std::collections::BTreeSet::from(["sourcing", "puzzle"]) { return Err("Expected a sealed fresh successful two-guest generation".into()); }
    let producer = run.node_records.iter().find(|row| row.node_id == "sourcing").ok_or("Missing Sourcing run record")?;
    let consumer = run.node_records.iter().find(|row| row.node_id == "puzzle").ok_or("Missing Puzzle run record")?;
    let [input] = consumer.input_fingerprints.as_slice() else { return Err("Expected one delivered Puzzle input".into()); };
    let mut outputs = producer.output_fingerprints.iter().filter(|row| row.port_id == "sourcing:catalog:out:out");
    let output = outputs.next().ok_or("Missing Sourcing catalog output")?;
    if outputs.next().is_some() || input.edge_id != "catalog-edge" || input.source_node_id != "sourcing" || input.source_port_id != output.port_id || input.target_port_id != "puzzle:kit:in:in" || input.upstream_fingerprint != output.fingerprint || input.fingerprint != output.fingerprint { return Err("The direct Puzzle catalog input must match the Sourcing output".into()); }
    let sourcing = generation.read_node_archive("sourcing", &context).await.map_err(|e| e.to_string())?;
    let puzzle = generation.read_node_archive("puzzle", &context).await.map_err(|e| e.to_string())?;
    let before = parse_document_pack::<CurationSnapshot, SourcingMutation>(&source.parent_pack, &source.parent_spr, &ArtifactPackGenesisProducer).await.map_err(|e| e.to_string())?.into_snapshot();
    let after = parse_document_pack::<CurationSnapshot, SourcingMutation>(&sourcing.parent_pack, &sourcing.parent_spr, &ArtifactPackGenesisProducer).await.map_err(|e| e.to_string())?.into_snapshot();
    let target = parse_document_pack::<Puzzle3dPlaySnapshot, Puzzle3dMutation>(&puzzle.parent_pack, &puzzle.parent_spr, &ArtifactPackGenesisProducer).await.map_err(|e| e.to_string())?.into_snapshot();
    let objects = &target.typed().meta.kind_catalogs.as_ref().ok_or("Missing Puzzle kind catalogs")?.objects;
    for (id, count) in CATALOG_KINDS.into_iter().zip(counts) {
        let admitted = |snapshot: &CurationSnapshot| {
            let records: Vec<_> = snapshot.curated.iter().filter(|row| row.object_id == id).map(|row| row.count).collect();
            records == [count] && snapshot.stock_extra.iter().filter(|row| row.id == id).count() == 1
        };
        if !admitted(&before) || !admitted(&after) || objects.iter().filter(|row| row.id == id).count() != 1 { return Err(format!("Sourcing quantity or Puzzle kind differs from the admitted evidence for {id}")); }
    }
    if before.catalog.child_id != after.catalog.child_id || before.catalog.target != after.catalog.target || source.members != sourcing.members { return Err("The Sourcing catalog archive and its child owner must be preserved".into()); }
    let mut candidates = source.members.iter().filter(|member| member.owner.slot == "catalog" && member.reference.artifact_id == before.catalog.child_id && member.owner.child_id == before.catalog.child_id);
    let member = candidates.next().ok_or("Missing exact catalog member")?;
    if candidates.next().is_some() { return Err("Ambiguous catalog member".into()); }
    let reference = |row: &protocol::DocumentArchiveArtifactRef| ArtifactRef { artifact_id: row.artifact_id.clone(), dialect: ArtifactDialect { artifact_kind: row.artifact_kind.clone(), standard: row.standard.clone(), subset: row.subset.clone() } };
    if reference(&member.reference) != before.catalog.target { return Err("Catalog member dialect differs from the stored child reference".into()); }
    let parent_history = decode_history(&source.parent_spr, &DecodeOptions::default()).await.map_err(|e| e.to_string())?;
    let actual_parent = parent_history.composition.as_ref().and_then(|row| row.dialect.as_ref()).ok_or("Missing Sourcing parent dialect")?;
    if parent_history.doc_id != member.owner.parent.artifact_id || actual_parent.0 != "s.sourcing.curation" || actual_parent.1 != "1" || actual_parent.2 != semio_framework_artifact_reference::SubsetId::ANY.0 || actual_parent.0 != member.owner.parent.artifact_kind || actual_parent.1 != member.owner.parent.standard || actual_parent.2 != member.owner.parent.subset { return Err("Catalog parent differs from Sourcing's persisted document identity or dialect".into()); }
    let owner = OwnerRef { parent: reference(&member.owner.parent), slot: member.owner.slot.clone(), child_id: member.owner.child_id.clone() };
    let (kit_pack, kit_spr) = semio_os_store_text_io::decode_document_pack_bytes(&member.envelope_pack).await.map_err(|e| e.to_string())?;
    let kit_history = decode_history(&kit_spr, &DecodeOptions::default()).await.map_err(|e| e.to_string())?;
    let [kit_open] = <SemioKitMember as MemberFactory>::OPEN_DECLARATIONS else { return Err("Expected one registered Kit member declaration".into()); };
    semio_os_store_space::lifted_store::validate_member_history_identity(&kit_history, kit_open.schema, &before.catalog.target, Some(&owner)).map_err(|e| e.to_string())?;
    let kit = semio_os_store_text_io::text_format::parse_decoded_document_spr::<SemioKitSnapshot, SemioKitMutation>(&kit_pack, kit_history, &ArtifactPackGenesisProducer).await.map_err(|e| e.to_string())?.into_snapshot();
    if CATALOG_KINDS.into_iter().any(|id| kit.types.iter().filter(|kind| kind.id == id).count() != 1) { return Err("The exact source catalog child must preserve both typed kinds".into()); }
    println!("{{\"headSelected\":true,\"snapshotsVerified\":true,\"catalogChildHistoryReplayed\":true,\"directCatalogEdgeVerified\":true,\"isolatedPuzzleGenesisVerified\":true,\"semanticVerified\":true}}");
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [option, name, baseline, kvh, ipe] = args.as_slice() {
        if option == "--inspect" {
            let checked = kvh.parse::<u32>().and_then(|kvh| ipe.parse::<u32>().map(|ipe| [kvh, ipe]));
            let result = checked.map_err(|e| e.to_string()).and_then(|counts| semio_framework_async::block_on(inspect(name, baseline, counts)));
            if let Err(error) = result { eprintln!("{error}"); std::process::exit(1); }
            return;
        }
    }
    let (name, genesis) = match args.as_slice() {
        [name] => (name, false),
        [option, name] if option == "--puzzle-genesis" => (name, true),
        _ => { eprintln!("Select a new bundle, --puzzle-genesis <new-bundle>, or --inspect <bundle> <puzzle-genesis-bundle> <kvh-count> <ipe-count>"); std::process::exit(2); }
    };
    if let Err(error) = semio_framework_async::block_on(encode(name, genesis)) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
