//! 🔁️ Public spatial-engine laws for replacing rules during a solve.

use super::*;

#[test]
fn retuned_budget_preserves_model_layout_and_checkpoint() {
    let fixture: Value = serde_json::from_str(include_str!("search-budget.json")).unwrap();
    for case in items(&fixture, "cases") {
        let mut problem = SpatialProblem {
            parts: vec![SpatialPart::new(SpatialShape::Box { size: [30.0; 3] }, 8)],
            containers: vec![SpatialContainer::new(ContainerShape::Box { size: [100.0, 40.0, 40.0] }, 1)],
            rules: SpatialRules::default(),
        };
        let warm = [SpatialPlacement { instance: InstanceId::new(0, 0), stock: StockId::new(0, 0),
            pose: SpatialPose { position: [15.0; 3], rotation: math::IDENTITY }, hold: Hold::Pinned }];
        let mut nester = SpatialNester::new(problem.clone(), &warm, 1).unwrap();
        nester.step(&mut || true);
        let work_limit = case["workLimit"].as_u64();
        let stall_rounds = case["stallRounds"].as_u64().unwrap() as u32;
        let witness = std::sync::Arc::as_ptr(&nester.model_source());
        let positions = nester.best().placements.clone();
        let lease = case["leasedModel"].as_bool().unwrap().then(|| nester.model_source());
        let applied = nester.retune_search_budget(work_limit, stall_rounds);
        assert_eq!(applied, case["applied"].as_bool().unwrap());
        if applied {
            problem.rules.work_limit = work_limit;
            problem.rules.stall_rounds = stall_rounds;
        }
        assert_eq!(std::sync::Arc::as_ptr(&nester.model_source()), witness);
        assert_eq!(nester.best().placements, positions);
        let mut restored = SpatialNester::restore(problem, &nester.encode()).unwrap();
        assert_eq!(restored.best().placements, positions);
        assert_eq!(restored.step(&mut || true), nester.step(&mut || true));
        drop(lease);
    }
}

#[test]
fn live_replacement_preserves_fixture_state() {
    let fixture: Value = serde_json::from_str(include_str!("live-replacement.json")).unwrap();
    let problem = SpatialProblem { parts: vec![SpatialPart::new(SpatialShape::Box { size: [4.; 3] }, fixture["quantity"].as_u64().unwrap() as u32)], containers: vec![SpatialContainer::new(ContainerShape::Box { size: [80.; 3] }, 1)], rules: SpatialRules { gravity: false, ..Default::default() } };
    let warm: Vec<_> = items(&fixture, "retained").iter().map(|value| {
        let copy = value.as_u64().unwrap() as u32;
        SpatialPlacement { instance: InstanceId::new(0, copy), stock: StockId::new(0, 0), pose: SpatialPose { position: [5. + f64::from(copy) * 8., 5., 5.], ..Default::default() }, hold: if copy == 0 { Hold::Pinned } else { Hold::Free } }
    }).collect();
    let mut nester = SpatialNester::new(problem.clone(), &warm, 73).unwrap();
    let mut edited = problem;
    edited.containers[0].shape = ContainerShape::Box { size: [90.; 3] };
    edited.rules.search_lanes = 3;
    nester.replace_problem(edited, &ProblemMapping::identity(1, 1)).unwrap();
    assert_eq!(nester.best().unplaced.iter().map(|instance| instance.copy).collect::<Vec<_>>(), items(&fixture, "unplaced").iter().map(|value| value.as_u64().unwrap() as u32).collect::<Vec<_>>());
    let digest = nester.encode().iter().fold(14695981039346656037u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(1099511628211));
    assert_eq!(digest.to_string(), fixture["fingerprint"].as_str().unwrap());
}
