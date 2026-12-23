//! ➕️ Repeated creation must always address distinct layers.
use semio_framework_test_fixtures::fixture_text;

#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_tool::initialize_appearance;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
#[allow(unused_imports)] use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_commands::add_layer::*;
#[test]
fn repeated_layer_creation_fixtures() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../➕️add-layer/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut document = DrawingSnapshot::default();
    for kind in fixture["kinds"].as_array().unwrap() {
        for _ in 0..fixture["repetitions"].as_u64().unwrap() {
            let layer = admitted_layer(&document, kind.as_str().unwrap()).unwrap();
            assert!(semio_s_artifact_draw_drawing_model::find_drawing_layer(&document, semio_s_artifact_draw_drawing_model::layer_id(&layer)).is_none());
            document.layers.push(layer);
        }
    }
    assert_eq!(document.layers.len(), 30);
}

#[test]
fn created_layers_have_the_shared_visible_appearance() {
    let cases:serde_json::Value=serde_json::from_str(fixture_text!("../../../../➕️add-layer/🧪️tests/🧫️fixtures/🎨️appearance/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let layer=admitted_layer(&DrawingSnapshot::default(),case["kind"].as_str().unwrap()).unwrap();
        let expected:semio_s_artifact_draw_drawing_model::DrawingAttributes=serde_json::from_value(case["attributes"].clone()).unwrap();
        assert_eq!(semio_s_artifact_draw_drawing_model::layer_base(&layer).attributes,expected,"{}",case["kind"]);
    }
}

#[test]
fn creation_keeps_explicit_paint() {
    let mut layer=semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Styled")).to_string().into()).expect("nonempty authored identity"), "Styled");
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).attributes.fill=Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid {color:[1.0,0.0,0.0,0.3]});
    let before=layer.clone();
    initialize_appearance(&mut layer);
    assert_eq!(layer,before);
}

fn admitted_layer(document:&semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot,kind:&str)->Result<semio_s_artifact_draw_drawing_model::DrawingLayerNode,semio_plugin::Fault>{let admission=semio_s_artifact_draw_drawing_editor::identity_test::operation();let mut observer=|_|true;let mut control=semio_framework_value::NativeEncodeControl::new(1024*1024,&mut observer);semio_s_artifact_draw_drawing_editor_commands::add_layer::build_layer(document,kind,&admission,&mut control)}

#[test]
fn an_unnamed_layer_is_named_by_its_kind_in_the_viewers_language() {
    use semio_s_artifact_draw_drawing_editor_interaction::terminology::{layer_display_name, DrawingPlayLabels};
    let document = semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot::default();
    for (kind, english, german) in [("shape:rect", "Rectangle", "Rechteck"), ("path", "Path", "Pfad"), ("group", "Group", "Gruppe"), ("trace", "Trace", "Nachzeichnung")] {
        let mut layer = admitted_layer(&document, kind).expect("known layer kind");
        assert_eq!(semio_s_artifact_draw_drawing_model::layer_base(&layer).name.to_string(), "");
        assert_eq!(layer_display_name(&layer, &DrawingPlayLabels::NATIVE_EN), english);
        assert_eq!(layer_display_name(&layer, &DrawingPlayLabels::NATIVE_DE), german);
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).name = "Roof".into();
        assert_eq!(layer_display_name(&layer, &DrawingPlayLabels::NATIVE_DE), "Roof");
    }
}
