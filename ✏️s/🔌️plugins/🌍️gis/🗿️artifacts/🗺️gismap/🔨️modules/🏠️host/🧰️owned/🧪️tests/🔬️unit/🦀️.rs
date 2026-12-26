use crate::standards::v1::subsets::any::schema::mutations::GisMapMutation;
use crate::{GisMapSnapshot, MapFeature};
use semio_framework_value::{retained_clone::RetainedCloneGrant, retained_clone::RetainedCloneProgress, retained_clone::RetainedCloneStep};
use semio_framework_value::RetirementDemand;
#[allow(unused_imports)]
#[allow(unused_imports)]
use protocol::{Mutation, OpBinary};
#[allow(unused_imports)]
use crate::host::owned::*;
use crate::mutations::{create_position, create_region, create_route, delete_position, delete_region, delete_route, reorder_positions, reorder_regions, reorder_routes, replace_position_data, replace_region_data, replace_route_data, set_position_property, remove_position_property, set_route_property, remove_route_property, set_region_property, remove_region_property};
use crate::standards::v1::subsets::any::io::text::snapshot::{default_document};
use crate::standards::v1::subsets::any::io::text::snapshot::{empty_gis_map_snapshot};
use crate::GIS_MAP_SCHEMA;
use serde_json::json;

/// 🎟️ Unbounded retained grant: the pre-migration step budget carried no retained limit.
const UNBOUNDED_STEP_GRANT: semio_framework_job::RetainedCloneGrant = semio_framework_job::RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX };

fn dsl_of(value: &serde_json::Value) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::from(value)
}

fn sample_feature(id: &str) -> MapFeature {
    MapFeature { id: id.into(), data: dsl_of(&json!({ "id": id, "lon": 1.5, "lat": 2.5 })) }
}


fn retire_owned_exact<T: 'static>(factory: &dyn store::ArtifactOwnedValueRetirementFactory<T>, value: T) -> Box<dyn store::ErasedSnapshotRetirement> {
    let demand = factory.retire_owned_demands(&value).expect("one GIS owner quotes its birth");
    let birth = grant_for(semio_framework_value::RetirementDemand { depth: demand.depth.max(2), ..demand });
    let mut bank = semio_framework_value_testing_admission::stocked_bank();
    let mut slot = Some(value);
    let (poll, _) = semio_framework_value_testing_admission::bank_run(&mut bank, birth, 1 << 20, |effect| semio_framework_value::factory_retire_owned(factory, &mut slot, effect));
    match poll {
        semio_framework_value::RetainedWorkPoll::Complete(turn) => match turn.result {
            Ok((owner, receipt)) => {
                assert!(receipt.fits(birth));
                owner
            }
            Err(error) => panic!("GIS owner birth refused: {error:?}"),
        },
        semio_framework_value::RetainedWorkPoll::Pending { .. } => panic!("GIS owner birth stayed pending"),
    }
}

/// ♻️ One close turn of an erased owner under its original caller: a retirement runs only inside a live producer invocation.
fn close_erased(retirement: &mut dyn store::ErasedSnapshotRetirement, turns: &mut GisOriginalTurns, demand: semio_framework_value::RetirementDemand, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> semio_framework_job::InteractiveJobCloseStep {
    turns.turn(grant, |context| semio_framework_job::close_original_effect_step(context, demand, |effect| semio_framework_value::close_owner(&mut *retirement, demand.copy_bytes, effect)))
}

fn retirement_turns() -> GisOriginalTurns {
    GisOriginalTurns::new(semio_framework_job::OperationId(603), semio_framework_job::Generation(1))
}

fn grant_for(demand: semio_framework_value::RetirementDemand) -> semio_framework_value::retained_clone::RetainedCloneGrant {
    semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) }
}

fn install_gis_map_owners(store: &mut store::ArtifactStore<GisMapSnapshot, GisMapMutation>) {
    let owners = store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<GisMapSnapshot, GisMapMutation>().expect("GIS owner catalog is fully funded");
    if let Err((error, _owners)) = store.install_document_store_owners_exact(owners) {
        panic!("GIS store refused its exact owner catalog: {error}");
    }
}

#[semio_framework_async_macros::async_test]
async fn gis_map_document_text_round_trips_through_store() {
    let initial = empty_gis_map_snapshot();
    let envelope = store::os_store::document_materialize::create_document_envelope(GIS_MAP_SCHEMA, "gis2d-demo", initial, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut store = store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("valid artifact store fixture");
    install_gis_map_owners(&mut store);
    store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![GisMapMutation::CreatePosition(create_position::CreatePosition { index: 0, item: sample_feature("p1") })], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("apply");
    semio_os_store_test_support::assert_document_text_round_trip(&store).await;
    semio_os_store_test_support::assert_document_pack_round_trip(&store).await;
    let files = store.snapshot_pack().await.expect("GIS Map pack files");
    assert_eq!(store.snapshot_pair().await.expect("GIS Map saved pair"), (files.pack, files.spr), "a save writes exactly the persisted pair of the pack files, without their text mirror");
    close_gis_map_candidate(store);
}

type GisMapStoreInitializationAuthority = store::ArtifactStoreReplayInitializer<GisMapSnapshot, GisMapMutation, store::os_store::document_store_owners::BoundedDocumentStoreOwnerProducer>;

fn gis_map_initializer(envelope: store::os_store::store_schema::ArtifactEnvelope<GisMapSnapshot, GisMapMutation>, operation: semio_framework_job::OperationId, generation: semio_framework_job::Generation) -> GisMapStoreInitializationAuthority {
    GisMapStoreInitializationAuthority::new(envelope, GIS_MAP_SCHEMA, operation, generation, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()))
}

fn empty_gis_map_initializer(operation: semio_framework_job::OperationId, generation: semio_framework_job::Generation) -> GisMapStoreInitializationAuthority {
    let envelope = store::os_store::document_materialize::create_document_envelope(GIS_MAP_SCHEMA, "gis-map-retained-load", empty_gis_map_snapshot(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    gis_map_initializer(envelope, operation, generation)
}


const ORIGINAL_STOCK: semio_framework_job::RetainedCloneGrant = semio_framework_job::RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4_096 };

/// 🎟️ One original fixture caller with its decode owner: every GIS initializer turn runs under the Job's original issuer.
struct GisOriginalTurns {
    caller: semio_framework_job::OriginalJobFixtureCaller,
    decoder: semio_framework_job::OriginalJobDecodeOwner,
}

impl GisOriginalTurns {
    fn new(operation: semio_framework_job::OperationId, generation: semio_framework_job::Generation) -> Self {
        Self { caller: semio_framework_job::OriginalJobFixtureCaller::admit(operation, generation, ORIGINAL_STOCK, || Some(0), u64::MAX, 1 << 40), decoder: semio_framework_job::OriginalJobDecodeOwner::empty() }
    }

    fn turn<R>(&mut self, grant: semio_framework_job::RetainedCloneGrant, advance: impl FnOnce(&mut semio_framework_job::StepContext<'_>) -> Result<R, semio_framework_job::OriginalTurnFailure>) -> R {
        self.caller.turn_with_decoder(grant, &mut self.decoder, advance).expect("GIS original turn")
    }

    fn finish(mut self) {
        for _ in 0..4_096 {
            if self.decoder.terminal_is_empty() {
                break;
            }
            let decoder = &mut self.decoder;
            self.caller
                .turn(ORIGINAL_STOCK, |cx| {
                    decoder.close_on_source(cx)?;
                    Ok(())
                })
                .expect("GIS decode owner closes");
        }
        assert!(self.decoder.terminal_is_empty());
        self.caller.retire(ORIGINAL_STOCK);
    }
}

#[derive(Debug, PartialEq, Eq)]
enum GisDriveEnd {
    Complete,
    Cancelled,
    Fault,
}

fn drive_gis_map_initializer(authority: &mut GisMapStoreInitializationAuthority, turns: &mut GisOriginalTurns, operation: semio_framework_job::OperationId, generation: semio_framework_job::Generation) -> GisDriveEnd {
    drive_gis_map_initializer_under(authority, turns, semio_framework_job::ReplacementIdentity::new(0, operation, generation))
}

fn drive_gis_map_initializer_under(authority: &mut GisMapStoreInitializationAuthority, turns: &mut GisOriginalTurns, current: semio_framework_job::ReplacementIdentity) -> GisDriveEnd {
    for _ in 0..100_000 {
        let end = turns.turn(ORIGINAL_STOCK, |context| {
            context.with_replacement_current(current, |context| {
                Ok(match semio_plugin::ArtifactStoreInitializationAuthority::step(authority, context)? {
                    Some(semio_framework_job::JobOutcomeBorrow::Complete { .. }) => Some(GisDriveEnd::Complete),
                    Some(semio_framework_job::JobOutcomeBorrow::Cancelled { .. }) => Some(GisDriveEnd::Cancelled),
                    Some(semio_framework_job::JobOutcomeBorrow::Fault { .. }) => Some(GisDriveEnd::Fault),
                    _ => None,
                })
            })
        });
        if let Some(end) = end {
            return end;
        }
    }
    panic!("GIS retained initializer did not reach a bounded terminal")
}

/// 🧹️ Closes the initializer under the Source that drove it and retires that Source.
fn close_gis_map_initializer(authority: &mut GisMapStoreInitializationAuthority, mut turns: GisOriginalTurns) {
    use semio_plugin::ArtifactStoreInitializationAuthority;
    for _ in 0..100_000 {
        if authority.terminal_is_empty() {
            turns.finish();
            return;
        }
        authority.begin_close();
        let grant = grant_for(authority.retirement_demands(GIS_MAP_OWNED_FIELD_BYTES).expect("GIS initializer close quote"));
        turns.turn(grant, |context| {
            authority.close_step(context).expect("GIS initializer close step");
            Ok(())
        });
    }
    panic!("GIS initializer did not reach terminal-empty close")
}

fn close_gis_map_candidate(mut candidate: store::ArtifactStore<GisMapSnapshot, GisMapMutation>) {
    let mut disposer = semio_plugin::bounded_document_store_disposer::<GisMapSnapshot, GisMapMutation>();
    semio_plugin::close_cold_to_terminal(&mut *disposer, &mut candidate).expect("GIS candidate cold close");
    drop(disposer);
    drop(candidate);
}

#[test]
fn gis_map_history_edit_initializer_aliases_genesis_and_publishes_next_generation_and_candidate_closes_incrementally() {
    let operation = semio_framework_job::OperationId(601);
    let generation = semio_framework_job::Generation(21);
    let mut authority = empty_gis_map_initializer(operation, generation);
    let genesis = authority.envelope.as_ref().expect("retained GisMap envelope").vcs.genesis.facts().share_snapshot();
    let mut turns = GisOriginalTurns::new(operation, generation);
    assert_eq!(drive_gis_map_initializer(&mut authority, &mut turns, operation, generation), GisDriveEnd::Complete);
    let candidate = semio_plugin::ArtifactStoreInitializationAuthority::take_candidate(&mut authority).expect("exact GIS candidate");
    assert_eq!(candidate.generation_now(), 22);
    assert!(std::sync::Arc::ptr_eq(&genesis, &candidate.snapshot_owner()));
    drop(genesis);
    close_gis_map_initializer(&mut authority, turns);
    assert!(semio_plugin::ArtifactStoreInitializationAuthority::terminal_is_empty(&authority));
    drop(authority);
    close_gis_map_candidate(candidate);
}

#[test]
fn gis_map_store_initializer_cancel_and_stale_generation_return_every_owner_terminal_empty() {
    let operation = semio_framework_job::OperationId(602);
    let generation = semio_framework_job::Generation(23);
    let mut cancelled = empty_gis_map_initializer(operation, generation);
    semio_plugin::ArtifactStoreInitializationAuthority::request_cancel(&mut cancelled);
    let mut turns = GisOriginalTurns::new(operation, generation);
    assert_eq!(drive_gis_map_initializer(&mut cancelled, &mut turns, operation, generation), GisDriveEnd::Cancelled);
    turns.finish();
    assert!(semio_plugin::ArtifactStoreInitializationAuthority::terminal_is_empty(&cancelled));
    drop(cancelled);

    let stored = semio_framework_job::ReplacementIdentity::new(5, operation, generation);
    let advanced = semio_framework_job::ReplacementIdentity::new(5, operation, semio_framework_job::Generation(generation.0 + 1));
    let mut stale = empty_gis_map_initializer(operation, generation).with_replacement(Some(stored));
    let mut turns = GisOriginalTurns::new(operation, generation);
    assert_eq!(drive_gis_map_initializer_under(&mut stale, &mut turns, advanced), GisDriveEnd::Cancelled);
    close_gis_map_initializer(&mut stale, turns);
    assert!(semio_plugin::ArtifactStoreInitializationAuthority::terminal_is_empty(&stale));
    drop(stale);
}

#[test]
fn gis_map_nested_value_mutation_and_all_child_handles_retire_one_owner_per_grant() {
    fn drain(mut retirement: Box<dyn store::ErasedSnapshotRetirement>) {
        let mut turns = retirement_turns();
        for _ in 0..10_000 {
            let demand = retirement.next_demand(GIS_MAP_OWNED_FIELD_BYTES).expect("one nested GIS owner quotes its turn");
            let grant = grant_for(demand);
            assert!(close_erased(&mut *retirement, &mut turns, demand, grant).progress().fits(grant));
            if retirement.terminal_is_empty() {
                drop(retirement);
                turns.finish();
                return;
            }
        }
        panic!("nested GIS retirement did not reach terminal")
    }

    let mut snapshot = empty_gis_map_snapshot();
    snapshot.image = Some(store::os_store::artifact_child::ArtifactChild::new("image-child".into(), snapshot.drawing.target.clone()));
    drain(retire_owned_exact(&GisMapSnapshotRetirementFactory, snapshot));

    let mutation = GisMapMutation::ReplacePositionData(replace_position_data::ReplacePositionData {
        id: "position".repeat(32),
        new_data: semio_framework_value::DslValue::Object(vec![("nested".repeat(32), semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::String("payload".repeat(128)), semio_framework_value::DslValue::Bytes(vec![7; 1024]), semio_framework_value::DslValue::String("tail".into())]))]),
    });
    drain(retire_owned_exact(&GisMapMutationRetirementFactory, mutation));
}

#[test]
fn gis_map_all_twelve_mutation_variants_preserve_catalog_order_and_zero_grant_ownership() {
    let feature = |id: &str| MapFeature { id: id.into(), data: semio_framework_value::DslValue::Null };
    let mutations = vec![
        GisMapMutation::CreatePosition(create_position::CreatePosition { index: 0, item: feature("position") }),
        GisMapMutation::DeletePosition(delete_position::DeletePosition { id: "position".into() }),
        GisMapMutation::ReorderPositions(reorder_positions::ReorderPositions { id: "position".into(), to_index: 1 }),
        GisMapMutation::ReplacePositionData(replace_position_data::ReplacePositionData { id: "position".into(), new_data: semio_framework_value::DslValue::Null }),
        GisMapMutation::CreateRoute(create_route::CreateRoute { index: 0, item: feature("route") }),
        GisMapMutation::DeleteRoute(delete_route::DeleteRoute { id: "route".into() }),
        GisMapMutation::ReorderRoutes(reorder_routes::ReorderRoutes { id: "route".into(), to_index: 1 }),
        GisMapMutation::ReplaceRouteData(replace_route_data::ReplaceRouteData { id: "route".into(), new_data: semio_framework_value::DslValue::Null }),
        GisMapMutation::CreateRegion(create_region::CreateRegion { index: 0, item: feature("region") }),
        GisMapMutation::DeleteRegion(delete_region::DeleteRegion { id: "region".into() }),
        GisMapMutation::ReorderRegions(reorder_regions::ReorderRegions { id: "region".into(), to_index: 1 }),
        GisMapMutation::ReplaceRegionData(replace_region_data::ReplaceRegionData { id: "region".into(), new_data: semio_framework_value::DslValue::Null }),
        GisMapMutation::SetPositionProperty(set_position_property::SetPositionProperty { feature: "position".into(), key: "label".into(), value: semio_framework_value::DslValue::Null, before: Some("next".into()) }),
        GisMapMutation::RemovePositionProperty(remove_position_property::RemovePositionProperty { feature: "position".into(), key: "label".into() }),
        GisMapMutation::SetRouteProperty(set_route_property::SetRouteProperty { feature: "route".into(), key: "label".into(), value: semio_framework_value::DslValue::Null, before: Some("next".into()) }),
        GisMapMutation::RemoveRouteProperty(remove_route_property::RemoveRouteProperty { feature: "route".into(), key: "label".into() }),
        GisMapMutation::SetRegionProperty(set_region_property::SetRegionProperty { feature: "region".into(), key: "label".into(), value: semio_framework_value::DslValue::Null, before: Some("next".into()) }),
        GisMapMutation::RemoveRegionProperty(remove_region_property::RemoveRegionProperty { feature: "region".into(), key: "label".into() }),
    ];
    let mut turns = retirement_turns();
    for mutation in mutations {
        let mut retirement = retire_owned_exact(&GisMapMutationRetirementFactory, mutation);
        let zero = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 8 };
        let demand = retirement.next_demand(GIS_MAP_OWNED_FIELD_BYTES).expect("one catalog owner quotes its turn");
        assert_eq!(close_erased(&mut *retirement, &mut turns, demand, zero).progress(), Default::default());
        for _ in 0..1_000 {
            if retirement.terminal_is_empty() {
                break;
            }
            let demand = retirement.next_demand(GIS_MAP_OWNED_FIELD_BYTES).expect("one catalog owner quotes its turn");
            close_erased(&mut *retirement, &mut turns, demand, grant_for(demand));
        }
        assert!(retirement.terminal_is_empty());
        drop(retirement);
    }
    turns.finish();
}

//#region 🧾️CandidateProjectionLaw
/// 🧹️ Drives one candidate store to its exact terminal-empty ownership witness.
fn close_candidate_store(store: store::ArtifactStore<GisMapSnapshot, GisMapMutation>) {
    close_gis_map_candidate(store);
}

/// 🧾️ LAW: the candidate the framework-default store initializer hands the replacement pump
/// must project into the bounded child authority the pump demands, and no candidate is EVER exposed
/// before the initializer is terminal.
///
/// 🩺️ Why here and not beside the snapshot law: the pump
/// (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs`, `AwaitingMembers`) calls
/// `semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(candidate.snapshot_ref())` and maps EVERY
/// `ChildRestoreProjectionError` onto the single opaque string `candidate parent child projection is
/// invalid` — the fault `gis_map_live_envelope_submit_pump_swap_displaced_store_and_exact_ack_succeed`
/// reports (ticket 26/09/19). The sibling law
/// `every_gis_map_parent_snapshot_projects_its_canonical_child_handles` already pins every snapshot
/// this crate can CONSTRUCT; this one pins the object the pump actually holds — the candidate the
/// initializer builds, whose working value could start as `empty_child()` placeholders (all five handle
/// fields empty, exactly the shape `ChildRestoreProjection`'s visitor rejects as `InvalidReference`). If a candidate ever escapes
/// mid-clone, THIS is the law that names it instead of the pump's erased string.
#[semio_framework_async_macros::async_test]
async fn the_initialization_candidate_projects_its_canonical_child_handles() {
    use semio_plugin::ArtifactStoreInitializationAuthority;

    for (label, snapshot) in [("empty", empty_gis_map_snapshot()), ("default-document", default_document())] {
        let expected = snapshot.clone();
        let envelope = store::os_store::document_materialize::create_document_envelope(GIS_MAP_SCHEMA, "gis-map-initialization-law", snapshot, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
        let operation = semio_framework_job::OperationId(u64::MAX - 401);
        let generation = semio_framework_job::Generation(61);
        let mut authority = gis_map_initializer(envelope, operation, generation);
        let mut turns = GisOriginalTurns::new(operation, generation);
        let mut complete = false;
        for _ in 0..200_000 {
            let end = turns.turn(ORIGINAL_STOCK, |cx| {
                Ok(match ArtifactStoreInitializationAuthority::step(&mut authority, cx)? {
                    Some(semio_framework_job::JobOutcomeBorrow::Complete { .. }) => Some(GisDriveEnd::Complete),
                    Some(semio_framework_job::JobOutcomeBorrow::Cancelled { .. }) => Some(GisDriveEnd::Cancelled),
                    Some(semio_framework_job::JobOutcomeBorrow::Fault { .. }) => Some(GisDriveEnd::Fault),
                    _ => None,
                })
            });
            match end {
                Some(GisDriveEnd::Complete) => {
                    complete = true;
                    break;
                }
                Some(GisDriveEnd::Cancelled) => panic!("{label} initializer cancelled"),
                Some(GisDriveEnd::Fault) => panic!("{label} initializer faulted"),
                None => {}
            }
            if let Some(early) = ArtifactStoreInitializationAuthority::take_candidate(&mut authority) {
                let early_root = early.snapshot_root();
                let projection = format!("{:?}", semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(&*early_root));
                drop(early_root);
                close_candidate_store(early);
                panic!("{label}: a candidate was handed over before the initializer reported Complete (it projects {projection}) — the pump would see the placeholder handles");
            }
        }
        assert!(complete, "{label} initializer converges");

        let candidate = ArtifactStoreInitializationAuthority::take_candidate(&mut authority).unwrap_or_else(|| panic!("{label} candidate handoff"));
        {
            let root = candidate.snapshot_root();
            let projection = semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(&*root).unwrap_or_else(|error| {
                panic!("{label} candidate parent is not projectable: {error:?} (drawing {:?}/{:?}, image {:?}, value {:?}/{:?})", root.drawing.child_id, root.drawing.target, root.image, root.value.child_id, root.value.target)
            });
            assert_eq!(projection.len(), 2, "{label} candidate declares exactly the drawing and value children");
            for index in 0..projection.len() {
                let (slot, fields) = projection.get(index).expect("admitted row");
                assert_eq!(fields.child_id, fields.artifact_id, "{label} candidate slot {slot}: a composed child's id IS its target artifact id");
                assert_eq!(fields.artifact_kind, "s.stdio.semio", "{label} candidate slot {slot} kind");
            }
            assert_eq!(*root, expected, "{label} candidate is the exact field-by-field clone of the loaded snapshot (every feature list and every child handle)");
        }
        close_gis_map_initializer(&mut authority, turns);
        assert!(ArtifactStoreInitializationAuthority::terminal_is_empty(&authority), "{label} initializer is terminal once its candidate is handed over and it closed");
        drop(authority);
        close_candidate_store(candidate);
    }
}
//#endregion 🧾️CandidateProjectionLaw
