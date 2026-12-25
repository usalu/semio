use super::*;
use protocol::{ColdMutation as _, ColdMutationDiff as _, DiffAlgebra as _};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/transform-handles.json")).unwrap()
}

fn toggle(handle: &str, enabled: bool) -> LayoutConfigMutation {
    LayoutConfigMutation::SetTransformHandle { handle: handle.into(), enabled }
}

#[semio_framework_async_macros::async_test]
async fn the_fixture_names_exactly_the_handles_of_the_tool() {
    let fixture = fixture();
    let ids: Vec<_> = fixture["handles"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect();
    assert_eq!(ids, TransformHandle::ALL.map(TransformHandle::id));
    let keys: Vec<_> = fixture["hostKeys"].as_array().unwrap().iter().map(|key| key.as_str().unwrap()).collect();
    assert_eq!(keys, TransformHandle::ALL.map(TransformHandle::host_key));
}

#[semio_framework_async_macros::async_test]
async fn toggles_leave_exactly_the_visible_handles_of_the_fixture() {
    for row in fixture()["cases"].as_array().unwrap() {
        let mut config = LayoutConfig::default();
        let mut changes = 0;
        for step in row["toggles"].as_array().unwrap() {
            let operation = toggle(step["handle"].as_str().unwrap(), step["enabled"].as_bool().unwrap());
            let outcome = operation.diff(&config);
            changes += usize::from(!outcome.diff().is_empty());
            config = protocol::apply_diff_cold(outcome.diff(), &config).unwrap();
        }
        assert_eq!(changes as u64, row["changes"].as_u64().unwrap(), "{}", row["name"]);
        assert_eq!(config.gumball_host_config(), row["handles"], "{}", row["name"]);
        assert_eq!(config.any_transform_handle(), row["gumball"].as_bool().unwrap(), "{}", row["name"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn every_toggle_restores_exactly_through_its_inverse_and_the_exchange() {
    for handle in TransformHandle::ALL {
        for enabled in [false, true] {
            let base = LayoutConfig { transform_rotate: false, ..LayoutConfig::default() };
            let operation = toggle(handle.id(), enabled);
            let next = protocol::apply_diff_cold(operation.diff(&base).diff(), &base).unwrap();
            assert_eq!(next.handle(handle), enabled);
            let inverse = operation.inverse(&base).unwrap();
            assert_eq!(protocol::apply_diff_cold(inverse[0].diff(&next).diff(), &next).unwrap(), base);
            let mut post = base.clone();
            let exchanged = store::snapshot_clone_preparation::ConfigApplyMutation::exchange(operation, &mut post).unwrap();
            assert_eq!(post, next);
            assert_eq!(exchanged, inverse[0]);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_handle_changes_nothing_and_is_refused() {
    let base = LayoutConfig::default();
    for id in fixture()["invalid"].as_array().unwrap() {
        let operation = toggle(id.as_str().unwrap(), false);
        assert!(operation.diff(&base).diff().is_empty());
        assert!(operation.inverse(&base).is_err());
        assert!(store::snapshot_clone_preparation::ConfigApplyMutation::exchange(operation, &mut base.clone()).is_err());
    }
}

#[semio_framework_async_macros::async_test]
async fn the_config_and_its_mutation_round_trip_every_codec() {
    let config = LayoutConfig { transform_rotate: false, transform_scale_uniform: false, ..LayoutConfig::default() };
    semio_os_store_test_support::assert_dsl_round_trip(&config);
    semio_os_store_test_support::assert_op_line_round_trip(&toggle("scale-axes", false));
    semio_os_store_test_support::assert_op_text_binary_equivalence(&toggle("move-axes", true));
}

#[semio_framework_async_macros::async_test]
async fn the_remembered_search_is_written_and_restored_as_one_value() {
    let base = LayoutConfig::default();
    assert_eq!(base.find_state(), None);
    let state = LayoutFindState { query: "Straße".into(), replacement: "Weg".into(), whole_word: true, ..Default::default() };
    let operation = LayoutConfigMutation::SetFind { find: semio_framework_pack_json::to_json_string(&state) };
    let next = protocol::apply_diff_cold(operation.diff(&base).diff(), &base).unwrap();
    assert_eq!(next.find_state(), Some(state));
    let inverse = operation.inverse(&base).unwrap();
    assert_eq!(protocol::apply_diff_cold(inverse[0].diff(&next).diff(), &next).unwrap(), base);
    semio_os_store_test_support::assert_dsl_round_trip(&next);
    semio_os_store_test_support::assert_op_text_binary_equivalence(&operation);
}
