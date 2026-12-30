//! 📚️ EN 1998 play app panel — examples plus DIN EN 1998-1/NA Tables NA.1 and NA.4.

use semio_s_plugin_norm_app_surface::{spec_trace_section_tables, CatalogueCell, CatalogueColumn, CatalogueRow, CatalogueTable};
use semio_s_artifact_norm_en1998_inferences::spec_trace::{SECTIONS, TABLE as SPEC_TRACE};
use semio_s_plugin_norm_compliance::ClauseId;
use semio_s_artifact_norm_en1998_schema::na_de::{self, GroundCombo};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;

//#region 🔖️Constants
pub const BODY_CATALOGUE: &str = "norm.en1998.play.catalogue";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    semio_s_plugin_norm_app_surface::panel_definition(FRAMEWORK_PANEL_TAB_CATALOGUE_ID, LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"), PanelGroup::Workbench, BODY_CATALOGUE)
}
//#endregion 🔖️Definition

/// 📚️ Normative reference tables — same NA.1 / NA.4 consts `evaluate()` reads via `na_de`.
pub fn reference_tables() -> Vec<CatalogueTable> {
    let mut tables = spec_trace_section_tables(&SPEC_TRACE, SECTIONS, Some(crate::field_meta::en1998_field_meta));
    tables.extend([table_na1_plateau(), table_na4_ground_combos()]);
    tables
}

fn table_na1_plateau() -> CatalogueTable {
    CatalogueTable {
        id: "table-na-1-plateau-acceleration",
        title_en: "Reference acceleration a_gR from plateau acceleration S_aP,R (DE NA:2023-11)",
        title_de: "Bezugsbeschleunigung a_gR aus Plateau-Beschleunigung S_aP,R (DE NA:2023-11)",
        clause: ClauseId::new("DIN EN 1998-1/NA", "NA.3.2.1", "S_aP,R"),
        columns: vec![
            CatalogueColumn { id: "sapr", label_en: "S_aP,R", label_de: "S_aP,R", unit: Some("m/s²") },
            CatalogueColumn { id: "agr", label_en: "a_gR = S_aP,R / 2.5", label_de: "a_gR = S_aP,R / 2,5", unit: Some("m/s²") },
        ],
        rows: [0.5, 1.0, 1.5, 2.0, 2.5]
            .into_iter()
            .map(|s_ap_r| CatalogueRow {
                id: format!("s-ap-r-{s_ap_r}"),
                cells: vec![CatalogueCell::number(s_ap_r, 2), CatalogueCell::number(na_de::a_gr_from_s_ap_r(s_ap_r), 2)],
            })
            .collect(),
    }
}

fn ground_combo_row(combo: GroundCombo, label: &str) -> CatalogueRow {
    let (s, tb, tc, td) = combo.spectrum_params();
    CatalogueRow {
        id: label.into(),
        cells: vec![
            CatalogueCell::text(label),
            CatalogueCell::number(s, 2),
            CatalogueCell::number(tb, 2),
            CatalogueCell::number(tc, 2),
            CatalogueCell::number(td, 1),
        ],
    }
}

fn table_na4_ground_combos() -> CatalogueTable {
    CatalogueTable {
        id: "table-na-4-ground-combos",
        title_en: "Spectrum parameters S, T_B, T_C, T_D (DE NA)",
        title_de: "Spektrumparameter S, T_B, T_C, T_D (DE NA)",
        clause: ClauseId::new("DIN EN 1998-1/NA", "NA.3.2.2.2", "Table NA.4"),
        columns: vec![
            CatalogueColumn { id: "combo", label_en: "Ground combination", label_de: "Untergrundkombination", unit: None },
            CatalogueColumn { id: "S", label_en: "S", label_de: "S", unit: None },
            CatalogueColumn { id: "TB", label_en: "T_B", label_de: "T_B", unit: Some("s") },
            CatalogueColumn { id: "TC", label_en: "T_C", label_de: "T_C", unit: Some("s") },
            CatalogueColumn { id: "TD", label_en: "T_D", label_de: "T_D", unit: Some("s") },
        ],
        rows: vec![
            ground_combo_row(GroundCombo::AR, "A-R"),
            ground_combo_row(GroundCombo::BR, "B-R"),
            ground_combo_row(GroundCombo::CR, "C-R"),
            ground_combo_row(GroundCombo::BT, "B-T"),
            ground_combo_row(GroundCombo::CT, "C-T"),
            ground_combo_row(GroundCombo::CS, "C-S"),
        ],
    }
}

//#region 🔖️Render
/// 📚️ The verification-case catalogue evaluated once on its example inputs: one row per catalogue entry.
pub fn verification_table(locale: semio_ui_locale::Locale) -> CatalogueTable {
    semio_s_plugin_norm_app_surface::verification_catalogue_table::<semio_s_artifact_norm_en1998_inferences::case_catalogue::En1998Cases>("EN 1998", semio_s_plugin_norm_compliance::AnnexChoice::En, "", locale)
}

pub fn render(examples: Vec<semio_plugin::ExampleSource>, locale: semio_ui_locale::Locale, controller_id: &'static str, windows: &semio_plugin::TreeWindows<'_>, rows: &[semio_s_plugin_norm_compliance::design_case::CaseRow], report: Option<semio_s_plugin_norm_app_surface::CatalogueAssessment<'_>>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut tables = reference_tables();
    tables.push(verification_table(locale));
    semio_s_plugin_norm_app_surface::render_catalogue_with_case_browser::<semio_s_artifact_norm_en1998_inferences::case_catalogue::En1998Cases>(&examples, &tables, rows, locale, controller_id, windows, report)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buried_pipeline_trace_exposes_addable_screening_orientation_and_alignment_cases() {
        let tables = reference_tables();
        let table = tables.iter().find(|table| table.id == "spec-trace-buried-pipelines").unwrap();
        assert_eq!(table.rows[1].id, "ST-38");
        assert_eq!(table.rows[2].id, "ST-32");
        assert_eq!(table.rows[3].id, "ST-36");
        assert_eq!(table.rows[4].id, "ST-40");
        assert_eq!(table.rows[5].id, "ST-34");
        assert_eq!(table.rows[6].id, "ST-41");
        assert_eq!(table.rows[7].id, "ST-42");
        assert_eq!(table.rows[9].id, "ST-43");
        for (row_id, case_id) in [("ST-38", "C98-60"), ("ST-32", "C98-53"), ("ST-36", "C98-58"), ("ST-40", "C98-61"), ("ST-34", "C98-55"), ("ST-41", "C98-62"), ("ST-42", "C98-63"), ("ST-43", "C98-64"), ("ST-35", "C98-57"), ("ST-37", "C98-59"), ("ST-33", "C98-54")] {
            let row = table.rows.iter().find(|row| row.id == row_id).unwrap();
            assert!(row.cells.iter().any(|cell| matches!(cell, CatalogueCell::DesignCase(id) if *id == case_id)));
            assert!(semio_s_plugin_norm_app_surface::insert_case_edit::<semio_s_artifact_norm_en1998_inferences::case_catalogue::En1998Cases>(&[], case_id, 0).is_ok());
        }
        let row = table.rows.iter().find(|row| row.id == "ST-10").unwrap();
        assert!(row.cells.iter().any(|cell| matches!(cell, CatalogueCell::DesignCase("C98-28"))));
        assert!(semio_s_plugin_norm_app_surface::insert_case_edit::<semio_s_artifact_norm_en1998_inferences::case_catalogue::En1998Cases>(&[], "C98-28", 0).is_ok());
    }

    #[test]
    fn part_four_overview_has_separate_tank_silo_and_pipeline_sections() {
        let tables = reference_tables();
        for (section, first, last) in [
            ("spec-trace-silos", "ST-01", "ST-12"),
            ("spec-trace-tank-systems", "ST-13", "ST-18"),
            ("spec-trace-above-ground-pipelines", "ST-31", "ST-25"),
            ("spec-trace-buried-pipelines", "ST-03", "ST-10"),
        ] {
            let table = tables.iter().find(|table| table.id == section).unwrap();
            assert_eq!(table.rows.first().unwrap().id, first);
            assert_eq!(table.rows.last().unwrap().id, last);
        }
    }

    #[test]
    fn overview_retains_cross_workflow_provisions() {
        let tables = reference_tables();
        assert_eq!(tables[0].id, "spec-trace-buildings");
        assert!(tables[0].rows.iter().any(|row| row.id == "GE-01"));
        assert!(tables[1].rows.iter().any(|row| row.id == "BR-11"));
        assert!(tables[2].rows.iter().any(|row| row.id == "BR-11"));
        assert!(tables.windows(2).any(|pair| pair[0].id == "spec-trace-buried-pipelines" && pair[1].id == "spec-trace-towers"));
    }
}
//#endregion 🧪️Tests
