use super::*;
use crate::schema::imported_map::ImportedMap;
use semio_plugin::{TreeWindowRequest, ViewModel, TREE_WINDOW_DEFAULT_ROWS};

fn feature(id: &str, name: &str) -> DslValue {
    DslValue::Object(vec![("id".into(), DslValue::String(id.into())), ("name".into(), DslValue::String(name.into()))])
}

fn snapshot(positions: usize, routes: usize, regions: usize) -> GisTerrainSnapshot {
    let make = |prefix: &str, count: usize| (0..count).map(|index| feature(&format!("{prefix}-{index:03}"), &format!("Feature {index}"))).collect::<Vec<_>>();
    let map = ImportedMap { positions: make("pos", positions), routes: make("route", routes), regions: make("region", regions), properties: Vec::new() };
    GisTerrainSnapshot { imported_map: Some(map), ..GisTerrainSnapshot::default() }
}

fn body(document: &GisTerrainSnapshot, requests: Vec<TreeWindowRequest>) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = ViewModel { tree_windows: requests, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let node = render(document, &view).expect("render the terrain artifact tree");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the terrain artifact tree")
}

fn window(node_key: &str, open: Option<bool>, offset: u32, rows: u32) -> TreeWindowRequest {
    TreeWindowRequest { body_key: BODY_ARTIFACT.into(), node_key: node_key.into(), open, offset, rows }
}

#[test]
fn definition_is_the_framework_artifact_tab_of_the_workbench() {
    let definition = definition();
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_ARTIFACT_ID);
    assert!(matches!(definition.group, PanelGroup::Workbench));
    assert_eq!(definition.body_key.as_deref(), Some(BODY_ARTIFACT));
}

#[test]
fn tab_is_first_in_the_workbench_group_of_the_manifest() {
    let declaration = crate::editor::gis3d::create_gis3d_app();
    let first = declaration.panel_tabs.iter().find(|tab| matches!(tab.group, PanelGroup::Workbench)).expect("a workbench tab");
    assert_eq!(first.body_key.as_deref(), Some(BODY_ARTIFACT));
}

#[test]
fn rows_are_pick_targets_keyed_by_raw_feature_id_under_one_tree_binding() {
    let json = body(&snapshot(2, 1, 1), Vec::new());
    for id in ["pos-000", "pos-001", "route-000", "region-000"] {
        assert!(json.contains(&format!("\"{id}\"")), "{id} row: {json}");
    }
    assert!(json.contains(&format!("\"interactionDomain\":\"{INTERACTION_DOMAIN}\"")), "{json}");
    assert_eq!(json.matches("interactionSelect").count(), 1, "{json}");
    assert_eq!(json.matches(&format!("\"granularity\":\"{INTERACTION_GRANULARITY}\"")).count(), 4, "{json}");
    assert!(!json.contains("activation"), "{json}");
}

#[test]
fn empty_document_has_exactly_one_hint_and_no_rows() {
    let json = body(&GisTerrainSnapshot::default(), Vec::new());
    assert_eq!(json.matches(r#""component":{"label":"No features","type":"treeItem"}"#).count(), 1, "{json}");
    assert_eq!(json.matches(r#""type":"treeItem""#).count(), 1, "{json}");
    assert!(!json.contains("\"granularity\""), "{json}");
}

#[test]
fn oversized_groups_stamp_totals_and_materialise_one_viewport() {
    let json = body(&snapshot(240, 0, 0), Vec::new());
    assert!(json.contains("\"total\":240"), "{json}");
    assert_eq!(json.matches(r#""key":"pos-"#).count(), TREE_WINDOW_DEFAULT_ROWS as usize, "{json}");
}

#[test]
fn host_window_materialises_exactly_its_slice() {
    let json = body(&snapshot(240, 0, 0), vec![window("gis3d-terrain-artifact.positions", Some(true), 60, 10)]);
    assert!(json.contains("\"offset\":60"), "{json}");
    assert!(json.contains("\"pos-060\"") && json.contains("\"pos-069\""), "{json}");
    assert!(!json.contains("\"pos-059\"") && !json.contains("\"pos-070\""), "{json}");
}

#[test]
fn closed_group_stamps_total_without_rows() {
    let json = body(&snapshot(240, 0, 0), vec![window("gis3d-terrain-artifact.positions", Some(false), 0, 0)]);
    assert!(json.contains("\"total\":240") && !json.contains("\"pos-000\""), "{json}");
}
