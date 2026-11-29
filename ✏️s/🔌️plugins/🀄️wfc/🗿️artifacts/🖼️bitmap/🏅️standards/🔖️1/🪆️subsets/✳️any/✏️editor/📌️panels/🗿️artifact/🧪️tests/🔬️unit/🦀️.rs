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
    TreeWindowRequest { body_key: WFC_BITMAP_BODY_ARTIFACT.into(), node_key: node_key.into(), open, offset, rows }
}

fn oversized(count: usize) -> BitmapSnapshot {
    let mut snapshot = crate::examples::rooms_16::snapshot();
    snapshot.pinned = (0..count).map(|index| BitmapPinnedPixel { x: index as u32, y: 0, color: 0 }).collect();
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

fn assert_tree_only(node: &BuiltNode) {
    if let Component::TreeItem(_) = &node.component {
        assert!(node.bindings.is_empty(), "{} carries a binding of its own", node.key.as_str());
    }
    for child in node.children.iter() {
        assert_tree_only(child);
    }
}

#[test]
fn the_definition_binds_the_framework_artifact_tab_first_in_the_workbench() {
    let definition = definition();
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_ARTIFACT_ID);
    assert_eq!(definition.group, PanelGroup::Workbench);
    assert_eq!(definition.body_key.as_deref(), Some(WFC_BITMAP_BODY_ARTIFACT));
    let editor = crate::editor::bitmap::create_bitmap_editor();
    let workbench: Vec<_> = editor.panel_tabs.iter().filter(|tab| tab.group == PanelGroup::Workbench).collect();
    assert_eq!(workbench.first().and_then(|tab| tab.body_key.as_deref()), Some(WFC_BITMAP_BODY_ARTIFACT));
    assert!(editor.interactions.iter().any(|domain| domain.id == WFC_BITMAP_INTERACTION_ARTIFACT));
}

#[test]
fn the_tree_lists_palette_colours_and_pins_under_one_select_binding() {
    let snapshot = crate::examples::rooms_16::snapshot();
    let tree = render(&snapshot, &view(Vec::new())).expect("the artifact tree builds");
    assert_eq!(extent(find(&tree, WFC_BITMAP_TREE_COLORS)).0 as usize, snapshot.input.palette.len());
    assert_eq!(extent(find(&tree, WFC_BITMAP_TREE_PINS)).0 as usize, snapshot.pinned.len());
    assert_eq!(tree.bindings.len(), 1);
    assert_eq!(tree.bindings.iter().next().expect("the tree binding").action.name.as_str(), INTERACTION_SELECT_ACTION_ID);
    assert_tree_only(&tree);
    let first = find(&tree, WFC_BITMAP_TREE_COLORS).children.iter().next().expect("a colour row");
    assert_eq!(first.key.as_str(), color_target_id(0));
    let Component::TreeItem(props) = &first.component else { panic!("not a tree row") };
    assert_eq!(props.granularity.as_ref().map(UiText::as_str), Some(WFC_BITMAP_GRANULARITY_COLOR));
}

#[test]
fn an_empty_palette_shows_exactly_one_hint() {
    let mut snapshot = crate::examples::rooms_16::snapshot();
    snapshot.input.palette.clear();
    snapshot.pinned.clear();
    let tree = render(&snapshot, &view(Vec::new())).expect("the artifact tree builds");
    assert_eq!(find(&tree, WFC_BITMAP_TREE_COLORS).children.len(), 1);
    assert_eq!(find(&tree, WFC_BITMAP_TREE_PINS).children.len(), 0);
}

#[test]
fn an_oversized_pin_list_stamps_its_total_and_materialises_at_most_a_slice() {
    let tree = render(&oversized(OVERSIZED), &view(Vec::new())).expect("the artifact tree builds");
    let pins = find(&tree, WFC_BITMAP_TREE_PINS);
    assert_eq!(extent(pins), (OVERSIZED as u32, 0));
    assert!(pins.children.len() < OVERSIZED);
}

#[test]
fn a_closed_section_builds_no_children_and_a_window_request_materialises_its_slice() {
    let closed = render(&oversized(OVERSIZED), &view(vec![request(WFC_BITMAP_TREE_PINS, Some(false), 0, 32)])).expect("the artifact tree builds");
    assert_eq!(extent(find(&closed, WFC_BITMAP_TREE_PINS)), (OVERSIZED as u32, 0));
    assert_eq!(find(&closed, WFC_BITMAP_TREE_PINS).children.len(), 0);
    let windowed = render(&oversized(OVERSIZED), &view(vec![request(WFC_BITMAP_TREE_PINS, Some(true), 120, 5)])).expect("the artifact tree builds");
    let pins = find(&windowed, WFC_BITMAP_TREE_PINS);
    assert_eq!(extent(pins), (OVERSIZED as u32, 120));
    let keys: Vec<String> = pins.children.iter().map(|child| child.key.as_str().to_string()).collect();
    assert_eq!(keys, (120..125).map(|x| format!("pin:{x}:0")).collect::<Vec<_>>());
}

#[test]
fn the_topology_addresses_exactly_the_rendered_rows() {
    let snapshot = crate::examples::rooms_16::snapshot();
    let topology = interaction_topology(&snapshot);
    let ids: Vec<&str> = topology.domains[WFC_BITMAP_INTERACTION_ARTIFACT].ordered.iter().map(|node| node.id.as_str()).collect();
    let expected: Vec<String> = (0..snapshot.input.palette.len()).map(color_target_id).chain(snapshot.pinned.iter().map(pin_target_id)).collect();
    assert_eq!(ids, expected.iter().map(String::as_str).collect::<Vec<_>>());
}
