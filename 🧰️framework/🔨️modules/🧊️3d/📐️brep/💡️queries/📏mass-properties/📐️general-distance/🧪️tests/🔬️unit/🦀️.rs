//! 🧪️ The spline enclosure: blossomed Bezier pieces reproduce the B-spline they cover.

use super::*;

#[test]
fn blossomed_pieces_start_and_end_on_the_curve() {
    let knots = [0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0];
    let controls = [Pnt3::new(0.0, 0.0, 0.0), Pnt3::new(1.0, 2.0, 0.0), Pnt3::new(3.0, 2.0, 1.0), Pnt3::new(4.0, 0.0, 1.0)];
    let curve = Curve3::Nurbs { knots: semio_framework_3d_brep_curve::bspline::KnotVector { knots: knots.to_vec(), degree: 2 }, controls: controls.to_vec(), weights: vec![1.0, 2.0, 0.5, 1.0] };
    let net: Vec<[f64; 4]> = controls.iter().zip([1.0, 2.0, 0.5, 1.0]).map(|(point, weight)| weighted(*point, weight).unwrap()).collect();
    for (span, low, high) in spans(&knots, 2, (0.25, 1.75)) {
        let piece: Vec<[f64; 4]> = (0..=2).map(|i| blossom(&knots, 2, span, (low, high), i, |j| net[j])).collect();
        assert!(euclidean(&piece[0]).distance(curve.eval(low)) < 1e-12);
        assert!(euclidean(&piece[2]).distance(curve.eval(high)) < 1e-12);
        let (left, _) = halve_line(&piece);
        assert!(euclidean(&left[2]).distance(curve.eval(0.5 * (low + high))) < 1e-12);
    }
}

/// 🔁️ A loop around the turn at height `v`, travelling with or against `u`.
fn ring(v: f64, forward: bool) -> Vec<([f64; 2], [f64; 2], f64)> {
    let step = std::f64::consts::TAU / 8.0;
    (0..8)
        .map(|i| {
            let (a, b) = ([f64::from(i) * step, v], [f64::from(i + 1) * step, v]);
            if forward { (a, b, 0.0) } else { (b, a, 0.0) }
        })
        .collect()
}

#[test]
fn seamless_loops_bound_the_side_on_their_left() {
    let band: Vec<_> = ring(0.0, true).into_iter().chain(ring(2.0, false)).collect();
    let cap = ring(0.5, true);
    for u in [-4.0, 0.0, 1.0, 3.5, 7.0] {
        for (v, inside) in [(-1.0, false), (1.0, true), (3.0, false)] {
            assert_eq!(left_of_nearest(&band, [true, false], 0, [u, v]), inside, "band at {u} {v}");
        }
        assert!(left_of_nearest(&cap, [true, false], 0, [u, 1.2]), "cap above its rim at {u}");
        assert!(!left_of_nearest(&cap, [true, false], 0, [u, -1.2]), "below the cap rim at {u}");
    }
    let swapped: Vec<_> = band.iter().map(|(a, b, slack)| ([a[1], a[0]], [b[1], b[0]], *slack)).collect();
    assert!(!left_of_nearest(&swapped, [false, true], 1, [1.0, 1.0]));
    assert!(left_of_nearest(&swapped, [false, true], 1, [3.0, 1.0]));
}
