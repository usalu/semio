//! 🧪️ The indexed region tests against the same tests over every pair of edges.

use super::*;
use semio_s_plugin_nest_foundation::Rng;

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

#[test]
fn shared_model_auditor_releases_ownership_after_geometry_retirement() {
    use crate::problem::PlanarStock;
    let problem = PlanarProblem {
        parts: vec![PlanarPart { outline: Contour::rectangle(2.0, 3.0), ..PlanarPart::default() }],
        stock: vec![PlanarStock::rectangle(10.0, 10.0)],
        ..PlanarProblem::default()
    };
    let model = Arc::new(Model::new(problem).unwrap());
    let mut partial = AuditorPreparation::from_model(Arc::clone(&model));
    assert_eq!(Arc::strong_count(&model), 2);
    assert_eq!(partial.advance(1).0, 1);
    let mut retirement = partial.into_retirement();
    assert_eq!(retirement.advance_geometry(0), (0, false));
    assert_eq!(Arc::strong_count(&model), 2);
    while !retirement.advance_geometry(1).1 {}
    assert_eq!(Arc::strong_count(&model), 1);

    let mut preparation = AuditorPreparation::from_model(Arc::clone(&model));
    while !preparation.advance(1).1 {}
    let mut auditor = preparation.into_auditor().ok().unwrap();
    assert_eq!(auditor.shapes.len(), 1);
    assert_eq!(auditor.sheets.len(), 1);
    let mut owned = Auditor::new(&model.problem);
    let mut outside = PlanarPlacement::default();
    outside.pose.x = 20.0;
    assert!(!owned.check(&[outside]).is_empty());
    assert_eq!(auditor.check(&[outside]), owned.check(&[outside]));
    assert_eq!(Arc::strong_count(&model), 2);
    while auditor.retire_geometry_one() {}
    assert!(auditor.geometry_retired());
    assert_eq!(Arc::strong_count(&model), 1);
}
