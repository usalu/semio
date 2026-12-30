use crate::panels::catalogue::*;
use crate::unit_tests::context;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::{TreeWindows, ViewModel};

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
    let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.tree_windows.push(semio_framework::TreeWindowRequest { body_key: BODY_CATALOGUE.into(), node_key: "norm-catalogue.table-verification-pressure-tests".into(), open: Some(true), offset: 0, rows: 4 });
    let windows = TreeWindows::for_body(&view, BODY_CATALOGUE);
    let node = render(Vec::new(), semio_ui_locale::Locale::En, "norm.catalogue", &windows, None).expect("catalogue");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project");
    assert!(json.contains("norm-catalogue.examples") || json.contains("Examples") || json.contains("Beispiele") || json.contains("catalogue"), "{json}");
    assert!(json.contains("GModG") && json.contains("Airtightness by envelope area"), "missing pressure-test verification: {json}");
    assert!(json.contains("norm-catalogue.table-verification-pressure-tests"), "missing pressure-test table key: {json}");
    assert!(json.contains("norm-catalogue.table-verification-moisture"), "missing moisture table key: {json}");
    assert!(json.contains("Moisture verification"), "missing moisture verification: {json}");
    let tables = reference_tables();
    assert!(!tables.is_empty(), "din4108 must publish reference tables");
    for table in &tables {
        assert!(!table.id.is_empty());
        assert!(json.contains(&format!("norm-catalogue.table-{}", table.id)) || json.contains(table.title_en) || json.contains(table.id), "missing table {}: {json}", table.id);
    }
}

#[test]
fn design_lambda_table_matches_part4_const() {
    let tables = reference_tables();
    let table = tables.iter().find(|t| t.id == "din4108-4-design-lambda").expect("λ table");
    assert!(!table.rows.is_empty());
    let eps = table.rows.iter().find(|r| r.id == "eps").expect("eps");
    let cell = eps.cells.iter().find_map(|c| match c {
        semio_s_plugin_norm_app_surface::CatalogueCell::Number { value, .. } => Some(*value),
        _ => None,
    }).expect("number");
    assert!((cell - semio_s_artifact_norm_din4108_checks::part_4::design_lambda("eps").unwrap()).abs() < 1e-12);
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

/// 🧭️ Every traced check id is emitted by an example document or a seeded design case, and every design-case entry of the trace produces a check.
#[test]
fn every_traced_check_is_emitted_by_an_example_or_a_design_case() {
    use semio_s_plugin_norm_compliance::spec_trace::{assert_traced, Emitted};
    let example = semio_s_artifact_norm_din4108_inferences::evaluate(&semio_s_artifact_norm_din4108_model::Din4108Snapshot::compliant_etics_dwelling());
    let emitted = Emitted::default()
        .with_checks(example.checks.iter().map(|check| check.id.as_str()))
        .with_case_catalogue::<semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases>(semio_s_plugin_norm_compliance::AnnexChoice::De);
    assert_traced(&semio_s_artifact_norm_din4108_spec_trace::TABLE, &emitted);
}
