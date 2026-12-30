use crate::panels::catalogue::*;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_s_plugin_norm_app_surface::CatalogueCell;
use crate::unit_tests::context;
use semio_s_artifact_norm_en1993_checks::{check_full_steel_structure, AnnexParams};
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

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
    let tables = reference_tables(semio_ui_locale::Locale::En);
    assert!(!tables.is_empty(), "reference_tables must publish normative lookup tables");
    for table in &tables {
        assert!(!table.id.is_empty());
        assert!(!table.title_en.is_empty());
        assert!(!table.title_de.is_empty());
        assert_ne!(table.title_en, table.title_de);
        assert!(json.contains(&format!("norm-catalogue.table-{}", table.id)) || json.contains(table.title_en) || json.contains(table.id), "missing table {}: {json}", table.id);
    }
}

#[test]
fn reference_table_gamma_and_area_match_evaluated_axial_limit() {
    let tables = reference_tables(semio_ui_locale::Locale::En);
    assert!(!tables.is_empty());
    let gamma = tables.iter().find(|t| t.id == "table-en1993-gamma-m").expect("γ_M table");
    let row = gamma.rows.iter().find(|r| r.id == "gammaM1").expect("γ_M1");
    let CatalogueCell::Number { value: gamma_m1_de, .. } = &row.cells[2] else {
        panic!("γ_M1 DE cell must be Number");
    };
    assert_eq!(*gamma_m1_de, semio_s_plugin_norm_compliance::ndp_number("ndp.en1993.gamma-m1", semio_s_plugin_norm_compliance::AnnexChoice::De));
    assert_eq!(*gamma_m1_de, AnnexParams::de().gamma_m1);

    let sections = tables.iter().find(|t| t.id == "table-en1993-heb-sections").expect("section table");
    let heb = sections.rows.iter().find(|r| r.id == "sec-heb240").expect("HEB240");
    let CatalogueCell::Number { value: area_cm2, .. } = &heb.cells[1] else {
        panic!("area cell must be Number");
    };

    let doc = En1993Snapshot::compliant_heb240_frame();
    let section = doc.sections.iter().find(|s| s.id == "sec-heb240").expect("section");
    let material = doc.materials.iter().find(|m| m.id == "mat-s355").expect("material");
    assert!((*area_cm2 * 1.0e-4 - section.area).abs() < 1e-9);
    let expected = section.area * material.fy / AnnexParams::de().gamma_m0;
    let report = check_full_steel_structure(&doc);
    let matched = report.checks.iter().any(|c| (c.limit.value - expected).abs() / expected.max(1.0) < 1e-6);
    assert!(matched, "no evaluated limit equals A·fy/γ_M0 from shared consts; checks={:?}", report.checks.iter().map(|c| (c.id.clone(), c.limit.value)).collect::<Vec<_>>());
}

#[test]
fn the_verification_catalogue_table_has_one_row_per_catalogue_entry() {
    use semio_s_artifact_norm_en1993_checks::case_catalogue::En1993Cases;
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        let table = reference_tables(locale).into_iter().find(|t| t.id == "verification-cases").expect("verification table");
        assert_eq!(table.rows.len(), En1993Cases::entries().len());
    }
}

#[test]
fn catalogue_exposes_linked_direct_design_cases_in_both_languages() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        let node = render(Vec::new(), locale, "norm.catalogue", &semio_plugin::TreeWindows::unhosted(), &[], None).expect("catalogue");
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project");
        let tables = reference_tables(locale);
        for (id, entry) in [("V-505", "C93-31"), ("V-453", "C93-33")] {
            let row = tables.iter().flat_map(|table| &table.rows).find(|row| row.id == id).expect("trace row");
            assert!(row.cells.iter().any(|cell| matches!(cell, CatalogueCell::DesignCase(value) if *value == entry)), "missing link for {id}");
        }
    }
}
