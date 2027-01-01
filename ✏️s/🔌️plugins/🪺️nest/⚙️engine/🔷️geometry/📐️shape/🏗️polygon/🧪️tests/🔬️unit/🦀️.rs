//! 🧪️ Ring hierarchy preparation regressions.

use super::*;

fn fixture() -> Vec<Vec<Point>> {
    let mut rings = Vec::new();
    for line in include_str!("../🧫️fixtures/rings.csv").lines().skip(1) {
        let fields: Vec<_> = line.split(',').collect();
        let ring: usize = fields[0].parse().unwrap();
        while rings.len() <= ring { rings.push(Vec::new()); }
        if fields[1] != "-1" { rings[ring].push([fields[2].parse().unwrap(), fields[3].parse().unwrap()]); }
    }
    rings
}

fn reference(rings: &[Vec<Point>]) -> Polygon {
    let mut p = Polygon::default();
    for ring in rings {
        for i in 0..ring.len() { p.from.push(ring[i]); p.to.push(ring[(i + 1) % ring.len()]); }
    }
    let mut all = Aabb::EMPTY;
    for start in (0..p.from.len()).step_by(LEAF) {
        let mut leaf = Aabb::EMPTY;
        for i in start..(start + LEAF).min(p.from.len()) { leaf.add(p.from[i]); leaf.add(p.to[i]); }
        all.add(leaf.min); all.add(leaf.max); p.leaves.push(leaf);
    }
    if !p.from.is_empty() { p.bounds = Some(all); }
    p
}

fn equal(a: &Polygon, b: &Polygon) {
    assert_eq!(a.from, b.from); assert_eq!(a.to, b.to);
    assert_eq!(a.leaves, b.leaves); assert_eq!(a.bounds, b.bounds);
}

#[test]
fn stepped_hierarchy_matches_reference_and_batch() {
    let rings = fixture();
    let expected = reference(&rings);
    assert_eq!(expected.from.len(), 10);
    assert_eq!(expected.leaves, vec![Aabb { min: [0., -1.], max: [20., 3.] }, Aabb { min: [-4., -2.], max: [-2., -2.] }]);
    equal(&Polygon::new(&rings), &expected);
    for budget in [1, 2, 7, 9] {
        let mut cursor = PolygonPreparation::new(&rings);
        assert!(!cursor.advance(0));
        loop {
            let before = cursor.edge_count();
            let done = cursor.advance(budget);
            assert!(cursor.edge_count() - before <= budget);
            if done { break; }
        }
        equal(&cursor.finish().unwrap(), &expected);
    }
    let mut cancelled = PolygonPreparation::new(&rings);
    assert!(!cancelled.advance(3));
    assert!(cancelled.finish().is_none());
    equal(&Polygon::new(&rings), &expected);
}

#[test]
fn empty_and_singleton_rings_keep_existing_semantics() {
    for rings in [vec![], vec![vec![], vec![]], vec![vec![], vec![[2., 3.]], vec![]]] {
        let expected = reference(&rings);
        let mut cursor = PolygonPreparation::new(&rings);
        while !cursor.advance(1) {}
        equal(&cursor.finish().unwrap(), &expected);
        equal(&Polygon::new(&rings), &expected);
    }
}

#[test]
fn indexed_ring_preparation_matches_borrowed_rings() {
    let rings = fixture();
    for ring in rings.iter().chain(std::iter::once(&Vec::new())) {
        for reverse in [false, true] {
            let points: Vec<_> = if reverse { ring.iter().rev().copied().collect() } else { ring.clone() };
            let expected = Polygon::new(std::slice::from_ref(&points));
            for budget in [1, 2, 7, 16] {
                let mut cursor = RingPolygonPreparation::new(points.len());
                assert!(!cursor.advance(0, |i| points[i]));
                loop {
                    let before = cursor.edge_count();
                    let done = cursor.advance(budget, |i| points[i]);
                    assert!(cursor.edge_count() - before <= budget);
                    if done { break; }
                }
                equal(&cursor.finish().unwrap(), &expected);
            }
        }
    }
    assert!(RingPolygonPreparation::new(1).finish().is_none());
}
