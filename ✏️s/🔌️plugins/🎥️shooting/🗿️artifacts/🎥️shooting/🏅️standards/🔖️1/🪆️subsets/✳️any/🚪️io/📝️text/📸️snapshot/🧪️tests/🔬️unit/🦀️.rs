use crate::standards::v1::subsets::any::io::text::snapshot::*;
use crate::{ShootingAmbient, ShootingAsset, ShootingCamera, ShootingMaterial, ShootingSavedCamera, ShootingSceneLighting, ShootingShadow, ShootingShot, ShootingSun, SHOOTING_DOCUMENT_SCHEMA};

/// 🎞️ A fixture exercising every field/variant, shared verbatim by the DSL and OpText law tests.
#[allow(clippy::approx_constant, reason = "0.7071 is deliberately an approximate quaternion component in this snapshot, not the FRAC_1_SQRT_2 constant")]
fn representative_snapshot() -> ShootingSnapshot {
    ShootingSnapshot {
        schema: SHOOTING_DOCUMENT_SCHEMA.into(),
        assets: vec![
            ShootingAsset { id: "a1".into(), name: "Base \"Mesh\"".into(), url: "/mesh/a1.glb".into(), format: "glb".into(), origin: [1.0, 2.0, 3.0], orientation: Some([0.0, 0.0, 0.7071, 0.7071]), scale: Some([2.0, 2.0, 2.0]) },
            ShootingAsset { id: "a2".into(), name: "Plain".into(), url: "/mesh/a2.glb".into(), format: "glb".into(), origin: [0.0, 0.0, 0.0], orientation: None, scale: None },
        ],
        saved_cameras: vec![ShootingSavedCamera { id: "cam1".into(), label: "Hero".into(), camera: ShootingCamera { position: [9.0, 9.0, 9.0], ..Default::default() } }],
        scene: ShootingSceneLighting {
            background: "#111111".into(),
            sun: ShootingSun { enabled: true, azimuth: 12.5, elevation: 33.0, intensity: 3.0, color: "#ff00ff".into() },
            ambient: ShootingAmbient { intensity: 0.9, color: "#00ffff".into() },
            shadow: ShootingShadow { enabled: false, opacity: 0.5, softness: 0.2 },
            material: ShootingMaterial { color: "#abcdef".into(), metalness: 0.3, roughness: 0.7, emissive: "#123456".into(), emissive_intensity: 0.1, stroke: "#000000".into() },
        },
        shots: vec![
            ShootingShot { id: "s1".into(), label: "Overview".into(), width: 256, height: 256, format: "svg".into(), shape: "rectangle".into(), background: Some("#ffffff".into()), camera_id: Some("cam1".into()), drawing: None, auto_fit: None, resolution: None, scale: None, sources: None, section: None },
            ShootingShot { id: "s2".into(), label: "Detail".into(), width: 512, height: 512, format: "png".into(), shape: "ellipse".into(), background: None, camera_id: None, drawing: None, auto_fit: None, resolution: None, scale: None, sources: None, section: None },
        ],
        active_shot_id: "s1".into(),
        active_asset_id: "a1".into(),
        emblem: Some(crate::shooting_emblem_child_handle(&crate::shooting_emblem_image_from_bytes(vec![137, 80, 78, 71]))),
    }
}

#[semio_framework_async_macros::async_test]
async fn shooting_dsl_round_trips_representative_fixture() {
    semio_os_store_test_support::assert_dsl_round_trip(&representative_snapshot());
}

#[semio_framework_async_macros::async_test]
async fn shooting_dsl_round_trips_empty_fixture() {
    semio_os_store_test_support::assert_dsl_round_trip(&crate::empty_shooting_snapshot());
}

#[semio_framework_async_macros::async_test]
async fn shooting_dsl_round_trips_base_icon_example() {
    let snapshot = parse_dsl(SHOOTING_EXAMPLE_TEXT).expect("base-icon example parses");
    semio_os_store_test_support::assert_dsl_round_trip(&snapshot);
}

#[semio_framework_async_macros::async_test]
async fn shooting_dsl_angle_deg_field_round_trips_bit_exactly() {
    let mut snapshot = representative_snapshot();
    snapshot.saved_cameras[0].camera.fov = 30.0;
    snapshot.scene.sun.azimuth = 30.0;
    let text = print_dsl(&snapshot);
    let reparsed = parse_dsl(&text).expect("parse_dsl");
    assert_eq!(reparsed.saved_cameras[0].camera.fov, 30.0);
    assert_eq!(reparsed.scene.sun.azimuth, 30.0);
    assert_eq!(snapshot, reparsed);
}

/// 🫴️ The native carriers are read back whole, and the stored codecs read the same bytes and text.
#[semio_framework_async_macros::async_test]
async fn shooting_native_carriers_agree_with_the_stored_codecs() {
    use pack::snapshot::{ArtifactDsl, ArtifactNativeSnapshot, ArtifactPack, NativeSnapshotEncoding, NativeSnapshotInput};
    use semio_framework_test_original_snapshot_owners::{with_decoding, with_encoding};
    use store::io_schema::IoPayload;
    let snapshot = representative_snapshot();
    let encode = |encoding| with_encoding(|owner| snapshot.encode_native_snapshot(encoding, owner.native())).expect("native encoding");
    let IoPayload::Binary(bytes) = encode(NativeSnapshotEncoding::Binary) else { panic!("binary carrier") };
    let IoPayload::Text(text) = encode(NativeSnapshotEncoding::Text) else { panic!("text carrier") };
    assert_eq!(ShootingSnapshot::decode_pack(&bytes).expect("stored pack"), snapshot);
    assert_eq!(ShootingSnapshot::parse_dsl(&text).expect("stored text"), snapshot);
    for payload in [NativeSnapshotInput::Binary(&bytes), NativeSnapshotInput::Text(&text)] {
        assert_eq!(with_decoding(|owner| ShootingSnapshot::decode_native_snapshot(payload, owner.native())).expect("native decoding"), snapshot);
    }
}

#[test]
fn shot_request_preserves_shadow_settings() {
    let mut snapshot = representative_snapshot();
    let cases: serde_json::Value = serde_json::from_str(include_str!("shadow-request.json")).unwrap();
    for case in cases.as_array().unwrap() {
        snapshot.scene.shadow.opacity = case["opacity"].as_f64().unwrap();
        snapshot.scene.shadow.softness = case["softness"].as_f64().unwrap();
        let request = shooting_icon_render_request_json(&snapshot, &snapshot.shots[0], &ShootingCamera::default(), false).unwrap();
        let actual: serde_json::Value = serde_json::from_str(&request).unwrap();
        assert_eq!(actual["shadowEnabled"], false);
        assert_eq!(actual["shadowOpacity"], case["expectedOpacity"]);
        assert_eq!(actual["shadowSoftness"], case["expectedSoftness"]);
    }
}
