use super::*;
use protocol::ColdMutation as _;

#[semio_framework_async_macros::async_test]
async fn process3d_config_dsl_and_pack_round_trip() {
    use pack::snapshot::ArtifactPack;
    let config = Process3dConfig { sun_enabled: true, ..Process3dConfig::default() };
    semio_os_store_test_support::assert_dsl_round_trip(&config);
    let bytes = config.encode_pack();
    assert_eq!(Process3dConfig::decode_pack(&bytes).expect("decode"), config);
}

#[test]
fn the_workshop_catalog_round_trips_independent_unicode_units() {
    use pack::snapshot::ArtifactPack;
    let entries = vec![SharedUtf8::from(r#"[{"id":"Säge"}]"#), SharedUtf8::from(r#"[{"id":"Fräse"}]"#)];
    let config = Process3dConfig { workshop_catalog: entries.clone(), ..Default::default() };
    semio_os_store_test_support::assert_dsl_round_trip(&config);
    assert_eq!(Process3dConfig::decode_pack(&config.encode_pack()).expect("Workshop config Pack"), config);
    let operation = Process3dConfigMutation::SetWorkshopCatalog(Process3dConfigSetWorkshopCatalog { entries });
    semio_os_store_test_support::assert_op_line_round_trip(&operation);
    let next = protocol::apply_diff_cold(&operation.diff(&Process3dConfig::default()).into_parts().0, &Process3dConfig::default()).expect("catalog diff");
    assert_eq!(next.workshop_catalog, config.workshop_catalog);
    assert!(next.workshop_catalog.iter().zip(&config.workshop_catalog).all(|(stored, source)| stored.same_allocation(source)));
}

#[semio_framework_async_macros::async_test]
async fn process3d_config_operation_backwards_restores_the_same_field_from_base() {
    let base = Process3dConfig::default();
    let operation = Process3dConfigMutation::SetEngagementInput(Process3dConfigSetEngagementInput{ value: "cut".into() });
    let inverse = operation.inverse(&base).expect("valid retained mutation inverse fixture");
    assert_eq!(inverse, vec![Process3dConfigMutation::SetEngagementInput(Process3dConfigSetEngagementInput{ value: base.engagement_input })]);
}

#[semio_framework_async_macros::async_test]
async fn process3d_config_operation_diff_applies_expected_fields() {
    let base = Process3dConfig::default();
    let next = protocol::apply_diff_cold(&Process3dConfigMutation::SetCamera(Process3dConfigSetCamera{ position: [1.0, 2.0, 3.0], target: [0.1, 0.2, 0.3], fov: 60.0 }).diff(&base).into_parts().0, &base).expect("the config diff applies");
    assert_eq!(next.camera_position, [1.0, 2.0, 3.0]);
    assert_eq!(next.camera_target, [0.1, 0.2, 0.3]);
    assert_eq!(next.camera_fov, 60.0);

    let next = protocol::apply_diff_cold(&Process3dConfigMutation::SetSun(Process3dConfigSetSun{ enabled: true, azimuth: 10.0, elevation: 20.0, intensity: 0.5, color: "#123456".into() }).diff(&base).into_parts().0, &base).expect("the config diff applies");
    assert!(next.sun_enabled);
    assert_eq!(next.sun_azimuth, 10.0);
    assert_eq!(next.sun_elevation, 20.0);
    assert_eq!(next.sun_intensity, 0.5);
    assert_eq!(next.sun_color, "#123456");
}

#[semio_framework_async_macros::async_test]
async fn process3d_config_op_text_round_trips_every_variant() {
    semio_os_store_test_support::assert_op_line_round_trip(&Process3dConfigMutation::SetEngagementInput(Process3dConfigSetEngagementInput{ value: "cut".into() }));
    semio_os_store_test_support::assert_op_line_round_trip(&Process3dConfigMutation::SetCamera(Process3dConfigSetCamera{ position: [1.0, 2.0, 3.0], target: [0.1, 0.2, 0.3], fov: 60.0 }));
    semio_os_store_test_support::assert_op_line_round_trip(&Process3dConfigMutation::SetSun(Process3dConfigSetSun{ enabled: true, azimuth: 10.0, elevation: 20.0, intensity: 0.5, color: "#123456".into() }));
    semio_os_store_test_support::assert_op_line_round_trip(&Process3dConfigMutation::SetContributions(Process3dConfigSetContributions{ json: "[]".into() }));
    semio_os_store_test_support::assert_op_line_round_trip(&Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: Some(3) }));
    semio_os_store_test_support::assert_op_line_round_trip(&Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: None }));
    semio_os_store_test_support::assert_op_line_round_trip(&Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ window_id: "w".into(), utility: "select".into(), revision: 2 }));
}

/// ⏱️ The replay cursor is config (view state): it defaults to "show every step", round-trips the config codecs and
/// its setter inverts to the base value — never a document mutation.
#[semio_framework_async_macros::async_test]
async fn the_replay_cursor_is_view_state_in_the_config() {
    use pack::snapshot::ArtifactPack;
    let base = Process3dConfig::default();
    assert_eq!(base.resolved_up_to, None);
    let next = protocol::apply_diff_cold(&Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: Some(2) }).diff(&base).into_parts().0, &base).expect("the config diff applies");
    assert_eq!(next.resolved_up_to, Some(2));
    assert_eq!(Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: Some(2) }).inverse(&base).expect("valid retained mutation inverse fixture"), vec![Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: None })]);
    semio_os_store_test_support::assert_dsl_round_trip(&next);
    assert_eq!(Process3dConfig::decode_pack(&next.encode_pack()).expect("decode"), next);
}

#[semio_framework_async_macros::async_test]
async fn process3d_config_default_matches_the_existing_runtime_defaults() {
    let config = Process3dConfig::default();
    assert_eq!(config.camera_position, [3.0, -3.0, 2.0]);
    assert_eq!(config.camera_target, [0.0, 0.0, 0.0]);
    assert_eq!(config.camera_fov, 45.0);
    assert!(!config.sun_enabled);
}

/// 🧬️ The newtype-over-record restructuring keeps the externally tagged named-variant wire byte for byte.
#[test]
fn process3d_config_mutation_wire_is_byte_identical_to_the_named_variant_shape() {
    let cases = [
        (Process3dConfigMutation::SetEngagementInput(Process3dConfigSetEngagementInput { value: "cut".into() }), r#"{"SetEngagementInput":{"value":"cut"}}"#),
        (Process3dConfigMutation::SetCamera(Process3dConfigSetCamera { position: [1.0, 2.0, 3.0], target: [0.5, 0.25, 0.0], fov: 30.0 }), r#"{"SetCamera":{"position":[1.0,2.0,3.0],"target":[0.5,0.25,0.0],"fov":30.0}}"#),
        (Process3dConfigMutation::SetSun(Process3dConfigSetSun { enabled: true, azimuth: 10.0, elevation: 20.0, intensity: 0.5, color: "#fff".into() }), r##"{"SetSun":{"enabled":true,"azimuth":10.0,"elevation":20.0,"intensity":0.5,"color":"#fff"}}"##),
        (Process3dConfigMutation::SetContributions(Process3dConfigSetContributions { json: "[]".into() }), r#"{"SetContributions":{"json":"[]"}}"#),
        (Process3dConfigMutation::SetCursor(Process3dConfigSetCursor { value: Some(2) }), r#"{"SetCursor":{"value":2}}"#),
    ];
    for (mutation, expected) in cases {
        let encoded: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&mutation)).expect("the encoded config mutation is valid json");
        let legacy: serde_json::Value = serde_json::from_str(expected).expect("the legacy wire literal is valid json");
        assert_eq!(encoded, legacy, "{mutation:?}");
        let decoded = <Process3dConfigMutation as semio_framework_value::FromValue>::from_value(semio_framework_value::ToValue::to_value(&mutation)).expect("the wire decodes back");
        assert_eq!(decoded, mutation);
    }
}


/// 🎯️ The committed utility request is view state: it defaults to none, applies as one diff, round-trips the config codecs and inverts to the base request.
#[semio_framework_async_macros::async_test]
async fn the_utility_request_is_committed_view_state_in_the_config() {
    use pack::snapshot::ArtifactPack;
    let base = Process3dConfig::default();
    assert_eq!((base.utility_request_window_id.as_str(), base.utility_request.as_str(), base.utility_request_revision), ("", "", 0));
    let request = Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ window_id: "w".into(), utility: "select".into(), revision: 1 });
    let next = protocol::apply_diff_cold(&request.diff(&base).into_parts().0, &base).expect("the config diff applies");
    assert_eq!((next.utility_request_window_id.as_str(), next.utility_request.as_str(), next.utility_request_revision), ("w", "select", 1));
    assert_eq!(request.inverse(&base).expect("valid retained mutation inverse fixture"), vec![Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ window_id: String::new(), utility: String::new(), revision: 0 })]);
    semio_os_store_test_support::assert_dsl_round_trip(&next);
    assert_eq!(Process3dConfig::decode_pack(&next.encode_pack()).expect("decode"), next);
}

/// 🔬️ The isolated piece is config (view state): it defaults to "show every piece", round-trips the config codecs and
/// its setter inverts to the base value — never a document mutation.
#[semio_framework_async_macros::async_test]
async fn the_isolated_piece_is_view_state_in_the_config() {
    use pack::snapshot::ArtifactPack;
    let base = Process3dConfig::default();
    assert_eq!(base.isolated_piece, None);
    let isolate = Process3dConfigMutation::SetIsolated(Process3dConfigSetIsolated { value: Some("step-a#1".into()) });
    let next = protocol::apply_diff_cold(&isolate.diff(&base).into_parts().0, &base).expect("the config diff applies");
    assert_eq!(next.isolated_piece.as_deref(), Some("step-a#1"));
    assert_eq!(isolate.inverse(&base).expect("valid retained mutation inverse fixture"), vec![Process3dConfigMutation::SetIsolated(Process3dConfigSetIsolated { value: None })]);
    semio_os_store_test_support::assert_dsl_round_trip(&next);
    semio_os_store_test_support::assert_op_line_round_trip(&isolate);
    assert_eq!(Process3dConfig::decode_pack(&next.encode_pack()).expect("decode"), next);
}
