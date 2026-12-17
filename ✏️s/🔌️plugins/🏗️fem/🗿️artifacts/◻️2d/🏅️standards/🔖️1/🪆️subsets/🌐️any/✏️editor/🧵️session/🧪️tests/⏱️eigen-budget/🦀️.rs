//! ⏱️ Eigen settle laws: the bundled Demo's modal and buckling solves settle within measured session-unit budgets, equal the cold engine, and close in bounded turns when superseded midway.

use super::*;
use semio_s_fem_app_surface::ResultMode;
use super::resolve_orchestration::{demo, frozen_clock, Demo};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot;
use semio_s_artifact_fem_2d_engine::fem2d_engine::modal_buckling::{fem2d_buckling, fem2d_modal};
use std::time::Instant;

const TURN_FUEL: u64 = 100_000;
/// ⛽️ Fuel of one turn when a solve must still be running after a few turns, as the other session laws use.
const CANCEL_FUEL: u64 = 128;
const TURNS_CAP: usize = 2_000_000;

/// ⏱️ Native wall time a driven solve may take before it counts as stalled.
const WALL_CAP: std::time::Duration = std::time::Duration::from_secs(90);

/// 🧮️ What one stage of the mounted solve cost: its session units, fuel and native wall time.
#[derive(Clone, Copy, Debug)]
pub(super) struct StageCost {
    pub(super) stage: MountedStage,
    pub(super) turns: usize,
    pub(super) fuel: u64,
    pub(super) micros: u128,
}

/// 🧾️ What a driven Demo eigen solve left behind.
pub(super) struct Settled {
    pub(super) stages: Vec<StageCost>,
    pub(super) turns: usize,
    pub(super) eigenvalue: Option<f64>,
    pub(super) eigenvalues: Vec<f64>,
    pub(super) outcome: semio_s_fem_analyses::EigenOutcome,
    pub(super) close_turns: usize,
    pub(super) stalled: bool,
}

impl Settled {
    pub(super) fn cost(&self, stage: MountedStage) -> StageCost {
        self.stages.iter().copied().find(|cost| cost.stage == stage).unwrap_or(StageCost { stage, turns: 0, fuel: 0, micros: 0 })
    }

    pub(super) fn report(&self, label: &str) {
        let total = self.stages.iter().map(|cost| cost.micros).sum::<u128>() as f64 / 1_000.0;
        println!("[WS41] {label}: {} turns, {total:.0} ms, close {} turns{}", self.turns, self.close_turns, if self.stalled { ", STALLED at the wall cap" } else { "" });
        for cost in &self.stages { println!("[WS41]   {:?}: {} turns, {} fuel, {:.1} ms", cost.stage, cost.turns, cost.fuel, cost.micros as f64 / 1_000.0); }
    }
}

/// 🎻️ Drives the Demo to the end of a `family` solve of the pair `mode_index`, or until `cancel_after` turns of the block solve ran, then closes every owner; returns the cost per stage.
pub(super) async fn drive(app: u32, family: ResultMode, mode_index: usize, fuel: u64, cancel_after: Option<usize>) -> Settled {
    let demo: Demo = demo(app).await;
    let law = fixture();
    let source = (family == ResultMode::Buckling).then(|| semio_s_fem_analyses_model::ResultSourceIdentity { kind: "loadCase", id: law["demoStatic"]["id"].as_str().unwrap() });
    let resolved = job_bridge_and_live_mount::resolved_source(&Fem2dSnapshotRetiring::new(default_fem2d_snapshot().expect("bundled demo loads")), source).expect("admitted source");
    {
        let mut mounted = demo.owner.borrow_mut();
        let state = mounted.as_mut().expect("owner");
        (state.family, state.mode_index, state.source) = (family, mode_index, resolved);
    }
    let mut original = demo.caller(frozen_clock);
    let mut settled = Settled { stages: Vec::new(), turns: 0, eigenvalue: None, eigenvalues: Vec::new(), outcome: semio_s_fem_analyses::EigenOutcome::Solved, close_turns: 0, stalled: false };
    let begun = Instant::now();
    let mut eigen_turns = 0;
    for _ in 0..TURNS_CAP {
        let mut mounted = demo.owner.borrow_mut();
        let state = mounted.as_mut().expect("owner");
        let stage = state.stage;
        if cancel_after.is_some_and(|after| eigen_turns >= after) { break; }
        if begun.elapsed() > WALL_CAP { settled.stalled = true; break; }
        let (mut used, started) = (0, Instant::now());
        let step = original.turn(demo.grant, fuel, u64::MAX, |cx| { let before = cx.fuel_remaining(); let step = state.step(cx); used = before - cx.fuel_remaining(); step }).expect("turn");
        let micros = started.elapsed().as_micros();
        settled.turns += 1;
        if state.eigen.as_ref().is_some_and(MountedEigen::solving) { eigen_turns += 1; }
        match settled.stages.iter_mut().find(|cost| cost.stage == stage) {
            Some(cost) => { cost.turns += 1; cost.fuel += used; cost.micros += micros; }
            None => settled.stages.push(StageCost { stage, turns: 1, fuel: used, micros }),
        }
        match step {
            JobStep::Done(_) => break,
            JobStep::Failed(detail) => panic!("{}", String::from_utf8_lossy(&detail)),
            _ => {}
        }
    }
    {
        let mounted = demo.owner.borrow();
        let state = mounted.as_ref().expect("owner");
        settled.eigenvalue = state.eigenvalue;
        settled.outcome = state.eigen_outcome;
        settled.eigenvalues = state.eigen.as_ref().map_or_else(Vec::new, |eigen| eigen.eigenvalues());
        assert!(cancel_after.is_some() || settled.stalled || state.stage == MountedStage::Complete, "the solve stopped in {:?}", state.stage);
    }
    if settled.stalled { return settled; }
    settled.close_turns = demo.retire(original).await;
    settled
}

/// 🎵️ Session units of the Demo modal block solve (1 502 measured, 1.5 times) and the fuel they pay (92 856 measured, 1.5 times).
const DEMO_MODAL_EIGEN_UNITS_MAXIMUM: usize = 2_250;
const DEMO_MODAL_EIGEN_FUEL_MAXIMUM: u64 = 140_000;
/// 🌀️ The same for the Demo buckling block solve (1 137 units, 84 355 fuel measured).
const DEMO_BUCKLING_EIGEN_UNITS_MAXIMUM: usize = 1_700;
const DEMO_BUCKLING_EIGEN_FUEL_MAXIMUM: u64 = 127_000;
/// 🛑️ Close units of a solve cancelled midway at 128 fuel per turn (5 083 modal and 5 196 buckling measured, 1.5 times).
const SUPERSEDE_CLOSE_TURNS_MAXIMUM: usize = 7_800;

/// 🎵️ LAW: the Demo modal solve settles within its measured unit budget, and its lowest eigenvalue equals the cold engine's.
#[semio_framework_async_macros::async_test]
async fn the_demo_modal_solve_settles_within_a_unit_budget_and_equals_the_cold_engine() {
    let settled = drive(410, ResultMode::Modal, 0, TURN_FUEL, None).await;
    settled.report("demo modal");
    assert!(!settled.stalled, "stalled");
    assert_eq!(settled.outcome, semio_s_fem_analyses::EigenOutcome::Solved);
    let eigen = settled.cost(MountedStage::Eigen);
    assert!(eigen.turns <= DEMO_MODAL_EIGEN_UNITS_MAXIMUM && eigen.fuel <= DEMO_MODAL_EIGEN_FUEL_MAXIMUM, "{} units, {} fuel", eigen.turns, eigen.fuel);
    let cold = fem2d_modal(&Fem2dSnapshotRetiring::new(default_fem2d_snapshot().expect("bundled demo loads"))).expect("cold modal").frequencies_hz[0];
    let mounted = settled.eigenvalue.expect("mounted eigenvalue").sqrt() / std::f64::consts::TAU;
    assert!((mounted / cold - 1.0).abs() < 1e-6, "mounted {mounted} Hz against cold {cold} Hz");
}

/// 🌀️ LAW: the Demo buckling solve settles within its measured unit budget, and its lowest load factor equals the cold engine's.
#[semio_framework_async_macros::async_test]
async fn the_demo_buckling_solve_settles_within_a_unit_budget_and_equals_the_cold_engine() {
    let settled = drive(411, ResultMode::Buckling, 0, TURN_FUEL, None).await;
    settled.report("demo buckling");
    assert!(!settled.stalled, "stalled");
    assert_eq!(settled.outcome, semio_s_fem_analyses::EigenOutcome::Solved);
    let eigen = settled.cost(MountedStage::Eigen);
    assert!(eigen.turns <= DEMO_BUCKLING_EIGEN_UNITS_MAXIMUM && eigen.fuel <= DEMO_BUCKLING_EIGEN_FUEL_MAXIMUM, "{} units, {} fuel", eigen.turns, eigen.fuel);
    let cold = fem2d_buckling(&Fem2dSnapshotRetiring::new(default_fem2d_snapshot().expect("bundled demo loads")), fixture()["demoStatic"]["id"].as_str().unwrap()).expect("cold buckling").factors[0];
    let mounted = settled.eigenvalue.expect("mounted factor");
    assert!((mounted / cold - 1.0).abs() < 1e-6, "mounted {mounted} against cold {cold}");
}

/// 🛑️ LAW: a modal solve cancelled midway through its block solve closes within a measured number of turns.
#[semio_framework_async_macros::async_test]
async fn a_demo_modal_solve_cancelled_midway_closes_in_a_bounded_number_of_turns() {
    let settled = drive(412, ResultMode::Modal, 0, CANCEL_FUEL, Some(3)).await;
    settled.report("demo modal cancelled");
    assert!(settled.eigenvalue.is_none(), "the cancel landed inside the block solve");
    assert!(settled.close_turns <= SUPERSEDE_CLOSE_TURNS_MAXIMUM, "{} close turns", settled.close_turns);
}

/// 🛑️ LAW: a buckling solve cancelled midway through its block solve closes within a measured number of turns.
#[semio_framework_async_macros::async_test]
async fn a_demo_buckling_solve_cancelled_midway_closes_in_a_bounded_number_of_turns() {
    let settled = drive(413, ResultMode::Buckling, 0, CANCEL_FUEL, Some(3)).await;
    settled.report("demo buckling cancelled");
    assert!(settled.eigenvalue.is_none(), "the cancel landed inside the block solve");
    assert!(settled.close_turns <= SUPERSEDE_CLOSE_TURNS_MAXIMUM, "{} close turns", settled.close_turns);
}
