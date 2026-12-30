use crate::panels::catalogue::*;
use crate::unit_tests::context;
use semio_ui_locale::Locale;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_s_plugin_norm_app_surface::CatalogueCell;
use semio_s_artifact_norm_en1995_schema::checks::timber::k_mod;
use semio_s_artifact_norm_en1995_schema::checks::timber::strength_class_options;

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

fn projected(locale: Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let node = render(semio_s_artifact_norm_en1995_examples::examples(), locale, "norm.catalogue", &semio_plugin::TreeWindows::unhosted(), None).expect("catalogue");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project")
}

#[test]
fn renders_reference_tables_with_examples() {
    let json = projected(Locale::En);
    assert!(json.contains("norm-catalogue.examples"), "{json}");
    for example in semio_s_artifact_norm_en1995_examples::examples() {
        assert!(json.contains(&format!("norm-catalogue.{}", example.id())), "missing example {}: {json}", example.id());
    }
    for table in reference_tables(Locale::En) {
        assert!(json.contains(&format!("norm-catalogue.table-{}", table.id)), "missing table {}: {json}", table.id);
        assert!(!table.rows.is_empty(), "table {} must not be empty", table.id);
        for row in &table.rows {
            assert_eq!(row.cells.len(), table.columns.len(), "table {} row {} must fill every column", table.id, row.id);
        }
    }
}

#[test]
fn strength_class_table_lists_every_tabulated_class_with_values() {
    let tables = reference_tables(Locale::En);
    let classes = tables.iter().find(|t| t.id == "strength-classes").expect("strength table");
    assert_eq!(classes.rows.len(), strength_class_options().len());
    let gl28h = classes.rows.iter().find(|r| r.id == "gl28h").expect("GL28h row");
    assert_eq!(gl28h.cells[2], CatalogueCell::number(28.0, 1));
    assert_eq!(gl28h.cells[8], CatalogueCell::number(425.0, 0));
    let fasteners = tables.iter().find(|t| t.id == "fastener-types").expect("fastener table");
    let nail = fasteners.rows.iter().find(|r| r.id == "nail").expect("nail row");
    assert_eq!(nail.cells[3..], [CatalogueCell::number(12.0, 0), CatalogueCell::number(15.0, 0), CatalogueCell::number(5.0, 0)]);
    let k_mod = tables.iter().find(|t| t.id == "k-mod").expect("k_mod table");
    assert_eq!(k_mod.rows.len(), 3);
    assert_eq!(k_mod.rows[2].cells[1], CatalogueCell::number(0.5, 2));
    let roles = tables.iter().find(|t| t.id == "member-roles").expect("role table");
    assert_eq!(roles.rows.len(), 4);
}

fn cells(locale: Locale) -> Vec<CatalogueCell> {
    reference_tables(locale).into_iter().flat_map(|table| table.rows).flat_map(|row| row.cells).collect()
}

#[test]
fn reference_tables_are_localized_in_english_and_german() {
    let en = projected(Locale::En);
    let de = projected(Locale::De);
    assert!(en.contains("Strength classes") && en.contains("Dowel-type fasteners") && en.contains("Member roles"), "{en}");
    assert!(de.contains("Festigkeitsklassen") && de.contains("Stiftförmige Verbindungsmittel") && de.contains("Bauteilrollen"), "{de}");
    let (en_cells, de_cells) = (cells(Locale::En), cells(Locale::De));
    for text in ["Glulam (EN 14080)", "Bridge — EN 1995-2 girder", "Dowel"] {
        assert!(en_cells.contains(&CatalogueCell::text(text)), "English tables must contain {text}");
        assert!(!de_cells.contains(&CatalogueCell::text(text)), "German tables must not leak {text}");
    }
    for text in ["Brettschichtholz (EN 14080)", "Brücke — Träger nach EN 1995-2", "Stabdübel", "0,082·(1 − 0,01·d)·ρ_k"] {
        assert!(de_cells.contains(&CatalogueCell::text(text)), "German tables must contain {text}");
    }
}

#[test]
fn the_verification_catalogue_table_has_one_row_per_catalogue_entry() {
    use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
    let table = reference_tables(Locale::En).into_iter().find(|t| t.id == "verification-cases").expect("table");
    assert_eq!(table.rows.len(), semio_s_artifact_norm_en1995_schema::checks::timber::En1995Cases::entries().len());
    assert!(!table.rows.is_empty());
}
