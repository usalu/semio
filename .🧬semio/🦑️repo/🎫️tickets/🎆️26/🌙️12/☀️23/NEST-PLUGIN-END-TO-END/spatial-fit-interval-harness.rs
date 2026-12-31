const EPS: f64 = 1e-6;
type V3 = [f64; 3];
fn fit_far(min: f64, max: f64, size: f64) -> Option<f64> {
    if !min.is_finite() || !max.is_finite() || !size.is_finite() || size < 0.0 { return None; }
    let far = max - size;
    if !far.is_finite() || min - far > EPS { return None; }
    Some(far.max(min))
}

fn support_anchor(min: V3, far: [f64; 2], under: V3) -> V3 {
    [under[0].clamp(min[0], far[0]), under[1].clamp(min[1], far[1]), min[2]]
}



#[test]
fn fitting_interval_preserves_tolerance_without_reversed_clamps() {
    let min = 1078.21646781;
    let max = 1078.216467809605;
    let far = fit_far(min, max, 0.0).unwrap();
    assert_eq!(far, min);
    assert_eq!(0.0_f64.clamp(min, far), min);
    assert_eq!(fit_far(5.0, 9.0, 2.0), Some(7.0));
    assert_eq!(fit_far(5.0, 5.0, 0.0), Some(5.0));
    assert_eq!(fit_far(5.0, 5.0 - 2.0 * EPS, 0.0), None);
    assert_eq!(fit_far(5.0, f64::NAN, 1.0), None);
    assert_eq!(fit_far(5.0, 6.0, -1.0), None);
}

#[test]
fn support_anchor_clamps_against_normalized_fitting_interval() {
    let min = [1078.21646781, 5.0, 3.0];
    let far = [fit_far(min[0], 1078.216467809605, 0.0).unwrap(), fit_far(min[1], 9.0, 2.0).unwrap()];
    assert_eq!(support_anchor(min, far, [2000.0, 20.0, 0.0]), [min[0], 7.0, 3.0]);
    assert_eq!(support_anchor(min, far, [0.0, 0.0, 0.0]), min);
}
