//! 🧪️ Retained part geometry follows the original ordered ring calculations.

use super::*;
use crate::{problem::{PlanarPart, PlanarRules}, shape::{flatten_checked, perimeter, signed_area, Polygon}};

fn reference(contour: &Contour, tolerance: f64, ccw: bool) -> (Vec<Point>, bool) {
    let (mut ring, curved) = flatten_checked(contour, tolerance).unwrap();
    if (signed_area(&ring) > 0.0) != ccw { ring.reverse(); }
    (ring, curved)
}

fn finish(cursor: &mut PartBasePreparation, input: &Arc<PlanarProblem>) -> PartGeometry {
    (0..100_000).find_map(|_| cursor.advance(input).unwrap()).expect("geometry finishes")
}

#[test]
fn reversed_and_excluded_holes_keep_area_length_and_index_order() {
    for case in include_str!("../🧫️fixtures/rectangular-rings.csv").lines().skip(1) {
        let v: Vec<_> = case.split(',').collect();
        let value = |index: usize| v[index].parse::<f64>().unwrap();
        let reverse = v[4].parse::<bool>().unwrap();
        let part_in_hole = v[5].parse::<bool>().unwrap();
        let (width, height, hole_width, hole_height) = (value(0), value(1), value(2), value(3));
        let mut outline = vec![[0.0, 0.0], [width, 0.0], [width, height], [0.0, height]];
        if reverse { outline.reverse(); }
        let hole = Contour::polygon(&[[1.0, 1.0], [hole_width + 1.0, 1.0], [hole_width + 1.0, hole_height + 1.0], [1.0, hole_height + 1.0]]);
        let part = PlanarPart { outline: Contour::polygon(&outline), holes: vec![hole], ..Default::default() };
        let input = Arc::new(PlanarProblem { parts: vec![part], rules: PlanarRules { part_in_hole, ..Default::default() }, ..Default::default() });
        let result = finish(&mut PartBasePreparation::new(0), &input);
        let source = &input.parts[0];
        let tolerance = input.rules.tolerance;
        let expected_rings = [reference(&source.outline, tolerance, true).0, reference(&source.holes[0], tolerance, false).0];
        assert_eq!(&*result.rings, &expected_rings);
        assert_eq!(result.area, value(6));
        assert_eq!(result.cut_length, value(7));
        assert_eq!(result.slack, 0.0);
        let expected = Polygon::new(if part_in_hole { &expected_rings[..] } else { &expected_rings[..1] });
        assert_eq!(result.base.polygon.from.len(), v[8].parse().unwrap());
        assert_eq!(result.base.polygon.from, expected.from);
        assert_eq!(result.base.polygon.to, expected.to);
    }
}

#[test]
fn large_outline_yields_in_ring_and_index_and_retires_while_borrowed() {
    let n = 257;
    let points: Vec<_> = (0..n).map(|i| {
        let angle = i as f64 * std::f64::consts::TAU / n as f64;
        [50.0 * angle.cos(), 50.0 * angle.sin()]
    }).collect();
    let part = PlanarPart { outline: Contour::polygon(&points), holes: vec![Contour::circle([0.0, 0.0], 3.0)], ..Default::default() };
    let input = Arc::new(PlanarProblem { parts: vec![part], ..Default::default() });
    let mut changed = input.parts[0].clone();
    *changed.outline.edges.last_mut().unwrap() = Edge::Line { to: [42.0, 7.0] };
    let mut comparison = super::super::PartComparison::default();
    for _ in 0..changed.outline.edges.len() { assert_eq!(comparison.advance(&input.parts[0], &changed), None); }
    assert_eq!(comparison.advance(&input.parts[0], &changed), Some(false));

    let mut cancelled = PartBasePreparation::new(0);
    for _ in 0..32 { assert!(cancelled.advance(&input).unwrap().is_none()); }
    assert!(matches!(cancelled.stage, Stage::Measure(_)));
    assert!(Arc::strong_count(&input) > 1);
    while cancelled.retire_one() {}
    assert_eq!(Arc::strong_count(&input), 1);

    let mut active = PartBasePreparation::new(0);
    while !matches!(active.stage, Stage::Polygon { .. }) { assert!(active.advance(&input).unwrap().is_none()); }
    for _ in 0..32 { assert!(active.advance(&input).unwrap().is_none()); }
    assert!(matches!(active.stage, Stage::Polygon { edge: 32, .. }));
    let result = finish(&mut active, &input);
    let source = &input.parts[0];
    let tolerance = input.rules.tolerance;
    let (outline, _) = reference(&source.outline, tolerance, true);
    let (hole, _) = reference(&source.holes[0], tolerance, false);
    assert_eq!(result.area.to_bits(), (signed_area(&outline) + signed_area(&hole)).to_bits());
    assert_eq!(result.cut_length.to_bits(), (perimeter(&outline) + perimeter(&hole)).to_bits());
    assert_eq!(result.slack, tolerance);
}

#[test]
fn part_ring_keeps_coordinate_error_before_sampling_and_checks_total_area() {
    let refusal = |outline, holes: Vec<Contour>| {
        let input = Arc::new(PlanarProblem { parts: vec![PlanarPart { outline, holes, ..Default::default() }], ..Default::default() });
        let mut cursor = PartBasePreparation::new(0);
        for _ in 0..100_000 {
            match cursor.advance(&input) {
                Err(reason) => return reason,
                Ok(None) => {}
                Ok(Some(_)) => panic!("invalid geometry assembled"),
            }
        }
        panic!("no refusal")
    };
    let arc = Edge::Arc { to: [1e8, 0.0], bulge: 1.0 };
    let bad = Edge::Line { to: [f64::NAN, 1.0] };
    assert_eq!(refusal(Contour { start: [-1e8, 0.0], edges: vec![arc, bad] }, Vec::new()), "coordinates");
    assert_eq!(refusal(Contour { start: [-1e8, 0.0], edges: vec![arc] }, Vec::new()), "curve-tolerance-budget");
    assert_eq!(refusal(Contour::rectangle(2.0, 3.0), vec![Contour::rectangle(10.0, 10.0)]), "holes-exceed-outline");
}


#[test]
fn instance_order_and_cancellation_survive_more_than_one_expansion_turn() {
    use super::super::{ModelPreparation, INSTANCE_WORK_BATCH};
    use crate::problem::PlanarStock;
    use semio_s_plugin_nest_foundation::InstanceId;
    let rows: Vec<_> = include_str!("../🧫️fixtures/instance-expansion.csv").lines().skip(1).map(|row| {
        let v: Vec<u32> = row.split(',').map(|value| value.parse().unwrap()).collect();
        (v[0], v[1], v[2])
    }).collect();
    let problem = PlanarProblem {
        parts: rows.iter().map(|&(_, quantity, _)| PlanarPart { quantity, outline: Contour::rectangle(2.0, 3.0), ..Default::default() }).collect(),
        stock: vec![PlanarStock::rectangle(100.0, 80.0)], ..Default::default()
    };
    let mut cancelled = ModelPreparation::new(problem.clone(), None).unwrap();
    while cancelled.instances.is_empty() { assert!(cancelled.advance(&mut || true).unwrap().is_none()); }
    assert_eq!(cancelled.instances.len(), INSTANCE_WORK_BATCH);
    let mut retirement = cancelled.into_retirement();
    assert_eq!(retirement.advance(1), (1, false));
    while !retirement.advance(128).1 {}

    let mut preparation = ModelPreparation::new(problem, None).unwrap();
    let ready = loop {
        if let Some(model) = preparation.advance(&mut || true).unwrap() { break model; }
    };
    let expected: Vec<_> = rows.iter().flat_map(|&(part, count, _)| (0..count).map(move |copy| InstanceId::new(part, copy))).collect();
    assert_eq!(ready.instances, expected);
    for &(part, quantity, offset) in &rows {
        if quantity > 0 { assert_eq!(ready.index_of(InstanceId::new(part, 0)), Some(offset as usize)); }
    }
}
