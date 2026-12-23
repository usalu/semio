use super::commands::hardness::stepped_hardness;
use super::commands::zoom::{camera_patch, fit_zoom, ViewZoom};
use semio_s_artifact_raster_raster_editor_modes::modes::edit::windows::composite::config::RasterCompositeWindowConfig;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;

fn fixture() -> serde_json::Value { serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap() }
fn number(value: &serde_json::Value) -> f64 { value.as_f64().unwrap() }
fn close(left: f64, right: f64) -> bool { (left - right).abs() < 1e-9 }

#[test]
fn hardness_steps_on_the_tenth_grid() {
    for case in fixture()["hardness"].as_array().unwrap() {
        assert!(close(stepped_hardness(number(&case["from"]), case["harder"].as_bool().unwrap()), number(&case["to"])), "{case}");
    }
}

#[test]
fn fit_and_relative_zoom_follow_the_neutral_cases() {
    let fixture = fixture();
    for case in fixture["fit"].as_array().unwrap() {
        let zoom = fit_zoom(number(&case["canvas"][0]), number(&case["canvas"][1]), number(&case["viewport"][0]), number(&case["viewport"][1]));
        assert!(close(zoom, number(&case["zoom"])), "{case}: {zoom}");
    }
    let document = RasterSnapshot::default();
    for case in fixture["zoom"].as_array().unwrap() {
        let mut current = RasterCompositeWindowConfig { camera_initialized: true, ..Default::default() };
        current.viewport.zoom = number(&case["from"]);
        for (zoom, key) in [(ViewZoom::In, "in"), (ViewZoom::Out, "out")] {
            let patch = camera_patch(zoom, &current, &document);
            assert!(close(patch.zoom.unwrap(), number(&case[key])), "{case}");
            assert_eq!((patch.x, patch.y), (None, None), "a placed camera keeps its centre");
        }
    }
}

#[test]
fn fit_and_an_unplaced_camera_start_at_the_canvas_centre() {
    let document = RasterSnapshot::default();
    let centre = (document.canvas.x + f64::from(document.canvas.width) / 2.0, document.canvas.y + f64::from(document.canvas.height) / 2.0);
    let current = RasterCompositeWindowConfig { viewport_width: 1048.0, viewport_height: 560.0, ..Default::default() };
    for zoom in [ViewZoom::In, ViewZoom::Fit] {
        let patch = camera_patch(zoom, &current, &document);
        assert_eq!((patch.x, patch.y, patch.camera_initialized), (Some(centre.0), Some(centre.1), Some(true)));
    }
}
