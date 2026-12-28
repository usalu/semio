//! 🧪️ The turned camera against the shared cases and, upright, the plain canvas camera.

use super::*;
use crate::camera::{camera_content_affine, screen_to_world as plain_screen_to_world, wheel_screen, world_to_screen as plain_world_to_screen, Camera, Viewport};
use geometry::{Affine, Point};
use serde_json::Value;

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn array<const N: usize>(value: &Value) -> [f64; N] {
    std::array::from_fn(|at| number(&value[at]))
}

fn camera(value: &Value) -> RotatedCamera {
    RotatedCamera { x: number(&value["x"]), y: number(&value["y"]), zoom: number(&value["zoom"]), rotation: number(&value["rotation"]) }
}

fn near(actual: &[f64], expected: &[f64]) {
    assert_eq!(actual.len(), expected.len());
    for (a, b) in actual.iter().zip(expected) {
        assert!((a - b).abs() <= 1e-6 * b.abs().max(1.0), "{actual:?} != {expected:?}");
    }
}

fn near_camera(actual: RotatedCamera, expected: RotatedCamera) {
    near(&[actual.x, actual.y, actual.zoom, actual.rotation], &[expected.x, expected.y, expected.zoom, expected.rotation]);
}

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

#[test]
fn screens_matrices_and_bounds_match_the_shared_cases() {
    for row in fixture()["views"].as_array().unwrap() {
        let (view, size) = (camera(&row["camera"]), array::<2>(&row["size"]));
        near(&view_matrix(&view, size), &array::<6>(&row["matrix"]));
        near(&view_quad(&view, size).concat(), &(0..4).flat_map(|at| array::<2>(&row["quad"][at])).collect::<Vec<_>>());
        near(&visible_bounds(&view, size), &array::<4>(&row["bounds"]));
        for (point, screen) in row["points"].as_array().unwrap().iter().zip(row["screens"].as_array().unwrap()) {
            near(&world_to_screen(&view, size, array(point)), &array::<2>(screen));
            near(&screen_to_world(&view, size, array(screen)), &array::<2>(point));
            let [a, b, c, d, e, f] = inverse_view_matrix(&view, size);
            let [x, y] = array::<2>(screen);
            near(&[a * x + c * y + e, b * x + d * y + f], &array::<2>(point));
        }
    }
}

#[test]
fn anchored_moves_and_gestures_match_the_shared_cases() {
    let fixture = fixture();
    for row in fixture["anchored"].as_array().unwrap() {
        let (view, size) = (camera(&row["camera"]), array::<2>(&row["size"]));
        let next = match row["op"].as_str().unwrap() {
            "zoom" => zoom_at(&view, size, array(&row["anchor"]), number(&row["zoom"])),
            "wheel" => wheel_at(&view, size, array(&row["anchor"]), number(&row["deltaY"])),
            "rotate" => rotate_about(&view, size, array(&row["anchor"]), number(&row["rotation"])),
            _ => pinch(&view, size, number(&row["scale"]), array(&row["centroid"]), array(&row["pan"]), number(&row["turn"])),
        };
        near_camera(next, camera(&row["expected"]));
    }
    for row in fixture["gestures"].as_array().unwrap() {
        let next = apply_gesture(&camera(&row["camera"]), array(&row["size"]), array(&row["matrix"]), array(&row["from"]), array(&row["to"])).unwrap();
        near_camera(next, camera(&row["expected"]));
    }
    let chain = &fixture["chain"];
    let (start, size) = (camera(&chain["camera"]), array::<2>(&chain["size"]));
    let stepped = chain["steps"].as_array().unwrap().iter().fold(start, |view, step| apply_gesture(&view, size, array(&step["matrix"]), array(&step["from"]), array(&step["to"])).unwrap());
    near_camera(stepped, camera(&chain["expected"]));
    near_camera(apply_gesture(&start, size, array(&chain["total"]), array(&chain["from"]), array(&chain["to"])).unwrap(), stepped);
    for row in fixture["refused"].as_array().unwrap() {
        assert_eq!(apply_gesture(&start, size, array(&row["matrix"]), [1.0, 2.0], [3.0, 4.0]), None, "{row}");
    }
}

#[test]
fn an_unusable_zoom_counts_as_one() {
    let (size, whole) = ([800.0, 600.0], RotatedCamera { x: 10.0, y: -20.0, zoom: 1.0, rotation: 30.0 });
    let stored: Vec<f64> = fixture()["unusableZooms"].as_array().unwrap().iter().map(number).collect();
    for zoom in stored.into_iter().chain([f64::NAN, f64::INFINITY]) {
        let broken = RotatedCamera { zoom, ..whole };
        assert_eq!(view_matrix(&broken, size), view_matrix(&whole, size));
        assert_eq!(inverse_view_matrix(&broken, size), inverse_view_matrix(&whole, size));
        assert_eq!(world_to_screen(&broken, size, [3.0, 4.0]), world_to_screen(&whole, size, [3.0, 4.0]));
        assert_eq!(wheel_at(&broken, size, [100.0, 50.0], -1.0), wheel_at(&whole, size, [100.0, 50.0], -1.0));
        assert_eq!(rotate_about(&broken, size, [100.0, 50.0], 45.0), rotate_about(&whole, size, [100.0, 50.0], 45.0));
        let gesture = |camera: &RotatedCamera| apply_gesture(camera, size, [2.0, 0.0, 0.0, 2.0, 0.0, 0.0], [1.0, 2.0], [2.0, 4.0]);
        assert_eq!(gesture(&broken), gesture(&whole));
    }
}

#[test]
fn turns_and_fits_match_the_shared_cases() {
    let fixture = fixture();
    for row in fixture["turns"].as_array().unwrap() {
        near(&[normalise_rotation(number(&row["value"]))], &[number(&row["normalised"])]);
        assert_eq!(snap_rotation(number(&row["value"])), number(&row["snapped"]), "{row}");
    }
    for row in fixture["fits"].as_array().unwrap() {
        near_camera(fit_rotated(array(&row["bounds"]), array(&row["size"]), number(&row["padding"]), array(&row["insets"]), number(&row["rotation"])).unwrap(), camera(&row["expected"]));
    }
    assert_eq!(fit_rotated([1.0, 0.0, 0.0, 1.0], [800.0, 600.0], 0.0, [0.0; 4], 0.0), None);
    assert_eq!(reset_rotation(&RotatedCamera { x: 1.0, y: 2.0, zoom: 3.0, rotation: 30.0 }), RotatedCamera { x: 1.0, y: 2.0, zoom: 3.0, rotation: 0.0 });
}

#[test]
fn upright_it_is_exactly_the_plain_camera() {
    for at in 0..200_u32 {
        let step = f64::from(at);
        let plain = Camera { x: (step * 37.91) % 1013.0 - 500.0, y: (step * 91.73) % 787.0 - 390.0, zoom: 0.05 + ((step * 0.3137) % 31.0) };
        let turned = RotatedCamera { x: plain.x, y: plain.y, zoom: plain.zoom, rotation: 0.0 };
        let viewport = Viewport { width: 801 + at, height: 599, dpr: 1.0 };
        let size = [f64::from(viewport.width), f64::from(viewport.height)];
        let point = [step * 3.3 - 100.0, 250.0 - step * 1.7];
        let screen = plain_world_to_screen(&plain, &viewport, Point::new(point[0], point[1]));
        assert_eq!(world_to_screen(&turned, size, point), [screen.x, screen.y]);
        let world = plain_screen_to_world(&plain, &viewport, Point::new(point[0], point[1]));
        assert_eq!(screen_to_world(&turned, size, point), [world.x, world.y]);
        assert_eq!(Affine::new(view_matrix(&turned, size)), camera_content_affine(&plain, &viewport));
        let mut wheeled = plain.clone();
        wheel_screen(&mut wheeled, &viewport, point[0], point[1], -1.0);
        assert_eq!(wheel_at(&turned, size, point, -1.0), RotatedCamera { x: wheeled.x, y: wheeled.y, zoom: wheeled.zoom, rotation: 0.0 });
    }
}
