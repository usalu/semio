use super::*;
use semio_plugin::BuiltNode;
use semio_plugin::Component;
use semio_plugin::TreeWindowRequest;
use semio_plugin::INTERACTION_SELECT_ACTION_ID;
use semio_ui_locale::Terminology;

const OVERSIZED: usize = 200;

fn view(requests: Vec<TreeWindowRequest>) -> ViewModel {
    ViewModel { tree_windows: requests, ..ViewModel::new(Locale::En, Terminology::Native) }
}

fn request(node_key: &str, open: Option<bool>, offset: u32, rows: u32) -> TreeWindowRequest {
    TreeWindowRequest { body_key: WFC_GRID2D_BODY_ARTIFACT.into(), node_key: node_key.into(), open, offset, rows }
}

fn sample() -> Grid2dSnapshot {
    let mut document = crate::examples::grid2d::terrain::document();
    document.masked = vec![crate::schema::snapshot::WfcCell2d { x: 1, y: 1 }];
    document
}

fn oversized(count: usize) -> Grid2dSnapshot {
    let mut snapshot = sample();
    snapshot.masked.clear();
    snapshot.pinned = (0..count).map(|index| WfcPinnedCell2d { x: index as u32, y: 0, tile_id: String::new() }).collect();
    snapshot
}

fn find<'a>(root: &'a BuiltNode, key: &str) -> &'a BuiltNode {
    fn walk<'a>(node: &'a BuiltNode, key: &str) -> Option<&'a BuiltNode> {
        if node.key.as_str() == key {
            return Some(node);
        }
        node.children.iter().find_map(|child| walk(child, key))
    }
    walk(root, key).unwrap_or_else(|| panic!("no node keyed {key}"))
}

fn extent(node: &BuiltNode) -> (u32, u32) {
    let Component::TreeSection(props) = &node.component else { panic!("{} is not a section", node.key.as_str()) };
    let window = props.window.unwrap_or_else(|| panic!("{} stamps no window", node.key.as_str()));
    (window.total, window.offset)
}

/// 🧹️ Returns a rendered tree's arena pages before the arena closes.
fn retire(tree: BuiltNode) {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).expect("the fixture tree projects");
}

fn assert_rows_carry_no_bindings(node: &BuiltNode) {
    if let Component::TreeItem(_) = &node.component {
        assert!(node.bindings.is_empty(), "{} carries a binding of its own", node.key.as_str());
    }
    for child in node.children.iter() {
        assert_rows_carry_no_bindings(child);
    }
}

#[test]
fn the_definition_binds_the_framework_artifact_tab_first_in_the_workbench() {
    let definition = definition();
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_ARTIFACT_ID);
    assert_eq!(definition.group, PanelGroup::Workbench);
    assert_eq!(definition.body_key.as_deref(), Some(WFC_GRID2D_BODY_ARTIFACT));
    let editor = crate::editor::grid2d::create_grid2d_editor();
    let workbench: Vec<_> = editor.panel_tabs.iter().filter(|tab| tab.group == PanelGroup::Workbench).collect();
    assert_eq!(workbench.first().and_then(|tab| tab.body_key.as_deref()), Some(WFC_GRID2D_BODY_ARTIFACT));
    assert!(editor.interactions.iter().any(|domain| domain.id == crate::editor::grid2d::cells::DOMAIN));
}

#[test]
fn the_tree_lists_every_entity_kind_under_one_select_binding() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = sample();
    let tree = render(&snapshot, &view(Vec::new())).expect("the artifact tree builds");
    assert_eq!(extent(find(&tree, WFC_GRID2D_TREE_TILES)).0 as usize, snapshot.tiles.len());
    assert_eq!(extent(find(&tree, WFC_GRID2D_TREE_RULES)).0 as usize, snapshot.rules.len());
    assert_eq!(extent(find(&tree, WFC_GRID2D_TREE_PINS)).0 as usize, snapshot.pinned.len());
    assert_eq!(extent(find(&tree, WFC_GRID2D_TREE_MASKS)).0 as usize, snapshot.masked.len());
    assert_eq!(extent(find(&tree, WFC_GRID2D_TREE_SOLVER)).0, 4);
    assert_eq!(tree.bindings.len(), 1);
    assert_eq!(tree.bindings.iter().next().expect("the tree binding").action.name.as_str(), INTERACTION_SELECT_ACTION_ID);
    assert_rows_carry_no_bindings(&tree);
    assert!(find(&tree, WFC_GRID2D_TREE_SOLVER).children.iter().all(|row| row.children.is_empty()), "a solver row offers no value-less change");
    assert!(find(&tree, WFC_GRID2D_TREE_TILES).children.iter().all(|row| row.children.len() == 1), "a tile row only offers deleting");
    let first = find(&tree, WFC_GRID2D_TREE_TILES).children.iter().next().expect("a first entity row");
    assert_eq!(first.key.as_str(), tile_target_id(&snapshot.tiles[0]));
    let Component::TreeItem(props) = &first.component else { panic!("not a tree row") };
    assert_eq!(props.granularity.as_ref().map(UiText::as_str), Some(crate::editor::grid2d::cells::GRANULARITY_TILE));
    retire(tree);
}

#[test]
fn an_empty_first_section_shows_exactly_one_hint_and_no_other_section_does() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = sample();
    snapshot.tiles.clear();
    snapshot.rules.clear();
    snapshot.pinned.clear();
    snapshot.masked.clear();
    snapshot.restricted.clear();
    let tree = render(&snapshot, &view(Vec::new())).expect("the artifact tree builds");
    assert_eq!(find(&tree, WFC_GRID2D_TREE_TILES).children.len(), 1);
    assert_eq!(find(&tree, WFC_GRID2D_TREE_RULES).children.len(), 0);
    assert_eq!(find(&tree, WFC_GRID2D_TREE_PINS).children.len(), 0);
    assert_eq!(find(&tree, WFC_GRID2D_TREE_MASKS).children.len(), 0);
    assert_eq!(find(&tree, WFC_GRID2D_TREE_SOLVER).children.len(), 4);
    retire(tree);
}

#[test]
fn an_oversized_section_stamps_its_total_and_materialises_at_most_a_slice() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let tree = render(&oversized(OVERSIZED), &view(Vec::new())).expect("the artifact tree builds");
    let section = find(&tree, WFC_GRID2D_TREE_PINS);
    assert_eq!(extent(section), (OVERSIZED as u32, 0));
    assert!(section.children.len() < OVERSIZED);
    retire(tree);
}

#[test]
fn a_closed_section_builds_no_children_and_a_window_request_materialises_its_slice() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let closed = render(&oversized(OVERSIZED), &view(vec![request(WFC_GRID2D_TREE_PINS, Some(false), 0, 32)])).expect("the artifact tree builds");
    assert_eq!(extent(find(&closed, WFC_GRID2D_TREE_PINS)), (OVERSIZED as u32, 0));
    assert_eq!(find(&closed, WFC_GRID2D_TREE_PINS).children.len(), 0);
    let snapshot = oversized(OVERSIZED);
    let windowed = render(&snapshot, &view(vec![request(WFC_GRID2D_TREE_PINS, Some(true), 120, 5)])).expect("the artifact tree builds");
    let section = find(&windowed, WFC_GRID2D_TREE_PINS);
    assert_eq!(extent(section), (OVERSIZED as u32, 120));
    let keys: Vec<String> = section.children.iter().map(|child| child.key.as_str().to_string()).collect();
    assert_eq!(keys, snapshot.pinned[120..125].iter().map(pin_target_id).collect::<Vec<_>>());
    retire(closed);
    retire(windowed);
}

#[test]
fn the_topology_addresses_every_tile_rule_and_cell() {
    let snapshot = sample();
    let topology = interaction_topology(&snapshot);
    let ids: Vec<&str> = topology.domains[crate::editor::grid2d::cells::DOMAIN].ordered.iter().map(|node| node.id.as_str()).collect();
    let mut expected: Vec<String> = Vec::new();
    expected.extend(snapshot.tiles.iter().map(tile_target_id));
    expected.extend(snapshot.rules.iter().map(rule_target_id));
    for y in 0..snapshot.height {
        expected.extend((0..snapshot.width).map(|x| format!("cell:{x}:{y}")));
    }
    assert_eq!(ids, expected.iter().map(String::as_str).collect::<Vec<_>>());
}
