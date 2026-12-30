use crate::panels::catalogue::*;
use semio_s_plugin_norm_app_surface::CatalogueCell;
use semio_s_artifact_norm_din18599_checks::{evaluate_document, geg_ht_prime_limit, GEG_SECTION_16_HT_PRIME_RATIO};
use crate::unit_tests::context;
use semio_plugin::{TreeWindows, ViewModel};
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;

#[semio_framework_async_macros::async_test]
async fn definition_binds_the_framework_catalogue_tab_to_this_body_key() {
    assert_eq!(definition().body_key.as_deref(), Some(BODY_CATALOGUE));
    assert_eq!(definition().id(), FRAMEWORK_PANEL_TAB_CATALOGUE_ID);
}

#[semio_framework_async_macros::async_test]
async fn renders_declared_examples_in_the_catalogue_panel() {
    let mut app = context::app_with_registry().await;
    let rendered = context::render(&mut app, BODY_CATALOGUE).await;
    assert!(rendered.contains("compliant-detached") || rendered.contains("Compliant") || rendered.contains("Konformes") || rendered.to_lowercase().contains("catalogue"), "{rendered}");
    assert!(rendered.contains("noncompliant") || rendered.contains("Non-Compliant") || rendered.contains("Nicht") || rendered.contains("demo") || rendered.contains("Demo"), "{rendered}");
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
    assert!(!tables.is_empty(), "reference tables must be published");
    for table in &tables {
        assert!(json.contains(&format!("norm-catalogue.table-{}", table.id)) || json.contains(table.title_en) || json.contains(table.id), "missing table {}: {json}", table.id);
    }
}

#[test]
fn reference_tables_cells_match_evaluate_sources() {
    let tables = reference_tables();
    let ht = tables.iter().find(|t| t.id == "geg-section16-ht-prime").expect("H′T table");
    let residential = ht.rows.iter().find(|r| r.id == "residential-same-geometry").expect("same-geometry reference row");
    let CatalogueCell::Number { value: cell_limit, .. } = &residential.cells[1] else {
        panic!("residential H′T ratio must be numeric");
    };
    assert_eq!(*cell_limit, GEG_SECTION_16_HT_PRIME_RATIO);

    let doc = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
    let report = evaluate_document(&doc);
    let check = report.checks.iter().find(|c| c.id == "din18599.geg.ht-prime").expect("ht-prime check");
    assert_eq!(Some(check.limit.value), geg_ht_prime_limit(&doc));
}

#[test]
fn overview_sections_partition_authored_trace_and_render_last_rows() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let source: serde_json::Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../🧭️spec-trace/🔣️.json"))).expect("authored trace JSON");
    let sections = source["sections"].as_array().expect("overview sections");
    let tables = reference_tables();
    assert!(!tables.iter().any(|table| table.id == "spec-trace"));
    let mut ids = Vec::new();
    for section in sections {
        let key = format!("spec-trace-{}", section["id"].as_str().expect("section id"));
        let table = tables.iter().find(|table| table.id == key).expect("section table");
        let expected = section["specIds"].as_array().expect("section ids");
        assert_eq!(table.title_en, section["title"]["en"].as_str().expect("English title"));
        assert_eq!(table.title_de, section["title"]["de"].as_str().expect("German title"));
        assert_eq!(table.rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), expected.iter().map(|id| id.as_str().expect("row id")).collect::<Vec<_>>());
        ids.extend(table.rows.iter().map(|row| row.id.clone()));
        for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
            let mut view = ViewModel::new(locale, semio_ui_locale::Terminology::Native);
            view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: BODY_CATALOGUE.into(), node_key: format!("norm-catalogue.table-{key}"), open: Some(true), offset: (table.rows.len() - 1) as u32, rows: 1 });
            let node = render(Vec::new(), locale, "norm.catalogue", &TreeWindows::for_body(&view, BODY_CATALOGUE), None).expect("catalogue");
            let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project");
            assert!(json.contains(&format!("norm-catalogue.table-{key}.{}", table.rows.last().expect("last row").id)), "missing last overview row: {json}");
        }
    }
    ids.sort();
    let mut expected = source["specIds"].as_array().expect("spec ids").iter().map(|id| id.as_str().expect("id").to_owned()).collect::<Vec<_>>();
    expected.sort();
    assert_eq!(ids, expected);
}
