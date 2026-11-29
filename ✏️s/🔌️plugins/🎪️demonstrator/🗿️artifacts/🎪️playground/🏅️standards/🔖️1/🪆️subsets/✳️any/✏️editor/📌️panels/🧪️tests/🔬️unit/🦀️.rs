//! 🧪️ Unit tests of the `panels` leaves.

mod artifact {
use super::super::artifact::*;
use crate::standards::v1::subsets::any::schema::snapshot::PlaygroundSnapshot;
use semio_plugin::{BuiltNode, Component, PanelGroup, PanelTabKind, TreeWindowRequest, TreeWindows, ViewModel, FRAMEWORK_PANEL_TAB_ARTIFACT_ID, INTERACTION_SELECT_ACTION_ID};

const OVERSIZED: usize = 200;

fn view() -> ViewModel {
    ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
}

fn document(lines: usize) -> PlaygroundSnapshot {
    PlaygroundSnapshot { schema: (0..lines).map(|index| format!("line {index}")).collect::<Vec<_>>().join("\n") }
}

fn window_request(open: Option<bool>, offset: u32, rows: u32) -> TreeWindowRequest {
    TreeWindowRequest { body_key: PLAYGROUND_BODY_ARTIFACT.into(), node_key: PLAYGROUND_ARTIFACT_LINES.into(), open, offset, rows }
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
    let window = match &node.component {
        Component::TreeSection(props) => props.window,
        _ => None,
    };
    let window = window.unwrap_or_else(|| panic!("{} stamps no window", node.key.as_str()));
    (window.total, window.offset)
}

fn render_with(document: &PlaygroundSnapshot, windows: &TreeWindows<'_>) -> BuiltNode {
    render(document, labels(&view()), windows).expect("the artifact tree builds")
}

#[test]
fn definition_is_the_first_workbench_artifact_tab_bound_to_this_body_key() {
    let definition = definition();
    assert!(matches!(&definition.kind, PanelTabKind::App(id) if id == FRAMEWORK_PANEL_TAB_ARTIFACT_ID));
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_ARTIFACT_ID);
    assert!(matches!(definition.group, PanelGroup::Workbench));
    assert_eq!(definition.body_key.as_deref(), Some(PLAYGROUND_BODY_ARTIFACT));
    let manifest = crate::editor::playground::create_playground_editor();
    assert!(matches!(manifest.panel_tabs.first().map(|tab| &tab.kind), Some(PanelTabKind::App(id)) if id == FRAMEWORK_PANEL_TAB_ARTIFACT_ID));
}

#[test]
fn the_tree_lists_one_row_per_line_with_one_tree_level_interaction_select_and_no_row_bindings() {
    let tree = render_with(&document(3), &TreeWindows::unhosted());
    assert_eq!(tree.bindings.len(), 1);
    assert_eq!(tree.bindings.iter().next().expect("the tree binding").action.name.as_str(), INTERACTION_SELECT_ACTION_ID);
    let Component::Tree(props) = &tree.component else { panic!("the root is a tree") };
    assert_eq!(props.interaction_domain.as_deref(), Some(PLAYGROUND_INTERACTION_DOMAIN));
    let rows = find(&tree, PLAYGROUND_ARTIFACT_LINES);
    assert_eq!(rows.children.iter().map(|row| row.key.as_str().to_string()).collect::<Vec<_>>(), ["line-0", "line-1", "line-2"]);
    for row in rows.children.iter() {
        let Component::TreeItem(props) = &row.component else { panic!("{} is not a tree row", row.key.as_str()) };
        assert_eq!(props.granularity.as_ref().map(semio_plugin::UiText::as_str), Some(PLAYGROUND_GRANULARITY_LINE));
        assert!(row.bindings.is_empty(), "{} must carry no binding of its own", row.key.as_str());
    }
}

#[test]
fn an_empty_document_shows_only_the_empty_state_hint() {
    let tree = render_with(&PlaygroundSnapshot { schema: String::new() }, &TreeWindows::unhosted());
    assert!(find(&tree, PLAYGROUND_ARTIFACT_LINES).children.len() <= 1);
}

#[test]
fn blank_and_oversized_lines_get_bounded_localized_labels() {
    let german = ViewModel::new(semio_ui_locale::Locale::De, semio_ui_locale::Terminology::Native);
    assert_eq!(line_label("  ", labels(&view())), "(blank line)");
    assert_eq!(line_label("", labels(&german)), "(leere Zeile)");
    assert_eq!(line_label(&"x".repeat(500), labels(&view())).chars().count(), PLAYGROUND_LINE_LABEL_CHARS);
    assert_eq!((labels(&view()).lines.as_str(), labels(&german).lines.as_str()), ("Lines", "Zeilen"));
    let tree = render_with(&PlaygroundSnapshot { schema: format!("a\n\n{}", "y".repeat(500)) }, &TreeWindows::unhosted());
    assert_eq!(find(&tree, PLAYGROUND_ARTIFACT_LINES).children.len(), 3);
}

#[test]
fn an_oversized_document_stamps_the_full_total_and_materialises_at_most_its_slice() {
    let tree = render_with(&document(OVERSIZED), &TreeWindows::unhosted());
    let lines = find(&tree, PLAYGROUND_ARTIFACT_LINES);
    assert_eq!(extent(lines), (OVERSIZED as u32, 0));
    assert!(lines.children.len() < OVERSIZED, "only the first-paint slice is materialised: {}", lines.children.len());
}

#[test]
fn a_closed_section_stamps_its_total_and_builds_no_children() {
    let model = ViewModel { tree_windows: vec![window_request(Some(false), 0, 32)], ..view() };
    let tree = render_with(&document(OVERSIZED), &TreeWindows::for_body(&model, PLAYGROUND_BODY_ARTIFACT));
    let lines = find(&tree, PLAYGROUND_ARTIFACT_LINES);
    assert_eq!(extent(lines), (OVERSIZED as u32, 0));
    assert_eq!(lines.children.len(), 0);
}

#[test]
fn a_window_request_materialises_exactly_its_slice_keyed_by_the_raw_id() {
    let model = ViewModel { tree_windows: vec![window_request(Some(true), 120, 5)], ..view() };
    let tree = render_with(&document(OVERSIZED), &TreeWindows::for_body(&model, PLAYGROUND_BODY_ARTIFACT));
    let lines = find(&tree, PLAYGROUND_ARTIFACT_LINES);
    assert_eq!(extent(lines), (OVERSIZED as u32, 120));
    assert_eq!(lines.children.iter().map(|row| row.key.as_str().to_string()).collect::<Vec<_>>(), (120..125).map(|index| format!("line-{index}")).collect::<Vec<_>>());
}

#[test]
fn the_topology_registers_exactly_the_row_ids() {
    let topology = interaction_topology(&document(3));
    let ordered = &topology.domains.get(PLAYGROUND_INTERACTION_DOMAIN).expect("the lines domain").ordered;
    assert_eq!(ordered.iter().map(|entry| entry.id.as_str()).collect::<Vec<_>>(), ["line-0", "line-1", "line-2"]);
    let declared = interaction_definition();
    assert_eq!(declared.id, PLAYGROUND_INTERACTION_DOMAIN);
    assert!(ordered.iter().all(|entry| declared.granularities.iter().any(|granularity| granularity.id == entry.granularity)));
}
}
