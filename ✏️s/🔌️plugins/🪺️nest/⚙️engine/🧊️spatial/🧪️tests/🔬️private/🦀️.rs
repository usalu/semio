//! 🔬️ Spatial checks requiring the solver's private lane and judge state.
use super::*;
use serde_json::Value;

fn items<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default()
}

fn two_cubes(hold: Hold) -> (SpatialNester, SpatialProblem, Vec<SpatialPlacement>) {
    let cube = SpatialPart::new(SpatialShape::Box { size: [30.0; 3] }, 2);
    let long = SpatialContainer::new(ContainerShape::Box { size: [100.0, 40.0, 40.0] }, 1);
    let problem = SpatialProblem { parts: vec![cube], containers: vec![long], rules: SpatialRules::default() };
    let at = |copy, x, hold| SpatialPlacement { instance: InstanceId::new(0, copy), stock: StockId::new(0, 0), pose: SpatialPose { position: [x, 15.0, 15.0], rotation: math::IDENTITY }, hold };
    let warm = vec![at(0, 15.0, Hold::Free), at(1, 85.0, hold)];
    (SpatialNester::new(problem.clone(), &warm, 1).expect("valid problem"), problem, warm)
}

#[test]
fn lane_filter_matches_linear_reference_with_fixed_and_removed_copies() {
    use crate::load::Context;
    use crate::model::Model;
    use crate::rules::Body;
    use crate::search::{order, Holds, Lane};
    use semio_s_plugin_nest_foundation::Rng;
    let fixture: Value = serde_json::from_str(include_str!("../🔬️unit/lane-filter.json")).unwrap();
    let (_, mut problem, _) = two_cubes(Hold::Pinned);
    problem.parts[0].quantity = fixture["quantity"].as_u64().unwrap() as u32;
    let context = Context::new(Model::new(problem));
    let mut holds = Holds::default();
    for copy in items(&fixture, "fixed").iter().map(|value| value.as_u64().unwrap() as u32) {
        let instance = InstanceId::new(0, copy);
        holds.fixed.push(Body { instance, stock: StockId::new(0, 0), rotation: math::IDENTITY, position: [copy as f64 * 30.0, 15.0, 15.0], solid: context.model.solid(0, math::IDENTITY) });
        if copy % 2 == 0 { holds.pinned.insert(instance); }
    }
    holds.removed.extend(items(&fixture, "removed").iter().map(|value| InstanceId::new(0, value.as_u64().unwrap() as u32)));
    let instances: Vec<_> = context.model.problem.instances().collect();
    for index in 0..4 {
        let seed = 41_u64;
        let mut rng = Rng::from_seed(seed ^ (u64::from(index) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut expected: Vec<_> = instances.iter().copied().filter(|id| !holds.fixes(*id) && !holds.removed.contains(id)).collect();
        order(&context, &mut expected, index, if index == 0 { 0.0 } else { 0.4 }, &mut rng);
        let lane = Lane::unloaded(&context, &holds, index, seed, &instances);
        assert_eq!(lane.queue, expected);
        let mut copies: Vec<_> = lane.queue.iter().map(|instance| instance.copy).collect();
        copies.sort_unstable();
        assert_eq!(copies, items(&fixture, "eligible").iter().map(|value| value.as_u64().unwrap() as u32).collect::<Vec<_>>());
        assert_eq!(lane.rng.0.state(), rng.state());
    }
}


#[test]
fn pruning_fixed_conflicts_skips_judging_but_still_checks_free_copies() {
    use crate::load::Context;
    use crate::model::Model;
    use crate::nester::prune;
    use crate::rules::Body;
    use crate::search::Holds;
    use crate::verify::Judge;
    let fixture: Value = serde_json::from_str(include_str!("../🔬️unit/fixed-prune.json")).unwrap();
    let (_, mut problem, _) = two_cubes(Hold::Pinned);
    problem.parts[0].quantity = 3;
    let context = Context::new(Model::new(problem.clone()));
    let at = |copy| Body { instance: InstanceId::new(0, copy), stock: StockId::new(0, 0), rotation: math::IDENTITY, position: [15.0, 15.0, 15.0], solid: context.model.solid(0, math::IDENTITY) };
    let mut holds = Holds::default();
    holds.fixed = items(&fixture, "fixed").iter().map(|value| at(value.as_u64().unwrap() as u32)).collect();
    holds.pinned.extend(holds.fixed.iter().map(|body| body.instance));
    let mut judge = Judge::new(problem);
    let fixed = prune(&mut judge, holds.fixed.clone(), &holds, Some(1.0));
    let expected: Vec<_> = items(&fixture, "retained").iter().map(|value| InstanceId::new(0, value.as_u64().unwrap() as u32)).collect();
    assert_eq!(fixed.iter().map(|body| body.instance).collect::<Vec<_>>(), expected);
    assert_eq!(judge.cache_counts(), (0, 0));
    let mut mixed = fixed;
    mixed.extend(items(&fixture, "conflictingFree").iter().map(|value| at(value.as_u64().unwrap() as u32)));
    let pruned = prune(&mut judge, mixed, &holds, None);
    assert_eq!(pruned.iter().map(|body| body.instance).collect::<Vec<_>>(), expected);
    assert!(judge.cache_counts().0 > 0);
}


#[test]
fn warm_body_order_is_drained_incrementally() {
    let fixture: Value = serde_json::from_str(include_str!("warm-sort.json")).unwrap();
    let mut problem = SpatialProblem { parts: vec![SpatialPart::new(SpatialShape::Box { size: [10.0; 3] }, 4)], containers: vec![SpatialContainer::new(ContainerShape::Box { size: [50.0, 50.0, 150.0] }, 1)], rules: SpatialRules::default() };
    problem.rules.gravity = false;
    let warm: Vec<_> = items(&fixture, "warm").iter().map(|row| SpatialPlacement {
        instance: InstanceId::new(0, row["copy"].as_u64().unwrap() as u32), stock: StockId::new(0, 0),
        pose: SpatialPose { position: [10.0, 10.0, row["z"].as_f64().unwrap()], rotation: math::IDENTITY },
        hold: if row["pinned"].as_bool().unwrap() { Hold::Pinned } else { Hold::Free },
    }).collect();
    let mut preparation = SpatialNesterPreparation::new(problem.clone(), &warm, 1).unwrap();
    for _ in &warm { assert!(!preparation.step(&mut || true)); }
    let fixed = 1;
    assert_eq!(preparation.warm_started_count(), fixed);
    assert_eq!(preparation.warm_order().len(), fixed);
    for count in 1..=warm.len() - fixed {
        let before = preparation.progress().0;
        assert!(!preparation.step(&mut || true));
        assert_eq!(preparation.progress().0, before + 1);
        assert_eq!(preparation.warm_order().len(), fixed + count);
    }
    let expected: Vec<_> = items(&fixture, "drainOrder").iter().map(|value| InstanceId::new(0, value.as_u64().unwrap() as u32)).collect();
    assert_eq!(preparation.warm_order(), expected);
    while !preparation.step(&mut || true) {}
    assert_eq!(preparation.finish().unwrap().encode(), SpatialNester::new(problem, &warm, 1).unwrap().encode());
}

#[test]
fn live_replacement_preserves_fixture_state() {
    let fixture: Value = serde_json::from_str(include_str!("../🔬️unit/live-replacement.json")).unwrap();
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
