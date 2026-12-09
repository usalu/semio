//! ⏱️ Re-solve orchestration laws: deterministic unit, crossing and clock-read counts of the mounted Demo solve.

use super::*;
use semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FEM_2D_SCHEMA;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
use semio_s_fem_test_support::OriginalNumericalFixture;
use std::cell::Cell;

thread_local! {
    static READS: Cell<u64> = const { Cell::new(0) };
}

fn read_clock() -> u64 {
    READS.with(|reads| { let read = reads.get(); reads.set(read + 1); read })
}

fn frozen_clock() -> Option<u64> {
    read_clock();
    Some(0)
}

fn stepping_clock() -> Option<u64> {
    Some(read_clock() * 1_000)
}

const BRIDGE_FUEL: u64 = 1_000_000;
const MAXIMUM_SOLVE_FUEL: u64 = 8_500;
const MAXIMUM_MESH_FUEL: u64 = 4_500;
const MAXIMUM_SOLVE_UNITS: usize = 5_000;
const MAXIMUM_PUBLISHES: usize = 8;
const MAXIMUM_CROSSINGS: usize = 32;
const MAXIMUM_CLOCK_READS: u64 = 64;
const MAXIMUM_MESH_CROSSINGS: usize = 24;

struct Demo {
    document: store::ArtifactStore<Fem2dSnapshot, Fem2dMutation>,
    owner: Rc<RefCell<Option<MountedState>>>,
    identity: MountedIdentity,
    app: u32,
    grant: RetainedCloneGrant,
}

async fn demo(app: u32) -> Demo {
    let demo = Fem2dSnapshotRetiring::new(default_fem2d_snapshot().expect("bundled demo loads"));
    let envelope = store::os_store::document_materialize::create_document_envelope::<Fem2dSnapshot, Fem2dMutation>(FEM_2D_SCHEMA, "resolve-orchestration", default_fem2d_snapshot().expect("demo genesis"), None, &ArtifactPackGenesisProducer);
    let mut document = store::ArtifactStore::<Fem2dSnapshot, Fem2dMutation>::new::<ArtifactPackGenesisProducer>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("demo store");
    document.install_document_store_owners_exact(store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<Fem2dSnapshot, Fem2dMutation>().unwrap()).unwrap_or_else(|(error, _)| panic!("owners refused: {error}"));
    let grant = drain_grant();
    let lifecycle = RetainedCloneGrant { maximum_items: 1, ..grant };
    let render = AppRenderOperationContext { app_instance_id: app, base_revision: semio_framework_job::RevisionId(17), generation: semio_framework_job::Generation(document.generation()), canonical_base_revision: document.content_revision(), mounted_policy: semio_plugin::MountedOwnerPolicyV1 { preparation: lifecycle, maintenance: lifecycle, close: lifecycle } };
    assert!((0..16).any(|_| prepare_test(render, &demo)), "demo snapshot admitted");
    let read = document.snapshot_read().expect("demo snapshot lease");
    let (owner, identity) = MOUNTED.with(|registry| {
        let mut registry = registry.borrow_mut();
        let app_slot = registry.app_slots.lookup(app).unwrap().index();
        let slot = registry.snapshot_owners[app_slot].unwrap().index();
        let pending = registry.pending[slot].take().unwrap();
        let owner = registry.shells[pending.shell as usize].clone();
        *owner.borrow_mut() = Some(MountedState::new(pending.identity, read, pending.admitted_items));
        registry.current[slot] = Some(CurrentSession { app_instance_id: app, shell: pending.shell, identity: pending.identity, previous_valid: None, bound: RevisionBinding::of_identity(pending.identity), fingerprint: 0, spawn: semio_plugin::SpawnAck::emitted() });
        (owner, pending.identity)
    });
    Demo { document, owner, identity, app, grant }
}

impl Demo {
    fn caller(&self, clock: fn() -> Option<u64>) -> OriginalNumericalFixture {
        OriginalNumericalFixture::with_clock(self.identity.operation(OperationId(self.identity.operation.0 ^ 0x5eed), semio_framework_job::Generation(self.identity.generation.0 + 3)), clock)
    }

    async fn retire(mut self, mut original: OriginalNumericalFixture) {
        let lifecycle = RetainedCloneGrant { maximum_items: 1, ..self.grant };
        let mut disposer = semio_plugin::bounded_document_store_disposer::<Fem2dSnapshot, Fem2dMutation>();
        for _ in 0..32_768 {
            if !terminal_is_empty(self.app) {
                let app = self.app;
                let step = original.turn(lifecycle, 128, u64::MAX, |cx| cx.with_original_retirement(|cx| close_step(app, cx, lifecycle).map_err(Into::into))).expect("close turn");
                if !matches!(step, PluginLifecycleStep::AwaitingInput { .. }) { continue; }
            }
            if disposer.terminal_is_empty(&self.document) { break; }
            let demand = disposer.retirement_demands(&self.document, lifecycle.maximum_copy_bytes).expect("store close demand");
            original.turn(lifecycle, 128, u64::MAX, |cx| Ok(semio_plugin::app::original_lifecycle_effect_step(cx, lifecycle, demand, |_, effect| {
                let step = disposer.close_step(&mut self.document, effect)?;
                Ok((step, disposer.terminal_is_empty(&self.document)))
            }).expect("store retires"))).expect("store close turn");
        }
        assert!(terminal_is_empty(self.app) && disposer.terminal_is_empty(&self.document));
        original.finish();
    }
}

struct Solve {
    crossings: usize,
    fuel: u64,
    reads: u64,
    frames: Vec<Vec<u8>>,
    previews: usize,
    by_stage: [usize; 24],
}

async fn bridge_solve(app: u32, clock: fn() -> Option<u64>) -> Solve {
    let demo = demo(app).await;
    let mut original = demo.caller(clock);
    let mut job = job_bridge_and_live_mount::MountedBoundedJob::detached(demo.owner.clone(), demo.identity);
    READS.with(|reads| reads.set(0));
    let mut solve = Solve { crossings: 0, fuel: 0, reads: 0, frames: Vec::new(), previews: 0, by_stage: [0; 24] };
    loop {
        solve.crossings += 1;
        assert!(solve.crossings < 5_000, "the demo solve must end within 5000 host crossings, stuck in {:?} after fuel {}", demo.owner.borrow().as_ref().map(|state| state.stage), solve.fuel);
        let mut spent = 0;
        if let Some(state) = demo.owner.borrow().as_ref() { solve.by_stage[state.stage as usize] += 1; }
        let mut label = "";
        let step = original.turn(demo.grant, BRIDGE_FUEL, u64::MAX, |cx| { let before = cx.fuel_remaining(); let step = job.drive(cx); spent = before - cx.fuel_remaining(); label = cx.stage(); step }).expect("bridge turn");
        let _ = label;
        solve.fuel += spent;
        match step {
            JobStep::Done(_) => break,
            JobStep::Failed(detail) => panic!("{}", String::from_utf8_lossy(&detail)),
            JobStep::Running(Some(bytes)) if bytes.len() == SESSION_PROGRESS_FRAME_BYTES && bytes[0] == SESSION_PROGRESS_FRAME_VERSION => solve.frames.push(bytes),
            JobStep::Running(Some(_)) => solve.previews += 1,
            JobStep::Running(None) => {}
        }
    }
    solve.reads = READS.with(Cell::get);
    demo.retire(original).await;
    solve
}

async fn unit_machine(app: u32, fuel: u64) -> (usize, u64, u64, usize) {
    let demo = demo(app).await;
    let mut original = demo.caller(frozen_clock);
    let (mut units, mut spent, mut mesh, mut publishes) = (0usize, 0u64, 0u64, 0usize);
    loop {
        let mut mounted = demo.owner.borrow_mut();
        let state = mounted.as_mut().expect("owner");
        let in_mesh = state.stage == MountedStage::Mesh;
        let mut used = 0;
        let step = original.turn(demo.grant, fuel, u64::MAX, |cx| { let before = cx.fuel_remaining(); let step = state.step(cx); used = before - cx.fuel_remaining(); step }).expect("turn");
        units += 1;
        spent += used;
        if in_mesh { mesh += used; }
        assert!(units < 100_000, "the demo solve must end");
        match step { JobStep::Done(_) => break, JobStep::Failed(detail) => panic!("{}", String::from_utf8_lossy(&detail)), JobStep::Running(Some(_)) => publishes += 1, JobStep::Running(None) => {} }
    }
    demo.retire(original).await;
    (units, spent, mesh, publishes)
}

/// 💤️ LAW: a Demo solve spends the same fuel whatever one turn may spend. Before, the mesh spun its whole unit stock (65 536 idle runs per step) while a payload page waited for the next turn: 8 657 313 fuel and 5.7 s native at one million fuel per turn against 24 087 at 128.
#[semio_framework_async_macros::async_test]
async fn resolve_fuel_does_not_scale_with_the_turn_budget() {
    let (units, fuel, mesh, publishes) = unit_machine(210, 1_000_000).await;
    assert!(fuel <= MAXIMUM_SOLVE_FUEL, "{fuel} fuel for one Demo solve");
    assert!(mesh <= MAXIMUM_MESH_FUEL, "{mesh} fuel in the mesh stage");
    assert!(units <= MAXIMUM_SOLVE_UNITS, "{units} session units");
    assert!(publishes <= MAXIMUM_PUBLISHES, "{publishes} published payloads");
}

/// 🔁️ LAW: at 128 fuel per turn the solve spends no more than the budget-free bound either: the fuel is the work, not the turn.
#[semio_framework_async_macros::async_test]
async fn resolve_fuel_is_the_same_at_a_small_turn_budget() {
    let (units, fuel, mesh, _) = unit_machine(211, 128).await;
    assert!(fuel <= MAXIMUM_SOLVE_FUEL && mesh <= MAXIMUM_MESH_FUEL && units <= MAXIMUM_SOLVE_UNITS, "{units} units, {fuel} fuel, {mesh} mesh fuel");
}

/// 🚦️ LAW: the job bridge hands a blocked turn back at once and reads the host clock per stride. Counted on a frozen clock, so the numbers are exact: 259 host crossings and 32 970 clock reads before, 25 crossings and 38 reads now (Graph about 120 crossings of 8 ms each, then 140 mesh crossings for three payload publications at one page write per scalar; now about 7 per publication, preview tiers kept).
#[semio_framework_async_macros::async_test]
async fn resolve_bridge_hands_back_blocked_turns_and_reads_the_clock_per_stride() {
    let solve = bridge_solve(212, frozen_clock).await;
    assert!(solve.crossings <= MAXIMUM_CROSSINGS, "{} host crossings for one Demo solve", solve.crossings);
    assert!(solve.reads <= MAXIMUM_CLOCK_READS, "{} clock reads for one Demo solve", solve.reads);
    assert!(solve.fuel <= MAXIMUM_SOLVE_FUEL, "{} fuel", solve.fuel);
    assert!(solve.by_stage[MountedStage::Mesh as usize] <= MAXIMUM_MESH_CROSSINGS, "{} crossings in the mesh stage", solve.by_stage[MountedStage::Mesh as usize]);
    assert!(solve.by_stage[MountedStage::Graph as usize] + solve.by_stage[MountedStage::PrepareGraph as usize] <= 4, "the mounted graph publishes no payload");
}

/// 📡️ LAW: a running solve reports its stage to the host, throttled to one frame per interval of wall time (one virtual millisecond per clock read here), and every frame decodes.
#[semio_framework_async_macros::async_test]
async fn resolve_reports_progress_frames_at_most_once_per_interval() {
    let solve = bridge_solve(213, stepping_clock).await;
    assert!(solve.frames.len() >= 2, "{} progress frames", solve.frames.len());
    let elapsed_us = solve.reads * 1_000;
    assert!(solve.frames.len() as u64 <= elapsed_us / SESSION_PROGRESS_INTERVAL_US + 1, "{} frames in {elapsed_us} µs", solve.frames.len());
    for frame in &solve.frames {
        assert_eq!(frame.len(), SESSION_PROGRESS_FRAME_BYTES);
        assert_eq!(frame[0], SESSION_PROGRESS_FRAME_VERSION);
        assert!(frame[1] <= MountedStage::PublishFinalVisual as u8, "stage ordinal {}", frame[1]);
    }
    let pcg = solve.frames.iter().filter(|frame| frame[1] == MountedStage::Pcg as u8).map(|frame| (u64::from_le_bytes(frame[2..10].try_into().unwrap()), u64::from_le_bytes(frame[10..18].try_into().unwrap()))).collect::<Vec<_>>();
    assert!(pcg.iter().all(|(done, total)| done <= total), "iteration never exceeds its cap: {pcg:?}");
}
