//! 📚️ EN 1993 play app panel — selectable examples plus partial-factor and section-property tables.

use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;

use semio_s_plugin_norm_app_surface::{spec_trace_section_tables, verification_catalogue_table, CatalogueCell, CatalogueColumn, CatalogueRow, CatalogueTable};
use semio_s_plugin_norm_compliance::ClauseId;
use semio_s_artifact_norm_en1993_model::rolled_heb_catalogue;
use semio_s_artifact_norm_en1993_checks::spec_trace::{SECTIONS, TABLE as SPEC_TRACE};
use semio_s_artifact_norm_en1993_checks::case_catalogue::En1993Cases;
use semio_s_artifact_norm_en1993_checks::AnnexParams;
use semio_s_plugin_norm_compliance::AnnexChoice;

//#region 🔖️Constants
pub const BODY_CATALOGUE: &str = "norm.en1993.play.catalogue";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    semio_s_plugin_norm_app_surface::panel_definition(FRAMEWORK_PANEL_TAB_CATALOGUE_ID, LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"), PanelGroup::Workbench, BODY_CATALOGUE)
}
//#endregion 🔖️Definition

/// 📚️ Normative reference tables — same γ_M and rolled HEB properties `evaluate()` reads.
pub fn reference_tables(locale: semio_ui_locale::Locale) -> Vec<CatalogueTable> {
    let mut tables = spec_trace_section_tables(&SPEC_TRACE, SECTIONS, Some(crate::field_meta::en1993_field_meta));
    tables.extend([partial_factor_table(), section_property_table(), verification_catalogue_table::<En1993Cases>("EN 1993", AnnexChoice::En, "", locale)]);
    tables
}

fn partial_factor_table() -> CatalogueTable {
    CatalogueTable {
        id: "table-en1993-gamma-m",
        title_en: "Partial factors γ_M (EN / DE NA)",
        title_de: "Teilsicherheitsbeiwerte γ_M (EN / DE NA)",
        clause: ClauseId::new("EN 1993-1-1", "6", "6.1"),
        columns: vec![
            CatalogueColumn { id: "symbol", label_en: "Factor", label_de: "Beiwert", unit: None },
            CatalogueColumn { id: "en", label_en: "EN recommended", label_de: "EN empfohlen", unit: None },
            CatalogueColumn { id: "de", label_en: "DE national annex", label_de: "DE Nationaler Anhang", unit: None },
        ],
        rows: vec![
            CatalogueRow { id: "gammaM0".into(), cells: vec![CatalogueCell::text("γ_M0"), CatalogueCell::number(AnnexParams::en().gamma_m0, 2), CatalogueCell::number(AnnexParams::de().gamma_m0, 2)] },
            CatalogueRow { id: "gammaM1".into(), cells: vec![CatalogueCell::text("γ_M1"), CatalogueCell::number(AnnexParams::en().gamma_m1, 2), CatalogueCell::number(AnnexParams::de().gamma_m1, 2)] },
            CatalogueRow { id: "gammaM2".into(), cells: vec![CatalogueCell::text("γ_M2"), CatalogueCell::number(AnnexParams::en().gamma_m2, 2), CatalogueCell::number(AnnexParams::de().gamma_m2, 2)] },
            CatalogueRow { id: "gammaM3".into(), cells: vec![CatalogueCell::text("γ_M3"), CatalogueCell::number(AnnexParams::en().gamma_m3, 2), CatalogueCell::number(AnnexParams::de().gamma_m3, 2)] },
            CatalogueRow { id: "gammaMf".into(), cells: vec![CatalogueCell::text("γ_Mf"), CatalogueCell::number(AnnexParams::en().gamma_mf, 2), CatalogueCell::number(AnnexParams::de().gamma_mf, 2)] },
        ],
    }
}

fn section_property_table() -> CatalogueTable {
    CatalogueTable {
        id: "table-en1993-heb-sections",
        title_en: "Rolled HEB section properties",
        title_de: "Walzprofile HEB — Querschnittswerte",
        clause: ClauseId::new("EN 1993-1-1", "5", "Table 5.2"),
        columns: vec![
            CatalogueColumn { id: "designation", label_en: "Designation", label_de: "Bezeichnung", unit: None },
            CatalogueColumn { id: "area", label_en: "Area A", label_de: "Fläche A", unit: Some("cm²") },
            CatalogueColumn { id: "wply", label_en: "W_pl,y", label_de: "W_pl,y", unit: Some("cm³") },
            CatalogueColumn { id: "iy", label_en: "I_y", label_de: "I_y", unit: Some("cm⁴") },
        ],
        rows: rolled_heb_catalogue()
            .into_iter()
            .map(|s| CatalogueRow {
                id: s.id.clone(),
                cells: vec![
                    CatalogueCell::text(s.designation.clone()),
                    CatalogueCell::number(s.area * 1.0e4, 2),
                    CatalogueCell::number(s.w_pl_y * 1.0e6, 1),
                    CatalogueCell::number(s.iy * 1.0e8, 1),
                ],
            })
            .collect(),
    }
}

//#region 🔖️Render
pub fn render(examples: Vec<semio_plugin::ExampleSource>, locale: semio_ui_locale::Locale, controller_id: &'static str, windows: &semio_plugin::TreeWindows<'_>, rows: &[semio_s_plugin_norm_compliance::design_case::CaseRow], report: Option<semio_s_plugin_norm_app_surface::CatalogueAssessment<'_>>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    semio_s_plugin_norm_app_surface::render_catalogue_with_case_browser::<En1993Cases>(&examples, &reference_tables(locale), rows, locale, controller_id, windows, report)
}
//#endregion 🔖️Render

#[cfg(test)]
mod overview_tests {
    use super::*;

    #[test]
    fn fire_workflow_retains_the_unmodelled_case() {
        let tables = reference_tables(semio_ui_locale::Locale::En);
        let fire = tables.iter().find(|table| table.id == "spec-trace-fire").unwrap();
        assert!(fire.rows.iter().any(|row| row.id == "V-609"));
        assert!(fire.rows.iter().any(|row| row.id == "V-901"));
    }
}
