//! 🧪️ Bounded orientation preparation and mapped reuse laws.

use super::super::{Model, ModelPreparation};
use crate::problem::{Contour, PlanarPart, PlanarProblem, PlanarStock, Rotation};
use semio_s_plugin_nest_foundation::ProblemMapping;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

#[test]
fn rebuild_can_yield_and_cancel_inside_part_orientations() {
    for case in include_str!("../🧫️fixtures/orientation-yield.csv").lines().skip(1) {
        let fields: Vec<_> = case.split(',').collect();
        let stocks: usize = fields[0].parse().unwrap();
        let stride: usize = fields[1].parse().unwrap();
        let listed: bool = fields[2].parse().unwrap();
        let mirrored: bool = fields[3].parse().unwrap();
        let nonempty: usize = fields[4].parse().unwrap();
        let orientations: usize = fields[5].parse().unwrap();
        let part = PlanarPart {
            outline: Contour::rectangle(2.0, 3.0),
            material: Some("steel".into()),
            rotation: if listed { Rotation::List(vec![0.0, FRAC_PI_2, PI, 3.0 * FRAC_PI_2, TAU]) } else { Rotation::Free },
            mirrorable: mirrored,
            ..PlanarPart::default()
        };
        let mut problem = PlanarProblem {
            parts: vec![part],
            stock: (0..stocks).map(|index| {
                let mut sheet = PlanarStock::rectangle(20.0, 20.0);
                sheet.material = Some(if index % stride == 0 { "steel" } else { "wood" }.into());
                sheet
            }).collect(),
            ..PlanarProblem::default()
        };
        let prior = Arc::new(Model::new(problem.clone()).unwrap());
        problem.stock[0].material = Some("wood".into());
        let mapping = ProblemMapping { parts: vec![Some(0)], stock: (0..stocks as u32).map(Some).collect() };
        let mut cancelled = ModelPreparation::with_shared_previous(problem.clone(), Arc::clone(&prior), &mapping).unwrap();
        while cancelled.part_preparation.as_ref().is_none_or(|part| part.part.orientations_by_key.is_empty()) {
            assert!(cancelled.advance(&mut || true).unwrap().is_none());
        }
        let mut retirement = cancelled.into_retirement();
        while !retirement.advance(1).1 {}
        assert_eq!(Arc::strong_count(&prior), 1);

        let mut preparation = ModelPreparation::with_shared_previous(problem, Arc::clone(&prior), &mapping).unwrap();
        let mut yields_inside_part = 0;
        let model = loop {
            if let Some(model) = preparation.advance(&mut || true).unwrap() { break model; }
            if preparation.part_preparation.is_some() && preparation.parts.is_empty() {
                yields_inside_part += 1;
            }
        };
        let rows = &model.parts[0].orientations;
        assert!(yields_inside_part > stocks);
        assert!(rows[0].is_empty());
        assert_eq!(model.parts[0].orientations_by_key.len(), orientations);
        assert_eq!(rows.iter().filter(|row| !row.is_empty()).count(), nonempty);
        for (index, row) in rows.iter().enumerate().skip(1) {
            if index % stride != 0 { assert!(row.is_empty()); continue; }
            let previous = &prior.parts[0].orientations[index];
            assert_eq!(row.len(), orientations);
            assert!(row.iter().zip(previous).all(|(now, old)| Arc::ptr_eq(now, old)));
        }
    }
}


#[test]
fn new_orientation_mapping_yields_inside_geometry_and_long_rotation_lists() {
    use super::{Candidate, PartPreparation, COMPARISON_BATCH, EDGE_BATCH};
    use super::super::{Oriented, Part};
    use crate::shape::{Circle, Polygon};
    let fixture = include_str!("../🧫️fixtures/orientation-mapping.csv").lines().nth(1).unwrap();
    let values: Vec<usize> = fixture.split(',').map(|value| value.parse().unwrap()).collect();
    let (outer, hole, distinct, count) = (values[0], values[1], values[2], values[3]);
    let ring = |count, radius| (0..count).map(|index| {
        let angle = index as f64 * TAU / count as f64;
        [radius * angle.cos(), radius * angle.sin()]
    }).collect();
    let rings = vec![ring(outer, 40.0), ring(hole, 3.0)];
    let polygon = Polygon::new(&rings);
    let bounds = polygon.aabb();
    let mut angles: Vec<_> = (0..distinct).map(|index| index as f64 * 0.02).collect();
    angles.push(TAU);
    let source = PlanarPart { rotation: Rotation::List(angles), mirrorable: true, ..Default::default() };
    let problem = PlanarProblem { parts: vec![source], stock: vec![PlanarStock::rectangle(100.0, 100.0)], ..Default::default() };
    let base = Arc::new(Oriented { angle: 0.0, mirrored: false, polygon, bounds, poles: vec![Circle { centre: [10.0, 15.0], radius: 4.0 }] });
    let part = Part { rings: Arc::from(rings), area: 1.0, cut_length: 1.0, slack: 0.0, base, orientations: Vec::new(), orientations_by_key: Default::default() };
    let mut preparation = PartPreparation::new(part, None, None);
    let mut partial_geometry = false;
    let mut partial_comparison = false;
    let mut completed = false;
    for _ in 0..100_000 {
        if preparation.advance(&problem, 0, None) {
            completed = true;
            break;
        }
        let row = preparation.row.as_ref().and_then(|row| row.candidate.as_ref());
        match row {
            Some(Candidate::Map { polygon, .. }) if polygon.edge_count() == EDGE_BATCH => {
                partial_geometry = true;
                assert!(preparation.part.orientations.is_empty());
            }
            Some(Candidate::Compare { next, .. }) if *next == COMPARISON_BATCH => partial_comparison = true,
            _ => {}
        }
    }
    assert!(completed && partial_geometry && partial_comparison);
    let orientations = &preparation.part.orientations[0];
    assert_eq!(orientations.len(), count);
    for actual in [&orientations[0], &orientations[distinct - 1], &orientations[distinct], &orientations[count - 1]] {
        let expected = preparation.part.orient(actual.angle, actual.mirrored);
        assert_eq!(actual.polygon.from, expected.polygon.from);
        assert_eq!(actual.polygon.to, expected.polygon.to);
        assert_eq!((actual.bounds.min, actual.bounds.max), (expected.bounds.min, expected.bounds.max));
        assert_eq!(actual.poles[0].centre, expected.poles[0].centre);
        assert_eq!(actual.polygon.leaves.len(), expected.polygon.leaves.len());
        for (one, other) in actual.polygon.leaves.iter().zip(&expected.polygon.leaves) {
            assert_eq!((one.min, one.max), (other.min, other.max));
        }
    }
}
