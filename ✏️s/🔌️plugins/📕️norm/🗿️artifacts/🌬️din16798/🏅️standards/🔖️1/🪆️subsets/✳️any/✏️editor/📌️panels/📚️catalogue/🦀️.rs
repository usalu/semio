//! 📚️ DIN EN 16798 play app panel — examples plus SFP, draught, and Annex B reference tables.

use semio_s_plugin_norm_app_surface::{spec_trace_section_tables, CatalogueCell, CatalogueColumn, CatalogueRow, CatalogueTable};
#[path = "../../../🧭️spec-trace/🦀️.rs"]
mod spec_trace;
use spec_trace::{SECTIONS, TABLE as SPEC_TRACE};
use semio_s_artifact_norm_din16798_checks::part_1::{co2_above_outdoor_ppm, draught_limit_percent, outdoor_air_per_area_l_s_m2, outdoor_air_per_person_l_s};
use semio_s_artifact_norm_din16798_checks::part_3::sfp_bound;
use semio_s_artifact_norm_din16798_checks::{ComfortCategory, LocalComfortDesign, PollutionClass};
use semio_s_plugin_norm_compliance::{AnnexChoice, ClauseId};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::TreeWindows;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;

//#region 🔖️Constants
pub const BODY_CATALOGUE: &str = "norm.din16798.play.catalogue";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    semio_s_plugin_norm_app_surface::panel_definition(FRAMEWORK_PANEL_TAB_CATALOGUE_ID, LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"), PanelGroup::Workbench, BODY_CATALOGUE)
}
//#endregion 🔖️Definition

//#region 🔖️Tables
/// 📚️ Normative reference tables beside examples (EN 16798-3 §9.5 SFP, ISO 7730 DR, Annex B.6/B.7, annex CO₂).
pub fn reference_tables() -> Vec<CatalogueTable> {
    let mut tables = spec_trace_section_tables(&SPEC_TRACE, SECTIONS, Some(crate::field_meta::din16798_field_meta));
    tables.extend([local_thermal_comfort_design(), draught_rate_limits(), co2_design_deltas(), table_b6_b7_outdoor_air(), sfp_class_bounds()]);
    tables
}

fn sfp_class_bounds() -> CatalogueTable {
    CatalogueTable {
        id: "sfp-class-bounds",
        title_en: "SFP class bounds",
        title_de: "SFP-Klassengrenzen",
        clause: ClauseId::new("EN 16798-3", "§9.5", "SFP"),
        columns: vec![
            CatalogueColumn { id: "class", label_en: "Class", label_de: "Klasse", unit: None },
            CatalogueColumn { id: "bound", label_en: "Max SFP", label_de: "Max. SFP", unit: Some("W/(m³/s)") },
        ],
        rows: (0u8..8)
            .map(|class| CatalogueRow {
                id: class.to_string(),
                cells: vec![CatalogueCell::text(format!("SFP {class}")), CatalogueCell::number(sfp_bound(class), 0)],
            })
            .collect(),
    }
}

/// 🏠️ Presents the published local-comfort design rows with their units and conditions.
fn local_thermal_comfort_design() -> CatalogueTable {
    use semio_s_artifact_norm_din16798_checks::german_local_comfort_design;

    let categories = [ComfortCategory::I, ComfortCategory::II, ComfortCategory::III];
    let design = categories.map(|category| german_local_comfort_design(category).expect("published Table NA.4 row"));
    let number = CatalogueCell::number;
    let strict = |limit: f64| CatalogueCell::localized(format!("< {limit}"), format!("< {}", semio_s_plugin_norm_compliance::german_number(limit)));
    let limits = |en, de, values: [CatalogueCell; 3]| {
        let mut cells = vec![CatalogueCell::localized(en, de)];
        cells.extend(values);
        cells
    };
    let numeric = |id, en, de, value: fn(&LocalComfortDesign) -> f64, decimals| CatalogueRow {
        id: String::from(id),
        cells: limits(en, de, design.each_ref().map(|row| number(value(row), decimals))),
    };
    let radiant = |id, en, de, index| CatalogueRow {
        id: String::from(id),
        cells: limits(en, de, design.map(|row| strict(row.radiant_limits_k[index]))),
    };
    CatalogueTable {
        id: "local-thermal-comfort-na4",
        title_en: "Local thermal comfort design criteria",
        title_de: "Auslegungskriterien für lokale thermische Behaglichkeit",
        clause: ClauseId::new("DIN EN 16798-1:2022-03", "Table NA.4", "NA.4"),
        columns: vec![
            CatalogueColumn { id: "criterion", label_en: "Criterion", label_de: "Kriterium", unit: None },
            CatalogueColumn { id: "I", label_en: "Category I", label_de: "Kategorie I", unit: None },
            CatalogueColumn { id: "II", label_en: "Category II", label_de: "Kategorie II", unit: None },
            CatalogueColumn { id: "III", label_en: "Category III", label_de: "Kategorie III", unit: None },
        ],
        rows: vec![
            numeric("draught", "Draught rate (%)", "Zugluftrate (%)", |row| row.draught_limit_percent, 0),
            numeric("winter-speed", "Winter air speed (m/s)", "Luftgeschwindigkeit Winter (m/s)", |row| row.winter_speed_limit_m_s, 2),
            numeric("summer-speed", "Summer air speed (m/s)", "Luftgeschwindigkeit Sommer (m/s)", |row| row.summer_speed_limit_m_s, 2),
            numeric("vertical-pd", "Vertical difference PD (%)", "PD der vertikalen Temperaturdifferenz (%)", |row| row.vertical_discomfort_percent, 0),
            numeric("vertical-difference", "Head–ankle air-temperature difference (K)", "Lufttemperaturdifferenz Kopf–Fußgelenk (K)", |row| row.vertical_difference_limit_k, 0),
            numeric("floor-pd", "Floor temperature PD (%)", "PD der Fußbodentemperatur (%)", |row| row.floor_discomfort_percent, 0),
            CatalogueRow {
                id: "floor-range".into(),
                cells: limits("Floor surface range (°C)", "Fußbodenoberflächentemperatur (°C)", design.map(|row| {
                    let [min, max] = row.floor_range_c;
                    CatalogueCell::localized(format!("{min}–{max}"), format!("{}–{}", semio_s_plugin_norm_compliance::german_number(min), semio_s_plugin_norm_compliance::german_number(max)))
                })),
            },
            numeric("radiant-pd", "Radiant asymmetry PD (%)", "PD der Strahlungsasymmetrie (%)", |row| row.radiant_discomfort_percent, 0),
            radiant("warm-ceiling", "Warm ceiling (K)", "Warme Decke (K)", 0),
            radiant("cool-wall", "Cool wall (K)", "Kühle Wand (K)", 1),
            radiant("cool-ceiling", "Cool ceiling (K)", "Kühle Decke (K)", 2),
            radiant("warm-wall", "Warm wall (K)", "Warme Wand (K)", 3),
            CatalogueRow {
                id: "conditions".into(),
                cells: vec![
                    CatalogueCell::localized(
                        "The speed values assume 1.2 met, 40% turbulence and air and operative temperatures of about 20 °C in winter or 26 °C in summer. The vertical difference is measured at 1.1 and 0.1 m.",
                        "Die Luftgeschwindigkeiten gelten bei 1,2 met, 40 % Turbulenz und gleicher Luft- und operativer Temperatur von etwa 20 °C im Winter oder 26 °C im Sommer. Die vertikale Differenz wird bei 1,1 und 0,1 m erfasst.",
                    ),
                    CatalogueCell::Empty, CatalogueCell::Empty, CatalogueCell::Empty,
                ],
            },
        ],
    }
}

fn draught_rate_limits() -> CatalogueTable {
    CatalogueTable {
        id: "draught-rate-limits",
        title_en: "Draught rate design limits",
        title_de: "Grenzwerte für die Zugluftrate",
        clause: ClauseId::new("EN 16798-1", "Tables B.3 / NA.4", "DR"),
        columns: vec![
            CatalogueColumn { id: "cat", label_en: "Category", label_de: "Kategorie", unit: None },
            CatalogueColumn { id: "en", label_en: "EN B.3", label_de: "EN B.3", unit: Some("%") },
            CatalogueColumn { id: "de", label_en: "DE NA.4", label_de: "DE NA.4", unit: Some("%") },
        ],
        rows: [("I", ComfortCategory::I), ("II", ComfortCategory::II), ("III", ComfortCategory::III)]
            .into_iter()
            .filter_map(|(label, cat)| Some(CatalogueRow {
                id: label.into(),
                cells: vec![
                    CatalogueCell::text(label),
                    CatalogueCell::number(draught_limit_percent(AnnexChoice::En, cat)?, 0),
                    CatalogueCell::number(draught_limit_percent(AnnexChoice::De, cat)?, 0),
                ],
            }))
            .collect(),
    }
}

fn co2_design_deltas() -> CatalogueTable {
    CatalogueTable {
        id: "co2-design-deltas",
        title_en: "CO₂ above outdoor (Tables B.9 / NA.9)",
        title_de: "CO₂ über Außenluft (Tabellen B.9 / NA.9)",
        clause: ClauseId::new("EN 16798-1", "Tables B.9 / NA.9", "CO₂"),
        columns: vec![
            CatalogueColumn { id: "cat", label_en: "Category", label_de: "Kategorie", unit: None },
            CatalogueColumn { id: "en", label_en: "EN B.9", label_de: "EN B.9", unit: Some("ppm") },
            CatalogueColumn { id: "de", label_en: "DE NA.9", label_de: "DE NA.9", unit: Some("ppm") },
        ],
        rows: [ComfortCategory::I, ComfortCategory::II, ComfortCategory::III, ComfortCategory::IV]
            .into_iter()
            .map(|cat| {
                let label = match cat {
                    ComfortCategory::I => "I",
                    ComfortCategory::II => "II",
                    ComfortCategory::III => "III",
                    ComfortCategory::IV => "IV",
                };
                CatalogueRow {
                    id: label.into(),
                    cells: vec![CatalogueCell::text(label), CatalogueCell::number(co2_above_outdoor_ppm(AnnexChoice::En, cat), 0), CatalogueCell::number(co2_above_outdoor_ppm(AnnexChoice::De, cat), 0)],
                }
            })
            .collect(),
    }
}

fn table_b6_b7_outdoor_air() -> CatalogueTable {
    CatalogueTable {
        id: "table-b6-b7-outdoor-air",
        title_en: "Outdoor air rates (Tables B.6/B.7, low pollution)",
        title_de: "Außenluftraten (Tabellen B.6/B.7, geringe Belastung)",
        clause: ClauseId::new("EN 16798-1", "Annex B", "B.6/B.7"),
        columns: vec![
            CatalogueColumn { id: "cat", label_en: "Category", label_de: "Kategorie", unit: None },
            CatalogueColumn { id: "qp", label_en: "q_p", label_de: "q_p", unit: Some("L/(s·pers)") },
            CatalogueColumn { id: "qa", label_en: "q_a", label_de: "q_a", unit: Some("L/(s·m²)") },
        ],
        rows: [ComfortCategory::I, ComfortCategory::II, ComfortCategory::III, ComfortCategory::IV]
            .into_iter()
            .map(|cat| {
                let label = match cat {
                    ComfortCategory::I => "I",
                    ComfortCategory::II => "II",
                    ComfortCategory::III => "III",
                    ComfortCategory::IV => "IV",
                };
                CatalogueRow {
                    id: label.into(),
                    cells: vec![
                        CatalogueCell::text(label),
                        CatalogueCell::number(outdoor_air_per_person_l_s(cat), 1),
                        CatalogueCell::number(outdoor_air_per_area_l_s_m2(cat, PollutionClass::Low), 2),
                    ],
                }
            })
            .collect(),
    }
}

//#endregion 🔖️Tables

//#region 🔖️Render
/// 📚️ Lists every declared example plus normative DIN EN 16798 reference tables.
pub fn render(
    examples: Vec<semio_plugin::ExampleSource>,
    locale: semio_ui_locale::Locale,
    controller_id: &'static str,
    windows: &TreeWindows<'_>,
    report: Option<semio_s_plugin_norm_app_surface::CatalogueAssessment<'_>>,
) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let tables = reference_tables();
    semio_s_plugin_norm_app_surface::render_catalogue(&examples, &tables, locale, controller_id, windows, report)
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
