use crate::panels::catalogue::*;
use semio_s_plugin_norm_app_surface::CatalogueCell;
use semio_s_artifact_norm_en1994_checks::{part_1_1, part_en1990};
use semio_s_plugin_norm_compliance::AnnexChoice;
use crate::unit_tests::context;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_s_artifact_norm_en1994_model::CompositeBeam;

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
    let node = render(Vec::new(), semio_ui_locale::Locale::En, "norm.catalogue", &semio_plugin::TreeWindows::unhosted(), None).expect("catalogue");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project");
    assert!(json.contains("norm-catalogue.examples") || json.contains("Examples") || json.contains("Beispiele") || json.contains("catalogue"), "{json}");
    let tables = reference_tables();
    assert!(!tables.is_empty(), "reference_tables must publish normative rows");
    for table in &tables {
        assert!(!table.id.is_empty());
        assert!(!table.title_en.is_empty());
        assert!(!table.title_de.is_empty());
        assert_ne!(table.title_en, table.title_de, "en/de titles must differ for {}", table.id);
        assert!(json.contains(&format!("norm-catalogue.table-{}", table.id)) || json.contains(table.title_en) || json.contains(table.id), "missing table {}: {json}", table.id);
    }
}

#[test]
fn reference_tables_cells_match_psi_and_gamma_i_sources() {
    let tables = reference_tables();
    let gamma = tables.iter().find(|t| t.id == "en1990-partial-factors-gamma").expect("γ table");
    let de = gamma.rows.iter().find(|r| r.id == "de").expect("de row");
    let CatalogueCell::Number { value: gamma_g, .. } = &de.cells[1] else {
        panic!("γ_G cell must be Number");
    };
    assert_eq!(*gamma_g, part_en1990::gamma_g(AnnexChoice::De, semio_s_plugin_norm_compliance::ReliabilityClass::RC2));
    assert_eq!(*gamma_g, semio_s_plugin_norm_compliance::ndp_number("ndp.en1990.gG_sup.str.A1", AnnexChoice::De));

    let psi = tables.iter().find(|t| t.id == "en1990-psi-factors").expect("ψ table");
    let office = psi.rows.iter().find(|r| r.id == "imposed-B").expect("imposed-B");
    let CatalogueCell::Number { value: psi_0, .. } = &office.cells[1] else {
        panic!("ψ₀ cell must be Number");
    };
    assert_eq!(*psi_0, part_en1990::psi_factors(semio_s_artifact_norm_en1994_model::ActionKind::Imposed, "B").0);

    let stud = tables.iter().find(|t| t.id == "en1994-stud-spacing-limits").expect("stud table");
    let s_max_row = stud.rows.iter().find(|r| r.id == "s-max").expect("s-max");
    let CatalogueCell::Number { value: s_max_cell, .. } = &s_max_row.cells[1] else {
        panic!("s_max cell must be Number");
    };
    let beam = CompositeBeam::default_example();
    let (_s_min, s_max) = part_1_1::stud_spacing_limits_m(&beam, 0.019);
    assert!((s_max_cell - s_max).abs() < 1e-12, "catalogue s_max {s_max_cell} != evaluate {s_max}");
}

#[test]
fn verification_catalogue_table_has_one_row_per_case_entry() {
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    let table = semio_s_plugin_norm_app_surface::verification_catalogue_table::<semio_s_artifact_norm_en1994_checks::case_catalogue::En1994Cases>("EN 1994", AnnexChoice::En, "", semio_ui_locale::Locale::En);
    assert_eq!(table.rows.len(), semio_s_artifact_norm_en1994_checks::case_catalogue::En1994Cases::entries().len());
}
