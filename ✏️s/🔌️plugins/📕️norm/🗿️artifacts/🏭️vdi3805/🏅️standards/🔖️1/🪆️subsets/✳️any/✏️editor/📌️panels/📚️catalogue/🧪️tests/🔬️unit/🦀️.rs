use crate::panels::catalogue::*;
use crate::unit_tests::context;
use semio_plugin::{TreeWindows, ViewModel};
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;

#[test]
fn catalogue_trace_covers_authored_specification() {
    let source: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧭️spec-trace/🔣️.json")).unwrap();
    let tables = reference_tables();
    let mut seen = std::collections::BTreeSet::new();
    for section in source["sections"].as_array().unwrap() {
        let id = format!("spec-trace-{}", section["id"].as_str().unwrap());
        let table = tables.iter().find(|table| table.id == id).unwrap();
        assert_eq!(table.title_en, section["title"]["en"].as_str().unwrap());
        assert_eq!(table.title_de, section["title"]["de"].as_str().unwrap());
        let ids: Vec<_> = section["specIds"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect();
        assert_eq!(table.rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ids);
        for id in ids { assert!(seen.insert(id)); }
    }
    let expected: std::collections::BTreeSet<_> = source["items"].as_array().unwrap().iter().map(|item| item["id"].as_str().unwrap()).collect();
    assert_eq!(seen, expected);
}

#[test]
fn code_list_meanings_follow_the_selected_locale() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let tables = reference_tables();
    for case in fixture.as_array().unwrap() {
        let table = tables.iter().find(|table| table.id == case["table"].as_str().unwrap()).unwrap();
        let row = table.rows.iter().find(|row| row.id == case["code"].as_str().unwrap()).unwrap();
        assert_eq!(table.columns.len(), 2);
        assert_eq!(row.cells.len(), 2);
        assert_eq!(row.cells[1].display(semio_ui_locale::Locale::En), case["en"].as_str().unwrap());
        assert_eq!(row.cells[1].display(semio_ui_locale::Locale::De), case["de"].as_str().unwrap());
    }
}

#[semio_framework_async_macros::async_test]
async fn definition_binds_the_framework_catalogue_tab_to_this_body_key() {
    assert_eq!(definition().body_key.as_deref(), Some(BODY_CATALOGUE));
    assert_eq!(definition().id(), FRAMEWORK_PANEL_TAB_CATALOGUE_ID);
}

#[semio_framework_async_macros::async_test]
async fn renders_this_standards_catalogue_headline() {
    let mut app = context::app_with_registry().await;
    assert!(context::render(&mut app, BODY_CATALOGUE).await.contains("catalogue"));
    context::close(&mut app);
}

#[test]
fn renders_reference_tables_with_examples() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let windows = TreeWindows::for_body(&view, BODY_CATALOGUE);
    let node = render(Vec::new(), semio_ui_locale::Locale::En, "norm.catalogue", &windows, None).expect("catalogue");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project");
    assert!(json.contains("norm-catalogue.examples") || json.contains("Examples") || json.contains("Beispiele") || json.contains("catalogue"), "{json}");
    let tables = reference_tables();
    assert!(!tables.is_empty(), "VDI 3805 catalogue must expose Blatt code-list tables");
    for table in &tables {
        assert!(
            json.contains(&format!("norm-catalogue.table-{}", table.id)) || json.contains(table.title_en) || json.contains(table.id),
            "missing table {}: {json}",
            table.id
        );
    }
    assert!(tables.iter().all(|table| table.id != "heat-pump-cop" && table.id != "axial-force-domain"));
}
