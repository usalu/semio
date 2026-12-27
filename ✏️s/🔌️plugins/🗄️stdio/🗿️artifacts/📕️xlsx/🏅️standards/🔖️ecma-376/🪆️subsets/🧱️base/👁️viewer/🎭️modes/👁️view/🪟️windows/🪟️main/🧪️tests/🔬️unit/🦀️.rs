use super::*;
use semio_plugin::Component;

#[test]
fn worksheet_window_retains_only_requested_cells() {
    use calamine::Reader;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, inferences::workbook::{prepare_selected_worksheet, project_worksheet_index}, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}};
    let cells = (1..=10_000).map(|row| XlsxCell { row, col: 0, value: XlsxCellValue::Number(row as f64) }).collect();
    let document = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Large".into(), cells }], ..Default::default() });
    let id = &project_worksheet_index(&document).unwrap()[0].0;
    let prepared = prepare_selected_worksheet(&document, id).unwrap();
    assert_eq!(prepared.extent(), (10_001, 2));
    let cells = prepared.project_window(4_999..5_002, 0..1).unwrap();
    assert_eq!(cells.len(), 3);
    assert_eq!(cells.iter().map(|cell| cell.row).collect::<Vec<_>>(), [5000, 5001, 5002]);
    assert_eq!(cells[0].value, XlsxCellValue::Number(5000.0));
    let bytes = crate::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx(&document).unwrap();
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    let range = reference.worksheet_range("Large").unwrap();
    let expected = (4999..5002).map(|row| range.get((row, 0)).unwrap().to_string()).collect::<Vec<_>>();
    let actual = cells.iter().map(|cell| render_xlsx_cell_value(&cell.value, &prepared.shared_strings, None, Locale::En)).collect::<Vec<_>>();
    assert_eq!(actual, expected);
}

fn descendant<'a>(node: &'a BuiltNode, key: &str) -> Option<&'a BuiltNode> {
    (node.key.as_str() == key).then_some(node).or_else(|| node.children.iter().find_map(|child| descendant(child, key)))
}

#[test]
fn viewer_displays_cached_formula_result_like_calamine() {
    use calamine::Reader;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}};
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧪️tests/🧫️fixtures/🔢️number-format/📊️cell-presentation.json")).unwrap();
    let case = &fixture["cells"][0];
    let document = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Formula { expr: case["input"].as_str().unwrap().into(), cached: Some(Box::new(XlsxCellValue::Number(case["number"].as_f64().unwrap()))) } }] }], ..Default::default() });
    let bytes = crate::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx(&document).unwrap();
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    let expected = reference.worksheet_range("Sheet").unwrap().get((0, 0)).unwrap().to_string();
    assert_eq!(expected, case["en"].as_str().unwrap());
    let node = render(&document, Locale::En, &TreeWindows::unhosted()).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
        let table = descendant(node, "xlsx-viewer-sheet-0-grid").unwrap();
        let Component::TableRow(row) = &table.children[0].component else { panic!("expected grid row") };
        assert_eq!(row.cells[0].as_str(), expected);
    });
}

#[test]
fn viewer_clips_long_values_instead_of_hiding_them() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}};
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let text = "Long value ".repeat(UiText::default().capacity());
    let document = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::InlineString(text) }] }], ..Default::default() });
    let node = render(&document, Locale::En, &TreeWindows::unhosted()).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
        let table = descendant(node, "xlsx-viewer-sheet-0-grid").unwrap();
        let Component::TableRow(row) = &table.children[0].component else { panic!("expected grid row") };
        assert!(row.cells[0].as_str().starts_with("Long value "));
    });
}

#[semio_framework_async_macros::async_test]
async fn definition_declares_a_table_window() {
    let def = definition();
    assert_eq!(def.id, WINDOW_KIND_ID);
    assert_eq!(def.body_key, BODY_KEY);
}

#[semio_framework_async_macros::async_test]
async fn render_projects_used_cells_and_a_vacant_edge_as_a_read_only_grid() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSheet;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxWorkbook;
    let document = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(1.0) }] }],
        ..Default::default()
    });
    let node = render(&document, Locale::En, &TreeWindows::unhosted()).expect("render");
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
        let table = descendant(node, "xlsx-viewer-sheet-0-grid").expect("worksheet grid");
        let Component::Table(props) = &table.component else { panic!("expected windowed table") };
        assert_eq!(props.columns.iter().map(|label| label.0.as_str()).collect::<Vec<_>>(), ["A", "B"]);
        assert_eq!(props.window.map(|window| window.total), Some(2));
        assert_eq!(props.column_window.map(|window| window.total), Some(2));
        let Component::TableRow(row) = &table.children[0].component else { panic!("expected grid row") };
        assert_eq!(row.cells.iter().map(|cell| cell.as_str()).collect::<Vec<_>>(), ["1", ""]);
        assert!(table.children.iter().all(|row| row.bindings.is_empty() && row.children.iter().all(|cell| cell.bindings.is_empty())));
    });
}

#[test]
fn viewer_projects_requested_sparse_grid_windows_against_calamine() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use crate::worksheet_pin::{SHEETS_DOMAIN, WorksheetPin, displayed_index};
    use semio_os_kernel::{DomainSelection, InteractionState};
    use semio_plugin::app::{InteractionHoverState, InteractionView, PeerPresenceRoot};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSheet;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxWorkbook;
    use crate::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    use calamine::Reader;
    use semio_plugin::{TreeWindowRequest, ViewModel, TREE_WINDOW_PATH_SEPARATOR};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧪️tests/🧫️fixtures/🪟️viewer-cell-window/🔣️.json")).unwrap();
    let sheets = fixture["sheets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|sheet| XlsxSheet {
            name: sheet["name"].as_str().unwrap().into(),
            cells: sheet["values"].as_array().unwrap().iter().enumerate().map(|(row, value)| XlsxCell { row: row as u32 + 1, col: 0, value: XlsxCellValue::InlineString(value.as_str().unwrap().into()) }).collect(),
        })
        .collect();
    let document = build_minimal_xlsx(XlsxWorkbook { sheets, ..Default::default() });
    let bytes = encode_xlsx(&document).unwrap();
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    let sheet_index = fixture["sheetIndex"].as_u64().unwrap() as usize;
    let sheet_name = fixture["sheets"][sheet_index]["name"].as_str().unwrap();
    let range = reference.worksheet_range(sheet_name).unwrap();
    let start = range.start().unwrap_or_default();
    let mut oracle = std::collections::BTreeMap::new();
    for (row, column, value) in range.used_cells() {
        oracle.insert((start.0 + row as u32 + 1, start.1 + column as u32), value.to_string());
    }
    let row_offset = fixture["rowOffset"].as_u64().unwrap() as usize;
    let row_count = fixture["rows"].as_u64().unwrap() as usize;
    let column_offset = fixture["columnOffset"].as_u64().unwrap() as usize;
    let column_count = fixture["columns"].as_u64().unwrap() as usize;
    let reference_window = (row_offset..row_offset + row_count).map(|row| (column_offset..column_offset + column_count).map(|column| oracle.get(&(row as u32 + 1, column as u32)).cloned().unwrap_or_default()).collect::<Vec<_>>()).collect::<Vec<_>>();
    assert_eq!(serde_json::to_value(&reference_window).unwrap(), fixture["expectedCells"]);

    let index = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(&document).unwrap();
    let navigator_index = fixture["navigatorSheetIndex"].as_u64().unwrap() as usize;
    let navigator = &index[navigator_index].0;
    let mut state = InteractionState::default();
    state.selection.insert(SHEETS_DOMAIN.into(), DomainSelection { anchor_id: Some(navigator.clone()), granularity: "worksheet".into(), ids: vec![navigator.clone()] });
    let hover = InteractionHoverState::default();
    let peers = PeerPresenceRoot::EMPTY;
    let references = std::collections::BTreeMap::new();
    let interaction = InteractionView::new(&state, &hover, &peers, &references);
    let pin = WorksheetPin { relationship_id: Some(index[sheet_index].0.clone()) };
    let displayed = displayed_index(&index, Some(&pin), &interaction);
    assert_eq!(displayed, Some(sheet_index));
    assert_eq!(displayed_index(&index, None, &interaction), Some(navigator_index));

    for (locale, language) in [(Locale::En, "en"), (Locale::De, "de")] {
        let table_id = format!("xlsx-viewer-sheet-{sheet_index}-grid");
        let table_path = table_id.clone();
        let column_path = semio_plugin::app::table_column_window_key(&table_id);
        let view = ViewModel {
            locale,
            tree_windows: vec![
                TreeWindowRequest { body_key: BODY_KEY.into(), node_key: table_path, open: Some(true), offset: row_offset as u32, rows: row_count as u32 },
                TreeWindowRequest { body_key: BODY_KEY.into(), node_key: column_path, open: Some(true), offset: column_offset as u32, rows: column_count as u32 },
            ],
            ..ViewModel::new(locale, semio_ui_locale::Terminology::Native)
        };
        let node = render_indexed(&document, locale, &TreeWindows::for_body(&view, BODY_KEY), &index, displayed).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
            let table = descendant(node, &table_id).expect("requested worksheet table");
            let Component::Table(props) = &table.component else { panic!("expected windowed table") };
            assert_eq!(props.window.map(|window| (window.total, window.offset)), Some((4, row_offset as u32)));
            assert_eq!(props.column_window.map(|window| (window.total, window.offset)), Some((2, column_offset as u32)));
            assert_eq!(table.children.len(), row_count);
            assert_eq!(props.columns.len(), column_count);
            assert_eq!(props.row_label.as_ref().unwrap().0.as_str(), fixture["labels"][language]["row"].as_str().unwrap());
            assert_eq!(props.column_label.as_ref().unwrap().0.as_str(), fixture["labels"][language]["column"].as_str().unwrap());
            let keys: Vec<String> = serde_json::from_value(fixture["expectedKeys"].clone()).unwrap();
            assert_eq!(table.children.iter().map(|row| row.key.as_str()).collect::<Vec<_>>(), keys.iter().map(String::as_str).collect::<Vec<_>>());
            for (row, expected) in table.children.iter().zip(&reference_window) {
                let Component::TableRow(props) = &row.component else { panic!("expected grid row") };
                assert_eq!(props.cells.iter().map(|cell| cell.as_str()).collect::<Vec<_>>(), expected.iter().map(String::as_str).collect::<Vec<_>>());
                assert!(row.bindings.is_empty() && row.children.iter().all(|cell| cell.bindings.is_empty()));
            }
        });
    }
}
