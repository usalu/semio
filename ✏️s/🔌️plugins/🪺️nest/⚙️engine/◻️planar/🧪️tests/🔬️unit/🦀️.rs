use super::*;

fn rectangles(count: u32) -> PlanarProblem {
    let part = |w, h, quantity| PlanarPart { outline: Contour::rectangle(w, h), quantity, rotation: Rotation::Step(std::f64::consts::FRAC_PI_2), ..PlanarPart::default() };
    PlanarProblem { parts: vec![part(30.0, 20.0, count), part(12.0, 9.0, count)], stock: vec![PlanarStock { quantity: None, ..PlanarStock::rectangle(200.0, 100.0) }], rules: PlanarRules::default() }
}

fn run(nester: &mut PlanarNester) {
    while nester.step(&mut || false) != Advance::Exhausted {}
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
