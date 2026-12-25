use crate::editor::gis2d::modes::edit::windows::map::config::MapWindowConfig;
use crate::GisMapSnapshot;
use serde_json::Value;
#[allow(unused_imports)]
use crate::{tile_coordinates::gis_policy::gis_map_extension, tile_coordinates::gis_policy::gis_map_overlays_value};
#[allow(unused_imports)]
use semio_framework_surface::tiled_map::MapHost;
use crate::editor::gis2d::maphost::*;
use crate::standards::v1::subsets::any::io::text::snapshot::default_document;
use crate::tile_coordinates::gis_policy::GIS_MAP_OVERLAY_POSITIONS;

#[semio_framework_async_macros::async_test]
async fn the_host_mirrors_the_document_features_and_the_config_camera() {
    let document = default_document();
    let config = MapWindowConfig { camera_json: r#"{"x":10,"y":20,"zoom":4}"#.into(), ..MapWindowConfig::default() };
    let host = map_host_from(&document, &config);
    assert!(host.overlays.features(GIS_MAP_OVERLAY_POSITIONS).next().is_some(), "the reuse-map fixture seeds position features");
    let camera: Value = serde_json::from_str(&host.camera_json()).expect("camera json");
    assert_eq!(camera.get("zoom").and_then(Value::as_f64), Some(4.0));
}

#[semio_framework_async_macros::async_test]
async fn a_malformed_camera_json_leaves_the_host_at_its_own_default() {
    let config = MapWindowConfig { camera_json: "not json".into(), ..MapWindowConfig::default() };
    let host = map_host_from(&GisMapSnapshot::default(), &config);
    assert!(serde_json::from_str::<Value>(&host.camera_json()).is_ok(), "the host still reports a valid camera");
}

/// 🎥️ Frames `points` and asserts that every one of them is drawn inside the view; returns the framed zoom.
fn framed_zoom_showing(points: &[[f64; 2]]) -> f64 {
    let document = GisMapSnapshot::default();
    let camera_json = framed_camera(&document, &MapWindowConfig::default(), points).expect("camera");
    let camera: Value = serde_json::from_str(&camera_json).expect("camera json");
    let part = |key: &str| camera.get(key).and_then(Value::as_f64).expect("camera part");
    let host = map_host_from(&document, &MapWindowConfig { camera_json: camera_json.clone(), ..MapWindowConfig::default() });
    let (half_width, half_height) = host.world_to_screen_point(part("x"), -part("y"));
    for &[lon, lat] in points {
        let world = semio_framework_surface::tiled_map::projection::lonlat_to_world(lon, lat);
        let (x, y) = host.world_to_screen_point(world.x, world.y);
        assert!((0.0..=half_width * 2.0).contains(&x) && (0.0..=half_height * 2.0).contains(&y), "{lon},{lat} is drawn at {x},{y}, outside {camera_json}");
    }
    part("zoom")
}

#[semio_framework_async_macros::async_test]
async fn framing_shows_places_north_and_south_of_the_equator() {
    let world = framed_zoom_showing(&[[-170.0, 0.0], [170.0, 0.0]]);
    assert!(framed_zoom_showing(&[[8.03, 46.62], [8.06, 46.66]]) > world * 10.0);
    assert!(framed_zoom_showing(&[[151.20, -33.87], [151.23, -33.84]]) > world * 10.0);
    assert!(framed_zoom_showing(&[[-70.65, -33.45]]) > world * 10.0);
}

#[semio_framework_async_macros::async_test]
async fn framing_across_the_antimeridian_keeps_both_sides_in_view() {
    framed_zoom_showing(&[[179.0, -17.0], [-179.0, -16.0]]);
}
