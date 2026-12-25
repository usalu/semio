use super::*;
use semio_plugin::{plugin_app_close_prelude::UiMap, Component, Trigger};

fn descendants<'a>(node: &'a BuiltNode, out: &mut Vec<&'a BuiltNode>) {
    out.push(node);
    for child in &node.children {
        descendants(child, out);
    }
}

fn argument_number(arguments: &UiMap, name: &str) -> Option<f64> {
    arguments.iter().find_map(|(key, value)| (key.as_str() == name).then_some(value)).and_then(|value| match value {
        UiValue::Number(value) => Some(value),
        _ => None,
    })
}

#[semio_framework_async_macros::async_test]
async fn definition_declares_a_table_window() {
    let def = definition();
    assert_eq!(def.id, WINDOW_KIND_ID);
    assert_eq!(def.body_key, BODY_KEY);
}

#[semio_framework_async_macros::async_test]
async fn neutral_sparse_blank_and_formula_cases_render_as_real_editable_grids() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSheet;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxWorkbook;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/📊️sheet-grid/🔣️.json")).expect("third-party JSON parser reads neutral grid fixture");
    for case in fixture["cases"].as_array().unwrap() {
        let cells = case["cells"]
            .as_array()
            .unwrap()
            .iter()
            .map(|cell| XlsxCell {
                row: cell["row"].as_u64().unwrap() as u32,
                col: cell["column"].as_u64().unwrap() as u32,
                value: semio_framework_pack_json::from_json_str::<XlsxCellValue>(&cell["value"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap(),
            })
            .collect();
        let sheet_name = case["sheetName"].as_str().unwrap();
        let document = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: sheet_name.into(), cells }], ..Default::default() });
        let node = render(&document, Locale::En, &TreeWindows::unhosted(), semio_plugin::UiPublicationRevision(23)).expect("grid render");
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
            let mut nodes = Vec::new();
            descendants(node, &mut nodes);
            assert!(!nodes.iter().flat_map(|node| node.bindings.iter()).any(|binding| binding.action.name.as_str() == "create-array-formula"));
            let table = nodes.iter().find(|node| matches!(node.component, Component::Table(_))).expect("materialized sheet table");
            let Component::Table(props) = &table.component else { unreachable!() };
            assert_eq!(props.window.map(|window| window.total), Some(case["expectedEditorRows"].as_u64().unwrap() as u32), "{} row extent", case["id"]);
            assert_eq!(props.column_window.map(|window| window.total), Some(case["expectedEditorColumns"].as_u64().unwrap() as u32), "{} column extent", case["id"]);
            assert_eq!(props.columns[0].0.as_str(), "A");
            let vacancy = &case["vacancy"];
            let vacancy_input = nodes
                .iter()
                .filter_map(|node| {
                    let Component::Input(props) = &node.component else { return None };
                    let binding = node.bindings.iter().find(|binding| binding.trigger == Trigger::Commit)?;
                    let Some(UiValue::Map(arguments)) = &binding.args else { return None };
                    (argument_number(arguments, "row") == vacancy["row"].as_f64() && argument_number(arguments, "column") == vacancy["column"].as_f64()).then_some((props, binding, arguments))
                })
                .next()
                .expect("fixture vacancy is a rendered editable cell");
            assert_eq!(vacancy_input.0.value.as_str(), "");
            assert_eq!(vacancy_input.1.action.scope.as_str(), BASE_CONTROLLER_ID);
            assert_eq!(vacancy_input.1.action.name.as_str(), "set-cell");
            let expected_revision = xlsx_worksheet_address(&document, sheet_name).unwrap().revision;
            assert!(matches!(vacancy_input.2.iter().find_map(|(key, value)| (key.as_str() == "revision").then_some(value)), Some(UiValue::Text(value)) if value.as_str() == expected_revision));
            if let Some(formula) = case["formulaDraft"].as_str() {
                assert!(nodes.iter().any(|node| matches!(&node.component, Component::Input(props) if props.value.as_str() == formula)));
            }
        });
    }
}

fn array_selection_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🧮️array-selection/🔣️.json")).expect("third-party JSON parser reads the array selection fixture")
}

#[semio_framework_async_macros::async_test]
async fn picked_cells_bound_the_array_range_of_their_worksheet() {
    let fixture = array_selection_fixture();
    for case in fixture["ranges"].as_array().unwrap() {
        let selected: Vec<String> = case["selected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect();
        let range = crate::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::selected_range(fixture["sheetId"].as_str().unwrap(), &selected);
        assert_eq!(range.as_deref(), case["expected"].as_str(), "{}", case["id"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn array_line_follows_the_tool_and_authors_the_command_from_the_picked_range() {
    use crate::editor::xlsx::standards::v_ecma_376::subsets::base::{clipboard::selected_range, xlsx_array_create_fields, xlsx_cell_command_from_action, XlsxEditorCommand};
    let fixture = array_selection_fixture();
    let (window, sheet_id, sheet) = (fixture["window"].as_str().unwrap(), fixture["sheetId"].as_str().unwrap(), fixture["sheetName"].as_str().unwrap());
    for case in fixture["engagements"].as_array().unwrap() {
        let selected: Vec<String> = case["selected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect();
        let range = selected_range(sheet_id, &selected);
        let locale = if case["locale"] == "de" { Locale::De } else { Locale::En };
        let engagement = array_engagement(case["tool"].as_str(), window, sheet_id, sheet, range.as_deref(), locale, BASE_CONTROLLER_ID);
        if case["engagement"] == false {
            assert!(engagement.is_none(), "{}", case["id"]);
            continue;
        }
        let engagement = engagement.unwrap_or_else(|| panic!("{} offers the array line", case["id"]));
        match case["status"].as_str() {
            Some(text) => {
                assert!(engagement.input.is_none(), "{}", case["id"]);
                assert_eq!(engagement.status.unwrap().iter().map(|status| status.text.as_str()).collect::<Vec<_>>(), [text], "{}", case["id"]);
            }
            None => {
                assert!(engagement.status.is_none(), "{}", case["id"]);
                let input = engagement.input.unwrap();
                assert_eq!(input.id.as_deref(), Some(format!("xlsx-array/{window}/{sheet_id}").as_str()));
                assert_eq!(input.placeholder.as_deref(), case["placeholder"].as_str(), "{}", case["id"]);
                let action = input.on_submit.unwrap();
                assert_eq!((action.action.as_str(), action.controller_id.as_str()), (CREATE_ARRAY_FORMULA, BASE_CONTROLLER_ID));
                let bound = semio_plugin::DslValue::object([("sheetName".into(), semio_plugin::DslValue::String(sheet.into())), ("range".into(), semio_plugin::DslValue::String(case["args"]["range"].as_str().unwrap().into()))]);
                assert_eq!(action.args, Some(bound), "{}", case["id"]);
                let formula = case["formula"].as_str().unwrap();
                let submitted = semio_plugin::DslValue::object([("sheetName".into(), semio_plugin::DslValue::String(sheet.into())), ("range".into(), semio_plugin::DslValue::String(case["args"]["range"].as_str().unwrap().into())), ("value".into(), semio_plugin::DslValue::String(formula.into()))]);
                assert_eq!(xlsx_cell_command_from_action(CREATE_ARRAY_FORMULA, Some(&submitted)).unwrap(), XlsxEditorCommand::CreateArrayFormula { sheet_name: sheet.into(), range: case["args"]["range"].as_str().unwrap().into(), value: formula.into() }, "{}", case["id"]);
                xlsx_array_create_fields(case["args"]["range"].as_str().unwrap(), formula, None).unwrap_or_else(|fault| panic!("{}: the authored range is refused: {fault:?}", case["id"]));
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn cell_selection_and_sheet_navigation_refresh_the_array_line() {
    use semio_plugin::kernel::UiDirtyScope;
    use semio_plugin::InteractionVerb::{ClearSelection, Select};
    let Some(UiDirtyScope::Partial { engagements, window_bodies, .. }) = worksheet_interaction_scope(Select, &[crate::worksheet_pin::SHEETS_DOMAIN]) else { panic!("sheet selection scope") };
    assert!(engagements && window_bodies.contains(&BODY_KEY.into()));
    let Some(UiDirtyScope::Partial { engagements, window_bodies, .. }) = worksheet_interaction_scope(Select, &[CELLS_DOMAIN]) else { panic!("cell selection scope") };
    assert!(engagements && window_bodies.is_empty());
    assert!(worksheet_interaction_scope(semio_plugin::InteractionVerb::Hover, &[CELLS_DOMAIN]).is_none());
    assert!(worksheet_interaction_scope(Select, &["artifact-tree"]).is_none());
    assert_eq!(worksheet_interaction_scope(ClearSelection, &[crate::worksheet_pin::SHEETS_DOMAIN, CELLS_DOMAIN]), Some(UiDirtyScope::Full));
}

#[semio_framework_async_macros::async_test]
async fn cell_edits_are_palette_hidden_app_commands_and_the_grid_declares_no_actions() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let definition = crate::editor::xlsx::standards::v_ecma_376::subsets::base::create_xlsx_editor();
    assert!(self::definition().actions.is_empty());
    for (id, args) in [(SET_CELL, vec!["sheetName", "row", "column", "revision", "value", "locale"]), (SET_ARRAY_FORMULA, vec!["sheetName", "row", "column", "revision", "value", "locale", "range"]), (CREATE_ARRAY_FORMULA, vec!["sheetName", "range", "value"])] {
        let command = definition.commands.iter().find(|command| command.id == id).unwrap_or_else(|| panic!("{id} is an app command"));
        assert_eq!((command.category.as_str(), command.kind, command.in_palette), ("document", semio_plugin::ActionKind::Mutation, false), "{id}");
        assert_eq!(command.args.iter().map(|arg| arg.id.as_str()).collect::<Vec<_>>(), args, "{id}");
        assert_eq!(command.semantics.execution.interactive_job, semio_plugin::InteractiveJobClassification::Migrated, "{id}");
    }
    let tools: Vec<_> = definition.tools.iter().map(|tool| (tool.id.as_str(), tool.icon_id.as_str(), tool.keys.as_deref())).collect();
    assert_eq!(tools, [("selectCells", "mouse-pointer", Some("v")), ("arrayFormula", "sigma", Some("a"))]);
    assert_eq!(definition.modes[0].tools.iter().map(|tool| tool.as_str()).collect::<Vec<_>>(), ["selectCells", "arrayFormula"]);
}

#[semio_framework_async_macros::async_test]
async fn german_grid_localizes_axes_without_rewriting_column_coordinates() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSheet;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxWorkbook;
    let document = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Leer".into(), cells: Vec::new() }], ..Default::default() });
    let node = render(&document, Locale::De, &TreeWindows::unhosted(), semio_plugin::UiPublicationRevision(23)).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
        let mut nodes = Vec::new();
        descendants(node, &mut nodes);
        let table = nodes.iter().find(|node| matches!(node.component, Component::Table(_))).unwrap();
        let Component::Table(props) = &table.component else { unreachable!() };
        assert_eq!(props.column_label.as_ref().map(|label| label.0.as_str()), Some("Spalte"));
        assert_eq!(props.columns[0].0.as_str(), "A");
    });
}

fn grid_shape_under_requests(rows: u32, requested: &[(&str, u32)]) -> (usize, usize, usize) {
    use semio_plugin::{TreeWindowRequest, ViewModel};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook};
    let cells = (1..=rows).flat_map(|row| (0..3).map(move |col| XlsxCell { row, col, value: XlsxCellValue::InlineString(format!("v{row}-{col}")) })).collect();
    let document = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Big".into(), cells }], ..Default::default() });
    let key = |name: &str| match name {
        "grid" => "xlsx-sheet-0-grid".to_owned(),
        _ => "xlsx-sheet-0-grid.columns".to_owned(),
    };
    let view = ViewModel {
        tree_windows: requested.iter().map(|(name, rows)| TreeWindowRequest { body_key: BODY_KEY.into(), node_key: key(name), open: Some(true), offset: 0, rows: *rows }).collect(),
        ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native)
    };
    let windows = TreeWindows::for_body(&view, BODY_KEY);
    let node = render(&document, Locale::En, &windows, semio_plugin::UiPublicationRevision(23)).expect("grid render");
    let mut result = (0, 0, 0);
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
        let mut nodes = Vec::new();
        descendants(node, &mut nodes);
        let table = nodes.iter().find(|node| matches!(node.component, Component::Table(_)));
        result = (node.children.len(), nodes.len(), table.map_or(0, |table| table.children.len()));
    });
    result
}

#[semio_framework_async_macros::async_test]
async fn deep_window_requests_never_starve_their_unrequested_ancestors_of_rows() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for rows in [38, 40, 51, 200] {
        for requested in [vec![], vec![("grid", 90), ("cols", 8)], vec![("grid", 120), ("cols", 14)], vec![("grid", 128), ("cols", 16)]] {
            let (sections, nodes, grid_rows) = grid_shape_under_requests(rows, &requested);
            assert!(sections > 0, "{rows} rows, {requested:?}: the grid stays mounted");
            assert!(grid_rows > 0 && nodes > 1 + grid_rows, "{rows} rows, {requested:?}: the grid keeps a bounded non-empty window");
        }
    }
}

/// 🔎️ Mounted progress renders the registered cancellation action with lossless identity.
#[semio_framework_async_macros::async_test]
async fn activity_renders_exact_cancellation_identity() {
    use crate::editor::xlsx::standards::v_ecma_376::subsets::base::activity;
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/📊️sheet-grid/🔣️.json")).unwrap();
    let fixture = &fixture["operationProgress"];
    let operation = semio_plugin::ArtifactOperationProgress {
        tool_id: "create-array-formula".into(), actor: "local".into(),
        app_instance_id: 1, window_id: None, operation_id: fixture["operationId"].as_u64().unwrap(),
        generation: fixture["generation"].as_u64().unwrap(), label: LocalizedLabel::native("Create array formula", "Matrixformel erstellen"),
        completed_units: 2, total_units: None, cancelling: false,
    };
    let tree = activity::render(&[operation], BASE_CONTROLLER_ID, Locale::De).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(tree, |node| {
        let mut nodes = Vec::new();
        descendants(node, &mut nodes);
        let binding = nodes.iter().flat_map(|node| node.bindings.iter()).find(|binding| binding.action.name.as_str() == "cancelTypedOperation").unwrap();
        assert_eq!(binding.action.scope.as_str(), BASE_CONTROLLER_ID);
        assert_eq!(binding.trigger, Trigger::Activate);
        let Some(UiValue::Map(arguments)) = &binding.args else { panic!("cancellation arguments") };
        for (name, value) in arguments.iter() {
            assert!(matches!(value, UiValue::Text(text) if Some(text.as_str()) == fixture["arguments"][name.as_str()].as_str()));
        }
        assert_eq!(arguments.iter().count(), 2);
    });
}

const SHEET_WINDOWS_FIXTURE: &str = include_str!("../../../../../../../🧪️tests/🧫️fixtures/🪟️sheet-windows/🔣️.json");

#[semio_framework_async_macros::async_test]
async fn neutral_sheet_windows_separate_navigation_from_the_selected_grid() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxSheet, XlsxWorkbook};
    let fixture: serde_json::Value = serde_json::from_str(SHEET_WINDOWS_FIXTURE).unwrap();
    let sheets = fixture["sheets"].as_array().unwrap().iter().map(|name| XlsxSheet { name: name.as_str().unwrap().into(), cells: Vec::new() }).collect();
    let document = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook { sheets, ..Default::default() });
    assert_eq!(crate::worksheet_pin::windows::navigator_definition().id, fixture["navigatorKind"].as_str().unwrap());
    assert_eq!(definition().id, fixture["gridKind"].as_str().unwrap());
    let navigator = crate::worksheet_pin::windows::render_navigator(&document, &TreeWindows::unhosted(), BASE_CONTROLLER_ID, "Sheets").unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(navigator), |node| {
        let mut nodes = Vec::new();
        descendants(node, &mut nodes);
        assert!(!nodes.iter().any(|node| matches!(node.component, Component::Table(_))));
        let index = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(&document).unwrap();
        for (id, _) in &index { assert!(nodes.iter().any(|node| node.key.as_str() == id)); }
        assert!(nodes.iter().flat_map(|node| &node.bindings).any(|binding| binding.action.name.as_str() == "interactionSelect"));
    });
    let index = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(&document).unwrap();
    let grid = render_indexed(&document, Locale::En, &TreeWindows::unhosted(), BASE_CONTROLLER_ID, semio_plugin::UiPublicationRevision(23), &index, Some(1)).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(grid), |node| {
        let mut nodes = Vec::new();
        descendants(node, &mut nodes);
        assert_eq!(nodes.iter().filter(|node| matches!(node.component, Component::Table(_))).count(), 1);
        assert!(nodes.iter().flat_map(|node| &node.bindings).filter_map(|binding| match &binding.args { Some(UiValue::Map(args)) => Some(args), _ => None }).any(|args| args.iter().any(|(key, value)| key.as_str() == "sheetName" && matches!(value, UiValue::Text(name) if Some(name.as_str()) == fixture["selected"].as_str()))));
    });
}

#[semio_framework_async_macros::async_test]
async fn selected_sheet_projection_ignores_unrelated_worksheet_parts() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{inferences::workbook::{prepare_selected_worksheet, project_worksheet_index}, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}};
    let fixture: serde_json::Value = serde_json::from_str(SHEET_WINDOWS_FIXTURE).unwrap();
    let sheets = fixture["sheets"].as_array().unwrap().iter().map(|name| XlsxSheet { name: name.as_str().unwrap().into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::SharedString(0) }] }).collect();
    let mut document = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets, shared_strings: vec![fixture["selected"].as_str().unwrap().into()] });
    let index = project_worksheet_index(&document).unwrap();
    let selected = prepare_selected_worksheet(&document, &index[1].0).unwrap();
    let cells = selected.project_window(0..1, 0..1).unwrap();
    assert_eq!(selected.name, fixture["selected"].as_str().unwrap());
    assert_eq!(cells[0].value, XlsxCellValue::SharedString(0));
    assert_eq!(selected.shared_strings, vec![fixture["selected"].as_str().unwrap()]);
    let unrelated = document.worksheet_part_paths()[0].clone();
    document.xml_parts.retain(|part| part.path != unrelated);
    assert!(document.project_workbook().is_err());
    let selected = prepare_selected_worksheet(&document, &index[1].0).unwrap();
    assert_eq!(selected.project_window(0..1, 0..1).unwrap(), cells);
}
