//! 🧪️ Quarter-turn ordering and cache isolation.

use super::*;

#[test]
fn quarter_turns_match_the_independent_order_and_do_not_share_mutation() {
    let expected: Vec<i8> = include_str!("🔣️.json").split(|c: char| !c.is_ascii_digit() && c != '-').filter(|s| !s.is_empty()).map(|s| s.parse().unwrap()).collect();
    let rotations = rotations(&OrientationPolicy::Quarter);
    let actual: Vec<i8> = rotations.iter().flat_map(|&q| -> [i8; 9] {
        let m = matrix(q);
        std::array::from_fn(|i| m[i / 3][i % 3] as i8)
    }).collect();
    assert_eq!(actual, expected);
    let mut changed = rotations.clone();
    changed.clear();
    assert_eq!(super::rotations(&OrientationPolicy::Quarter), rotations);
    assert_eq!(&super::rotations(&OrientationPolicy::Free)[..rotations.len()], &rotations);
}

#[test]
fn retained_model_preparation_yields_and_reuses_geometry() {
    use crate::problem::{SpatialContainer, SpatialPart, SpatialRules};
    let problem = SpatialProblem {
        parts: vec![SpatialPart::new(SpatialShape::Box { size: [2., 3., 4.] }, 1), SpatialPart::new(SpatialShape::Box { size: [4., 5., 6.] }, 1)],
        containers: vec![SpatialContainer::new(ContainerShape::Box { size: [20., 30., 40.] }, 1)],
        rules: SpatialRules::default(),
    };
    let old = Arc::new(Model::new(problem.clone()));
    let solid = Arc::clone(old.orientations[0][0].solid(&problem.parts[0].shape));
    let mut setup = ModelPreparation::new(problem.clone(), Some(Arc::clone(&old)));
    assert_eq!(setup.progress(), (0, 3));
    assert!(!setup.advance(0));
    assert!(!setup.advance(1));
    assert_eq!(setup.progress(), (1, 3));
    assert!(setup.advance(2));
    assert_eq!(setup.progress(), (3, 3));
    let model = setup.finish().unwrap();
    assert!(Arc::ptr_eq(&solid, model.orientations[0][0].compiled().unwrap()));
    assert_eq!(model.bins[0].volume, 24000.);
    let incomplete = ModelPreparation::new(problem, Some(Arc::clone(&old)));
    assert!(incomplete.finish().is_none());
}

#[test]
fn retarget_instances_are_enumerated_one_credit_at_a_time() {
    use crate::problem::{SpatialContainer, SpatialPart, SpatialRules};
    let counts: Vec<u32> = include_str!("instance-preparation.json").split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).map(|s| s.parse().unwrap()).collect();
    let problem = SpatialProblem { parts: counts.into_iter().map(|quantity| SpatialPart::new(SpatialShape::Box { size: [2., 3., 4.] }, quantity)).collect(), containers: vec![SpatialContainer::new(ContainerShape::Box { size: [20.; 3] }, 1)], rules: SpatialRules::default() };
    let expected: Vec<_> = problem.instances().collect();
    let old = Arc::new(Model::new(problem.clone()));
    let weak = Arc::downgrade(&old);
    let mut cancelled = RetargetModelPreparation::new(problem.clone(), Some(Arc::clone(&old)));
    assert!(!cancelled.advance(1));
    drop(old);
    assert!(weak.upgrade().is_some());
    drop(cancelled);
    assert!(weak.upgrade().is_none());
    let mut work = RetargetModelPreparation::new(problem, None::<&Model>);
    assert!(!work.advance(0));
    let mut previous = 0;
    loop {
        let done = work.advance(1);
        let (progress, total) = work.progress();
        assert!(progress >= previous && progress <= previous + 1 && progress <= total);
        previous = progress;
        if done { assert_eq!(progress, total); break; }
    }
    let (_, actual) = work.finish().unwrap();
    assert_eq!(actual, expected);
}

#[test]
fn mesh_volume_is_computed_once_for_all_orientations() {
    use crate::problem::{SpatialContainer, SpatialPart, SpatialRules};
    let vertices = vec![[0., 0., 0.], [2., 0., 0.], [0., 3., 0.], [0., 0., 4.]];
    let triangles = vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
    let problem = SpatialProblem { parts: vec![SpatialPart::new(SpatialShape::Mesh { vertices, triangles }, 1)], containers: vec![SpatialContainer::new(ContainerShape::Box { size: [20.; 3] }, 1)], rules: SpatialRules::default() };
    ENCLOSED_CALLS.with(|count| count.set(0));
    let model = Model::new(problem.clone());
    assert_eq!(model.orientations[0].len(), 24);
    assert!(model.orientations[0].iter().all(|orientation| orientation.volume == 4.0));
    assert_eq!(ENCLOSED_CALLS.with(std::cell::Cell::get), 1);
    let _ = Model::reusing(problem.clone(), Some(&model));
    assert_eq!(ENCLOSED_CALLS.with(std::cell::Cell::get), 1);
    let mut empty = problem;
    empty.parts[0].orientations = OrientationPolicy::List(Vec::new());
    ENCLOSED_CALLS.with(|count| count.set(0));
    assert!(Model::new(empty).orientations[0].is_empty());
    assert_eq!(ENCLOSED_CALLS.with(std::cell::Cell::get), 0);
}
