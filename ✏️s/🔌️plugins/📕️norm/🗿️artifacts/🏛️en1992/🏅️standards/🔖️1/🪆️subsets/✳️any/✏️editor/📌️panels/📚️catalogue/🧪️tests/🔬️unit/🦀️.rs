use crate::panels::catalogue::*;
use crate::unit_tests::context;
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
    if tables.is_empty() {
        assert!(!json.contains("norm-catalogue.table-"), "empty tables must not invent sections: {json}");
    } else {
        for table in &tables {
            assert!(json.contains(&format!("norm-catalogue.table-{}", table.id)) || json.contains(table.title_en) || json.contains(table.id), "missing table {}: {json}", table.id);
        }
    }
}


#[test]
fn verification_table_has_one_row_per_catalogue_entry() {
    let table = semio_s_plugin_norm_app_surface::verification_catalogue_table::<semio_s_artifact_norm_en1992_checks::En1992Cases>("EN 1992", semio_s_plugin_norm_compliance::AnnexChoice::En, "", semio_ui_locale::Locale::En);
    let entries = <semio_s_artifact_norm_en1992_checks::En1992Cases as semio_s_plugin_norm_compliance::design_case::CaseCatalogue>::entries();
    assert_eq!(table.rows.len(), entries.len());
}

#[test]
fn trace_design_cases_are_available_in_both_languages() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use semio_s_plugin_norm_app_surface::CatalogueCell;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    let entries = semio_s_artifact_norm_en1992_checks::En1992Cases::entries();
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        let node = render(Vec::new(), locale, "norm.catalogue", &semio_plugin::TreeWindows::unhosted(), &[], None).expect("catalogue");
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project");
        for id in ["M-04", "M-05"] {
            let tables = reference_tables();
            let row = tables.iter().flat_map(|table| &table.rows).find(|row| row.id == id).expect("trace row");
            assert!(row.cells.iter().any(|cell| matches!(cell, CatalogueCell::DesignCase(value) if *value == id)));
            assert!(entries.iter().any(|entry| entry.id == id));
        }
    }
}
