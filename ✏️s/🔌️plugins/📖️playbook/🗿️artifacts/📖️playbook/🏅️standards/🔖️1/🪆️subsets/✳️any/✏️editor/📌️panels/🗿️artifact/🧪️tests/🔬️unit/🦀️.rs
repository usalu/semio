use super::*;
use crate::editor::playbook::unit_tests::context::{playbook_app, render as render_app_body};
use crate::editor::playbook::{create_playbook_play_app, PLAYBOOK_INTERACTION_GRANULARITY_BLOCK, PLAYBOOK_INTERACTION_GRANULARITY_STEP};
use crate::schema::default_block;
use crate::{empty_playbook_snapshot, PlaybookStep};
use semio_plugin::{TreeWindowRequest, ViewModel, TREE_WINDOW_DEFAULT_ROWS};

fn spec(steps: usize, blocks: usize) -> PlaybookSpec {
    let steps = (0..steps).map(|step| PlaybookStep { id: format!("step-{step:03}"), title: format!("Step {step}"), description: None, blocks: (0..blocks).map(|block| default_block(format!("block-{step:03}-{block:03}"), "note")).collect(), condition: None }).collect();
    PlaybookSpec { steps, ..empty_playbook_snapshot() }
}

fn view(requests: Vec<TreeWindowRequest>, locale: semio_ui_locale::Locale) -> ViewModel {
    ViewModel { tree_windows: requests, ..ViewModel::new(locale, semio_ui_locale::Terminology::Native) }
}

fn body(document: &PlaybookSpec, requests: Vec<TreeWindowRequest>, locale: semio_ui_locale::Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = view(requests, locale);
    let node = render(document, crate::editor::playbook::terminology::playbook_play_labels(&view), &TreeWindows::for_body(&view, PLAYBOOK_PLAY_BODY_ARTIFACT)).expect("render the playbook artifact tree");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the playbook artifact tree")
}

fn window(node_key: &str, open: Option<bool>, offset: u32, rows: u32) -> TreeWindowRequest {
    TreeWindowRequest { body_key: PLAYBOOK_PLAY_BODY_ARTIFACT.into(), node_key: node_key.into(), open, offset, rows }
}

#[test]
fn definition_is_the_framework_artifact_tab_of_the_workbench() {
    let definition = definition();
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_ARTIFACT_ID);
    assert!(matches!(definition.group, PanelGroup::Workbench));
    assert_eq!(definition.body_key.as_deref(), Some(PLAYBOOK_PLAY_BODY_ARTIFACT));
}

#[test]
fn tab_is_first_in_the_workbench_group_of_the_manifest() {
    let declaration = create_playbook_play_app();
    let first = declaration.panel_tabs.iter().find(|tab| matches!(tab.group, PanelGroup::Workbench)).expect("a workbench tab");
    assert_eq!(first.body_key.as_deref(), Some(PLAYBOOK_PLAY_BODY_ARTIFACT));
}

#[test]
fn the_app_id_is_the_derived_editor_surface_id() {
    assert_eq!(PLAYBOOK_PLAY_APP_ID, semio_framework::surface_app_id(&crate::PLAYBOOK_DIALECT.into(), semio_framework::AppRole::Editor));
}

#[test]
fn rows_are_pick_targets_keyed_by_raw_ids_under_one_tree_binding() {
    let json = body(&spec(2, 2), vec![window("step-000", Some(true), 0, 8), window("step-001", Some(true), 0, 8)], semio_ui_locale::Locale::En);
    for id in ["step-000", "step-001", "block-000-000", "block-001-001"] {
        assert!(json.contains(&format!("\"{id}\"")), "{id} row: {json}");
    }
    assert!(json.contains(&format!("\"interactionDomain\":\"{PLAYBOOK_INTERACTION_BLOCKS}\"")), "{json}");
    assert_eq!(json.matches("interactionSelect").count(), 1, "{json}");
    assert_eq!(json.matches(&format!("\"granularity\":\"{PLAYBOOK_INTERACTION_GRANULARITY_STEP}\"")).count(), 2, "{json}");
    assert_eq!(json.matches(&format!("\"granularity\":\"{PLAYBOOK_INTERACTION_GRANULARITY_BLOCK}\"")).count(), 4, "{json}");
    assert!(!json.contains("activation") && !json.contains("\"button\"") && !json.contains("\"toggle\""), "{json}");
}

#[test]
fn an_empty_playbook_has_exactly_one_hint_and_no_pick_rows() {
    let json = body(&spec(0, 0), Vec::new(), semio_ui_locale::Locale::En);
    assert_eq!(json.matches("No steps yet").count(), 1, "{json}");
    assert!(!json.contains("\"granularity\""), "{json}");
}

#[test]
fn labels_resolve_in_english_and_german() {
    assert!(body(&spec(1, 0), Vec::new(), semio_ui_locale::Locale::En).contains("Steps"));
    let german = body(&spec(1, 0), Vec::new(), semio_ui_locale::Locale::De);
    assert!(german.contains("Schritte") && !german.contains("\"Steps\""), "{german}");
    assert!(body(&spec(0, 0), Vec::new(), semio_ui_locale::Locale::De).contains("Noch keine Schritte"));
}

#[test]
fn oversized_steps_stamp_the_total_and_materialise_one_viewport() {
    let json = body(&spec(240, 0), Vec::new(), semio_ui_locale::Locale::En);
    assert!(json.contains("\"total\":240"), "{json}");
    assert!(json.matches("\"step-").count() <= TREE_WINDOW_DEFAULT_ROWS as usize, "{json}");
}

#[test]
fn a_host_window_materialises_exactly_its_slice_of_steps() {
    let json = body(&spec(240, 0), vec![window(PLAYBOOK_PLAY_ARTIFACT_STEPS, Some(true), 60, 10)], semio_ui_locale::Locale::En);
    assert!(json.contains("\"offset\":60"), "{json}");
    assert!(json.contains("\"step-060\"") && json.contains("\"step-069\""), "{json}");
    assert!(!json.contains("\"step-059\"") && !json.contains("\"step-070\""), "{json}");
}

#[test]
fn a_closed_section_stamps_its_total_without_rows() {
    let json = body(&spec(240, 0), vec![window(PLAYBOOK_PLAY_ARTIFACT_STEPS, Some(false), 0, 0)], semio_ui_locale::Locale::En);
    assert!(json.contains("\"total\":240") && !json.contains("\"step-000\""), "{json}");
}

#[test]
fn a_step_group_windows_its_blocks() {
    let closed = body(&spec(1, 200), Vec::new(), semio_ui_locale::Locale::En);
    assert!(closed.contains("\"total\":200") && !closed.contains("\"block-000-000\""), "{closed}");
    let json = body(&spec(1, 200), vec![window("step-000", Some(true), 40, 5)], semio_ui_locale::Locale::En);
    assert!(json.contains("\"block-000-040\"") && json.contains("\"block-000-044\""), "{json}");
    assert!(!json.contains("\"block-000-039\"") && !json.contains("\"block-000-045\""), "{json}");
}

#[semio_framework_async_macros::async_test]
async fn the_mounted_app_routes_the_body_key_to_the_artifact_tree() {
    let mut app = playbook_app().await;
    let json = render_app_body(&mut app, PLAYBOOK_PLAY_BODY_ARTIFACT).await;
    assert!(json.contains("Steps") && json.contains(&format!("\"interactionDomain\":\"{PLAYBOOK_INTERACTION_BLOCKS}\"")), "{json}");
}
