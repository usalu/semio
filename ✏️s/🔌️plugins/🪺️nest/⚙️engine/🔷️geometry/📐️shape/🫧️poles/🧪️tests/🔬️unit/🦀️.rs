//! 🧪️ Pole sampling agrees with direct sample order and yields inside a large contour.

use super::*;

#[test]
fn staged_poles_preserve_the_first_exact_rectangular_sample() {
    for case in include_str!("../🧫️fixtures/rectangle-poles.csv").lines().skip(1) {
        let v: Vec<f64> = case.split(',').map(|value| value.parse().unwrap()).collect();
        let polygon = Polygon::new(&[vec![[0.0, 0.0], [v[0], 0.0], [v[0], v[1]], [0.0, v[1]]]]);
        let mut cursor = PolePreparation::new(&polygon, 1);
        assert!(!cursor.advance(&polygon, 1));
        while !cursor.advance(&polygon, 73) {}
        let discs = cursor.finish().unwrap();
        assert_eq!(discs.len(), 1);
        assert_eq!((discs[0].centre, discs[0].radius), ([v[2], v[3]], v[4]));
    }
}

#[test]
fn staged_poles_preserve_order_and_yield_before_a_full_large_probe() {
    let circle = |radius, count| (0..count).map(|i| {
        let radians = i as f64 * std::f64::consts::TAU / count as f64;
        [radius * radians.cos(), radius * radians.sin()]
    }).collect();
    let polygon = Polygon::new(&[circle(80.0, 257), circle(12.0, 49)]);
    let mut cursor = PolePreparation::new(&polygon, 24);
    assert!(!cursor.advance(&polygon, 8));
    assert_eq!(cursor.index, 0);
    assert!(matches!(cursor.probe, Probe::Contain { leaf: 8, inside: _ }));
    while !cursor.advance(&polygon, 167) {}
    let actual = cursor.finish().unwrap();
    let expected = reference(&polygon, 24);
    assert_eq!(actual.len(), expected.len());
    for (a, b) in actual.iter().zip(expected) {
        assert_eq!((a.centre, a.radius.to_bits()), (b.centre, b.radius.to_bits()));
    }
}

fn reference(polygon: &Polygon, limit: usize) -> Vec<Circle> {
    let bounds = polygon.aabb();
    let cell = [bounds.width() / 40.0, bounds.height() / 40.0];
    let mut samples = Vec::new();
    for row in 0..40 {
        for column in 0..40 {
            let point = [bounds.min[0] + (column as f64 + 0.5) * cell[0], bounds.min[1] + (row as f64 + 0.5) * cell[1]];
            let inside = polygon.from.iter().zip(&polygon.to).fold(false, |inside, (a, b)| {
                let crossing = (a[1] > point[1]) != (b[1] > point[1])
                    && point[0] < a[0] + (point[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
                inside ^ crossing
            });
            if inside { samples.push(Circle { centre: point, radius: polygon.distance(point) }); }
        }
    }
    let total = samples.len();
    let mut chosen = Vec::new();
    while !samples.is_empty() && chosen.len() < limit {
        let best = samples.iter().copied().reduce(|first, second| if first.radius < second.radius { second } else { first }).unwrap();
        chosen.push(best);
        samples.retain(|sample| {
            (sample.centre[0] - best.centre[0]).powi(2) + (sample.centre[1] - best.centre[1]).powi(2) > best.radius * best.radius
        });
        if samples.len() * 50 < total { break; }
    }
    chosen
}
