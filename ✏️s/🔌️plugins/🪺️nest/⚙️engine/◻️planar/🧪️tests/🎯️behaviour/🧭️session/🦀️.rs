//! 🧭️ Public planar solver lifecycle, auditing and inventory laws.

use semio_s_plugin_nest_planar::*;

fn rectangles(count: u32) -> PlanarProblem {
    let part = |w, h, quantity| PlanarPart { outline: Contour::rectangle(w, h), quantity, rotation: Rotation::Step(std::f64::consts::FRAC_PI_2), ..PlanarPart::default() };
    PlanarProblem { parts: vec![part(30.0, 20.0, count), part(12.0, 9.0, count)], stock: vec![PlanarStock { quantity: None, ..PlanarStock::rectangle(200.0, 100.0) }], rules: PlanarRules::default() }
}

fn run(nester: &mut PlanarNester) {
    while nester.step(&mut || false) != Advance::Exhausted {}
}

#[test]
fn model_preparation_yields_and_reuses_mapped_geometry() {
    let problem = rectangles(2);
    let previous = compiled::Model::new(problem.clone()).unwrap();
    let mapping = ProblemMapping::identity(2, 1);
    let mut preparation = compiled::ModelPreparation::new(problem.clone(), Some((&previous, &mapping))).unwrap();
    for _ in 0..3 {
        assert!(preparation.advance(&mut || true).unwrap().is_none());
    }
    let model = preparation.advance(&mut || true).unwrap().unwrap();
    assert!(preparation.advance(&mut || true).unwrap().is_none());
    assert!(std::sync::Arc::ptr_eq(&model.stock[0], &previous.stock[0]));
    assert!(std::sync::Arc::ptr_eq(&model.parts[0].base, &previous.parts[0].base));
    assert!(std::sync::Arc::ptr_eq(&model.parts[0].orientations[0][0], &previous.parts[0].orientations[0][0]));
    assert_eq!(model.instances, previous.instances);
    assert_eq!(model.parts.iter().map(|p| p.area).collect::<Vec<_>>(), vec![600.0, 108.0]);
}

#[test]
fn retained_preparation_yields_before_solver_and_matches_batch() {
    let problem = rectangles(2);
    let batch = PlanarNester::new(problem.clone(), &[], 23).unwrap();
    let mut preparation = PlanarNester::prepare(problem, std::iter::empty(), 23).unwrap();
    for _ in 0..4 {
        assert!(preparation.advance(&mut || true).unwrap().is_none());
    }
    let mut quanta = 0;
    let retained = loop { quanta += 1; if let Some(retained) = preparation.advance(&mut || true).unwrap() { break retained; } };
    assert!(quanta > 4);
    assert_eq!(retained.best(), batch.best());
    assert_eq!(retained.encode(), batch.encode());
    assert!(preparation.advance(&mut || true).unwrap().is_none());
}

#[test]
fn retirement_drains_worlds_with_a_bounded_budget() {
    let problem = rectangles(2);
    let mut solver = PlanarNester::new(problem.clone(), &[], 23).unwrap();
    for _ in 0..8 { solver.step(&mut || true); }
    let mut retirement = solver.into_world_retirement();
    assert_eq!(retirement.advance(0), (0, false));
    let mut units = 0;
    loop {
        let (spent, done) = retirement.advance(3);
        assert!(spent <= 3);
        units += spent;
        if done { break; }
        assert!(spent > 0);
    }
    assert!(units >= 4);
    assert_eq!(retirement.advance(3), (0, true));

    let mut preparation = PlanarNester::prepare(problem, std::iter::empty(), 23).unwrap();
    for _ in 0..4 { assert!(preparation.advance(&mut || true).unwrap().is_none()); }
    assert!(preparation.advance(&mut || true).unwrap().is_none());
    let mut retirement = preparation.into_world_retirement();
    assert_eq!(retirement.advance(0), (0, false));
    while !retirement.advance(2).1 {}
    assert_eq!(retirement.advance(1), (0, true));
}

#[test]
fn retirement_drains_partial_model_and_preserves_shared_geometry() {
    let problem = rectangles(2);
    let previous = compiled::Model::new(problem.clone()).unwrap();
    let mapping = ProblemMapping::identity(2, 1);
    let stock_refs = std::sync::Arc::strong_count(&previous.stock[0]);
    let orientation_refs = std::sync::Arc::strong_count(&previous.parts[0].orientations[0][0]);
    let mut preparation = compiled::ModelPreparation::new(problem.clone(), Some((&previous, &mapping))).unwrap();
    for _ in 0..2 { assert!(preparation.advance(&mut || true).unwrap().is_none()); }
    assert!(std::sync::Arc::strong_count(&previous.stock[0]) > stock_refs);
    assert!(std::sync::Arc::strong_count(&previous.parts[0].orientations[0][0]) > orientation_refs);
    let mut retirement = preparation.into_retirement();
    assert_eq!(retirement.advance(0), (0, false));
    loop {
        let (spent, done) = retirement.advance(2);
        assert!(spent <= 2);
        if done { break; }
        assert!(spent > 0);
    }
    assert_eq!(retirement.advance(2), (0, true));
    assert_eq!(std::sync::Arc::strong_count(&previous.stock[0]), stock_refs);
    assert_eq!(std::sync::Arc::strong_count(&previous.parts[0].orientations[0][0]), orientation_refs);
    assert_eq!(previous.parts[0].area, 600.0);

    let mut unfinished = PlanarNester::prepare(problem, std::iter::empty(), 23).unwrap();
    assert!(unfinished.advance(&mut || true).unwrap().is_none());
    let mut retirement = unfinished.into_world_retirement();
    assert_eq!(retirement.advance(1), (0, true));
    assert_eq!(retirement.advance_partial_model(0), (0, false));
    while !retirement.advance_partial_model(2).1 {}
    assert_eq!(retirement.advance_partial_model(1), (0, true));
}

#[test]
fn strip_search_shortens_the_constructive_layout() {
    let mut problem = rectangles(12);
    problem.stock = vec![PlanarStock::rectangle(2000.0, 100.0)];
    problem.rules.objective = Objective::MinimiseExtent;
    problem.rules.work_limit = Some(200_000);
    let mut nester = PlanarNester::new(problem.clone(), &[], 3).expect("valid problem");
    while nester.metrics().placed < 24 {
        nester.step(&mut || true);
    }
    let constructed = nester.metrics().used_length;
    run(&mut nester);
    assert!(nester.metrics().used_length <= constructed);
    assert_eq!(verify(&problem, &nester.best().placements), Vec::new());
}

#[test]
fn constructive_layout_is_valid_and_complete() {
    let mut problem = rectangles(20);
    problem.rules.work_limit = Some(50_000);
    let mut nester = PlanarNester::new(problem.clone(), &[], 1).expect("valid problem");
    run(&mut nester);
    assert_eq!(nester.best().placements.len(), 40);
    assert_eq!(verify(&problem, &nester.best().placements), Vec::new());
}

#[test]
fn guillotine_layouts_are_separable() {
    let mut problem = rectangles(15);
    problem.rules.guillotine = true;
    problem.rules.kerf = 2.0;
    problem.rules.work_limit = Some(5_000);
    let mut nester = PlanarNester::new(problem.clone(), &[], 5).expect("valid problem");
    run(&mut nester);
    assert_eq!(nester.best().placements.len(), 30);
    assert_eq!(verify(&problem, &nester.best().placements), Vec::new());
}

#[test]
fn restore_continues_identically() {
    let mut problem = rectangles(10);
    problem.rules.work_limit = Some(40_000);
    let mut first = PlanarNester::new(problem.clone(), &[], 7).expect("valid problem");
    for _ in 0..60 {
        first.step(&mut || true);
    }
    let mut second = PlanarNester::restore(problem, &first.encode()).expect("checkpoint");
    second.set_threads(1);
    run(&mut first);
    run(&mut second);
    assert_eq!(first.best(), second.best());
    assert_eq!(first.encode(), second.encode());
}

#[test]
fn drag_keeps_the_held_part_and_stays_valid() {
    let mut problem = rectangles(10);
    problem.rules.work_limit = Some(60_000);
    let mut nester = PlanarNester::new(problem.clone(), &[], 9).expect("valid problem");
    for _ in 0..100 {
        nester.step(&mut || true);
    }
    let instance = InstanceId::new(0, 0);
    let stock = StockId::new(0, 0);
    let pose = PlanarPose { x: 100.0, y: 50.0, angle: 0.0, mirrored: false };
    nester.amend(Amendment::Drop { instance, stock, pose, pin: true }).expect("known instance");
    run(&mut nester);
    let held = nester.best().placements.iter().find(|p| p.instance == instance).copied().expect("placed");
    assert_eq!((held.pose, held.hold), (pose, Hold::Pinned));
    assert_eq!(verify(&problem, &nester.best().placements), Vec::new());
    assert_eq!(nester.best().placements.len(), 20);
}

#[test]
fn replacing_the_problem_keeps_what_still_fits() {
    let mut problem = rectangles(10);
    problem.rules.work_limit = Some(20_000);
    let mut nester = PlanarNester::new(problem.clone(), &[], 11).expect("valid problem");
    run(&mut nester);
    let held = nester.best().placements[3];
    nester.amend(Amendment::Pin(held.instance)).expect("known instance");
    let mut changed = problem.clone();
    changed.parts[0].quantity = 12;
    changed.rules.spacing = 1.0;
    changed.rules.work_limit = Some(60_000);
    nester.replace_problem(changed.clone(), ProblemMapping::identity(2, 1)).expect("valid problem");
    assert!(nester.best().placements.iter().any(|p| p.instance == held.instance && p.pose == held.pose && p.hold == Hold::Pinned));
    run(&mut nester);
    assert_eq!(nester.best().placements.len(), 22);
    assert_eq!(verify(&changed, &nester.best().placements), Vec::new());
}

#[test]
fn a_broken_collision_predicate_is_caught_and_never_published() {
    let problem = rectangles(10);
    let build = || {
        let mut nester = PlanarNester::new(problem.clone(), &[], 13).expect("valid problem");
        nester.set_threads(1);
        while nester.metrics().placed + (nester.live().unplaced.len() as u32) < 20 || nester.metrics().work_units < 20 {
            nester.step(&mut || true);
        }
        nester
    };
    assert_eq!(build().audit_rejections(), 0);
    collision::sabotage::WIDENING.set(4.0);
    let broken = build();
    collision::sabotage::WIDENING.set(0.0);
    assert!(broken.audit_rejections() > 0);
    assert_eq!(verify(&problem, &broken.best().placements), Vec::new());
}

#[test]
fn verify_sees_overlaps_of_any_kind() {
    let problem = rectangles(2);
    let at = |copy, x, y| PlanarPlacement { instance: InstanceId::new(0, copy), stock: StockId::new(0, 0), pose: PlanarPose { x, y, angle: 0.0, mirrored: false }, hold: Hold::Free };
    let kinds = |layout: &[PlanarPlacement]| verify(&problem, layout).into_iter().map(|v| v.kind).collect::<Vec<_>>();
    assert_eq!(kinds(&[at(0, 0.0, 0.0), at(1, 30.0, 0.0)]), Vec::new());
    assert_eq!(kinds(&[at(0, 0.0, 0.0), at(1, 0.0, 0.0)]), vec![ViolationKind::Overlap]);
    assert_eq!(kinds(&[at(0, 0.0, 0.0), at(1, 29.999, 0.0)]), vec![ViolationKind::Overlap]);
    assert_eq!(kinds(&[at(0, 180.0, 0.0)]), vec![ViolationKind::OutsideStock]);
}

#[test]
fn retained_audit_prepares_rows_before_pair_checks() {
    let problem = rectangles(2);
    let auditor = std::sync::Arc::new(Auditor::new(&problem));
    let row = |copy, x| PlanarPlacement { instance: InstanceId::new(0, copy), stock: StockId::new(0, 0), pose: PlanarPose { x, ..Default::default() }, hold: Hold::Free };
    let rows = [row(0, 0.0), row(1, 10.0), row(0, 50.0), row(4, 0.0)];
    let expected = auditor.check(&rows);
    let owner = std::sync::Arc::downgrade(&auditor);
    let mut retained = auditor.prepare_owned_check(rows.into_iter());
    assert_eq!(retained.advance(0), (0, false));
    retained = match retained.into_prepared() { Err(retained) => retained, Ok(_) => panic!("unfinished audit") };
    loop {
        let before = retained.processed();
        let (spent, done) = retained.advance(1);
        assert!(spent <= 1);
        assert!(retained.processed() - before <= spent);
        if done { break; }
        assert!(spent > 0);
    }
    assert_eq!(retained.processed(), rows.len());
    assert!(retained.violations().iter().any(|v| v.kind == ViolationKind::Duplicate));
    assert!(retained.violations().iter().any(|v| v.kind == ViolationKind::UnknownInstance));
    let mut pairs = retained.into_prepared().ok().unwrap().into_pairs();
    assert_eq!(pairs.advance(0), (0, false));
    pairs = match pairs.into_violations() { Err(pairs) => pairs, Ok(_) => panic!("unfinished pairs") };
    loop {
        let (spent, done) = pairs.advance(2);
        assert!(spent <= 2);
        if done { break; }
        assert!(spent > 0);
    }
    assert_eq!(pairs.advance(1), (0, true));
    assert_eq!(pairs.into_violations().ok().unwrap(), expected);
    assert!(owner.upgrade().is_none());
}

#[test]
fn reservations_republish_planar_candidates_as_one_edit() {
    let mut problem = rectangles(2);
    problem.rules.work_limit = Some(50_000);
    let mut nester = PlanarNester::new(problem.clone(), &[], 3).unwrap();
    nester.set_threads(1);
    for _ in 0..128 {
        if nester.best().placements.len() == 4 { break; }
        nester.step(&mut || true);
    }
    assert_eq!(nester.best().placements.len(), 4);
    let reserved = [InstanceId::new(0, 0), InstanceId::new(1, 0)];
    let ghost = InstanceId::new(99, 0);
    assert_eq!(nester.amend_exclusions(&[reserved[0], ghost], &[]), Err(NestRefusal::UnknownInstance(ghost)));
    assert_eq!(nester.best().placements.len(), 4);

    nester.amend_exclusions(&reserved, &reserved[..1]).unwrap();
    assert_eq!(nester.available_unplaced(), 0);
    assert!(reserved.iter().all(|id| nester.best().unplaced.contains(id)));
    assert!(nester.live().placements.iter().all(|row| !reserved.contains(&row.instance)));
    assert_eq!(nester.best().placements.len(), 2);

    let held = PlanarPose { x: 100.0, y: 50.0, ..Default::default() };
    nester.amend(Amendment::Drag { instance: reserved[0], stock: StockId::new(0, 0), pose: held }).unwrap();
    assert!(nester.live().placements.iter().any(|row| row.instance == reserved[0] && row.pose == held));
    nester.amend_exclusions(&reserved, &[]).unwrap();
    assert!(nester.live().placements.iter().all(|row| !reserved.contains(&row.instance)));

    nester.amend_exclusions(&[], &reserved).unwrap();
    for _ in 0..256 {
        if nester.best().placements.len() == 4 { break; }
        nester.step(&mut || true);
    }
    assert_eq!(nester.best().placements.len(), 4);
    assert!(verify(&problem, &nester.best().placements).is_empty());
}
