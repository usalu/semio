use crate::editor::puzzle2d::terminology::Puzzle2dLabels;
use crate::editor::puzzle2d::snapshot::Puzzle2dScene;
use semio_plugin::BuiltNode;
use semio_plugin::TreeWindows;
use semio_framework_pack_json::{json, Value};
#[allow(unused_imports)]
use crate::editor::puzzle2d::{snapshot::inferred_kind_entries, snapshot::kind_catalog_entries, interaction::ui_label, snapshot::PUZZLE2D_PLAY_CONTROLLER_ID};
#[allow(unused_imports)]
use semio_plugin::tree_item_with_action;
#[allow(unused_imports)]
use semio_plugin::tree_item_with_action_draggable;
#[allow(unused_imports)]
use semio_plugin::ActionFactory;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::PanelGroup;
#[allow(unused_imports)]
use semio_plugin::PanelTabDefinition;
#[allow(unused_imports)]
use semio_plugin::PanelTabKind;
#[allow(unused_imports)]
use semio_plugin::PanelTreeBuilder;
#[allow(unused_imports)]
use semio_plugin::PluginAssemblyError;
#[allow(unused_imports)]
use semio_plugin::UiMapBuilder;
#[allow(unused_imports)]
use semio_plugin::UiText;
#[allow(unused_imports)]
use semio_plugin::UiValue;
#[allow(unused_imports)]
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
#[allow(unused_imports)]
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;
use crate::editor::puzzle2d::panels::catalogue::*;

//#region 🪟️WindowLaws
const RETIREMENT_DRAIN_STEPS: usize = 4096;
/// 🏗️ Past `TREE_WINDOW_DEFAULT_ROWS` and past `UI_BUILT_CHILDREN_MAX`, so the catalogue cannot fit
/// one paint — the shape a manifest-wide kind catalogue really has.
const SCALE_KINDS: usize = 200;

fn drain_retired_ui_owners() {
    for _ in 0..RETIREMENT_DRAIN_STEPS {
        if semio_ui_contract::close_built_node_page_one() {
            break;
        }
    }
    for _ in 0..RETIREMENT_DRAIN_STEPS {
        if semio_ui_contract::close_ui_value_page_one() {
            break;
        }
    }
}

fn labels() -> &'static Puzzle2dLabels {
    crate::editor::puzzle2d::terminology::puzzle2d_labels(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native))
}

/// 🏗️ A synthetic snapshot whose `meta.kindCatalogs.nodes` carries `kinds` rows.
fn scaled_scene(kinds: usize) -> Puzzle2dScene {
    let rows: Vec<Value> = (0..kinds).map(|index| json!({ "id": format!("kind-{index}"), "name": format!("Kind {index}") })).collect();
    Puzzle2dScene {
        board_snapshot: json!({ "schema": crate::editor::puzzle2d::snapshot::PUZZLE2D_BOARD_SNAPSHOT_SCHEMA, "nodes": [], "edges": [], "meta": { "kindCatalogs": { "nodes": rows, "handles": [], "edges": [] } } }),
        runtime: crate::editor::puzzle2d::config::Puzzle2dPlayRuntime::default(),
        active_utility: String::new(),
        interaction: crate::editor::puzzle2d::snapshot::Puzzle2dInteractionSnapshot::default(),
    }
}

fn window_of(node: &BuiltNode) -> Option<semio_ui_contract::TreeWindow> {
    match &node.component {
        semio_ui_contract::Component::TreeSection(props) => props.window,
        semio_ui_contract::Component::TreeItem(props) => props.window,
        _ => None,
    }
}

/// 🧾️ The body as JSON. A built tree's children travel as retained pages, so the projection helper —
/// not `serde_json` on the root — is what walks and retires them.
fn body_json(tree: BuiltNode) -> String {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).expect("retire the rendered body")
}

fn child_of<'a>(node: &'a BuiltNode, key: &str) -> &'a BuiltNode {
    node.children.iter().find(|child| child.key.as_str() == key).unwrap_or_else(|| panic!("container {key} must exist"))
}

fn request(node_key: &str, open: Option<bool>, offset: u32, rows: u32) -> semio_plugin::TreeWindowRequest {
    semio_plugin::TreeWindowRequest { body_key: PUZZLE2D_PLAY_BODY_CATALOGUE.into(), node_key: node_key.into(), open, offset, rows }
}

/// 🪟️ (a)+(b) An oversized catalogue stamps every section's full extent, materialises no more than
/// its slice, closes the sections the author closed, and carries no `+N` row.
#[test]
fn the_catalogue_stamps_every_section_and_never_pages() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    drain_retired_ui_owners();
    let scene = scaled_scene(SCALE_KINDS);
    let windows = TreeWindows::unhosted();
    let tree = render_snapshot(&scene.board_snapshot, labels(), &windows).expect("an oversized catalogue must be admitted");
    let nodes = child_of(&tree, NODES_SECTION);
    assert_eq!(window_of(nodes).expect("the nodes section must stamp its window").total as usize, SCALE_KINDS);
    assert!(!nodes.children.is_empty(), "the open nodes section must materialise its first window");
    assert!(nodes.children.len() <= semio_ui_contract::UI_BUILT_CHILDREN_MAX);
    for section in [HANDLES_SECTION, EDGES_SECTION] {
        let container = child_of(&tree, section);
        assert_eq!(container.children.len(), 1, "an empty section shows exactly its placeholder row");
    }
    let body = body_json(tree);
    assert!(!body.contains(".more"), "a windowed catalogue carries no continuation key");
    assert!(!body.contains("\"+"), "a windowed catalogue carries no `+N` label");
    drain_retired_ui_owners();
}

/// 🎯️ The verb a row activates — its ONE target's activation.
fn activation_of(row: &BuiltNode) -> Option<String> {
    match &row.component {
        semio_ui_contract::Component::TreeItem(props) => props.target.as_ref().and_then(|target| target.activation.as_ref()).map(|activation| activation.as_str().to_string()),
        _ => None,
    }
}

/// 🪟️ (c) A host window materialises exactly `[offset, offset + rows)`; every catalogue row keeps
/// its own `addNode` activation, because a catalogue row is not a pick target.
#[test]
fn a_catalogue_window_materialises_its_slice_with_row_activations_intact() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    drain_retired_ui_owners();
    let scene = scaled_scene(SCALE_KINDS);
    let (offset, rows) = (40u32, 9u32);
    let view = semio_plugin::ViewModel { tree_windows: vec![request(NODES_SECTION, Some(true), offset, rows)], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let windows = TreeWindows::for_body(&view, PUZZLE2D_PLAY_BODY_CATALOGUE);
    let tree = render_snapshot(&scene.board_snapshot, labels(), &windows).expect("a windowed catalogue must be admitted");
    let nodes = child_of(&tree, NODES_SECTION);
    assert_eq!(window_of(nodes).expect("stamped window").offset, offset);
    assert_eq!(nodes.children.len(), rows as usize);
    let keys: Vec<String> = nodes.children.iter().map(|child| child.key.as_str().to_string()).collect();
    let expected: Vec<String> = (offset..offset + rows).map(|index| format!("{NODES_SECTION}.kind-{index}")).collect();
    assert_eq!(keys, expected);
    for row in nodes.children.iter() {
        assert_eq!(activation_of(row).as_deref(), Some("addNode"), "catalogue row {} keeps its own addNode activation", row.key.as_str());
    }
    drop(tree);
    drain_retired_ui_owners();
}
#[test]
fn handle_and_edge_catalogue_rows_do_not_activate_node_placement() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    drain_retired_ui_owners();
    let mut scene = scaled_scene(1);
    let kinds = scene.board_snapshot.get_mut("meta").unwrap().get_mut("kindCatalogs").unwrap().as_object_mut().unwrap();
    kinds.insert("handles".into(), json!([{ "id": "joint", "name": "Joint" }]));
    kinds.insert("edges".into(), json!([{ "id": "link", "name": "Link" }]));
    let view = semio_plugin::ViewModel {
        tree_windows: vec![request(HANDLES_SECTION, Some(true), 0, 10), request(EDGES_SECTION, Some(true), 0, 10)],
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let windows = TreeWindows::for_body(&view, PUZZLE2D_PLAY_BODY_CATALOGUE);
    let tree = render_snapshot(&scene.board_snapshot, labels(), &windows).expect("catalogue sections");
    assert_eq!(activation_of(child_of(child_of(&tree, NODES_SECTION), &format!("{NODES_SECTION}.kind-0"))).as_deref(), Some("addNode"));
    for (section, id) in [(HANDLES_SECTION, "joint"), (EDGES_SECTION, "link")] {
        let row = child_of(child_of(&tree, section), &format!("{section}.{id}"));
        let semio_ui_contract::Component::TreeItem(props) = &row.component else { panic!("catalogue row") };
        assert!(props.target.is_none(), "read-only kind description {id} has no mutation or drag target");
    }
    drop(tree);
    drain_retired_ui_owners();
}
//#endregion 🪟️WindowLaws
