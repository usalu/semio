//! 🌡️ Tet4, Hex8, Bar3 and Frame3 thermal loads, thermal-free stress, face loads and point loads against the NumPy oracle `🐍️.py` of this folder and closed forms.

use super::*;

const THERMAL_LOADS: [f64; 12] = [-3708333.333333335, -2625000.000000001, -3416666.6666666674, 4041666.666666669, -708333.3333333335, -291666.6666666668, -375000.0000000001, 3750000.000000001, -791666.6666666669, 41666.66666666668, -416666.66666666686, 4500000.000000001];
const STRESS: [f64; 6] = [-7782441.413081495, -5395243.091990203, -22735222.10563134, -419727.17733473243, -2990556.1385099688, -3305351.5215110183];
const FACE_LOADS: [f64; 12] = [0.0, 0.0, 0.0, 682.1656690276931, -454.7771126851287, 1136.9427817128217, 682.1656690276931, -454.7771126851287, 1136.9427817128217, 682.1656690276931, -454.7771126851287, 1136.9427817128217];
const POINT_LOADS: [f64; 12] = [3.4942287513116477, -6.988457502623295, 10.482686253934943, 2.371458551941238, -4.742917103882476, 7.1143756558237135, 2.1511017838405038, -4.3022035676810075, 6.453305351521511, 1.983210912906611, -3.966421825813222, 5.949632738719832];

const E: f64 = 30e9;
const NU: f64 = 0.2;
const STRAIN: f64 = 5e-4;
const TOLERANCE: f64 = 1e-9;

fn tet() -> (Tet4, ElementContext) {
    (
        Tet4 { id: "t".into(), nodes: ["a".into(), "b".into(), "c".into(), "d".into()], e: E, nu: NU, density: 0.0 },
        ElementContext { positions: vec![[0.0, 0.0, 0.0], [1.0, 0.1, 0.0], [0.2, 1.1, 0.1], [0.1, 0.2, 0.9]] },
    )
}

fn assert_vector(actual: &VecD, expected: &[f64]) {
    let scale = expected.iter().fold(1e-12_f64, |scale, value| scale.max(value.abs()));
    for (index, value) in expected.iter().enumerate() {
        assert!((actual.get(index) - value).abs() <= TOLERANCE * scale, "row {index}: {} vs {value}", actual.get(index));
    }
}

#[test]
fn tet4_thermal_loads_match_the_numpy_integral_of_b_transpose_d_epsilon() {
    let (element, context) = tet();
    assert_vector(&element.thermal_nodal_loads(&context, STRAIN).expect("thermal loads"), &THERMAL_LOADS);
    for row in 0..12 {
        let mounted = element.mounted_thermal_load_row(&context.positions, row, STRAIN).expect("row");
        assert!((mounted - THERMAL_LOADS[row]).abs() <= TOLERANCE * THERMAL_LOADS[row].abs().max(1.0));
    }
    let sum: f64 = (0..4).map(|node| THERMAL_LOADS[3 * node]).sum();
    assert!(sum.abs() <= 1e-6, "self-equilibrated: {sum}");
}

#[test]
fn tet4_thermal_free_stress_matches_the_numpy_d_times_strain_minus_epsilon() {
    let (element, context) = tet();
    let displacement = VecD::from_vec(vec![1e-4, -2e-4, 3e-4, 5e-4, 1e-4, -2e-4, -1e-4, 4e-4, 2e-4, 3e-4, -3e-4, 1e-4]);
    let ElementResult::Solid { gauss } = element.recover_thermal(&context, &displacement, None, STRAIN) else { panic!("solid result") };
    let stress = gauss[0];
    for (actual, expected) in [stress.sxx, stress.syy, stress.szz, stress.sxy, stress.syz, stress.sxz].into_iter().zip(STRESS) {
        assert!((actual - expected).abs() <= TOLERANCE * 2.3e7, "{actual} vs {expected}");
    }
    let positions: [[f64; 3]; 4] = std::array::from_fn(|node| context.positions[node]);
    let mounted = element.mounted_recover_stress_thermal(&positions, &std::array::from_fn(|index| displacement.get(index)), STRAIN).expect("mounted stress");
    assert!((mounted.szz - stress.szz).abs() <= 1e-3);
}

#[test]
fn tet4_free_thermal_expansion_is_stress_free() {
    let (element, context) = tet();
    let displacement = VecD::from_vec(context.positions.iter().flat_map(|position| position.map(|coordinate| STRAIN * coordinate)).collect());
    let ElementResult::Solid { gauss } = element.recover_thermal(&context, &displacement, None, STRAIN) else { panic!("solid result") };
    assert!(gauss[0].von_mises <= 1e-3, "{}", gauss[0].von_mises);
}

#[test]
fn tet4_face_load_matches_the_numpy_third_of_area_times_traction() {
    let (_, context) = tet();
    assert_vector(&Tet4::face_load(&context.positions, [1, 2, 3], [3e3, -2e3, 5e3]).expect("face load"), &FACE_LOADS);
    assert!(Tet4::face_load(&context.positions, [1, 2, 4], [0.0; 3]).is_none());
}

#[test]
fn tet4_point_load_matches_the_numpy_barycentric_shape_function_weights() {
    let (_, context) = tet();
    assert_vector(&Tet4::point_load(&context.positions, [0.3, 0.3, 0.2], [10.0, -20.0, 30.0]).expect("point load"), &POINT_LOADS);
    assert!(Tet4::point_load(&context.positions, [2.0, 2.0, 2.0], [1.0; 3]).is_none());
}

#[test]
fn hex8_thermal_loads_of_the_unit_cube_are_a_quarter_of_the_thermal_stress_per_corner_and_axis() {
    let element = Hex8 { id: "h".into(), nodes: std::array::from_fn(|index| format!("n{index}")), e: E, nu: NU, density: 0.0 };
    let corners: [[f64; 3]; 8] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0]];
    let context = ElementContext { positions: corners.to_vec() };
    let loads = element.thermal_nodal_loads(&context, STRAIN).expect("thermal loads");
    let stress = thermal_normal_stress_solid(E, NU, STRAIN);
    for (node, corner) in corners.iter().enumerate() {
        for axis in 0..3 {
            let expected = stress * (2.0 * corner[axis] - 1.0) / 4.0;
            assert!((loads.get(3 * node + axis) - expected).abs() <= TOLERANCE * stress, "node {node} axis {axis}");
        }
    }
}

#[test]
fn bar3_and_frame3_thermal_loads_push_the_ends_apart_along_the_axis_by_e_a_strain() {
    let context = ElementContext { positions: vec![[0.0, 0.0, 0.0], [2.0, 1.0, 2.0]] };
    let axis = [2.0 / 3.0, 1.0 / 3.0, 2.0 / 3.0];
    let force = E * 0.01 * STRAIN;
    let bar = Bar3 { id: "b".into(), node_a: "a".into(), node_b: "b".into(), e: E, a: 0.01, density: 0.0 };
    let loads = bar.thermal_nodal_loads(&context, STRAIN).expect("bar loads");
    for index in 0..3 {
        assert!((loads.get(index) + force * axis[index]).abs() <= TOLERANCE * force && (loads.get(3 + index) - force * axis[index]).abs() <= TOLERANCE * force);
    }
    let frame = Frame3 { id: "f".into(), node_a: "a".into(), node_b: "b".into(), e: E, g: 1.0, a: 0.01, iy: 1e-5, iz: 1e-5, j: 1e-5, roll: 0.3, density: 0.0 };
    let loads = frame.thermal_nodal_loads(&context, STRAIN).expect("frame loads");
    for index in 0..3 {
        assert!((loads.get(index) + force * axis[index]).abs() <= TOLERANCE * force && (loads.get(6 + index) - force * axis[index]).abs() <= TOLERANCE * force);
        assert_eq!(loads.get(3 + index), 0.0);
        assert_eq!(loads.get(9 + index), 0.0);
    }
}
