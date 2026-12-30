use crate::panels::catalogue::*;
use semio_s_plugin_norm_app_surface::CatalogueCell;
use semio_s_artifact_norm_en1990_checks::{psi_for_category, NaEn};
use crate::unit_tests::context;
use semio_s_artifact_norm_en1990_model::ImportanceClass;
use semio_plugin::{TreeWindows, ViewModel};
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
    let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let windows = TreeWindows::for_body(&view, BODY_CATALOGUE);
    let node = render(Vec::new(), semio_ui_locale::Locale::En, "norm.catalogue", &windows, &[], None).expect("catalogue");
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
fn reference_tables_cells_match_psi_and_gamma_i_sources() {
    let tables = reference_tables();
    let en_psi = tables.iter().find(|t| t.id == "table-a1-1-psi-en").expect("EN ψ table");
    let office = en_psi.rows.iter().find(|r| r.id == "office").expect("office row");
    let CatalogueCell::Number { value: psi_0, .. } = &office.cells[1] else {
        panic!("office ψ₀ cell must be Number");
    };
    assert_eq!(*psi_0, psi_for_category(&NaEn, "office").psi_0);

    let gamma = tables.iter().find(|t| t.id == "importance-gamma-i").expect("γ_I table");
    let class_iii = gamma.rows.iter().find(|r| r.id == "III").expect("class III row");
    let CatalogueCell::Number { value: gamma_i, .. } = &class_iii.cells[1] else {
        panic!("class III γ_I cell must be Number");
    };
    assert_eq!(*gamma_i, ImportanceClass::III.gamma_i());
}

#[test]
fn verification_table_has_one_row_per_catalogue_entry() {
    let table = verification_table(semio_ui_locale::Locale::En);
    let entries = <semio_s_artifact_norm_en1990_checks::catalogue::En1990Cases as semio_s_plugin_norm_compliance::design_case::CaseCatalogue>::entries();
    assert_eq!(table.rows.len(), entries.len());
}
