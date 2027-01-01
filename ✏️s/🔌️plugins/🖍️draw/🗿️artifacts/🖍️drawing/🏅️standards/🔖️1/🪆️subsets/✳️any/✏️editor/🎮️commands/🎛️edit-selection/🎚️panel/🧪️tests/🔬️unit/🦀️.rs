//! 🧪️ Typed geometry, key alignment, spacing, stepping, finding and settings against the shared cases.
use semio_s_artifact_draw_drawing_editor_commands::edit_selection::panel::*;
use semio_s_artifact_draw_drawing_editor_interaction::panels::properties::transform_section::{enclosing, last_transform, readings};
use semio_s_artifact_draw_drawing_geometry::transform_panel::panel_options;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, DrawingLayerNode, DrawingTransform};
use std::collections::BTreeMap;
use semio_s_artifact_draw_drawing_model::identity::DrawingIdentity;
use semio_s_artifact_draw_drawing_model::{create_drawing_group_layer, create_drawing_shape_layer_rect, layer_base_mut, DrawingRect};

fn cases() -> serde_json::Value { serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap() }

fn node(value: &serde_json::Value) -> DrawingLayerNode {
    let id = value["id"].as_str().unwrap();
    let identity = DrawingIdentity::admit(id.to_string().into()).unwrap();
    let mut layer = if let Some(children) = value["children"].as_array() {
        let mut layer = create_drawing_group_layer(identity, id);
        let DrawingLayerNode::Group(group) = &mut layer else { unreachable!() };
        group.children = children.iter().map(node).collect();
        layer
    } else {
        let mut layer = create_drawing_shape_layer_rect(identity, id);
        let DrawingLayerNode::Shape(shape) = &mut layer else { unreachable!() };
        let [x, y, width, height]: [f64; 4] = serde_json::from_value(value["rect"].clone()).unwrap();
        shape.rect = Some(DrawingRect { x, y, width, height });
        layer
    };
    let base = layer_base_mut(&mut layer);
    base.id = id.into();
    base.transform = DrawingTransform { x: value["transform"]["x"].as_f64().unwrap_or(0.0), y: 0.0, scale_x: 1.0, scale_y: 1.0, rotation: 0.0, shear: 0.0 };
    layer
}

fn document() -> DrawingSnapshot { DrawingSnapshot { layers: cases()["nodes"].as_array().unwrap().iter().map(node).collect(), ..Default::default() } }

fn names(value: &serde_json::Value) -> Vec<String> { serde_json::from_value(value.clone()).unwrap() }

#[test]
fn edits_match_shared_bounds() {
    for row in cases()["edits"].as_array().unwrap() {
        let mut document = document();
        let (ids, operation, value) = (names(&row["ids"]), row["operation"].as_str().unwrap(), row["value"].as_str().unwrap());
        let settings = names(&row["settings"]);
        let options = panel_options(settings.iter().map(String::as_str));
        let texts = BTreeMap::new();
        let mutations = if let Some((_, field)) = FIELDS.iter().find(|(name, _)| *name == operation) {
            plan_field(&document, &ids, field, value, &options, &texts).unwrap().0
        } else if operation.starts_with("space") {
            plan_spaced(&document, &ids, operation, value, &options, &texts).unwrap()
        } else {
            plan_aligned(&document, &ids, operation, &texts).unwrap()
        };
        for mutation in mutations { semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut document, &mutation).unwrap(); }
        for (id, expected) in row["after"].as_object().unwrap() {
            let layer = find_drawing_layer(&document, id.as_str()).unwrap();
            let (x, y, width, height) = semio_s_artifact_draw_drawing_geometry::drawing_layer_bounds_with_parent(layer, parent_matrix(&document, id).unwrap()).unwrap();
            let expected: [f64; 4] = serde_json::from_value(expected.clone()).unwrap();
            assert!([x, y, width, height].iter().zip(expected).all(|(left, right)| (left - right).abs() < 1e-9), "{row}: {id} {:?}", [x, y, width, height]);
        }
    }
}

#[test]
fn stepping_leaving_and_finding_match_shared_cases() {
    let (document, cases) = (document(), cases());
    for row in cases["stepped"].as_array().unwrap() { assert_eq!(stepped(&document, &names(&row["ids"]), row["backwards"].as_bool().unwrap()).as_deref(), row["id"].as_str(), "{row}"); }
    for row in cases["enclosing"].as_array().unwrap() { assert_eq!(enclosing(&document, &names(&row["ids"])).as_deref(), row["id"].as_str(), "{row}"); }
    for row in cases["found"].as_array().unwrap() { assert_eq!(found(&document, &semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels::NATIVE_EN, row["query"].as_str().unwrap()), names(&row["ids"]), "{row}"); }
}

#[test]
fn tab_escapes_a_selection_whose_parent_was_hidden_or_locked() {
    for row in cases()["steppedBlocked"].as_array().unwrap() {
        let fixture=cases();
        let nodes=&fixture[row["tree"].as_str().unwrap_or("nodes")];
        let mut document=DrawingSnapshot {layers:nodes.as_array().unwrap().iter().map(node).collect(),..Default::default()};
        let id=row["locked"].as_str().or_else(||row["hidden"].as_str()).unwrap();
        let layer=if id=="group" {&mut document.layers[1]} else {let DrawingLayerNode::Group(group)=&mut document.layers[1] else {unreachable!()};&mut group.children[0]};
        let base=layer_base_mut(layer);
        if row["locked"].is_string() {base.locked=true;}
        if row["hidden"].is_string() {base.visible=false;}
        assert_eq!(stepped(&document,&names(&row["ids"]),row["backwards"].as_bool().unwrap()).as_deref(),row["id"].as_str(),"{row}");
    }
}

#[test]
fn gradient_handle_target_is_local_and_survives_other_panel_choices() {
    let fixture = cases();
    let fixture = &fixture["gradientTarget"];
    let mut settings = remembering(&[], [1.0, 0.0, 0.0, 1.0, 5.0, -2.5]);
    for step in fixture["steps"].as_array().unwrap() {
        settings = choosing(&settings, step["choose"].as_str().unwrap()).unwrap();
        let held: Vec<_> = settings.iter().filter(|id| id.starts_with("gradient-target:")).map(String::as_str).collect();
        assert_eq!(held, [step["target"].as_str().unwrap()]);
        assert_eq!(panel_options(settings.iter().map(String::as_str)).unit, step["unit"].as_str().unwrap());
        assert_eq!(last_transform(&settings), Some([1.0, 0.0, 0.0, 1.0, 5.0, -2.5]));
    }
    assert!(choosing(&settings, fixture["invalid"].as_str().unwrap()).is_err());
}

#[test]
fn settings_replace_by_name_and_keep_the_last_transform() {
    let settings = remembering(&[], [1.0, 0.0, 0.0, 1.0, 5.0, -2.5]);
    let settings = choosing(&settings, "unit:mm").unwrap();
    assert_eq!(last_transform(&settings), Some([1.0, 0.0, 0.0, 1.0, 5.0, -2.5]));
    assert_eq!(panel_options(settings.iter().map(String::as_str)).unit, "mm");
    assert!(choosing(&settings, "small:3").is_err());
}

/// ✏️ Renaming emits one mutation only for a changed name, accepts an empty one and refuses a locked layer; searching
/// replaces the stored text.
#[test]
fn renaming_and_searching_hold_their_rules() {
    let mut layer = create_drawing_shape_layer_rect(DrawingIdentity::admit("a".to_string().into()).unwrap(), "Sun");
    layer_base_mut(&mut layer).id = "a".into();
    let document = DrawingSnapshot { layers: vec![layer.clone()].into(), ..Default::default() };
    layer_base_mut(&mut layer).locked = true;
    let locked = DrawingSnapshot { layers: vec![layer].into(), ..Default::default() };
    let ids = vec!["a".to_string()];
    for (name, mutations) in [("Sun", 0), ("  Sun ", 0), ("Moon", 1), ("", 1)] {
        assert_eq!(plan_renamed(&document, &ids, name).unwrap().len(), mutations, "{name:?}");
    }
    assert!(plan_renamed(&document, &[], "Moon").is_err());
    assert!(plan_renamed(&locked, &ids, "Moon").is_err());
    let settings = searching(&["unit:mm".to_string(), "find:a".to_string()], "sun");
    assert_eq!(settings, ["unit:mm", "find:sun"]);
    assert_eq!(searching(&settings, " "), ["unit:mm"]);
}

/// 🚚️ Several layers move together, keep their order, go into and out of a group, and never into themselves.
#[test]
fn several_layers_move_into_between_and_out_of_groups() {
    use semio_s_artifact_draw_drawing_editor_commands::move_layer::{plan_many, plan_nested};
    let block = |id: &str| {
        let mut layer = create_drawing_shape_layer_rect(DrawingIdentity::admit(id.to_string().into()).unwrap(), id);
        layer_base_mut(&mut layer).id = id.into();
        layer
    };
    let group = |id: &str, children: Vec<DrawingLayerNode>| {
        let mut group = create_drawing_group_layer(DrawingIdentity::admit(id.to_string().into()).unwrap(), id);
        layer_base_mut(&mut group).id = id.into();
        if let DrawingLayerNode::Group(body) = &mut group { body.children = children.into_iter().collect(); }
        group
    };
    let tree = |document: &DrawingSnapshot| {
        fn walk(layers: &[&DrawingLayerNode]) -> String {
            layers.iter().map(|layer| match layer { DrawingLayerNode::Group(group) => format!("{}[{}]", semio_s_artifact_draw_drawing_model::layer_id(layer), walk(&group.children.iter().collect::<Vec<_>>())), _ => semio_s_artifact_draw_drawing_model::layer_id(layer).to_string() }).collect::<Vec<_>>().join(" ")
        }
        walk(&document.layers.iter().collect::<Vec<_>>())
    };
    let after = |document: &DrawingSnapshot, mutations: Vec<semio_s_artifact_draw_drawing_mutations::DrawingMutation>| {
        let mut next = document.clone();
        for mutation in &mutations { semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut next, mutation).unwrap(); }
        next
    };
    let ids = |values: &[&str]| values.iter().map(|id| id.to_string()).collect::<Vec<_>>();
    let document = DrawingSnapshot { layers: vec![group("g", vec![block("in")]), block("a"), block("b"), group("h", Vec::new())].into(), ..Default::default() };
    let both = ids(&["b", "a"]);
    assert_eq!(tree(&after(&document, plan_many(&document, &both, "g", "inside").unwrap())), "g[in a b] h[]");
    assert_eq!(tree(&after(&document, plan_many(&document, &both, "h", "after").unwrap())), "g[in] h[] a b");
    assert_eq!(tree(&after(&document, plan_many(&document, &both, "g", "before").unwrap())), "a b g[in] h[]");
    let nested = after(&document, plan_nested(&document, &both, true).unwrap());
    assert_eq!(tree(&nested), "g[in a b] h[]");
    assert_eq!(tree(&after(&nested, plan_nested(&nested, &both, false).unwrap())), "g[in] a b h[]");
    assert!(plan_many(&document, &ids(&["g", "a"]), "g", "inside").is_err());
    assert!(plan_nested(&document, &ids(&["a"]), false).is_err());
}

