
use super::*;
use crate::standards::v1::subsets::any::schema::snapshot::{SpaceArtifactDialect, SpaceArtifactRow};
use semio_plugin::{BuiltNode, Component, TreeWindowRequest, ViewModel, FRAMEWORK_PANEL_TAB_ARTIFACT_ID, INTERACTION_SELECT_ACTION_ID};

const OVERSIZED: usize = 200;

fn view(requests: Vec<TreeWindowRequest>) -> ViewModel {
    ViewModel { tree_windows: requests, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
}

fn config_of(count: usize) -> SpaceIndexConfig {
    SpaceIndexConfig {
        indexed_artifacts: (0..count)
            .map(|index| SpaceArtifactRow {
                id: format!("artifact-{index:03}"),
                name: format!("Artifact {index}"),
                kind_id: "s.draw.draw".into(),
                schema: "s.draw.draw".into(),
                dialect: SpaceArtifactDialect { artifact_kind: "s.draw.draw".into(), standard: "1".into(), subset: "*".into() },
                created_at_ms: 1,
                created_by: "user:1".into(),
                updated_at_ms: 1,
                updated_by: "user:1".into(),
            })
            .collect(),
        ..Default::default()
    }
}

fn tree(config: &SpaceIndexConfig, view: &ViewModel) -> BuiltNode {
    let labels = semio_plugin::resolve_labels::<SpaceIndexTableLabels>(view);
    render(config, labels, &TreeWindows::for_body(view, SPACE_INDEX_BODY_ARTIFACT)).expect("the artifact tree builds")
}

fn request(open: Option<bool>, offset: u32, rows: u32) -> TreeWindowRequest {
    TreeWindowRequest { body_key: SPACE_INDEX_BODY_ARTIFACT.into(), node_key: SPACE_INDEX_ARTIFACT_SECTION.into(), open, offset, rows }
}

fn find<'a>(node: &'a BuiltNode, key: &str) -> Option<&'a BuiltNode> {
    if node.key.as_str() == key {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, key))
}

fn extent(node: &BuiltNode) -> (u32, u32) {
    let Component::TreeSection(props) = &node.component else { panic!("{} is not a section", node.key.as_str()) };
    let window = props.window.expect("the section stamps a window");
    (window.total, window.offset)
}

fn keys(node: &BuiltNode) -> Vec<String> {
    node.children.iter().map(|child| child.key.as_str().to_string()).collect()
}

fn wire(node: BuiltNode) -> String {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("artifact panel wire")
}

#[test]
fn definition_is_the_first_workbench_artifact_tab() {
    let definition = definition();
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_ARTIFACT_ID);
    assert_eq!(definition.group, PanelGroup::Workbench);
    assert_eq!(definition.body_key.as_deref(), Some(SPACE_INDEX_BODY_ARTIFACT));
    let manifest = crate::editor::space_index::create_space_index_editor();
    let first = manifest.panel_tabs.iter().find(|tab| tab.group == PanelGroup::Workbench).expect("a workbench tab");
    assert_eq!(first.body_key.as_deref(), Some(SPACE_INDEX_BODY_ARTIFACT));
}

#[semio_framework_async_macros::async_test]
async fn the_empty_space_renders_one_localized_hint_and_no_rows() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let json = wire(tree(&SpaceIndexConfig::default(), &view(Vec::new())));
    assert!(json.contains("No artifacts yet"), "{json}");
    let german = ViewModel::new(semio_ui_locale::Locale::De, semio_ui_locale::Terminology::Native);
    assert!(wire(tree(&SpaceIndexConfig::default(), &german)).contains("Noch keine Artefakte"));
}

#[semio_framework_async_macros::async_test]
async fn the_body_holds_entity_rows_and_the_domain_but_no_action_rows() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let json = wire(tree(&config_of(3), &view(Vec::new())));
    for index in 0..3 {
        assert!(json.contains(&format!("\"artifact-{index:03}\"")), "{json}");
    }
    assert!(json.contains(SPACE_INDEX_INTERACTION_ARTIFACTS), "{json}");
    for forbidden in ["activation", "createArtifact", "requestInviteMember", "copyInviteLink", "setVisibility", "removeMember", "openArtifact"] {
        assert!(!json.contains(forbidden), "{forbidden} leaked into the artifact tree: {json}");
    }
}

#[semio_framework_async_macros::async_test]
async fn an_oversized_space_stamps_the_full_total_and_materialises_at_most_its_slice() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let tree = tree(&config_of(OVERSIZED), &view(Vec::new()));
    let section = find(&tree, SPACE_INDEX_ARTIFACT_SECTION).expect("section");
    assert_eq!(extent(section), (OVERSIZED as u32, 0));
    assert!(section.children.len() < OVERSIZED);
    assert!(!section.key.as_str().ends_with(".more"));
}

#[semio_framework_async_macros::async_test]
async fn a_closed_section_stamps_its_total_and_builds_no_children() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let tree = tree(&config_of(OVERSIZED), &view(vec![request(Some(false), 0, 32)]));
    let section = find(&tree, SPACE_INDEX_ARTIFACT_SECTION).expect("section");
    assert_eq!(extent(section), (OVERSIZED as u32, 0));
    assert_eq!(section.children.len(), 0);
}

#[semio_framework_async_macros::async_test]
async fn a_window_request_materialises_exactly_its_slice_keyed_by_the_raw_artifact_id() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let tree = tree(&config_of(OVERSIZED), &view(vec![request(Some(true), 120, 5)]));
    let section = find(&tree, SPACE_INDEX_ARTIFACT_SECTION).expect("section");
    assert_eq!(extent(section), (OVERSIZED as u32, 120));
    assert_eq!(keys(section), (120..125).map(|index| format!("artifact-{index:03}")).collect::<Vec<_>>());
}

#[semio_framework_async_macros::async_test]
async fn pick_rows_carry_a_granularity_and_the_tree_root_carries_the_one_interaction_select() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let tree = tree(&config_of(4), &view(Vec::new()));
    assert_eq!(tree.bindings.len(), 1);
    assert_eq!(tree.bindings.iter().next().expect("the tree binding").action.name.as_str(), INTERACTION_SELECT_ACTION_ID);
    for row in find(&tree, SPACE_INDEX_ARTIFACT_SECTION).expect("section").children.iter() {
        let Component::TreeItem(props) = &row.component else { panic!("{} is not a tree row", row.key.as_str()) };
        assert_eq!(props.granularity.as_ref().map(semio_plugin::UiText::as_str), Some("artifact"));
        assert!(row.bindings.is_empty(), "{} must not carry its own binding", row.key.as_str());
    }
}
