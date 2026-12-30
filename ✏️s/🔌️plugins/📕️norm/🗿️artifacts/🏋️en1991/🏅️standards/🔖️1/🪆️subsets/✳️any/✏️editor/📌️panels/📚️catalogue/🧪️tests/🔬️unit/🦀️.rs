use crate::panels::catalogue::*;
use semio_s_plugin_norm_app_surface::CatalogueCell;
use semio_s_artifact_norm_en1991_inferences::evaluate;
use semio_s_plugin_norm_compliance::AnnexChoice;
use crate::unit_tests::context;
use semio_s_artifact_norm_en1991_checks::part_1_1;
use semio_s_artifact_norm_en1991_model::{En1991Snapshot, FloorArea};
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;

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
    let node = render(Vec::new(), semio_ui_locale::Locale::En, "norm.catalogue", &semio_plugin::TreeWindows::unhosted(), &[], None).expect("catalogue");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project");
    assert!(json.contains("norm-catalogue.examples") || json.contains("Examples") || json.contains("Beispiele") || json.contains("catalogue"), "{json}");
    let tables = reference_tables();
    assert!(!tables.is_empty(), "catalogue must publish normative reference tables");
    for table in &tables {
        assert!(json.contains(&format!("norm-catalogue.table-{}", table.id)) || json.contains(table.title_en) || json.contains(table.id), "missing table {}: {json}", table.id);
        assert_ne!(table.title_en, table.title_de, "table {} en/de titles must differ", table.id);
    }
}

#[test]
fn reference_tables_cells_match_imposed_and_evaluate_limit() {
    let tables = reference_tables();
    assert!(!tables.is_empty());
    let de = tables.iter().find(|t| t.id == "table-6-1-imposed-qk-de").expect("DE q_k table");
    let b1 = de.rows.iter().find(|r| r.id == "B1").expect("B1 row");
    let CatalogueCell::Number { value: cell_qk, .. } = &b1.cells[1] else {
        panic!("B1 q_k cell must be Number");
    };
    let source = part_1_1::imposed_qk_pa("B1", AnnexChoice::De).expect("B1 is a DE category");
    assert_eq!(*cell_qk, source);
    assert_eq!(*cell_qk, 2000.0);

    let mut doc = En1991Snapshot::example(AnnexChoice::De);
    doc.storey_count = 1;
    doc.floors = vec![FloorArea {
        id: "b1".into(),
        category: "B1".into(),
        area: 20.0,
        assumed_qk: 2000.0,
        assumed_qk_concentrated: 2000.0,
        assumed_partitions: 800.0,
    }];
    let report = evaluate(&doc);
    let check = report.checks.iter().find(|c| c.id == "en1991.1-1.imposed.b1").expect("imposed B1 check");
    assert!((check.computed.value - *cell_qk).abs() < 1e-9, "evaluated requirement {} != table cell {}", check.computed.value, cell_qk);
}

#[test]
fn verification_table_has_one_row_per_catalogue_entry_and_renders() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let entries = <semio_s_artifact_norm_en1991_checks::catalogue::En1991Cases as semio_s_plugin_norm_compliance::design_case::CaseCatalogue>::entries();
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        let table = verification_table(locale);
        assert_eq!(table.rows.len(), entries.len());
        assert_eq!(table.id, "verification-cases");
    }
    let node = render(Vec::new(), semio_ui_locale::Locale::De, "norm.catalogue", &semio_plugin::TreeWindows::unhosted(), &[], None).expect("catalogue");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project");
    assert!(json.contains("verification-cases") || json.contains("Nachweisfälle"), "{json}");
}
