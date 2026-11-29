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
    unavailable: bool,
    eigenvalue: Option<f64>,
    pencil: Option<(usize, Vec<f64>, Vec<f64>)>,
    stages: std::collections::BTreeMap<String, usize>,
    failure: Option<String>,
}

/// ⏱️ Drives the production numerical child over `doc` for `request` under a renewed per-turn fuel (the deterministic stand-in for a host frame) until it is terminal, fails or `stop` holds, then closes it.
fn drive(doc: &Doc, request: Fem3dResultRequest, stop: impl FnMut(&Fem3dNumericalChild, usize) -> bool) -> Driven {
    drive_dumping(doc, request, false, stop)
}

/// ⏱️ [`drive`] that can also keep the dense pencil of the subspace job the moment it exists (for a third-party cross-check).
fn drive_dumping(doc: &Doc, request: Fem3dResultRequest, dump: bool, mut stop: impl FnMut(&Fem3dNumericalChild, usize) -> bool) -> Driven {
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
    let mut pencil = None;
    let mut stages = std::collections::BTreeMap::new();
    while !stop(&child, solve_turns) && !terminal && failure.is_none() && pencil.is_none() {
        if dump && pencil.is_none() { pencil = child.subspace.as_ref().map(SubspaceIterationJob::dense_pencil); if pencil.is_some() { break; } }
        solve_turns += 1;
        let mut outcome = None;
        caller.turn(TEST_GRANT, |cx| { outcome = Some(child.step(doc, &mut fields, &mut backing, freshness(19), operation, cx)); Ok(()) }).expect("original numerical turn");
        *stages.entry(format!("{:?}", child.stage)).or_insert(0) += 1;
        match outcome.expect("the numerical turn ran") { Ok(done) => terminal = done, Err(fault) => failure = Some(format!("{:?}: {fault:?}", child.stage)) }
    }
    let eigenvalue = request.buckling.or(request.mode).and_then(|index| child.subspace.as_ref().and_then(|subspace| subspace.visual_mode_scalar(index, 0))).map(|(_, eigenvalue)| eigenvalue);
    let unavailable = child.subspace.as_ref().is_some_and(|subspace| subspace.spectrum() == SubspaceSpectrum::NoPositive);
    let mut close_turns = 0usize;
    while close_turns < 20_000_000 { close_turns += 1; if close_with(&mut caller, &mut child, TEST_GRANT).0 { break; } }
    assert!(child.terminal_is_empty(), "the driven child closes to its exact terminal");
    caller.retire(bank);
    let leftover_heap = semio_framework_trace::retained_heap_bytes_on_this_thread() - base;
    Driven { terminal, solve_turns, close_turns, leftover_heap, unavailable, eigenvalue, pencil, stages, failure }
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
        assert!(driven.failure.is_none() && driven.terminal, "{name} did not settle within {DEMO_EIGEN_TURNS_MAXIMUM} turns (spent {}, stages {:?}): {:?}", driven.solve_turns, driven.stages, driven.failure);
    }
}

/// 🔀️ LAW: superseding the demo buckling solve mid-flight, in the geometric stiffness assembly and in the subspace iteration at several depths, retires every owner within a bounded number of close turns, returns the numerical stock (the original caller's retirement balances it) and leaves no retained heap behind, so the next dispatch is never refused for want of copy stock.
#[test]
fn superseding_the_demo_buckling_solve_mid_flight_returns_every_buffer() {
    for (midpoint, extra) in [("PrepareModal", 5usize), ("Ldlt", 5), ("Buckling", 40), ("Subspace", 5), ("Subspace", 300), ("Subspace", 900)] {
        let mut seen = None;
        let request = Fem3dResultRequest { buckling: Some(0), ..Default::default() };
        let superseded = drive(&demo_text(None), request, |child, turns| { let here = format!("{:?}", child.stage); if here == midpoint && seen.is_none() { seen = Some(turns); } seen.is_some_and(|first| turns >= first + extra) || turns > DEMO_EIGEN_TURNS_MAXIMUM });
        assert!(!superseded.terminal && superseded.failure.is_none() && seen.is_some(), "the demo buckling is mid-solve in {midpoint}");
        assert!(superseded.close_turns <= SUPERSEDE_CLOSE_TURNS_MAXIMUM, "closing a buckling solve superseded in {midpoint}+{extra} needs {} turns", superseded.close_turns);
        assert!(superseded.leftover_heap <= 0, "a buckling solve superseded in {midpoint}+{extra} keeps {} heap bytes", superseded.leftover_heap);
    }
}

/// 🔬️ LAW: the Demo's three lowest buckling factors (251.862, 254.405, 291.244) equal the ones `scipy.linalg.eigh` computes on the very pencil the subspace job iterates on (K rebuilt from the retained factor, B = -Kg), pinned in the language-agnostic vector `euler-columns`. With `FEM_DUMP_DEMO_PENCIL=<path>` the law writes that pencil as JSON for `🐍️scipy.py` to regenerate the pinned values.
#[test]
fn the_demo_buckling_factors_match_the_scipy_generalized_eigensolver() {
    if let Ok(path) = std::env::var("FEM_DUMP_DEMO_PENCIL") {
        let driven = drive_dumping(&demo_text(None), Fem3dResultRequest { buckling: Some(0), ..Default::default() }, true, |_, turns| turns > DEMO_EIGEN_TURNS_MAXIMUM);
        let (order, stiffness, right) = driven.pencil.expect("the subspace job exists");
        let list = |values: &[f64]| values.iter().map(|value| format!("{value:e}")).collect::<Vec<_>>().join(",");
        std::fs::write(path, format!("{{\"order\":{order},\"stiffness\":[{}],\"right\":[{}]}}", list(&stiffness), list(&right))).expect("pencil dump");
    }
    let vector: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📐️euler-columns/🔣️.json")).expect("buckling vector");
    let pinned = vector["demoBucklingFactors"].as_array().expect("the SciPy factors of the Demo are pinned");
    assert_eq!(pinned.len(), 3);
    for (index, expected) in pinned.iter().enumerate() {
        let driven = drive(&demo_text(None), Fem3dResultRequest { buckling: Some(index), ..Default::default() }, |_, turns| turns > DEMO_EIGEN_TURNS_MAXIMUM);
        let found = driven.eigenvalue.expect("a solved buckling factor");
        let expected = expected.as_f64().unwrap();
        assert!((found - expected).abs() / expected < 1e-6, "buckling factor {index}: {found} against scipy.linalg.eigh {expected}");
    }
}

/// ⏱️ LAW: a demo that carries no load at all (no self weight, an empty dead case) has a zero geometric stiffness and therefore no positive buckling factor: the child proves it from the first probe and finishes with a shapeless result within a few hundred turns, instead of enlarging its subspace to the whole space (the dense solve that never ended in the browser) or failing.
#[test]
fn a_demo_without_compression_ends_in_a_shapeless_result_within_a_turn_budget() {
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::{parse_dsl, FEM3D_EXAMPLE_TEXT};
    let load = FEM3D_EXAMPLE_TEXT.find("area id=l1").expect("the dead load case");
    let end = load + FEM3D_EXAMPLE_TEXT[load..].find(char::from(10)).expect("the end of the dead load line");
    let flag = end + FEM3D_EXAMPLE_TEXT[end..].find("true").expect("the dead load case self weight flag");
    let unloaded = format!("{}{}false{}", &FEM3D_EXAMPLE_TEXT[..load], &FEM3D_EXAMPLE_TEXT[end..flag], &FEM3D_EXAMPLE_TEXT[flag + 4..]);
    let doc = Doc::new(parse_dsl(&unloaded).expect("unloaded demo"));
    let driven = drive(&doc, Fem3dResultRequest { buckling: Some(0), ..Default::default() }, |_, turns| turns > DEMO_EIGEN_TURNS_MAXIMUM);
    assert!(driven.failure.is_none() && driven.terminal, "the unloaded demo settles: {:?}", driven.failure);
    assert!(driven.unavailable, "the unloaded demo has no buckling factor, so the result carries no shape");
    assert!(driven.solve_turns < UNLOADED_TURNS_MAXIMUM, "the unloaded demo needs {} turns", driven.solve_turns);
}

const DEMO_EIGEN_TURNS_MAXIMUM: usize = 6_000;
const UNLOADED_TURNS_MAXIMUM: usize = 1_000;
const SUPERSEDE_CLOSE_TURNS_MAXIMUM: usize = 1_000;

/// ⛽️ Fuel one interactive turn is issued, about what a release build spends in one 4 ms slice.
const EIGEN_TURN_FUEL: u64 = 100_000;
