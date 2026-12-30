//! 📚️ VDI 3805 play app panel — examples plus Blatt code-list catalogue tables.

use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::TreeWindows;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;

use semio_s_plugin_norm_app_surface::{CatalogueCell, CatalogueColumn, CatalogueRow, CatalogueTable};
use semio_s_plugin_norm_compliance::ClauseId;
use semio_s_artifact_norm_vdi3805_checks::{PART29_FUNCTIONS, Part29Function};
use semio_s_artifact_norm_vdi3805_model::{CONNECTION_TYPE_ROWS, FILTER_CLASS_ROWS, PRESSURE_CLASS_ROWS, SHEET_NUMERIC_BOUNDS_AIRFLOW, SHEET_NUMERIC_BOUNDS_DN, SHEET_NUMERIC_BOUNDS_16_PRESSURE_DROP_PA};

#[path = "../../../🧭️spec-trace/🦀️.rs"]
mod spec_trace;

pub const BODY_CATALOGUE: &str = "norm.vdi3805.play.catalogue";

pub fn definition() -> PanelTabDefinition {
    semio_s_plugin_norm_app_surface::panel_definition(FRAMEWORK_PANEL_TAB_CATALOGUE_ID, LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"), PanelGroup::Workbench, BODY_CATALOGUE)
}

/// 📋 Blatt-sourced connection types (VDI 3805-1 §6.2 / product-sheet Anschlussart code lists).
fn connection_type_table() -> CatalogueTable {
    CatalogueTable {
        id: "connection-types",
        title_en: "Connection types",
        title_de: "Anschlussarten",
        clause: ClauseId::new("VDI 3805", "1", "6.2"),
        columns: vec![
            CatalogueColumn { id: "code", label_en: "Code", label_de: "Code", unit: None },
            CatalogueColumn { id: "meaning", label_en: "Meaning", label_de: "Bedeutung", unit: None },
        ],
        rows: CONNECTION_TYPE_ROWS
            .iter()
            .map(|(code, en, de)| CatalogueRow {
                id: (*code).into(),
                cells: vec![CatalogueCell::text(*code), CatalogueCell::localized(*en, *de)],
            })
            .collect(),
    }
}

/// 📋 Pressure classes PN (VDI 3805 product sheets / DIN EN 1092 pressure series).
fn pressure_class_table() -> CatalogueTable {
    CatalogueTable {
        id: "pressure-classes",
        title_en: "Pressure classes",
        title_de: "Druckstufen",
        clause: ClauseId::new("VDI 3805", "1", "6.3"),
        columns: vec![
            CatalogueColumn { id: "code", label_en: "PN", label_de: "PN", unit: None },
            CatalogueColumn { id: "bar", label_en: "Nominal pressure", label_de: "Nenndruck", unit: Some("bar") },
        ],
        rows: PRESSURE_CLASS_ROWS
            .iter()
            .map(|(code, bar)| CatalogueRow {
                id: (*code).into(),
                cells: vec![CatalogueCell::text(*code), CatalogueCell::number(*bar, 0)],
            })
            .collect(),
    }
}

/// 📋 Air-filter classification examples used in manufacturer catalogues.
fn filter_class_table() -> CatalogueTable {
    CatalogueTable {
        id: "filter-classes",
        title_en: "Air-filter classifications",
        title_de: "Luftfilterklassen",
        clause: ClauseId::new("VDI 3805", "10", "1"),
        columns: vec![
            CatalogueColumn { id: "code", label_en: "Class", label_de: "Klasse", unit: None },
            CatalogueColumn { id: "meaning", label_en: "Meaning", label_de: "Bedeutung", unit: None },
        ],
        rows: FILTER_CLASS_ROWS
            .iter()
            .map(|(code, en, de)| CatalogueRow {
                id: (*code).into(),
                cells: vec![CatalogueCell::text(*code), CatalogueCell::localized(*en, *de)],
            })
            .collect(),
    }
}

/// 📋 Airflow domain (VDI 3805-16/19) — same numbers evaluate() reads.
fn airflow_domain_table() -> CatalogueTable {
    let (min_v, max_v) = SHEET_NUMERIC_BOUNDS_AIRFLOW;
    CatalogueTable {
        id: "airflow-domain",
        title_en: "Airflow domain",
        title_de: "Volumenstrom-Bereich",
        clause: ClauseId::new("VDI 3805", "19", "4.2"),
        columns: vec![
            CatalogueColumn { id: "bound", label_en: "Bound", label_de: "Schranke", unit: None },
            CatalogueColumn { id: "value", label_en: "Airflow", label_de: "Volumenstrom", unit: Some("m³/s") },
        ],
        rows: vec![
            CatalogueRow { id: "min".into(), cells: vec![CatalogueCell::text("min"), CatalogueCell::number(min_v, 5)] },
            CatalogueRow { id: "max".into(), cells: vec![CatalogueCell::text("max"), CatalogueCell::number(max_v, 1)] },
        ],
    }
}

fn bound_table(id: &'static str, title_en: &'static str, title_de: &'static str, part: &'static str, clause: &'static str, unit: Option<&'static str>, bounds: (f64, f64), prec: u8) -> CatalogueTable {
    let (min_v, max_v) = bounds;
    CatalogueTable {
        id,
        title_en,
        title_de,
        clause: ClauseId::new("VDI 3805", part, clause),
        columns: vec![
            CatalogueColumn { id: "bound", label_en: "Bound", label_de: "Schranke", unit: None },
            CatalogueColumn { id: "value", label_en: "Value", label_de: "Wert", unit },
        ],
        rows: vec![
            CatalogueRow { id: "min".into(), cells: vec![CatalogueCell::text("min"), CatalogueCell::number(min_v, prec)] },
            CatalogueRow { id: "max".into(), cells: vec![CatalogueCell::text("max"), CatalogueCell::number(max_v, prec)] },
        ],
    }
}

/// 📋 Function interfaces of corrections 29-0001 to 29-0004 (VDI 3805-29 §5.2.2), the rows the report discloses.
fn pipe_functions_table() -> CatalogueTable {
    CatalogueTable {
        id: "part29-functions",
        title_en: "Part 29 function interfaces",
        title_de: "Funktionsschnittstellen nach Blatt 29",
        clause: ClauseId::new("VDI 3805", "29", "5.2.2 / 2026-04"),
        columns: vec![
            CatalogueColumn { id: "correction", label_en: "Correction", label_de: "Berichtigung", unit: None },
            CatalogueColumn { id: "function", label_en: "Function", label_de: "Funktion", unit: None },
            CatalogueColumn { id: "parameters", label_en: "Ordered REAL parameters", label_de: "Geordnete REAL-Parameter", unit: None },
            CatalogueColumn { id: "return", label_en: "Return type", label_de: "Rückgabetyp", unit: None },
        ],
        rows: PART29_FUNCTIONS.iter().map(|function| CatalogueRow {
            id: function.correction.into(),
            cells: vec![
                CatalogueCell::text(function.correction),
                CatalogueCell::text(function.symbol),
                CatalogueCell::localized(function.parameter_list("input", "output"), function.parameter_list("Eingabe", "Ausgabe")),
                CatalogueCell::text(format!("CHARACTER({})", Part29Function::RETURN_CHARACTERS)),
            ],
        }).collect(),
    }
}

/// 📚️ Normative reference tables shown beside examples.
pub fn catalogue_tables() -> Vec<CatalogueTable> {
    let mut tables = semio_s_plugin_norm_app_surface::spec_trace_section_tables(&spec_trace::TABLE, spec_trace::SECTIONS, Some(crate::field_meta::vdi3805_field_meta));
    tables.extend([
        pipe_functions_table(),
        connection_type_table(),
        pressure_class_table(),
        filter_class_table(),
        airflow_domain_table(),
        bound_table("dn-domain", "DN domain", "DN-Bereich", "1", "6.1", None, SHEET_NUMERIC_BOUNDS_DN, 0),
        bound_table("pressure-drop-domain", "Pressure drop domain", "Druckverlust-Bereich", "16", "4.2", Some("Pa"), SHEET_NUMERIC_BOUNDS_16_PRESSURE_DROP_PA, 0),
    ]);
    tables
}

/// 🏷️ Alias used by the shared catalogue unit-test template.
pub fn reference_tables() -> Vec<CatalogueTable> {
    catalogue_tables()
}

pub fn render(
    examples: Vec<semio_plugin::ExampleSource>,
    locale: semio_ui_locale::Locale,
    controller_id: &'static str,
    windows: &TreeWindows<'_>,
    report: Option<semio_s_plugin_norm_app_surface::CatalogueAssessment<'_>>,
) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    semio_s_plugin_norm_app_surface::render_catalogue(&examples, &reference_tables(), locale, controller_id, windows, report)
}

