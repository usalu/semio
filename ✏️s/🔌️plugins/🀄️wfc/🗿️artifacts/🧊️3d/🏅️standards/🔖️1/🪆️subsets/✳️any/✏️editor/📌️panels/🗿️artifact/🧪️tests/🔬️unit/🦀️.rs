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
    TreeWindowRequest { body_key: WFC_3D_BODY_ARTIFACT.into(), node_key: node_key.into(), open, offset, rows }
}

fn sample() -> Wfc3dSnapshot {
    crate::examples::two_room_corridor::snapshot()
}

fn oversized(count: usize) -> Wfc3dSnapshot {
    let mut snapshot = sample();
    snapshot.slots = (0..count).map(|index| Slot3d { id: format!("s{index:03}"), ..Slot3d::default() }).collect();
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

fn assert_rows_carry_no_bindings(node: &BuiltNode) {
    if node.key.as_str() == WFC_3D_TREE_SOLVER {
        return;
    }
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
    assert_eq!(definition.body_key.as_deref(), Some(WFC_3D_BODY_ARTIFACT));
    let editor = crate::editor::wfc3d::create_wfc3d_editor();
    let workbench: Vec<_> = editor.panel_tabs.iter().filter(|tab| tab.group == PanelGroup::Workbench).collect();
    assert_eq!(workbench.first().and_then(|tab| tab.body_key.as_deref()), Some(WFC_3D_BODY_ARTIFACT));
    assert!(editor.interactions.iter().any(|domain| domain.id == WFC_3D_INTERACTION_DOMAIN));
}

#[test]
fn the_tree_lists_every_entity_kind_under_one_select_binding() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = sample();
    let tree = render(&snapshot, &view(Vec::new())).expect("the artifact tree builds");
    assert_eq!(extent(find(&tree, WFC_3D_TREE_SLOTS)).0 as usize, snapshot.slots.len());
    assert_eq!(extent(find(&tree, WFC_3D_TREE_EDGES)).0 as usize, snapshot.edges.len());
    assert_eq!(extent(find(&tree, WFC_3D_TREE_TILES)).0 as usize, snapshot.tiles.len());
    assert_eq!(extent(find(&tree, WFC_3D_TREE_RULES)).0 as usize, snapshot.rules.len());
    assert_eq!(tree.bindings.len(), 1);
    assert_eq!(tree.bindings.iter().next().expect("the tree binding").action.name.as_str(), INTERACTION_SELECT_ACTION_ID);
    assert_rows_carry_no_bindings(&tree);
    let first = find(&tree, WFC_3D_TREE_SLOTS).children.iter().next().expect("a first entity row");
    assert_eq!(first.key.as_str(), slot_target_id(&snapshot.slots[0]));
    let Component::TreeItem(props) = &first.component else { panic!("not a tree row") };
    assert_eq!(props.granularity.as_ref().map(UiText::as_str), Some(WFC_3D_GRANULARITY_SLOT));
}

#[test]
fn an_empty_first_section_shows_exactly_one_hint_and_no_other_section_does() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = sample();
    snapshot.slots.clear();
    snapshot.edges.clear();
    snapshot.tiles.clear();
    snapshot.rules.clear();
    let tree = render(&snapshot, &view(Vec::new())).expect("the artifact tree builds");
    assert_eq!(find(&tree, WFC_3D_TREE_SLOTS).children.len(), 1);
    assert_eq!(find(&tree, WFC_3D_TREE_EDGES).children.len(), 0);
    assert_eq!(find(&tree, WFC_3D_TREE_TILES).children.len(), 0);
    assert_eq!(find(&tree, WFC_3D_TREE_RULES).children.len(), 0);
}

#[test]
fn an_oversized_section_stamps_its_total_and_materialises_at_most_a_slice() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let tree = render(&oversized(OVERSIZED), &view(Vec::new())).expect("the artifact tree builds");
    let section = find(&tree, WFC_3D_TREE_SLOTS);
    assert_eq!(extent(section), (OVERSIZED as u32, 0));
    assert!(section.children.len() < OVERSIZED);
}

#[test]
fn a_closed_section_builds_no_children_and_a_window_request_materialises_its_slice() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let closed = render(&oversized(OVERSIZED), &view(vec![request(WFC_3D_TREE_SLOTS, Some(false), 0, 32)])).expect("the artifact tree builds");
    assert_eq!(extent(find(&closed, WFC_3D_TREE_SLOTS)), (OVERSIZED as u32, 0));
    assert_eq!(find(&closed, WFC_3D_TREE_SLOTS).children.len(), 0);
    let snapshot = oversized(OVERSIZED);
    let windowed = render(&snapshot, &view(vec![request(WFC_3D_TREE_SLOTS, Some(true), 120, 5)])).expect("the artifact tree builds");
    let section = find(&windowed, WFC_3D_TREE_SLOTS);
    assert_eq!(extent(section), (OVERSIZED as u32, 120));
    let keys: Vec<String> = section.children.iter().map(|child| child.key.as_str().to_string()).collect();
    assert_eq!(keys, snapshot.slots[120..125].iter().map(slot_target_id).collect::<Vec<_>>());
}

#[test]
fn the_topology_addresses_exactly_the_rendered_rows() {
    let snapshot = sample();
    let topology = interaction_topology(&snapshot);
    let ids: Vec<&str> = topology.domains[WFC_3D_INTERACTION_DOMAIN].ordered.iter().map(|node| node.id.as_str()).collect();
    let mut expected: Vec<String> = Vec::new();
    expected.extend(snapshot.slots.iter().map(slot_target_id));
    expected.extend(snapshot.edges.iter().map(edge_target_id));
    expected.extend(snapshot.tiles.iter().map(tile_target_id));
    expected.extend(snapshot.rules.iter().map(rule_target_id));
    assert_eq!(ids, expected.iter().map(String::as_str).collect::<Vec<_>>());
}

fn texts(node: &BuiltNode) -> Vec<String> {
    node.children.iter().filter_map(|row| match &row.component { Component::TreeItem(props) => Some(format!("{:?} {}", props.label, props.description.as_ref().map(UiText::as_str).unwrap_or_default())), _ => None }).collect()
}

#[test]
fn the_solver_section_shows_the_current_settings_read_only_in_both_languages_and_one_button_opens_the_command() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = sample();
    snapshot.solver = Wfc3dSolver { heuristic: Wfc3dHeuristic::Mrv, max_backtracks: Some(40), restart: crate::schema::snapshot::Wfc3dRestart { kind: Wfc3dRestartKind::Fixed, base: Some(100), factor: None }, max_attempts: 3 };
    let english = render(&snapshot, &view(Vec::new())).expect("the artifact tree builds");
    let rows = texts(find(&english, WFC_3D_TREE_SOLVER)).join("|");
    assert!(rows.contains("Fewest options first") && rows.contains("40") && rows.contains("Fixed (100)") && rows.contains("Max attempts") && rows.contains(" 3"), "{rows}");
    let german = render(&snapshot, &ViewModel::new(Locale::De, Terminology::Native)).expect("the artifact tree builds");
    let rows = texts(find(&german, WFC_3D_TREE_SOLVER)).join("|");
    assert!(rows.contains("Wenigste Optionen zuerst") && rows.contains("Max. Versuche") && rows.contains(" 3") && rows.contains("Fest (100)"), "{rows}");
    let button = find(&english, "wfc-wfc3d-artifact.solver.change");
    assert!(matches!(button.component, Component::TreeItem(_)));
    assert!(texts(find(&german, WFC_3D_TREE_SOLVER)).last().expect("the button row").contains("Solver ändern"));
    assert!(texts(find(&english, WFC_3D_TREE_SOLVER)).last().expect("the button row").contains("Change solver"));
    assert_eq!(english.bindings.len(), 1);
}

#[test]
fn the_default_solver_reads_as_unlimited_single_attempt() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let tree = render(&sample(), &view(Vec::new())).expect("the artifact tree builds");
    let rows = texts(find(&tree, WFC_3D_TREE_SOLVER)).join("|");
    assert!(rows.contains("Weighted entropy") && rows.contains("unlimited") && rows.contains("Never") && rows.contains("Max attempts") && rows.contains(" 1"), "{rows}");
}
