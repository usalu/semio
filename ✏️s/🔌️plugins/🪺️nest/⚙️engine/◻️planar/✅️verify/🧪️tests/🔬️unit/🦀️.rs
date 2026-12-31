//! 🧪️ The indexed region tests against the same tests over every pair of edges.

use super::*;
use semio_s_plugin_nest_foundation::Rng;

fn everywhere(a: &Region, b: &Region, gap: f64) -> Option<ViolationKind> {
    let pairs = |test: &dyn Fn(Point, Point, Point, Point) -> bool| a.indexed_edges().iter().any(|&(p, q)| b.indexed_edges().iter().any(|&(r, s)| test(p, q, r, s)));
    let inside = |region: &Region, p: Point| region.indexed_edges().iter().filter(|(a, b)| (a[1] <= p[1]) != (b[1] <= p[1])).filter(|(a, b)| a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) > p[0]).count() % 2 == 1;
    let deep = |region: &Region, p: Point| inside(region, p) && region.indexed_edges().iter().all(|&(a, b)| distance_to_segment(p, a, b) > EPSILON);
    if a.bounds().apart(&b.bounds(), gap) {
        None
    } else if pairs(&crosses) || a.probes().iter().any(|&p| deep(b, p)) || b.probes().iter().any(|&p| deep(a, p)) {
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
fn retained_conflicts_match_unindexed_oracle() {
    let mut rng = Rng::from_seed(23);
    for _ in 0..180 {
        let draw = |rng: &mut Rng, span: f64| (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64 * span;
        let first = star(3 + (rng.next_u64() % 13) as usize, 8.0 + draw(&mut rng, 30.0), [0.0, 0.0]);
        let second = star(3 + (rng.next_u64() % 13) as usize, 8.0 + draw(&mut rng, 30.0), [draw(&mut rng, 140.0) - 70.0, draw(&mut rng, 140.0) - 70.0]);
        for gap in [0.0, 3.0] {
            let expected = everywhere(&first, &second, gap);
            for budget in [1, 3, 37] {
                let mut cursor = first.conflict_cursor(&second, gap);
                assert_eq!(cursor.advance(0), (0, AuditConflictResult::Pending));
                loop {
                    let (spent, result) = cursor.advance(budget);
                    assert!(spent <= budget);
                    match result {
                        AuditConflictResult::Pending => assert!(spent > 0),
                        AuditConflictResult::Clear => { assert_eq!(expected, None); break; }
                        AuditConflictResult::Conflict(kind) => { assert_eq!(expected, Some(kind)); break; }
                    }
                }
                let result = expected.map_or(AuditConflictResult::Clear, AuditConflictResult::Conflict);
                assert_eq!(cursor.advance(1), (0, result));
            }
        }
    }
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


#[test]
fn incremental_violation_order_matches_stable_batch_sort() {
    let mut rng = Rng::from_seed(99);
    for len in 0..=96 {
        let rows: Vec<_> = (0..len).map(|i| Violation {
            kind: if rng.next_u64() % 2 == 0 { ViolationKind::Overlap } else { ViolationKind::Group },
            instances: vec![InstanceId::new((rng.next_u64() % 5) as u32, (rng.next_u64() % 3) as u32)],
            stock: Some(StockId::new(i as u32, 0)),
        }).collect();
        let mut expected = rows.clone();
        expected.sort_by(|a, b| a.kind.cmp(&b.kind).then_with(|| a.instances.cmp(&b.instances)));
        let mut actual = rows;
        let mut ordering = AuditOrdering::new();
        while !ordering.step(&mut actual) {}
        assert_eq!(actual, expected);
    }
}

#[test]
fn guillotine_cursor_matches_recursive_check_across_budgets() {
    let mut rng = Rng::from_seed(47);
    for count in 0..=8 {
        for _ in 0..80 {
            let bounds: Vec<_> = (0..count).map(|_| {
                let x = (rng.next_u64() % 8) as f64;
                let y = (rng.next_u64() % 8) as f64;
                Bounds { low: [x, y], high: [x + 1.0 + (rng.next_u64() % 4) as f64, y + 1.0 + (rng.next_u64() % 4) as f64] }
            }).collect();
            let expected = cuttable(&bounds);
            for budget in [1, 3, 17] {
                let mut cursor = AuditGuillotineCursor::new(bounds.clone());
                assert_eq!(cursor.advance(0), (0, None));
                loop {
                    let (spent, result) = cursor.advance(budget);
                    assert!(spent <= budget);
                    if let Some(result) = result { assert_eq!(result, expected); break; }
                    assert!(spent > 0);
                }
                assert_eq!(cursor.advance(1), (0, Some(expected)));
            }
        }
    }
}

#[test]
fn sweep_cursor_preserves_pair_order_for_every_budget() {
    let rows = vec![
        Bounds { low: [0.0, 0.0], high: [10.0, 10.0] },
        Bounds { low: [9.0, 0.0], high: [19.0, 10.0] },
        Bounds { low: [50.0, 5.0], high: [60.0, 15.0] },
        Bounds { low: [10.0, 10.0], high: [20.0, 20.0] },
        Bounds { low: [10.0, 50.0], high: [20.0, 60.0] },
    ];
    for transposed in [false, true] {
        let rows: Vec<_> = rows.iter().map(|b| if transposed { Bounds { low: [b.low[1], b.low[0]], high: [b.high[1], b.high[0]] } } else { *b }).collect();
        let mut batch = Vec::new();
        sweep_candidates(&rows, 1.0, |a, b| batch.push((a, b)));
        for budget in [1, 2, 7] {
            let mut cursor = AuditSweepCursor::new(rows.clone(), 1.0);
            assert_eq!(cursor.advance(0, |_, _| panic!("zero budget visits a pair")), (0, false));
            let mut actual = Vec::new();
            loop {
                let (spent, done) = cursor.advance(budget, |a, b| actual.push((a, b)));
                assert!(spent <= budget);
                if done { break; }
                assert!(spent > 0);
            }
            assert_eq!(actual, batch);
            assert_eq!(cursor.advance(1, |_, _| panic!("completed cursor visits a pair")), (0, true));
        }
    }
    assert_eq!(AuditSweepCursor::new(Vec::new(), 0.0).advance(0, |_, _| panic!("empty cursor visits a pair")), (0, true));
}

#[test]
fn sweep_retains_every_potential_sheet_pair() {
    let source = include_str!("../🧫️fixtures/🔣️sheet-sweep.json");
    let fixture: serde_json::Value = serde_json::from_str(source).unwrap();
    let gap = fixture["gap"].as_f64().unwrap();
    let boxes: Vec<_> = fixture["bounds"].as_array().unwrap().iter().map(|row| Bounds {
        low: [row[0].as_f64().unwrap(), row[1].as_f64().unwrap()],
        high: [row[2].as_f64().unwrap(), row[3].as_f64().unwrap()],
    }).collect();
    let expected: Vec<(usize, usize)> = serde_json::from_value(fixture["pairs"].clone()).unwrap();
    let mut found = Vec::new();
    sweep_candidates(&boxes, gap, |a, b| found.push((a.min(b), a.max(b))));
    found.sort_unstable();
    assert_eq!(found, expected);

    let mut rng = Rng::from_seed(23);
    for transposed in [false, true] {
        let bounds: Vec<_> = (0..256).map(|_| {
            let at = [(rng.next_u64() % 1000) as f64, (rng.next_u64() % 50) as f64];
            let width = (rng.next_u64() % 80) as f64 + 0.1;
            let height = (rng.next_u64() % 9) as f64 + 0.1;
            if transposed {
                Bounds { low: [at[1], at[0]], high: [at[1] + height, at[0] + width] }
            } else {
                Bounds { low: at, high: [at[0] + width, at[1] + height] }
            }
        }).collect();
        for gap in [0.0, 1.0, 14.0] {
            let mut swept = BTreeSet::new();
            sweep_candidates(&bounds, gap, |a, b| {
                assert!(swept.insert((a.min(b), a.max(b))));
            });
            let expected: BTreeSet<_> = bounds.iter().enumerate().flat_map(|(a, lhs)| {
                bounds.iter().enumerate().skip(a + 1).filter_map(move |(b, rhs)| (!lhs.apart(rhs, gap)).then_some((a, b)))
            }).collect();
            assert_eq!(swept, expected);
        }
    }
}
