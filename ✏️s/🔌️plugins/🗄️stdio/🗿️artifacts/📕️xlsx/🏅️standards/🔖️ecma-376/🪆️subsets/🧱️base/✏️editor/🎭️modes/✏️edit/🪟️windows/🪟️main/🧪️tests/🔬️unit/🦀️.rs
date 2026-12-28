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
async fn editor_seeds_selected_pane_with_authoritative_cell_revision() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction, inferences::workbook::project_worksheet_index, snapshot::{XlsxSheet, XlsxWorkbook}};
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_address;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧬️schema/💡️inferences/📘️workbook/bands-fixture.json")).unwrap();
    let mut document = construction::build_minimal_xlsx(XlsxWorkbook { sheets: ["First", "Second"].into_iter().map(|name| XlsxSheet { name: name.into(), cells: vec![] }).collect(), ..Default::default() });
    for (part, key) in [("xl/worksheets/sheet1.xml", "worksheetXml"), ("xl/worksheets/sheet2.xml", "scrolledWorksheetXml")] {
        document.xml_part_mut(part).unwrap().document = xml_document_from_text(fixture[key].as_str().unwrap()).unwrap();
    }
    let index = project_worksheet_index(&document).unwrap();
    let address = xlsx_cell_address(&document, "Second", 31, 30).unwrap();
    let node = render_indexed(&document, Locale::En, &TreeWindows::unhosted(), BASE_CONTROLLER_ID, semio_plugin::UiPublicationRevision(23), &index, Some(1), None).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
        let mut nodes = Vec::new();
        descendants(node, &mut nodes);
        let table = nodes.iter().find(|node| matches!(node.component, Component::Table(_))).unwrap();
        let Component::Table(props) = &table.component else { unreachable!() };
        assert_eq!((props.window.unwrap().offset, props.column_window.unwrap().offset), (30, 30));
        assert!(nodes.iter().flat_map(|node| node.bindings.iter()).any(|binding| {
            let Some(UiValue::Map(args)) = &binding.args else { return false };
            argument_number(args, "row") == Some(31.0) && argument_number(args, "column") == Some(30.0)
                && args.iter().any(|(key, value)| key.as_str() == "sheetName" && matches!(value, UiValue::Text(text) if text.as_str() == "Second"))
                && args.iter().any(|(key, value)| key.as_str() == "revision" && matches!(value, UiValue::Text(text) if text.as_str() == address.revision))
        }));
    });
}

#[semio_framework_async_macros::async_test]
async fn frozen_sheet_emits_absolute_cell_authority() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use semio_plugin::{TreeWindowRequest, ViewModel};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction, snapshot::{XlsxSheet, XlsxWorkbook}};
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_address;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧬️schema/💡️inferences/📘️workbook/bands-fixture.json")).unwrap();
    let mut document = construction::build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![] }], ..Default::default() });
    let worksheet = xlsx_worksheet_address(&document, "Sheet1").unwrap();
    document.xml_part_mut(&worksheet.part_path).unwrap().document = xml_document_from_text(fixture["worksheetXml"].as_str().unwrap()).unwrap();
    let view = ViewModel {
        tree_windows: vec![
            TreeWindowRequest { body_key: BODY_KEY.into(), node_key: "xlsx-sheet-rId1-grid".into(), open: Some(true), offset: 30, rows: 3 },
            TreeWindowRequest { body_key: BODY_KEY.into(), node_key: "xlsx-sheet-rId1-grid.columns".into(), open: Some(true), offset: 30, rows: 4 },
        ], ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native)
    };
    let node = render(&document, Locale::En, &TreeWindows::for_body(&view, BODY_KEY), semio_plugin::UiPublicationRevision(23)).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| {
        let mut nodes = Vec::new();
        descendants(node, &mut nodes);
        let table = nodes.iter().find(|node| matches!(node.component, Component::Table(_))).unwrap();
        let Component::Table(props) = &table.component else { unreachable!() };
        assert_eq!((props.frozen_rows, props.frozen_columns), (Some(1), Some(1)));
        assert_eq!(props.columns.iter().map(|label| label.0.as_str()).collect::<Vec<_>>(), ["A", "AE", "AF", "AG"]);
        for expected in fixture["cells"].as_array().unwrap() {
            let row = expected[0].as_u64().unwrap() as u32;
            let column = expected[1].as_u64().unwrap() as u32;
            let address = xlsx_cell_address(&document, "Sheet1", row, column).unwrap();
            let input = nodes.iter().find_map(|node| {
                let binding = node.bindings.iter().find(|binding| binding.trigger == Trigger::Commit)?;
                let Some(UiValue::Map(args)) = &binding.args else { return None };
                (argument_number(args, "row") == Some(row as f64) && argument_number(args, "column") == Some(column as f64)).then_some((node, args))
            }).unwrap();
            assert_eq!(input.0.key.as_str(), format!("cell-{column}"));
            assert!(input.1.iter().any(|(key, value)| key.as_str() == "revision" && matches!(value, UiValue::Text(text) if text.as_str() == address.revision)));
        }
        let worksheet = xlsx_worksheet_address(&document, "Sheet1").unwrap();
        assert!(nodes.iter().flat_map(|node| node.bindings.iter()).any(|binding| {
            let Some(UiValue::Map(args)) = &binding.args else { return false };
            argument_number(args, "row") == Some(32.0) && argument_number(args, "column") == Some(32.0) && args.iter().any(|(key, value)| key.as_str() == "revision" && matches!(value, UiValue::Text(text) if text.as_str() == worksheet.revision))
        }));
    });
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
                let bound = semio_plugin::DslValue::object([("sheetName".into(), semio_plugin::DslValue::String(sheet.into())), ("range".into(), semio_plugin::DslValue::String(case["args"]["range"].as_str().unwrap().into())), ("locale".into(), semio_plugin::DslValue::String(locale.as_str().into()))]);
                assert_eq!(action.args, Some(bound), "{}", case["id"]);
                let formula = case["formula"].as_str().unwrap();
                let submitted = semio_plugin::DslValue::object([("sheetName".into(), semio_plugin::DslValue::String(sheet.into())), ("range".into(), semio_plugin::DslValue::String(case["args"]["range"].as_str().unwrap().into())), ("value".into(), semio_plugin::DslValue::String(formula.into())), ("locale".into(), semio_plugin::DslValue::String(locale.as_str().into()))]);
                let canonical = case["canonical"].as_str().unwrap_or(formula);
                assert_eq!(xlsx_cell_command_from_action(CREATE_ARRAY_FORMULA, Some(&submitted)).unwrap(), XlsxEditorCommand::CreateArrayFormula { sheet_name: sheet.into(), range: case["args"]["range"].as_str().unwrap().into(), value: canonical.into() }, "{}", case["id"]);
                xlsx_array_create_fields(case["args"]["range"].as_str().unwrap(), canonical, None).unwrap_or_else(|fault| panic!("{}: the authored range is refused: {fault:?}", case["id"]));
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

#[test]
fn mixed_selection_domains_request_a_complete_refresh() {
    use semio_plugin::kernel::UiDirtyScope;
    use semio_plugin::InteractionVerb;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/interaction-scopes.json")).unwrap();
    for case in fixture.as_array().unwrap() {
        let verb = match case["verb"].as_str().unwrap() {
            "select" => InteractionVerb::Select,
            "clear" => InteractionVerb::ClearSelection,
            "select-all" => InteractionVerb::SelectAll,
            "hover" => InteractionVerb::Hover,
            _ => panic!("unknown fixture verb"),
        };
        let domains = case["domains"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>();
        let actual = match worksheet_interaction_scope(verb, &domains) {
            Some(UiDirtyScope::Full) => "full",
            Some(UiDirtyScope::Partial { engagements: true, window_bodies, .. }) if window_bodies.is_empty() => "engagements",
            Some(UiDirtyScope::Partial { engagements: true, window_bodies, .. }) if window_bodies.contains(&BODY_KEY.into()) && window_bodies.contains(&NAVIGATOR_BODY_KEY.into()) => "sheets",
            None => "none",
            _ => "unexpected",
        };
        assert_eq!(actual, case["scope"].as_str().unwrap(), "{case}");
    }
}

#[semio_framework_async_macros::async_test]
async fn cell_edits_are_palette_hidden_app_commands_and_the_grid_declares_no_actions() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let definition = crate::editor::xlsx::standards::v_ecma_376::subsets::base::create_xlsx_editor();
    assert!(self::definition().actions.is_empty());
    for (id, args) in [(SET_CELL, vec!["sheetName", "row", "column", "revision", "value", "locale"]), (SET_ARRAY_FORMULA, vec!["sheetName", "row", "column", "revision", "value", "locale", "range"]), (CREATE_ARRAY_FORMULA, vec!["sheetName", "range", "value", "locale"])] {
        let command = definition.commands.iter().find(|command| command.id == id).unwrap_or_else(|| panic!("{id} is an app command"));
        assert_eq!((command.category.as_str(), command.kind, command.in_palette), ("document", semio_plugin::ActionKind::Mutation, false), "{id}");
        assert_eq!(command.args.iter().map(|arg| arg.id.as_str()).collect::<Vec<_>>(), args, "{id}");
        assert_eq!(command.semantics.execution.interactive_job, semio_plugin::InteractiveJobClassification::Migrated, "{id}");
    }
    let find = definition.commands.iter().find(|command| command.id == "find-cells").expect("find command");
    assert_eq!((find.category.as_str(), find.kind, find.in_palette), ("view", semio_plugin::ActionKind::View, false));
    assert_eq!(find.args.iter().map(|arg| arg.id.as_str()).collect::<Vec<_>>(), ["sheetId", "sheetName", "value"]);
    assert_eq!(find.semantics.execution.interactive_job, semio_plugin::InteractiveJobClassification::Migrated);
    let goto = definition.commands.iter().find(|command| command.id == "go-to-cell").expect("go to cell command");
    assert_eq!((goto.category.as_str(), goto.kind, goto.in_palette), ("view", semio_plugin::ActionKind::View, false));
    assert_eq!(goto.args.iter().map(|arg| arg.id.as_str()).collect::<Vec<_>>(), ["sheetId", "sheetName", "value", "locale"]);
    assert_eq!(goto.semantics.execution.interactive_job, semio_plugin::InteractiveJobClassification::Migrated);
    let tools: Vec<_> = definition.tools.iter().map(|tool| (tool.id.as_str(), tool.icon_id.as_str(), tool.keys.as_deref())).collect();
    assert_eq!(tools, [("selectCells", "mouse-pointer", Some("v")), ("arrayFormula", "sigma", Some("a")), ("findCells", "search", None), ("goToCell", "crosshair", None)]);
    assert_eq!(definition.modes[0].tools.iter().map(|tool| tool.as_str()).collect::<Vec<_>>(), ["selectCells", "arrayFormula", "findCells", "goToCell"]);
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
        "grid" => "xlsx-sheet-rId1-grid".to_owned(),
        _ => "xlsx-sheet-rId1-grid.columns".to_owned(),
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
    let grid = render_indexed(&document, Locale::En, &TreeWindows::unhosted(), BASE_CONTROLLER_ID, semio_plugin::UiPublicationRevision(23), &index, Some(1), None).unwrap();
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

#[test]
fn editor_and_details_use_the_viewers_inherited_number_formats() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../👁️viewer/🧪️tests/🔬️unit/inherited-numbers.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let mut document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(include_bytes!("../../../../../../../🧪️tests/🧫️fixtures/🔢️number-format/openpyxl.xlsx")).unwrap();
        document.xml_part_mut("xl/styles.xml").unwrap().document = xml_document_from_text(r#"<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><numFmts count="1"><numFmt numFmtId="164" formatCode="0.00"/></numFmts><cellXfs count="2"><xf numFmtId="0"/><xf numFmtId="164"/></cellXfs></styleSheet>"#).unwrap();
        let cols = if case["columnStyle"] == true { r#"<cols><col min="1" max="1" style="1"/></cols>"# } else { "" };
        let row = if case["rowStyle"] == true {
            format!(r#" s="{}" customFormat="{}""#, case["rowIndex"].as_u64().unwrap_or(1), if case["rowCustom"] == false { 0 } else { 1 })
        } else {
            String::new()
        };
        let cell = case["explicitStyle"].as_u64().map(|style| format!(r#" s="{style}""#)).unwrap_or_default();
        let number = case["value"].as_f64().unwrap();
        let expected = case["expected"].as_str().unwrap();
        document.xml_part_mut("xl/worksheets/sheet1.xml").unwrap().document = xml_document_from_text(&format!(
            r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">{cols}<sheetData><row r="1"{row}><c r="A1"{cell}><v>{number}</v></c></row></sheetData></worksheet>"#
        )).unwrap();
        let sheets = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index(&document).unwrap();
        let format = number_format::project_cell_number_format(&document, &sheets[0].1, 1, 0).unwrap().unwrap();
        assert_eq!(format.format_id, if expected == number.to_string() { 0 } else { 164 });
        assert!(number_format::project_cell_number_format(&document, &sheets[0].1, 1, 1).unwrap().is_none());
        for locale in [Locale::En, Locale::De] {
            let node = render(&document, locale, &TreeWindows::unhosted(), semio_plugin::UiPublicationRevision(1)).unwrap();
            let expected = if locale == Locale::De { expected.replace('.', ",") } else { expected.into() };
            let draft = if locale == Locale::De { number.to_string().replace('.', ",") } else { number.to_string() };
            semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |table| {
                let row = &table.children[0];
                let Component::TableRow(props) = &row.component else { panic!("expected grid row") };
                assert_eq!(props.cells[0].as_str(), expected);
                let Component::Input(input) = &row.children[0].component else { panic!("expected editable cell") };
                assert_eq!(input.value.as_str(), draft);
            });
        }
    }
}

#[test]
fn a_cell_navigation_target_expands_the_sparse_viewport_without_exceeding_excel() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🔎️find/🧪️tests/🔬️unit/goto.json")).unwrap();
    for case in fixture["viewport"].as_array().unwrap() {
        let point = |key| (case[key][0].as_u64().unwrap() as u32, case[key][1].as_u64().unwrap() as u32);
        let expected = point("expected");
        assert_eq!(grid_extent(point("used"), Some(point("target"))), (expected.0 as usize, expected.1 as usize));
    }
}

#[test]
fn worksheet_used_end_includes_sparse_values_formulas_and_formats() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/used-end.json")).unwrap();
    let input = include_bytes!("../../../../../../../🧪️tests/🧫️fixtures/🔢️number-format/openpyxl.xlsx");
    for case in fixture.as_array().unwrap() {
        let mut document = crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx(input).unwrap();
        let mut rows = std::collections::BTreeMap::<u64, String>::new();
        for cell in case["cells"].as_array().unwrap() {
            let reference = cell["ref"].as_str().unwrap();
            let digit = reference.find(|character: char| character.is_ascii_digit()).unwrap();
            let row = reference[digit..].parse().unwrap();
            let fragment = if let Some(value) = cell["value"].as_i64() {
                format!(r#"<c r="{reference}"><v>{value}</v></c>"#)
            } else if let Some(formula) = cell["formula"].as_str() {
                format!(r#"<c r="{reference}" t="str"><f>{formula}</f></c>"#)
            } else {
                assert_eq!(cell["style"], true);
                format!(r#"<c r="{reference}" s="1"/>"#)
            };
            rows.entry(row).or_default().push_str(&fragment);
        }
        let rows: String = rows.iter().map(|(row, cells)| format!(r#"<row r="{row}">{cells}</row>"#)).collect();
        document.xml_part_mut("xl/worksheets/sheet1.xml").unwrap().document = xml_document_from_text(&format!(
            r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>{rows}</sheetData></worksheet>"#
        )).unwrap();
        let index = project_worksheet_index(&document).unwrap();
        let grid = render_indexed(&document, Locale::En, &TreeWindows::unhosted(), BASE_CONTROLLER_ID, semio_plugin::UiPublicationRevision(1), &index, Some(0), None).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(grid), |table| {
            let Component::Table(props) = &table.component else { panic!("expected worksheet grid") };
            let target = props.keyboard_end.expect("authored worksheet keyboard endpoint");
            assert_eq!([u64::from(target.row), u64::from(target.column)], [case["point"][0].as_u64().unwrap(), case["point"][1].as_u64().unwrap()], "{case}");
        });
    }
}

#[test]
fn worksheet_grid_and_rows_follow_their_relationship_across_reorder() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
        construction::build_minimal_xlsx, inferences::workbook::project_worksheet_index,
        snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook},
    };
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/grid-identities.json")).unwrap();
    let sheets = fixture["sheets"].as_array().unwrap().iter().map(|sheet| XlsxSheet {
        name: sheet["name"].as_str().unwrap().into(),
        cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::InlineString(sheet["value"].as_str().unwrap().into()) }],
    }).collect();
    let document = build_minimal_xlsx(XlsxWorkbook { sheets, ..Default::default() });
    let index = project_worksheet_index(&document).unwrap();
    for order in ["original", "reordered"] {
        let ordered = fixture[order].as_array().unwrap().iter().map(|id| {
            index.iter().find(|(relationship, _)| Some(relationship.as_str()) == id.as_str()).unwrap().clone()
        }).collect::<Vec<_>>();
        for (position, (id, _)) in ordered.iter().enumerate() {
            let expected = fixture["sheets"].as_array().unwrap().iter().find(|sheet| sheet["id"].as_str() == Some(id.as_str())).unwrap();
            let node = render_indexed(&document, Locale::En, &TreeWindows::unhosted(), BASE_CONTROLLER_ID, semio_plugin::UiPublicationRevision(1), &ordered, Some(position), None).unwrap();
            semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |table| {
                assert_eq!(Some(table.key.as_str()), expected["editorGrid"].as_str());
                let first = &table.children[0];
                assert_eq!(Some(first.key.as_str()), expected["firstEditorRow"].as_str());
                let Component::Input(cell) = &first.children[0].component else { panic!("expected first cell") };
                assert_eq!(Some(cell.value.as_str()), expected["value"].as_str());
            });
        }
    }
}

#[test]
fn covered_merged_coordinates_have_no_edit_binding_or_hidden_value() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxSheet, XlsxWorkbook}};
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../📋️clipboard/🧪️tests/🧫️fixtures/merged-paste.json")).unwrap();
    let mut document = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: fixture["sheet"].as_str().unwrap().into(), cells: Vec::new() }],
        ..Default::default()
    });
    let part = document.worksheet_part_paths()[0].clone();
    let merge = fixture["merge"].as_str().unwrap();
    document.xml_part_mut(&part).unwrap().document = xml_document_from_text(&format!(
        r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="2"><c r="B2"><v>5</v></c><c r="C2"><v>999</v></c></row></sheetData><mergeCells><mergeCell ref="{merge}"/></mergeCells></worksheet>"#
    )).unwrap();
    let tree = render(&document, Locale::En, &TreeWindows::unhosted(), semio_plugin::UiPublicationRevision(1)).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree), |table| {
        let Component::TableRow(row) = &table.children[1].component else { panic!("expected second row") };
        assert_eq!(row.cells[1].as_str(), "5");
        assert_eq!(row.cells[2].as_str(), "");
        let mut nodes = Vec::new();
        descendants(table, &mut nodes);
        let editable = nodes.iter().flat_map(|node| &node.bindings).filter_map(|binding| match &binding.args {
            Some(UiValue::Map(args)) if binding.trigger == Trigger::Commit => Some((argument_number(args, "row")?, argument_number(args, "column")?)),
            _ => None,
        }).collect::<Vec<_>>();
        assert!(editable.contains(&(2.0, 1.0)));
        assert!(!editable.contains(&(2.0, 2.0)));
        assert!(!editable.contains(&(3.0, 2.0)));
    });
}


#[test]
fn editable_grid_compacts_hidden_axes_and_keeps_physical_edit_authority() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction, snapshot::{XlsxSheet, XlsxWorkbook}};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧬️schema/💡️inferences/📘️workbook/hidden-axis-viewer.json")).unwrap();
    let mut document = construction::build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![] }], ..Default::default() });
    let worksheet = xlsx_worksheet_address(&document, "Sheet1").unwrap();
    document.xml_part_mut(&worksheet.part_path).unwrap().document = xml_document_from_text(fixture["xml"].as_str().unwrap()).unwrap();
    let node = render(&document, Locale::En, &TreeWindows::unhosted(), semio_plugin::UiPublicationRevision(23)).unwrap();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |tree| {
        let mut nodes = Vec::new(); descendants(tree, &mut nodes);
        let table = nodes.iter().find(|node| matches!(node.component, Component::Table(_))).unwrap();
        let Component::Table(props) = &table.component else { unreachable!() };
        assert_eq!((props.frozen_rows, props.frozen_columns), (Some(1), Some(1)));
        assert_eq!(props.row_headers, Some(true));
        for (row, expected) in table.children.iter().take(2).zip(["1", "3"]) {
            let Component::TableRow(row) = &row.component else { panic!("row") };
            assert_eq!(row.header.as_ref().map(|header| header.0.as_str()), Some(expected));
        }
        assert_eq!(props.columns.iter().take(3).map(|label| label.0.as_str()).collect::<Vec<_>>(), ["A", "C", "D"]);
        assert!(table.children.iter().any(|row| row.key.as_str().ends_with("-row-3")));
        assert!(!table.children.iter().any(|row| row.key.as_str().ends_with("-row-2")));
        let mut coordinates = Vec::new();
        for node in &nodes {
            for binding in &node.bindings {
                if binding.trigger != Trigger::Commit { continue; }
                let Some(UiValue::Map(args)) = &binding.args else { continue };
                if let (Some(row), Some(column)) = (argument_number(args, "row"), argument_number(args, "column")) { coordinates.push((row as u32, column as u32)); }
            }
        }
        assert!(coordinates.contains(&(3, 2)));
        assert!(!coordinates.iter().any(|&(row, column)| row == 2 || column == 1));
        assert_eq!(props.keyboard_end.as_ref().map(|end| (end.row, end.column)), Some((1, 1)));
    });
}
