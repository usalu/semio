use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::prepare_selected_worksheet;
use super::*;
use semio_plugin::Component;

#[test]
fn viewer_hides_nonvisible_worksheets_and_uses_physical_active_tab() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index;
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../../📌️worksheet-pin/🧪️tests/🧫️fixtures/active-tab.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    for locale in [Locale::En, Locale::De] {
        let navigator = crate::worksheet_pin::windows::render_viewer_navigator(&document, &TreeWindows::unhosted(), VIEWER_CONTROLLER_ID, "Sheets").unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(navigator), |node| {
            assert!(descendant(node, "rId1").is_some());
            assert!(descendant(node, "rId2").is_some());
            assert!(descendant(node, "rId3").is_none());
        });
        let grid = render_indexed(&document, locale, &TreeWindows::unhosted(), &index, Some(2)).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(grid), |node| {
            assert!(descendant(node, &crate::worksheet_pin::windows::viewer_grid_key("rId2")).is_some());
            assert!(descendant(node, &crate::worksheet_pin::windows::viewer_grid_key("rId3")).is_none());
        });
    }
}

#[test]
fn viewer_seeds_scroll_from_the_selected_worksheet_pane() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, inferences::workbook::project_worksheet_index, snapshot::{XlsxSheet, XlsxWorkbook}};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧬️schema/💡️inferences/📘️workbook/bands-fixture.json")).unwrap();
    let mut document = build_minimal_xlsx(XlsxWorkbook { sheets: ["First", "Second"].into_iter().map(|name| XlsxSheet { name: name.into(), cells: vec![] }).collect(), ..Default::default() });
    for (part, key) in [("xl/worksheets/sheet1.xml", "worksheetXml"), ("xl/worksheets/sheet2.xml", "scrolledWorksheetXml")] {
        document.xml_part_mut(part).unwrap().document = xml_document_from_text(fixture[key].as_str().unwrap()).unwrap();
    }
    let index = project_worksheet_index(&document).unwrap();
    let key = crate::worksheet_pin::windows::viewer_grid_key(&index[1].0);
    let node = render_indexed(&document, Locale::En, &TreeWindows::unhosted(), &index, Some(1)).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
        let table = descendant(node, &key).unwrap();
        let Component::Table(props) = &table.component else { panic!("table") };
        assert_eq!((props.window.unwrap().offset, props.column_window.unwrap().offset), (30, 30));
        assert_eq!(props.columns[0].0.as_str(), "A");
        assert_eq!(props.columns[1].0.as_str(), "AE");
        assert_eq!(table.children[1].key.as_str(), format!("{key}-row-31"));
        let Component::TableRow(row) = &table.children[1].component else { panic!("row") };
        assert_eq!(row.cells[1].as_str(), "5");
        assert!(table.children[1].bindings.is_empty());
    });
}

#[test]
fn viewer_emits_read_only_frozen_bands_at_absolute_coordinates() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use semio_plugin::{TreeWindowRequest, ViewModel};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, inferences::workbook::project_worksheet_index, snapshot::{XlsxSheet, XlsxWorkbook}};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧬️schema/💡️inferences/📘️workbook/bands-fixture.json")).unwrap();
    let mut document = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![] }], ..Default::default() });
    document.xml_part_mut("xl/worksheets/sheet1.xml").unwrap().document = xml_document_from_text(fixture["worksheetXml"].as_str().unwrap()).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let key = crate::worksheet_pin::windows::viewer_grid_key(&index[0].0);
    let view = ViewModel {
        tree_windows: vec![
            TreeWindowRequest { body_key: BODY_KEY.into(), node_key: key.clone(), open: Some(true), offset: 30, rows: 3 },
            TreeWindowRequest { body_key: BODY_KEY.into(), node_key: semio_plugin::app::table_column_window_key(&key), open: Some(true), offset: 30, rows: 3 },
        ], ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native)
    };
    let node = render_indexed(&document, Locale::En, &TreeWindows::for_body(&view, BODY_KEY), &index, Some(0)).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
        let table = descendant(node, &key).unwrap();
        let Component::Table(props) = &table.component else { panic!("table") };
        assert_eq!((props.frozen_rows, props.frozen_columns), (Some(1), Some(1)));
        assert_eq!(props.columns.iter().map(|label| label.0.as_str()).collect::<Vec<_>>(), ["A", "AE", "AF"]);
        let expected_keys = [format!("{key}-row-1"), format!("{key}-row-31"), format!("{key}-row-32")];
        assert_eq!(table.children.iter().map(|row| row.key.as_str()).collect::<Vec<_>>(), expected_keys.iter().map(String::as_str).collect::<Vec<_>>());
        for (row, cells) in table.children.iter().zip(fixture["cells"].as_array().unwrap().chunks(3)) {
            let Component::TableRow(props) = &row.component else { panic!("row") };
            let expected: Vec<_> = cells.iter().map(|cell| cell[2].as_i64().unwrap().to_string()).collect();
            assert_eq!(props.cells.iter().map(|cell| cell.as_str()).collect::<Vec<_>>(), expected.iter().map(String::as_str).collect::<Vec<_>>());
            assert!(row.bindings.is_empty());
            assert_eq!(row.children.iter().map(|cell| cell.key.as_str()).collect::<Vec<_>>(), ["cell-0", "cell-30", "cell-31"]);
            assert!(row.children.iter().all(|cell| cell.bindings.is_empty()));
        }
    });
    document.xml_part_mut("xl/worksheets/sheet1.xml").unwrap().document = xml_document_from_text(fixture["sparseWorksheetXml"].as_str().unwrap()).unwrap();
    let node = render_indexed(&document, Locale::En, &TreeWindows::unhosted(), &index, Some(0)).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
        let table = descendant(node, &key).unwrap();
        let Component::Table(props) = &table.component else { panic!("table") };
        assert_eq!((props.frozen_rows, props.frozen_columns), (Some(8), Some(8)));
        assert_eq!((props.window.unwrap().total, props.column_window.unwrap().total), (9, 9));
    });
}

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
fn viewer_preserves_single_cached_series_name() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/chart-single-series.json")).unwrap();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/chart-single-series.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let chart = chart_cache::chart(&document, &sheet).unwrap();
    assert_eq!(chart.titles, vec![Some(fixture["name"].as_str().unwrap().into())]);
    assert!(!chart_cache::svg(&chart, Locale::En).contains(fixture["name"].as_str().unwrap()));
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        assert_eq!(chart_cache::caption(&chart, locale, true), fixture["captions"][key].as_str().unwrap());
    }
}

#[test]
fn viewer_preserves_authored_chart_titles() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/chart-title.json")).unwrap();
    for (bytes, available) in [
        (include_bytes!("../../../../../../🧪️tests/🧫️fixtures/chart-title.xlsx").as_slice(), true),
        (include_bytes!("../../../../../../🧪️tests/🧫️fixtures/chart-title-cached.xlsx").as_slice(), true),
        (include_bytes!("../../../../../../🧪️tests/🧫️fixtures/chart-title-uncached.xlsx").as_slice(), false),
    ] {
        let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes).unwrap();
        let index = project_worksheet_index(&document).unwrap();
        let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
        let chart = chart_cache::chart(&document, &sheet).unwrap();
        if available { assert_eq!(chart.title, chart_cache::ChartTitle::Text(fixture["title"]["text"].as_str().unwrap().into())); }
        else { assert_eq!(chart.title, chart_cache::ChartTitle::Unavailable); }
        assert!(!chart_cache::svg(&chart, Locale::En).contains(fixture["title"]["text"].as_str().unwrap()));
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let captions = if available { &fixture["captions"] } else { &fixture["unavailableCaptions"] };
            assert_eq!(chart_cache::caption(&chart, locale, true), captions[key].as_str().unwrap());
        }
    }
}

#[test]
fn viewer_uses_default_clustered_gap_for_single_series() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/chart-gap-width.json")).unwrap();
    let ratio = fixture["singleRatio"].as_f64().unwrap();
    let make = |kind| chart_cache::Chart { row: 1, column: 0, title: chart_cache::ChartTitle::Absent, kind, values: vec![-2.0, 4.0, 1.0], x_values: None, additional_x_values: Vec::new(), additional_series: Vec::new(), categories: None, titles: Vec::new(), line_markers: Vec::new(), reversed_value_axis: false, value_axis_bounds: None, scatter_lines: false, scatter_markers: false };
    assert!(chart_cache::svg(&make(chart_cache::ChartKind::Columns), Locale::En).contains(&format!("width=\"{:.3}\"", 280.0 / 3.0 * ratio)));
    assert!(chart_cache::svg(&make(chart_cache::ChartKind::Bars), Locale::En).contains(&format!("height=\"{:.3}\"", 120.0 / 3.0 * ratio)));
}

#[test]
fn viewer_renders_a_cached_column_chart_with_accessible_values() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/chart.json")).unwrap();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/chart.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let chart = chart_cache::chart(&document, &sheet).unwrap();
    assert_eq!((chart.row, chart.column), (fixture["chart"]["row"].as_u64().unwrap() as u32, fixture["chart"]["column"].as_u64().unwrap() as u32));
    assert_eq!(chart.values, fixture["chart"]["values"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect::<Vec<_>>());
    let svg = chart_cache::svg(&chart, Locale::En);
    assert_eq!(svg.matches("<rect").count(), chart.values.len() + 1);
    assert!(svg.contains("y=\"100.000\" width=\"37.333\" height=\"40.000\""));
    assert!(svg.contains("y=\"20.000\" width=\"37.333\" height=\"120.000\""));
    assert!(svg.contains("y=\"40.000\" width=\"37.333\" height=\"100.000\""));
    assert!(!svg.contains("Sales"));
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let expected = fixture[key].as_str().unwrap();
        assert_eq!(chart_cache::caption(&chart, locale, true), expected);
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, expected)));
    }
    let zero = chart_cache::Chart { row: 1, column: 0, title: chart_cache::ChartTitle::Absent, kind: chart_cache::ChartKind::Columns, values: vec![0.0, -4.0, 5.0], x_values: None, additional_x_values: Vec::new(), additional_series: Vec::new(), categories: None, titles: Vec::new(), line_markers: Vec::new(), reversed_value_axis: false, value_axis_bounds: None, scatter_lines: false, scatter_markers: false };
    let svg = chart_cache::svg(&zero, Locale::En);
    assert!(!svg.contains("NaN") && !svg.contains("inf"));
    assert!(svg.contains("M20 86.667H300"));
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let mut large = document.clone();
    large.xml_part_mut("xl/worksheets/sheet1.xml").unwrap().document = xml_document_from_text(r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheetData><row r="1"><c r="A1"><v>1</v></c></row><row r="10000"><c r="A10000"><v>2</v></c></row></sheetData><drawing r:id="rId1"/></worksheet>"#).unwrap();
    let view = semio_plugin::ViewModel {
        tree_windows: vec![semio_plugin::TreeWindowRequest { body_key: BODY_KEY.into(), node_key: format!("xlsx-viewer-sheet-body{}xlsx-viewer-sheet-rId1-grid", semio_plugin::TREE_WINDOW_PATH_SEPARATOR), open: Some(true), offset: 0, rows: 128 }],
        ..semio_plugin::ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native)
    };
    let node = render(&large, Locale::En, &TreeWindows::for_body(&view, BODY_KEY)).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
        assert!(image_with_alt(node, fixture["en"].as_str().unwrap()));
        assert!(!descendant(node, "xlsx-viewer-sheet-rId1-grid").unwrap().children.is_empty());
    });
    for (count, points) in [("17", ""), ("2", r#"<pt idx="0"><v>1</v></pt>"#), ("1", r#"<pt idx="0"><v>NaN</v></pt>"#), ("1", r#"<pt idx="0"><v>1</v></pt><pt idx="0"><v>2</v></pt>"#)] {
        let mut malformed = document.clone();
        let xml = format!(r#"<chartSpace xmlns="http://schemas.openxmlformats.org/drawingml/2006/chart"><chart><plotArea><barChart><barDir val="col"/><grouping val="clustered"/><ser><val><numRef><numCache><ptCount val="{count}"/>{points}</numCache></numRef></val></ser></barChart></plotArea></chart></chartSpace>"#);
        malformed.xml_part_mut("xl/charts/chart1.xml").unwrap().document = xml_document_from_text(&xml).unwrap();
        let sheet = prepare_selected_worksheet(&malformed, &index[0].0).unwrap();
        assert!(chart_cache::chart(&malformed, &sheet).is_none());
    }
    let mut external = document.clone();
    let path = "xl/drawings/drawing1.xml";
    let mut relations = external.opc.relationships_for(path).to_vec();
    relations.iter_mut().find(|relation| relation.rel_type.ends_with("/chart")).unwrap().target_mode = semio_s_artifact_stdio_zip::opc::OpcTargetMode::External;
    external.opc.relationships.replace_owner(path.into(), relations);
    let sheet = prepare_selected_worksheet(&external, &index[0].0).unwrap();
    assert!(chart_cache::chart(&external, &sheet).is_none());
}

#[test]
fn viewer_reports_embedded_picture_anchor_accessibly() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    fn contains_text(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Text(text) if text.value.0.as_str() == expected) || node.children.iter().any(|child| contains_text(child, expected))
    }
    fn contains_image(node: &BuiltNode, source: &str, alt: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.src.as_str() == source && image.alt.as_ref().is_some_and(|label| label.0.as_str() == alt)) || node.children.iter().any(|child| contains_image(child, source, alt))
    }
    fn image_node(node: &BuiltNode) -> Option<&BuiltNode> {
        if matches!(node.component, Component::Image(_)) { Some(node) } else { node.children.iter().find_map(image_node) }
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/picture.json")).unwrap();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/picture.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    assert_eq!(sheet.name, fixture["sheet"].as_str().unwrap());
    let pictures = picture_metadata::pictures(&document, &sheet);
    let expected = &fixture["pictures"][0];
    assert_eq!(pictures.len(), 1);
    assert_eq!((pictures[0].row, pictures[0].column, pictures[0].name.as_str(), pictures[0].width_emu, pictures[0].height_emu), (Some(expected["row"].as_u64().unwrap() as u32), Some(expected["column"].as_u64().unwrap() as u32), expected["name"].as_str().unwrap(), expected["widthEmu"].as_u64(), expected["heightEmu"].as_u64()));
    let source = format!("data:image/png;base64,{}", fixture["pngBase64"].as_str().unwrap());
    for (locale, key) in [(Locale::En, "enPreview"), (Locale::De, "dePreview")] {
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
            let label = fixture[key].as_str().unwrap();
            assert!(contains_text(node, label));
            assert!(contains_image(node, &source, label));
        });
    }
    let view = semio_plugin::ViewModel {
        tree_windows: vec![semio_plugin::TreeWindowRequest { body_key: BODY_KEY.into(), node_key: format!("xlsx-viewer-sheet-body{}xlsx-viewer-sheet-rId1-grid", semio_plugin::TREE_WINDOW_PATH_SEPARATOR), open: Some(true), offset: 1, rows: 1 }],
        ..semio_plugin::ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native)
    };
    let node = render(&document, Locale::En, &TreeWindows::for_body(&view, BODY_KEY)).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
        let table = descendant(node, "xlsx-viewer-sheet-rId1-grid").unwrap();
        let Component::Table(props) = &table.component else { panic!("expected grid") };
        assert_eq!(props.window.map(|window| window.offset), Some(1));
    });
    let path = sheet.source().0.to_owned();
    let mut external = document.clone();
    let mut relations = external.opc.relationships_for(&path).to_vec();
    relations.iter_mut().find(|relation| relation.rel_type.ends_with("/drawing")).unwrap().target_mode = semio_s_artifact_stdio_zip::opc::OpcTargetMode::External;
    external.opc.relationships.replace_owner(path, relations);
    let sheet = prepare_selected_worksheet(&external, &index[0].0).unwrap();
    assert!(picture_metadata::pictures(&external, &sheet).is_empty());
    let mut external_image = document.clone();
    let path = "xl/drawings/drawing1.xml";
    let mut relations = external_image.opc.relationships_for(path).to_vec();
    relations.iter_mut().find(|relation| relation.rel_type.ends_with("/image")).unwrap().target_mode = semio_s_artifact_stdio_zip::opc::OpcTargetMode::External;
    external_image.opc.relationships.replace_owner(path.into(), relations);
    let sheet = prepare_selected_worksheet(&external_image, &index[0].0).unwrap();
    let pictures = picture_metadata::pictures(&external_image, &sheet);
    assert_eq!(pictures.len(), 1);
    assert!(picture_metadata::raster_source(&external_image, &pictures[0]).is_none());
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let caption = fixture[key].as_str().unwrap();
        let node = render(&external_image, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
            assert!(contains_text(node, caption));
            assert!(!contains_image(node, &source, caption));
            assert!(descendant(node, "xlsx-picture-image-0").is_none());
        });
    }
    let mut missing_image = document.clone();
    let mut relations = missing_image.opc.relationships_for(path).to_vec();
    relations.retain(|relation| !relation.rel_type.ends_with("/image"));
    missing_image.opc.relationships.replace_owner(path.into(), relations);
    let sheet = prepare_selected_worksheet(&missing_image, &index[0].0).unwrap();
    let pictures = picture_metadata::pictures(&missing_image, &sheet);
    assert_eq!(pictures.len(), 1);
    assert!(picture_metadata::raster_source(&missing_image, &pictures[0]).is_none());
    let mut unsupported = document.clone();
    unsupported.opc.parts.iter_mut().find(|part| part.path == "xl/media/image1.png").unwrap().content_type = "image/svg+xml".into();
    let sheet = prepare_selected_worksheet(&unsupported, &index[0].0).unwrap();
    let pictures = picture_metadata::pictures(&unsupported, &sheet);
    assert_eq!(pictures.len(), 1);
    assert!(picture_metadata::raster_source(&unsupported, &pictures[0]).is_none());
    let node = render(&unsupported, Locale::En, &TreeWindows::unhosted()).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(contains_text(node, fixture["en"].as_str().unwrap())));
    let mut oversized = document.clone();
    oversized.opc.parts.iter_mut().find(|part| part.path == "xl/media/image1.png").unwrap().bytes.resize(65_537, 0);
    let sheet = prepare_selected_worksheet(&oversized, &index[0].0).unwrap();
    let pictures = picture_metadata::pictures(&oversized, &sheet);
    assert!(picture_metadata::raster_source(&oversized, &pictures[0]).is_none());
    let mut invalid = document.clone();
    invalid.opc.parts.iter_mut().find(|part| part.path == "xl/media/image1.png").unwrap().bytes[16..20].fill(0);
    let sheet = prepare_selected_worksheet(&invalid, &index[0].0).unwrap();
    let pictures = picture_metadata::pictures(&invalid, &sheet);
    assert!(picture_metadata::raster_source(&invalid, &pictures[0]).is_none());
    let mut truncated = document.clone();
    truncated.opc.parts.iter_mut().find(|part| part.path == "xl/media/image1.png").unwrap().bytes.truncate(33);
    let node = render(&truncated, Locale::En, &TreeWindows::unhosted()).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
        assert!(contains_text(node, fixture["en"].as_str().unwrap()));
        assert!(descendant(node, "xlsx-picture-image-0").is_none());
    });
    let text_fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/picture-png-envelope.json")).unwrap();
    let text = &text_fixture["pagedText"];
    let key = text["key"].as_str().unwrap().as_bytes();
    let repeated = text["length"].as_u64().unwrap() as usize;
    let length = (key.len() + 1 + repeated) as u32;
    let mut chunk = Vec::from(length.to_be_bytes());
    chunk.extend_from_slice(b"tEXt");
    chunk.extend_from_slice(key);
    chunk.push(0);
    chunk.resize(chunk.len() + repeated, text["byte"].as_u64().unwrap() as u8);
    chunk.extend_from_slice(&(text["crc32"].as_u64().unwrap() as u32).to_be_bytes());
    let mut paged = document.clone();
    let bytes = &mut paged.opc.parts.iter_mut().find(|part| part.path == "xl/media/image1.png").unwrap().bytes;
    let end = bytes.len() - 12;
    drop(bytes.splice(end..end, chunk));
    let sheet = prepare_selected_worksheet(&paged, &index[0].0).unwrap();
    let pictures = picture_metadata::pictures(&paged, &sheet);
    let source_len = picture_metadata::raster_source(&paged, &pictures[0]).unwrap().len();
    let node = render(&paged, Locale::En, &TreeWindows::unhosted()).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
        let image = image_node(node).expect("paged picture");
        let Component::Image(image) = &image.component else { unreachable!() };
        assert_eq!(image.source_body_bytes, Some(source_len as u32));
    });
}

#[test]
fn viewer_style_lookup_matches_openpyxl_and_revision_lookup() {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxVisibleCellCollector;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧪️tests/🧫️fixtures/🔢️number-format/🔣️.json")).unwrap();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../../🧪️tests/🧫️fixtures/🔢️number-format/openpyxl.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let worksheet = semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::xlsx_worksheet_address(&document, &sheet.name).unwrap();
    let authoritative = XlsxVisibleCellCollector::new(&document, &worksheet, &sheet).unwrap();
    let columns = inherited_style::columns(sheet.source().1, 0..1);
    let mut found = false;
    sheet.visit_window(0..1, 0..1, |_, path| {
        let style = inherited_style::cell(sheet.source().1, path, 0, &columns).unwrap();
        assert_eq!(style, fixture["styleIndex"].as_u64().unwrap() as usize);
        assert_eq!(Ok(style), authoritative.cell(path).unwrap().style_index);
        found = true;
    }).unwrap();
    assert!(found);
}

#[test]
fn viewer_grid_displays_custom_dates_from_the_workbook_epoch() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🔬️unit/custom-dates.json")).unwrap();
    for case in cases.as_array().unwrap().iter().take(2) {
        let mut document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../../🧪️tests/🧫️fixtures/🔢️number-format/openpyxl.xlsx")).unwrap();
        let workbook = document.workbook_part_path().unwrap();
        let epoch = if case["date1904"].as_bool().unwrap() { "1" } else { "0" };
        document.xml_part_mut(&workbook).unwrap().document = xml_document_from_text(&format!(r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><workbookPr date1904="{epoch}"/><sheets><sheet name="Sheet" sheetId="1" r:id="rId1"/></sheets></workbook>"#)).unwrap();
        document.xml_part_mut("xl/styles.xml").unwrap().document = xml_document_from_text(r#"<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><numFmts count="1"><numFmt numFmtId="164" formatCode="yyyy-mm-dd"/></numFmts><cellXfs count="2"><xf numFmtId="0"/><xf numFmtId="164"/></cellXfs></styleSheet>"#).unwrap();
        document.xml_part_mut("xl/worksheets/sheet1.xml").unwrap().document = xml_document_from_text(&format!(r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1" s="1"><v>{}</v></c></row></sheetData></worksheet>"#, case["value"])).unwrap();
        let node = render(&document, Locale::En, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
            let table = descendant(node, "xlsx-viewer-sheet-rId1-grid").unwrap();
            let Component::TableRow(row) = &table.children[0].component else { panic!("expected grid row") };
            assert_eq!(row.cells[0].as_str(), case["expected"].as_str().unwrap());
        });
    }
}

#[test]
fn viewer_grid_inherits_row_and_column_number_formats() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🔬️unit/inherited-numbers.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let mut document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../../🧪️tests/🧫️fixtures/🔢️number-format/openpyxl.xlsx")).unwrap();
        document.xml_part_mut("xl/styles.xml").unwrap().document = xml_document_from_text(r#"<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><numFmts count="1"><numFmt numFmtId="164" formatCode="0.00"/></numFmts><cellXfs count="2"><xf numFmtId="0"/><xf numFmtId="164"/></cellXfs></styleSheet>"#).unwrap();
        let cols = if case["columnStyle"] == true { r#"<cols><col min="1" max="1" style="1"/></cols>"# } else { "" };
        let row = if case["rowStyle"] == true { format!(r#" s="{}" customFormat="{}""#, case["rowIndex"].as_u64().unwrap_or(1), if case["rowCustom"] == false { 0 } else { 1 }) } else { String::new() };
        let cell = case["explicitStyle"].as_u64().map(|style| format!(r#" s="{style}""#)).unwrap_or_default();
        document.xml_part_mut("xl/worksheets/sheet1.xml").unwrap().document = xml_document_from_text(&format!(r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">{cols}<sheetData><row r="1"{row}><c r="A1"{cell}><v>{}</v></c></row></sheetData></worksheet>"#, case["value"])).unwrap();
        for locale in [Locale::En, Locale::De] {
            let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
            semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
                let table = descendant(node, "xlsx-viewer-sheet-rId1-grid").unwrap();
                let Component::TableRow(row) = &table.children[0].component else { panic!("expected grid row") };
                let expected = case["expected"].as_str().unwrap();
                let expected = if locale == Locale::De { expected.replace('.', ",") } else { expected.into() };
                assert_eq!(row.cells[0].as_str(), expected);
            });
        }
    }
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
        let table = descendant(node, "xlsx-viewer-sheet-rId1-grid").unwrap();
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
        let table = descendant(node, "xlsx-viewer-sheet-rId1-grid").unwrap();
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
        let table = descendant(node, "xlsx-viewer-sheet-rId1-grid").expect("worksheet grid");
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
    let displayed = displayed_index(&document, &index, Some(&pin), &interaction);
    assert_eq!(displayed, Some(sheet_index));
    assert_eq!(displayed_index(&document, &index, None, &interaction), Some(navigator_index));

    for (locale, language) in [(Locale::En, "en"), (Locale::De, "de")] {
        let table_id = crate::worksheet_pin::windows::viewer_grid_key(&index[sheet_index].0);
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

#[test]
fn viewer_projects_a_cached_line_with_localized_description() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    fn chart_xml(grouping: &str, values: &[f64]) -> String {
        let count = values.len();
        let points = values.iter().enumerate().map(|(index, value)| format!(r#"<pt idx="{index}"><v>{value}</v></pt>"#)).collect::<String>();
        format!(r#"<chartSpace xmlns="http://schemas.openxmlformats.org/drawingml/2006/chart"><chart><plotArea><lineChart><grouping val="{grouping}"/><ser><marker><symbol val="circle"/></marker><val><numRef><numCache><ptCount val="{count}"/>{points}</numCache></numRef></val></ser></lineChart></plotArea></chart></chartSpace>"#)
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/line-chart.json")).unwrap();
    let mut document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/chart.xlsx")).unwrap();
    let values = fixture["chart"]["values"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect::<Vec<_>>();
    let grouping = fixture["chart"]["grouping"].as_str().unwrap();
    let drawing = "xl/drawings/drawing1.xml";
    let col = fixture["anchor"]["column"].as_u64().unwrap();
    let row = fixture["anchor"]["row"].as_u64().unwrap();
    let relation = &document.opc.relationships_for(drawing).iter().find(|relation| relation.rel_type.ends_with("/chart")).unwrap().id;
    let anchor = format!(r#"<wsDr xmlns="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><oneCellAnchor><from><col>{col}</col><row>{}</row></from><graphicFrame><a:graphic><a:graphicData><c:chart r:id="{relation}"/></a:graphicData></a:graphic></graphicFrame></oneCellAnchor></wsDr>"#, row - 1);
    document.xml_part_mut(drawing).unwrap().document = xml_document_from_text(&anchor).unwrap();
    document.xml_part_mut("xl/charts/chart1.xml").unwrap().document = xml_document_from_text(&chart_xml(grouping, &values)).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet_name = fixture["sheet"].as_str().unwrap();
    assert!(index.iter().any(|(name, _)| name == sheet_name));
    let sheet = prepare_selected_worksheet(&document, sheet_name).unwrap();
    let chart = chart_cache::chart(&document, &sheet).unwrap();
    assert_eq!(chart.values, values);
    let svg = chart_cache::svg(&chart, Locale::En);
    assert!(svg.contains("<polyline "));
    assert_eq!(svg.matches("<circle ").count(), values.len());
    for position in fixture["chart"]["positions"].as_array().unwrap() {
        let x = position[0].as_f64().unwrap();
        let y = position[1].as_f64().unwrap();
        assert!(svg.contains(&format!("cx=\"{x:.3}\" cy=\"{y:.3}\"")));
    }
    for (locale,key) in [(Locale::En,"en"),(Locale::De,"de")] {
        assert_eq!(chart_cache::caption(&chart, locale, true), fixture["labels"][key].as_str().unwrap());
    }
    for grouping in fixture["rejected"].as_array().unwrap() {
        document.xml_part_mut("xl/charts/chart1.xml").unwrap().document = xml_document_from_text(&chart_xml(grouping.as_str().unwrap(), &values)).unwrap();
        let sheet = prepare_selected_worksheet(&document, sheet_name).unwrap();
        assert!(chart_cache::chart(&document, &sheet).is_none());
    }
}

#[test]
fn viewer_renders_a_cached_pie_without_authored_markup() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/pie-chart.json")).unwrap();
    let mut document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/pie-chart.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let chart = chart_cache::chart(&document, &sheet).unwrap();
    assert!(matches!(chart.kind, chart_cache::ChartKind::Pie));
    assert_eq!((chart.row, chart.column), (3, 4));
    assert_eq!(chart.values, vec![1.0, 1.0, 2.0]);
    let svg = chart_cache::svg(&chart, Locale::En);
    assert_eq!(svg.matches("<path ").count(), 3);
    assert!(!svg.contains("Sales") && !svg.contains("onload") && !svg.contains("NaN"));
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let caption = fixture["captions"][key].as_str().unwrap();
        assert_eq!(chart_cache::caption(&chart, locale, true), caption);
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
    }
    for (values, chart_option, series_option) in [
        ("<pt idx=\"0\"><v>-1</v></pt>", "", ""),
        ("<pt idx=\"0\"><v>0</v></pt>", "", ""),
        ("<pt idx=\"0\"><v>1</v></pt>", "<firstSliceAng val=\"45\"/>", ""),
        ("<pt idx=\"0\"><v>1</v></pt>", "", "<explosion val=\"10\"/>"),
        ("<pt idx=\"0\"><v>1</v></pt>", "", "<dPt><idx val=\"0\"/><explosion val=\"10\"/></dPt>"),
    ] {
        let xml = format!(r#"<chartSpace xmlns="http://schemas.openxmlformats.org/drawingml/2006/chart"><chart><plotArea><pieChart>{chart_option}<ser>{series_option}<val><numRef><numCache><ptCount val="1"/>{values}</numCache></numRef></val></ser></pieChart></plotArea></chart></chartSpace>"#);
        document.xml_part_mut("xl/charts/chart1.xml").unwrap().document = xml_document_from_text(&xml).unwrap();
        let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
        assert!(chart_cache::chart(&document, &sheet).is_none());
    }
}

#[test]
fn viewer_renders_a_cached_doughnut_with_its_authored_hole_size() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/doughnut-chart.json")).unwrap();
    let mut document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/doughnut-chart.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let chart = chart_cache::chart(&document, &sheet).unwrap();
    assert!(matches!(chart.kind, chart_cache::ChartKind::Doughnut(60)));
    assert_eq!((chart.row, chart.column), (3, 4));
    assert_eq!(chart.values, vec![1.0, 2.0, 1.0]);
    let svg = chart_cache::svg(&chart, Locale::En);
    assert_eq!(svg.matches("<path ").count(), 3);
    assert!(svg.contains("r=\"36.000\" fill=\"white\""));
    assert!(!svg.contains("Sales") && !svg.contains("onload") && !svg.contains("NaN"));
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let caption = fixture["captions"][key].as_str().unwrap();
        assert_eq!(chart_cache::caption(&chart, locale, true), caption);
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
    }
    let xml = |hole: &str| format!(r#"<chartSpace xmlns="http://schemas.openxmlformats.org/drawingml/2006/chart"><chart><plotArea><doughnutChart>{hole}<ser><val><numRef><numCache><ptCount val="1"/><pt idx="0"><v>1</v></pt></numCache></numRef></val></ser></doughnutChart></plotArea></chart></chartSpace>"#);
    for (hole, expected) in [("", Some(10)), ("<holeSize/>", Some(10)), ("<holeSize val=\"1\"/>", Some(1)), ("<holeSize val=\"90%\"/>", Some(90)), ("<holeSize val=\"0\"/>", None), ("<holeSize val=\"91\"/>", None), ("<holeSize val=\"x\"/>", None), ("<holeSize val=\"25\"/><holeSize val=\"50\"/>", None)] {
        document.xml_part_mut("xl/charts/chart1.xml").unwrap().document = xml_document_from_text(&xml(hole)).unwrap();
        let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
        let actual = chart_cache::chart(&document, &sheet).and_then(|chart| if let chart_cache::ChartKind::Doughnut(hole) = chart.kind { Some(hole) } else { None });
        assert_eq!(actual, expected, "{hole}");
    }
    for invalid in [
        xml("").replace("<v>1</v>", "<v>-1</v>"),
        xml("").replace("<v>1</v>", "<v>0</v>"),
        xml("<firstSliceAng val=\"30\"/>"),
        xml("").replace("<ser>", "<ser><explosion val=\"1\"/>"),
    ] {
        document.xml_part_mut("xl/charts/chart1.xml").unwrap().document = xml_document_from_text(&invalid).unwrap();
        let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
        assert!(chart_cache::chart(&document, &sheet).is_none());
    }
}

#[test]
fn viewer_renders_a_cached_standard_area_with_a_zero_baseline() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/area-chart.json")).unwrap();
    let mut document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/area-chart.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let chart = chart_cache::chart(&document, &sheet).unwrap();
    assert!(matches!(chart.kind, chart_cache::ChartKind::Area));
    assert_eq!((chart.row, chart.column), (3, 4));
    assert_eq!(chart.values, vec![-3.0, 2.0, 6.0, -1.0]);
    let svg = chart_cache::svg(&chart, Locale::En);
    assert!(svg.contains("M20 100.000H300"));
    assert!(svg.contains("M20.000 100.000 L20.000 140.000 L113.333 73.333 L206.667 20.000 L300.000 113.333 L300.000 100.000 Z"));
    assert!(!svg.contains("Sales") && !svg.contains("onload") && !svg.contains("NaN"));
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let caption = fixture["captions"][key].as_str().unwrap();
        assert_eq!(chart_cache::caption(&chart, locale, true), caption);
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
    }
    let xml = |group: &str, extra: &str, points: &str, count: u32| format!(r#"<chartSpace xmlns="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><chart><plotArea><areaChart>{group}<ser>{extra}<val><numRef><numCache><ptCount val="{count}"/>{points}</numCache></numRef></val></ser></areaChart></plotArea></chart></chartSpace>"#);
    let points = "<pt idx=\"0\"><v>-1</v></pt><pt idx=\"1\"><v>2</v></pt>";
    for group in ["", "<grouping/>", "<grouping val=\"standard\"/>"] {
        document.xml_part_mut("xl/charts/chart1.xml").unwrap().document = xml_document_from_text(&xml(group, "", points, 2)).unwrap();
        let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
        assert!(chart_cache::chart(&document, &sheet).is_some(), "{group}");
    }
    for invalid in [
        xml("<grouping val=\"stacked\"/>", "", points, 2),
        xml("<grouping val=\"percentStacked\"/>", "", points, 2),
        xml("<grouping val=\"standard\"/><grouping val=\"stacked\"/>", "", points, 2),
        xml("", "<spPr><a:noFill/></spPr>", points, 2),
        xml("", "", "<pt idx=\"0\"><v>1</v></pt>", 1),
        xml("", "", points, 2).replace("areaChart", "area3DChart"),
        xml("", "", points, 2).replace("</areaChart>", "<ser/></areaChart>"),
        xml("", "", points, 2).replace("</plotArea>", "<valAx><scaling><min val=\"-10\"/></scaling></valAx></plotArea>"),
        xml("", "", points, 2).replace("</plotArea>", "<catAx><crossesAt val=\"2\"/></catAx></plotArea>"),
        xml("", "", points, 2).replace("</plotArea>", "<catAx><scaling><orientation val=\"maxMin\"/></scaling></catAx></plotArea>"),
        xml("", "", points, 2).replace("</plotArea>", "<dateAx/></plotArea>"),
    ] {
        document.xml_part_mut("xl/charts/chart1.xml").unwrap().document = xml_document_from_text(&invalid).unwrap();
        let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
        assert!(chart_cache::chart(&document, &sheet).is_none());
    }
}

#[test]
fn viewer_reports_picture_and_drawing_scan_omissions() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
    fn count_images(node: &BuiltNode) -> usize {
        usize::from(matches!(&node.component, Component::Image(_))) + node.children.iter().map(count_images).sum::<usize>()
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/picture-multiple.json")).unwrap();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/picture-multiple.xlsx")).unwrap();
    let sheets = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &sheets[0].0).unwrap();
    let previews = picture_metadata::previews(&document, &sheet);
    assert_eq!(previews.items.len(), 4);assert!(previews.more);assert!(!previews.scan_truncated);
    for (index, picture) in previews.items.iter().enumerate() {
        assert_eq!((picture.row, picture.column), (Some(fixture["items"][index]["row"].as_u64().unwrap() as u32), Some(fixture["items"][index]["column"].as_u64().unwrap() as u32)));
    }
    for (locale,key) in [(Locale::En,"en"),(Locale::De,"de")] {
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
            let notice = descendant(node, "xlsx-picture-overflow").unwrap();
            assert!(matches!(&notice.component, Component::Text(text) if text.value.0.as_str() == fixture["overflow"][key].as_str().unwrap()));
            assert_eq!(count_images(node), 4);
            assert!(descendant(node, "xlsx-picture-4").is_none());
            assert!(descendant(node, "xlsx-drawing-scan-incomplete").is_none());
        });
    }
    let mut truncated = document.clone();
    let root = truncated.xml_part_mut("xl/drawings/drawing1.xml").unwrap().document.root.as_mut().unwrap();
    let XmlNode::Element { children, .. } = root else { panic!("expected drawing") };
    let item = children[0].clone();
    while children.len() < 129 { children.push(item.clone()); }
    for locale in [Locale::En, Locale::De] {
        let node = render(&truncated, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
            let notice = descendant(node, "xlsx-drawing-scan-incomplete").unwrap();
            let label = if locale == Locale::De { "Einige Zeichnungselemente werden möglicherweise nicht angezeigt" } else { "Some drawing items may not be shown" };
            assert!(matches!(&notice.component, Component::Text(text) if text.value.0.as_str() == label));
        });
    }
}

#[test]
fn viewer_displays_absolute_picture_with_localized_position() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/picture-absolute.json")).unwrap();
    let mut document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/picture-two-cell.xlsx")).unwrap();
    let root = document.xml_part_mut("xl/drawings/drawing1.xml").unwrap().document.root.as_mut().unwrap();
    let XmlNode::Element { children, .. } = root else { panic!("drawing") };
    let XmlNode::Element { name, children, .. } = &mut children[0] else { panic!("anchor") };
    *name = "absoluteAnchor".into();
    children.retain(|node| !matches!(node, XmlNode::Element { name, .. } if name == "from" || name == "to"));
    for (name, keys) in [("pos", ["xEmu", "yEmu"]), ("ext", ["widthEmu", "heightEmu"])] {
        let names = if name == "pos" { ["x", "y"] } else { ["cx", "cy"] };
        children.insert(0, XmlNode::Element { name: name.into(), attrs: names.into_iter().zip(keys).map(|(name, key)| XmlAttr { name: name.into(), value: fixture[key].to_string() }).collect(), children: Vec::new() });
    }
    let sheets = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &sheets[0].0).unwrap();
    let pictures = picture_metadata::pictures(&document, &sheet);
    assert_eq!(pictures.len(), 1);
    assert_eq!((pictures[0].row, pictures[0].column, pictures[0].absolute), (None, None, Some((95250, -47625))));
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let caption = fixture["captions"][key].as_str().unwrap();
        assert_eq!(picture_metadata::caption(&pictures[0], locale, true), caption);
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
    }
}

#[test]
fn viewer_discloses_unapplied_picture_crop() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
    fn insert_crop(node: &mut XmlNode, fixture: &serde_json::Value) -> bool {
        let XmlNode::Element { name, children, .. } = node else { return false };
        if name == "blipFill" {
            let mut attrs = vec![XmlAttr { name: "xmlns:a".into(), value: "http://schemas.openxmlformats.org/drawingml/2006/main".into() }];
            attrs.extend(["l", "t", "r", "b"].into_iter().map(|name| XmlAttr { name: name.into(), value: fixture["crop"][name].to_string() }));
            children.push(XmlNode::Element { name: "a:srcRect".into(), attrs, children: Vec::new() });
            return true;
        }
        children.iter_mut().any(|child| insert_crop(child, fixture))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/picture-crop.json")).unwrap();
    let mut document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/picture-two-cell.xlsx")).unwrap();
    assert!(insert_crop(document.xml_part_mut("xl/drawings/drawing1.xml").unwrap().document.root.as_mut().unwrap(), &fixture));
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let pictures = picture_metadata::pictures(&document, &sheet);
    assert_eq!(pictures.len(), 1);
    assert!(pictures[0].crop_not_shown);
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let caption = fixture["captions"][key].as_str().unwrap();
        assert_eq!(picture_metadata::caption(&pictures[0], locale, true), caption);
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
    }
}

#[test]
fn viewer_discloses_unapplied_picture_rotation_and_flip() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
    fn insert_transform(node: &mut XmlNode, fixture: &serde_json::Value) -> bool {
        let XmlNode::Element { name, children, .. } = node else { return false };
        if name == "spPr" {
            let attrs = vec![
                XmlAttr { name: "xmlns:a".into(), value: "http://schemas.openxmlformats.org/drawingml/2006/main".into() },
                XmlAttr { name: "rot".into(), value: fixture["rotation"].to_string() },
                XmlAttr { name: "flipH".into(), value: "1".into() },
            ];
            children.push(XmlNode::Element { name: "a:xfrm".into(), attrs, children: Vec::new() });
            return true;
        }
        children.iter_mut().any(|child| insert_transform(child, fixture))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/picture-transform.json")).unwrap();
    let mut document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/picture-two-cell.xlsx")).unwrap();
    assert!(insert_transform(document.xml_part_mut("xl/drawings/drawing1.xml").unwrap().document.root.as_mut().unwrap(), &fixture));
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let pictures = picture_metadata::pictures(&document, &sheet);
    assert_eq!(pictures.len(), 1);
    assert!(pictures[0].transform_not_shown);
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let caption = fixture["captions"][key].as_str().unwrap();
        assert_eq!(picture_metadata::caption(&pictures[0], locale, true), caption);
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
    }
}

#[test]
fn viewer_describes_two_cell_picture_anchor_with_frozen_bands() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    fn contains_text(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Text(text) if text.value.0.as_str() == expected) || node.children.iter().any(|child| contains_text(child, expected))
    }
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/picture-two-cell.json")).unwrap();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/picture-two-cell.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let pictures = picture_metadata::pictures(&document, &sheet);
    assert_eq!(pictures.len(), 1);
    let start = pictures[0].start.unwrap();
    let end = pictures[0].end.unwrap();
    assert_eq!((start.row, start.column, start.column_offset_emu, start.row_offset_emu), (3, 4, 9525, 4762));
    assert_eq!((end.row, end.column, end.column_offset_emu, end.row_offset_emu), (7, 6, 19050, 0));
    for (locale,key) in [(Locale::En,"en"),(Locale::De,"de")] {
        let caption = fixture["captions"][key].as_str().unwrap();
        assert_eq!(picture_metadata::caption(&pictures[0], locale, true), caption);
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
            assert!(contains_text(node, caption));assert!(image_with_alt(node, caption));
            let table = descendant(node, "xlsx-viewer-sheet-rId1-grid").unwrap();
            let Component::Table(props) = &table.component else { panic!("expected grid") };
            assert_eq!((props.frozen_rows, props.frozen_columns), (Some(2), Some(2)));
        });
    }
    let mut unsupported = document.clone();
    unsupported.opc.parts.iter_mut().find(|part| part.path == "xl/media/image1.jpeg").unwrap().content_type = "image/gif".into();
    for (locale,key,from,to) in [(Locale::En,"en","preview below","not displayed"),(Locale::De,"de","Vorschau unten","nicht dargestellt")] {
        let expected = fixture["captions"][key].as_str().unwrap().replace(from,to);
        let node = render(&unsupported, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(contains_text(node, &expected)));
    }
}

#[test]
fn viewer_bounds_picture_description_without_hidden_direction_controls() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/picture-name.json")).unwrap();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/picture-name.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let pictures = picture_metadata::pictures(&document, &sheet);
    assert_eq!(pictures.len(), 1);
    assert_eq!(pictures[0].name, fixture["display"].as_str().unwrap());
    assert!(picture_metadata::raster_source(&document, &pictures[0]).is_some());
    for locale in [Locale::En, Locale::De] {
        let caption = picture_metadata::caption(&pictures[0], locale, true);
        assert!(caption.contains(fixture["display"].as_str().unwrap()));
        assert!(!caption.contains('\u{202e}'));
    }
}

#[test]
fn viewer_admits_bounded_baseline_jpeg_picture() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/picture-jpeg.json")).unwrap();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/picture-jpeg.xlsx")).unwrap();
    let sheets = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &sheets[0].0).unwrap();
    let pictures = picture_metadata::pictures(&document, &sheet);
    assert_eq!(pictures.len(), 1);
    assert_eq!((pictures[0].row, pictures[0].column), (Some(fixture["row"].as_u64().unwrap() as u32), Some(fixture["column"].as_u64().unwrap() as u32)));
    let source = picture_metadata::raster_source(&document, &pictures[0]).unwrap();
    assert_eq!(source, format!("data:image/jpeg;base64,{}", semio_s_artifact_stdio_contract::base64_standard(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/picture-jpeg.jpg"))));
    for locale in [Locale::En, Locale::De] {
        let caption = picture_metadata::caption(&pictures[0], locale, true);
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, &caption)));
    }
}

#[test]
fn viewer_renders_paired_cached_scatter_with_independent_axes() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/scatter-chart.json")).unwrap();
    let mut document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/scatter-chart.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let chart = chart_cache::chart(&document, &sheet).unwrap();
    assert!(matches!(chart.kind, chart_cache::ChartKind::Scatter));
    assert_eq!((chart.row, chart.column), (3, 4));
    assert_eq!(chart.x_values.as_deref(), Some([-10.0, 2.0, 100.0].as_slice()));
    assert_eq!(chart.values, vec![9.0, -3.0, 3.0]);
    let svg = chart_cache::svg(&chart, Locale::En);
    assert_eq!(svg.matches("<circle ").count(), 3);
    for position in fixture["positions"].as_array().unwrap() {
        assert!(svg.contains(&format!("cx=\"{:.3}\" cy=\"{:.3}\"", position[0].as_f64().unwrap(), position[1].as_f64().unwrap())));
    }
    assert!(!svg.contains("Sales") && !svg.contains("onload") && !svg.contains("NaN"));
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let caption = fixture["captions"][key].as_str().unwrap();
        assert_eq!(chart_cache::caption(&chart, locale, true), caption);
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
    }
    let axis = |name: &str, points: &str, count: u32| format!(r#"<{name}><numRef><numCache><ptCount val="{count}"/>{points}</numCache></numRef></{name}>"#);
    let points = "<pt idx=\"0\"><v>1</v></pt><pt idx=\"1\"><v>2</v></pt>";
    let axes = "<valAx><axId val=\"10\"/><crossAx val=\"20\"/></valAx><valAx><axId val=\"20\"/><crossAx val=\"10\"/></valAx>";
    let xml = |style: &str, marker: &str, x: &str, y: &str, axes: &str| format!(r#"<chartSpace xmlns="http://schemas.openxmlformats.org/drawingml/2006/chart"><chart><plotArea><scatterChart><scatterStyle val="{style}"/><ser><marker><symbol val="{marker}"/></marker>{x}{y}</ser><axId val="10"/><axId val="20"/></scatterChart>{axes}</plotArea></chart></chartSpace>"#);
    let good = xml("marker", "circle", &axis("xVal", points, 2), &axis("yVal", points, 2), axes);
    document.xml_part_mut("xl/charts/chart1.xml").unwrap().document = xml_document_from_text(&good).unwrap();
    assert!(chart_cache::chart(&document, &prepare_selected_worksheet(&document, &index[0].0).unwrap()).is_some());
    for invalid in [
        xml("smoothMarker", "circle", &axis("xVal", points, 2), &axis("yVal", points, 2), axes),
        xml("marker", "square", &axis("xVal", points, 2), &axis("yVal", points, 2), axes),
        xml("marker", "circle", &axis("xVal", "<pt idx=\"0\"><v>1</v></pt>", 1), &axis("yVal", points, 2), axes),
        xml("marker", "circle", &axis("xVal", points, 2), &axis("yVal", points, 2), ""),
        good.replace("<crossAx val=\"20\"/>", "<crossAx val=\"99\"/>"),
        good.replace("<scatterChart>", &format!("<scatterChart>{}", "<axId val=\"1\"/>".repeat(129))),
        good.replace("<scatterChart>", &format!("<scatterChart {}>", (0..129).map(|i| format!("a{i}=\"x\"")).collect::<Vec<_>>().join(" "))),
        good.replace("<symbol val=\"circle\"/>", "<symbol val=\"circle\"/><size val=\"8\"/>"),
        good.replace("<ser>", "<ser><dPt><idx val=\"0\"/></dPt>"),
        good.replace("<ser>", "<ser><spPr xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\"><a:solidFill/></spPr>"),
        good.replace("<scatterStyle val=\"marker\"/>", "<scatterStyle val=\"marker\"/><varyColors val=\"1\"/>"),
        good.replace("<valAx><axId val=\"10\"/>", "<valAx><scaling><min val=\"1\"/></scaling><axId val=\"10\"/>"),
    ] {
        document.xml_part_mut("xl/charts/chart1.xml").unwrap().document = xml_document_from_text(&invalid).unwrap();
        assert!(chart_cache::chart(&document, &prepare_selected_worksheet(&document, &index[0].0).unwrap()).is_none());
    }
}

#[test]
fn viewer_renders_multiple_cached_line_series_with_one_scale() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/multi-line-chart.json")).unwrap();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/multi-line-chart.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let chart = chart_cache::chart(&document, &sheet).unwrap();
    assert!(matches!(chart.kind, chart_cache::ChartKind::Line));
    assert_eq!(chart.values, vec![-2.0, 4.0, 1.0]);
    assert_eq!(chart.additional_series, vec![vec![6.0, -4.0, 2.0]]);
    let svg = chart_cache::svg(&chart, Locale::En);
    assert_eq!(svg.matches("<polyline ").count(), 2);
    assert!(!svg.contains("<circle "));
    for series in fixture["positions"].as_array().unwrap() {
        let points = series.as_array().unwrap().iter().map(|point| format!("{:.3},{:.3}", point[0].as_f64().unwrap(), point[1].as_f64().unwrap())).collect::<Vec<_>>().join(" ");
        assert!(svg.contains(&points));
    }
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let caption = fixture["captions"][key].as_str().unwrap();
        assert_eq!(chart_cache::caption(&chart, locale, true), caption);
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
    }
}

#[test]
fn viewer_renders_clustered_cached_columns_with_one_baseline() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/multi-column-chart.json")).unwrap();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/multi-column-chart.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let chart = chart_cache::chart(&document, &sheet).unwrap();
    assert!(matches!(chart.kind, chart_cache::ChartKind::Columns));
    assert_eq!(chart.values, vec![-2.0, 4.0, 1.0]);
    assert_eq!(chart.additional_series, vec![vec![6.0, -4.0, 2.0]]);
    let svg = chart_cache::svg(&chart, Locale::En);
    assert_eq!(svg.matches("<rect ").count(), 9);
    for series in fixture["rectangles"].as_array().unwrap() {
        for rect in series.as_array().unwrap() {
            assert!(svg.contains(&format!("x=\"{:.3}\" y=\"{:.3}\" width=\"{:.3}\" height=\"{:.3}\"", rect[0].as_f64().unwrap(), rect[1].as_f64().unwrap(), rect[2].as_f64().unwrap(), rect[3].as_f64().unwrap())));
        }
    }
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let caption = fixture["captions"][key].as_str().unwrap();
        assert_eq!(chart_cache::caption(&chart, locale, true), caption);
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
    }
}

#[test]
fn viewer_connects_cached_scatter_pairs_in_authored_order() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/scatter-line-chart.json")).unwrap();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/scatter-line-chart.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let chart = chart_cache::chart(&document, &sheet).unwrap();
    assert!(chart.scatter_lines);
    for (locale,key) in [(Locale::En,"en"),(Locale::De,"de")] {
        let caption = fixture["captions"][key].as_str().unwrap();
        assert_eq!(chart_cache::caption(&chart, locale, true), caption);
        let svg = chart_cache::svg(&chart, locale);
        assert!(svg.contains("<polyline points=\"300.000,80.000 20.000,20.000 50.545,140.000 "));
        assert_eq!(svg.matches("<circle ").count(), 3);
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
    }
}

#[test]
fn viewer_shows_bounded_chart_sequence_with_per_chart_notices() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/chart-multiple.json")).unwrap();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/chart-multiple.xlsx")).unwrap();
    let sheets = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &sheets[0].0).unwrap();
    let previews = chart_cache::previews(&document, &sheet);
    assert_eq!(previews.items.len(), 4);
    assert!(previews.more);
    for (index, preview) in previews.items.iter().enumerate() {
        let expected = &fixture["expected"][index];
        let (row, column, kind) = match preview {
            chart_cache::ChartPreview::Cached(chart) => (chart.row, chart.column, "cached"),
            chart_cache::ChartPreview::Uncached(chart) => (chart.row, chart.column, "uncached"),
            chart_cache::ChartPreview::Unsupported(chart) => (chart.row, chart.column, "unsupported"),
        };
        assert_eq!((row, column, kind), (expected["row"].as_u64().unwrap() as u32, expected["column"].as_u64().unwrap() as u32, expected["kind"].as_str().unwrap()));
    }
    for (locale,key) in [(Locale::En,"en"),(Locale::De,"de")] {
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
            assert!(descendant(node, "xlsx-viewer-sheet-rId1-grid").is_some());
            for (index, entry) in fixture["captions"][key].as_array().unwrap().iter().enumerate() {
                let expected = entry.as_str().unwrap();
                let id = if index == 0 { "xlsx-chart-caption".to_owned() } else { format!("xlsx-chart-caption-{index}") };
                let notice = descendant(node, &id).unwrap();
                assert!(matches!(&notice.component, Component::Text(text) if text.value.0.as_str() == expected));
                if index != 2 { assert!(image_with_alt(node, expected)); }
            }
            assert!(descendant(node, "xlsx-chart-caption-4").is_none());
            let notice = descendant(node, "xlsx-chart-overflow").unwrap();
            let label = if locale == Locale::De { "Weitere Diagramme werden nicht angezeigt" } else { "Additional charts are not shown" };
            assert!(matches!(&notice.component, Component::Text(text) if text.value.0.as_str() == label));
        });
    }
}

#[test]
fn viewer_reports_sparse_chart_caches_without_inventing_points() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/chart-sparse-cache.json")).unwrap();
    for bytes in [
        include_bytes!("../../../../../../🧪️tests/🧫️fixtures/chart-sparse-numeric.xlsx").as_slice(),
        include_bytes!("../../../../../../🧪️tests/🧫️fixtures/chart-sparse-category.xlsx").as_slice(),
    ] {
        let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes).unwrap();
        let sheets = project_worksheet_index(&document).unwrap();
        let sheet = prepare_selected_worksheet(&document, &sheets[0].0).unwrap();
        assert!(chart_cache::chart(&document, &sheet).is_none());
        assert!(chart_cache::uncached_chart(&document, &sheet).is_some());
        for (locale,key) in [(Locale::En,"en"),(Locale::De,"de")] {
            let caption = fixture["captions"][key].as_str().unwrap();
            let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
            semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
                let notice = descendant(node, "xlsx-chart-caption").unwrap();
                assert!(matches!(&notice.component, Component::Text(text) if text.value.0.as_str() == caption));
                assert!(descendant(node, "xlsx-viewer-sheet-rId1-grid").is_some());
            });
        }
    }
}

#[test]
fn viewer_reports_uncached_chart_without_evaluating_references() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/chart-uncached.json")).unwrap();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/chart-uncached.xlsx")).unwrap();
    let sheets = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &sheets[0].0).unwrap();
    assert!(chart_cache::chart(&document, &sheet).is_none());
    let chart = chart_cache::uncached_chart(&document, &sheet).unwrap();
    assert_eq!((chart.row, chart.column), (3, 4));
    for (locale,key) in [(Locale::En,"en"),(Locale::De,"de")] {
        let caption = fixture["captions"][key].as_str().unwrap();
        assert_eq!(chart_cache::uncached_caption(&chart, locale), caption);
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
            let notice = descendant(node, "xlsx-chart-caption").unwrap();
            assert!(matches!(&notice.component, Component::Text(text) if text.value.0.as_str() == caption));
            assert!(descendant(node, "xlsx-chart-image").is_none());
            assert!(descendant(node, "xlsx-viewer-sheet-rId1-grid").is_some());
        });
    }
}

#[test]
fn viewer_renders_cached_scatter_line_without_markers() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/scatter-unmarked-line.json")).unwrap();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/scatter-unmarked-line.xlsx")).unwrap();
    let sheets = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &sheets[0].0).unwrap();
    let chart = chart_cache::chart(&document, &sheet).unwrap();
    assert!(chart.scatter_lines && !chart.scatter_markers);
    for (locale,key) in [(Locale::En,"en"),(Locale::De,"de")] {
        let caption = fixture["captions"][key].as_str().unwrap();
        assert_eq!(chart_cache::caption(&chart, locale, true), caption);
        let svg = chart_cache::svg(&chart, locale);
        assert!(svg.contains("<polyline points=\"300.000,80.000 20.000,20.000 50.545,140.000 "));
        assert!(!svg.contains("<circle "));
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
    }
}

#[test]
fn viewer_renders_paired_scatter_series_on_shared_axes() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/scatter-multi-chart.json")).unwrap();
    for (connected, bytes) in [
        (false, include_bytes!("../../../../../../🧪️tests/🧫️fixtures/scatter-multi-chart.xlsx").as_slice()),
        (true, include_bytes!("../../../../../../🧪️tests/🧫️fixtures/scatter-multi-line-chart.xlsx").as_slice()),
    ] {
        let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes).unwrap();
        let sheets = project_worksheet_index(&document).unwrap();
        let sheet = prepare_selected_worksheet(&document, &sheets[0].0).unwrap();
        let chart = chart_cache::chart(&document, &sheet).unwrap();
        assert_eq!(chart.scatter_lines, connected);
        assert_eq!(chart.additional_x_values, vec![vec![-5.0, 50.0]]);
        assert_eq!(chart.additional_series, vec![vec![-10.0, 20.0]]);
        let captions = if connected { &fixture["connectedCaptions"] } else { &fixture["captions"] };
        for (locale,key) in [(Locale::En,"en"),(Locale::De,"de")] {
            let caption = captions[key].as_str().unwrap();
            assert_eq!(chart_cache::caption(&chart, locale, true), caption);
            let svg = chart_cache::svg(&chart, locale);
            for series in fixture["positions"].as_array().unwrap() {
                for position in series.as_array().unwrap() {
                    assert!(svg.contains(&format!("cx=\"{:.3}\" cy=\"{:.3}\"", position[0].as_f64().unwrap(), position[1].as_f64().unwrap())));
                }
            }
            assert_eq!(svg.matches("<polyline ").count(), if connected { 2 } else { 0 });
            assert!(svg.contains(if locale == Locale::De { ">Reihe 2</text>" } else { ">Series 2</text>" }));
            let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
            semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
        }
    }
}

#[test]
fn viewer_renders_cached_horizontal_bars_and_categories() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/horizontal-bar.json")).unwrap();
    for (reverse, bytes) in [
        (false, include_bytes!("../../../../../../🧪️tests/🧫️fixtures/horizontal-bar.xlsx").as_slice()),
        (true, include_bytes!("../../../../../../🧪️tests/🧫️fixtures/horizontal-bar-reversed.xlsx").as_slice()),
    ] {
        let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes).unwrap();
        let sheets = project_worksheet_index(&document).unwrap();
        let sheet = prepare_selected_worksheet(&document, &sheets[0].0).unwrap();
        let chart = chart_cache::chart(&document, &sheet).unwrap();
        assert!(matches!(chart.kind, chart_cache::ChartKind::Bars));
        assert_eq!(chart.reversed_value_axis, reverse);
        let expected = if reverse { &fixture["reversed"] } else { &fixture };
        for (locale,key) in [(Locale::En,"en"),(Locale::De,"de")] {
            let caption = expected["captions"][key].as_str().unwrap();
            assert_eq!(chart_cache::caption(&chart, locale, true), caption);
            let svg = chart_cache::svg(&chart, locale);
            for bar in expected["bars"].as_array().unwrap() {
                assert!(svg.contains(&format!("x=\"{:.3}\" y=\"{:.3}\" width=\"{:.3}\" height=\"{:.3}\"", bar["x"].as_f64().unwrap(), bar["y"].as_f64().unwrap(), bar["width"].as_f64().unwrap(), bar["height"].as_f64().unwrap())));
            }
            let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
            semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
        }
    }
}

#[test]
fn viewer_renders_clustered_horizontal_series_with_localized_legend() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/horizontal-bar-multi.json")).unwrap();
    for (reverse, bytes) in [
        (false, include_bytes!("../../../../../../🧪️tests/🧫️fixtures/horizontal-bar-multi.xlsx").as_slice()),
        (true, include_bytes!("../../../../../../🧪️tests/🧫️fixtures/horizontal-bar-multi-reversed.xlsx").as_slice()),
    ] {
        let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes).unwrap();
        let sheets = project_worksheet_index(&document).unwrap();
        let sheet = prepare_selected_worksheet(&document, &sheets[0].0).unwrap();
        let chart = chart_cache::chart(&document, &sheet).unwrap();
        assert!(matches!(chart.kind, chart_cache::ChartKind::Bars));
        assert_eq!(chart.additional_series.len(), 1);
        assert_eq!(chart.reversed_value_axis, reverse);
        let expected = if reverse { &fixture["reversed"] } else { &fixture };
        for (locale,key) in [(Locale::En,"en"),(Locale::De,"de")] {
            let caption = expected["captions"][key].as_str().unwrap();
            assert_eq!(chart_cache::caption(&chart, locale, true), caption);
            let svg = chart_cache::svg(&chart, locale);
            for bar in expected["bars"].as_array().unwrap() {
                assert!(svg.contains(&format!("x=\"{:.3}\" y=\"{:.3}\" width=\"{:.3}\" height=\"{:.3}\"", bar["x"].as_f64().unwrap(), bar["y"].as_f64().unwrap(), bar["width"].as_f64().unwrap(), bar["height"].as_f64().unwrap())));
            }
            assert!(svg.contains(if locale == Locale::De { ">Reihe 2</text>" } else { ">Series 2</text>" }));
            let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
            semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
        }
    }
}

#[test]
fn viewer_names_aligned_cached_categories_without_svg_markup() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/chart-categories.json")).unwrap();
    for (kind, bytes) in [
        ("line", include_bytes!("../../../../../../🧪️tests/🧫️fixtures/line-categories.xlsx").as_slice()),
        ("column", include_bytes!("../../../../../../🧪️tests/🧫️fixtures/column-categories.xlsx").as_slice()),
    ] {
        let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes).unwrap();
        let index = project_worksheet_index(&document).unwrap();
        let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
        let chart = chart_cache::chart(&document, &sheet).unwrap();
        assert_eq!(chart.categories.as_ref().unwrap().labels, ["North", "West", "South"]);
        assert!(chart_cache::svg(&chart, Locale::En).contains(">North</text>"));
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let caption = fixture["captions"][kind][key].as_str().unwrap();
            assert_eq!(chart_cache::caption(&chart, locale, true), caption);
            let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
            semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
        }
    }
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/numeric-categories.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let chart = chart_cache::chart(&document, &sheet).unwrap();
    assert!(chart.categories.as_ref().unwrap().numeric);
    assert!(chart_cache::caption(&chart, Locale::De, true).contains("\"1,5\" = -2"));
    assert!(chart_cache::svg(&chart, Locale::De).contains(">1,5</text>"));
    for (bytes, count) in [
        (include_bytes!("../../../../../../🧪️tests/🧫️fixtures/unsafe-categories.xlsx").as_slice(), 3),
        (include_bytes!("../../../../../../🧪️tests/🧫️fixtures/dense-categories.xlsx").as_slice(), 16),
    ] {
        let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes).unwrap();
        let index = project_worksheet_index(&document).unwrap();
        let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
        let chart = chart_cache::chart(&document, &sheet).unwrap();
        let svg = chart_cache::svg(&chart, Locale::En);
        assert_eq!(svg.matches("<text ").count(), count + if count == 3 { 2 } else { 0 });
        if count == 3 { assert!(svg.contains("&lt;&amp;&gt;") && svg.contains("&quot;&apos;")); }
    }
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/long-categories.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let chart = chart_cache::chart(&document, &sheet).unwrap();
    assert!(chart_cache::svg(&chart, Locale::En).contains('…'));
    assert!(chart_cache::caption(&chart, Locale::En, true).contains("First Quarter 2026"));
}

#[test]
fn viewer_respects_disabled_markers_on_single_cached_category_line() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/chart-line-marker.json")).unwrap();
    let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/line-single-no-markers.xlsx")).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let chart = chart_cache::chart(&document, &sheet).unwrap();
    assert!(chart.additional_series.is_empty());
    for locale in [Locale::En, Locale::De] {
        let svg = chart_cache::svg(&chart, locale);
        assert_eq!(svg.matches("<circle").count(), fixture["visibleMarkerCount"].as_u64().unwrap() as usize);
        for label in fixture["categories"].as_array().unwrap() { assert!(svg.contains(label.as_str().unwrap())); }
    }
}

#[test]
fn viewer_displays_circular_markers_on_single_cached_category_line() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
    fn set_symbol(node: &mut XmlNode, value: &str) -> bool {
        let XmlNode::Element { name, attrs, children } = node else { return false };
        if name == "symbol" {
            let Some(attribute) = attrs.iter_mut().find(|attribute| attribute.name == "val") else { return false };
            attribute.value = value.into();
            return true;
        }
        children.iter_mut().any(|child| set_symbol(child, value))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/chart-line-category-circles.json")).unwrap();
    let mut document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../🧪️tests/🧫️fixtures/line-single-no-markers.xlsx")).unwrap();
    assert!(set_symbol(document.xml_part_mut("xl/charts/chart1.xml").unwrap().document.root.as_mut().unwrap(), "circle"));
    let index = project_worksheet_index(&document).unwrap();
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    let chart = chart_cache::chart(&document, &sheet).expect("category line with circle markers");
    assert_eq!(chart.line_markers.len(), 1);
    assert!(chart.line_markers[0].is_some());
    assert!(chart.additional_series.is_empty());
    for locale in [Locale::En, Locale::De] {
        let svg = chart_cache::svg(&chart, locale);
        assert_eq!(svg.matches("<circle").count(), fixture["visibleMarkerCount"].as_u64().unwrap() as usize);
        for label in fixture["categories"].as_array().unwrap() { assert!(svg.contains(label.as_str().unwrap())); }
        let caption = chart_cache::caption(&chart, locale, true);
        let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, &caption)));
    }
    assert!(set_symbol(document.xml_part_mut("xl/charts/chart1.xml").unwrap().document.root.as_mut().unwrap(), "picture"));
    let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
    assert!(chart_cache::chart(&document, &sheet).is_none());
}

#[test]
fn viewer_projects_single_column_axis_orientation() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/column-axis-scaling.json")).unwrap();
    for (index, bytes) in [
        include_bytes!("../../../../../../🧪️tests/🧫️fixtures/column-axis-minMax.xlsx").as_slice(),
        include_bytes!("../../../../../../🧪️tests/🧫️fixtures/column-axis-maxMin.xlsx").as_slice(),
    ].into_iter().enumerate() {
        let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes).unwrap();
        let sheets = project_worksheet_index(&document).unwrap();
        let sheet = prepare_selected_worksheet(&document, &sheets[0].0).unwrap();
        let chart = chart_cache::chart(&document, &sheet).unwrap();
        assert_eq!(chart.reversed_value_axis, fixture["cases"][index]["orientation"] == "maxMin");
        if chart.reversed_value_axis {
            let svg = chart_cache::svg(&chart, Locale::En);
            assert!(svg.contains("M20 60.000H300"));
            for rectangle in fixture["cases"][index]["rectangles"].as_array().unwrap() {
                assert!(svg.contains(&format!("y=\"{:.3}\" width=\"37.333\" height=\"{:.3}\"", rectangle["y"].as_f64().unwrap(), rectangle["height"].as_f64().unwrap())));
            }
        }
    }
}

#[test]
fn viewer_projects_explicit_linear_column_bounds() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/column-axis-scaling.json")).unwrap();
    for (index, bytes) in [
        include_bytes!("../../../../../../🧪️tests/🧫️fixtures/column-axis-bounds-minMax.xlsx").as_slice(),
        include_bytes!("../../../../../../🧪️tests/🧫️fixtures/column-axis-bounds-maxMin.xlsx").as_slice(),
    ].into_iter().enumerate() {
        let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes).unwrap();
        let sheets = project_worksheet_index(&document).unwrap();
        let sheet = prepare_selected_worksheet(&document, &sheets[0].0).unwrap();
        let chart = chart_cache::chart(&document, &sheet).unwrap();
        let case = &fixture["explicitBounds"][index];
        assert_eq!(chart.value_axis_bounds, Some((case["min"].as_f64().unwrap(), case["max"].as_f64().unwrap())));
        for locale in [Locale::En, Locale::De] {
            let svg = chart_cache::svg(&chart, locale);
            assert!(svg.contains(&format!("M20 {:.3}H300", case["baseline"].as_f64().unwrap())));
            for rectangle in case["rectangles"].as_array().unwrap() {
                assert!(svg.contains(&format!("y=\"{:.3}\" width=\"37.333\" height=\"{:.3}\"", rectangle["y"].as_f64().unwrap(), rectangle["height"].as_f64().unwrap())));
            }
        }
    }
}

#[test]
fn viewer_projects_bounded_multi_series_column_axis() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/column-axis-scaling.json")).unwrap();
    for (index, bytes) in [
        include_bytes!("../../../../../../🧪️tests/🧫️fixtures/column-axis-multi-bounds-minMax.xlsx").as_slice(),
        include_bytes!("../../../../../../🧪️tests/🧫️fixtures/column-axis-multi-bounds-maxMin.xlsx").as_slice(),
    ].into_iter().enumerate() {
        let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes).unwrap();
        let sheets = project_worksheet_index(&document).unwrap();
        let sheet = prepare_selected_worksheet(&document, &sheets[0].0).unwrap();
        let chart = chart_cache::chart(&document, &sheet).unwrap();
        let case = &fixture["multiBounds"][index];
        assert_eq!(chart.value_axis_bounds, Some((case["min"].as_f64().unwrap(), case["max"].as_f64().unwrap())));
        assert_eq!(chart.additional_series.len(), 1);
        for locale in [Locale::En, Locale::De] {
            let svg = chart_cache::svg(&chart, locale);
            assert!(svg.contains(&format!("M20 {:.3}H300", case["baseline"].as_f64().unwrap())));
            for rectangle in case["rectangles"].as_array().unwrap() {
                assert!(svg.contains(&format!("y=\"{:.3}\" width=\"26.667\" height=\"{:.3}\"", rectangle["y"].as_f64().unwrap(), rectangle["height"].as_f64().unwrap())));
            }
            assert!(chart_cache::caption(&chart, locale, true).contains(if locale == Locale::De { "Reihe 2" } else { "Series 2" }));
        }
    }
}

#[test]
fn viewer_respects_explicit_markers_on_category_free_line() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/chart-line-marker.json")).unwrap();
    for (index, bytes) in [
        include_bytes!("../../../../../../🧪️tests/🧫️fixtures/line-no-categories-none.xlsx").as_slice(),
        include_bytes!("../../../../../../🧪️tests/🧫️fixtures/line-no-categories-circle.xlsx").as_slice(),
    ].into_iter().enumerate() {
        let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes).unwrap();
        let index_sheet = project_worksheet_index(&document).unwrap();
        let sheet = prepare_selected_worksheet(&document, &index_sheet[0].0).unwrap();
        let chart = chart_cache::chart(&document, &sheet).unwrap();
        assert!(chart.categories.is_none());
        for locale in [Locale::En, Locale::De] {
            let svg = chart_cache::svg(&chart, locale);
            assert_eq!(svg.matches("<circle").count(), fixture["categoryFree"][index]["visibleMarkerCount"].as_u64().unwrap() as usize);
            assert!(svg.contains("<polyline"));
            let caption = chart_cache::caption(&chart, locale, true);
            let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
            semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, &caption)));
        }
    }
}

#[test]
fn viewer_shows_cached_series_titles_with_localized_fallback_and_legend() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    fn image_with_alt(node: &BuiltNode, expected: &str) -> bool {
        matches!(&node.component, Component::Image(image) if image.alt.as_ref().is_some_and(|label| label.0.as_str() == expected)) || node.children.iter().any(|child| image_with_alt(child, expected))
    }
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/series-legend.json")).unwrap();
    for (kind, bytes) in [
        ("line", include_bytes!("../../../../../../🧪️tests/🧫️fixtures/line-series-legend.xlsx").as_slice()),
        ("column", include_bytes!("../../../../../../🧪️tests/🧫️fixtures/column-series-legend.xlsx").as_slice()),
    ] {
        let document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes).unwrap();
        let index = project_worksheet_index(&document).unwrap();
        let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
        let chart = chart_cache::chart(&document, &sheet).unwrap();
        assert_eq!(chart.titles, vec![Some("Sales".to_owned()), Some("<&>".to_owned()), Some("Net".to_owned()), None]);
        for (locale, key, fallback) in [(Locale::En, "en", "Series 4"), (Locale::De, "de", "Reihe 4")] {
            let caption = fixture["captions"][kind][key].as_str().unwrap();
            assert_eq!(chart_cache::caption(&chart, locale, true), caption);
            let svg = chart_cache::svg(&chart, locale);
            assert!(svg.contains(">1: Sales</text>") && svg.contains("&lt;&amp;&gt;") && svg.contains(fallback));
            let node = render(&document, locale, &TreeWindows::unhosted()).unwrap();
            semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| assert!(image_with_alt(node, caption)));
        }
    }
}

/// 📊️ Keeps a positioned chart visible as a fallback when its authored layout is unsupported.
#[test]
fn viewer_discloses_unsupported_cached_chart_layout() {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
    fn set_grouping(xml: &mut XmlNode) -> bool {
        let XmlNode::Element { name, attrs, children } = xml else { return false; };
        if name.rsplit(':').next() == Some("grouping") {
            attrs.iter_mut().find(|attr| attr.name == "val").unwrap().value = "stacked".into();
            return true;
        }
        children.iter_mut().any(set_grouping)
    }

    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(
        include_bytes!("../../../../../../🧪️tests/🧫️fixtures/column-categories.xlsx")
    ).unwrap();
    let root = document.xml_part_mut("xl/charts/chart1.xml").unwrap().document.root.as_mut().unwrap();
    assert!(set_grouping(root));
    for (locale, expected) in [(Locale::En, "Chart at E3 — preview unavailable"), (Locale::De, "Diagramm bei E3 — Vorschau nicht verfügbar")] {
        let rendered = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(rendered), |tree| {
            let caption = descendant(tree, "xlsx-chart-caption").unwrap();
            let Component::Text(text) = &caption.component else { panic!("chart fallback text"); };
            assert_eq!(text.value.0.as_str(), expected);
            assert!(descendant(tree, "xlsx-chart-image").is_none());
        });
    }
}

/// 🎯️ Draws each line series' authored marker without adding it to other series.
#[test]
fn viewer_draws_authored_line_markers_per_series() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{prepare_selected_worksheet, project_worksheet_index};
    use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};

    fn set_markers<'a>(node: &mut XmlNode, values: &mut impl Iterator<Item = (&'a str, Option<u64>)>) {
        let XmlNode::Element { name, children, .. } = node else { return; };
        if name.rsplit(':').next() == Some("marker") {
            if let Some((symbol, size)) = values.next() {
                let symbol_node = children.iter_mut().find(|child| matches!(child, XmlNode::Element { name, .. } if name.rsplit(':').next() == Some("symbol"))).unwrap();
                let XmlNode::Element { attrs, .. } = symbol_node else { unreachable!(); };
                attrs.iter_mut().find(|attr| attr.name == "val").unwrap().value = symbol.into();
                if let Some(size) = size {
                    children.push(XmlNode::Element { name: "size".into(), attrs: vec![XmlAttr { name: "val".into(), value: size.to_string() }], children: Vec::new() });
                }
            }
            return;
        }
        for child in children { set_markers(child, values); }
    }

    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/chart-line-multi-marker.json")).unwrap();
    let bytes = include_bytes!("../../../../../../🧪️tests/🧫️fixtures/line-categories.xlsx");
    for case in fixture["cases"].as_array().unwrap() {
        let mut document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(bytes).unwrap();
        let root = document.xml_part_mut("xl/charts/chart1.xml").unwrap().document.root.as_mut().unwrap();
        let mut markers = case["symbols"].as_array().unwrap().iter().enumerate()
            .map(|(index, symbol)| (symbol.as_str().unwrap(), case["sizes"][index].as_u64()));
        set_markers(root, &mut markers);
        assert!(markers.next().is_none());
        let index = project_worksheet_index(&document).unwrap();
        let sheet = prepare_selected_worksheet(&document, &index[0].0).unwrap();
        let chart = chart_cache::chart(&document, &sheet);
        if case["visible"].is_null() {
            assert!(chart.is_none(), "{}", case["id"]);
            continue;
        }
        let chart = chart.unwrap();
        let expected: Vec<bool> = serde_json::from_value(case["visible"].clone()).unwrap();
        assert!(chart.line_markers.iter().map(Option::is_some).eq(expected.iter().copied()), "{}", case["id"]);
        for locale in [Locale::En, Locale::De] {
            let svg = chart_cache::svg(&chart, locale);
            assert_eq!(svg.matches("<polyline").count(), expected.len());
            for (symbol, tag) in [("circle", "<circle"), ("square", "<rect"), ("polygon", "<polygon")] {
                let series = case["symbols"].as_array().unwrap().iter().filter(|entry| match symbol {
                    "polygon" => matches!(entry.as_str(), Some("diamond" | "triangle")),
                    _ => entry.as_str() == Some(symbol),
                }).count();
                assert_eq!(svg.matches(tag).count(), series * chart.values.len() + usize::from(symbol == "square"));
            }
            let rendered = render(&document, locale, &TreeWindows::unhosted()).unwrap();
            semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(rendered), |tree| {
                let image = descendant(tree, "xlsx-chart-image").unwrap();
                let Component::Image(image) = &image.component else { panic!("chart image"); };
                assert_eq!(image.alt.as_ref().unwrap().0.as_str(), chart_cache::caption(&chart, locale, true));
            });
        }
    }
}

/// 🔗️ Renders workbook and external targets as localized text from the worksheet's own relationships.
#[test]
fn viewer_authenticates_the_external_control_and_preserves_inert_link_captions() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
        construction::build_minimal_xlsx, snapshot::{XlsxSheet, XlsxWorkbook},
    };
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    use semio_s_artifact_stdio_zip::opc::{OpcRelationship, OpcTargetMode};

    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut document = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }],
        ..Default::default()
    });
    let owner = "xl/worksheets/sheet1.xml";
    document.xml_part_mut(owner).unwrap().document = xml_document_from_text(concat!(
        r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">"#,
        r#"<cols><col min="3" max="3" hidden="1"/></cols>"#,
        r#"<sheetData><row r="1"><c r="A1"><v>11</v></c><c r="B1"><v>22</v></c><c r="C1"><v>33</v></c></row></sheetData>"#,
        r#"<hyperlinks><hyperlink ref="A1" r:id="rIdLink"/><hyperlink ref="B1" location="Sheet1!A1"/><hyperlink ref="C1" location="Sheet1!B1"/></hyperlinks></worksheet>"#,
    )).unwrap();
    document.opc.relationships.replace_owner(owner.into(), vec![OpcRelationship {
        id: "rIdLink".into(),
        rel_type: "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink".into(),
        target: "https://example.test/a?x=1".into(),
        target_mode: OpcTargetMode::External,
    }]);

    for (locale, external, workbook) in [
        (Locale::En, "External link at A1 → https://example.test/a?x=1", "Workbook link at B1 → Sheet1!A1"),
        (Locale::De, "Externer Link bei A1 → https://example.test/a?x=1", "Arbeitsmappenlink bei B1 → Sheet1!A1"),
    ] {
        let grid = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(grid), |tree| {
            for (index, caption) in [external, workbook].into_iter().enumerate() {
                let node = descendant(tree, &format!("xlsx-link-caption-{index}")).unwrap();
                let Component::Text(text) = &node.component else { panic!("link preview text"); };
                assert_eq!(text.value.0.as_str(), caption);
                assert!(node.bindings.is_empty());
            }
            assert!(descendant(tree, "xlsx-link-caption-2").is_none());
            assert!(descendant(tree, "xlsx-open-link-0").is_none());
        });
        let controller = "s.stdio.xlsx@ecma-376/transitional#viewer";
        let origin = LinkActionOrigin::for_revision(controller, "fixture-grid", 17, [0x2a; 32]).unwrap();
        let index = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(&document).unwrap();
        let grid = render_indexed_with_origin(&document, locale, &TreeWindows::unhosted(), &index, Some(0), Some(&origin)).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(grid), |tree| {
            let node = descendant(tree, "xlsx-open-link-0").expect("external link control");
            assert!(matches!(node.component, Component::Button(_)));
            let binding = node.bindings.iter().find(|binding| binding.trigger == semio_plugin::Trigger::Activate).unwrap();
            assert_eq!(binding.action.scope.as_str(), controller);
            assert_eq!(binding.action.name.as_str(), crate::worksheet_pin::open_link::ACTION);
            let payload = semio_framework_value::DslValue::from(serde_json::to_value(&binding.args).unwrap());
            let intent = crate::worksheet_pin::open_link::parse(Some(&payload)).unwrap();
            assert_eq!((intent.instance, intent.window.as_str(), intent.source.as_str()), (17, "fixture-grid", "A1"));
            assert_eq!(intent.revision_bytes(), Some([0x2a; 32]));
            assert!(descendant(tree, "xlsx-open-link-1").is_none());
            assert!(descendant(tree, "xlsx-open-link-2").is_none());
        });
    }
}

/// 📝️ Resolves only the visible worksheet's own note part and paints localized plain text.
#[test]
fn viewer_discloses_visible_legacy_notes_from_owned_parts() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
        construction::build_minimal_xlsx, snapshot::{XlsxSheet, XlsxWorkbook, XlsxXmlPart},
    };
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    use semio_s_artifact_stdio_zip::opc::{OpcRelationship, OpcTargetMode};

    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut document = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }],
        ..Default::default()
    });
    let owner = "xl/worksheets/sheet1.xml";
    document.xml_part_mut(owner).unwrap().document = xml_document_from_text(concat!(
        r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">"#,
        r#"<cols><col min="2" max="2" hidden="1"/></cols>"#,
        r#"<sheetData><row r="1"><c r="A1"><v>11</v></c><c r="B1"><v>22</v></c></row></sheetData></worksheet>"#,
    )).unwrap();
    document.xml_parts.push(XlsxXmlPart {
        path: "xl/comments/note.xml".into(),
        content_type: "application/vnd.openxmlformats-officedocument.spreadsheetml.comments+xml".into(),
        document: xml_document_from_text(concat!(
            r#"<comments xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><authors><author>Ari</author></authors>"#,
            r#"<commentList><comment ref="A1" authorId="0"><text><r><t>Check</t></r><r><t xml:space="preserve"> subtotal</t></r></text></comment>"#,
            r#"<comment ref="B1" authorId="0"><text><t>hidden</t></text></comment></commentList></comments>"#,
        )).unwrap(),
    });
    document.opc.relationships.replace_owner(owner.into(), vec![OpcRelationship {
        id: "rIdNotes".into(),
        rel_type: "http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments".into(),
        target: "../comments/note.xml".into(),
        target_mode: OpcTargetMode::Internal,
    }]);

    for (locale, expected) in [(Locale::En, "Note at A1 by Ari · Check subtotal"), (Locale::De, "Notiz bei A1 von Ari · Check subtotal")] {
        let grid = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(grid), |tree| {
            let node = descendant(tree, "xlsx-note-caption-0").unwrap();
            let Component::Text(text) = &node.component else { panic!("note text"); };
            assert_eq!(text.value.0.as_str(), expected);
            assert!(descendant(tree, "xlsx-note-caption-1").is_none());
        });
    }
}

/// 💬️ Resolves comment threads and display names from their distinct OPC owners.
#[test]
fn viewer_discloses_threaded_comments_and_replies_at_visible_cells() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
        construction::build_minimal_xlsx, snapshot::{XlsxSheet, XlsxWorkbook, XlsxXmlPart},
    };
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    use semio_s_artifact_stdio_zip::opc::{OpcRelationship, OpcTargetMode};

    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut document = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }],
        ..Default::default()
    });
    let owner = "xl/worksheets/sheet1.xml";
    document.xml_part_mut(owner).unwrap().document = xml_document_from_text(concat!(
        r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">"#,
        r#"<cols><col min="2" max="2" hidden="1"/></cols>"#,
        r#"<sheetData><row r="1"><c r="A1"><v>11</v></c><c r="B1"><v>22</v></c></row></sheetData></worksheet>"#,
    )).unwrap();
    let author = "{00000000-0000-0000-0000-0000000000A1}";
    let root = "{00000000-0000-0000-0000-000000000001}";
    let reply = "{00000000-0000-0000-0000-000000000002}";
    let hidden = "{00000000-0000-0000-0000-000000000003}";
    let namespace = "http://schemas.microsoft.com/office/spreadsheetml/2018/threadedcomments";
    let threads = format!(concat!(
        r#"<ThreadedComments xmlns="{namespace}">"#,
        r#"<threadedComment id="{root}" personId="{author}" ref="A1" done="1"><text>Review totals</text></threadedComment>"#,
        r#"<threadedComment id="{reply}" personId="{author}" parentId="{root}"><text>Confirmed</text></threadedComment>"#,
        r#"<threadedComment id="{hidden}" personId="{author}" ref="B1"><text>hidden</text></threadedComment></ThreadedComments>"#,
    ), namespace = namespace, root = root, author = author, reply = reply, hidden = hidden);
    let people = format!(r#"<personList xmlns="{namespace}"><person id="{author}" displayName="Ari" userId="opaque" providerId="example"/></personList>"#);
    for (path, content_type, xml) in [
        ("xl/threadedComments/thread.xml", "application/vnd.ms-excel.threadedcomments+xml", threads),
        ("xl/persons/person.xml", "application/vnd.ms-excel.person+xml", people),
    ] {
        document.xml_parts.push(XlsxXmlPart { path: path.into(), content_type: content_type.into(), document: xml_document_from_text(&xml).unwrap() });
    }

    document.opc.relationships.replace_owner(owner.into(), vec![OpcRelationship {
        id: "rIdThreads".into(),
        rel_type: "http://schemas.microsoft.com/office/2017/10/relationships/threadedComment".into(),
        target: "../threadedComments/thread.xml".into(),
        target_mode: OpcTargetMode::Internal,
    }]);
    let owner = document.workbook_part_path().unwrap();
    let mut relationships = document.opc.relationships_for(&owner).to_vec();
    relationships.push(OpcRelationship {
        id: "rIdPersons".into(),
        rel_type: "http://schemas.microsoft.com/office/2017/10/relationships/person".into(),
        target: "persons/person.xml".into(),
        target_mode: OpcTargetMode::Internal,
    });
    document.opc.relationships.replace_owner(owner, relationships);

    for (locale, expected) in [
        (Locale::En, ["Resolved comment at A1 by Ari · Review totals", "Reply at A1 by Ari · Confirmed"]),
        (Locale::De, ["Erledigter Kommentar bei A1 von Ari · Review totals", "Antwort bei A1 von Ari · Confirmed"]),
    ] {
        let grid = render(&document, locale, &TreeWindows::unhosted()).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(grid), |tree| {
            for (index, caption) in expected.iter().enumerate() {
                let node = descendant(tree, &format!("xlsx-note-caption-{index}")).unwrap();
                let Component::Text(text) = &node.component else { panic!("thread text"); };
                assert_eq!(text.value.0.as_str(), *caption);
            }
            assert!(descendant(tree, "xlsx-note-caption-2").is_none());
        });
    }
}

/// 🎨️ Resolves only requested physical styles across distant and overlapping ranges.
#[test]
fn viewer_inherits_styles_only_for_selected_physical_columns() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../../../../../🧬️schema/💡️inferences/🔢️number-format/🎨️inherited-style/sparse-column-styles.json")).unwrap();
    for case in fixture {
        let namespace = if case["strict"] == true { "http://purl.oclc.org/ooxml/spreadsheetml/main" } else { "http://schemas.openxmlformats.org/spreadsheetml/2006/main" };
        let definitions: Vec<[usize; 3]> = serde_json::from_value(case["definitions"].clone()).unwrap();
        let definitions = definitions.into_iter().map(|[min, max, style]| format!("<col min=\"{min}\" max=\"{max}\" style=\"{style}\"/>")).collect::<String>();
        let text = format!("<worksheet xmlns=\"{namespace}\"><cols>{definitions}</cols></worksheet>");
        let root = xml_document_from_text(&text).unwrap().root.unwrap();
        let columns: Vec<usize> = serde_json::from_value(case["columns"].clone()).unwrap();
        let expected: Vec<(u32, usize)> = serde_json::from_value(case["expected"].clone()).unwrap();
        let styles = inherited_style::selected_columns(&root, &columns).into_iter().collect::<Vec<_>>();
        assert_eq!(styles, expected, "{}", case["name"]);
    }
}

/// 👁 Keeps hidden-axis cells out of the preview while preserving authored row numbers and frozen bands.
#[test]
fn viewer_compacts_hidden_axes_before_rendering_frozen_cells() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
        construction::build_minimal_xlsx, inferences::workbook::project_worksheet_index, snapshot::{XlsxSheet, XlsxWorkbook},
    };
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;

    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧬️schema/💡️inferences/📘️workbook/hidden-axis-viewer.json")).unwrap();
    let mut document = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }],
        ..Default::default()
    });
    document.xml_part_mut("xl/worksheets/sheet1.xml").unwrap().document = xml_document_from_text(fixture["xml"].as_str().unwrap()).unwrap();
    let index = project_worksheet_index(&document).unwrap();
    let key = crate::worksheet_pin::windows::viewer_grid_key(&index[0].0);
    for locale in [Locale::En, Locale::De] {
        let grid = render_indexed(&document, locale, &TreeWindows::unhosted(), &index, Some(0)).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(grid), |tree| {
            let table = descendant(tree, &key).unwrap();
            let Component::Table(props) = &table.component else { panic!("table"); };
            assert_eq!((props.frozen_rows, props.frozen_columns), (Some(1), Some(1)));
            assert_eq!(props.row_headers, Some(true));
            let columns: Vec<_> = props.columns.iter().map(|label| label.0.as_str()).collect();
            let expected = fixture["columns"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>();
            assert_eq!(columns, expected);
            let labels = fixture["rows"].as_array().unwrap().iter().map(|value| format!("{key}-row-{}", value.as_u64().unwrap())).collect::<Vec<_>>();
            assert_eq!(table.children.iter().map(|child| child.key.as_str()).collect::<Vec<_>>(), labels.iter().map(String::as_str).collect::<Vec<_>>());
            for (index, row) in table.children.iter().enumerate() {
                let Component::TableRow(row_props) = &row.component else { panic!("row"); };
                let expected_header = fixture["rows"][index].as_u64().unwrap().to_string();
                assert_eq!(row_props.header.as_ref().map(|header| header.0.as_str()), Some(expected_header.as_str()));
                let expected = fixture["cells"][index].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>();
                assert_eq!(row_props.cells.iter().map(|text| text.as_str()).collect::<Vec<_>>(), expected);
                let addresses = fixture["cellDescriptions"][index].as_array().unwrap().iter().map(|value| value.as_str()).collect::<Vec<_>>();
                let descriptions = row.children.iter().map(|cell| cell.accessibility.description.as_ref().map(|label| label.0.as_str())).collect::<Vec<_>>();
                assert_eq!(descriptions, addresses);
            }
        });
    }
}
