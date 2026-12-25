//! 🎯️ Every rule and result of the planar engine that must visibly change something.

use semio_s_plugin_nest_planar::*;

fn polygon(points: &[Point], quantity: u32) -> PlanarPart {
    PlanarPart { outline: Contour::polygon(points), quantity, rotation: Rotation::Step(std::f64::consts::FRAC_PI_2), ..PlanarPart::default() }
}

fn rectangle(width: f64, height: f64, quantity: u32) -> PlanarPart {
    polygon(&[[0.0, 0.0], [width, 0.0], [width, height], [0.0, height]], quantity)
}

fn problem(parts: Vec<PlanarPart>, stock: Vec<PlanarStock>, objective: Objective, work: u64) -> PlanarProblem {
    PlanarProblem { parts, stock, rules: PlanarRules { objective, work_limit: Some(work), ..PlanarRules::default() } }
}

fn irregular(work: u64) -> PlanarProblem {
    let parts = vec![
        polygon(&[[0.0, 0.0], [37.0, 0.0], [0.0, 23.0]], 8),
        polygon(&[[0.0, 0.0], [31.0, 0.0], [31.0, 11.0], [12.0, 11.0], [12.0, 29.0], [0.0, 29.0]], 6),
        polygon(&[[8.0, 0.0], [25.0, 4.0], [21.0, 19.0], [0.0, 14.0]], 6),
        rectangle(17.0, 13.0, 4),
    ];
    problem(parts, vec![PlanarStock::rectangle(2000.0, 90.0)], Objective::MinimiseExtent, work)
}

fn solve(problem: &PlanarProblem, seed: u64) -> PlanarNester {
    let mut nester = PlanarNester::new(problem.clone(), &[], seed).expect("valid problem");
    while nester.step(&mut || false) != Advance::Exhausted {}
    assert_eq!(verify(problem, &nester.best().placements), Vec::new());
    assert_eq!(nester.audit_rejections(), 0);
    nester
}

fn constructed_length(problem: &PlanarProblem) -> f64 {
    let mut nester = PlanarNester::new(problem.clone(), &[], 1).expect("valid problem");
    while !nester.live().unplaced.is_empty() {
        nester.step(&mut || true);
    }
    nester.metrics().used_length
}

#[test]
fn search_beats_construction_on_the_strip() {
    let problem = irregular(600_000);
    let constructed = constructed_length(&problem);
    let improved = solve(&problem, 1).metrics().used_length;
    println!("constructed {constructed} improved {improved}");
    assert!(improved < constructed * 0.96, "constructed {constructed}, improved {improved}");
}

#[test]
fn work_limit_stops_the_run_and_metrics_describe_it() {
    let problem = irregular(20_000);
    let mut nester = PlanarNester::new(problem.clone(), &[], 1).expect("valid problem");
    let (mut saw_overlap, mut phases) = (false, Vec::new());
    while nester.step(&mut || true) != Advance::Exhausted {
        let metrics = nester.metrics();
        if metrics.overlap > 0.0 {
            saw_overlap = true;
            assert!(!nester.live().overlapping.is_empty());
        }
        if phases.last() != Some(&metrics.phase) {
            phases.push(metrics.phase);
        }
    }
    let metrics = nester.metrics();
    assert!(metrics.work_units >= 20_000 && metrics.work_units < 40_000, "{}", metrics.work_units);
    assert!(saw_overlap, "the live view never showed an overlap");
    assert_eq!(metrics.phase, NestPhase::Done);
    assert_eq!(phases.first(), Some(&NestPhase::Constructing));
    assert_eq!((metrics.placed, metrics.unplaced), (24, 0));
    let area: f64 = 8.0 * 425.5 + 6.0 * (31.0 * 11.0 + 12.0 * 18.0) + 4.0 * 221.0 + 6.0 * 320.0;
    assert!((metrics.utilization - area / (metrics.used_length * 90.0)).abs() < 0.02, "{}", metrics.utilization);
    assert!(metrics.history.windows(2).all(|w| w[0].work_units <= w[1].work_units) && !metrics.history.is_empty());
    assert_eq!(nester.live().placements.len(), 24);
}

#[test]
fn seed_changes_the_layout_and_repeats_it() {
    let problem = irregular(100_000);
    let layouts: Vec<_> = [1, 1, 2, 3].into_iter().map(|seed| solve(&problem, seed).best().clone()).collect();
    assert_eq!(layouts[0], layouts[1]);
    assert!(layouts[0] != layouts[2] || layouts[0] != layouts[3]);
}

#[test]
fn start_corner_decides_where_the_layout_grows() {
    for (corner, left, bottom) in [(Corner::BottomLeft, true, true), (Corner::BottomRight, false, true), (Corner::TopLeft, true, false), (Corner::TopRight, false, false)] {
        let mut problem = problem(vec![rectangle(20.0, 10.0, 1)], vec![PlanarStock::rectangle(100.0, 80.0)], Objective::MinimiseCount, 100);
        problem.rules.corner = corner;
        let pose = solve(&problem, 1).best().placements[0].pose;
        assert_eq!((pose.x < 50.0, pose.y < 40.0), (left, bottom), "{corner:?} {pose:?}");
    }
}

#[test]
fn priority_wins_the_scarce_space_and_value_picks_the_richest() {
    let mut cheap = rectangle(60.0, 60.0, 1);
    cheap.value = 1.0;
    let mut urgent = rectangle(50.0, 50.0, 1);
    urgent.priority = 5;
    urgent.value = 10.0;
    for objective in [Objective::MinimiseCount, Objective::MaximiseValue] {
        let problem = problem(vec![cheap.clone(), urgent.clone()], vec![PlanarStock::rectangle(64.0, 64.0)], objective, 2_000);
        let best = solve(&problem, 1).best().clone();
        assert_eq!(best.unplaced, vec![InstanceId::new(0, 0)], "{objective:?}");
    }
}

#[test]
fn remnants_and_cheaper_sheets_are_used_first() {
    let mut offcut = PlanarStock::rectangle(60.0, 60.0);
    offcut.remnant = true;
    let problem_remnant = problem(vec![rectangle(20.0, 20.0, 1)], vec![PlanarStock::rectangle(100.0, 100.0), offcut], Objective::MinimiseCount, 100);
    assert_eq!(solve(&problem_remnant, 1).best().placements[0].stock.stock, 1);
    let mut dear = PlanarStock::rectangle(100.0, 100.0);
    dear.cost = 9.0;
    let problem_cost = problem(vec![rectangle(20.0, 20.0, 1)], vec![dear, PlanarStock::rectangle(100.0, 100.0)], Objective::MinimiseCost, 100);
    assert_eq!(solve(&problem_cost, 1).best().placements[0].stock.stock, 1);
}

#[test]
fn sheet_count_objective_uses_as_few_sheets_as_the_area_allows() {
    let problem = problem(vec![rectangle(50.0, 50.0, 8), rectangle(25.0, 25.0, 8)], vec![PlanarStock { quantity: None, ..PlanarStock::rectangle(100.0, 100.0) }], Objective::MinimiseCount, 50_000);
    assert_eq!(solve(&problem, 1).metrics().used_stock, 3);
}

#[test]
fn nearest_valid_snaps_close_keeps_fitting_poses_and_refuses_a_full_sheet() {
    let problem = problem(vec![rectangle(40.0, 40.0, 2)], vec![PlanarStock::rectangle(100.0, 40.0)], Objective::MinimiseCount, 100);
    let at = |copy, x| PlanarPlacement { instance: InstanceId::new(0, copy), stock: StockId::new(0, 0), pose: PlanarPose { x, y: 0.0, angle: 0.0, mirrored: false }, hold: Hold::Free };
    let layout = [at(0, 0.0)];
    assert_eq!(nearest_valid(&problem, &layout, at(1, 55.0)), Some(at(1, 55.0).pose));
    let snapped = nearest_valid(&problem, &layout, at(1, 30.0)).expect("room to the right");
    assert!(snapped.x >= 40.0 && snapped.x < 41.0 && snapped.y.abs() < 0.5, "{snapped:?}");
    assert_eq!(verify(&problem, &[at(0, 0.0), PlanarPlacement { pose: snapped, ..at(1, 0.0) }]), Vec::new());
    assert_eq!(nearest_valid(&problem, &[at(0, 30.0)], at(1, 30.0)), None);
}

#[test]
fn remnants_are_free_and_holes_are_cut_before_their_host() {
    let mut frame = rectangle(60.0, 60.0, 1);
    frame.rotation = Rotation::Fixed;
    frame.holes = vec![Contour::polygon(&[[10.0, 10.0], [50.0, 10.0], [50.0, 50.0], [10.0, 50.0]])];
    for corner in [Corner::BottomLeft, Corner::TopRight] {
        let mut problem = problem(vec![frame.clone(), rectangle(30.0, 30.0, 1)], vec![PlanarStock::rectangle(200.0, 100.0)], Objective::MinimiseCount, 2_000);
        problem.rules.corner = corner;
        let nester = solve(&problem, 1);
        let plan = nester.cut_plan();
        assert_eq!(plan.order, vec![InstanceId::new(1, 0), InstanceId::new(0, 0)], "{:?}", nester.best());
        assert_eq!(plan.pierces, 3);
        assert!((plan.length - (240.0 + 160.0 + 120.0)).abs() < 1e-6);
        let remnants = nester.remnants(10.0);
        assert!(remnants.iter().map(Remnant::area).sum::<f64>() > 100.0 * 100.0, "{remnants:?}");
        for (index, remnant) in remnants.iter().enumerate() {
            let mut probe = problem.clone();
            let mut block = rectangle(remnant.max[0] - remnant.min[0], remnant.max[1] - remnant.min[1], 1);
            block.rotation = Rotation::Fixed;
            probe.parts.push(block);
            let mut layout = nester.best().placements.clone();
            layout.push(PlanarPlacement { instance: InstanceId::new(2, 0), stock: remnant.stock, pose: PlanarPose { x: remnant.min[0], y: remnant.min[1], angle: 0.0, mirrored: false }, hold: Hold::Free });
            assert_eq!(verify(&probe, &layout), Vec::new(), "remnant {index} {remnant:?}");
        }
    }
}

#[test]
fn refusals_name_the_reason_and_the_culprit() {
    let base = || problem(vec![rectangle(10.0, 10.0, 1)], vec![PlanarStock::rectangle(100.0, 100.0)], Objective::MinimiseCount, 100);
    let refusal = |p: PlanarProblem| PlanarNester::new(p, &[], 0).err();
    let mut p = base();
    p.parts.clear();
    assert_eq!(refusal(p), Some(NestRefusal::EmptyProblem));
    let mut p = base();
    p.parts.push(polygon(&[[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]], 1));
    assert_eq!(refusal(p), Some(NestRefusal::InvalidPart { part: 1, reason: "degenerate-contour" }));
    let mut p = base();
    p.rules.spacing = -1.0;
    assert_eq!(refusal(p), Some(NestRefusal::InvalidRules { reason: "spacing-kerf-tolerance" }));
    let mut p = base();
    p.rules.guillotine = true;
    p.stock.push(PlanarStock { outline: Contour::polygon(&[[0.0, 0.0], [100.0, 0.0], [0.0, 100.0]]), ..PlanarStock::default() });
    assert_eq!(refusal(p), Some(NestRefusal::InvalidStock { stock: 1, reason: "guillotine-needs-rectangle" }));
    let mut nester = PlanarNester::new(base(), &[], 0).expect("valid problem");
    let ghost = InstanceId::new(7, 0);
    assert_eq!(nester.amend(Amendment::Pin(ghost)), Err(NestRefusal::UnknownInstance(ghost)));
    let pose = PlanarPose::default();
    assert_eq!(nester.amend(Amendment::Drag { instance: InstanceId::new(0, 0), stock: StockId::new(0, 5), pose }), Err(NestRefusal::UnknownStock(StockId::new(0, 5))));
}

#[test]
fn a_tiny_problem_exhausts_quickly_and_a_replaced_problem_reports_construction() {
    let mut problem = problem(vec![rectangle(10.0, 10.0, 3)], vec![PlanarStock::rectangle(100.0, 100.0)], Objective::MinimiseCount, 0);
    problem.rules.work_limit = None;
    let started = std::time::Instant::now();
    let mut nester = solve(&problem, 1);
    assert!(started.elapsed().as_secs() < 30 && nester.metrics().work_units < 2_000_000, "{:?} {}", started.elapsed(), nester.metrics().work_units);
    problem.parts[0].quantity = 5;
    nester.replace_problem(problem, ProblemMapping::identity(1, 1)).expect("valid problem");
    assert_eq!(nester.metrics().phase, NestPhase::Constructing);
}
