use super::artifact::*;
use crate::editor::sourcing::create_sourcing_curation_app;
use crate::editor::sourcing::editor_vocabulary::{SOURCING_OBJECT_GRANULARITY, SOURCING_ROWS_DOMAIN};
use crate::editor::sourcing::terminology::sourcing_curation_labels;
use crate::{curation_snapshot_from_stock, CuratedItem, CurationSnapshot, GeometryRecipe, ObjectKind};
use semio_plugin::{Locale, PanelGroup, TreeWindowRequest, TreeWindows, ViewModel, FRAMEWORK_PANEL_TAB_ARTIFACT_ID, TREE_WINDOW_DEFAULT_ROWS};

fn kind(index: usize) -> ObjectKind {
    ObjectKind { id: format!("kind-{index:03}"), name: format!("Kind {index}"), module_id: "reuse".into(), typology_path: vec!["reuse".into()], availability: 4, geometry: Box::new(GeometryRecipe::Box { width: 0.2, height: 0.2, depth: 3.0 }) }
}

fn snapshot(kinds: usize, curated: &[(usize, u32)]) -> CurationSnapshot {
    let stock: Vec<ObjectKind> = (0..kinds).map(kind).collect();
    curation_snapshot_from_stock(&stock, curated.iter().map(|(index, count)| CuratedItem { object_id: format!("kind-{index:03}"), count: *count }).collect())
}

fn body(document: &CurationSnapshot, requests: Vec<TreeWindowRequest>, locale: Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = ViewModel { tree_windows: requests, ..ViewModel::new(locale, semio_ui_locale::Terminology::Native) };
    let node = render(document, sourcing_curation_labels(&view), locale, &TreeWindows::for_body(&view, SOURCING_CURATION_BODY_ARTIFACT)).expect("render the sourcing artifact tree");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the sourcing artifact tree")
}

fn window(node_key: &str, open: Option<bool>, offset: u32, rows: u32) -> TreeWindowRequest {
    TreeWindowRequest { body_key: SOURCING_CURATION_BODY_ARTIFACT.into(), node_key: node_key.into(), open, offset, rows }
}

#[test]
fn definition_is_the_framework_artifact_tab_of_the_workbench() {
    let definition = definition();
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_ARTIFACT_ID);
    assert!(matches!(definition.group, PanelGroup::Workbench));
    assert_eq!(definition.body_key.as_deref(), Some(SOURCING_CURATION_BODY_ARTIFACT));
}

#[test]
fn tab_is_first_in_the_workbench_group_of_the_manifest() {
    let declaration = create_sourcing_curation_app();
    let first = declaration.panel_tabs.iter().find(|tab| matches!(tab.group, PanelGroup::Workbench)).expect("a workbench tab");
    assert_eq!(first.body_key.as_deref(), Some(SOURCING_CURATION_BODY_ARTIFACT));
}

#[test]
fn the_app_id_is_the_derived_editor_surface_id() {
    assert_eq!(SOURCING_CURATION_EDITOR_APP_ID, semio_framework::surface_app_id(&crate::SOURCING_DIALECT.into(), semio_framework::AppRole::Editor));
}

#[test]
fn rows_are_pick_targets_keyed_by_raw_kind_ids_under_one_tree_binding() {
    let json = body(&snapshot(3, &[(1, 2)]), Vec::new(), Locale::En);
    for id in ["kind-000", "kind-001", "kind-002"] {
        assert!(json.contains(&format!("\"{id}\"")), "{id} row: {json}");
    }
    assert!(json.contains(&format!("\"interactionDomain\":\"{SOURCING_ROWS_DOMAIN}\"")), "{json}");
    assert_eq!(json.matches("interactionSelect").count(), 1, "{json}");
    assert_eq!(json.matches(&format!("\"granularity\":\"{SOURCING_OBJECT_GRANULARITY}\"")).count(), 3, "{json}");
    assert!(json.contains("reuse · 2/4") && json.contains("reuse · 0/4"), "curated counts: {json}");
    assert!(!json.contains("activation") && !json.contains("\"button\"") && !json.contains("\"toggle\""), "{json}");
}

#[test]
fn an_empty_stock_has_exactly_one_hint_and_no_pick_rows() {
    let json = body(&snapshot(0, &[]), Vec::new(), Locale::En);
    assert_eq!(json.matches("No stock yet").count(), 1, "{json}");
    assert!(!json.contains("\"granularity\""), "{json}");
}

#[test]
fn labels_resolve_in_english_and_german() {
    assert!(body(&snapshot(1, &[]), Vec::new(), Locale::En).contains("\"Stock\""));
    assert!(body(&snapshot(1, &[]), Vec::new(), Locale::De).contains("\"Bestand\""));
    assert!(body(&snapshot(0, &[]), Vec::new(), Locale::De).contains("Noch kein Bestand"));
}

#[test]
fn an_oversized_stock_stamps_the_total_and_materialises_one_viewport() {
    let json = body(&snapshot(240, &[]), Vec::new(), Locale::En);
    assert!(json.contains("\"total\":240"), "{json}");
    assert!(json.matches("\"kind-").count() <= TREE_WINDOW_DEFAULT_ROWS as usize, "{json}");
}

#[test]
fn a_host_window_materialises_exactly_its_slice() {
    let json = body(&snapshot(240, &[]), vec![window(SOURCING_CURATION_ARTIFACT_STOCK, Some(true), 60, 10)], Locale::En);
    assert!(json.contains("\"offset\":60"), "{json}");
    assert!(json.contains("\"kind-060\"") && json.contains("\"kind-069\""), "{json}");
    assert!(!json.contains("\"kind-059\"") && !json.contains("\"kind-070\""), "{json}");
}

#[test]
fn a_closed_section_stamps_its_total_without_rows() {
    let json = body(&snapshot(240, &[]), vec![window(SOURCING_CURATION_ARTIFACT_STOCK, Some(false), 0, 0)], Locale::En);
    assert!(json.contains("\"total\":240") && !json.contains("\"kind-000\""), "{json}");
}

#[test]
fn the_rows_are_the_ids_the_rows_topology_registers() {
    let document = snapshot(5, &[]);
    let topology = crate::editor::sourcing::selection::rows_topology(&document);
    let ids: Vec<&str> = topology.domains[SOURCING_ROWS_DOMAIN].ordered.iter().map(|node| node.id.as_str()).collect();
    let json = body(&document, Vec::new(), Locale::En);
    for id in ids {
        assert!(json.contains(&format!("\"{id}\"")), "{id}: {json}");
    }
}
