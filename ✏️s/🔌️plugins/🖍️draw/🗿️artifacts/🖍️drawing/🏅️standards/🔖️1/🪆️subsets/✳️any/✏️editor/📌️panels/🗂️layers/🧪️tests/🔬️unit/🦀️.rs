use semio_framework_test_fixtures::fixture_text;

#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
#[allow(unused_imports)] use semio_plugin::Buildable;
#[allow(unused_imports)] use semio_plugin::HasBase;
#[allow(unused_imports)] use semio_plugin::TreeWindows;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_interaction::panels::layers::*;

//#region 🪟️WindowLaws

use semio_s_artifact_draw_drawing_model::{default_layer_base, DrawingGroupBody, DrawingLayerBase, DrawingShapeBody};
use semio_plugin::{TreeWindowRequest, ViewModel, TREE_WINDOW_DEFAULT_ROWS};

fn shape_layer(id: &str, name: &str) -> DrawingLayerNode {
    DrawingLayerNode::Shape(DrawingShapeBody { base: DrawingLayerBase { id: id.into(), name: name.into(), ..default_layer_base(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(((name)).to_string().into()).expect("nonempty authored identity"), name) }, shape_kind: "rect".into(), rect: None, ellipse: None, circle: None, line: None, polygon: None })
}

/// 🪟️ A document an order of magnitude past one viewport, whose FIRST layer is a group holding
/// `nested` children — so every law below covers the nested container too, not only the section.
fn oversized_document(top: usize, nested: usize) -> DrawingSnapshot {
    let children = (0..nested).map(|index| shape_layer(&format!("nested-{index}"), &format!("Nested {index}"))).collect();
    let group = DrawingLayerNode::Group(DrawingGroupBody { isolation:false, base: DrawingLayerBase { id: "group-0".into(), name: "Group 0".into(), ..default_layer_base(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Group 0")).to_string().into()).expect("nonempty authored identity"), "Group 0") }, children });
    let mut layers = vec![group];
    layers.extend((1..top).map(|index| shape_layer(&format!("shape-{index}"), &format!("Shape {index}"))));
    DrawingSnapshot { layers:layers.into_iter().collect(), ..Default::default() }
}

/// 🪟️ The panel body exactly as the host reads it, for the host-known windows in `requests`.
fn window_body(document: &DrawingSnapshot, requests: Vec<TreeWindowRequest>) -> String {
    let view = ViewModel { tree_windows: requests, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let node = render(document, &DrawingPlayLabels::NATIVE_EN, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_LAYERS), "").expect("render the drawing layer tree");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the drawing layer tree")
}

fn open(node_key: &str, offset: u32, rows: u32) -> TreeWindowRequest {
    TreeWindowRequest { body_key: DRAWING_PLAY_BODY_LAYERS.into(), node_key: node_key.into(), open: Some(true), offset, rows }
}

/// 🪟️ A container's window identity is its PATH — the enclosing windowed containers' keys, outermost
/// first, then its own key — so a nested group is addressed under the section that builds it.
fn nested_path(keys: &[&str]) -> String {
    keys.join(semio_plugin::TREE_WINDOW_PATH_SEPARATOR)
}

/// 👁️ Law: every layer row offers the eye and lock toggles by name in both languages, pressed when hidden or locked.
#[test]
fn layer_rows_offer_eye_and_lock_toggles() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut layer = shape_layer("a", "A");
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut layer).visible = false;
    let document = DrawingSnapshot { layers: vec![layer].into_iter().collect(), ..Default::default() };
    for (locale, hidden, locked) in [(semio_ui_locale::Locale::En, "Hidden", "Locked"), (semio_ui_locale::Locale::De, "Ausgeblendet", "Gesperrt")] {
        let view = ViewModel::new(locale, semio_ui_locale::Terminology::Native);
        let labels = if locale == semio_ui_locale::Locale::En { &DrawingPlayLabels::NATIVE_EN } else { &DrawingPlayLabels::NATIVE_DE };
        let node = render(&document, labels, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_LAYERS), "").expect("render the drawing layer tree");
        let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the drawing layer tree");
        for expected in [hidden, locked, "toggleLayerVisible", "toggleLayerLocked", "eye-off", "lock-open", "\"pressed\":true", "\"pressed\":false"] {
            assert!(json.contains(expected), "{expected} is missing: {json}");
        }
    }
}

/// 🪟️ Law (a): the section AND the nested group stamp their FULL extent, materialise at most one
/// viewport between them, and never grow a `+N` continuation row.
#[test]
fn oversized_document_stamps_totals_and_never_a_continuation_row() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let json = window_body(&oversized_document(300, 40), Vec::new());
    assert!(json.contains("\"total\":300"), "the section stamps exactly the layers and no creation rows: {json}");
    assert!(json.contains("\"total\":40"), "the nested group stamps its own full extent: {json}");
    assert!(!json.contains(".more"), "no continuation row survives: {json}");
    assert!(!json.contains("\"+"), "no `+N` label survives: {json}");
    assert!(json.matches("\"granularity\":\"stroke\"").count() <= TREE_WINDOW_DEFAULT_ROWS as usize, "first paint materialises about one viewport: {json}");
}

/// 🪟️ Law (b): a container the host closed stamps its total and materialises nothing — at both levels.
#[test]
fn closed_containers_stamp_totals_and_materialise_no_children() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = oversized_document(300, 40);
    let json = window_body(&document, vec![TreeWindowRequest { body_key: DRAWING_PLAY_BODY_LAYERS.into(), node_key: "drawing-play-layers".into(), open: Some(false), offset: 0, rows: 0 }]);
    assert!(json.contains("\"total\":300"), "a closed section still stamps its extent: {json}");
    assert!(!json.contains("\"shape-1\""), "a closed section materialises no rows: {json}");

    let nested = window_body(&document, vec![open("drawing-play-layers", 0, 12), TreeWindowRequest { body_key: DRAWING_PLAY_BODY_LAYERS.into(), node_key: nested_path(&["drawing-play-layers", "group-0"]), open: Some(false), offset: 0, rows: 0 }]);
    assert!(nested.contains("\"total\":40"), "a closed group still stamps its extent: {nested}");
    assert!(!nested.contains("\"nested-0\""), "a closed group materialises no children: {nested}");
}

/// 🪟️ Law (c): a host window materialises exactly `[offset, offset + rows)`, keyed by the raw row id —
/// asserted on the section and, independently, on the nested group container.
#[test]
fn host_windows_materialise_exactly_their_slice() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = oversized_document(300, 40);
    let json = window_body(&document, vec![open("drawing-play-layers", 110, 10)]);
    assert!(json.contains("\"offset\":110"), "the section reports its offset: {json}");
    for index in 110..120 {
        assert!(json.contains(&format!("\"shape-{index}\"")), "row {index} is inside the window: {json}");
    }
    assert!(!json.contains("\"shape-109\""), "the row before the window stays out: {json}");
    assert!(!json.contains("\"shape-120\""), "the row after the window stays out: {json}");

    let nested = window_body(&document, vec![open("drawing-play-layers", 0, 1), open(&nested_path(&["drawing-play-layers", "group-0"]), 12, 4)]);
    assert!(nested.contains("\"offset\":12"), "the nested group reports its offset: {nested}");
    for index in 12..16 {
        assert!(nested.contains(&format!("\"nested-{index}\"")), "nested child {index} is inside the window: {nested}");
    }
    assert!(!nested.contains("\"nested-11\""), "the nested child before the window stays out: {nested}");
    assert!(!nested.contains("\"nested-16\""), "the nested child after the window stays out: {nested}");
}

/// 🪟️ Law (d): the tree carries exactly ONE `interactionSelect` binding for the `"strokes"` domain and
/// every layer row — nested rows included — is a pick target through its `granularity` alone, and no
/// row carries an `addLayer` action.
#[test]
fn domain_bound_rows_carry_granularity_and_one_tree_binding() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let json = window_body(&oversized_document(3, 2), Vec::new());
    assert!(json.contains("\"interactionDomain\":\"strokes\""), "the tree binds the strokes domain: {json}");
    assert_eq!(json.matches("interactionSelect").count(), 1, "exactly one tree-level pick binding exists: {json}");
    assert_eq!(json.matches("\"granularity\":\"stroke\"").count(), 5, "every layer row, nested ones included, is a pick target: {json}");
    assert!(!json.contains("addLayer"), "no row dispatches addLayer: {json}");
}

/// 🧲️ Every layer row can be reordered and only a group row also takes rows inside, whichever key sorts first.
#[test]
fn group_rows_carry_the_reorder_and_the_nest_mark() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let json = window_body(&oversized_document(3, 2), Vec::new());
    assert_eq!(json.matches(semio_ui_contract::TREE_ROW_REORDER_MIME).count(), 5, "every row is a drag source: {json}");
    assert_eq!(json.matches(semio_ui_contract::TREE_ROW_NEST_MIME).count(), 1, "only the group takes rows inside: {json}");
}

/// ↕️ Law (d2): the layer tree owns ONE `dropOnLayerTree` drop binding (never `moveLayer` itself) and every
/// layer row — nested ones included — is a reorder source carrying `{layerId}` under the tree-row reorder
/// MIME, so the host can dispatch `dropOnLayerTree` with the released edge and the target row.
#[test]
fn layer_rows_are_reorder_sources_under_one_drop_on_layer_tree_binding() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let json = window_body(&oversized_document(3, 2), Vec::new());
    assert_eq!(json.matches("\"trigger\":\"drop\"").count(), 1, "exactly one tree-level drop binding exists: {json}");
    assert!(json.contains("dropOnLayerTree"), "the drop binding dispatches dropOnLayerTree: {json}");
    assert!(!json.contains("moveLayer"), "the tree does not bind moveLayer: {json}");
    assert_eq!(json.matches(DRAWING_LAYER_REORDER_MIME).count(), 5, "every layer row, nested ones included, carries the reorder payload: {json}");
    assert_eq!(layer_reorder_payload("shape-1"), "{\"layerId\":\"shape-1\"}");
}

/// 🪢️ Law (e): a row is picked under its own key, so every topology identity is the key of its row; a key the
/// topology does not know is pruned from the stored selection and reaches neither copy nor delete.
#[test]
fn every_row_key_is_its_topology_identity() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = oversized_document(3, 2);
    let json = window_body(&document, Vec::new());
    let topology = semio_s_artifact_draw_drawing_editor_interaction::drawing_interaction_topology(&document);
    assert_eq!(topology.ordered.len(), 5);
    for node in &topology.ordered {
        assert!(json.contains(&format!("\"key\":\"{}\"", node.id)), "{} has a row of its own: {json}", node.id);
    }
}
//#endregion 🪟️WindowLaws

fn rendered_json(document: &DrawingSnapshot, labels: &DrawingPlayLabels, rows: u32) -> serde_json::Value {
    let view = ViewModel { tree_windows: vec![open("drawing-play-layers", 0, rows)], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let tree = render(document, labels, &TreeWindows::for_body(&view, DRAWING_PLAY_BODY_LAYERS), "").unwrap();
    serde_json::from_str(&semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).unwrap()).unwrap()
}

#[test]
fn artifact_panel_holds_only_layers_and_the_empty_hint() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for labels in [&DrawingPlayLabels::NATIVE_EN, &DrawingPlayLabels::NATIVE_DE] {
        let empty = DrawingSnapshot::default();
        assert!(matches!(layers_rows(&empty).as_slice(), [LayersRow::Empty]));
        let text = rendered_json(&empty, labels, 11).to_string();
        assert!(text.contains(labels.empty_state.as_str()), "{text}");
        for absent in ["drawing-play-layers.add", "addLayer", "combineBoolean", "importDocument"] {
            assert!(!text.contains(absent), "{absent} is not an artifact row: {text}");
        }
        let document = oversized_document(3, 2);
        assert_eq!(layers_rows(&document).len(), 3);
        assert!(layers_rows(&document).iter().all(|row| matches!(row, LayersRow::Layer(_))));
        let projection = rendered_json(&document, labels, 11);
        let text = projection.to_string();
        assert!(!text.contains("\"activation\""), "no tree row carries an activation verb, only the one tree-level binding dispatches: {text}");
        assert!(!text.contains(labels.empty_state.as_str()), "a populated document shows no empty hint: {text}");
        for layer in ["group-0", "shape-1", "shape-2", "nested-0", "nested-1"] {
            assert!(text.contains(&format!("\"{layer}\"")), "{layer} is a layer row: {text}");
        }
    }
}

#[test]
fn every_layer_kind_stays_reachable_from_the_catalogue() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../📌️panels/🗂️layers/🧪️tests/🧫️fixtures/➕️creation/🔣️.json")).unwrap();
    for labels in [&DrawingPlayLabels::NATIVE_EN, &DrawingPlayLabels::NATIVE_DE] {
        let view = ViewModel { tree_windows: vec![TreeWindowRequest { body_key: semio_s_artifact_draw_drawing_editor_interaction::panels::catalogue::DRAWING_PLAY_BODY_CATALOGUE.into(), node_key: "drawing-play-catalogue".into(), open: Some(true), offset: 0, rows: 20 }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
        let tree = semio_s_artifact_draw_drawing_editor_interaction::panels::catalogue::render(&DrawingSnapshot::default(), labels, &TreeWindows::for_body(&view, semio_s_artifact_draw_drawing_editor_interaction::panels::catalogue::DRAWING_PLAY_BODY_CATALOGUE)).unwrap();
        let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).unwrap();
        for kind in fixture["kinds"].as_array().unwrap() {
            assert!(json.contains(&format!("drawing-play-catalogue.{}", kind.as_str().unwrap())), "{kind} is draggable from the catalogue: {json}");
        }
        assert!(json.contains(semio_s_artifact_draw_drawing_editor_interaction::panels::layers::DRAWING_LAYER_KIND_DRAG_MIME), "{json}");
        for absent in ["combineBoolean", "drawing-play-catalogue.bool."] {
            assert!(!json.contains(absent), "{absent} is a command, not a catalogue entry: {json}");
        }
    }
}


/// 🔎️ A search keeps matches, the groups around them and everything inside a matching group.
#[test]
fn a_search_keeps_matches_their_groups_and_matching_groups_whole() {
    let document = oversized_document(3, 3);
    for (query, expected) in [("nested 1", &["group-0", "nested-1"][..]), ("GROUP", &["group-0", "nested-0", "nested-1", "nested-2"]), ("shape 2", &["shape-2"]), ("absent", &[])] {
        let kept = matching_layers(&document, &DrawingPlayLabels::NATIVE_EN, query).expect("a search");
        let mut kept = kept.into_iter().collect::<Vec<_>>();
        kept.sort();
        assert_eq!(kept, expected, "{query}");
    }
    assert!(matching_layers(&document, &DrawingPlayLabels::NATIVE_EN, "  ").is_none());
}

/// 🔗️ Boolean operand rows are searched by their own name and carry the same rename binding as layer rows.
#[test]
fn boolean_operands_are_searched_and_renamable() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut boolean = semio_s_artifact_draw_drawing_model::create_drawing_boolean_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("Cut".to_string().into()).unwrap(), "Cut", "union", vec!["disc".into(), "ring".into()].into());
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut boolean).id = "cut".into();
    let document = DrawingSnapshot { layers: vec![boolean, shape_layer("disc", "Disc"), shape_layer("ring", "Ring")].into(), ..Default::default() };
    let kept = matching_layers(&document, &DrawingPlayLabels::NATIVE_EN, "ring").expect("a search");
    let operand = semio_s_artifact_draw_drawing_model::drawing_play_boolean_child_row_id(&semio_framework_value::paged::PagedUtf8::<{ usize::MAX }>::from("cut"), "ring");
    assert!(kept.contains("cut") && kept.contains("ring") && kept.contains(operand.as_str()) && !kept.contains("disc"), "{kept:?}");
    let json = window_body(&document, vec![open("drawing-play-layers", 0, 12), open(&nested_path(&["drawing-play-layers", "cut"]), 0, 2)]);
    assert!(json.matches("renameLayer").count() >= 5, "three layer rows and two operand rows rename: {json}");
}
