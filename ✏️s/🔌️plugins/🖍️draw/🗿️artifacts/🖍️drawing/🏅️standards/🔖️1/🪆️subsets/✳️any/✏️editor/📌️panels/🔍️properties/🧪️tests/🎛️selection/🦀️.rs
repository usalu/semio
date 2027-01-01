//! 🧪️ Language-neutral inspector journeys through the actual UI projection.
use semio_framework_test_fixtures::fixture_text;

#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::{selected_drawing_layers, layer_base};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, FillStyle, PathSegment};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
#[allow(unused_imports)] use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentity;
use semio_plugin::{Buildable, HasChildren};
#[allow(unused_imports)] use semio_plugin::BuiltNode;
#[allow(unused_imports)] use semio_plugin::TreeWindows;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_interaction::panels::properties::*;
use semio_s_artifact_draw_drawing_model::{create_drawing_shape_layer_rect, layer_base_mut};
use semio_plugin::{artifact_app_laws::project_and_retire_fixture_tree, built_to_component_tree, ViewModel};

/// 🪟️ A first paint tall enough that no section waits for the host to scroll to it.
fn tall_view(locale: semio_ui_locale::Locale) -> ViewModel {
    ViewModel { tree_viewport_rows: Some(128), ..ViewModel::new(locale, semio_ui_locale::Terminology::Native) }
}

/// 🪟️ The panel scrolled to the actions at its end.
fn arranging_view(locale: semio_ui_locale::Locale) -> ViewModel {
    ViewModel { tree_windows: vec![semio_plugin::TreeWindowRequest { body_key: DRAWING_PLAY_BODY_PROPERTIES.into(), node_key: "drawing-inspector.arrange".into(), open: Some(true), offset: 0, rows: 40 }], ..tall_view(locale) }
}

fn retire_inspector_view(view: ViewModel) {
    semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_wallet().close_owned(view);
}

#[test]
fn inspector_selection_fixtures() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../📌️panels/🔍️properties/🧪️tests/🧫️fixtures/🎛️selection/🔣️.json")).unwrap();
    let mut layer = create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Rectangle")).to_string().into()).expect("nonempty authored identity"), "Rectangle");
    layer_base_mut(&mut layer).id = "shape.a".into();
    let document = DrawingSnapshot { layers: vec![layer].into(), ..Default::default() };
    for case in fixture["cases"].as_array().unwrap() {
        let ids = case["selection"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        let tree = render(&document, &ids, &DrawingPlayLabels::NATIVE_EN, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
        let json = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
        let _: serde_json::Value = serde_json::from_str(&json).unwrap();
        for field in case["expectedFields"].as_array().unwrap() {
            assert!(json.contains(&format!("drawing-inspector.{}.input", field.as_str().unwrap())), "{}: {json}", case["name"]);
        }
        assert_eq!(json.contains("patchLayers"), !case["expectedFields"].as_array().unwrap().is_empty(), "{}: {json}", case["name"]);
        for command in case["expectedCommands"].as_array().into_iter().flatten() {
            assert!(json.contains(&format!("drawing-inspector.{}", command.as_str().unwrap())), "{}: {json}", case["name"]);
        }
    }
}

#[test]
fn inspector_stroke_controls_are_localized() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let layer = create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Rectangle")).to_string().into()).expect("nonempty authored identity"), "Rectangle");
    let id = layer_base(&layer).id.clone();
    let document = DrawingSnapshot { layers: vec![layer].into(), ..Default::default() };
    let view = tall_view(semio_ui_locale::Locale::En);
    for labels in [&DrawingPlayLabels::NATIVE_EN, &DrawingPlayLabels::NATIVE_DE] {
        let tree = render(&document, &[id.to_string_owner()], labels, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
        let json = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
        for label in [labels.stroke_cap, labels.stroke_join, labels.stroke_dash, labels.cap_square, labels.join_bevel, labels.fill_rule, labels.fill_evenodd, labels.fill_nonzero] {
            assert!(json.contains(label.as_str()), "missing {}", label.as_str());
        }
    }
}

#[test]
fn inspector_path_nodes_publish_localized_edit_actions() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Curve")).to_string().into()).expect("nonempty authored identity"), "Curve", vec![PathSegment::Move { to: [0.0, 0.0] }, PathSegment::Cubic { ctrl1: [0.0, 12.0], ctrl2: [12.0, 12.0], to: [12.0, 0.0] }, PathSegment::Line { to: [12.0,12.0] }, PathSegment::Move { to: [20.0,20.0] }, PathSegment::Line { to: [30.0,30.0] }].into());
    layer_base_mut(&mut layer).id = "path".into();
    let mut document = DrawingSnapshot { layers: vec![layer].into(), ..Default::default() };
    let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    for labels in [&DrawingPlayLabels::NATIVE_EN, &DrawingPlayLabels::NATIVE_DE] {
        let mut json = String::new();
        for offset in 0..5 {
            let request = |node_key: String, offset, rows| semio_plugin::TreeWindowRequest { body_key: DRAWING_PLAY_BODY_PROPERTIES.into(), node_key, open: Some(true), offset, rows };
            let opened = format!("drawing-inspector.nodes{}drawing-inspector.node.{offset}", semio_ui_contract::TREE_WINDOW_PATH_SEPARATOR);
            let paged = ViewModel { tree_windows: vec![request("drawing-inspector.nodes".into(), offset, 1), request(opened, 0, 32)], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
            let tree = render(&document, &["path".into()], labels, &TreeWindows::for_body(&paged, DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
            json.push_str(&project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap());
            retire_inspector_view(paged);
        }
        for id in ["node.0.anchor.x", "node.1.control1.x", "node.1.control2.y", "node.1.split", "node.0.reverse"] { assert!(json.contains(id), "missing {id}"); }
        assert!(json.contains("editPath"));
        assert!(json.contains(labels.nodes.as_str()));
        for id in ["node.1.convert.line","node.2.convert.cubic"] { assert!(json.contains(id),"missing {id}"); }
        assert!(json.contains(labels.curve_segment.as_str()));
        assert!(json.contains(labels.straighten_segment.as_str()));
        assert!(json.contains("node.2.join"));
        assert!(json.contains(labels.join_contour.as_str()));
    }
    layer_base_mut(&mut document.layers[0]).locked = true;
    let tree = render(&document, &["path".into()], &DrawingPlayLabels::NATIVE_EN, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
    let json = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
    assert!(!json.contains("node.1.split"));
    assert!(!json.contains("node.1.convert"));
    assert!(!json.contains("node.2.join"));
}

fn inspector_input_rows(node: &serde_json::Value, output: &mut Vec<serde_json::Value>) {
    let children = node["children"].as_array().unwrap();
    let inputs = children.iter().filter(|child| matches!(child["component"]["type"].as_str(), Some("input" | "select")))
        .map(|child| child["key"].as_str().unwrap().strip_prefix("drawing-inspector.").unwrap()).collect::<Vec<_>>();
    if !inputs.is_empty() {
        output.push(serde_json::json!({"id":node["key"].as_str().unwrap().strip_prefix("drawing-inspector.").unwrap(),"inputs":inputs}));
    }
    for child in children { inspector_input_rows(child, output); }
}

#[test]
fn node_coordinates_are_grouped_into_readable_pairs() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../📌️panels/🔍️properties/🧪️tests/🧫️fixtures/🎛️node-rows/🔣️.json")).unwrap();
    let segments: Vec<PathSegment> = serde_json::from_value(fixture["segments"].clone()).unwrap();
    for labels in [&DrawingPlayLabels::NATIVE_EN, &DrawingPlayLabels::NATIVE_DE] {
        for disabled in [false, true] {
            let mut actual = Vec::new();
            for (index, segment) in segments.iter().enumerate() {
                let row = node_row(&TreeWindows::unhosted(), "path", index, segment, None, disabled, true, labels).unwrap();
                let json = project_and_retire_fixture_tree(built_to_component_tree(row)).unwrap();
                inspector_input_rows(&serde_json::from_str(&json).unwrap(), &mut actual);
            }
            assert_eq!(serde_json::Value::Array(actual), fixture["rows"]);
        }
    }
}

#[test]
fn gradient_coordinates_and_stops_have_labeled_rows() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../📌️panels/🔍️properties/🧪️tests/🧫️fixtures/🎨️fill-rows/🔣️.json")).unwrap();
    for labels in [&DrawingPlayLabels::NATIVE_EN, &DrawingPlayLabels::NATIVE_DE] {
        for disabled in [false, true] {
            for case in fixture["cases"].as_array().unwrap() {
                let fill: FillStyle = serde_json::from_value(case["fill"].clone()).unwrap();
                let row = paint_controls(PaintSlot::Fill, "path", Some(&fill), disabled, labels).unwrap();
                let json = project_and_retire_fixture_tree(built_to_component_tree(row)).unwrap();
                let mut actual = Vec::new();
                inspector_input_rows(&serde_json::from_str(&json).unwrap(), &mut actual);
                assert_eq!(serde_json::Value::Array(actual), case["rows"]);
                let stop = semio_s_artifact_draw_drawing_model::fill::stops(&fill).first().unwrap();
                let row = stop_row(PaintSlot::Fill, "path", 0, stop, true, disabled, labels).unwrap();
                let json = project_and_retire_fixture_tree(built_to_component_tree(row)).unwrap();
                let mut actual = Vec::new();
                inspector_input_rows(&serde_json::from_str(&json).unwrap(), &mut actual);
                assert_eq!(serde_json::Value::Array(actual), fixture["stopRows"]);
            }
        }
    }
}

#[test]
fn inspector_exposes_localized_shape_conversion_only_for_editable_shapes() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut layer=create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Shape")).to_string().into()).expect("nonempty authored identity"), "Shape");
    layer_base_mut(&mut layer).id="shape".into();
    let mut document=DrawingSnapshot { layers:vec![layer].into(),..Default::default() };
    let view=ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    for labels in [&DrawingPlayLabels::NATIVE_EN,&DrawingPlayLabels::NATIVE_DE] {
        let tree=render(&document,&["shape".into()],labels,&TreeWindows::for_body(&view,DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
        let json=project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
        assert!(json.contains(labels.convert_to_path.as_str()));
        assert!(json.contains("toPath"));
    }
    layer_base_mut(&mut document.layers[0]).locked=true;
    let tree=render(&document,&["shape".into()],&DrawingPlayLabels::NATIVE_EN,&TreeWindows::for_body(&view,DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
    let json=project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
    assert!(!json.contains("toPath"));
}

#[test]
fn inspector_offers_document_images_as_editable_pattern_fills() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../📌️panels/🔍️properties/🧪️tests/🧫️fixtures/🎛️selection/pattern.json")).unwrap();
    let asset = fixture["image"]["key"].as_str().unwrap();
    let rgba: [u8; 4] = serde_json::from_value(fixture["image"]["rgba"].clone()).unwrap();
    let mut shape = create_drawing_shape_layer_rect(DrawingIdentity::admit("pattern-target".to_string().into()).unwrap(), "Pattern target");
    let id = layer_base(&shape).id.to_string_owner();
    let source = semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(1, 1, vec![rgba]).unwrap();
    let mut document = DrawingSnapshot::default();
    document.assets.insert(asset, source);
    let view = ViewModel {
        tree_windows: vec![semio_plugin::TreeWindowRequest { body_key: DRAWING_PLAY_BODY_PROPERTIES.into(), node_key: "drawing-inspector.fill.pattern".into(), open: Some(true), offset: 0, rows: 4 }],
        ..tall_view(semio_ui_locale::Locale::En)
    };
    for case in fixture["cases"].as_array().unwrap() {
        layer_base_mut(&mut shape).locked = case["locked"].as_bool().unwrap();
        document.layers = vec![shape.clone()].into();
        let tree = render(&document, &[id.clone()], &DrawingPlayLabels::NATIVE_EN, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
        let json = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
        let shown = case["showPattern"].as_bool().unwrap();
        assert_eq!(json.contains("drawing-inspector.fill.pattern.0.apply"), shown);
        assert_eq!(json.contains(asset), shown);
    }
    let replacement = &fixture["replacement"];
    let key = replacement["key"].as_str().unwrap();
    let rgba: [u8; 4] = serde_json::from_value(replacement["rgba"].clone()).unwrap();
    let [width, height]: [f64; 2] = serde_json::from_value(replacement["tile"].clone()).unwrap();
    let alternate = semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(1, 1, vec![rgba]).unwrap();
    document.assets.insert(key, alternate);
    let base = layer_base_mut(&mut shape);
    base.locked = false;
    base.attributes.fill = Some(semio_s_artifact_draw_drawing_model::FillStyle::Pattern {
        asset: asset.into(), width, height, transform: [1.0, 0.0, 0.0, 1.0, 5.0, 8.0], opacity: Some(0.5),
    });
    document.layers = vec![shape].into();
    let tree = render(&document, &[id], &DrawingPlayLabels::NATIVE_EN, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
    let json = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
    assert!(json.contains(DrawingPlayLabels::NATIVE_EN.pattern_current.as_str()));
    assert!(!json.contains("drawing-inspector.fill.pattern.0.apply"));
    assert!(json.contains("drawing-inspector.fill.pattern.1.apply"));
    assert!(json.contains(&format!("\"asset\":\"{key}\"")));
    assert!(json.contains(&format!("\"width\":{width}")));
    assert!(json.contains(&format!("\"height\":{height}")));
}

#[test]
fn inspector_routes_enabled_stroke_paint_independently_of_fill() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../📌️panels/🔍️properties/🧪️tests/🧫️fixtures/🎛️selection/stroke-paint.json")).unwrap();
    let asset = fixture["asset"]["key"].as_str().unwrap();
    let rgba: [u8; 4] = serde_json::from_value(fixture["asset"]["rgba"].clone()).unwrap();
    let picture = semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(1, 1, vec![rgba]).unwrap();
    let mut document = DrawingSnapshot::default();
    document.assets.insert(asset, picture);
    let mut layer = create_drawing_shape_layer_rect(DrawingIdentity::admit("stroke-target".to_string().into()).unwrap(), "Stroke target");
    let id = layer_base(&layer).id.to_string_owner();
    for (locale, labels) in [(semio_ui_locale::Locale::En, &DrawingPlayLabels::NATIVE_EN), (semio_ui_locale::Locale::De, &DrawingPlayLabels::NATIVE_DE)] {
        let view = ViewModel {
            tree_windows: vec![semio_plugin::TreeWindowRequest { body_key: DRAWING_PLAY_BODY_PROPERTIES.into(), node_key: "drawing-inspector.stroke.pattern".into(), open: Some(true), offset: 0, rows: 4 }],
            ..tall_view(locale)
        };
        for case in fixture["cases"].as_array().unwrap() {
            let base = layer_base_mut(&mut layer);
            base.locked = case["locked"].as_bool().unwrap();
            let mut stroke = fixture["stroke"].clone();
            if case["gradient"] == true { stroke["paint"] = fixture["gradient"].clone(); }
            base.attributes.stroke = (case["enabled"] == true).then(|| serde_json::from_value(stroke).unwrap());
            document.layers = vec![layer.clone()].into();
            let tree = render(&document, &[id.clone()], labels, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
            let projection = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
            assert!(projection.contains("drawing-inspector.fill.type"));
            assert!(projection.contains("editFill"));
            for (key, expected) in [("drawing-inspector.stroke.paint.type", "controls"), ("drawing-inspector.stroke.paint.stop.0.color", "stops"), ("drawing-inspector.stroke.pattern.0.apply", "pattern")] {
                assert_eq!(projection.contains(key), case[expected].as_bool().unwrap(), "{key}: {case}");
            }
            assert_eq!(projection.contains("editStrokePaint"), case["controls"].as_bool().unwrap());
        }
        retire_inspector_view(view);
    }
}

#[test]
fn gradient_inspector_projects_type_coordinates_and_stops() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut layer = create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Gradient")).to_string().into()).expect("nonempty authored identity"), "Gradient");
    layer_base_mut(&mut layer).attributes.fill = semio_s_artifact_draw_drawing_model::fill::edit_fill(None,&semio_s_artifact_draw_drawing_model::fill::FillEdit::Type { value: semio_s_artifact_draw_drawing_model::fill::FillType::LinearGradient }).unwrap();
    let id = layer_base(&layer).id.clone();
    let mut document = DrawingSnapshot { layers: vec![layer].into(), ..Default::default() };
    let view = tall_view(semio_ui_locale::Locale::En);
    for labels in [&DrawingPlayLabels::NATIVE_EN,&DrawingPlayLabels::NATIVE_DE] {
        let tree = render(&document,&[id.to_string_owner()],labels,&TreeWindows::for_body(&view,DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
        let json = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
        for control in ["fill.type","fill.x1","fill.x2","fill.stop.0.color","fill.stop.1.alpha","fill.stop.1.offset","fill.add"] { assert!(json.contains(control),"missing {control}"); }
        assert!(json.contains(labels.gradient_stops.as_str()));
        assert!(json.contains("editFill"));
    }
    layer_base_mut(&mut document.layers[0]).locked = true;
    let tree = render(&document,&[id.to_string_owner()],&DrawingPlayLabels::NATIVE_EN,&TreeWindows::for_body(&view,DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
    let json = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
    assert!(!json.contains("fill.add"));
}

#[test]
fn inspector_controls_bind_the_events_the_host_dispatches() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    fn check(node: &serde_json::Value, events: &serde_json::Value, held: &serde_json::Value, count: &mut usize) {
        if let Some(expected) = node["component"]["type"].as_str().and_then(|kind| events.get(kind)) {
            let change = serde_json::Value::from("change");
            let expected = if held.as_array().unwrap().iter().any(|field| node["key"].as_str().is_some_and(|key| key.ends_with(&format!(".{}.input", field.as_str().unwrap())))) { &change } else { expected };
            let bindings = node["bindings"].as_array().unwrap();
            assert!(bindings.iter().any(|binding| &binding["trigger"] == expected), "{} needs {}: {}", node["key"], expected, node);
            assert!(node["accessibility"]["label"].as_str().is_some_and(|label| !label.is_empty()), "{} has no accessible name", node["key"]);
            *count += 1;
        }
        for child in node["children"].as_array().unwrap() { check(child, events, held, count); }
    }
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../📌️panels/🔍️properties/🧪️tests/🧫️fixtures/🎛️selection/🔣️.json")).unwrap();
    let mut layer = semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Curve")).to_string().into()).expect("nonempty authored identity"), "Curve", vec![PathSegment::Move { to: [0.0,0.0] },PathSegment::Cubic { ctrl1: [0.0,12.0],ctrl2: [12.0,12.0],to: [12.0,0.0] }].into());
    layer_base_mut(&mut layer).attributes.fill = semio_s_artifact_draw_drawing_model::fill::edit_fill(None,&semio_s_artifact_draw_drawing_model::fill::FillEdit::Type { value: semio_s_artifact_draw_drawing_model::fill::FillType::LinearGradient }).unwrap();
    let id = layer_base(&layer).id.clone();
    let document = DrawingSnapshot { layers: vec![layer].into(), ..Default::default() };
    let view = ViewModel { tree_viewport_rows: Some(128), tree_windows: vec![semio_plugin::TreeWindowRequest { body_key: DRAWING_PLAY_BODY_PROPERTIES.into(), node_key: "drawing-inspector.nodes".into(), open: Some(true), offset: 0, rows: 2 }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    for labels in [&DrawingPlayLabels::NATIVE_EN,&DrawingPlayLabels::NATIVE_DE] {
        let tree = render(&document,&[id.to_string_owner()],labels,&TreeWindows::for_body(&view,DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
        let projection = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
        let json = serde_json::from_str(&projection).unwrap();
        let mut count = 0;
        check(&json,&fixture["controlEvents"],&fixture["held"],&mut count);
        assert!(count >= 30,"missing inspector controls: {count}");
    }
    retire_inspector_view(view);
    use semio_plugin::plugin_app_close_prelude::{built_node_pages_are_terminal_empty, close_built_node_page_one};
    for _ in 0..10_000 {
        if close_built_node_page_one() {
            break;
        }
    }
    assert!(built_node_pages_are_terminal_empty());
}

#[test]
fn text_inspector_is_multiline_localized_and_commits_on_blur() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let layer = semio_s_artifact_draw_drawing_model::create_drawing_text_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Text")).to_string().into()).expect("nonempty authored identity"), "Text");
    let id = layer_base(&layer).id.clone();
    let document = DrawingSnapshot { layers: vec![layer].into(), ..Default::default() };
    let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    for labels in [&DrawingPlayLabels::NATIVE_EN, &DrawingPlayLabels::NATIVE_DE] {
        let tree = render(&document, &[id.to_string_owner()], labels, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
        let json = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
        for value in [labels.text_content.as_str(), labels.text_size.as_str(), "textContent", "textSize", "longText", "blur", "patchLayers"] { assert!(json.contains(value), "missing {value}: {json}"); }
    }
}

#[test]
fn fill_rule_inspector_preserves_choice_mixed_state_and_lock() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    fn control(node:&serde_json::Value)->Option<&serde_json::Value> {
        if node["key"]=="drawing-inspector.fillRule.input" {return Some(node);}
        node["children"].as_array()?.iter().find_map(control)
    }
    fn disabled(node:&BuiltNode)->Option<bool> {
        if node.key.as_str()=="drawing-inspector.fillRule.input" {return Some(node.disabled);}
        node.children.iter().find_map(disabled)
    }
    let mut first=create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("First")).to_string().into()).expect("nonempty authored identity"), "First");
    let mut second=create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Second")).to_string().into()).expect("nonempty authored identity"), "Second");
    layer_base_mut(&mut first).id="first".into();
    layer_base_mut(&mut second).id="second".into();
    let mut document=DrawingSnapshot {layers:vec![first,second].into(),..Default::default()};
    let view=ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    for labels in [&DrawingPlayLabels::NATIVE_EN,&DrawingPlayLabels::NATIVE_DE] {
        for (rule,locked,value) in [(semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Evenodd,false,"evenodd"),(semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Nonzero,false,""),(semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Nonzero,true,"")] {
            layer_base_mut(&mut document.layers[1]).attributes.fill_rule=rule;
            layer_base_mut(&mut document.layers[1]).locked=locked;
            let tree=render(&document,&["first".into(),"second".into()],labels,&TreeWindows::for_body(&view,DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
            let actual_disabled=disabled(&tree);
            let projection=project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
            let node:serde_json::Value=serde_json::from_str(&projection).unwrap();
            let input=control(&node).expect("fill-rule select");
            assert_eq!(input["component"]["type"],"select");
            assert_eq!(input["component"]["value"],value);
            assert_eq!(actual_disabled,Some(locked));
            assert_eq!(input["accessibility"]["label"],labels.fill_rule.as_str());
            assert_eq!(input["component"]["items"].as_array().unwrap().len(),2);
            if value.is_empty() {assert_eq!(input["component"]["placeholder"],labels.mixed.as_str());}
        }
    }
}

#[test]
fn layer_stack_controls_are_localized_and_dispatch_semantic_operations() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut layer=create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Layer")).to_string().into()).expect("nonempty authored identity"), "Layer");
    layer_base_mut(&mut layer).id="layer".into();
    let document=DrawingSnapshot {layers:vec![layer].into(),..Default::default()};
    let view=arranging_view(semio_ui_locale::Locale::En);
    for labels in [&DrawingPlayLabels::NATIVE_EN,&DrawingPlayLabels::NATIVE_DE] {
        let tree=render(&document,&["layer".into()],labels,&TreeWindows::for_body(&view,DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
        let json=project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
        for text in [labels.bring_forward.as_str(),labels.send_backward.as_str(),"bringForward","sendBackward","editSelection"] {assert!(json.contains(text),"missing {text}: {json}");}
    }
}

#[test]
fn ungroup_control_appears_for_editable_groups_in_both_languages() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut group=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Group")).to_string().into()).expect("nonempty authored identity"), "Group");
    layer_base_mut(&mut group).id="group".into();
    let view=arranging_view(semio_ui_locale::Locale::En);
    for labels in [&DrawingPlayLabels::NATIVE_EN,&DrawingPlayLabels::NATIVE_DE] {for locked in [false,true] {
        layer_base_mut(&mut group).locked=locked;
        let document=DrawingSnapshot {layers:vec![group.clone()].into(),..Default::default()};
        let tree=render(&document,&["group".into()],labels,&TreeWindows::for_body(&view,DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
        let json=project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
        assert_eq!(json.contains(labels.ungroup.as_str()),!locked);
        assert_eq!(json.contains("drawing-inspector.ungroup"),!locked);
    }}
}

#[test]
fn group_isolation_inspector_exposes_localized_common_mixed_and_locked_states() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    fn control(node:&serde_json::Value)->Option<&serde_json::Value> {
        if node["key"]=="drawing-inspector.isolation.input" {return Some(node);}
        node["children"].as_array()?.iter().find_map(control)
    }
    fn disabled(node:&BuiltNode)->Option<bool> {
        if node.key.as_str()=="drawing-inspector.isolation.input" {return Some(node.disabled);}
        node.children.iter().find_map(disabled)
    }
    let mut first=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("First")).to_string().into()).expect("nonempty authored identity"), "First");
    let mut second=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Second")).to_string().into()).expect("nonempty authored identity"), "Second");
    layer_base_mut(&mut first).id="first".into();layer_base_mut(&mut second).id="second".into();
    let mut document=DrawingSnapshot {layers:vec![first,second].into(),..Default::default()};
    let view=ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    for labels in [&DrawingPlayLabels::NATIVE_EN,&DrawingPlayLabels::NATIVE_DE] {
        for (first_value,second_value,locked) in [(false,false,false),(true,true,false),(true,false,false),(true,false,true)] {
            let DrawingLayerNode::Group(first)=&mut document.layers[0] else {unreachable!()};first.isolation=first_value;
            let DrawingLayerNode::Group(second)=&mut document.layers[1] else {unreachable!()};second.isolation=second_value;second.base.locked=locked;
            let tree=render(&document,&["first".into(),"second".into()],labels,&TreeWindows::for_body(&view,DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
            let actual_disabled=disabled(&tree);
            let projection=project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
            let node:serde_json::Value=serde_json::from_str(&projection).unwrap();let input=control(&node).unwrap();
            assert_eq!(actual_disabled,Some(locked));assert_eq!(input["accessibility"]["label"],labels.isolation.as_str());
            if first_value==second_value {assert_eq!(input["component"]["type"],"toggle");assert_eq!(input["component"]["on"],first_value);}
            else {assert_eq!(input["component"]["type"],"select");assert_eq!(input["component"]["value"],"");assert_eq!(input["component"]["placeholder"],labels.mixed.as_str());assert_eq!(input["component"]["items"].as_array().unwrap().len(),2);}
        }
    }
}

#[test]
fn blend_inspector_exposes_every_mode_and_preserves_mixed_and_locked_states() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    fn control(node: &serde_json::Value) -> Option<&serde_json::Value> {
        if node["key"] == "drawing-inspector.blendMode.input" { return Some(node); }
        node["children"].as_array()?.iter().find_map(control)
    }
    fn disabled(node: &BuiltNode) -> Option<bool> {
        if node.key.as_str() == "drawing-inspector.blendMode.input" { return Some(node.disabled); }
        node.children.iter().find_map(disabled)
    }
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎛️field-patch/🔣️.json")).unwrap();
    let modes = cases.as_array().unwrap().iter().filter(|case| case["patch"]["field"] == "blendMode" && case["accepted"] == true).map(|case| case["patch"]["value"].as_str().unwrap()).collect::<Vec<_>>();
    assert_eq!(modes.len(), 16);
    let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    for labels in [&DrawingPlayLabels::NATIVE_EN, &DrawingPlayLabels::NATIVE_DE] {
        for mode in &modes { for (mixed, locked) in [(false,false),(true,false),(true,true)] {
            let mut first = create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("First")).to_string().into()).expect("nonempty authored identity"), "First");
            let mut second = create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Second")).to_string().into()).expect("nonempty authored identity"), "Second");
            layer_base_mut(&mut first).id = "first".into();
            layer_base_mut(&mut second).id = "second".into();
            layer_base_mut(&mut first).blend_mode = (*mode).into();
            layer_base_mut(&mut second).blend_mode = if mixed { if *mode == "normal" {"multiply"} else {"normal"} } else {*mode}.into();
            layer_base_mut(&mut second).locked = locked;
            let document = DrawingSnapshot { layers: vec![first,second].into(), ..Default::default() };
            let tree = render(&document, &["first".into(),"second".into()], labels, &TreeWindows::for_body(&view,DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
            assert_eq!(disabled(&tree), Some(locked));
            let projection = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
            let json: serde_json::Value = serde_json::from_str(&projection).unwrap();
            let input = control(&json).unwrap();
            assert_eq!(input["component"]["value"], if mixed {""} else {*mode});
            assert_eq!(input["accessibility"]["label"], labels.blend_mode.as_str());
            let items = input["component"]["items"].as_array().unwrap();
            assert_eq!(items.len(), 16);
            for label in [labels.blend_normal, labels.blend_multiply, labels.blend_screen, labels.blend_overlay, labels.blend_darken, labels.blend_lighten, labels.blend_color_dodge, labels.blend_color_burn, labels.blend_hard_light, labels.blend_soft_light, labels.blend_difference, labels.blend_exclusion, labels.blend_hue, labels.blend_saturation, labels.blend_color, labels.blend_luminosity] { assert!(input.to_string().contains(label.as_str()), "missing {}", label.as_str()); }
            for candidate in &modes { assert!(items.iter().any(|item| item["value"] == *candidate), "missing {candidate}: {items:?}"); }
            if mixed { assert_eq!(input["component"]["placeholder"], labels.mixed.as_str()); }
        }}
    }
}

#[test]
fn authored_geometry_controls_match_shared_inspector_contract() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../📌️panels/🔍️properties/🧪️tests/🧫️fixtures/🎛️geometry/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let layer=semio_s_artifact_draw_drawing_model::create_layer_by_kind(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(((case["kind"].as_str().unwrap())).to_string().into()).expect("nonempty authored identity"), case["kind"].as_str().unwrap());
        let id=semio_s_artifact_draw_drawing_model::layer_id(&layer).to_string_owner();
        let document=DrawingSnapshot{layers:vec![layer].into(),..Default::default()};
        for labels in [&DrawingPlayLabels::NATIVE_EN,&DrawingPlayLabels::NATIVE_DE] {
            let mut json=String::new();
            for offset in 0..36 {
                let requests=[ROOT,"drawing-inspector.text","drawing-inspector.fill","drawing-inspector.stroke","drawing-inspector.effects","drawing-inspector.geometry"].map(|section|semio_plugin::TreeWindowRequest{body_key:DRAWING_PLAY_BODY_PROPERTIES.into(),node_key:section.into(),open:Some(true),offset,rows:1});
                let view=ViewModel{tree_windows:requests.to_vec(),..ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native)};
                let tree=render(&document,&[id.clone()],labels,&TreeWindows::for_body(&view,DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
                json.push_str(&project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap());
                retire_inspector_view(view);
            }
            for field in case["fields"].as_array().unwrap(){assert!(json.contains(&format!("drawing-inspector.{}.input",field.as_str().unwrap())));}
            if case["kind"]=="shape:polygon" {for field in fixture["polygonCoordinates"].as_array().unwrap(){assert!(json.contains(field.as_str().unwrap()));}}
        }
    }
}

#[test]
fn node_mode_and_simplification_controls_dispatch_semantic_edits() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../📌️panels/🔍️properties/🧪️tests/🧫️fixtures/🎛️geometry/🔣️.json")).unwrap();
    let segment=PathSegment::Move{to:[0.0,0.0]};
    for labels in [&DrawingPlayLabels::NATIVE_EN,&DrawingPlayLabels::NATIVE_DE] {
        let row=node_row(&TreeWindows::unhosted(),"path",0,&segment,None,false,true,labels).unwrap();
        let json=project_and_retire_fixture_tree(built_to_component_tree(row)).unwrap();
        for mode in fixture["nodeModes"].as_array().unwrap(){assert!(json.contains(&format!("mode.{}",mode.as_str().unwrap())));}
        for label in [labels.node_corner,labels.node_smooth,labels.node_symmetric]{assert!(json.contains(label.as_str()));}
        let layer=semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Path")).to_string().into()).expect("nonempty authored identity"), "Path",vec![segment.clone()].into());let id=semio_s_artifact_draw_drawing_model::layer_id(&layer).to_string_owner();
        let document=DrawingSnapshot{layers:vec![layer].into(),..Default::default()};
        let view=ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native);
        let tree=render(&document,&[id],labels,&TreeWindows::for_body(&view,DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
        let json=project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();assert!(json.contains("path.simplify"));assert!(json.contains(labels.simplify_tolerance.as_str()));
    }
}

/// 🪄️ Several selected paths share one simplify control; several selected anchors add the batch node modes.
#[test]
fn several_paths_and_anchors_offer_batched_actions() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let square = vec![PathSegment::Move{to:[0.0,0.0]},PathSegment::Line{to:[10.0,0.0]},PathSegment::Line{to:[10.0,10.0]}];
    let layers = ["First","Second"].map(|name|semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(name.to_string().into()).expect("nonempty authored identity"), name, square.clone().into()));
    let ids = layers.iter().map(|layer|semio_s_artifact_draw_drawing_model::layer_id(layer).to_string_owner()).collect::<Vec<_>>();
    let geometry = semio_s_artifact_draw_drawing_editor_interaction::points::geometry_id(&square).unwrap();
    let anchors = [0,1].map(|index|semio_s_artifact_draw_drawing_editor_interaction::points::point_id(ids[0].as_str(),&geometry,index,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Anchor).unwrap());
    let document = DrawingSnapshot{layers:layers.to_vec().into(),..Default::default()};
    for labels in [&DrawingPlayLabels::NATIVE_EN,&DrawingPlayLabels::NATIVE_DE] {
        for (points, batched) in [(&anchors[..1], false), (&anchors[..], true)] {
            let view = tall_view(semio_ui_locale::Locale::En);
            let tree = render_with_points(&document,&ids,points,labels,&TreeWindows::for_body(&view,DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
            let json = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
            assert!(json.contains("path.simplify"));
            assert_eq!(json.contains("node-selection.smooth"), batched);
            retire_inspector_view(view);
        }
    }
}

/// 🎯️ The anchors of a pen path are listed although the sections below ask for more rows than the panel holds, and picking an anchor opens its row.
#[test]
fn path_nodes_stay_reachable_and_picked_anchors_open() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let cubic = |x: f64| PathSegment::Cubic { ctrl1: [x, 12.0], ctrl2: [x + 8.0, 12.0], to: [x + 8.0, 0.0] };
    let segments = vec![PathSegment::Move { to: [0.0, 0.0] }, cubic(0.0), cubic(8.0), PathSegment::Line { to: [0.0, 0.0] }, PathSegment::Close];
    let layer = semio_s_artifact_draw_drawing_model::create_drawing_path_layer(DrawingIdentity::admit("Pen".to_string().into()).expect("nonempty authored identity"), "Pen", segments.clone().into());
    let id = semio_s_artifact_draw_drawing_model::layer_id(&layer).to_string_owner();
    let geometry = semio_s_artifact_draw_drawing_editor_interaction::points::geometry_id(&segments).unwrap();
    let picked = semio_s_artifact_draw_drawing_editor_interaction::points::point_id(id.as_str(), &geometry, 1, semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Anchor).unwrap();
    let document = DrawingSnapshot { layers: vec![layer].into(), ..Default::default() };
    let request = |node_key: &str, rows| semio_plugin::TreeWindowRequest { body_key: DRAWING_PLAY_BODY_PROPERTIES.into(), node_key: node_key.into(), open: Some(true), offset: 0, rows };
    for labels in [&DrawingPlayLabels::NATIVE_EN, &DrawingPlayLabels::NATIVE_DE] {
        let view = ViewModel { tree_windows: vec![request(ROOT, 21), request("drawing-inspector.transform", 18), request("drawing-inspector.arrange", 18), request("drawing-inspector.nodes", 5)], ..tall_view(semio_ui_locale::Locale::En) };
        let tree = render_with_points(&document, &[id.clone()], std::slice::from_ref(&picked), labels, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
        let json = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
        for index in 0..5 { assert!(json.contains(&format!("drawing-inspector.node.{index}\"")), "missing anchor row {index}"); }
        for control in ["node.1.anchor.x", "node.1.control2.y", "node.1.split", "node.1.delete", "node.1.mode.smooth", "node.1.convert.line"] { assert!(json.contains(control), "missing {control}"); }
        assert!(!json.contains("node.2.split"), "an unpicked anchor stays closed");
        retire_inspector_view(view);
    }
}

/// 🧱️ Each section that has rows materialises at least the first one, for every layer kind, on the default first paint and on a panel whose upper sections ask for everything.
#[test]
fn every_inspector_section_of_every_layer_kind_is_reachable() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    fn empty_sections(node: &serde_json::Value, windowed: &mut usize, output: &mut Vec<String>) {
        if node["component"]["type"] == "treeSection" && node["component"]["window"]["total"].as_u64().is_some_and(|total| total > 0) && node["component"]["defaultOpen"] != false {
            *windowed += 1;
            if node["children"].as_array().is_none_or(|children| children.is_empty()) { output.push(node["key"].as_str().unwrap_or_default().to_owned()); }
        }
        for child in node["children"].as_array().into_iter().flatten() { empty_sections(child, windowed, output); }
    }
    let identity = |name: &str| DrawingIdentity::admit(name.to_string().into()).expect("nonempty authored identity");
    let mut polygon = create_drawing_shape_layer_rect(identity("Polygon"), "Polygon");
    if let DrawingLayerNode::Shape(shape) = &mut polygon {
        shape.shape_kind = "polygon".into();
        shape.polygon = Some(semio_s_artifact_draw_drawing_model::DrawingPolygon { points: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]].into() });
    }
    let mut gradient = create_drawing_shape_layer_rect(identity("Gradient"), "Gradient");
    layer_base_mut(&mut gradient).attributes.fill = Some(serde_json::from_value(serde_json::json!({"kind": "linearGradient", "x1": 0.0, "y1": 0.0, "x2": 1.0, "y2": 1.0, "stops": [{"offset": 0.0, "color": [0.0, 0.0, 0.0, 1.0]}, {"offset": 1.0, "color": [1.0, 1.0, 1.0, 1.0]}]})).unwrap());
    let mut group = semio_s_artifact_draw_drawing_model::create_drawing_group_layer(identity("Group"), "Group");
    if let DrawingLayerNode::Group(body) = &mut group { body.children = vec![create_drawing_shape_layer_rect(identity("Child"), "Child")].into(); }
    let layers = [
        group,
        semio_s_artifact_draw_drawing_model::create_drawing_image_layer(identity("Image"), "Image", "img"),
        create_drawing_shape_layer_rect(identity("Shape"), "Shape"),
        polygon,
        gradient,
        semio_s_artifact_draw_drawing_model::create_drawing_path_layer(identity("Path"), "Path", vec![PathSegment::Move { to: [0.0, 0.0] }, PathSegment::Line { to: [10.0, 0.0] }].into()),
        semio_s_artifact_draw_drawing_model::create_drawing_text_layer(identity("Text"), "Text"),
        semio_s_artifact_draw_drawing_model::create_drawing_boolean_layer(identity("Boolean"), "Boolean", "union", std::iter::empty().collect()),
    ];
    for mut layer in layers {
        layer_base_mut(&mut layer).id = "layer".into();
        let document = DrawingSnapshot { layers: vec![layer].into(), ..Default::default() };
        let request = |node_key: &str| semio_plugin::TreeWindowRequest { body_key: DRAWING_PLAY_BODY_PROPERTIES.into(), node_key: node_key.into(), open: Some(true), offset: 0, rows: 40 };
        for (locale, labels) in [(semio_ui_locale::Locale::En, &DrawingPlayLabels::NATIVE_EN), (semio_ui_locale::Locale::De, &DrawingPlayLabels::NATIVE_DE)] {
            let first_paint = ViewModel::new(locale, semio_ui_locale::Terminology::Native);
            let asked = ViewModel { tree_windows: vec![request(ROOT), request("drawing-inspector.transform"), request("drawing-inspector.arrange")], ..tall_view(locale) };
            for view in [first_paint, asked] {
                let tree = render(&document, &["layer".into()], labels, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
                let json: serde_json::Value = serde_json::from_str(&project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap()).unwrap();
                let (mut windowed, mut empty) = (0, Vec::new());
                empty_sections(&json, &mut windowed, &mut empty);
                assert!(windowed >= 3, "the windowed sections are found");
                assert_eq!(empty, Vec::<String>::new());
                retire_inspector_view(view);
            }
        }
    }
}

/// 🎨️ What a drawing program is used for is there by name when the host asks for no more than the rows a panel of common height shows, and the sections stand in the order a person reads them.
#[test]
fn appearance_controls_are_reachable_by_name_on_a_panel_of_common_height() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let identity = |name: &str| DrawingIdentity::admit(name.to_string().into()).expect("nonempty authored identity");
    let stroke = serde_json::json!({"color": [0, 0, 0, 1], "width": 2, "cap": "butt", "join": "miter"});
    let mut rectangle = create_drawing_shape_layer_rect(identity("Rectangle"), "Rectangle");
    layer_base_mut(&mut rectangle).attributes.stroke = Some(serde_json::from_value(stroke.clone()).unwrap());
    let mut path = semio_s_artifact_draw_drawing_model::create_drawing_path_layer(identity("Path"), "Path", vec![PathSegment::Move { to: [0.0, 0.0] }, PathSegment::Line { to: [10.0, 0.0] }, PathSegment::Line { to: [10.0, 10.0] }, PathSegment::Line { to: [0.0, 10.0] }, PathSegment::Close].into());
    layer_base_mut(&mut path).attributes.stroke = Some(serde_json::from_value(stroke.clone()).unwrap());
    let mut words = semio_s_artifact_draw_drawing_model::create_drawing_text_layer(identity("Text"), "Text");
    layer_base_mut(&mut words).attributes.stroke = Some(serde_json::from_value(stroke).unwrap());
    if let DrawingLayerNode::Text(text) = &mut words { text.font_family = serde_json::from_value(serde_json::json!("libertinusSerif")).unwrap(); }
    let appearance = ["fillColor", "fill.type", "strokeColor", "strokeWidth", "strokeDash", "strokeCap"];
    for (mut layer, own, sections) in [
        (rectangle, &[][..], &["drawing-inspector", "drawing-inspector.transform", "drawing-inspector.fill", "drawing-inspector.stroke"][..]),
        (path, &["node.0"][..], &["drawing-inspector", "drawing-inspector.transform", "drawing-inspector.nodes", "drawing-inspector.fill", "drawing-inspector.stroke"][..]),
        (words, &["textSize.input", "fontFamily.input", "textItalic.input", "textAlign.input"][..], &["drawing-inspector", "drawing-inspector.transform", "drawing-inspector.text", "drawing-inspector.fill", "drawing-inspector.stroke"][..]),
    ] {
        layer_base_mut(&mut layer).id = "layer".into();
        let document = DrawingSnapshot { layers: vec![layer].into(), ..Default::default() };
        for (locale, labels) in [(semio_ui_locale::Locale::En, &DrawingPlayLabels::NATIVE_EN), (semio_ui_locale::Locale::De, &DrawingPlayLabels::NATIVE_DE)] {
            let mut left = 35u32;
            let requests = sections.iter().map(|section| {
                let rows = left.min(match *section { "drawing-inspector" => 3, "drawing-inspector.transform" => 6, "drawing-inspector.nodes" => 5, "drawing-inspector.text" => 8, "drawing-inspector.fill" => 4, _ => 6 });
                left -= rows;
                semio_plugin::TreeWindowRequest { body_key: DRAWING_PLAY_BODY_PROPERTIES.into(), node_key: (*section).into(), open: Some(true), offset: 0, rows }
            }).collect::<Vec<_>>();
            let asked = ViewModel { tree_windows: requests, ..ViewModel::new(locale, semio_ui_locale::Terminology::Native) };
            for view in [ViewModel::new(locale, semio_ui_locale::Terminology::Native), asked] {
                let tree = render(&document, &["layer".into()], labels, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
                let json = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
                for control in appearance.iter().chain(own) { assert!(json.contains(&format!("\"drawing-inspector.{control}")), "missing {control} of {}: {json}", sections.len()); }
                assert!(json.contains(labels.stroke_section.as_str()));
                let order = sections.iter().map(|section| json.find(&format!("\"{section}\"")).unwrap_or_else(|| panic!("missing section {section}"))).collect::<Vec<_>>();
                assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "sections out of order: {order:?}");
                retire_inspector_view(view);
            }
        }
    }
}

/// 🪞️ Position and size stand once: the authored numbers of a shape repeat them and stay closed, the end points of a line do not.
#[test]
fn a_shape_shows_position_and_size_once() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut layer = create_drawing_shape_layer_rect(DrawingIdentity::admit("Rectangle".to_string().into()).expect("nonempty authored identity"), "Rectangle");
    layer_base_mut(&mut layer).id = "layer".into();
    let document = DrawingSnapshot { layers: vec![layer].into(), ..Default::default() };
    for (locale, labels) in [(semio_ui_locale::Locale::En, &DrawingPlayLabels::NATIVE_EN), (semio_ui_locale::Locale::De, &DrawingPlayLabels::NATIVE_DE)] {
        let view = tall_view(locale);
        let tree = render(&document, &["layer".into()], labels, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
        let json = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
        assert!(json.contains("drawing-inspector.setWidth.input") && !json.contains("drawing-inspector.rectWidth.input"), "{json}");
        assert!(json.contains(labels.geometry_section.as_str()), "the authored numbers stay one click away");
        retire_inspector_view(view);
    }
}

/// 🧭️ Neutral eligibility cases reach the actual bilingual inspector with inherited locks and original groups.
#[test]
fn inspector_actions_respect_selection_eligibility() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../📌️panels/🔍️properties/🎬️actions/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let selection=&row["selection"];
        let count=selection["count"].as_u64().unwrap() as usize;
        let locked=selection["locked"].as_bool().unwrap();
        let same_parent=selection["sameParent"].as_bool().unwrap();
        let convertible=selection["convertibleShapes"].as_bool().unwrap();
        let ungroupable=selection["ungroupableGroups"].as_bool().unwrap();
        let mut layers=Vec::new();
        let mut ids=Vec::new();
        for index in 0..count {
            let id = format!("selected-{index}");
            let identity = DrawingIdentity::admit(id.clone().into()).expect("nonempty fixture identity");
            let mut layer = if convertible {
                create_drawing_shape_layer_rect(identity, "Shape")
            } else if ungroupable || row["name"] == "one unresolved composited group" {
                semio_s_artifact_draw_drawing_model::create_drawing_group_layer(identity, "Group")
            } else {
                semio_s_artifact_draw_drawing_model::create_layer_by_kind(identity, "text")
            };
            if row["name"]=="one unresolved composited group" {layer_base_mut(&mut layer).opacity=0.5;}
            ids.push(id);
            layers.push(layer);
        }
        if locked {
            let mut parent=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(DrawingIdentity::admit("locked-parent".to_owned().into()).expect("nonempty fixture identity"), "Locked parent");
            layer_base_mut(&mut parent).locked=true;
            if let DrawingLayerNode::Group(group)=&mut parent {group.children=layers.into();}
            layers=vec![parent];
        }else if !same_parent {
            layers=layers.into_iter().enumerate().map(|(index,layer)|{
                let mut parent=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(DrawingIdentity::admit(format!("parent-{index}").into()).expect("nonempty fixture identity"), "Parent");
                if let DrawingLayerNode::Group(group)=&mut parent {group.children=vec![layer].into();}
                parent
            }).collect();
        }
        let structure=row["structure"].as_str().unwrap_or("");
        match structure {
            "ancestorChild"|"ancestorChildSibling"=>{
                let mut group=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(DrawingIdentity::admit("selected-0".to_owned().into()).expect("nonempty fixture identity"), "Selected ancestor");
                let child=layers.remove(1);
                if let DrawingLayerNode::Group(body)=&mut group {body.children=vec![child].into();}
                layers[0]=group;
            }
            "missing"=>ids.push("missing-layer".into()),
            "hidden"=>layer_base_mut(&mut layers[0]).visible=false,
            "inheritedHidden"=>{
                let mut parent=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(DrawingIdentity::admit("hidden-parent".to_owned().into()).expect("nonempty fixture identity"), "Hidden parent");
                layer_base_mut(&mut parent).visible=false;
                if let DrawingLayerNode::Group(group)=&mut parent {group.children=layers.into();}
                layers=vec![parent];
            }
            "isolated"|"blended"=>{
                let mut group=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(DrawingIdentity::admit("selected-0".to_owned().into()).expect("nonempty fixture identity"), "Composited group");
                if let DrawingLayerNode::Group(body)=&mut group {
                    body.isolation=structure=="isolated";
                    if structure=="blended" {body.base.blend_mode="multiply".into();}
                }
                layers=vec![group];
            }
            "duplicateRows"=>{
                ids=vec![semio_s_artifact_draw_drawing_model::layer_id(&layers[0]).to_string();2];
            }
            "shapePath"=>{
                let shape=&layers[1];
                layers[1]=DrawingLayerNode::Path(semio_s_artifact_draw_drawing_model::DrawingPathBody {base:layer_base(shape).clone(),segments:semio_s_artifact_draw_drawing_geometry::layer_to_path_segments(shape).into()});
            }
            _=>{}
        }
        let document=DrawingSnapshot {layers:layers.into(),..Default::default()};
        let resolved=semio_s_artifact_draw_drawing_model::selected_drawing_layers(&document,&ids);
        let eligibility=semio_s_artifact_draw_drawing_editor_interaction::panels::properties::selection_actions::SelectionActionEligibility::from_selection(&document,&resolved,&ids);
        assert_eq!(eligibility.count,count,"{}: resolved count",row["name"]);
        assert_eq!(eligibility.locked,locked,"{}: inherited lock",row["name"]);
        assert_eq!(eligibility.same_parent,same_parent,"{}: same parent",row["name"]);
        assert_eq!(eligibility.complete,selection["complete"].as_bool().unwrap(),"{}: original requested ids",row["name"]);
        assert_eq!(eligibility.arrangement_count,selection["arrangementCount"].as_u64().unwrap() as usize,"{}: ancestor selection boundary",row["name"]);
        assert_eq!(eligibility.arrangeable,selection["arrangeable"].as_bool().unwrap(),"{}: inherited visibility",row["name"]);
        if !structure.is_empty() {
            for operation in ["alignLeft","distributeHorizontal","ungroup"] {
                let expected=eligibility.allows(operation);
                let admission = semio_s_artifact_draw_drawing_editor::identity_test::operation();
                let mut observer = |_| true;
                let mut control = semio_framework_value::NativeEncodeControl::new(1 << 20, &mut observer);
                let actual = semio_s_artifact_draw_drawing_editor_commands::edit_selection::plan(&document, &ids, operation, &admission, &mut control).is_ok();
                assert_eq!(actual,expected,"{}: actual planner {operation}",row["name"]);
            }
        }
        let before=document.clone();
        for (locale,labels) in [(semio_ui_locale::Locale::En,&DrawingPlayLabels::NATIVE_EN),(semio_ui_locale::Locale::De,&DrawingPlayLabels::NATIVE_DE)] {
            let view=arranging_view(locale);
            let tree=render(&document,&ids,labels,&TreeWindows::for_body(&view,DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
            let json=project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
            for action in fixture["actions"].as_array().unwrap() {
                let operation=action.as_str().unwrap();
                let expected=row["expected"].as_array().unwrap().iter().any(|value|value==action);
                assert_eq!(json.contains(&format!("\"drawing-inspector.{operation}\"")),expected,"{}: {operation}: {json}",row["name"]);
            }
            assert_eq!(document,before,"inspector projection cannot publish a document edit");
        }
    }
}

fn section_rows(node: &serde_json::Value, section: &str) -> Option<Vec<String>> {
    if node["key"] == format!("drawing-inspector.{section}").as_str() {
        return Some(node["children"].as_array().unwrap().iter().filter_map(|child| child["key"].as_str()?.strip_prefix("drawing-inspector.").map(str::to_owned)).collect());
    }
    node["children"].as_array()?.iter().find_map(|child| section_rows(child, section))
}

/// 🧵️ The path-operation sections list exactly the rows the shared cases name, in both languages.
#[test]
fn path_operation_sections_match_the_shared_cases() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../📌️panels/🔍️properties/🧪️tests/🧫️fixtures/🎛️path-operations/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut layers = Vec::new();
        let mut ids = Vec::new();
        for (index, authored) in case["layers"].as_array().unwrap().iter().enumerate() {
            let id = format!("layer-{index}");
            let identity = DrawingIdentity::admit(id.clone().into()).expect("nonempty fixture identity");
            let mut layer = match authored["kind"].as_str().unwrap() {
                "text" => semio_s_artifact_draw_drawing_model::create_drawing_text_layer(identity, "Text"),
                "boolean" => semio_s_artifact_draw_drawing_model::create_drawing_boolean_layer(identity, "Boolean", "union", std::iter::empty().collect()),
                _ => create_drawing_shape_layer_rect(identity, "Shape"),
            };
            if authored["stroke"] == true { layer_base_mut(&mut layer).attributes.stroke = Some(serde_json::from_value(fixture["stroke"].clone()).unwrap()); }
            layer_base_mut(&mut layer).locked = authored["locked"] == true;
            ids.push(id);
            layers.push(layer);
        }
        let document = DrawingSnapshot { layers: layers.into(), ..Default::default() };
        let preview = case.get("preview").map(|preview| PathPreview { operation: preview["operation"].as_str().unwrap(), distance: preview["distance"].as_f64().unwrap(), join: preview["join"].as_str().unwrap() });
        for (locale, labels) in [(semio_ui_locale::Locale::En, &DrawingPlayLabels::NATIVE_EN), (semio_ui_locale::Locale::De, &DrawingPlayLabels::NATIVE_DE)] {
            let view = tall_view(locale);
            let tree = render_with_preview(&document, &ids, &[], &[], preview.as_ref(), &Default::default(), None, labels, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
            let json: serde_json::Value = serde_json::from_str(&project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap()).unwrap();
            for (section, expected) in case["sections"].as_object().unwrap() {
                let actual = section_rows(&json, section).unwrap_or_default();
                assert_eq!(serde_json::json!(actual), *expected, "{}: {section}", case["name"]);
            }
        }
    }
}

#[test]
fn gradient_stop_controls_have_distinct_localized_names() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../📌️panels/🔍️properties/🧪️tests/🧫️fixtures/🎛️selection/stop-accessible-names.json")).unwrap();
    let fill_fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../📌️panels/🔍️properties/🧪️tests/🧫️fixtures/🎨️fill-rows/🔣️.json")).unwrap();
    let fill: FillStyle = serde_json::from_value(fill_fixture["cases"][0]["fill"].clone()).unwrap();
    let stop = semio_s_artifact_draw_drawing_model::fill::stops(&fill).first().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let labels = if case["locale"] == "en" { &DrawingPlayLabels::NATIVE_EN } else { &DrawingPlayLabels::NATIVE_DE };
        let slot = if case["slot"] == "fill" { PaintSlot::Fill } else { PaintSlot::Stroke };
        for (index, names) in case["names"].as_array().unwrap().iter().enumerate() {
            let tree = stop_row(slot, "path", index, stop, true, false, labels).unwrap();
            let json = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
            for name in names.as_array().unwrap() { assert!(json.contains(name.as_str().unwrap()), "missing {name}: {json}"); }
        }
    }
}

#[test]
fn pattern_sections_render_localized_preview_states() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../📌️panels/🔍️properties/🧪️tests/🧫️fixtures/🎛️selection/stroke-paint.json")).unwrap();
    let picture = semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(1, 1, vec![[83, 176, 69, 137]]).unwrap();
    let mut document = DrawingSnapshot::default();
    document.assets.insert("preview-shared", picture);
    let mut layer = create_drawing_shape_layer_rect(DrawingIdentity::admit("preview-shared-target".to_owned().into()).unwrap(), "Preview");
    let id = layer_base(&layer).id.to_string_owner();
    let paint = FillStyle::Pattern { asset: "preview-shared".into(), width: 1.0, height: 1.0, transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], opacity: None };
    let base = layer_base_mut(&mut layer);
    base.attributes.fill = Some(paint.clone());
    let mut stroke: semio_s_artifact_draw_drawing_model::StrokeStyle = serde_json::from_value(fixture["stroke"].clone()).unwrap();
    stroke.paint = Some(paint);
    base.attributes.stroke = Some(stroke);
    document.layers = vec![layer].into();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../📌️panels/🔍️properties/🧪️tests/🧫️fixtures/🎛️selection/pattern-preview-states.json")).unwrap();
    let request = |node_key: &str| semio_plugin::TreeWindowRequest { body_key: DRAWING_PLAY_BODY_PROPERTIES.into(), node_key: node_key.into(), open: Some(true), offset: 0, rows: 4 };
    for case in fixture["cases"].as_array().unwrap() {
        let (locale, labels) = match case["locale"].as_str().unwrap() {
            "en" => (semio_ui_locale::Locale::En, &DrawingPlayLabels::NATIVE_EN),
            "de" => (semio_ui_locale::Locale::De, &DrawingPlayLabels::NATIVE_DE),
            _ => panic!("unsupported fixture locale"),
        };
        let view = ViewModel { tree_windows: vec![request("drawing-inspector.fill.pattern"), request("drawing-inspector.stroke.pattern")], ..tall_view(locale) };
        let calls = std::cell::Cell::new(0);
        let state = case["state"].as_str().unwrap();
        let expected = case["expected"].as_str().unwrap();
        let preview = |_: usize, key: &semio_framework_value::paged::PagedUtf8<{ usize::MAX }>, id: &str, alt: ui::Label| {
            assert!(key.eq_str("shared"));
            calls.set(calls.get() + 1);
            match state {
                "pending" => Ok(PatternPreviewPresentation::Pending),
                "unavailable" => Ok(PatternPreviewPresentation::Unavailable),
                "ready" => semio_plugin::image_with_source(id, expected, alt).map(PatternPreviewPresentation::Ready),
                _ => panic!("unsupported fixture state"),
            }
        };
        let tree = render_with_preview(&document, std::slice::from_ref(&id), &[], &[], None, &Default::default(), Some(&preview), labels, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
        let json = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
        let suffix = if state == "ready" { "preview" } else { "preview-status" };
        assert!(json.contains(&format!("drawing-inspector.fill.pattern.0.{suffix}")));
        assert!(json.contains(&format!("drawing-inspector.stroke.pattern.0.{suffix}")));
        assert!(json.contains(expected));
        assert_eq!(calls.get(), 2);
        retire_inspector_view(view);
    }
}


#[test]
fn mixed_boolean_and_path_reaches_boolean_inspector() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../🎮️commands/🎛️edit-selection/🧵️region-job/🧪️tests/🧫️fixtures/♻️shared.json")).unwrap();
    let layers: Vec<DrawingLayerNode> = serde_json::from_value(law["layers"].clone()).unwrap();
    let document = DrawingSnapshot { layers: layers.into(), ..Default::default() };
    let ids = vec!["middle".to_owned(), "d".to_owned()];
    let selected = selected_drawing_layers(&document, &ids);
    let eligibility = semio_s_artifact_draw_drawing_editor_interaction::panels::properties::selection_actions::SelectionActionEligibility::from_selection(&document, &selected, &ids);
    assert!(eligibility.allows("combineBoolean"));
    assert!(!eligibility.allows("offsetPath"));
    assert!(!eligibility.allows("combinePaths"));
    for (locale, labels) in [(semio_ui_locale::Locale::En, &DrawingPlayLabels::NATIVE_EN), (semio_ui_locale::Locale::De, &DrawingPlayLabels::NATIVE_DE)] {
        let view = tall_view(locale);
        let tree = render(&document, &ids, labels, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_PROPERTIES)).unwrap();
        let json = project_and_retire_fixture_tree(built_to_component_tree(tree)).unwrap();
        assert!(json.contains("drawing-inspector.boolean"), "{json}");
        assert!(json.contains("previewPathOperation"), "{json}");
        retire_inspector_view(view);
    }
}
