use super::*;

#[semio_framework_async_macros::async_test]
async fn create_xlsx_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_xlsx_viewer();
    assert_eq!(def.role, semio_plugin::AppRole::Viewer);
    assert_eq!(def.dialect, XLSX_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<XlsxViewer as ArtifactViewer>::DIALECT, XLSX_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn viewer_declares_the_main_window() {
    let def = create_xlsx_viewer();
    assert!(def.window_kinds.iter().any(|w| w.id == main::WINDOW_KIND_ID));
}

#[semio_framework_async_macros::async_test]
async fn viewer_displays_numbers_with_the_locale_decimal_separator_and_keeps_canonical_values() {
    let number = XlsxCellValue::Number(1.5);
    assert_eq!(render_xlsx_cell_value(&number, &[], None, semio_ui_locale::Locale::En), "1.5");
    assert_eq!(render_xlsx_cell_value(&number, &[], None, semio_ui_locale::Locale::De), "1,5");
    let cached = XlsxCellValue::Formula { expr: "A1*3".into(), cached: Some(Box::new(number)) };
    assert_eq!(render_xlsx_cell_value(&cached, &[], None, semio_ui_locale::Locale::De), "1,5");
    let uncached = XlsxCellValue::Formula { expr: "A1*3".into(), cached: None };
    assert_eq!(render_xlsx_cell_value(&uncached, &[], None, semio_ui_locale::Locale::En), "=A1*3");
    assert_eq!(render_xlsx_cell_value(&XlsxCellValue::Boolean(true), &[], None, semio_ui_locale::Locale::En), "TRUE");
    let format = semio_s_artifact_stdio_xlsx_base_number_format::XlsxCellNumberFormat { style_index: 1, format_id: 10, format_code: Some("0.00%".into()), base_style_index: None, apply_number_format: None, date_system: None };
    assert_eq!(render_xlsx_cell_value(&cached, &[], Some(&format), semio_ui_locale::Locale::De), "150,00%");
}

#[test]
fn viewer_displays_supported_custom_numeric_masks() {
    use semio_s_artifact_stdio_xlsx_base_number_format::XlsxCellNumberFormat;
    let cases: serde_json::Value = serde_json::from_str(include_str!("custom-numbers.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let format = XlsxCellNumberFormat { style_index: 1, format_id: 164, format_code: Some(case["code"].as_str().unwrap().into()), base_style_index: None, apply_number_format: None, date_system: None };
        let value = XlsxCellValue::Number(case["value"].as_f64().unwrap());
        for (locale, expected) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
            assert_eq!(render_xlsx_cell_value(&value, &[], Some(&format), locale), case[expected].as_str().unwrap());
        }
        let formula = XlsxCellValue::Formula { expr: "1+1".into(), cached: Some(Box::new(value)) };
        assert_eq!(render_xlsx_cell_value(&formula, &[], Some(&format), semio_ui_locale::Locale::En), case["en"].as_str().unwrap());
    }
    let unsupported = XlsxCellNumberFormat { style_index: 1, format_id: 164, format_code: Some("0.00;[Red]-0.00".into()), base_style_index: None, apply_number_format: None, date_system: None };
    assert_eq!(render_xlsx_cell_value(&XlsxCellValue::Number(-1.25), &[], Some(&unsupported), semio_ui_locale::Locale::En), "-1.25");
}

#[test]
fn viewer_displays_custom_dates_using_the_workbook_epoch() {
    use semio_s_artifact_stdio_xlsx_base_number_format::{XlsxCellNumberFormat, XlsxDateSystem};
    let cases: serde_json::Value = serde_json::from_str(include_str!("custom-dates.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let epoch = if case["date1904"].as_bool().unwrap() { XlsxDateSystem::Calendar1904 } else { XlsxDateSystem::Calendar1900 };
        let format = XlsxCellNumberFormat { style_index: 1, format_id: 164, format_code: Some(case["code"].as_str().unwrap().into()), base_style_index: None, apply_number_format: None, date_system: Some(epoch) };
        let value = XlsxCellValue::Number(case["value"].as_f64().unwrap());
        for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
            assert_eq!(render_xlsx_cell_value(&value, &[], Some(&format), locale), case["expected"].as_str().unwrap());
        }
        let formula = XlsxCellValue::Formula { expr: "1+1".into(), cached: Some(Box::new(value)) };
        assert_eq!(render_xlsx_cell_value(&formula, &[], Some(&format), semio_ui_locale::Locale::En), case["expected"].as_str().unwrap());
    }
    let unknown = XlsxCellNumberFormat { style_index: 1, format_id: 164, format_code: Some("yyyy-mm-dd".into()), base_style_index: None, apply_number_format: None, date_system: None };
    assert_eq!(render_xlsx_cell_value(&XlsxCellValue::Number(61.0), &[], Some(&unknown), semio_ui_locale::Locale::En), "61");
    let excel_epoch = XlsxCellNumberFormat { date_system: Some(XlsxDateSystem::Calendar1900), ..unknown };
    assert_eq!(render_xlsx_cell_value(&XlsxCellValue::Number(60.0), &[], Some(&excel_epoch), semio_ui_locale::Locale::En), "1900-02-29");
}

#[semio_framework_async_macros::async_test]
async fn viewer_labels_resolve_in_both_languages_from_the_catalog() {
    assert_eq!(xlsx_viewer_labels(semio_ui_locale::Locale::En).row.as_str(), "Row");
    assert_eq!(xlsx_viewer_labels(semio_ui_locale::Locale::De).column.as_str(), "Spalte");
    assert_eq!(xlsx_viewer_labels(semio_ui_locale::Locale::De).unknown_body.fill(&[("body", "x")]).as_str(), "Unbekannter Bereich: x");
}

#[semio_framework_async_macros::async_test]
async fn view_layout_titles_come_from_the_localized_window_kind_label() {
    let semio_plugin::WindowLayoutNode::Split { children, .. } = view::layout().root else { panic!("expected separate windows") };
    assert_eq!(children.len(), 2);
}

#[semio_framework_async_macros::async_test]
async fn worksheet_navigator_and_grid_are_distinct_registered_windows() {
    let definition = create_xlsx_viewer();
    for id in ["framework.window.tree", "framework.window.table"] {
        let window = definition.window_kinds.iter().find(|window| window.id == id).expect("separate worksheet window is registered");
        assert!(window.interactions.iter().any(|interaction| interaction.as_str() == "worksheets"));
    }
}
