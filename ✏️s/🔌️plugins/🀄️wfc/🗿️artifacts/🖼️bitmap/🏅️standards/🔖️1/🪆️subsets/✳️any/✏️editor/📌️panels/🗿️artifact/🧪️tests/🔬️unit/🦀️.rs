use super::*;
use crate::editor::bitmap::interaction;
use crate::schema::snapshot::{BitmapPinnedPixel, BitmapRestrictedPixel};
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
    assert!(editor.interactions.iter().any(|domain| domain.id == interaction::DOMAIN));
}

#[test]
fn the_tree_lists_palette_colours_and_pins_under_one_select_binding() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = crate::examples::rooms_16::snapshot();
    snapshot.pinned = vec![BitmapPinnedPixel { x: 1, y: 1, color: 0 }];
    let tree = render(&snapshot, &view(Vec::new())).expect("the artifact tree builds");
    assert_eq!(extent(find(&tree, WFC_BITMAP_TREE_COLORS)).0 as usize, snapshot.input.palette.len());
    assert_eq!(extent(find(&tree, WFC_BITMAP_TREE_PINS)).0 as usize, snapshot.pinned.len());
    assert_eq!(tree.bindings.len(), 1);
    assert_eq!(tree.bindings.iter().next().expect("the tree binding").action.name.as_str(), INTERACTION_SELECT_ACTION_ID);
    assert_tree_only(&tree);
    let first = find(&tree, WFC_BITMAP_TREE_COLORS).children.iter().next().expect("a colour row");
    assert_eq!(first.key.as_str(), interaction::color_id(0));
    let Component::TreeItem(props) = &first.component else { panic!("not a tree row") };
    assert_eq!(props.granularity.as_ref().map(UiText::as_str), Some(interaction::GRANULARITY_COLOR));
}

#[test]
fn an_empty_palette_shows_exactly_one_hint() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = crate::examples::rooms_16::snapshot();
    snapshot.input.palette.clear();
    snapshot.pinned.clear();
    let tree = render(&snapshot, &view(Vec::new())).expect("the artifact tree builds");
    assert_eq!(find(&tree, WFC_BITMAP_TREE_COLORS).children.len(), 1);
    assert_eq!(find(&tree, WFC_BITMAP_TREE_PINS).children.len(), 0);
}

#[test]
fn an_oversized_pin_list_stamps_its_total_and_materialises_at_most_a_slice() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let tree = render(&oversized(OVERSIZED), &view(Vec::new())).expect("the artifact tree builds");
    let pins = find(&tree, WFC_BITMAP_TREE_PINS);
    assert_eq!(extent(pins), (OVERSIZED as u32, 0));
    assert!(pins.children.len() < OVERSIZED);
}

#[test]
fn a_closed_section_builds_no_children_and_a_window_request_materialises_its_slice() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let closed = render(&oversized(OVERSIZED), &view(vec![request(WFC_BITMAP_TREE_PINS, Some(false), 0, 32)])).expect("the artifact tree builds");
    assert_eq!(extent(find(&closed, WFC_BITMAP_TREE_PINS)), (OVERSIZED as u32, 0));
    assert_eq!(find(&closed, WFC_BITMAP_TREE_PINS).children.len(), 0);
    let windowed = render(&oversized(OVERSIZED), &view(vec![request(WFC_BITMAP_TREE_PINS, Some(true), 120, 5)])).expect("the artifact tree builds");
    let pins = find(&windowed, WFC_BITMAP_TREE_PINS);
    assert_eq!(extent(pins), (OVERSIZED as u32, 120));
    let keys: Vec<String> = pins.children.iter().map(|child| child.key.as_str().to_string()).collect();
    assert_eq!(keys, (120..125).map(|x| interaction::pixel_id(x, 0)).collect::<Vec<_>>());
}

#[test]
fn a_restricted_pixel_is_listed_once_with_every_colour_it_allows() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = crate::examples::rooms_16::snapshot();
    snapshot.pinned.clear();
    snapshot.restricted = vec![BitmapRestrictedPixel { x: 2, y: 1, color: 0 }, BitmapRestrictedPixel { x: 2, y: 1, color: 1 }];
    let tree = render(&snapshot, &view(Vec::new())).expect("the artifact tree builds");
    let rows = find(&tree, WFC_BITMAP_TREE_RESTRICTIONS);
    assert_eq!(rows.children.iter().map(|child| child.key.as_str()).collect::<Vec<_>>(), [interaction::pixel_id(2, 1)]);
}

#[test]
fn every_rendered_row_is_addressable_in_the_cell_domain() {
    let mut snapshot = crate::examples::rooms_16::snapshot();
    snapshot.pinned = vec![BitmapPinnedPixel { x: 1, y: 1, color: 0 }];
    let topology = interaction::topology(&snapshot);
    let ids: std::collections::BTreeSet<&str> = topology.domains[interaction::DOMAIN].ordered.iter().map(|node| node.id.as_str()).collect();
    let rows: Vec<String> = (0..snapshot.input.palette.len() as u32).map(interaction::color_id).chain(snapshot.pinned.iter().map(|pin| interaction::pixel_id(pin.x, pin.y))).collect();
    assert!(rows.iter().all(|id| ids.contains(id.as_str())));
}
