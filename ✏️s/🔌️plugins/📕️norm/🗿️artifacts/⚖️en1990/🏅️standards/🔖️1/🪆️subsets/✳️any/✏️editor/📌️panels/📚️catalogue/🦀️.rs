//! 📚️ EN 1990 play app panel — examples plus DE NA / EN ψ tables and importance factors.

use semio_s_plugin_norm_app_surface::{spec_trace_section_tables, CatalogueCell, CatalogueColumn, CatalogueRow, CatalogueTable};
use semio_s_artifact_norm_en1990_checks::spec_trace::{SECTIONS, TABLE as SPEC_TRACE};
use semio_s_artifact_norm_en1990_checks::{psi_for_category, NaDe, NaEn};
use semio_s_plugin_norm_compliance::{ClauseId, NationalAnnex};
use semio_s_artifact_norm_en1990_model::ImportanceClass;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::TreeWindows;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;

pub const BODY_CATALOGUE: &str = "norm.en1990.play.catalogue";

pub fn definition() -> PanelTabDefinition {
    semio_s_plugin_norm_app_surface::panel_definition(FRAMEWORK_PANEL_TAB_CATALOGUE_ID, LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"), PanelGroup::Workbench, BODY_CATALOGUE)
}

/// 📚️ Normative reference tables beside examples (EN 1990 A1.1 / DIN EN 1990/NA ψ + EN 1998-1 γ_I).
pub fn reference_tables() -> Vec<CatalogueTable> {
    let mut tables = spec_trace_section_tables(&SPEC_TRACE, SECTIONS, Some(crate::field_meta::en1990_field_meta));
    tables.extend([psi_table_en(), psi_table_de(), importance_gamma_i()]);
    tables
}

fn psi_columns() -> Vec<CatalogueColumn> {
    vec![
        CatalogueColumn { id: "category", label_en: "Category", label_de: "Kategorie", unit: None },
        CatalogueColumn { id: "psi0", label_en: "ψ₀", label_de: "ψ₀", unit: None },
        CatalogueColumn { id: "psi1", label_en: "ψ₁", label_de: "ψ₁", unit: None },
        CatalogueColumn { id: "psi2", label_en: "ψ₂", label_de: "ψ₂", unit: None },
    ]
}

fn psi_row(key: &str, label_en: &str, label_de: &str, annex: &impl NationalAnnex) -> CatalogueRow {
    let row = psi_for_category(annex, key);
    CatalogueRow {
        id: key.into(),
        cells: vec![
            CatalogueCell::localized(label_en, label_de),
            CatalogueCell::number(row.psi_0, 2),
            CatalogueCell::number(row.psi_1, 2),
            CatalogueCell::number(row.psi_2, 2),
        ],
    }
}

fn psi_table_en() -> CatalogueTable {
    let annex = NaEn;
    CatalogueTable {
        id: "table-a1-1-psi-en",
        title_en: "Combination factors ψ (EN)",
        title_de: "Kombinationsbeiwerte ψ (EN)",
        clause: ClauseId::new("EN 1990", "A1.1", "Table A1.1"),
        columns: psi_columns(),
        rows: vec![
            psi_row("residential", "Residential", "Wohnen", &annex),
            psi_row("office", "Office", "Büro", &annex),
            psi_row("congregation", "Congregation", "Versammlung", &annex),
            psi_row("retail", "Retail", "Verkauf", &annex),
            psi_row("storage", "Storage", "Lager", &annex),
            psi_row("snow", "Snow", "Schnee", &annex),
            psi_row("wind", "Wind", "Wind", &annex),
            psi_row("temperature", "Temperature", "Temperatur", &annex),
        ],
    }
}

fn psi_table_de() -> CatalogueTable {
    let annex = NaDe;
    CatalogueTable {
        id: "table-na-a1-1-psi-de",
        title_en: "Combination factors ψ (DE NA)",
        title_de: "Kombinationsbeiwerte ψ (DE NA)",
        clause: ClauseId::new("DIN EN 1990/NA", "NA.A.1.1", "Table NA.A.1.1"),
        columns: psi_columns(),
        rows: vec![
            psi_row("residential", "Residential", "Wohnen", &annex),
            psi_row("office", "Office", "Büro", &annex),
            psi_row("congregation", "Congregation", "Versammlung", &annex),
            psi_row("retail", "Retail", "Verkauf", &annex),
            psi_row("storage", "Storage", "Lager", &annex),
            psi_row("snow", "Snow ≤1000 m", "Schnee ≤1000 m", &annex),
            psi_row("snow_high", "Snow >1000 m", "Schnee >1000 m", &annex),
            psi_row("wind", "Wind", "Wind", &annex),
            psi_row("temperature", "Temperature", "Temperatur", &annex),
        ],
    }
}

fn importance_gamma_i() -> CatalogueTable {
    CatalogueTable {
        id: "importance-gamma-i",
        title_en: "Importance factor γ_I",
        title_de: "Bedeutungsbeiwert γ_I",
        clause: ClauseId::new("EN 1998-1", "4.2.5", "Table 4.3"),
        columns: vec![
            CatalogueColumn { id: "class", label_en: "Class", label_de: "Kategorie", unit: None },
            CatalogueColumn { id: "gamma", label_en: "γ_I", label_de: "γ_I", unit: None },
        ],
        rows: [ImportanceClass::I, ImportanceClass::II, ImportanceClass::III, ImportanceClass::IV]
            .into_iter()
            .map(|class| {
                let label = format!("{class:?}");
                CatalogueRow {
                    id: label.clone(),
                    cells: vec![CatalogueCell::text(label), CatalogueCell::number(class.gamma_i(), 1)],
                }
            })
            .collect(),
    }
}

/// 🧪️ Verification-case catalogue of EN 1990, each entry evaluated once on its example inputs.
pub fn verification_table(locale: semio_ui_locale::Locale) -> CatalogueTable {
    semio_s_plugin_norm_app_surface::verification_catalogue_table::<semio_s_artifact_norm_en1990_checks::catalogue::En1990Cases>("EN 1990", semio_s_plugin_norm_compliance::AnnexChoice::En, "", locale)
}

pub fn render(
    examples: Vec<semio_plugin::ExampleSource>,
    locale: semio_ui_locale::Locale,
    controller_id: &'static str,
    windows: &TreeWindows<'_>,
    rows: &[semio_s_plugin_norm_compliance::design_case::CaseRow],
    report: Option<semio_s_plugin_norm_app_surface::CatalogueAssessment<'_>>,
) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut tables = reference_tables();
    tables.push(semio_s_plugin_norm_app_surface::case_catalogue_table("en1990", &<semio_s_artifact_norm_en1990_checks::catalogue::En1990Cases as semio_s_plugin_norm_compliance::design_case::CaseCatalogue>::entries(), "", locale));
    tables.push(verification_table(locale));
    semio_s_plugin_norm_app_surface::render_catalogue_with_case_browser::<semio_s_artifact_norm_en1990_checks::catalogue::En1990Cases>(&examples, &tables, rows, locale, controller_id, windows, report)
}

