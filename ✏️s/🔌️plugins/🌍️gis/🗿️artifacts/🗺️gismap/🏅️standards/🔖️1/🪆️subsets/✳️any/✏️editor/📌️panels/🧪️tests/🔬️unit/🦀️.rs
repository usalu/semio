// 🧪️ Aggregated unit tests of the `panels` leaves, one module per leaf.

mod artifact {
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::modes::edit::windows::map::config::MapWindowConfig;
use semio_s_artifact_gis_gismap_gis2d::{editor::gis2d::GIS2D_INTERACTION_DOMAIN, editor::gis2d::GIS2D_FEATURE_GRANULARITY, editor::gis2d::GIS2D_LAYER_GRANULARITY, editor::gis2d::GIS2D_PLAY_APP_ID, editor::gis2d::GIS_MAP_LAYER_IDS};
use semio_plugin::PanelTabKind;
use semio_plugin::TreeWindows;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::panels::artifact::*;
use semio_s_artifact_gis_gismap_gis2d::{GisMapSnapshot, MapFeature};
use crate::unit_tests::context::{app, close, render as render_body};

#[semio_framework_async_macros::async_test]
async fn document_lists_map_layers() {
    let mut app = app().await;
    let json = render_body(&mut app, GIS2D_PLAY_BODY_ARTIFACT).await;
    assert!(json.contains(GIS2D_PLAY_DOCUMENT_LAYERS), "the layer section is this tree's one container: {json}");
    assert!(json.contains("\"raster\""), "a row is keyed by the RAW layer id the `features` domain selects by: {json}");
    drop(json);
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_definition_binds_the_framework_document_tab_to_this_body() {
    let definition = definition();
    assert!(matches!(definition.kind, PanelTabKind::App(ref id) if id == FRAMEWORK_PANEL_TAB_ARTIFACT_ID));
    assert_eq!(definition.body_key.as_deref(), Some(GIS2D_PLAY_BODY_ARTIFACT));
}

//#region 🪟️WindowLaws
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::terminology::gis2d_labels;
use semio_plugin::plugin_app_close_prelude::{BuiltNode, Component};
use semio_plugin::{TreeWindowRequest, ViewModel, INTERACTION_SELECT_ACTION_ID, TREE_WINDOW_DEFAULT_ROWS};
use semio_ui_contract::TreeWindow;

/// 🪟️ The layer roster is a compile-time array, so "oversized" here means oversized RELATIVE TO THE
/// VIEWPORT: a host that measured room for `rows` rows must still be told the full extent of all
/// [`GIS_MAP_LAYER_IDS`] and must still receive only what it asked for.
fn viewport(rows: u32, requests: Vec<TreeWindowRequest>) -> ViewModel {
    ViewModel { tree_windows: requests, tree_viewport_rows: Some(rows), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
}

fn request(open: Option<bool>, offset: u32, rows: u32) -> TreeWindowRequest {
    TreeWindowRequest { body_key: GIS2D_PLAY_BODY_ARTIFACT.into(), node_key: GIS2D_PLAY_DOCUMENT_LAYERS.into(), open, offset, rows }
}

/// 🪗️ The host opening one layer row: layer rows start closed and build their features only when asked.
fn layer_request(layer: &str) -> TreeWindowRequest {
    TreeWindowRequest { node_key: format!("{GIS2D_PLAY_DOCUMENT_LAYERS}{}{layer}", semio_ui_contract::TREE_WINDOW_PATH_SEPARATOR), ..request(Some(true), 0, 48) }
}

fn build(view: &ViewModel) -> BuiltNode {
    render(&GisMapSnapshot::default(), &MapWindowConfig::default(), gis2d_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)), &TreeWindows::for_body(view, GIS2D_PLAY_BODY_ARTIFACT)).expect("gis2d document tree assembly")
}

fn projection(node: BuiltNode) -> String {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("gis2d document tree projection")
}

/// 🧹️ Returns a rendered tree's arena pages before the arena closes.
fn retire(tree: BuiltNode) {
    drop(projection(tree));
}

fn layers_section(tree: &BuiltNode) -> &BuiltNode {
    tree.children.iter().find(|child| child.key.as_str() == GIS2D_PLAY_DOCUMENT_LAYERS).expect("the layer section")
}

fn window_of(node: &BuiltNode) -> TreeWindow {
    match &node.component {
        Component::TreeSection(props) => props.window.expect("a non-empty container stamps its window"),
        _ => panic!("a windowed container is a tree section"),
    }
}

fn row_keys(parent: &BuiltNode) -> Vec<&str> {
    parent.children.iter().map(|row| row.key.as_str()).collect()
}

/// 🪟️ Law (a): a roster past one viewport stamps its FULL extent, materialises no more than the
/// slice it was given, and never invents a `+N` row to stand in for the remainder.
#[semio_framework_async_macros::async_test]
async fn an_oversized_roster_stamps_its_extent_and_materialises_one_viewport() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = viewport(4, Vec::new());
    let tree = build(&view);
    let section = layers_section(&tree);
    assert_eq!(window_of(section).total as usize, GIS_MAP_LAYER_IDS.len(), "the section announces every layer it has");
    assert_eq!(section.children.len(), 4, "a first paint materialises the measured viewport, not the whole roster");
    assert!(section.children.len() <= TREE_WINDOW_DEFAULT_ROWS as usize);
    let json = projection(build(&view));
    assert!(!json.contains(".more"), "a windowed container never mints a continuation key: {json}");
    assert!(!json.contains("\"+"), "a windowed container never mints a `+N` label: {json}");
    retire(tree);
}

/// 🪟️ Law (b): a container the user closed is announced, not built.
#[semio_framework_async_macros::async_test]
async fn a_closed_section_stamps_its_extent_and_builds_no_child() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = viewport(48, vec![request(Some(false), 0, 48)]);
    let tree = build(&view);
    let section = layers_section(&tree);
    assert_eq!(window_of(section).total as usize, GIS_MAP_LAYER_IDS.len(), "a closed section still announces its extent");
    assert!(section.children.is_empty(), "a closed section builds no row");
    retire(tree);
}

/// 🪟️ Law (c): the host names `{offset, rows}` and the guest materialises exactly that half-open
/// range, still keyed by the raw layer id.
#[semio_framework_async_macros::async_test]
async fn a_window_request_materialises_exactly_its_own_range() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = viewport(48, vec![request(None, 4, 3)]);
    let tree = build(&view);
    let section = layers_section(&tree);
    assert_eq!(window_of(section), TreeWindow { row_extent: Default::default(), total: GIS_MAP_LAYER_IDS.len() as u32, offset: 4 });
    let expected: Vec<&str> = GIS_MAP_LAYER_IDS[4..7].iter().map(|(id, _, _)| *id).collect();
    assert_eq!(row_keys(section), expected, "exactly entries [4, 7) keyed by the raw layer id");
    retire(tree);
}

/// 🪟️ Law (d): a domain-bound tree declares its picks on the rows and binds exactly once at the
/// root — no row carries an activate binding or an argument map of its own.
#[semio_framework_async_macros::async_test]
async fn rows_declare_their_granularity_while_the_tree_binds_the_one_interaction_select() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = viewport(48, vec![request(None, 0, 48)]);
    let tree = build(&view);
    let Component::Tree(props) = &tree.component else { panic!("panel tree") };
    assert_eq!(props.interaction_domain.as_ref().map(|domain| domain.as_str()), Some(GIS2D_INTERACTION_DOMAIN));
    let binding = tree.bindings.iter().next().expect("the tree binds the domain select");
    assert_eq!(binding.action.name.as_str(), INTERACTION_SELECT_ACTION_ID);
    assert_eq!(binding.action.scope.as_str(), GIS2D_PLAY_APP_ID);
    assert_eq!(tree.bindings.iter().count(), 1, "exactly one tree-level select, never one per row");
    for row in &layers_section(&tree).children {
        assert!(row.bindings.iter().next().is_none(), "a pick row binds no action of its own: {}", row.key.as_str());
        let Component::TreeItem(props) = &row.component else { panic!("tree item") };
        assert_eq!(props.granularity.as_ref().map(|text| text.as_str()), Some(GIS2D_LAYER_GRANULARITY));
    }
    let json = projection(build(&view));
    assert_eq!(json.matches(INTERACTION_SELECT_ACTION_ID).count(), 1, "the select is authored once for the whole tree: {json}");
    retire(tree);
}

/// 🌳️ The layer rows are the map's entities: localized names (never the raw id as description), the per-entity
/// visibility verb on the row, and the document's features nested under their own layer.
#[semio_framework_async_macros::async_test]
async fn layer_rows_carry_localized_names_a_visibility_row_action_and_their_features() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = GisMapSnapshot { positions: vec![MapFeature { id: "pos-1".into(), data: semio_framework_value::DslValue::Null }], routes: vec![MapFeature { id: "route-1".into(), data: semio_framework_value::DslValue::Null }], ..Default::default() };
    let german = ViewModel::new(semio_ui_locale::Locale::De, semio_ui_locale::Terminology::Native);
    let tree = render(&snapshot, &MapWindowConfig::default(), gis2d_labels(&german), &TreeWindows::for_body(&viewport(48, vec![request(None, 0, 48), layer_request("positions"), layer_request("routes")]), GIS2D_PLAY_BODY_ARTIFACT)).expect("gis2d document tree assembly");
    let layers = layers_section(&tree);
    let water = layers.children.iter().find(|row| row.key.as_str() == "water").expect("the water layer row");
    let Component::TreeItem(props) = &water.component else { panic!("tree item") };
    assert_eq!(props.label.0.as_str(), "Wasser");
    assert!(props.description.is_none(), "the raw id is no description");
    let verbs: Vec<&str> = props.row_actions.iter().map(|action| action.verb.as_str()).collect();
    assert_eq!(verbs, ["toggleLayerVisibility"]);
    assert!(props.target.as_ref().is_some_and(|target| target.activation.is_none()), "the row names its entity, its click is the domain pick");
    let positions = layers.children.iter().find(|row| row.key.as_str() == "positions").expect("the positions layer row");
    let feature_keys: Vec<&str> = positions.children.iter().map(|row| row.key.as_str()).collect();
    assert_eq!(feature_keys, ["pos-1"]);
    let Component::TreeItem(feature) = &positions.children.iter().next().expect("a feature row").component else { panic!("tree item") };
    assert_eq!(feature.granularity.as_ref().map(|text| text.as_str()), Some(GIS2D_FEATURE_GRANULARITY));
    let routes = layers.children.iter().find(|row| row.key.as_str() == "routes").expect("the routes layer row");
    assert_eq!(row_keys(routes), ["route-1"]);
    retire(tree);
}

#[test]
fn named_features_display_labels_with_ids() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = GisMapSnapshot { positions: vec![
        MapFeature { id: "named".into(), data: semio_framework_value::DslValue::Object(vec![("label".into(), semio_framework_value::DslValue::String("Station".into()))]) },
        MapFeature { id: "unnamed".into(), data: semio_framework_value::DslValue::Null },
    ], ..Default::default() };
    let view = viewport(48, vec![request(None, 0, 48), layer_request("positions")]);
    let tree = render(&snapshot, &MapWindowConfig::default(), gis2d_labels(&view), &TreeWindows::for_body(&view, GIS2D_PLAY_BODY_ARTIFACT)).unwrap();
    let positions = layers_section(&tree).children.iter().find(|row| row.key.as_str() == "positions").unwrap();
    let Component::TreeItem(named) = &positions.children.iter().next().unwrap().component else { panic!("tree item") };
    assert_eq!(named.label.0.as_str(), "Station");
    assert_eq!(named.description.as_ref().map(|text| text.as_str()), Some("named"));
    let Component::TreeItem(unnamed) = &positions.children.iter().nth(1).unwrap().component else { panic!("tree item") };
    assert_eq!(unnamed.label.0.as_str(), "unnamed");
    assert!(unnamed.description.is_none());
    retire(tree);
}

/// 🌳️ A hidden layer is dimmed and its row action offers to show it again.
#[semio_framework_async_macros::async_test]
async fn a_hidden_layer_row_is_dimmed_and_offers_show() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut config = MapWindowConfig::default();
    config.layer_visibility.cold_insert("water".into(), false);
    let english = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let tree = render(&GisMapSnapshot::default(), &config, gis2d_labels(&english), &TreeWindows::for_body(&viewport(48, vec![request(None, 0, 48)]), GIS2D_PLAY_BODY_ARTIFACT)).expect("gis2d document tree assembly");
    let water = layers_section(&tree).children.iter().find(|row| row.key.as_str() == "water").expect("the water layer row");
    let Component::TreeItem(props) = &water.component else { panic!("tree item") };
    assert_eq!(props.dimmed, Some(true));
    assert_eq!(props.row_actions.iter().next().and_then(|action| action.label.as_ref()).map(|label| label.0.as_str()), Some("Show"));
    retire(tree);
}

/// 🌳️ The artifact panel is the entity tree only — no action-bound row constructors, buttons or controls.
#[test]
fn the_artifact_panel_source_holds_no_command_or_control_constructors() {
    let source = include_str!("../../🗿️artifact/🦀️.rs");
    for forbidden in ["tree_item_with_action", "activation_target(", "button(", "toggle(", "checkbox(", "gis2d_layer_tree_item", "gis2d_action("] {
        assert!(!source.contains(forbidden), "the artifact panel must not use {forbidden}");
    }
}
//#endregion 🪟️WindowLaws
}

mod catalogue {
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::panels::catalogue::*;
use crate::unit_tests::context::{app, close, render as render_body};

#[semio_framework_async_macros::async_test]
async fn catalogue_lists_layer_toggles() {
    let mut app = app().await;
    assert!(render_body(&mut app, GIS2D_PLAY_BODY_CATALOGUE).await.contains("gis2d-play-catalogue.layer.water"));
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_definition_binds_the_framework_catalogue_tab_to_this_body() {
    assert_eq!(definition().body_key.as_deref(), Some(GIS2D_PLAY_BODY_CATALOGUE));
}
}

mod inspection {
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::modes::edit::windows::map::config::MapWindowConfig;
use semio_s_artifact_gis_gismap_gis2d::{editor::gis2d::Gis2dInteractionSnapshot, editor::gis2d::GIS2D_FEATURE_GRANULARITY, editor::gis2d::GIS_MAP_LAYER_IDS};
use semio_s_artifact_gis_gismap_gis2d::{GisMapSnapshot, GIS_MAP_SCHEMA};
use semio_plugin::PanelGroup;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::panels::inspection::*;
use crate::unit_tests::context::{app, close, render as render_body};

#[semio_framework_async_macros::async_test]
async fn the_inspector_always_summarises_the_schema_and_visible_count() {
    let mut app = app().await;
    let json = render_body(&mut app, GIS2D_PLAY_BODY_INSPECTION).await;
    assert!(json.contains(GIS_MAP_SCHEMA));
    assert!(json.contains(&format!("{}/{}", GIS_MAP_LAYER_IDS.len(), GIS_MAP_LAYER_IDS.len())));
    drop(json);
    close(&mut app);
}

/// 🕹️ The interaction-view threading law for this panel: a `"layer"` pick in the framework-owned
/// `"features"` domain adds that layer's own detail rows, a `"feature"` pick adds the picked
/// feature's id and its document kind, and an empty domain renders the summary alone.
#[semio_framework_async_macros::async_test]
async fn the_inspector_detail_section_follows_the_features_selection() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::io::text::snapshot::default_document();
    let cfg = MapWindowConfig::default();
    let labels = semio_s_artifact_gis_gismap_gis2d::editor::gis2d::terminology::gis2d_labels(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let json = |interaction: &Gis2dInteractionSnapshot| -> String {
        let tree = semio_plugin::built_to_component_tree(render(&document, &cfg, interaction, labels, &semio_plugin::TreeWindows::for_body(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), GIS2D_PLAY_BODY_INSPECTION)).expect("inspector"));
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).expect("inspector projection")
    };

    let empty = json(&Gis2dInteractionSnapshot::default());
    assert!(!empty.contains("gis2d-play-inspector.layer.label"), "an empty domain must render the summary alone: {empty}");

    let layer = Gis2dInteractionSnapshot { granularity: "layer".into(), ids: vec!["routes".into()], hovered_ids: Vec::new() };
    let layer_json = json(&layer);
    assert!(layer_json.contains("gis2d-play-inspector.layer.label"), "a layer pick must add the layer detail section: {layer_json}");
    assert!(layer_json.contains("Routes"), "the layer detail section must name the picked layer: {layer_json}");

    let feature_id = document.positions.first().expect("the default fixture carries a position").id.clone();
    let feature = Gis2dInteractionSnapshot { granularity: GIS2D_FEATURE_GRANULARITY.into(), ids: vec![feature_id.clone()], hovered_ids: Vec::new() };
    let feature_json = json(&feature);
    assert!(feature_json.contains(&feature_id), "a feature pick must name the picked feature: {feature_json}");
    let all = json(&Gis2dInteractionSnapshot { granularity: "layer".into(), ids: vec![feature_id.clone()], hovered_ids: Vec::new() });
    assert!(all.contains("gis2d-play-inspector.feature") && !all.contains("gis2d-play-inspector.layer.label"), "a feature selected under the first granularity is no layer: {all}");
    assert!(feature_json.contains("Position"), "a feature pick must report the document kind it resolves to: {feature_json}");
}

/// 🪞️ B3a2: the "panel reflects state" half of the interaction bar. Before this, NO gis2d panel
/// projected the document — the artifact tree lists the eleven fixed layer ids and the inspector
/// summarised schema + layer visibility + selection size only, so `addFeature`/`deleteFeature` moved
/// the ledger and the edit count while every panel stayed byte-identical. The summary now carries
/// each collection's own extent, so a per-feature verb is visible in the UI it dispatched from.
#[semio_framework_async_macros::async_test]
async fn the_inspector_summary_projects_each_document_collection_extent() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let cfg = MapWindowConfig::default();
    let labels = semio_s_artifact_gis_gismap_gis2d::editor::gis2d::terminology::gis2d_labels(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let json = |document: &GisMapSnapshot| -> String {
        let tree = semio_plugin::built_to_component_tree(render(document, &cfg, &Gis2dInteractionSnapshot::default(), labels, &semio_plugin::TreeWindows::for_body(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), GIS2D_PLAY_BODY_INSPECTION)).expect("inspector"));
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).expect("inspector projection")
    };

    let mut document = semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::io::text::snapshot::default_document();
    let before = json(&document);
    for row in ["gis2d-play-inspector.positions-count", "gis2d-play-inspector.routes-count", "gis2d-play-inspector.regions-count"] {
        assert!(before.contains(row), "the summary must carry {row}: {before}");
    }
    assert!(before.contains(&document.positions.len().to_string()), "the positions row must print the document's own extent: {before}");

    document.positions.push(semio_s_artifact_gis_gismap_gis2d::MapFeature { id: "position-probe".into(), data: semio_framework_value::DslValue::Null });
    let after = json(&document);
    assert_ne!(before, after, "appending one position must move the inspector projection");
    assert!(after.contains(&document.positions.len().to_string()), "the positions row must follow the document: {after}");
}


#[test]
fn later_attributes_remain_editable_and_removable() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let properties = (0..24).map(|i| (format!("property-{i:02}"), semio_framework_value::DslValue::String(format!("value-{i:02}")))).collect();
    let document = GisMapSnapshot { positions: vec![semio_s_artifact_gis_gismap_gis2d::MapFeature { id: "position".into(), data: semio_framework_value::DslValue::Object(properties) }], ..Default::default() };
    let selection = Gis2dInteractionSnapshot { granularity: GIS2D_FEATURE_GRANULARITY.into(), ids: vec!["position".into()], hovered_ids: Vec::new() };
    let view = semio_plugin::ViewModel { tree_windows: vec![semio_plugin::TreeWindowRequest { body_key: GIS2D_PLAY_BODY_INSPECTION.into(), node_key: "gis2d-play-inspector.properties".into(), open: Some(true), offset: 16, rows: 8 }], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let labels = semio_s_artifact_gis_gismap_gis2d::editor::gis2d::terminology::gis2d_labels(&view);
    let tree = render(&document, &MapWindowConfig::default(), &selection, labels, &semio_plugin::TreeWindows::for_body(&view, GIS2D_PLAY_BODY_INSPECTION)).unwrap();
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).unwrap();
    assert!(json.contains("\"total\":24") && json.contains("\"offset\":16"), "{json}");
    assert!(json.contains("property-23") && json.contains("value-23"), "{json}");
    assert!(json.contains("setFeatureProperty") && json.contains("removeFeatureProperty"), "{json}");
    assert!(!json.contains("property-15"), "{json}");
    let small = GisMapSnapshot { positions: vec![semio_s_artifact_gis_gismap_gis2d::MapFeature { id: "position".into(), data: semio_framework_value::DslValue::Object(vec![("only".into(), semio_framework_value::DslValue::String("value".into()))]) }], ..Default::default() };
    let tree = render(&small, &MapWindowConfig::default(), &selection, labels, &semio_plugin::TreeWindows::for_body(&view, GIS2D_PLAY_BODY_INSPECTION)).unwrap();
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).unwrap();
    assert!(json.contains("\"total\":1") && json.contains("\"offset\":0") && json.contains("only"), "{json}");
}

#[test]
fn selected_position_details_project_exact_payload_and_localized_labels() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../🧪️tests/🧫️fixtures/position-details.json")).unwrap();
    let config = MapWindowConfig::default();
    for case in fixture["cases"].as_array().unwrap() {
        let map = GisMapSnapshot {
            positions: vec![semio_s_artifact_gis_gismap_gis2d::MapFeature {
                id: "position-1".into(),
                data: semio_framework_value::DslValue::from(&case["data"]),
            }],
            ..GisMapSnapshot::default()
        };
        let selection = Gis2dInteractionSnapshot {
            granularity: GIS2D_FEATURE_GRANULARITY.into(),
            ids: vec![case["selected"].as_str().unwrap().into()],
            hovered_ids: Vec::new(),
        };
        for (locale, language) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
            let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
            let labels = semio_s_artifact_gis_gismap_gis2d::editor::gis2d::terminology::gis2d_labels(&view);
            let tree = render(&map, &config, &selection, labels, &semio_plugin::TreeWindows::for_body(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), GIS2D_PLAY_BODY_INSPECTION)).expect("inspector");
            let section = tree.children.iter().find(|node| node.key.as_str() == "gis2d-play-inspector.feature").expect("feature section");
            for name in ["label", "longitude", "latitude"] {
                let key = format!("gis2d-play-inspector.feature.{name}");
                let row = section.children.iter().find(|node| node.key.as_str() == key.as_str());
                match case["expected"][name].as_str() {
                    Some(value) => {
                        let row = row.expect(&key);
                        let semio_plugin::plugin_app_close_prelude::Component::TreeItem(props) = &row.component else { panic!("expected tree item {key}") };
                        if name == "label" {
                            let control = row.children.iter().next().expect("label control");
                            let semio_plugin::plugin_app_close_prelude::Component::Input(input) = &control.component else { panic!("expected input {key}") };
                            assert_eq!(input.value.as_str(), value);
                        } else {
                            assert_eq!(props.description.as_ref().map(|text| text.as_str()), Some(value));
                        }
                        assert_eq!(props.label.0.as_str(), fixture["labels"][language][name].as_str().unwrap());
                    }
                    None => assert!(row.is_none(), "unexpected row {key} for {}", case["id"]),
                }
            }
            semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).expect("inspector projection");
        }
    }
}

/// 🧮️ Every case of the neutral inspector fixture renders the named rows with the localized values and verbs.
#[test]
fn inspector_rows_follow_the_neutral_fixture_in_english_and_german() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let document = semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::io::text::snapshot::gis_map_document_from_descriptor_json(&fixture["document"].to_string());
    for case in fixture["cases"].as_array().unwrap() {
        let selection = Gis2dInteractionSnapshot {
            granularity: case["granularity"].as_str().unwrap().into(),
            ids: case["ids"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect(),
            hovered_ids: Vec::new(),
        };
        for (locale, language) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
            let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
            let labels = semio_s_artifact_gis_gismap_gis2d::editor::gis2d::terminology::gis2d_labels(&view);
            let tree = semio_plugin::built_to_component_tree(render(&document, &MapWindowConfig::default(), &selection, labels, &semio_plugin::TreeWindows::for_body(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), GIS2D_PLAY_BODY_INSPECTION)).expect("inspector"));
            let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).expect("inspector projection");
            for expected in case["contains"]["all"].as_array().unwrap().iter().chain(case["contains"][language].as_array().unwrap()) {
                assert!(json.contains(expected.as_str().unwrap()), "{} {language} misses {expected}: {json}", case["id"]);
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn the_definition_binds_the_framework_inspection_tab_to_this_body() {
    let definition = definition();
    assert!(matches!(definition.group, PanelGroup::Details));
    assert_eq!(definition.body_key.as_deref(), Some(GIS2D_PLAY_BODY_INSPECTION));
}
}
