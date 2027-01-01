use super::*;

#[test]
fn aperture_area_preserves_skew_and_far_origin() {
    let skewed = [[8.0, 2.0, 2.2], [8.0, 1.0, 0.2], [8.0, 4.0, 0.2], [8.0, 3.0, 2.2]];
    let far = [[100_000_000.0, 0.0, 0.0], [100_000_001.0, 0.0, 0.0], [100_000_001.0, 2.0, 0.0], [100_000_000.0, 2.0, 0.0]];
    assert!((aperture_area(&skewed) - 4.0).abs() < 1e-10);
    assert!((aperture_area(&far) - 2.0).abs() < 1e-10);
    assert!((aperture_area(&[far[3], far[2], far[1], far[0]]) - 2.0).abs() < 1e-10);
    assert!((aperture_area(&far[..3]) - 1.0).abs() < 1e-10);
}

