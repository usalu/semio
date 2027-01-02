//! 📥️ Exact registry load/reopen baseline driven through the original retained load lifecycle under one original caller.

use semio_framework_job::{OriginalJobFixtureCaller,OriginalJobDecodeOwner,OperationId,Generation,default_now_us};
use semio_plugin_window_config::{WindowConfigMutation, WindowConfigOwner, WindowConfigOwnerRegistry, WindowConfigPack, WindowConfigPackLoad, WindowConfigPackLoadPhase, WindowConfigPackLoadStep, WindowConfigPackSource};
use semio_plugin_window_config::retained::WindowConfigLoadAdmission;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_framework_value::RetirementDemand;
use semio_os_kernel as protocol;
use semio_os_kernel as store;
use std::collections::BTreeMap;

/// 🎟️ Funds exactly one quoted retirement turn with at least the given copy floor and one level of depth.
#[doc(hidden)]
pub fn quoted(demand: RetirementDemand, copy_floor: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(copy_floor), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) }
}

fn retained_load_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/📥️retained-pack-load/🔣️.json")).expect("retained-load fixture")
}

pub(super) use super::camera_owner::{CameraRetainedEdit, CameraRetainedEditCursor, RetainedLoadCameraConfig, RetainedLoadCameraConfigMutation, RetainedLoadOwnerA, RetainedLoadOwnerB};

fn turn_grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 2 << 20, maximum_depth: 128 }
}

fn load_caller() -> (OriginalJobFixtureCaller, OriginalJobDecodeOwner) {
    let stock = RetainedCloneGrant { maximum_items: 1 << 30, maximum_copy_bytes: 1 << 29, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(3402), Generation(24), stock, default_now_us, u64::MAX, 1 << 28);
    caller.retain_dispatch().unwrap();
    let decoder = caller.admitted_decoder();
    (caller, decoder)
}

fn close_decoder(caller: &mut OriginalJobFixtureCaller, decoder: &mut OriginalJobDecodeOwner) {
    for _ in 0..64 {
        if decoder.terminal_is_empty() { break; }
        caller.refreshed_turn(turn_grant(), |cx| cx.with_original_retirement(|cx| decoder.close_on_source(cx))).unwrap();
    }
    assert!(decoder.terminal_is_empty(), "load decoder close stalled");
}

/// 📥️ Loads one pack through the actual original lifecycle: admit, replay to Ready, observe, commit, retire the displaced store. A refusal at any stage is returned after the load rolled back and closed.
pub(super) fn load_pack_observing(registry: &mut WindowConfigOwnerRegistry, pack: WindowConfigPack, observe: impl FnOnce(&mut WindowConfigPackLoad)) -> Result<(), String> {
    load_pack_granted(registry, pack, turn_grant(), observe)
}

/// 📥️ The same lifecycle with every turn funded by exactly `turn`, so a denied axis stalls admission instead of answering.
pub(super) fn load_pack_granted(registry: &mut WindowConfigOwnerRegistry, pack: WindowConfigPack, turn: RetainedCloneGrant, observe: impl FnOnce(&mut WindowConfigPackLoad)) -> Result<(), String> {
    let (mut caller, mut decoder) = load_caller();
    let mut pack = Some(pack);
    let mut load: Option<WindowConfigPackLoad> = None;
    let mut admission = WindowConfigLoadAdmission::default();
    let mut outcome: Result<(), String> = Ok(());
    let mut admitted = false;
    for _ in 0..64 {
        match caller.refreshed_turn_with_decoder(turn, &mut decoder, |cx| registry.admit_retained_load(&mut pack, cx, &mut admission, &mut load)) {
            Ok(true) => { admitted = true; break; }
            Ok(false) => {}
            Err(failure) => { outcome = Err(format!("{failure:?}")); break; }
        }
    }
    if outcome.is_ok() && !admitted { outcome = Err("load admission never settled".into()); }
    let mut ready = false;
    if outcome.is_ok() {
        for _ in 0..200_000 {
            match caller.refreshed_turn_with_decoder(turn_grant(), &mut decoder, |cx| registry.advance_retained_load_context(load.as_mut().unwrap(), cx)) {
                Ok(WindowConfigPackLoadStep::Ready) => { ready = true; break; }
                Ok(WindowConfigPackLoadStep::Rejected(diagnostic)) => { outcome = Err(format!("{diagnostic:?}")); break; }
                Ok(_) => {}
                Err(failure) => { outcome = Err(format!("{failure:?}")); break; }
            }
        }
    }
    if outcome.is_ok() && !ready { outcome = Err("load replay never settled".into()); }
    if outcome.is_ok() {
        observe(load.as_mut().unwrap());
        for _ in 0..200_000 {
            match caller.refreshed_turn_with_decoder(turn_grant(), &mut decoder, |cx| registry.commit_retained_load_context(load.as_mut().unwrap(), cx)) {
                Ok(WindowConfigPackLoadStep::Rejected(diagnostic)) => { outcome = Err(format!("{diagnostic:?}")); break; }
                Ok(_) => {}
                Err(failure) => { outcome = Err(format!("{failure:?}")); break; }
            }
            if matches!(load.as_ref().unwrap().phase(), WindowConfigPackLoadPhase::RetiringDisplacedStore | WindowConfigPackLoadPhase::Complete) { break; }
        }
    }
    for _ in 0..200_000 {
        if load.as_ref().is_none_or(|load| load.terminal_is_empty()) { break; }
        caller.refreshed_turn_with_decoder(turn_grant(), &mut decoder, |cx| cx.with_original_retirement(|cx| registry.close_retained_load_context(load.as_mut().unwrap(), cx).map(|_| ()))).unwrap();
    }
    assert!(load.as_ref().is_none_or(|load| load.terminal_is_empty()), "load close stalled");
    drop(load.take());
    for _ in 0..64 {
        if admission.terminal_is_empty() { break; }
        caller.refreshed_turn_with_decoder(turn_grant(), &mut decoder, |cx| cx.with_original_retirement(|cx| admission.close_step(cx))).unwrap();
    }
    assert!(admission.terminal_is_empty(), "load admission close stalled");
    close_decoder(&mut caller, &mut decoder);
    caller.retire(turn_grant());
    outcome
}

/// 💾️ Saves one camera snapshot through the actual original mounted publication on the registry's own birthing fixture caller: admit, Store batch, native Store turns to Published, acknowledge and paid close.
pub(super) async fn save_camera(registry: &mut WindowConfigOwnerRegistry, window_id: &str, camera: RetainedLoadCameraConfig) {
    use store::os_store::one_item::ArtifactStoreOneItemGrant;
    use store::os_store::one_item_publication::ArtifactStoreOneItemAdvance;
    use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, ValueError};
    let kind = RetainedLoadOwnerA::WINDOW_KIND_ID;
    drop(registry.fixture_partition_authority(kind, window_id).await.expect("materialize the camera partition"));
    let authority = registry.owners.get_mut(kind).expect("registered camera owner").capture(window_id).await.expect("capture the camera authority");
    let preparation = semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy().preparation;
    let mutation = WindowConfigMutation::of::<RetainedLoadOwnerA>(window_id, RetainedLoadCameraConfigMutation::Snapshot { config: Box::new(camera) });
    let mut publication = registry.fixture_run(|registry, cx| {
        let grant = cx.retained_grant().restricted_by(preparation);
        let (turn, work) = cx.with_original_effect(grant, |_, effect| registry.local_actor_id().0.admit_clone(effect))?.expect("the original actor clone receives its paid effect");
        cx.consume_work(work);
        let (actor, progress) = turn.result.map_err(|error| semio_framework_job::OriginalTurnFailure::from(error))?;
        cx.consume_retained(progress)?;
        let mut actor = Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(actor).map_err(|(error, _)| error)?);
        let mut mutations = vec![mutation];
        let (publication, progress) = registry.admit_begin(semio_framework_job::OperationId(41), &mut actor, &mut mutations, &authority, grant)?.expect("the camera publication is admitted");
        cx.consume_retained(progress)?;
        Ok(publication)
    }).expect("admit the camera publication");
    registry.fixture_run(|registry, cx| {
        let grant = cx.retained_grant().restricted_by(preparation);
        let ownership = registry.admit_store_batch(publication.as_mut(), grant).unwrap_or_else(|fault| panic!("camera Store batch refused: {fault:?}")).expect("the camera Store constructor is funded");
        cx.consume_retained(ownership)?;
        Ok(())
    }).expect("admit the camera Store batch");
    let mut published = false;
    for _ in 0..4_096 {
        let step = registry.fixture_run(|registry, cx| {
            let retained = cx.retained_grant();
            let body = retained.restricted_by(preparation);
            let turn_ceiling = cx.original_turn_ceiling().0;
            let mut scope = None;
            let mut advance = None;
            if !cx.with_native_receiving(&mut scope, |receiving, _| { advance = Some(registry.advance(publication.as_mut(), body.maximum_copy_bytes, ArtifactStoreOneItemGrant::from_retained(body), turn_ceiling, receiving)); Ok(()) })? { return Ok(false); }
            let advance = advance.expect("native Store step ran").expect("the camera publication advances");
            let ownership = match &advance { ArtifactStoreOneItemAdvance::PreparationProgress(_, ownership) | ArtifactStoreOneItemAdvance::Published(_, ownership) => *ownership, _ => Default::default() };
            cx.consume_receiving_retained(retained, ownership)?;
            Ok(matches!(advance, ArtifactStoreOneItemAdvance::Published(_, _)))
        }).expect("camera native Store turn");
        if step { published = true; break; }
    }
    assert!(published, "the camera publication reaches the Store");
    assert!(publication.acknowledge());
    publication.begin_close();
    for _ in 0..4_096 {
        if publication.terminal_is_empty() { break; }
        registry.fixture_run(|_, cx| cx.with_original_retirement(|cx| {
            let copy = cx.retained_grant().maximum_copy_bytes;
            let demand = publication.retirement_demands(copy)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| match publication.close_step(copy, effect) {
                RetainedWorkPoll::Complete(turn) => { let step = turn.result.unwrap_or_else(|error| panic!("camera publication close failed: {error:?}")); RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Ok::<_, ValueError>(RetainedCloneStep::Progress(step.progress())), work: turn.work }) }
                RetainedWorkPoll::Pending { work } => RetainedWorkPoll::Pending { work },
            })?;
            Ok(())
        })).expect("camera publication close turn");
    }
    assert!(publication.terminal_is_empty());
    crate::window_mutation_tests::tests::close_with(authority, || { let demand = registry.maintenance_retirements_demands(4096).unwrap(); let grant = quoted(demand, 4096); let mut wallet = semio_framework_value::AuthoringWallet::new(grant, 64); wallet.run(grant, 64, |effect| registry.maintenance_retirements_step(effect)).unwrap().unwrap().output.unwrap(); });
}

pub(super) fn load_pack(registry: &mut WindowConfigOwnerRegistry, pack: WindowConfigPack) -> Result<(), String> {
    load_pack_observing(registry, pack, |_| {})
}

/// 🧹️ Closes the registry through original retirement turns, each fitting `grant`.
pub(super) fn close_retained_load_registry_with(registry: &mut WindowConfigOwnerRegistry, grant: RetainedCloneGrant) {
    registry.fixture_close();
    let (mut caller, mut decoder) = load_caller();
    for _ in 0..65_536 {
        if registry.terminal_is_empty() { break; }
        let step = caller.refreshed_turn_with_decoder(grant, &mut decoder, |cx| cx.with_original_retirement(|cx| registry.close_step_context(cx.retained_grant(), cx).map_err(Into::into))).unwrap();
        if let Some(progress) = step.progress() { assert!(progress.fits(grant)); }
    }
    assert!(registry.terminal_is_empty(), "retained-load registry did not reach terminal emptiness");
    close_decoder(&mut caller, &mut decoder);
    caller.retire(turn_grant());
}

pub(super) fn close_retained_load_registry(registry: &mut WindowConfigOwnerRegistry) {
    close_retained_load_registry_with(registry, turn_grant());
}

fn register_retained_load_owners(registry: &mut WindowConfigOwnerRegistry) {
    registry.register::<RetainedLoadOwnerA>().expect("register retained-load A");
    registry.register::<RetainedLoadOwnerB>().expect("register retained-load B");
}

pub(super) fn copy_pack(pack: &WindowConfigPack) -> WindowConfigPack {
    let source = match &pack.source { WindowConfigPackSource::Pair(files) => WindowConfigPackSource::Pair(files.clone()), WindowConfigPackSource::Framed(bytes) => WindowConfigPackSource::Framed(bytes.clone()) };
    WindowConfigPack { window_id: pack.window_id.clone(), window_kind_id: pack.window_kind_id.clone(), source }
}

pub(super) fn pack_bytes(pack: &WindowConfigPack) -> (Vec<u8>, Vec<u8>) {
    let (state, history) = pack.source.pair().expect("a persisted pack exposes its exact pair");
    (state.to_vec(), history.to_vec())
}

fn keyed_packs(packs: &[WindowConfigPack]) -> BTreeMap<(String, String), (Vec<u8>, Vec<u8>)> {
    packs.iter().map(|pack| ((pack.window_kind_id.clone(), pack.window_id.clone()), pack_bytes(pack))).collect()
}

fn saved_camera(fixture: &serde_json::Value) -> RetainedLoadCameraConfig {
    let viewport = &fixture["savedCamera"]["viewport"];
    let eye = fixture["savedCamera"]["eye"].as_array().expect("saved camera eye");
    RetainedLoadCameraConfig {
        viewport: semio_os_kernel::Viewport2d { x: viewport["x"].as_f64().unwrap(), y: viewport["y"].as_f64().unwrap(), zoom: viewport["zoom"].as_f64().unwrap() },
        eye: [eye[0].as_f64().unwrap(), eye[1].as_f64().unwrap(), eye[2].as_f64().unwrap()],
    }
}

#[test]
fn window_config_paged_registry_opened_actor_owns_new_and_hydrated_partitions_before_publication() {
    let fixture = retained_load_fixture();
    let law = fixture["actorAuthority"].clone();
    let history_actor = law["historyActor"].as_str().unwrap().to_string();
    let opened_actor = law["openedActor"].as_str().unwrap().to_string();
    let camera = saved_camera(&fixture);
    assert_ne!(history_actor, opened_actor);
    assert_eq!(law["binding"], "before-construction");
    assert_eq!(law["ambientDefault"], "refuse");
    semio_framework_async::block_on(async move {
        let mut identity_progress = |_| true;
            let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(fixture["identityMaximumCapacityBytes"].as_u64().unwrap() as usize, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original window fixture identity authority");
        let mut source = WindowConfigOwnerRegistry::new(protocol::ActorId(history_actor.clone().into()));
        source.register::<RetainedLoadOwnerA>().unwrap();
        save_camera(&mut source, "actor-window", camera.clone()).await;
        let pack = source.packs().await.unwrap().pop().unwrap();
        let (stored_pack, history) = pack_bytes(&pack);
        assert!(!history.is_empty());
        close_retained_load_registry(&mut source);

        let mut reopened = WindowConfigOwnerRegistry::new(protocol::ActorId(opened_actor.clone().into()));
        reopened.register::<RetainedLoadOwnerA>().unwrap();
        let refused = reopened.owners.get_mut(RetainedLoadOwnerA::WINDOW_KIND_ID).unwrap().dispatch(&history_actor, WindowConfigMutation::of::<RetainedLoadOwnerA>("foreign-actor-window", RetainedLoadCameraConfigMutation::Snapshot { config: Box::new(camera.clone()) }), &mut identity).await.unwrap_err();
        assert_eq!(refused.code.0, "window-config.owned-operation");
        assert!(reopened.snapshot(RetainedLoadOwnerA::WINDOW_KIND_ID, "foreign-actor-window").is_none());
        let mut candidate_actor = None;
        load_pack_observing(&mut reopened, pack, |load| { candidate_actor = load.candidate_actor_for_test::<RetainedLoadOwnerA>(); }).expect("the hydrated partition publishes");
        let candidate_actor = candidate_actor.expect("the hydrated candidate exists before publication");
        assert_eq!(reopened.snapshot(RetainedLoadOwnerA::WINDOW_KIND_ID, "actor-window").unwrap().get::<RetainedLoadOwnerA>(), Some(&camera));
        let restored = reopened.packs().await.unwrap().pop().unwrap();
        assert_eq!(pack_bytes(&restored), (stored_pack, history));
        save_camera(&mut reopened, "fresh-actor-window", camera.clone()).await;
        close_retained_load_registry(&mut reopened);

        let mut empty = WindowConfigOwnerRegistry::new(protocol::ActorId(opened_actor.clone().into()));
        assert!(!empty.terminal_is_empty());
        let actor_grant = RetainedCloneGrant { maximum_items: law["retirementItems"].as_u64().unwrap() as usize, maximum_copy_bytes: law["retirementCopyBytes"].as_u64().unwrap() as usize, maximum_capacity_bytes: law["retirementCapacityBytes"].as_u64().unwrap() as usize, maximum_release_bytes: law["retirementReleaseBytes"].as_u64().unwrap() as usize, maximum_depth: law["retirementDepth"].as_u64().unwrap() as usize };
        close_retained_load_registry_with(&mut empty, actor_grant);
        assert_eq!(candidate_actor.0.as_str(), opened_actor.as_str());
    });
}

#[test]
fn media_window_borrow_lends_the_exact_unique_config_partition() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📥️retained-pack-load/media-window.json")).unwrap();
    semio_framework_async::block_on(async {
        let mut registry = WindowConfigOwnerRegistry::new(protocol::ActorId("media-read".into()));
        register_retained_load_owners(&mut registry);
        for row in law["partitions"].as_array().unwrap() {
            let kind = row["kind"].as_str().unwrap();
            let window = row["window"].as_str().unwrap();
            drop(registry.fixture_partition_authority(kind, window).await.unwrap());
        }
        for row in law["lookups"].as_array().unwrap() {
            let window = row["window"].as_str().unwrap();
            let media = registry.borrow_media_window(window);
            if row["ambiguous"].as_bool() == Some(true) {
                assert!(media.is_err(), "{window}");
            } else if let Some(kind) = row["kind"].as_str() {
                let exact = registry.borrow(kind, window).unwrap();
                let borrowed = media.unwrap().unwrap();
                assert_eq!((borrowed.window_id, borrowed.window_kind_id, borrowed.authority, borrowed.generation, borrowed.revision), (exact.window_id, exact.window_kind_id, exact.authority, exact.generation, exact.revision));
                assert!(std::ptr::addr_eq(borrowed.state, exact.state));
            } else {
                assert!(media.unwrap().is_none(), "{window}");
            }
        }
        close_retained_load_registry(&mut registry);
    });
}

#[test]
fn window_config_paged_registry_retained_pack_load_current_registry_identity_and_reopen_baseline() {
    let fixture = retained_load_fixture();
    assert_eq!(fixture["budgets"]["typedMutationBytes"], 4_096);
    assert_eq!(fixture["requiredScenarios"].as_array().expect("required scenarios").len(), 13);
    semio_framework_async::block_on(async {
        let mut source = WindowConfigOwnerRegistry::new(protocol::ActorId(fixture["actorAuthority"]["historyActor"].as_str().unwrap().to_owned().into()));
        register_retained_load_owners(&mut source);
        for (kind, id) in [("retained-load-a", "left"), ("retained-load-a", "right"), ("retained-load-b", "other")] {
            drop(source.fixture_partition_authority(kind, id).await.expect("materialize baseline source"));
        }
        let expected = source.packs().await.expect("source packs");
        assert_eq!(expected.len(), 3);
        let expected_bytes = keyed_packs(&expected);
        close_retained_load_registry(&mut source);

        let mut reopened = WindowConfigOwnerRegistry::new(protocol::ActorId(fixture["actorAuthority"]["openedActor"].as_str().unwrap().to_owned().into()));
        register_retained_load_owners(&mut reopened);
        for pack in &expected {
            load_pack(&mut reopened, copy_pack(pack)).expect("current exact registry load");
        }
        let restored = reopened.packs().await.expect("reopened packs");
        let (state, history) = pack_bytes(&restored[0]);
        let malformed = WindowConfigPack { window_id: "malformed-absent".into(), window_kind_id: restored[0].window_kind_id.clone(), source: WindowConfigPackSource::Pair(store::os_store::serialization::ArtifactPackFiles { pack: vec![1], spr: history, ..Default::default() }) };
        drop(state);
        let restored_bytes = keyed_packs(&restored);
        assert_eq!(restored_bytes, expected_bytes, "two same-kind and one cross-kind Pack+SPR identities survive a new registry lifetime");

        assert!(load_pack(&mut reopened, malformed).is_err(), "malformed state Pack is rejected");
        assert_eq!(keyed_packs(&reopened.packs().await.expect("packs after malformed load")), restored_bytes, "malformed load leaves existing owners unchanged and the absent target unmaterialized");
        close_retained_load_registry(&mut reopened);
    });
}

#[test]
fn window_config_paged_registry_retained_pack_load_round_trips_a_saved_camera_with_history() {
    let fixture = retained_load_fixture();
    let (kind, window_id) = (fixture["savedCamera"]["kind"].as_str().unwrap().to_owned(), fixture["savedCamera"]["windowId"].as_str().unwrap().to_owned());
    assert_eq!(kind, RetainedLoadOwnerA::WINDOW_KIND_ID);
    let camera = saved_camera(&fixture);
    assert_ne!(camera, RetainedLoadCameraConfig::default());
    semio_framework_async::block_on(async move {
        let mut identity_progress = |_| true;
            let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(fixture["identityMaximumCapacityBytes"].as_u64().unwrap() as usize, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original window fixture identity authority");
        let mut source = WindowConfigOwnerRegistry::new(protocol::ActorId("camera-actor".to_owned().into()));
        register_retained_load_owners(&mut source);
        drop(source.fixture_partition_authority(kind.as_str(), &window_id).await.expect("materialize camera partition"));
        save_camera(&mut source, &window_id, camera.clone()).await;
        assert_eq!(source.snapshot(&kind, &window_id).expect("saved camera snapshot").get::<RetainedLoadOwnerA>(), Some(&camera));
        let saved = source.packs().await.expect("saved camera packs");
        assert!(!pack_bytes(&saved[0]).1.is_empty(), "the saved camera carries its history");
        let saved_bytes = keyed_packs(&saved);
        close_retained_load_registry(&mut source);

        let mut reopened = WindowConfigOwnerRegistry::new(protocol::ActorId(fixture["actorAuthority"]["openedActor"].as_str().unwrap().to_owned().into()));
        register_retained_load_owners(&mut reopened);
        for pack in saved {
            load_pack(&mut reopened, pack).expect("saved camera load");
        }
        assert_eq!(reopened.snapshot(&kind, &window_id).expect("reopened camera snapshot").get::<RetainedLoadOwnerA>(), Some(&camera), "the reopened window reads its saved camera, not Default");
        assert_eq!(keyed_packs(&reopened.packs().await.expect("reopened camera packs")), saved_bytes, "the saved camera Pack+SPR bytes survive reopen");
        close_retained_load_registry(&mut reopened);
    });
}

#[test]
fn window_config_paged_registry_retained_pack_load_refuses_exhausted_turn_bounds_and_over_bound_packs_and_loads_the_full_pack() {
    let fixture = retained_load_fixture();
    let camera = saved_camera(&fixture);
    semio_framework_async::block_on(async move {
        let mut identity_progress = |_| true;
            let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(fixture["identityMaximumCapacityBytes"].as_u64().unwrap() as usize, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original window fixture identity authority");
        let mut source = WindowConfigOwnerRegistry::new(protocol::ActorId("camera-actor".to_owned().into()));
        register_retained_load_owners(&mut source);
        drop(source.fixture_partition_authority(RetainedLoadOwnerA::WINDOW_KIND_ID, "left").await.expect("materialize camera partition"));
        save_camera(&mut source, "left", camera).await;
        let saved = source.packs().await.expect("saved camera packs").remove(0);
        close_retained_load_registry(&mut source);

        let mut reopened = WindowConfigOwnerRegistry::new(protocol::ActorId(fixture["actorAuthority"]["openedActor"].as_str().unwrap().to_owned().into()));
        register_retained_load_owners(&mut reopened);
        let (state, history) = pack_bytes(&saved);
        let copy = |pack: &WindowConfigPack| copy_pack(pack);
        for axis in 0..5 {
            let mut denied = turn_grant();
            match axis { 0 => denied.maximum_items = 0, 1 => denied.maximum_copy_bytes = 0, 2 => denied.maximum_capacity_bytes = 0, 3 => denied.maximum_release_bytes = 0, _ => denied.maximum_depth = 0 }
            let exhausted = load_pack_granted(&mut reopened, copy(&saved), denied, |_| {}).expect_err("a load whose turn grant is denied on one axis must stall, never answer Ok");
            assert_eq!(exhausted, "load admission never settled", "denied axis {axis}");
            assert!(reopened.snapshot(RetainedLoadOwnerA::WINDOW_KIND_ID, "left").is_none(), "an exhausted load installs nothing");
        }
        let mut oversized = state;
        oversized.resize(RetainedLoadOwnerA::MAXIMUM_PUBLICATION_BYTES + 1, 0);
        let over_bound = WindowConfigPack { window_id: saved.window_id.clone(), window_kind_id: saved.window_kind_id.clone(), source: WindowConfigPackSource::Pair(store::os_store::serialization::ArtifactPackFiles { pack: oversized, spr: history, ..Default::default() }) };
        let refused = load_pack(&mut reopened, over_bound).expect_err("a Pack beyond the owner's schema bound is refused");
        assert!(refused.contains("original Window load vocabulary or Pack bound differs") && refused.contains("InvalidValue"), "the over-bound Pack is refused with the typed InvalidValue bound refusal: {refused}");
        assert!(reopened.snapshot(RetainedLoadOwnerA::WINDOW_KIND_ID, "left").is_none(), "an over-bound load installs nothing");

        load_pack(&mut reopened, saved).expect("the same Pack loads under its full derived bound");
        assert!(reopened.snapshot(RetainedLoadOwnerA::WINDOW_KIND_ID, "left").is_some());
        close_retained_load_registry(&mut reopened);
    });
}

/// 📐️ A window config state whose field is a DSL coordinate reloads its exact coordinate.
///
/// The packed-numeric wire form of a homogeneous float sequence (`TAG_PACKED_F64`) carries no
/// tuple-vs-list marker, so the retained decoder must read the tuple-ness out of the record spec's
/// shape. While it recognised only `Shape::Tuple` a `#[dsl(coord)] [f64; 3]` came back as a
/// `FieldValue::List`, `DslField::from_value` refused it and every reload of such a window answered
/// `window-config.typed-state` — per-window persistence was silently lost for every plugin with a
/// coordinate in its window state (CAD's `CadCamera::position`/`::target`, measured by ticket
/// 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP, cad-content §11).
#[test]
fn window_config_paged_registry_retained_pack_load_reloads_a_coordinate_valued_window_state() {
    let fixture = retained_load_fixture();
    assert!(fixture["requiredScenarios"].as_array().expect("required scenarios").iter().any(|scenario| scenario["id"] == "coordinate-valued-state"), "the coordinate-valued reopen scenario is declared by the fixture");
    let camera = saved_camera(&fixture);
    assert_ne!(camera.eye, RetainedLoadCameraConfig::default().eye, "the saved coordinate differs from Default, so a lost coordinate cannot pass unnoticed");
    semio_framework_async::block_on(async move {
        let mut identity_progress = |_| true;
            let mut identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(fixture["identityMaximumCapacityBytes"].as_u64().unwrap() as usize, &mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original window fixture identity authority");
        let mut source = WindowConfigOwnerRegistry::new(protocol::ActorId("coordinate-actor".to_owned().into()));
        register_retained_load_owners(&mut source);
        drop(source.fixture_partition_authority(RetainedLoadOwnerA::WINDOW_KIND_ID, "left").await.expect("materialize coordinate partition"));
        save_camera(&mut source, "left", camera.clone()).await;
        let saved = source.packs().await.expect("coordinate packs");
        let saved_bytes = keyed_packs(&saved);
        close_retained_load_registry(&mut source);

        let mut reopened = WindowConfigOwnerRegistry::new(protocol::ActorId(fixture["actorAuthority"]["openedActor"].as_str().unwrap().to_owned().into()));
        register_retained_load_owners(&mut reopened);
        for pack in saved {
            load_pack(&mut reopened, pack).expect("a window config Pack carrying a coordinate loads");
        }
        let restored = reopened.snapshot(RetainedLoadOwnerA::WINDOW_KIND_ID, "left").expect("reopened coordinate snapshot").get::<RetainedLoadOwnerA>().cloned().expect("reopened coordinate state");
        assert_eq!(restored.eye, camera.eye, "the reopened window reads its exact saved coordinate");
        assert_eq!(restored, camera, "no other field of the coordinate-bearing state drifts across the reload");
        assert_eq!(keyed_packs(&reopened.packs().await.expect("reopened coordinate packs")), saved_bytes, "the coordinate round trips byte-exactly through Pack+SPR");
        close_retained_load_registry(&mut reopened);
    });
}

