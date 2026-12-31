use super::*;

#[test]
fn credit_limited_scene_is_available_from_public_facade() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let scene = Canvas2dScene::base(0.0, 0.0, 1.0, fixture["layers"].as_str().unwrap().into());
    let surface = scene_surface_within_credits(fixture["id"].as_str().unwrap(), SurfaceKind::Canvas2d, &scene, fixture["name"].as_str().unwrap(), None).unwrap();
    assert!(surface.is_some());
}
