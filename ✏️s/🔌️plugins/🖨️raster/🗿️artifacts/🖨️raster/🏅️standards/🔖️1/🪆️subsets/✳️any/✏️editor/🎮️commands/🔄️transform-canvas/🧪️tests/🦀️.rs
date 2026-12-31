//! 🧪️ The shared canvas table: every operation leaves the listed rectangle, placement and guides, and its inverse restores
//! the old ones.
use crate::transform_canvas::{canvas_affine, mutations, placed, placed_guides, TransformCanvas};
use crate::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{create_group_layer, create_pixel_layer, RasterCanvas, RasterGuide, RasterGuideAxis, RasterLayerNode, RasterTransform};
use serde_json::Value;

fn numbers(value: &Value) -> [f64; 6] {
    std::array::from_fn(|at| value[at].as_f64().expect("number"))
}

fn canvas(value: &Value) -> RasterCanvas {
    RasterCanvas { x: value["x"].as_f64().unwrap(), y: value["y"].as_f64().unwrap(), width: value["width"].as_u64().unwrap() as u32, height: value["height"].as_u64().unwrap() as u32 }
}

fn guides(value: &Value) -> Vec<RasterGuide> {
    value.as_array().unwrap().iter().map(|guide| RasterGuide { axis: if guide["axis"] == "vertical" { RasterGuideAxis::Vertical } else { RasterGuideAxis::Horizontal }, position: guide["position"].as_f64().unwrap() }).collect()
}

#[test]
fn canvas_operations_match_the_shared_table() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let (before, placement) = (canvas(&fixture["canvas"]), RasterTransform::from_affine(numbers(&fixture["placement"])));
    for case in fixture["cases"].as_array().unwrap() {
        let operation = case["operation"].as_str().unwrap();
        let (matrix, after) = canvas_affine(operation, before).unwrap();
        assert_eq!(after, canvas(&case["canvas"]), "{operation}");
        assert_eq!(placed(matrix, &placement), RasterTransform::from_affine(numbers(&case["placement"])), "{operation}");
        assert_eq!(placed_guides(matrix, &guides(&fixture["guides"])), guides(&case["guides"]), "{operation}");
    }
}

#[test]
fn an_unknown_canvas_operation_is_refused() {
    assert_eq!(canvas_affine("skew", RasterCanvas::default()).unwrap_err(), "raster.transform.invalid");
}

#[test]
fn canvas_operations_refuse_any_locked_nested_layer() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["locks"].as_array().unwrap() {
        let mut group = create_group_layer();
        let mut child = create_pixel_layer("child", 1, 1);
        if let RasterLayerNode::Pixel { locked, .. } = &mut child { *locked = case["child"].as_bool().unwrap(); }
        if let RasterLayerNode::Group { locked, children, .. } = &mut group {
            *locked = case["group"].as_bool().unwrap();
            children.push(child);
        }
        let mut snapshot = RasterSnapshot::default();
        snapshot.layers.push(group);
        let result = mutations(&TransformCanvas { operation: "rotateClockwise".into() }, &snapshot);
        assert_eq!(result.is_err(), case["refused"].as_bool().unwrap());
        if let Err(error) = result { assert_eq!(error, "raster-layer-locked"); }
    }
}
