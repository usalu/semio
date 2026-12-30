//! 🧪 The direction that governs a bearing on a pier that is stiff along the deck and soft across it.

use super::*;

fn response(direction: Direction, displacement_m: f64) -> bridge::Response {
    bridge::Response { direction, periods_s: Vec::new(), effective_mass_ratio: Vec::new(), node_x_m: Vec::new(), shapes: Vec::new(), support_force_n: vec![0.0], support_displacement_m: vec![displacement_m], base_shear_n: 0.0 }
}

/// 📏 Shares 1/(1 + 10/100) = 0.9091 along and 1/(1 + 10/10) = 0.5 across: the 0.15 m across give the bearing 0.075 m, the smaller 0.10 m along give it 0.0909 m.
#[test]
fn the_bearing_takes_the_direction_of_its_own_larger_displacement() {
    let support = bridge::Support { pier_id: "p".into(), bearing_ids: vec!["b".into()], x_m: 0.0, pier_longitudinal_n_per_m: 1.0e8, pier_transverse_n_per_m: 1.0e7, bearing_n_per_m: 1.0e7, bearing_rigid: false, bearing_free: false };
    let analysis = Analysis { supports: vec![support.clone()], longitudinal: Some(response(Direction::Longitudinal, 0.10)), transverse: Some(response(Direction::Transverse, -0.15)) };
    let (travel, direction) = governing_travel(&analysis, &support, 0);
    assert_eq!(direction, Direction::Longitudinal);
    assert!((travel - 0.1 / 1.1).abs() < 1e-12, "{travel}");
}
