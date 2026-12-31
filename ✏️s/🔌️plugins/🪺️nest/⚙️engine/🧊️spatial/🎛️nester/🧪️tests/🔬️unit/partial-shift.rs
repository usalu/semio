use super::*;

#[test]
fn partial_shift_reuses_overlap_until_the_body_moves() {
    let input = include_str!("../🧫️fixtures/partial-shift.txt");
    let counts = input.split_whitespace().map(|value| value.parse::<usize>().unwrap()).collect::<Vec<_>>();
    let problem = SpatialProblem { parts: vec![crate::SpatialPart::new(crate::SpatialShape::Box { size: [1., 1., 1.] }, 2)], containers: vec![crate::SpatialContainer::new(crate::ContainerShape::Box { size: [10., 10., 10.] }, 1)], rules: crate::SpatialRules::default() };
    let mut nester = SpatialNester::new(problem, &[], 1).unwrap();
    nester.context.boxes = false;
    let solid = nester.context.solid(0, 0).clone();
    let bodies: Vec<_> = (0..2).map(|i| Body { instance: InstanceId::new(0, i), stock: StockId::new(0, 0), rotation: crate::math::IDENTITY, position: [1. + 0.5 * f64::from(i), 1., 1.], solid: std::sync::Arc::clone(&solid) }).collect();
    let original_bodies = bodies.clone();
    nester.lanes[0].squeeze = Some(Squeeze { bodies, weights: Default::default(), ceiling: 8., moves: 0, shift: Some(crate::squeeze::Shift { index: 0, sites: vec![[4., 1., 1.]; counts[0]], best: (f64::INFINITY, f64::INFINITY, [0., 0., 0.]) }) });
    nester.cursor = (0, 0);
    nester.exhausted = false;
    nester.reducing = false;
    nester.refresh();
    let overlap = nester.metrics.overlap;
    assert!(overlap > 0.0);
    nester.metrics.overlap = -1.0;
    for _ in 0..counts[2] {
        nester.step(&mut || true);
        assert_eq!(nester.metrics.overlap, -1.0);
        assert!(nester.lanes[0].squeeze.as_ref().unwrap().shift.is_some());
    }
    nester.step(&mut || true);
    assert_eq!(nester.metrics.overlap, 0.0);
    assert!(nester.live_overlapping.is_empty());
    nester.lanes[0].squeeze = Some(Squeeze { bodies: original_bodies, weights: Default::default(), ceiling: 8., moves: 0, shift: Some(crate::squeeze::Shift { index: 0, sites: vec![[4., 1., 1.]; counts[0]], best: (f64::INFINITY, f64::INFINITY, [0., 0., 0.]) }) });
    nester.cursor = (0, 0);
    nester.reducing = false;
    nester.exhausted = false;
    nester.refresh();
    nester.metrics.overlap = -1.0;
    nester.lanes[0].pending.push(InstanceId::new(0, 0));
    nester.step(&mut || true);
    assert_ne!(nester.metrics.overlap, -1.0);
}
