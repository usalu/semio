use crate::editor::equation::modes::edit::windows::graph::config::*;
use protocol::{ColdMutation, Mutation};

#[semio_framework_async_macros::async_test]
async fn math_config_dsl_round_trips() {
    let config = EquationGraphWindowConfig { camera: EquationCamera { x: 5.0, y: 6.0, zoom: 2.0 } };
    semio_os_store_test_support::assert_dsl_round_trip(&config);
    semio_os_store_test_support::assert_dsl_pack_equivalence(&config);
}

#[semio_framework_async_macros::async_test]
async fn config_operation_set_camera_diff_writes_the_targeted_field() {
    let base = EquationGraphWindowConfig::default();
    let camera = EquationCamera { x: 5.0, y: 6.0, zoom: 2.0 };
    let operation = EquationGraphWindowConfigMutation::SetCamera(SetCamera { camera: camera.clone() });
    assert_eq!(::semio_os_kernel::ColdMutation::diff(&operation, &base).diff().camera, Some(camera));
}

#[semio_framework_async_macros::async_test]
async fn config_operation_set_camera_round_trips() {
    let base = EquationGraphWindowConfig::default();
    let camera = EquationCamera { x: 5.0, y: 6.0, zoom: 2.0 };
    let operation = EquationGraphWindowConfigMutation::SetCamera(SetCamera { camera: camera.clone() });
    let next = protocol::apply_diff_cold(::semio_os_kernel::ColdMutation::diff(&operation, &base).diff(), &base).expect("valid mutation diff");
    assert_eq!(next.camera, camera);
    let backwards = ::semio_os_kernel::ColdMutation::inverse(&operation, &base).expect("valid retained mutation inverse fixture");
    assert_eq!(backwards, vec![EquationGraphWindowConfigMutation::SetCamera(SetCamera { camera: base.camera.clone() })]);
    assert_eq!(protocol::apply_diff_cold(::semio_os_kernel::ColdMutation::diff(&backwards[0], &next).diff(), &next).expect("valid mutation diff"), base);
    semio_os_store_test_support::assert_op_line_round_trip(&operation);
}
