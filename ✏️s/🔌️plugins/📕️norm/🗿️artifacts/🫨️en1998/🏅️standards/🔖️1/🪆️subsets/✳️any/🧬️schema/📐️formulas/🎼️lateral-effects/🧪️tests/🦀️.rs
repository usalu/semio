//! 🧪️ Hand values of both methods; the vectors of the scipy oracle run in the schema tests (`🧪️tests/🏗️structures`).

use super::*;

fn near(got: &[f64], want: &[f64], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}");
    let scale = want.iter().fold(0.0_f64, |a, b| a.max(b.abs()));
    assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() <= 1.0e-8 * scale), "{what}: {got:?} against {want:?}");
}

#[test]
fn one_storey_gives_the_spectral_acceleration_times_the_mass() {
    let got = LateralEffects::from_modes(&[2.0e5], &[8.0e7], &[4.0], |_| 1.5).expect("one storey");
    near(&[got.base_shear_n, got.forces_n[0], got.base_moment_nm], &[3.0e5, 3.0e5, 1.2e6], "one storey");
}

#[test]
fn a_storey_without_stiffness_or_mass_gives_no_modal_effects() {
    assert!(LateralEffects::from_modes(&[1.0e5, 1.0e5], &[1.0e8, 0.0], &[3.0, 3.0], |_| 1.0).is_none());
    assert!(LateralEffects::from_modes(&[1.0e5, 0.0], &[1.0e8, 1.0e8], &[3.0, 3.0], |_| 1.0).is_none());
    assert!(LateralEffects::from_modes(&[], &[], &[], |_| 1.0).is_none());
}

#[test]
fn the_lateral_force_method_keeps_its_equilibrium() {
    let (masses, heights) = ([2.0e5, 1.5e5, 1.0e5], [4.0, 3.0, 3.0]);
    let got = LateralEffects::from_static(6.0e5, &masses, &heights);
    assert!(got.modes.is_none());
    near(&got.shears_n, &[6.0e5, got.forces_n[1] + got.forces_n[2], got.forces_n[2]], "shears");
    near(&[got.base_moment_nm], &[4.0 * got.forces_n[0] + 7.0 * got.forces_n[1] + 10.0 * got.forces_n[2]], "moment");
}
