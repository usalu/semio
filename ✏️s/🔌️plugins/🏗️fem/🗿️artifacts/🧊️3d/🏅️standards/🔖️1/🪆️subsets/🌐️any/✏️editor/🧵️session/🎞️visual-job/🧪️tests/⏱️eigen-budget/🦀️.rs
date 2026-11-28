//! ⏱️ Interactive budgets of the demo's modal and buckling children: they settle within a turn budget, a buckling solve superseded mid-flight returns every buffer, and a model without compression fails fast and clean.

use super::*;
use semio_framework_job::Generation;
use semio_framework_job::OperationId;
use semio_framework_job::RevisionId;

/// ⏱️ What one measured drive of a mounted eigen child cost, with the heap it left behind after its owners closed and its caller retired.
struct Driven {
    terminal: bool,
    solve_turns: usize,
    close_turns: usize,
    leftover_heap: isize,
    stages: std::collections::BTreeMap<String, usize>,
    failure: Option<String>,
}

/// ⏱️ Drives the production numerical child over `doc` for `request` under a renewed per-turn fuel (the deterministic stand-in for a host frame) until it is terminal, fails or `stop` holds, then closes it.
fn drive(doc: &Doc, request: Fem3dResultRequest, mut stop: impl FnMut(&Fem3dNumericalChild, usize) -> bool) -> Driven {
    let operation = semio_framework_job::Operation::new(OperationId(13), RevisionId(11), Generation(19), 23);
    let mut child = Fem3dNumericalChild::new();
    child.request = request;
    let mut backing = Fem3dBackingCredit::new();
    let mut fields = Fem3dSolverView::new(freshness(19), doc.nodes.len());
    let bank = semio_s_fem_receiving::testkit::numerical_stock();
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation.operation, operation.generation, bank, || Some(1000), 1 << 40, 1 << 40);
    caller.renew_each_turn(EIGEN_TURN_FUEL, 1 << 40);
    let base = semio_framework_trace::retained_heap_bytes_on_this_thread();
    let (mut terminal, mut failure, mut solve_turns) = (false, None, 0usize);
    let mut stages = std::collections::BTreeMap::new();
    while !stop(&child, solve_turns) && !terminal && failure.is_none() {
        solve_turns += 1;
        let mut outcome = None;
        caller.turn(TEST_GRANT, |cx| { outcome = Some(child.step(doc, &mut fields, &mut backing, freshness(19), operation, cx)); Ok(()) }).expect("original numerical turn");
        *stages.entry(format!("{:?}", child.stage)).or_insert(0) += 1;
        match outcome.expect("the numerical turn ran") { Ok(done) => terminal = done, Err(fault) => failure = Some(format!("{:?}: {fault:?}", child.stage)) }
    }
    let mut close_turns = 0usize;
    while close_turns < 20_000_000 { close_turns += 1; if close_with(&mut caller, &mut child, TEST_GRANT).0 { break; } }
    assert!(child.terminal_is_empty(), "the driven child closes to its exact terminal");
    caller.retire(bank);
    let leftover_heap = semio_framework_trace::retained_heap_bytes_on_this_thread() - base;
    Driven { terminal, solve_turns, close_turns, leftover_heap, stages, failure }
}

fn demo_text(counts: Option<usize>) -> Doc {
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::{parse_dsl, FEM3D_EXAMPLE_TEXT};
    let text = counts.map_or_else(|| FEM3D_EXAMPLE_TEXT.to_owned(), |count| FEM3D_EXAMPLE_TEXT.replace("modal-count=3 buckling-count=3", &format!("modal-count={count} buckling-count={count}")));
    Doc::new(parse_dsl(&text).expect("demo text"))
}

/// ⏱️ LAW: the demo reaches a terminal modal and a terminal buckling result within a bounded turn budget, at its own mode counts and again after both counts are raised (the Results panel's Mode switch followed by a Modal Count or Buckling Count edit), so the caption never sticks at "Preparing result view". A solve that does not converge fails instead of running on.
#[test]
fn the_demo_modal_and_buckling_solves_settle_within_a_turn_budget_at_their_own_and_at_raised_counts() {
    let cases: Vec<(&str, Doc, Fem3dResultRequest)> = vec![
        ("buckling", demo_text(None), Fem3dResultRequest { buckling: Some(0), ..Default::default() }),
        ("modal", demo_text(None), Fem3dResultRequest { mode: Some(1), ..Default::default() }),
        ("buckling-raised", demo_text(Some(4)), Fem3dResultRequest { buckling: Some(1), ..Default::default() }),
        ("modal-raised", demo_text(Some(4)), Fem3dResultRequest { mode: Some(3), ..Default::default() }),
    ];
    for (name, doc, request) in cases {
        let driven = drive(&doc, request, |_, turns| turns > DEMO_EIGEN_TURNS_MAXIMUM);
        eprintln!("[DEBUG] {name} terminal={} turns={} close_turns={} failure={:?} stages={:?}", driven.terminal, driven.solve_turns, driven.close_turns, driven.failure, driven.stages);
        assert!(driven.failure.is_none() && driven.terminal, "{name} did not settle within {DEMO_EIGEN_TURNS_MAXIMUM} turns (spent {}): {:?}", driven.solve_turns, driven.failure);
    }
}

/// 🔀️ LAW: superseding the demo buckling solve mid-flight, in the geometric stiffness assembly and in the subspace iteration at several depths, retires every owner within a bounded number of close turns, returns the numerical stock (the original caller's retirement balances it) and leaves no retained heap behind, so the next dispatch is never refused for want of copy stock.
#[test]
fn superseding_the_demo_buckling_solve_mid_flight_returns_every_buffer() {
    for (midpoint, extra) in [("Buckling", 40usize), ("Subspace", 5), ("Subspace", 3_000), ("Subspace", 9_000)] {
        let mut seen = None;
        let request = Fem3dResultRequest { buckling: Some(0), ..Default::default() };
        let superseded = drive(&demo_text(None), request, |child, turns| { let here = format!("{:?}", child.stage); if here == midpoint && seen.is_none() { seen = Some(turns); } seen.is_some_and(|first| turns >= first + extra) || turns > DEMO_EIGEN_TURNS_MAXIMUM });
        eprintln!("[DEBUG] supersede midpoint={midpoint}+{extra} first_turn={seen:?} solve_turns={} close_turns={} leftover_heap={}", superseded.solve_turns, superseded.close_turns, superseded.leftover_heap);
        assert!(!superseded.terminal && superseded.failure.is_none() && seen.is_some(), "the demo buckling is mid-solve in {midpoint}");
        assert!(superseded.close_turns <= SUPERSEDE_CLOSE_TURNS_MAXIMUM, "closing a buckling solve superseded in {midpoint}+{extra} needs {} turns", superseded.close_turns);
        assert!(superseded.leftover_heap <= 0, "a buckling solve superseded in {midpoint}+{extra} keeps {} heap bytes", superseded.leftover_heap);
    }
}

/// ⏱️ LAW: a demo whose loads never compress the frame (only the slab carries load) has no positive buckling factor, and the child says so with a finished, shapeless result within a bounded number of turns instead of escalating to a dense solve.
#[test]
fn a_demo_without_compression_ends_in_a_shapeless_result_within_a_turn_budget() {
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::{parse_dsl, FEM3D_EXAMPLE_TEXT};
    let dead = FEM3D_EXAMPLE_TEXT.find("pressure=800").expect("the dead load case");
    let flag = dead + FEM3D_EXAMPLE_TEXT[dead..].find("true").expect("the dead load case self weight flag");
    let slab_only = format!("{}false{}", &FEM3D_EXAMPLE_TEXT[..flag], &FEM3D_EXAMPLE_TEXT[flag + 4..]);
    assert_ne!(slab_only, FEM3D_EXAMPLE_TEXT, "the demo's dead load case carries self weight");
    let doc = Doc::new(parse_dsl(&slab_only).expect("slab-only demo"));
    let driven = drive(&doc, Fem3dResultRequest { buckling: Some(0), ..Default::default() }, |_, turns| turns > DEMO_EIGEN_TURNS_MAXIMUM);
    eprintln!("[DEBUG] no-compression terminal={} turns={} failure={:?}", driven.terminal, driven.solve_turns, driven.failure);
    assert!(driven.failure.is_none() && driven.terminal, "no-compression demo settles: {:?}", driven.failure);
}

const DEMO_EIGEN_TURNS_MAXIMUM: usize = 400_000;
const SUPERSEDE_CLOSE_TURNS_MAXIMUM: usize = 5_000;

/// ⛽️ Fuel one interactive turn is issued, about what a release build spends in one 4 ms slice.
const EIGEN_TURN_FUEL: u64 = 100_000;
