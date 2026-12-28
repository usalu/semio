//! 🧪️ Shared aperture placement fixtures.

use super::place_aperture;

#[test]
fn aperture_bays_match_neutral_fixtures() {
    let wall = [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 0.0, 3.0], [0.0, 0.0, 3.0]];
    for row in include_str!("placement.csv").lines().skip(1) {
        let values: Vec<f64> = row.split(',').map(|value| value.parse().unwrap()).collect();
        let ring = place_aperture(&wall, &[], values[2], values[3], values[4], values[1] as usize, values[0] as usize);
        let expected = [[values[5], 0.0, values[7]], [values[6], 0.0, values[7]], [values[6], 0.0, values[8]], [values[5], 0.0, values[8]]];
        for (point, expected) in ring.iter().zip(expected) { for (actual, expected) in point.iter().zip(expected) { assert!((actual - expected).abs() < 1e-10); } }
        assert_eq!(place_aperture(&wall, &ring, 0.0, 0.0, 0.0, 0, 1), ring);
    }
}
