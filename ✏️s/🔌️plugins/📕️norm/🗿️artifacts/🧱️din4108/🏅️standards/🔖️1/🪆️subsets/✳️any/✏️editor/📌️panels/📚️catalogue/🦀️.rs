//! 📚️ DIN 4108 play app panel — examples plus design-λ, Table 3 R_min, and 4108-10 application classes.

use semio_s_plugin_norm_app_surface::{spec_trace_section_tables, CatalogueCell, CatalogueColumn, CatalogueRow, CatalogueTable};
use semio_s_artifact_norm_din4108_spec_trace::{SECTIONS, TABLE as SPEC_TRACE};
use semio_s_plugin_norm_compliance::{AnnexChoice, ClauseId};
use semio_s_artifact_norm_din4108_checks::{part_3::catalogue::Din4108PeriodCases, part_7::pressure_test::catalogue::Din4108PressureCases};
use semio_s_artifact_norm_din4108_checks::{choices, part_2, part_4, part_10};
use semio_s_plugin_norm_compliance::design_case::InputChoice;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::TreeWindows;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;

//#region 🔖️Constants
pub const BODY_CATALOGUE: &str = "norm.din4108.play.catalogue";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    semio_s_plugin_norm_app_surface::panel_definition(FRAMEWORK_PANEL_TAB_CATALOGUE_ID, LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"), PanelGroup::Workbench, BODY_CATALOGUE)
}
//#endregion 🔖️Definition

//#region 🔖️Tables
/// 📚️ Normative reference tables beside examples (DIN 4108-4 λ, DIN 4108-2 Table 3, DIN 4108-10 Table 1).
pub fn reference_tables() -> Vec<CatalogueTable> {
    let mut tables = spec_trace_section_tables(&SPEC_TRACE, SECTIONS, Some(crate::field_meta::din4108_field_meta));
    tables.extend([design_lambda_table(), table3_r_min_table(), application_property_table()]);
    tables
}

fn named(choices: &[InputChoice], value: &str) -> CatalogueCell {
    let name = choices::label(choices, value);
    if value.is_empty() { CatalogueCell::Empty } else { CatalogueCell::localized(name.en, name.de) }
}

fn design_lambda_table() -> CatalogueTable {
    CatalogueTable {
        id: "din4108-4-design-lambda",
        title_en: "Design thermal conductivity λ",
        title_de: "Bemessungswärmeleitfähigkeit λ",
        clause: ClauseId::new("DIN 4108-4", "Table 1", "λ"),
        columns: vec![
            CatalogueColumn { id: "material", label_en: "Material", label_de: "Baustoff", unit: None },
            CatalogueColumn { id: "lambda", label_en: "λ_design", label_de: "λ_Bemessung", unit: Some("W/(m·K)") },
        ],
        rows: part_4::DESIGN_LAMBDA_MATERIALS
            .iter()
            .map(|id| CatalogueRow {
                id: (*id).into(),
                cells: vec![named(choices::MATERIAL, id), CatalogueCell::number(part_4::design_lambda(id).unwrap_or(f64::NAN), 3)],
            })
            .collect(),
    }
}

fn table3_r_min_table() -> CatalogueTable {
    CatalogueTable {
        id: "din4108-2-table3-r-min",
        title_en: "Minimum thermal resistance R_min",
        title_de: "Mindestwärmedurchlasswiderstand R_min",
        clause: ClauseId::new("DIN 4108-2", "Table 3", "R_min"),
        columns: vec![
            CatalogueColumn { id: "kind", label_en: "Element kind", label_de: "Bauteilart", unit: None },
            CatalogueColumn { id: "adjacent", label_en: "Adjacent", label_de: "Angrenzend", unit: None },
            CatalogueColumn { id: "mass", label_en: "Mass class", label_de: "Masseklasse", unit: None },
            CatalogueColumn { id: "r_min", label_en: "R_min", label_de: "R_min", unit: Some("m²K/W") },
        ],
        rows: part_2::TABLE3_R_MIN_ROWS
            .iter()
            .map(|(kind, adjacent, mass)| CatalogueRow {
                id: format!("{kind}:{adjacent}:{mass}"),
                cells: vec![
                    named(choices::KIND, kind),
                    named(choices::ADJACENT, adjacent),
                    if *mass == "light" { CatalogueCell::localized("Light", "Leicht") } else { CatalogueCell::localized("Heavy", "Schwer") },
                    CatalogueCell::number(part_2::table3_cell(kind, adjacent, mass), 2),
                ],
            })
            .collect(),
    }
}

fn application_property_table() -> CatalogueTable {
    CatalogueTable {
        id: "din4108-10-application-classes",
        title_en: "Application and property classes",
        title_de: "Anwendungsgebiete und Eigenschaftsklassen",
        clause: ClauseId::new("DIN 4108-10", "Table 1", "application"),
        columns: vec![
            CatalogueColumn { id: "app", label_en: "Application", label_de: "Anwendung", unit: None },
            CatalogueColumn { id: "compressive", label_en: "Min compressive", label_de: "Min. Druck", unit: None },
            CatalogueColumn { id: "water", label_en: "Min water", label_de: "Min. Wasser", unit: None },
            CatalogueColumn { id: "tensile", label_en: "Min tensile (meaning not confirmed)", label_de: "Min. Zug (Bedeutung nicht bestätigt)", unit: None },
            CatalogueColumn { id: "acoustic", label_en: "Min acoustic", label_de: "Min. Akustik", unit: None },
        ],
        rows: part_10::CATALOGUE_APPLICATION_TYPES
            .iter()
            .map(|app| {
                let (id, c, w, t, a) = part_10::application_property_row(*app);
                CatalogueRow {
                    id: id.into(),
                    cells: vec![
                        named(choices::APPLICATION, id),
                        named(choices::COMPRESSIVE, c),
                        named(choices::WATER, w),
                        named(choices::TENSILE, t),
                        named(choices::ACOUSTIC, a),
                    ],
                }
            })
            .collect(),
    }
}
//#endregion 🔖️Tables

//#region 🔖️Render
fn catalogue_tables(locale: semio_ui_locale::Locale) -> Vec<CatalogueTable> {
    let mut tables = reference_tables();
    tables.push(CatalogueTable {
        id: "verification-pressure-tests",
        title_en: "Pressure test verification",
        title_de: "Nachweise zur Differenzdruckmessung",
        ..semio_s_plugin_norm_app_surface::verification_catalogue_table::<Din4108PressureCases>("GModG §26", AnnexChoice::De, "", locale)
    });
    tables.push(CatalogueTable {
        id: "verification-moisture",
        title_en: "Moisture verification",
        title_de: "Feuchteschutznachweise",
        ..semio_s_plugin_norm_app_surface::verification_catalogue_table::<Din4108PeriodCases>("DIN 4108-3 Annex A", AnnexChoice::De, "", locale)
    });
    tables
}

pub fn render(
    examples: Vec<semio_plugin::ExampleSource>,
    locale: semio_ui_locale::Locale,
    controller_id: &'static str,
    windows: &TreeWindows<'_>,
 report: Option<semio_s_plugin_norm_app_surface::CatalogueAssessment<'_>>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let tables = catalogue_tables(locale);
    semio_s_plugin_norm_app_surface::render_catalogue(&examples, &tables, locale, controller_id, windows, report)
}

pub fn render_with_cases(
    examples: Vec<semio_plugin::ExampleSource>,
    locale: semio_ui_locale::Locale,
    controller_id: &'static str,
    windows: &TreeWindows<'_>,
    rows: &[semio_s_plugin_norm_compliance::design_case::CaseRow],
 report: Option<semio_s_plugin_norm_app_surface::CatalogueAssessment<'_>>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let tables = catalogue_tables(locale);
    semio_s_plugin_norm_app_surface::render_catalogue_with_case_browser::<semio_s_artifact_norm_din4108_checks::design_cases::Din4108Cases>(&examples, &tables, rows, locale, controller_id, windows, report)
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
