//! 📐️ Shared geometry fixtures for exact Bézier extrema and affine composition.
use super::*;
use semio_framework_test_fixtures::fixture_text;
#[test]
fn geometry_fixtures() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️geometry/📐️bounds/🔣️.json")).unwrap();
    for case in fixture["curves"].as_array().unwrap() {
        let points: [[f64; 2]; 4] = serde_json::from_value(case["points"].clone()).unwrap();
        let expected: [f64; 4] = serde_json::from_value(case["bounds"].clone()).unwrap();
        let actual = cubic_bounds(points);
        for i in 0..4 { assert!((actual[i] - expected[i]).abs() < 1e-9, "{case}"); }
    }
    for case in fixture["matrices"].as_array().unwrap() {
        let parent = serde_json::from_value(case["parent"].clone()).unwrap();
        let child = serde_json::from_value(case["child"].clone()).unwrap();
        let expected: [f64; 6] = serde_json::from_value(case["expected"].clone()).unwrap();
        assert_eq!(multiply(parent, child), expected);
    }
}

#[test]
fn path_editing_geometry_fixtures() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️geometry/✏️editing/🔣️.json")).unwrap();
    for case in fixture["splits"].as_array().unwrap() {
        let actual = super::split_cubic(serde_json::from_value(case["points"].clone()).unwrap(), case["t"].as_f64().unwrap());
        let expected: Option<[[[f64; 2]; 4]; 2]> = serde_json::from_value(case["expected"].clone()).unwrap();
        assert_eq!(actual, expected);
    }
    for case in fixture["inverses"].as_array().unwrap() {
        let actual = super::inverse(serde_json::from_value(case["matrix"].clone()).unwrap());
        if case["expected"].is_null() { assert!(actual.is_none()); } else { assert_eq!(actual.as_ref().unwrap().len(), case["expected"].as_array().unwrap().len()); for (value, expected) in actual.unwrap().iter().zip(case["expected"].as_array().unwrap()) { assert!((value-expected.as_f64().unwrap()).abs()<1e-12); } }
    }
}

#[test]
fn derived_artboard_follows_the_measured_text_rectangle() {
    let identity=semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("label".to_string().into()).expect("nonempty authored identity");
    let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_text_layer(identity,"label");
    let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Text(text)=&mut layer else {unreachable!()};
    (text.x,text.y)=(10.0,20.0);
    let id=text.base.id.to_string_owner();
    let mut document=semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot{layers:vec![layer].into(),..Default::default()};
    let measured=std::collections::BTreeMap::from([(id,[10.0,20.0,300.0,40.0])]);
    let board=resolve_drawing_artboard_measured(&document,&measured).unwrap();
    assert_eq!((board.width,board.height),(310.0,60.0));
    assert_ne!(resolve_drawing_artboard(&document).unwrap().width,310.0);
    document.artboard=Some(semio_s_artifact_draw_drawing_model::DrawingArtboard{width:64.0,height:48.0});
    assert_eq!(resolve_drawing_artboard_measured(&document,&measured).unwrap().width,64.0);
}
