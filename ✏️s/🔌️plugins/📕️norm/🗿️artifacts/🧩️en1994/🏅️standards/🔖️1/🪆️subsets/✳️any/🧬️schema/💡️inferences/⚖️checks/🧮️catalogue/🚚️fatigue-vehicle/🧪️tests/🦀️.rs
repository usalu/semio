//! 🧪️ Crossing of the fatigue vehicle against closed forms and the statics of the mechanics kernel.

use super::super::continuous::{action_internals, Load, Stiffness};
use super::*;

const VEHICLE: Vehicle = Vehicle { axle_n: 120e3, offsets_m: [0.0, 1.2, 7.2, 8.4] };

fn close(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance * b.abs().max(1.0)
}

#[test]
fn the_registry_holds_the_vehicle() {
    assert_eq!(Vehicle::model_3(), VEHICLE);
}

/// 📐️ Simple span of 20 m: influence L/4 − |d|/2 at midspan gives 12.8 m · 120 kN, the support shear 3.16 · 120 kN.
#[test]
fn a_simple_span_reaches_the_closed_forms() {
    let found = crossing(SpanPosition::Simple, 20.0, 0.0, &VEHICLE);
    let (middle, support) = (found[SECTIONS / 2], found[0]);
    assert!(close(middle.m_max_nm, 1_536e3, 1e-6) && middle.m_min_nm == 0.0, "{middle:?}");
    assert!(close(support.v_max_n, 379.2e3, 1e-6) && support.v_min_n.abs() < 1.0, "{support:?}");
    assert!(close(shear_range_n(&found, 0.0), 379.2e3, 1e-6));
}

/// 📐️ The end of a 6 m cantilever carries the two rear axles beyond a front that has left it, or a pair on it: the support moment is that of the pair at the tip.
#[test]
fn a_cantilever_hangs_on_its_support() {
    let found = crossing(SpanPosition::Cantilever, 6.0, 8.0, &VEHICLE);
    assert!(close(found[0].m_min_nm, -120e3 * (6.0 + 4.8), 1e-3), "{:?}", found[0]);
    assert!(found[0].near_support && !found[SECTIONS].near_support);
}

/// 🧮️ One axle against the statics of the mechanics kernel at the support and in the span of continuous beams.
#[test]
fn a_single_axle_agrees_with_the_mechanics_kernel() {
    for position in [SpanPosition::End, SpanPosition::Interior] {
        let layout = Layout::of(position, 12.0, 9.0);
        for xi in [0.2, 0.5, 0.7] {
            let theirs = action_internals(position, 12.0, 9.0, Load::Point(1.0, xi), false, Stiffness::uniform(1.0));
            let x = layout.origin(layout.own) + xi * 12.0;
            assert!(close(unit_effect(&layout, xi * 12.0, x).0, theirs.sagging, 1e-6), "{position:?} {xi}");
        }
    }
}

/// 🔁️ The factors grow with the traffic, stay below their limit and keep the span within the given range.
#[test]
fn the_equivalence_factors_are_bounded() {
    let reference = value(DAMAGE_EQUIVALENCE, "crossings") * 1e6;
    assert!(close(steel_factor(false, 10.0, reference, 1), 2.5, 1e-12));
    assert!(close(steel_factor(false, 80.0, reference, 1), 1.85, 1e-12));
    assert!(close(steel_factor(true, 30.0, reference / 32.0, 1), 0.85, 1e-12));
    assert_eq!(steel_factor(false, 1e-3, 1e6, 1), steel_factor(false, 10.0, 1e6, 1));
    assert_eq!(steel_factor(false, 1e9, f64::MAX, 3), 2.0);
    assert!(close(stud_factor(reference, 1), 1.55, 1e-12) && stud_factor(1e6, 2) > stud_factor(1e6, 1));
}

#[test]
fn a_beam_without_a_span_has_no_crossing() {
    assert!(crossing(SpanPosition::Simple, 0.0, 0.0, &VEHICLE).is_empty() && crossing(SpanPosition::Simple, f64::NAN, 0.0, &VEHICLE).is_empty());
    assert_eq!(shear_range_n(&[], 1.0), 0.0);
}
