//! 🧪️ Resumable flattening and independent analytic checkpoints.

use super::*;

fn one(kind: &str) -> Contour {
    let edge = match kind {
        "arc" => Edge::Arc { to: [2.0, 0.0], bulge: 1.0 },
        "quadratic" => Edge::Quadratic { control: [1.0, 2.0], to: [2.0, 0.0] },
        "cubic" => Edge::Cubic { first: [0.0, 2.0], second: [2.0, 2.0], to: [2.0, 0.0] },
        _ => panic!("unknown fixture"),
    };
    Contour { start: [0.0, 0.0], edges: vec![edge] }
}

fn stepped(contour: &Contour, tolerance: f64, checked: bool, budget: usize) -> Option<(Vec<Point>, bool)> {
    let mut cursor = if checked { FlattenCursor::checked(contour, tolerance) } else { FlattenCursor::display(contour, tolerance) };
    assert_eq!(cursor.advance(0), FlattenStatus::Pending);
    loop {
        let before = cursor.point_count();
        let status = cursor.advance(budget);
        assert!(cursor.point_count().abs_diff(before) <= budget);
        assert_eq!(cursor.pages().map(|page| page.len()).sum::<usize>(), cursor.point_count());
        if status != FlattenStatus::Pending { break; }
    }
    cursor.finish()
}

#[test]
fn one_credit_and_batch_agree_with_analytic_samples() {
    for row in include_str!("../🧫️fixtures/flatten.csv").lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let contour = one(fields[0]);
        let tolerance: f64 = fields[1].parse().unwrap();
        let count: usize = fields[2].parse().unwrap();
        let index: usize = fields[3].parse().unwrap();
        let expected = [fields[4].parse::<f64>().unwrap(), fields[5].parse::<f64>().unwrap()];
        let batch = super::super::flatten(&contour, tolerance);
        assert_eq!(batch.0.len(), count);
        assert!((batch.0[index][0] - expected[0]).abs() < 1e-12 && (batch.0[index][1] - expected[1]).abs() < 1e-12);
        for budget in [1, 3, 7] {
            assert_eq!(stepped(&contour, tolerance, false, budget), Some(batch.clone()));
            assert_eq!(stepped(&contour, tolerance, true, budget), super::super::flatten_checked(&contour, tolerance));
        }
    }
}

#[test]
fn mixed_edges_closure_duplicates_and_abandonment() {
    let contour = Contour { start: [0.0, 0.0], edges: vec![Edge::Line { to: [1.0, 0.0] }, Edge::Line { to: [1.0, 0.0] }, Edge::Arc { to: [3.0, 0.0], bulge: 1.0 }, Edge::Quadratic { control: [4.0, 1.0], to: [3.0, 2.0] }, Edge::Cubic { first: [2.0, 3.0], second: [1.0, 3.0], to: [0.0, 2.0] }, Edge::Line { to: [0.0, 0.0] }] };
    let expected = super::super::flatten(&contour, 0.1);
    let mut abandoned = FlattenCursor::display(&contour, 0.1);
    assert_eq!(abandoned.advance(3), FlattenStatus::Pending);
    drop(abandoned);
    assert_eq!(stepped(&contour, 0.1, false, 1), Some(expected.clone()));
    assert_eq!(expected.0.first(), Some(&contour.start));
    assert_ne!(expected.0.last(), Some(&contour.start));
    let mut implicit = contour.clone(); implicit.edges.pop();
    assert_eq!(stepped(&implicit, 0.1, false, 2), Some(super::super::flatten(&implicit, 0.1)));
}

#[test]
fn strict_budget_refuses_while_display_still_clamps() {
    let contour = Contour { start: [0.0, 0.0], edges: vec![Edge::Arc { to: [200_000_000.0, 0.0], bulge: 1.0 }] };
    let mut checked = FlattenCursor::checked(&contour, 0.1);
    assert_eq!(checked.advance(1), FlattenStatus::Refused);
    assert!(checked.finish().is_none());
    assert!(super::super::flatten_checked(&contour, 0.1).is_none());
    let display = stepped(&contour, 0.1, false, 1).unwrap();
    assert_eq!(display.0.len(), MAX_EDGE_STEPS + 1);
    assert_eq!(display, super::super::flatten(&contour, 0.1));
}

#[test]
fn exact_budget_boundary_and_incremental_closure_trimming() {
    let arc = one("arc");
    let threshold = |steps: f64| std::f64::consts::PI.powi(2) / (8.0 * steps * steps);
    let admitted = threshold(255.5);
    let refused = threshold(256.5);
    assert_eq!(stepped(&arc, admitted, true, 1).unwrap().0.len(), MAX_EDGE_STEPS + 1);
    assert!(stepped(&arc, refused, true, 1).is_none());
    assert_eq!(stepped(&arc, admitted, true, 5), super::super::flatten_checked(&arc, admitted));
    assert!(super::super::flatten_checked(&arc, refused).is_none());
    let mut contour = Contour { start: [0.0, 0.0], edges: vec![Edge::Line { to: [10.0, 0.0] }] };
    for i in 0..50 { contour.edges.push(Edge::Line { to: [if i % 2 == 0 { 0.75e-9 } else { -0.75e-9 }, 0.0] }); }
    let mut cursor = FlattenCursor::display(&contour, 0.1);
    while !cursor.trimming { assert_eq!(cursor.advance(1), FlattenStatus::Pending); }
    assert_eq!(cursor.point_count(), 52);
    for expected in (2..52).rev() { assert_eq!(cursor.advance(1), FlattenStatus::Pending); assert_eq!(cursor.point_count(), expected); }
    assert_eq!(cursor.advance(1), FlattenStatus::Complete);
    assert_eq!(cursor.finish().unwrap().0, vec![[0.0, 0.0], [10.0, 0.0]]);
}

#[test]
fn translated_shallow_arc_keeps_local_coordinate_precision() {
    let row = include_str!("../🧫️fixtures/local-arc.csv").lines().nth(1).unwrap();
    let values: Vec<f64> = row.split(',').map(|value| value.parse().unwrap()).collect();
    let contour = Contour { start: [values[0], values[1]], edges: vec![Edge::Arc { to: [values[0] + values[2], values[1]], bulge: values[3] }] };
    let (points, curved) = stepped(&contour, values[4], true, 1).unwrap();
    assert!(curved && points.len() > 2);
    let middle = points[points.len() / 2];
    assert!((middle[0] - values[5]).abs() < 1e-9 && (middle[1] - values[6]).abs() < 1e-9);
    assert_eq!(Some((points, curved)), super::super::flatten_checked(&contour, values[4]));
}
