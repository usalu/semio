use super::*;

#[test]
fn trig_matches_system_maths() {
    let mut rng = Rng::from_seed(1);
    for _ in 0..10_000 {
        let angle = (rng.next_f64() - 0.5) * 100.0;
        let (s, c) = trig::sin_cos(angle);
        assert!((s - angle.sin()).abs() < 1e-13 && (c - angle.cos()).abs() < 1e-13, "{angle}");
        let (y, x) = (rng.next_f64() - 0.5, rng.next_f64() - 0.5);
        assert!((trig::atan2(y, x) - y.atan2(x)).abs() < 1e-13, "{y} {x}");
    }
}

#[test]
fn quarter_turns_are_exact() {
    for quarter in -8i32..=8 {
        let (s, c) = trig::sin_cos(f64::from(quarter) * std::f64::consts::FRAC_PI_2);
        assert!(s == 0.0 || c == 0.0, "{quarter}");
        assert!(s.abs() == 1.0 || c.abs() == 1.0, "{quarter}");
    }
}

#[test]
fn history_stays_bounded() {
    let mut metrics = NestMetrics::default();
    for step in 0..10_000 {
        metrics.record(Improvement { work_units: step, ..Improvement::default() });
    }
    assert!(metrics.history.len() <= HISTORY_LIMIT);
    assert_eq!(metrics.history.first().map(|i| i.work_units), Some(0));
    assert_eq!(metrics.history.last().map(|i| i.work_units), Some(9999));
}
