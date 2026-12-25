//! 🧪️ The indexed region tests against the same tests over every pair of edges.

use super::*;
use semio_s_plugin_nest_foundation::Rng;

fn everywhere(a: &Region, b: &Region, gap: f64) -> Option<ViolationKind> {
    let pairs = |test: &dyn Fn(Point, Point, Point, Point) -> bool| a.edges.iter().any(|&(p, q)| b.edges.iter().any(|&(r, s)| test(p, q, r, s)));
    let inside = |region: &Region, p: Point| region.edges.iter().filter(|(a, b)| (a[1] <= p[1]) != (b[1] <= p[1])).filter(|(a, b)| a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) > p[0]).count() % 2 == 1;
    let deep = |region: &Region, p: Point| inside(region, p) && region.edges.iter().all(|&(a, b)| distance_to_segment(p, a, b) > EPSILON);
    if a.bounds.apart(&b.bounds, gap) {
        None
    } else if pairs(&crosses) || a.probes.iter().any(|&p| deep(b, p)) || b.probes.iter().any(|&p| deep(a, p)) {
        Some(ViolationKind::Overlap)
    } else {
        (gap > 0.0 && pairs(&|a, b, c, d| distance_to_segment(a, c, d).min(distance_to_segment(b, c, d)).min(distance_to_segment(c, a, b)).min(distance_to_segment(d, a, b)) < gap - EPSILON)).then_some(ViolationKind::Spacing)
    }
}

fn star(points: usize, inner: f64, at: Point) -> Region {
    let ring = |scale: f64| -> Ring {
        (0..points * 2)
            .map(|i| {
                let (sine, cosine) = trig::sin_cos(TAU * i as f64 / (points * 2) as f64);
                let radius = if i % 2 == 0 { 40.0 } else { inner } * scale;
                [at[0] + radius * cosine, at[1] + radius * sine]
            })
            .collect()
    };
    Region::new(vec![ring(1.0), ring(0.4).into_iter().rev().collect()])
}

#[test]
fn indexed_conflicts_equal_the_check_of_every_pair() {
    let mut rng = Rng::from_seed(7);
    let mut seen = BTreeMap::new();
    for _ in 0..600 {
        let mut draw = |span: f64| (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64 * span;
        let (points, inner) = (3 + draw(30.0) as usize, 10.0 + draw(30.0));
        let still = star(points, inner, [0.0, 0.0]);
        let moved = star(3 + draw(30.0) as usize, 4.0 + draw(30.0), [draw(180.0) - 90.0, draw(180.0) - 90.0]);
        for gap in [0.0, 3.0] {
            let expected = everywhere(&still, &moved, gap);
            assert_eq!(still.conflicts(&moved, gap), expected);
            *seen.entry(expected).or_insert(0) += 1;
        }
    }
    assert!(seen.len() == 3 && seen.values().all(|count| *count > 20), "{seen:?}");
}

#[test]
fn touching_rectangles_do_not_conflict() {
    let square = |x: f64| Region::new(vec![vec![[x, 0.0], [x + 10.0, 0.0], [x + 10.0, 10.0], [x, 10.0]]]);
    assert_eq!(square(0.0).conflicts(&square(10.0), 0.0), None);
    assert_eq!(square(0.0).conflicts(&square(10.0), 1.0), Some(ViolationKind::Spacing));
    assert_eq!(square(0.0).conflicts(&square(9.0), 0.0), Some(ViolationKind::Overlap));
    assert_eq!(square(0.0).conflicts(&square(0.0), 0.0), Some(ViolationKind::Overlap));
}
