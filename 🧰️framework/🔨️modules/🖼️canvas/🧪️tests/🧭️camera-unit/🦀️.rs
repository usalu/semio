//! 🧭️ Camera transform and level-of-detail unit laws.

use super::camera::{screen_to_world, world_to_screen, Camera, Viewport};
use super::lod::{Lod, LodScale};
use geometry::Point;

#[test]
fn camera_round_trip() {
    let camera = Camera { x: 10.0, y: -5.0, zoom: 2.0 };
    let viewport = Viewport { width: 800, height: 600, dpr: 1.0 };
    let world = Point::new(12.0, 3.0);
    let screen = world_to_screen(&camera, &viewport, world);
    let back = screen_to_world(&camera, &viewport, screen);
    assert!((back.x - world.x).abs() < 1e-9);
    assert!((back.y - world.y).abs() < 1e-9);
}

#[test]
fn lod_scale_resolve() {
    const LODS: &[Lod] =
        &[Lod { id: "minimap", name: "Minimap", description: "min", max_zoom: 0.15 }, Lod { id: "overview", name: "Overview", description: "ov", max_zoom: 0.35 }, Lod { id: "micro", name: "Micro", description: "mi", max_zoom: f64::INFINITY }];
    let scale = LodScale { lods: LODS };
    assert_eq!(scale.resolve(0.1).id, "minimap");
    assert_eq!(scale.resolve(0.2).id, "overview");
    assert_eq!(scale.resolve(3.0).id, "micro");
    assert_eq!(scale.index_of("overview"), Some(1));
}

#[test]
fn wheel_opposites_restore_the_off_center_camera() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🖱️ui/🧪️tests/🧫️fixtures/🧭️canvas2d-camera-gestures/🔣️.json")).unwrap();
    let wheel = &fixture["wheel"];
    let initial = &wheel["initialCamera"];
    let anchor = &wheel["anchor"];
    let surface = &fixture["surface"];
    let original = Camera { x: initial["x"].as_f64().unwrap(), y: initial["y"].as_f64().unwrap(), zoom: initial["zoom"].as_f64().unwrap() };
    let viewport = Viewport { width: surface["width"].as_u64().unwrap() as u32, height: surface["height"].as_u64().unwrap() as u32, dpr: 1.0 };
    let x = anchor["x"].as_f64().unwrap();
    let y = anchor["y"].as_f64().unwrap();
    let inward = wheel["zoomInDeltaY"].as_f64().unwrap();
    let outward = wheel["zoomOutDeltaY"].as_f64().unwrap();
    let tolerance = wheel["roundTripTolerance"].as_f64().unwrap();
    for deltas in [[inward, outward], [outward, inward]] {
        let mut camera = original.clone();
        for _ in 0..wheel["roundTripPairs"].as_u64().unwrap() {
            for delta in deltas { super::camera::wheel_screen(&mut camera, &viewport, x, y, delta); }
        }
        assert!((camera.x - original.x).abs() < tolerance);
        assert!((camera.y - original.y).abs() < tolerance);
        assert!((camera.zoom - original.zoom).abs() < tolerance);
    }
}
