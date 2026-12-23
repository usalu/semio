use super::*;

#[test]
fn preview_text_keeps_authored_baseline_family_and_affine() {
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../🖍️drawing/🧪️tests/🧫️fixtures/text-preview.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in fixture.get("cases").unwrap().as_array().unwrap() {
        let layer = preview_text_layer(row).unwrap();
        assert_eq!(layer.get("x").and_then(|v| v.as_f64()), row.get("x").and_then(|v| v.as_f64()));
        assert_eq!(layer.get("y").unwrap().as_f64().unwrap() + row.get("size").unwrap().as_f64().unwrap(), row.get("y").unwrap().as_f64().unwrap());
        let text = layer.get("text").unwrap();
        assert_eq!(text.get("content"), row.get("content"));
        assert_eq!(text.get("fontFamily"), row.get("family"));
        assert_eq!(text.get("size").and_then(|v| v.as_f64()), row.get("size").and_then(|v| v.as_f64()));
    }
    let unknown = semio_framework_pack_json::parse(r#"{"x":0,"y":0,"size":12,"content":"x","family":"Unknown"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let missing = semio_framework_pack_json::parse(r#"{"x":0,"y":0,"size":12,"content":"x"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert!(preview_text_layer(&unknown).is_none());
    assert!(preview_text_layer(&missing).is_none());
}

#[test]
fn preview_text_handle_preserves_kernel_content_and_transform() {
    use semio_os_flow::{DrawingFontFamily, DrawingKernel};
    let handle = semio_os_flow::with_drawing_kernel(|kernel| {
        let text = kernel.text(12.0, 24.0, "Maß & <قطعة> 𐐷", 16.0, DrawingFontFamily::KellySlab).unwrap();
        Ok(kernel.translate(&text, 5.0, 6.0).unwrap())
    }).unwrap();
    read_from_owner(handle.as_str());
    let layers = scene_layers_from_drawing_handle(handle.as_str(), "text");
    assert_eq!(layers.len(), 1);
    assert_eq!(layers[0].get("x").and_then(|v| v.as_f64()), Some(12.0));
    assert_eq!(layers[0].get("y").and_then(|v| v.as_f64()), Some(8.0));
    assert_eq!(layers[0].get("text").and_then(|v| v.get("content")).and_then(|v| v.as_str()), Some("Maß & <قطعة> 𐐷"));
    assert_eq!(layers[0].get("text").and_then(|v| v.get("fontFamily")).and_then(|v| v.as_str()), Some("Kelly Slab"));
    let matrix = layers[0].get("transform").and_then(|v| v.as_array()).unwrap();
    assert_eq!(matrix.iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>(), vec![1.0, 0.0, 0.0, 1.0, 5.0, 6.0]);
    semio_os_flow::dispose_drawing(handle.as_str());
}

#[test]
fn received_text_layer_keeps_original_unicode_affine_and_style() {
    use semio_framework_value::DslValue;
    let vector = |values: &[f64]| DslValue::Array(values.iter().copied().map(DslValue::float).collect());
    let stroke = DslValue::object([
        ("cap".into(), DslValue::String("round".into())),
        ("join".into(), DslValue::String("bevel".into())),
        ("dash".into(), vector(&[4.0, 2.5])),
        ("color".into(), vector(&[0.0, 0.5, 1.0, 1.0])),
        ("width".into(), DslValue::float(1.25)),
    ]);
    let body = DslValue::object([
        ("content".into(), DslValue::String("Grüße 東京 🐈\nA&B".into())),
        ("family".into(), DslValue::String("Noto Emoji".into())),
        ("fill".into(), vector(&[0.5, 0.0, 0.25, 1.0])),
        ("opacity".into(), DslValue::float(0.75)),
        ("size".into(), DslValue::float(14.0)),
        ("stroke".into(), stroke),
        ("transform".into(), vector(&[1.0, -0.5, 2.0, 1.5, 7.0, -9.0])),
        ("x".into(), DslValue::float(10.0)),
        ("y".into(), DslValue::float(20.0)),
    ]);
    let handle = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let evaluation = format!(r#"{{"visible":{{"out":{{"$schema":"draw.drawing","handle":"{handle}","kind":"text","projection":"unsupported"}}}}}}"#);
    let absent = evaluated_drawing_layers_with_text("{}", "preview", |_| Some(&body));
    assert!(absent.is_empty(), "a reply cannot introduce a drawing absent from the evaluation");
    let mut lookups = 0;
    let layers = evaluated_drawing_layers_with_text(&evaluation, "preview", |candidate| {
        lookups += 1;
        (candidate == handle).then_some(&body)
    });
    assert_eq!(lookups, 1);
    let [layer] = layers.as_slice() else { panic!("expected exactly one accepted drawing") };
    let field = |key| layer.get(key).unwrap();
    assert_eq!(field("id").as_str().unwrap(), format!("preview-{handle}-0"));
    assert_eq!(field("y").as_f64(), Some(6.0));
    assert_eq!(field("opacity").as_f64(), Some(0.75));
    assert_eq!(field("text").get("content").and_then(|v| v.as_str()), Some("Grüße 東京 🐈\nA&B"));
    assert_eq!(field("text").get("fontFamily").and_then(|v| v.as_str()), Some("Noto Emoji"));
    assert_eq!(field("transform").as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>(), [1.0, -0.5, 2.0, 1.5, 7.0, -9.0]);
    assert_eq!(field("stroke").get("width").and_then(|v| v.as_f64()), Some(1.25));
    assert_eq!(field("stroke").get("cap").and_then(|v| v.as_str()), Some("round"));
    assert_eq!(field("stroke").get("join").and_then(|v| v.as_str()), Some("bevel"));
    assert_eq!(field("stroke").get("dash").and_then(|v| v.as_array()).map(|dash| dash.iter().filter_map(|v| v.as_f64()).collect::<Vec<_>>()), Some(vec![4.0, 2.5]));
    assert_eq!(field("fill").get("color").unwrap().as_array().unwrap()[2].as_f64(), Some(0.25));
}

/// 🖍️ The preview lowers authored drawing primitives to the shared canvas path vocabulary.
#[test]
fn preview_primitives_use_drawing_kernel_paths() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🧫️fixtures/🖍️preview-primitives.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("preview primitive fixture");
    for row in fixture.get("rows").and_then(|rows| rows.as_array()).expect("primitive rows") {
        let actual = path_segments_from_node(row.get("node").expect("drawing node"));
        let expected = row.get("segments").and_then(|segments| segments.as_array()).expect("expected segments");
        assert_eq!(&actual, expected, "{}", row.get("id").and_then(|id| id.as_str()).unwrap_or("primitive"));
    }
}

/// 🪟️ A real kernel rectangle reaches the preview as a path instead of an empty layer.
#[test]
fn preview_rect_handle_publishes_its_geometry() {
    use semio_os_flow::DrawingKernel;
    let handle = semio_os_flow::with_drawing_kernel(|kernel| Ok(kernel.rect(0.0, 0.0, 31.0, 10.0).expect("rectangle"))).expect("drawing kernel");
    read_from_owner(handle.as_str());
    let layers = scene_layers_from_drawing_handle(handle.as_str(), "preview");
    let fixture = semio_framework_pack_json::parse(include_str!("../🧫️fixtures/🖍️preview-primitives.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let row = fixture.get("rows").and_then(|rows| rows.as_array()).expect("rows").iter().find(|row| row.get("id").and_then(|id| id.as_str()) == Some("edited-31")).expect("edited width");
    assert_eq!(layers.len(), 1);
    assert_eq!(layers[0].get("segments"), row.get("segments"));
    semio_os_flow::dispose_drawing(handle.as_str());

    use semio_framework_pack_json::{Object, Value};
    use semio_os_flow::{encode_rectangle_projection, LineCap, LineJoin, RectangleStroke, RectangleView, StrokeDash};
    let missing_handle = "f".repeat(64);
    assert!(scene_layers_from_drawing_handle(&missing_handle, "preview").is_empty());
    let projection = encode_rectangle_projection(Some(RectangleView {
        x: 0.0, y: 0.0,
        width: row.get("bounds").unwrap().as_array().unwrap()[2].as_f64().unwrap(),
        height: row.get("bounds").unwrap().as_array().unwrap()[3].as_f64().unwrap(),
        fill: None,
        stroke: Some(RectangleStroke { cap: LineCap::Butt, color: [0.0, 0.0, 0.0, 1.0], dash: StrokeDash::default(), join: LineJoin::Miter, width: 1.0 }),
    }));
    let evaluation: Object = [
        ("$schema".into(), Value::from("draw.drawing")),
        ("handle".into(), Value::from(missing_handle)),
        ("projection".into(), Value::from(projection)),
    ].into_iter().collect();
    let portable = evaluated_drawing_layers(&semio_framework_pack_json::to_string(&Value::Object(evaluation)), "preview");
    assert_eq!(portable.len(), 1);
    assert_eq!(portable[0].get("segments"), row.get("segments"));
    assert_eq!(portable[0].get("stroke").and_then(|stroke| stroke.get("width")).and_then(Value::as_f64), Some(1.0));
}

/// 🔢️ Equality of fixture and layer values that reads every number as binary64.
fn same(layer: Option<&semio_framework_pack_json::Value>, expected: &semio_framework_pack_json::Value) -> bool {
    use semio_framework_pack_json::Value;
    let Some(layer) = layer else { return expected.is_null() };
    if let Some(number) = expected.as_f64() {
        return layer.as_f64() == Some(number);
    }
    if let Some(items) = expected.as_array() {
        return layer.as_array().is_some_and(|rows| rows.len() == items.len() && rows.iter().zip(items).all(|(row, item)| same(Some(row), item)));
    }
    if let Some(entries) = expected.as_object() {
        return layer.as_object().is_some_and(|rows| rows.iter().count() == entries.iter().count()) && entries.iter().all(|(key, value)| same(layer.get(key), value));
    }
    matches!((layer, expected), (Value::Null, Value::Null)) || layer == expected
}

/// 🖼️ Clip, fill rule, opacity, stroke and an absent fill survive the projection of kernel scene nodes and Text replies.
#[test]
fn scene_layers_match_the_shared_fixture() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🧫️fixtures/🖼️scene-layers/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let rows = |key| fixture.get(key).and_then(|rows| rows.as_array()).expect("rows");
    for case in rows("scene") {
        let layers = scene_layers_from_nodes(&[case.get("node").expect("node").clone()], "h", "preview");
        let layer = layers.first().expect("one layer");
        for (key, expected) in case.get("layer").and_then(|layer| layer.as_object()).expect("expected layer").iter() {
            assert!(same(layer.get(key), expected), "{:?} {key}", case.get("name"));
        }
    }
    for case in rows("replies") {
        let body = semio_framework_pack_json::to_dsl_value(case.get("body").expect("body"));
        let layer = received_text_layer("h", "preview", &body).expect("the reply keeps its text");
        for (key, expected) in case.get("layer").and_then(|layer| layer.as_object()).expect("expected layer").iter() {
            assert!(same(layer.get(key), expected), "{:?} {key}", case.get("name"));
        }
    }
}

/// 🧺️ Lists of drawings are read in index order and each node fault is shown once, where it began.
#[test]
fn evaluation_lists_and_faults_match_the_shared_fixture() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🧫️fixtures/🧺️evaluation-lists/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    for case in fixture.get("cases").and_then(|cases| cases.as_array()).expect("cases") {
        let evaluation = case.get("evaluation").expect("evaluation");
        let mut drawings = Vec::new();
        collect_evaluated_drawings(evaluation, &mut drawings);
        let handles: Vec<&str> = drawings.iter().map(|(handle, _)| *handle).collect();
        let expected: Vec<&str> = case.get("drawings").and_then(|rows| rows.as_array()).expect("drawings").iter().filter_map(|row| row.as_str()).collect();
        assert_eq!(handles, expected, "{:?}", case.get("name"));
        let faults: Vec<(String, String)> = evaluated_faults(evaluation).into_iter().map(|fault| (fault.node, fault.message)).collect();
        let expected: Vec<(String, String)> = case.get("faults").and_then(|rows| rows.as_array()).expect("faults").iter().map(|row| (row.get("node").and_then(|node| node.as_str()).unwrap_or_default().to_string(), row.get("message").and_then(|message| message.as_str()).unwrap_or_default().to_string())).collect();
        assert_eq!(faults, expected, "{:?}", case.get("name"));
        let shown = evaluated_drawing_layers(&semio_framework_pack_json::to_string(evaluation), "preview").iter().filter(|layer| layer.get("id").and_then(|id| id.as_str()).is_some_and(|id| id.starts_with("preview-fault-"))).count();
        assert_eq!(shown, faults.len(), "{:?}", case.get("name"));
    }
}

/// 📨️ Moves every page of one drawing from the owning store into the reader's cache, as the component boundary does.
fn read_from_owner(handle: &str) {
    let mut from = 0;
    while let Ok(page) = semio_os_flow::drawing_scene_page(handle, from) {
        match semio_os_flow::accept_drawing_scene_page(&page) {
            Some(next) => from = next,
            None => return,
        }
    }
}
