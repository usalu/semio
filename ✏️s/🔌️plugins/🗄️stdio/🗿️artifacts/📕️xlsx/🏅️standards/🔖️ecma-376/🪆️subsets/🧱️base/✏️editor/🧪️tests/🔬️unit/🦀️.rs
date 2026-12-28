//! 🧪 Editor and original command laws against the Base XLSX package.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::*;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::windows::main;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::remove_cell;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::{xlsx_cell_address, xlsx_cell_vacancy_address};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::insert_cell;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::create_array_formula::CreateArrayFormula;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::set_cell;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxSheet, XlsxWorkbook};
use semio_plugin::ArtifactEditor;
use semio_plugin::Editor;
use semio_ui_locale::Locale;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::apply_xlsx_mutation;

fn xlsx_set_cell_emit(snapshot: &XlsxSnapshot, command: &XlsxEditorCommand, locale: Option<Locale>) -> Result<semio_plugin::Emit<XlsxMutation>, semio_plugin::Fault> {
    xlsx_set_cell_command_emit(snapshot, command, locale, "stdio.xlsx")
}

#[test]
fn localized_formula_entry_and_display_round_trip_the_neutral_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/formula-notation.json")).unwrap();
    for case in fixture["entries"].as_array().unwrap() {
        let typed = case["typed"].as_str().unwrap();
        let locale = case["locale"].as_str().unwrap();
        let stored = case["stored"].as_str().unwrap();
        assert_eq!(xlsx_canonical_cell_text(typed, locale), format!("={stored}"), "{typed}");
        if locale == "de" {
            let value = XlsxCellValue::Formula { expr: stored.into(), cached: None };
            let displayed = render_xlsx_cell_value(&value, &[], Some(Locale::De));
            assert_eq!(displayed, case["shown"].as_str().unwrap_or(typed), "{stored}");
            assert_eq!(xlsx_canonical_cell_text(&displayed, locale), format!("={stored}"), "{displayed}");
        }
    }
    for (canonical, local) in fixture["microsoftGermanNames"].as_object().unwrap() {
        let typed = format!("={}()", local.as_str().unwrap());
        let expression = format!("{canonical}()");
        let expected = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::formula::workbook_storage_formula(&expression);
        assert_eq!(xlsx_canonical_cell_text(&typed, "de"), format!("={expected}"), "{typed}");
    }
}

#[test]
fn german_formula_action_saves_canonical_formula_for_an_independent_reader() {
    use calamine::Reader;
    use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(1.0) }] }], ..Default::default() });
    let revision = xlsx_cell_address(&snapshot, "Sheet1", 1, 0).unwrap().revision;
    let args = serde_json::json!({"sheetName":"Sheet1", "row":1, "column":0, "revision":revision, "value":"=SUMME(1;2)", "locale":"de"});
    let args = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(&args.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let command = XlsxEditor::command_from_action("set-cell", &mut Some(args), &mut None).unwrap();
    let SnapshotEditingCommand::Native(native) = command else { panic!("expected native edit") };
    let emit = xlsx_set_cell_emit(&snapshot, &native, None).unwrap();
    for mutation in emit.artifact_mutations { assert!(apply_xlsx_mutation(&mut snapshot, &mutation).messages().is_empty()); }
    let bytes = XlsxEditor::encode_natural_file(&snapshot).unwrap();
    let mut reader: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(reader.worksheet_formula("Sheet1").unwrap().get_value((0, 0)).map(String::as_str), Some("SUM(1,2)"));
}


#[test]
fn german_array_formula_action_saves_canonical_formula_for_calamine() {
    use calamine::Reader;
    use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🧫️fixtures/🧮️array-selection/🔣️.json")).unwrap();
    let case = fixture["engagements"].as_array().unwrap().iter().find(|row| row["id"] == "formula-for-the-picked-range-in-german").unwrap();
    let args = serde_json::json!({"sheetName":"Sheet 1", "range":case["args"]["range"], "value":case["formula"], "locale":"de"});
    let args = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(&args.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let command = XlsxEditor::command_from_action("create-array-formula", &mut Some(args), &mut None).unwrap();
    let SnapshotEditingCommand::Native(native) = command else { panic!("expected native edit") };
    let invariant = serde_json::json!({"sheetName":"Sheet 1", "range":"C3", "value":"=SUM(A1,A2)"});
    let invariant = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(&invariant.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert!(matches!(XlsxEditor::command_from_action("create-array-formula", &mut Some(invariant), &mut None).unwrap(), SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula { value, .. }) if value == "=SUM(A1,A2)"));
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet 1".into(), cells: Vec::new() }], ..Default::default() });
    for mutation in xlsx_set_cell_emit(&snapshot, &native, None).unwrap().artifact_mutations {
        assert!(apply_xlsx_mutation(&mut snapshot, &mutation).messages().is_empty());
    }
    let bytes = XlsxEditor::encode_natural_file(&snapshot).unwrap();
    let mut reader: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(reader.worksheet_formula("Sheet 1").unwrap().get_value((2, 2)).map(String::as_str), case["canonical"].as_str().map(|text| &text[1..]));
}

#[semio_framework_async_macros::async_test]
async fn array_creation_finish_uses_the_resolved_worksheet() {
    let snapshot = XlsxEditor::reference_birth().unwrap()().unwrap();
    let command = XlsxEditorCommand::CreateArrayFormula { sheet_name: "Sheet1".into(), range: "B2:B4".into(), value: "=1".into() };
    let worksheet = cell_address::xlsx_worksheet_address(&snapshot, "Sheet1").unwrap();
    let (bounds, formula) = xlsx_array_create_fields("B2:B4", "=1", None).unwrap();
    let finished = xlsx_array_create_finish(&snapshot, worksheet, bounds, formula, None).unwrap();
    let direct = xlsx_set_cell_command_emit(&snapshot, &command, None, "stdio.xlsx").unwrap();
    assert_eq!(finished.artifact_mutations, direct.artifact_mutations);
    assert!(xlsx_array_create_fields("invalid", "invalid", Some(Locale::De)).is_err());
    assert!(xlsx_array_create_fields("B2:B4", "invalid", Some(Locale::De)).is_err());
}

#[test]
fn array_authoring_faults_use_an_explicit_locale_or_their_code() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("array-fault-notices.json")).unwrap();
    for row in rows {
        let range = row["range"].as_str().unwrap();
        let formula = row["formula"].as_str().unwrap();
        let code = row["code"].as_str().unwrap();
        let (_, notice) = edit_rules::xlsx_edit_fault_notices().iter().find(|(id, _)| *id == code).expect(code);
        for (locale, key) in [(None, "code"), (Some(Locale::En), "en"), (Some(Locale::De), "de")] {
            let fault = xlsx_array_create_fields(range, formula, locale).expect_err(code);
            let expected = row[key].as_str().unwrap();
            assert_eq!(fault.message, expected);
            if let Some(locale) = locale {
                assert_eq!(notice.resolve(semio_ui_locale::Terminology::Native, locale).to_string(), expected);
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn create_xlsx_editor_builds_a_definition_for_the_editor_role() {
    let def = create_xlsx_editor();
    assert_eq!(def.role, semio_plugin::AppRole::Editor);
    assert_eq!(def.dialect, XLSX_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn new_workbook_provides_a_worksheet_readable_by_calamine() {
    use calamine::Reader;
    let snapshot = XlsxEditor::reference_birth().unwrap()().unwrap();
    let workbook = snapshot.project_workbook().unwrap();
    let bytes = XlsxEditor::encode_natural_file(&snapshot).unwrap();
    let reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(workbook.sheets.len(), 1);
    assert!(workbook.sheets[0].cells.is_empty());
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️sheet-grid/🔣️.json")).unwrap();
    let expected_name = fixture["newWorkbook"]["sheetName"].as_str().unwrap();
    assert_eq!(workbook.sheets[0].name, expected_name);
    assert_eq!(reference.sheet_names(), vec![expected_name.to_string()]);
}

#[semio_framework_async_macros::async_test]
async fn editor_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<XlsxEditor as ArtifactEditor>::DIALECT, XLSX_DIALECT);
}

#[semio_framework_async_macros::async_test]
async fn editor_declares_the_main_window() {
    let def = create_xlsx_editor();
    assert!(def.window_kinds.iter().any(|w| w.id == main::WINDOW_KIND_ID));
}

#[semio_framework_async_macros::async_test]
async fn render_value_resolves_shared_strings_and_exposes_editable_formula_source() {
    let strings = vec!["hello".to_string()];
    assert_eq!(render_xlsx_cell_value(&XlsxCellValue::SharedString(0), &strings, None), "hello");
    assert_eq!(render_xlsx_cell_value(&XlsxCellValue::SharedString(9), &strings, None), "#9");
    assert_eq!(render_xlsx_cell_value(&XlsxCellValue::Formula { expr: "SUM(A1:A2)".into(), cached: Some(Box::new(XlsxCellValue::Number(3.0))) }, &strings, None), "=SUM(A1:A2)");
    assert_eq!(render_xlsx_cell_value(&XlsxCellValue::Empty, &strings, None), "");
}

#[semio_framework_async_macros::async_test]
async fn parse_cell_value_detects_bool_and_number_before_falling_back_to_inline_string() {
    assert_eq!(parse_xlsx_cell_value("", None), XlsxCellValue::Empty);
    assert_eq!(parse_xlsx_cell_value("=SUM(A1:A2)", None), XlsxCellValue::Formula { expr: "SUM(A1:A2)".into(), cached: None });
    assert_eq!(parse_xlsx_cell_value("'=literal", None), XlsxCellValue::InlineString("=literal".into()));
    assert_eq!(parse_xlsx_cell_value("true", None), XlsxCellValue::Boolean(true));
    assert_eq!(parse_xlsx_cell_value("false", None), XlsxCellValue::Boolean(false));
    assert_eq!(parse_xlsx_cell_value("3.5", None), XlsxCellValue::Number(3.5));
    assert_eq!(parse_xlsx_cell_value("NaN", None), XlsxCellValue::InlineString("NaN".into()));
    assert_eq!(parse_xlsx_cell_value("hello", None), XlsxCellValue::InlineString("hello".into()));
}

#[semio_framework_async_macros::async_test]
async fn stable_cell_action_fixture_roundtrips_exact_text_through_parser_and_binary_codec() {
    const FIXTURE: &str = include_str!("../🧫️fixtures/📊️stable-cell-edit/🔣️.json");
    let oracle: serde_json::Value = serde_json::from_str(FIXTURE).expect("third-party JSON oracle parses the action fixture");
    let args = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(FIXTURE, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("DSL JSON parses the action fixture");
    let command = XlsxEditor::command_from_action("set-cell", &mut Some(args), &mut None).expect("stable cell action parses");
    let semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(native) = &command else { panic!("expected native command") };
    assert_eq!(
        native,
        &XlsxEditorCommand::SetCell {
            sheet_name: oracle["sheetName"].as_str().unwrap().to_string(),
            row: oracle["row"].as_u64().unwrap() as u32,
            column: oracle["column"].as_u64().unwrap() as u32,
            revision: oracle["revision"].as_str().unwrap().to_string(),
            value: oracle["value"].as_str().unwrap().to_string(),
        }
    );
    let encoded = protocol::OpBinary::encode_op(&command).expect("encode command");
    let decoded = <semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand<XlsxEditorCommand> as protocol::OpBinary>::decode_op(&encoded).expect("decode command");
    assert_eq!(decoded, command);
}

#[semio_framework_async_macros::async_test]
async fn stable_cell_edit_targets_identity_and_rejects_a_stale_revision() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSheet;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxWorkbook;
    let snapshot = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet 1".into(), cells: vec![XlsxCell { row: 41, col: 7, value: XlsxCellValue::Number(1.0) }] }],
        ..Default::default()
    });
    let address = semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_address(&snapshot, "Sheet 1", 41, 7).unwrap();
    let command = XlsxEditorCommand::SetCell { sheet_name: "Sheet 1".into(), row: 41, column: 7, revision: address.revision.clone(), value: "2".into() };
    let emit = xlsx_set_cell_emit(&snapshot, &command, None).expect("matching revision emits a mutation");
    assert_eq!(emit.artifact_mutations, vec![XlsxMutation::SetCell(set_cell::SetCell { address, value: XlsxCellValue::Number(2.0), node: None })]);
    let stale = XlsxEditorCommand::SetCell { sheet_name: "Sheet 1".into(), row: 41, column: 7, revision: "stale".into(), value: "2".into() };
    assert!(xlsx_set_cell_emit(&snapshot, &stale, None).is_err());
}

#[semio_framework_async_macros::async_test]
async fn blank_cell_command_inserts_canonical_xml_saves_for_calamine_and_inverts_exactly() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSheet;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxWorkbook;
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::apply_xlsx_mutation;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_vacancy_address;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::insert_cell;
    use calamine::{Data, Reader};
    use protocol::{ColdMutation, Mutation};
    let base = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Blank".into(), cells: Vec::new() }], ..Default::default() });
    let vacancy = xlsx_cell_vacancy_address(&base, "Blank", 1, 0).unwrap();
    let command = XlsxEditorCommand::SetCell { sheet_name: "Blank".into(), row: 1, column: 0, revision: vacancy.worksheet.revision.clone(), value: "42".into() };
    let emitted = xlsx_set_cell_emit(&base, &command, None).unwrap();
    let mutation = XlsxMutation::InsertCell(insert_cell::InsertCell { address: vacancy, value: XlsxCellValue::Number(42.0), node: None });
    assert_eq!(emitted.artifact_mutations, vec![mutation.clone()]);
    let mut edited = base.clone();
    apply_xlsx_mutation(&mut edited, &mutation);
    assert_eq!(edited.project_workbook().unwrap().sheets[0].cells[0].value, XlsxCellValue::Number(42.0));
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(encode_xlsx(&edited).unwrap())).expect("Calamine opens canonical blank-cell save");
    assert!(matches!(reference.worksheet_range("Blank").unwrap().get_value((0, 0)), Some(Data::Float(value)) if *value == 42.0));
    for inverse in <XlsxMutation as ColdMutation<XlsxSnapshot>>::inverse(&mutation, &base).expect("valid retained mutation inverse fixture") {
        apply_xlsx_mutation(&mut edited, &inverse);
    }
    assert_eq!(edited, base, "vacancy insertion inverse restores every authoritative OPC and XML field");
}

#[semio_framework_async_macros::async_test]
async fn sparse_row_insertion_preserves_formula_neighbors_and_stales_prior_vacancies() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSheet;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxWorkbook;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::apply_xlsx_mutation;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::resolve_xlsx_cell_vacancy_address;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_vacancy_address;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::insert_cell;
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet {
            name: "Sparse".into(),
            cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Formula { expr: "2+3".into(), cached: Some(Box::new(XlsxCellValue::Number(5.0))) } }, XlsxCell { row: 1, col: 2, value: XlsxCellValue::InlineString("right".into()) }],
        }],
        ..Default::default()
    });
    let old_vacancy = xlsx_cell_vacancy_address(&snapshot, "Sparse", 2, 0).unwrap();
    let middle = xlsx_cell_vacancy_address(&snapshot, "Sparse", 1, 1).unwrap();
    apply_xlsx_mutation(&mut snapshot, &XlsxMutation::InsertCell(insert_cell::InsertCell { address: middle, value: XlsxCellValue::InlineString("middle".into()), node: None }));
    let projected = snapshot.project_workbook().unwrap();
    assert_eq!(projected.sheets[0].cells.iter().map(|cell| (cell.row, cell.col)).collect::<Vec<_>>(), [(1, 0), (1, 1), (1, 2)]);
    assert_eq!(projected.sheets[0].cells[0].value, XlsxCellValue::Formula { expr: "2+3".into(), cached: Some(Box::new(XlsxCellValue::Number(5.0))) });
    assert!(resolve_xlsx_cell_vacancy_address(&snapshot, &old_vacancy).is_err(), "a structural edit invalidates a prior worksheet vacancy revision");
}

#[semio_framework_async_macros::async_test]
async fn unchanged_cell_drafts_preserve_types_and_cached_values() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSheet;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxWorkbook;
    const FIXTURE: &str = include_str!("../../../🧪️tests/🧫️fixtures/✍️unchanged-cell-draft/🔣️.json");
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let shared_strings: Vec<String> = serde_json::from_value(fixture["sharedStrings"].clone()).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let original: XlsxCellValue = semio_framework_pack_json::from_json_str(&case["value"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let snapshot = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false,
            sheets: vec![XlsxSheet { name: "Sheet".into(), cells: vec![XlsxCell { row: 1, col: 0, value: original.clone() }] }],
            shared_strings: shared_strings.clone(),
        });
        let revision = semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_address(&snapshot, "Sheet", 1, 0).unwrap().revision;
        let command = XlsxEditorCommand::SetCell { sheet_name: "Sheet".into(), row: 1, column: 0, revision, value: case["draft"].as_str().unwrap().into() };
        let emitted = xlsx_set_cell_emit(&snapshot, &command, None).unwrap();
        assert!(emitted.artifact_mutations.is_empty(), "unchanged draft must not rewrite {}", case["id"]);
        assert_eq!(snapshot.project_workbook().unwrap().sheets[0].cells[0].value, original);
    }
    let conflict = &fixture["sharedStringConflict"];
    let index = conflict["index"].as_u64().unwrap() as usize;
    let value = XlsxCellValue::SharedString(index);
    let mut snapshot = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet".into(), cells: vec![XlsxCell { row: 1, col: 0, value }] }], shared_strings });
    let revision = semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_address(&snapshot, "Sheet", 1, 0).unwrap().revision;
    let command = XlsxEditorCommand::SetCell { sheet_name: "Sheet".into(), row: 1, column: 0, revision, value: conflict["draft"].as_str().unwrap().into() };
    semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::apply_xlsx_mutation(
        &mut snapshot,
        &XlsxMutation::SetSharedString(semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::set_shared_string::SetSharedString { index: 1, value: "unrelated change".into(), node: None }),
    );
    assert!(xlsx_set_cell_emit(&snapshot, &command, None).is_ok(), "unrelated shared strings do not invalidate this cell");
    semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::apply_xlsx_mutation(
        &mut snapshot,
        &XlsxMutation::SetSharedString(semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::set_shared_string::SetSharedString { index, value: conflict["replacement"].as_str().unwrap().into(), node: None }),
    );
    assert!(xlsx_set_cell_emit(&snapshot, &command, None).is_err(), "referenced text changes invalidate the draft");
}

#[semio_framework_async_macros::async_test]
async fn unchanged_cell_draft_fixture_matches_independent_spreadsheet_values_and_formulas() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCell;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSheet;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxWorkbook;
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    use calamine::{Data, Reader};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/✍️unchanged-cell-draft/🔣️.json")).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    let cells =
        cases.iter().enumerate().map(|(index, case)| XlsxCell { row: index as u32 + 1, col: 0, value: semio_framework_pack_json::from_json_str(&case["value"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap() }).collect();
    let snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet".into(), cells }], shared_strings: serde_json::from_value(fixture["sharedStrings"].clone()).unwrap() });
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(encode_xlsx(&snapshot).unwrap())).unwrap();
    let values = reference.worksheet_range("Sheet").unwrap();
    let formulas = reference.worksheet_formula("Sheet").unwrap();
    for (index, case) in cases.iter().enumerate() {
        let value = values.get_value((index as u32, 0)).unwrap_or(&Data::Empty);
        assert_eq!(value.to_string(), case["reference"].as_str().unwrap(), "{}", case["id"]);
        let kind = match value {
            Data::String(_) => "string",
            Data::Float(_) | Data::Int(_) => "number",
            Data::Bool(_) => "boolean",
            Data::Empty => "empty",
            _ => panic!("unexpected independent cell type for {}", case["id"]),
        };
        assert_eq!(kind, case["referenceKind"].as_str().unwrap(), "{}", case["id"]);
        assert_eq!(formulas.get_value((index as u32, 0)).map(String::as_str).unwrap_or_default(), case["formula"].as_str().unwrap_or_default());
    }
}

semio_plugin::history_edit_acceptance_law!("stdio", XlsxEditor, || semio_plugin::App { definition: create_xlsx_editor(), examples: Vec::new() }, "../..");

#[test]
fn original_xlsx_replacement_projects_the_exact_pack_document() {
    use pack::record::BorrowedPackDocumentCursor;
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::rename_sheet::RenameSheet;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️stable-cell-edit/🔣️.json")).unwrap();
    let mutation = XlsxMutation::RenameSheet(RenameSheet {
        name: fixture["sheetName"].as_str().unwrap().into(),
        new_name: fixture["value"].as_str().unwrap().into(),
    });
    let mut authored = protocol::OpBinary::encode_op(&mutation).unwrap();
    let codec = XlsxMutation::install_original_history_wire(store::os_store::ArtifactOperationWire::semantic::<XlsxSnapshot>());
    let source = codec.original_pack_value(&mutation).expect("installed Pack Value projection");
    let mut cursor = BorrowedPackDocumentCursor::with_maximum_file_len(authored.len());
    let grant = RetainedCloneGrant {
        maximum_items: 1,
        maximum_copy_bytes: 32768,
        maximum_capacity_bytes: 16 * 1024 * 1024,
        maximum_release_bytes: 16 * 1024 * 1024,
        maximum_depth: 64,
    };
    let mut wallet = AuthoringWallet::new(grant, 1 << 38);
    let mut projected = Vec::with_capacity(authored.len());
    for _ in 0..262144 {
        let mut byte = [0];
        let turn = wallet.run(grant, 1 << 20, |effect| cursor.advance(source, store::pack_rt::wire_value_spec(), &mut byte, effect)).unwrap().unwrap();
        let step = turn.output.expect("bounded replacement should encode");
        assert!(step.progress.fits(grant));
        projected.extend_from_slice(&byte[..step.written_bytes]);
        if step.complete { break; }
    }
    assert!(cursor.is_complete());
    for _ in 0..262144 {
        if cursor.terminal_is_empty() { break; }
        let turn = wallet.run(grant, 1 << 20, |effect| cursor.close(effect)).unwrap().unwrap();
        assert!(turn.output.expect("bounded replacement projection should retire").progress.fits(grant));
    }
    assert!(cursor.terminal_is_empty());
    assert_eq!(projected, authored);
    assert_eq!(<XlsxMutation as protocol::OpBinary>::decode_op(&projected).unwrap(), mutation);
    *authored.last_mut().unwrap() ^= 1;
    assert!(<XlsxMutation as protocol::OpBinary>::decode_op(&authored).is_err());
}

#[test]
fn generated_edit_proofs_name_the_factory_and_keep_exact_editor_type() {
    use semio_s_artifact_stdio_contract::editing::{BoundedNativeEditToolJobFactory, SnapshotEditToolJobFactory};
    use std::any::{type_name, TypeId};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️sheet-grid/🔣️.json")).unwrap();
    let proofs = <XlsxEditor as ArtifactEditor>::bounded_first_step_tool_proofs();
    for row in fixture["genericToolProofs"].as_array().unwrap() {
        let tool = row["tool"].as_str().unwrap();
        let proof = proofs.iter().find(|proof| proof.tool_id() == tool).unwrap();
        assert_eq!(proof.factory, row["factory"].as_str().unwrap());
        let (type_id, name) = match tool {
            "setSnapshotValue" => (TypeId::of::<SnapshotEditToolJobFactory<XlsxEditor>>(), type_name::<SnapshotEditToolJobFactory<XlsxEditor>>()),
            "set-cell" => (TypeId::of::<BoundedNativeEditToolJobFactory<XlsxEditor>>(), type_name::<BoundedNativeEditToolJobFactory<XlsxEditor>>()),
            _ => panic!("unexpected fixture tool"),
        };
        assert_eq!(proof.factory_type_id, Some(type_id));
        assert_eq!(proof.factory_type_name, Some(name));
    }
}

fn notation_locale(name: &str) -> Option<Locale> {
    match name {
        "en" => Some(Locale::En),
        "de" => Some(Locale::De),
        _ => None,
    }
}

#[semio_framework_async_macros::async_test]
async fn number_notation_fixture_parses_and_displays_by_locale_and_agrees_with_serde_json() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📊️sheet-grid/🔣️.json")).unwrap();
    for case in fixture["numberNotation"]["cases"].as_array().unwrap() {
        let locale = notation_locale(case["locale"].as_str().unwrap());
        let text = case["text"].as_str().unwrap();
        let parsed = parse_xlsx_cell_value(text, locale);
        match case["canonical"].as_str() {
            Some(canonical) => {
                let oracle: f64 = serde_json::from_str(canonical).unwrap();
                assert_eq!(parsed, XlsxCellValue::Number(oracle), "{text} in {locale:?}");
                assert_eq!(render_xlsx_cell_value(&parsed, &[], locale), case["display"].as_str().unwrap(), "{text} in {locale:?}");
            }
            None => assert_eq!(parsed, XlsxCellValue::InlineString(text.into()), "{text} in {locale:?}"),
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn german_decimal_comma_edit_stores_the_canonical_number() {
    let snapshot = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet 1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(2.0) }] }],
        ..Default::default()
    });
    let address = xlsx_cell_address(&snapshot, "Sheet 1", 1, 0).unwrap();
    let command = XlsxEditorCommand::SetCell { sheet_name: "Sheet 1".into(), row: 1, column: 0, revision: address.revision.clone(), value: "1,5".into() };
    let german = xlsx_set_cell_emit(&snapshot, &command, Some(Locale::De)).unwrap();
    assert_eq!(german.artifact_mutations, vec![XlsxMutation::SetCell(set_cell::SetCell { address: address.clone(), value: XlsxCellValue::Number(1.5), node: None })]);
    let english = xlsx_set_cell_emit(&snapshot, &command, Some(Locale::En)).unwrap();
    assert_eq!(english.artifact_mutations, vec![XlsxMutation::SetCell(set_cell::SetCell { address, value: XlsxCellValue::InlineString("1,5".into()), node: None })]);
}

#[semio_framework_async_macros::async_test]
async fn canonical_cell_text_fixture_agrees_with_the_python_float_oracle() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🌐️canonical-cell-text/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let (locale, text, canonical) = (case["locale"].as_str().unwrap(), case["text"].as_str().unwrap(), case["canonical"].as_str().unwrap());
        assert_eq!(xlsx_canonical_cell_text(text, locale), canonical, "{text:?} typed in {locale:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_german_cell_draft_reduces_to_the_canonical_number_on_the_locale_free_native_path() {
    let snapshot = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet 1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(2.0) }] }],
        ..Default::default()
    });
    let address = xlsx_cell_address(&snapshot, "Sheet 1", 1, 0).unwrap();
    for (locale, typed, expected) in [("de", "1,5", XlsxCellValue::Number(1.5)), ("de", "1.5", XlsxCellValue::InlineString("1.5".into())), ("en", "1,5", XlsxCellValue::InlineString("1,5".into())), ("", "1.5", XlsxCellValue::Number(1.5))] {
        let json = serde_json::json!({ "sheetName": "Sheet 1", "row": 1, "column": 0, "revision": address.revision, "value": typed, "locale": locale }).to_string();
        let args = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let command = XlsxEditor::command_from_action("set-cell", &mut Some(args), &mut None).unwrap();
        let semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(native) = &command else { panic!("expected native command") };
        let emitted = xlsx_set_cell_emit(&snapshot, native, None).unwrap();
        assert_eq!(emitted.artifact_mutations, vec![XlsxMutation::SetCell(set_cell::SetCell { address: address.clone(), value: expected, node: None })], "{typed:?} typed in {locale:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn unchanged_localized_number_draft_emits_nothing() {
    let snapshot = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet 1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(1.5) }] }],
        ..Default::default()
    });
    let address = xlsx_cell_address(&snapshot, "Sheet 1", 1, 0).unwrap();
    let command = XlsxEditorCommand::SetCell { sheet_name: "Sheet 1".into(), row: 1, column: 0, revision: address.revision, value: "1,5".into() };
    assert!(xlsx_set_cell_emit(&snapshot, &command, Some(Locale::De)).unwrap().artifact_mutations.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn labels_resolve_in_both_languages_from_the_catalog() {
    assert_eq!(xlsx_editor_labels(Locale::En).row.as_str(), "Row");
    assert_eq!(xlsx_editor_labels(Locale::De).row.as_str(), "Zeile");
    assert_eq!(xlsx_editor_labels(Locale::En).column.as_str(), "Column");
    assert_eq!(xlsx_editor_labels(Locale::De).column.as_str(), "Spalte");
    assert_eq!(xlsx_editor_labels(Locale::En).unknown_body.fill(&[("body", "x")]).as_str(), "Unknown body: x");
    assert_eq!(xlsx_editor_labels(Locale::De).unknown_body.fill(&[("body", "x")]).as_str(), "Unbekannter Bereich: x");
}

#[semio_framework_async_macros::async_test]
async fn edit_layout_titles_come_from_the_localized_window_kind_label() {
    let semio_plugin::WindowLayoutNode::Split { children, .. } = edit::layout().root else { panic!("expected separate windows") };
    assert_eq!(children.len(), 3);
}

#[semio_framework_async_macros::async_test]
async fn editing_an_input_recalculates_dependent_formula_caches_in_one_undoable_command_and_the_saved_xlsx() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::apply_xlsx_mutation;
    use std::io::Read;
    let cached = |value: f64| XlsxCellValue::Formula { expr: "SUM(B2:B3)".into(), cached: Some(Box::new(XlsxCellValue::Number(value))) };
    let cell = |row, col, value| XlsxCell { row, col, value };
    let base = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![cell(2, 1, XlsxCellValue::Number(1200.5)), cell(3, 1, XlsxCellValue::Number(350.25)), cell(4, 1, cached(1550.75))] }],
        ..Default::default()
    });
    let revision = |snapshot: &XlsxSnapshot, row| xlsx_cell_address(snapshot, "Sheet1", row, 1).unwrap().revision;
    let set = XlsxEditorCommand::SetCell { sheet_name: "Sheet1".into(), row: 3, column: 1, revision: revision(&base, 3), value: "400".into() };
    let emitted = xlsx_set_cell_emit(&base, &set, None).unwrap().artifact_mutations;
    assert_eq!(emitted.len(), 2, "the user's edit plus one recalculated formula cache");
    let XlsxMutation::SetCell(follow_up) = &emitted[1] else { panic!("recalculated cache must be a SetCell") };
    assert_eq!(follow_up.value, cached(1600.5));
    assert_eq!(follow_up.node, None);
    let mut edited = base.clone();
    for mutation in &emitted {
        apply_xlsx_mutation(&mut edited, mutation);
    }
    let projected = edited.project_workbook().unwrap();
    assert_eq!(projected.sheets[0].cells.iter().find(|cell| cell.row == 4).unwrap().value, cached(1600.5));
    let mut undone = edited.clone();
    for mutation in emitted.iter().rev() {
        let mut before = base.clone();
        for earlier in emitted.iter().take_while(|earlier| *earlier != mutation) {
            apply_xlsx_mutation(&mut before, earlier);
        }
        for inverse in <XlsxMutation as protocol::ColdMutation<XlsxSnapshot>>::inverse(mutation, &before).unwrap() {
            apply_xlsx_mutation(&mut undone, &inverse);
        }
    }
    assert_eq!(undone, base, "undoing the one command reverts the edit and the recalculated caches");

    let vacancy = xlsx_cell_vacancy_address(&edited, "Sheet1", 5, 1).unwrap();
    let typed = XlsxEditorCommand::SetCell { sheet_name: "Sheet1".into(), row: 5, column: 1, revision: vacancy.worksheet.revision.clone(), value: "=B4*2".into() };
    let inserted = xlsx_set_cell_emit(&edited, &typed, None).unwrap().artifact_mutations;
    assert!(matches!(inserted[0], XlsxMutation::InsertCell(_)));
    for mutation in &inserted {
        apply_xlsx_mutation(&mut edited, mutation);
    }
    let projected = edited.project_workbook().unwrap();
    assert_eq!(projected.sheets[0].cells.iter().find(|cell| cell.row == 5).unwrap().value, XlsxCellValue::Formula { expr: "B4*2".into(), cached: Some(Box::new(XlsxCellValue::Number(3201.0))) });

    let bytes = XlsxEditor::encode_natural_file(&edited).unwrap();
    let mut sheet = String::new();
    zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap().by_name("xl/worksheets/sheet1.xml").unwrap().read_to_string(&mut sheet).unwrap();
    assert!(sheet.contains("<f>SUM(B2:B3)</f><v>1600.5</v>"), "{sheet}");
    assert!(sheet.contains("<f>B4*2</f><v>3201</v>"), "{sheet}");
}

#[semio_framework_async_macros::async_test]
async fn literal_text_display_fixture_spells_text_the_parser_would_misread_with_an_apostrophe_and_round_trips() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🌐️cell-text-display/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let (locale, text, display) = (notation_locale(case["locale"].as_str().unwrap()), case["text"].as_str().unwrap(), case["display"].as_str().unwrap());
        let inline = XlsxCellValue::InlineString(text.into());
        assert_eq!(render_xlsx_cell_value(&inline, &[], locale), display, "{text:?} in {locale:?}");
        assert_eq!(render_xlsx_cell_value(&XlsxCellValue::SharedString(0), &[text.to_string()], locale), display, "shared {text:?} in {locale:?}");
        assert_eq!(parse_xlsx_cell_value(display, locale), inline, "{display:?} in {locale:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn boolean_drafts_are_case_insensitive_and_german_accepts_wahr_falsch() {
    for (locale, text, flag) in [(None, "TRUE", true), (None, "True", true), (None, "false", false), (Some(Locale::En), "FaLsE", false), (Some(Locale::De), "TRUE", true), (Some(Locale::De), "WAHR", true), (Some(Locale::De), "Falsch", false)] {
        assert_eq!(parse_xlsx_cell_value(text, locale), XlsxCellValue::Boolean(flag), "{text:?} in {locale:?}");
    }
    for (locale, text) in [(None, "WAHR"), (Some(Locale::En), "FALSCH"), (Some(Locale::En), "tru"), (Some(Locale::De), "TRUE1")] {
        assert_eq!(parse_xlsx_cell_value(text, locale), XlsxCellValue::InlineString(text.into()), "{text:?} in {locale:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn display_and_parse_are_inverse_over_representative_values_in_every_locale() {
    let texts = ["", "'", "''", "0", "007", "-1", "+5", "1e5", "1.5", "1,5", "1.000,5", "1,000.5", "NaN", "inf", "true", "false", "TRUE", "=A1", "= 1", "'x", "x'", " 5", "5 ", "Hello", "Ünï", "1.5.2", "--1"];
    let numbers = [0.0, -0.0, 1.0, 1.5, -0.25, 1e21, 1.5e-7, 123456789.125];
    for locale in [None, Some(Locale::En), Some(Locale::De)] {
        for text in texts {
            let value = XlsxCellValue::InlineString(text.into());
            assert_eq!(parse_xlsx_cell_value(&render_xlsx_cell_value(&value, &[], locale), locale), value, "{text:?} in {locale:?}");
        }
        for number in numbers {
            let value = XlsxCellValue::Number(number);
            assert_eq!(parse_xlsx_cell_value(&render_xlsx_cell_value(&value, &[], locale), locale), value, "{number} in {locale:?}");
        }
        for flag in [true, false] {
            let value = XlsxCellValue::Boolean(flag);
            assert_eq!(parse_xlsx_cell_value(&render_xlsx_cell_value(&value, &[], locale), locale), value);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn recommitting_an_unchanged_text_cell_in_its_displayed_spelling_emits_nothing_and_keeps_its_type() {
    let snapshot = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false,
        sheets: vec![XlsxSheet { name: "Sheet 1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::SharedString(0) }, XlsxCell { row: 2, col: 0, value: XlsxCellValue::InlineString("1,5".into()) }] }],
        shared_strings: vec!["007".into()],
    });
    for (row, locale) in [(1, Locale::En), (1, Locale::De), (2, Locale::De), (2, Locale::En)] {
        let workbook = snapshot.project_workbook().unwrap();
        let shown = render_xlsx_cell_value(&workbook.sheets[0].cells[row as usize - 1].value, &workbook.shared_strings, Some(locale));
        let address = xlsx_cell_address(&snapshot, "Sheet 1", row, 0).unwrap();
        let canonical = xlsx_canonical_cell_text(&shown, locale.as_str());
        let command = XlsxEditorCommand::SetCell { sheet_name: "Sheet 1".into(), row, column: 0, revision: address.revision, value: canonical };
        assert!(xlsx_set_cell_emit(&snapshot, &command, None).unwrap().artifact_mutations.is_empty(), "{shown:?} in {locale:?}");
    }
}

#[semio_framework_async_macros::async_test]
async fn clearing_an_occupied_cell_through_the_window_kit_action_removes_the_cell_and_the_saved_xlsx_omits_it() {
    use calamine::Reader;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    let snapshot = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet 1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(2.0) }, XlsxCell { row: 1, col: 1, value: XlsxCellValue::InlineString("temporary".into()) }] }],
        ..Default::default()
    });
    let address = xlsx_cell_address(&snapshot, "Sheet 1", 1, 1).unwrap();
    let json = serde_json::json!({ "sheetName": "Sheet 1", "row": 1, "column": 1, "revision": address.revision, "value": "", "locale": "en" }).to_string();
    let args = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let command = XlsxEditor::command_from_action("set-cell", &mut Some(args), &mut None).unwrap();
    let semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand::Native(native) = &command else { panic!("expected native command") };
    let emitted = xlsx_set_cell_emit(&snapshot, native, None).unwrap();
    assert_eq!(emitted.artifact_mutations, vec![XlsxMutation::RemoveCell(remove_cell::RemoveCell { address, keep_row: false })]);
    let mut cleared = snapshot.clone();
    for mutation in &emitted.artifact_mutations {
        apply_xlsx_mutation(&mut cleared, mutation);
    }
    let workbook = cleared.project_workbook().unwrap();
    assert_eq!(workbook.sheets[0].cells, vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(2.0) }]);
    let reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(XlsxEditor::encode_natural_file(&cleared).unwrap())).unwrap();
    let mut reference = reference;
    let range = reference.worksheet_range("Sheet 1").unwrap();
    assert_eq!(range.get_value((0, 1)), None);
    assert_eq!(range.get_value((0, 0)), Some(&calamine::Data::Float(2.0)));
}


#[test]
fn native_edit_extent_measures_wire_without_reencoding() {
    use semio_s_artifact_stdio_contract::editing::{BoundedNativeEditingEditor, SnapshotEditingCommand};
    use store::OpBinary;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📐️native-command-wire/🔣️.json")).unwrap();
    let snapshot = XlsxEditor::reference_birth().unwrap()().unwrap();
    let interaction = protocol::InteractionState::default();
    for row in fixture.as_array().unwrap() {
        let text = |field: &str, repeats: &str| row[field].as_str().unwrap().repeat(row[repeats].as_u64().unwrap_or(1) as usize);
        let sheet_name = text("sheet", "sheetRepeats");
        let value = text("value", "valueRepeats");
        let range = row["range"].as_str().unwrap().to_owned();
        let kind = row["tool"].as_str().unwrap();
        let command = if kind == "create-array-formula" {
            XlsxEditorCommand::CreateArrayFormula { sheet_name, range, value }
        } else {
            let revision = text("revision", "revisionRepeats");
            let r = row["row"].as_u64().unwrap() as u32;
            let column = row["column"].as_u64().unwrap() as u32;
            if kind == "set-cell" { XlsxEditorCommand::SetCell { sheet_name, row: r, column, revision, value } }
            else { XlsxEditorCommand::SetArrayFormula { sheet_name, row: r, column, revision, value, range } }
        };
        let command = SnapshotEditingCommand::Native(command);
        let expected = row["bytes"].as_u64().unwrap() as usize;
        assert_eq!(command.encode_op().unwrap().len(), expected, "{kind}");
        assert_eq!(XlsxEditor::native_edit_encoded_size(&command), Some(expected), "{kind}");
        use store::os_store::one_item::{ARTIFACT_STORE_ONE_ITEM_INVERTIBLE_WORK_ITEMS, ARTIFACT_STORE_ONE_ITEM_MAXIMUM_WORK_ITEMS};
        let row_limit = if kind == "create-array-formula" {
            ARTIFACT_STORE_ONE_ITEM_MAXIMUM_WORK_ITEMS
        } else {
            ARTIFACT_STORE_ONE_ITEM_INVERTIBLE_WORK_ITEMS
        };
        assert_eq!(XlsxEditor::native_edit_maximum_work_items(kind), row_limit);
        let extent = (expected <= XlsxEditor::NATIVE_MAXIMUM_RAW_BYTES).then_some(row_limit);
        assert_eq!(XlsxEditor::native_edit_extent(&command, &snapshot, &interaction), extent, "{kind}");
    }
}

#[test]
fn original_array_fields_move_once_after_a_funded_turn() {
    use semio_s_artifact_stdio_xlsx_base_commands::array_input::ArrayCommandFields;
    use semio_framework_value::RetainedCloneGrant;
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_plugin::retained_command::__job::OriginalSourceBinding;

    let mut fixture = OriginalWorkFixture::new();
    let stock = OriginalWorkFixture::stock();
    let binding = fixture.turn(stock, |cx| Ok(OriginalSourceBinding::borrow(cx))).unwrap();
    let mut unrelated = OriginalWorkFixture::new();
    let foreign = unrelated.turn(stock, |cx| Ok(OriginalSourceBinding::borrow(cx))).unwrap();
    assert_ne!(binding, foreign);

    let mut command = XlsxEditorCommand::CreateArrayFormula { sheet_name: "Schrödinger".into(), range: "B2:B4".into(), value: "=SUM(1)".into() };
    let pointers = |command: &XlsxEditorCommand| {
        let XlsxEditorCommand::CreateArrayFormula { sheet_name, range, value } = command else { panic!("array command") };
        [sheet_name.as_ptr(), range.as_ptr(), value.as_ptr()]
    };
    let original = pointers(&command);
    let mut fields = None;
    let refused = fixture.work_turn(stock, 1, |cx| ArrayCommandFields::receive(&mut command, &mut fields, foreign, cx)).err().unwrap();
    fixture.retire_owned(refused, stock);
    assert_eq!(pointers(&command), original);
    assert!(fields.is_none());

    let demand = ArrayCommandFields::receive_demand();
    let exact = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
    let short = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..exact };
    assert!(!fixture.work_turn(short, 1, |cx| ArrayCommandFields::receive(&mut command, &mut fields, binding, cx)).unwrap());
    assert_eq!(pointers(&command), original);
    assert!(fields.is_none());

    assert!(fixture.work_turn(exact, 1, |cx| ArrayCommandFields::receive(&mut command, &mut fields, binding, cx)).unwrap());
    let mut fields = fields.unwrap();
    assert_eq!([fields.sheet_name().as_ptr(), fields.range().as_ptr(), fields.value().as_ptr()], original);
    assert!(matches!(command, XlsxEditorCommand::CreateArrayFormula { sheet_name, range, value } if sheet_name.is_empty() && range.is_empty() && value.is_empty()));

    use semio_s_artifact_stdio_xlsx_base_commands::array_input::{ArrayFieldStatus, ArrayFieldValidation, formula::ArrayFormulaTransfer};
    let mut validation = ArrayFieldValidation::new(fields.range(), fields.value());
    let mut status = ArrayFieldStatus::Pending;
    for _ in 0..100 {
        status = fixture.work_turn(stock, 1, |cx| fields.validate(&mut validation, binding, cx)).unwrap();
        if status != ArrayFieldStatus::Pending { break; }
    }
    assert_eq!(status, ArrayFieldStatus::Ready((2, 1, 4, 1)));
    let mut transfer = None;
    assert!(fixture.work_turn(stock, 1, |cx| ArrayFormulaTransfer::begin(&mut fields, &validation, &mut transfer, binding, cx)).unwrap());
    assert!(fields.value().is_empty());
    let mut transfer = transfer.unwrap();
    assert_eq!(transfer.bounds(), (2, 1, 4, 1));
    let mut expression = None;
    assert!(!fixture.work_turn(stock, 1, |cx| transfer.take(&mut expression, cx)).unwrap());
    let (quote, work) = transfer.copy_demand(0, 0);
    assert_eq!(work, 1);
    let short = RetainedCloneGrant { maximum_copy_bytes: quote.copy_bytes - 1, ..stock };
    assert!(!fixture.work_turn(short, 1, |cx| transfer.advance(cx)).unwrap());
    for byte in 0.."SUM(1)".len() {
        let done = fixture.work_turn(stock, 1, |cx| transfer.advance(cx)).unwrap();
        assert_eq!(done, byte + 1 == "SUM(1)".len());
    }
    assert!(fixture.work_turn(stock, 1, |cx| transfer.take(&mut expression, cx)).unwrap());
    let expression = expression.unwrap();
    assert_eq!((expression.as_str(), expression.as_ptr()), ("SUM(1)", original[2]));
    fixture.retire_owned(expression, stock);
    fixture.retire_owned(transfer, stock);
    fixture.retire_owned(fields, stock);
    fixture.finish();
    unrelated.finish();
}

#[test]
fn retained_array_validation_has_one_unit_parity_and_preserves_expression() {
    use semio_s_artifact_stdio_xlsx_base_commands::array_input::{ArrayFieldStatus, ArrayFieldValidation};

    let cases = include_str!("../🧫️fixtures/🧮️array-field-validation/🧾️.tsv");
    for line in cases.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let mut cursor = ArrayFieldValidation::new(fields[0], fields[1]);
        let result = loop {
            assert_eq!(cursor.advance(fields[0], fields[1], 0), (0, ArrayFieldStatus::Pending));
            let (work, status) = cursor.advance(fields[0], fields[1], 1);
            assert_eq!(work, 1);
            if status != ArrayFieldStatus::Pending { break status; }
        };
        match fields[2] {
            "RANGE" => assert_eq!(result, ArrayFieldStatus::InvalidRange),
            "FORMULA" => assert_eq!(result, ArrayFieldStatus::InvalidFormula),
            expected => {
                let ArrayFieldStatus::Ready((r, c, last_r, last_c)) = result else { panic!("ready array fields") };
                assert_eq!(format!("{r},{c},{last_r},{last_c}"), expected);
                assert_eq!(&fields[1][1..], fields[3]);
            }
        }
        let mut cold = ArrayFieldValidation::new(fields[0], fields[1]);
        assert_eq!(cold.advance(fields[0], fields[1], usize::MAX).1, result);
    }
    let range = String::from("B2:B4");
    let formula = "=1";
    let mut cursor = ArrayFieldValidation::new(&range, formula);
    assert_eq!(cursor.advance(&range.clone(), formula, 1), (0, ArrayFieldStatus::ChangedSource));
}

#[test]
fn retained_array_input_delivers_then_retires_its_original_owners() {
    use semio_s_artifact_stdio_xlsx_base_commands::array_input::lifecycle::{ArrayInputStatus, RetainedArrayInput};
    use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_plugin::retained_command::__job::OriginalSourceBinding;

    for stop in 0..=48 {
        let mut fixture = OriginalWorkFixture::new();
        let stock = OriginalWorkFixture::stock();
        let binding = fixture.turn(stock, |cx| Ok(OriginalSourceBinding::borrow(cx))).unwrap();
        let mut command = SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula {
            sheet_name: "Schrödinger".into(), range: " B2:B4 ".into(), value: "= 1+2".into(),
        });
        let (sheet_ptr, formula_ptr) = match &command {
            SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula { sheet_name, value, .. }) =>
                (sheet_name.as_ptr(), value.as_ptr()),
            _ => unreachable!(),
        };
        let mut input = RetainedArrayInput::new(binding);
        assert!(fixture.work_turn(stock, 1, |cx| input.receive(&mut command, cx)).unwrap());
        let mut finished = false;
        for _ in 0..stop {
            if let ArrayInputStatus::Ready(bounds) = fixture.work_turn(stock, 1, |cx| input.advance(cx)).unwrap() {
                assert_eq!(bounds, (2, 1, 4, 1));
                assert_eq!(input.sheet_name().unwrap().as_ptr(), sheet_ptr);
                let mut formula = None;
                assert!(fixture.work_turn(stock, 1, |cx| input.take_formula(&mut formula, cx)).unwrap());
                let formula = formula.unwrap();
                assert_eq!((formula.as_str(), formula.as_ptr()), (" 1+2", formula_ptr));
                fixture.retire_owned(formula, stock);
                finished = true;
                break;
            }
        }
        if stop == 48 { assert!(finished); }
        for _ in 0..1000 {
            if input.terminal_is_empty() { break; }
            fixture.turn(stock, |cx| cx.with_original_retirement(|current| input.close_step(current))).unwrap();
        }
        assert!(input.terminal_is_empty());
        fixture.finish();
    }
}

#[test]
fn workbook_commands_replay_and_save_in_the_same_order_read_by_calamine() {
    use calamine::Reader;
    use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    use store::OpBinary;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/workbook-commands.json")).unwrap();
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet 0".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(12.0) }] }],
        ..Default::default()
    });
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let definition = create_xlsx_editor();
    let move_command = definition.commands.iter().find(|command| command.id == "move-worksheet").unwrap();
    let position = move_command.args.iter().find(|arg| arg.id == "position").unwrap();
    let semio_plugin::ArgSchema::Number { min, max, step, integer, .. } = &position.schema else { panic!("worksheet position must be numeric") };
    assert!(position.required && *integer);
    assert_eq!((*min, *max, *step), (Some(1.0), Some(f64::from(u32::MAX)), Some(1.0)));
    for row in fixture.as_array().unwrap() {
        let action = row["action"].as_str().unwrap();
        assert!(definition.commands.iter().any(|command| command.id == action), "{action} must be a workbook command");
        let args = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(&row["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let command = XlsxEditor::command_from_action(action, &mut Some(args), &mut None).unwrap();
        let SnapshotEditingCommand::Native(native) = &command else { panic!("expected native command") };
        assert_eq!(native.action_id(), action);
        let wire = command.encode_op().unwrap();
        assert_eq!(xlsx_native_edit_encoded_size(&command), Some(wire.len()));
        assert_eq!(<SnapshotEditingCommand<XlsxEditorCommand>>::decode_op(&wire).unwrap().encode_op().unwrap(), wire);
        let emitted = xlsx_set_cell_emit(&snapshot, native, None);
        if row["refused"].as_bool() == Some(true) {
            assert!(emitted.is_err(), "{row}");
        } else {
            for mutation in emitted.unwrap().artifact_mutations {
                assert!(apply_xlsx_mutation(&mut snapshot, &mutation).messages().is_empty(), "{mutation:?}");
            }
        }
        let bytes = XlsxEditor::encode_natural_file(&snapshot).unwrap();
        let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
        let expected: Vec<_> = row["sheets"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
        assert_eq!(reference.sheet_names(), expected, "{row}");
        assert_eq!(reference.worksheet_range("Sheet 0").unwrap().get_value((0, 0)), Some(&calamine::Data::Float(12.0)));
    }
}

#[test]
fn worksheet_frozen_top_left_uses_bounded_absolute_coordinates() {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::worksheet_pane::WorksheetPaneCursor;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    for line in include_str!("../../../🧬️schema/💡️inferences/🧭️cell-address/🪟️sheet-pane/top-left-fixture.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let xml = format!("<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetViews><sheetView workbookViewId=\"0\"><pane xSplit=\"1\" ySplit=\"1\" topLeftCell=\"{}\" state=\"frozen\"/></sheetView></sheetViews><sheetData/></worksheet>", fields[0]);
        let root = xml_document_from_text(&xml).unwrap().root.unwrap();
        let result = WorksheetPaneCursor::bounded_frozen_viewport(&root, [7; 32], 0, 4096);
        if fields[1] == "-" { assert!(result.is_err(), "{}", fields[0]); }
        else {
            let view = result.unwrap().unwrap();
            assert_eq!((view.row, view.column), (fields[1].parse().unwrap(), fields[2].parse().unwrap()));
            assert_eq!((view.grid.rows, view.grid.columns), (1, 1));
        }
    }
}

#[test]
fn worksheet_name_collector_reads_the_pinned_workbook_in_small_turns() {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::worksheet_identity::{WorksheetIdentityCursor, WorksheetIdentityStatus};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    use worksheet_name::{WorkbookNameStream, RetainedWorksheetName, collector::{NameLanguage, NameSelection, WorksheetNameCollector}};
    assert!(RetainedWorksheetName::new(None).is_err());
    assert_eq!(RetainedWorksheetName::new(Some(Locale::De)).unwrap().stem(), "Tabelle");
    for line in include_str!("../../📚️worksheet-name/names.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields[2] == "-" { continue; }
        let language = if fields[1] == "en" { NameLanguage::English } else { NameLanguage::German };
        let sheets = fields[2].split('|').map(|name| XlsxSheet { name: name.into(), cells: Vec::new() }).collect();
        let snapshot = build_minimal_xlsx(XlsxWorkbook { sheets, ..Default::default() });
        let mut identity = WorksheetIdentityCursor::default();
        let mut path = Vec::new();
        let mut ready = false;
        for _ in 0..8192 {
            let (work, status) = identity.advance_workbook_sheets(&snapshot, &mut path, 1).unwrap();
            assert!(work <= 1);
            match status {
                WorksheetIdentityStatus::NeedWorkbookBytes(bytes) => path.resize(bytes, 0),
                WorksheetIdentityStatus::Complete => { ready = true; break; },
                WorksheetIdentityStatus::Progress | WorksheetIdentityStatus::NeedBudget(_) => {},
                other => panic!("unexpected workbook name discovery {other:?}"),
            }
        }
        assert!(ready);
        let mut stream = WorkbookNameStream::default();
        let mut collector = WorksheetNameCollector::new(language);
        let mut selected = None;
        for _ in 0..65536 {
            let (root, sheets, namespace) = identity.workbook_sheets_source(&snapshot).unwrap();
            let mut turn = stream.turn(root, sheets, namespace, 7, [3; 32]);
            let (work, status) = collector.advance(&mut turn, 1).unwrap();
            assert!(work <= 1);
            if let NameSelection::Complete(suffix) = status { selected = Some(format!("{}{suffix}", collector.stem())); break; }
        }
        assert_eq!(selected.as_deref(), Some(fields[3]), "{}", fields[0]);
    }
}

#[test]
fn worksheet_pane_observation_is_source_bound_and_budgeted() {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::worksheet_pane::{PaneState, WorksheetPaneCursor, WorksheetPaneStatus};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/💡️inferences/🧭️cell-address/🪟️sheet-pane/🧪️tests/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let root = xml_document_from_text(case["xml"].as_str().unwrap()).unwrap().root.unwrap();
        let view = case["view"].as_u64().unwrap() as u32;
        for grant in [1, 2, 7] {
            let mut cursor = WorksheetPaneCursor::default();
            assert_eq!(cursor.advance(&root, [3; 32], view, 0).unwrap().1, WorksheetPaneStatus::Progress);
            let mut turns = 0;
            let result = loop {
                turns += 1;
                assert!(turns < 10000, "{}", case["id"]);
                match cursor.advance(&root, [4; 32], view, grant) {
                    Err(_) => break None,
                    Ok((work, WorksheetPaneStatus::Progress)) => assert!(work <= grant),
                    Ok((work, status)) => { assert!(work <= grant); break Some(status); }
                }
            };
            let expected = match case["status"].as_str().unwrap() {
                "no-view" => Some(WorksheetPaneStatus::NoView),
                "no-pane" => Some(WorksheetPaneStatus::NoPane),
                "split" => Some(WorksheetPaneStatus::Pane(PaneState::Split)),
                "frozen" => Some(WorksheetPaneStatus::Pane(PaneState::Frozen)),
                "frozenSplit" => Some(WorksheetPaneStatus::Pane(PaneState::FrozenSplit)),
                "invalid" => None,
                _ => panic!("unknown pane fixture"),
            };
            assert_eq!(result, expected, "{}", case["id"]);
            if matches!(result, Some(WorksheetPaneStatus::Pane(_))) {
                let fields = cursor.attributes(&root, [4; 32], view).unwrap().unwrap();
                assert_eq!((fields.x_split, fields.y_split, fields.top_left_cell, fields.active_pane), (case["xSplit"].as_str(), case["ySplit"].as_str(), case["topLeftCell"].as_str(), case["activePane"].as_str()));
            } else if result.is_some() {
                assert!(cursor.attributes(&root, [4; 32], view).unwrap().is_none());
            }
            assert!(cursor.advance(&root, [5; 32], view, grant).is_err());
            assert!(cursor.advance(&root, [4; 32], view + 1, grant).is_err());
            let other = root.clone();
            assert!(cursor.advance(&other, [4; 32], view, grant).is_err());
        }
    }
}

#[test]
fn authored_cell_style_observation_is_bounded_and_preserves_authored_state() {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{worksheet_cell_style::{AuthoredCellStyle, CellStyleCursor, CellStyleStatus}, worksheet_cells::{WorksheetCellCursor, WorksheetCellStatus}};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/💡️inferences/🧭️cell-address/🎨️cell-style/🧪️tests/🔣️.json")).unwrap();
    let count = fixture["styleCount"].as_u64().unwrap() as usize;
    for case in fixture["cases"].as_array().unwrap() {
        let xml = format!("<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData><row r=\"1\">{}</row></sheetData></worksheet>", case["xml"].as_str().unwrap_or(""));
        let root = xml_document_from_text(&xml).unwrap().root.unwrap();
        let mut scan = WorksheetCellCursor::default();
        let position = loop {
            let (work, status) = scan.advance(&root, 1).unwrap();
            assert!(work <= 1);
            match status { WorksheetCellStatus::Cell(position) => break Some(position), WorksheetCellStatus::Complete => break None, _ => () }
        };
        let expected = match case["kind"].as_str().unwrap() {
            "missing" => AuthoredCellStyle::MissingCell,
            "absent" => AuthoredCellStyle::Absent,
            "explicit" => AuthoredCellStyle::Explicit(case["index"].as_u64().unwrap() as u32),
            "out-of-range" => AuthoredCellStyle::OutOfRange(case["index"].as_u64().unwrap() as u32),
            "malformed" => AuthoredCellStyle::Malformed,
            _ => panic!("unknown style fixture"),
        };
        for grant in [1, 2, 7] {
            let mut cursor = CellStyleCursor::default();
            assert_eq!(cursor.advance(&root, position, [3; 32], count, 0).unwrap().1, CellStyleStatus::Progress);
            let mut turns = 0;
            loop {
                turns += 1;
                assert!(turns < 1000, "{}", case["id"]);
                let (work, status) = cursor.advance(&root, position, [4; 32], count, grant).unwrap();
                assert!(work <= grant);
                if let CellStyleStatus::Complete(actual) = status { assert_eq!(actual, expected, "{}", case["id"]); break; }
            }
            assert_eq!(cursor.raw_style(&root, position, [4; 32], count).unwrap(), case["raw"].as_str());
            assert!(cursor.advance(&root, position, [5; 32], count, grant).is_err());
            assert!(cursor.raw_style(&root, position, [4; 32], count + 1).is_err());
            let other = root.clone();
            assert!(cursor.advance(&other, position, [4; 32], count, grant).is_err());
        }
    }
}

#[test]
fn worksheet_removal_preserves_a_visible_sheet() {
    use calamine::Reader;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/visible-worksheet-removal.json")).unwrap();
    for case in fixture.as_array().unwrap() {
        let sheets = ["First", "Second"].into_iter().map(|name| XlsxSheet { name: name.into(), cells: Vec::new() }).collect();
        let mut snapshot = build_minimal_xlsx(XlsxWorkbook { sheets, ..Default::default() });
        let states = case["states"].as_array().unwrap();
        let path = snapshot.workbook_part_path().unwrap();
        let state = |index: usize| states[index].as_str().map_or_else(String::new, |value| format!(" state=\"{value}\""));
        snapshot.xml_part_mut(&path).unwrap().document = xml_document_from_text(&format!(r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="First" sheetId="1" r:id="rId1"{}/><sheet name="Second" sheetId="2" r:id="rId2"{}/></sheets></workbook>"#, state(0), state(1))).unwrap();
        let command = XlsxEditorCommand::RemoveWorksheet { sheet_name: case["remove"].as_str().unwrap().into() };
        let result = xlsx_set_cell_emit(&snapshot, &command, None);
        assert_eq!(result.is_err(), case["refused"].as_bool().unwrap(), "{case}");
        if let Ok(emitted) = result {
            for mutation in emitted.artifact_mutations { assert!(apply_xlsx_mutation(&mut snapshot, &mutation).messages().is_empty()); }
        }
        if states.iter().any(|state| state.as_str() == Some("unknown")) { continue; }
        let bytes = XlsxEditor::encode_natural_file(&snapshot).unwrap();
        let reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
        let expected: Vec<_> = case["remaining"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
        assert_eq!(reference.sheet_names(), expected, "{case}");
    }
}

#[semio_framework_async_macros::async_test]
async fn worksheet_navigator_and_grid_are_distinct_registered_windows() {
    let definition = create_xlsx_editor();
    for id in ["framework.window.tree", "framework.window.table"] {
        let window = definition.window_kinds.iter().find(|window| window.id == id).expect("separate worksheet window is registered");
        assert!(window.interactions.iter().any(|interaction| interaction.as_str() == "worksheets"));
    }
}

#[test]
fn navigator_lifecycle_fixture_replays_through_the_workbook_commands_in_the_order_calamine_reads() {
    use calamine::Reader;
    use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../📌️worksheet-pin/🧪️tests/🧫️fixtures/🔁️lifecycle.json")).unwrap();
    for sequence in fixture["sequences"].as_array().unwrap() {
        let sheets = sequence["initial"].as_array().unwrap().iter().map(|name| XlsxSheet { name: name.as_str().unwrap().into(), cells: Vec::new() }).collect();
        let mut snapshot = build_minimal_xlsx(XlsxWorkbook { sheets, ..Default::default() });
        for step in sequence["steps"].as_array().unwrap() {
            let action = step["command"].as_str().unwrap();
            let args = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(&step["args"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            let command = XlsxEditor::command_from_action(action, &mut Some(args), &mut None).unwrap();
            let SnapshotEditingCommand::Native(native) = &command else { panic!("expected native command") };
            for mutation in xlsx_set_cell_emit(&snapshot, native, None).unwrap().artifact_mutations {
                assert!(apply_xlsx_mutation(&mut snapshot, &mutation).messages().is_empty(), "{mutation:?}");
            }
            let bytes = XlsxEditor::encode_natural_file(&snapshot).unwrap();
            let reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
            let expected: Vec<_> = step["after"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
            assert_eq!(reference.sheet_names(), expected, "{} {action}", sequence["name"]);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn editor_navigator_binds_lifecycle_controls_to_app_commands_and_the_viewer_navigator_stays_read_only() {
    use semio_s_artifact_stdio_xlsx_base::worksheet_pin::windows::{render_editor_navigator, render_navigator};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;

    fn descendants<'a>(node: &'a semio_plugin::BuiltNode, out: &mut Vec<&'a semio_plugin::BuiltNode>) {
        out.push(node);
        for child in &node.children { descendants(child, out); }
    }
    fn argument(args: &Option<semio_plugin::UiValue>, name: &str) -> Option<String> {
        let Some(semio_plugin::UiValue::Map(map)) = args else { return None };
        map.iter().find_map(|(key, value)| (key.as_str() == name).then(|| match value { semio_plugin::UiValue::Text(text) => text.as_str().to_string(), semio_plugin::UiValue::Number(number) => number.to_string(), _ => String::new() }))
    }
    fn controls(tree: semio_plugin::ComponentTree) -> Vec<(String, String, bool, Option<String>, Option<String>)> {
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(tree, |root| {
            let mut nodes = Vec::new();
            descendants(root, &mut nodes);
            nodes.iter().flat_map(|node| node.bindings.iter().map(move |binding| (binding.action.name.as_str().to_string(), format!("{:?}", binding.trigger), node.disabled, argument(&binding.args, "name"), argument(&binding.args, "position")))).collect()
        })
    }

    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let workbook = |names: &[&str]| build_minimal_xlsx(XlsxWorkbook { sheets: names.iter().map(|name| XlsxSheet { name: (*name).into(), cells: Vec::new() }).collect(), ..Default::default() });
    let render = |document: &XlsxSnapshot, locale| semio_plugin::built_to_component_tree(render_editor_navigator(document, &semio_plugin::TreeWindows::unhosted(), "s.stdio.xlsx@ecma-376/*#editor", "Sheets", locale, None).unwrap());
    let of = |found: &[(String, String, bool, Option<String>, Option<String>)], action: &str| found.iter().filter(|control| control.0 == action).cloned().collect::<Vec<_>>();

    let found = controls(render(&workbook(&["Alpha", "Beta", "Gamma"]), Locale::En));
    let renames = of(&found, "rename-worksheet");
    assert_eq!(renames.iter().map(|control| (control.1.as_str(), control.3.as_deref())).collect::<Vec<_>>(), vec![("Commit", Some("Alpha")), ("Commit", Some("Beta")), ("Commit", Some("Gamma"))]);
    let moves = of(&found, "move-worksheet").into_iter().map(|control| (control.3.unwrap(), control.4.unwrap())).collect::<Vec<_>>();
    assert_eq!(moves, [("Alpha", "2"), ("Beta", "1"), ("Beta", "3"), ("Gamma", "2")].map(|(name, position)| (name.to_string(), position.to_string())));
    assert!(of(&found, "remove-worksheet").iter().all(|control| !control.2) && of(&found, "remove-worksheet").len() == 3);
    assert_eq!(of(&found, "add-worksheet").iter().map(|control| control.3.as_deref()).collect::<Vec<_>>(), vec![Some("Sheet4")]);

    let found = controls(render(&workbook(&["Solo"]), Locale::De));
    assert!(of(&found, "move-worksheet").is_empty());
    assert_eq!(of(&found, "remove-worksheet").iter().map(|control| control.2).collect::<Vec<_>>(), vec![true]);
    assert_eq!(of(&found, "add-worksheet").iter().map(|control| control.3.as_deref()).collect::<Vec<_>>(), vec![Some("Tabelle2")]);

    let viewer = semio_plugin::built_to_component_tree(render_navigator(&workbook(&["Alpha", "Beta"]), &semio_plugin::TreeWindows::unhosted(), "s.stdio.xlsx@ecma-376/*#viewer", "Sheets").unwrap());
    assert!(controls(viewer).iter().all(|control| !matches!(control.0.as_str(), "rename-worksheet" | "move-worksheet" | "remove-worksheet" | "add-worksheet")));
}

/// 🔬️ The worksheet lifecycle commands through the real plugin runtime, driven like the browser shell (palette and pressed controls, mounted interactive grant).
#[path = "../🔬️shell-commands/🦀️.rs"]
mod shell_commands;

#[test]
fn number_format_projection_matches_openpyxl_and_preserves_package() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔢️number-format/🔣️.json")).unwrap();
    let snapshot = XlsxEditor::decode_natural_file(include_bytes!("../../../🧪️tests/🧫️fixtures/🔢️number-format/openpyxl.xlsx")).unwrap();
    let before = snapshot.clone();
    let result = number_format::project_cell_number_format(&snapshot, fixture["sheet"].as_str().unwrap(), 1, 0).unwrap().unwrap();
    assert_eq!(result.style_index, fixture["styleIndex"].as_u64().unwrap() as usize);
    assert_eq!(result.format_id, fixture["formatId"].as_u64().unwrap() as u32);
    assert_eq!(result.format_code.as_deref(), fixture["formatCode"].as_str());
    assert_eq!(result.base_style_index, Some(0));
    assert_eq!(result.apply_number_format, None);
    assert_eq!(snapshot.project_workbook().unwrap().sheets[0].cells[0].value, XlsxCellValue::Number(fixture["numericValue"].as_f64().unwrap()));
    assert_eq!(snapshot, before);
}

#[test]
fn number_format_projection_follows_styles_relationship_and_inheritance() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    for (namespace, rel_type) in [
        ("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles"),
        ("http://purl.oclc.org/ooxml/spreadsheetml/main", "http://purl.oclc.org/ooxml/officeDocument/relationships/styles"),
    ] {
        let mut snapshot = XlsxEditor::decode_natural_file(include_bytes!("../../../🧪️tests/🧫️fixtures/🔢️number-format/openpyxl.xlsx")).unwrap();
        let workbook = snapshot.workbook_part_path().unwrap();
        let mut relationships = snapshot.opc.relationships_for(&workbook).to_vec();
        let relation = relationships.iter_mut().find(|rel| rel.rel_type.ends_with("/styles")).unwrap();
        relation.rel_type = rel_type.into();
        relation.target = "../formats/custom.xml".into();
        snapshot.opc.relationships.replace_owner(workbook, relationships);
        let part = snapshot.xml_part_mut("xl/styles.xml").unwrap();
        part.path = "formats/custom.xml".into();
        part.document = xml_document_from_text(&format!(r#"<styleSheet xmlns="{namespace}"><cellStyleXfs count="1"><xf numFmtId="14"/></cellStyleXfs><cellXfs count="2"><xf numFmtId="0"/><xf xfId="0" applyNumberFormat="0"/></cellXfs></styleSheet>"#)).unwrap();
        let result = number_format::project_cell_number_format(&snapshot, "Sheet", 1, 0).unwrap().unwrap();
        assert_eq!((result.format_id, result.format_code.as_deref(), result.base_style_index, result.apply_number_format), (14, Some("mm-dd-yy"), Some(0), Some(false)));
        assert!(number_format::project_cell_number_format(&snapshot, "Sheet", 2, 0).unwrap().is_none());
    }
}

#[test]
fn number_format_window_prepares_selected_styles_once() {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::xlsx_visible_cells;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let mut snapshot = XlsxEditor::decode_natural_file(include_bytes!("../../../🧪️tests/🧫️fixtures/🔢️number-format/openpyxl.xlsx")).unwrap();
    let part_path = cell_address::xlsx_worksheet_address(&snapshot, "Sheet").unwrap().part_path;
    snapshot.xml_part_mut(&part_path).unwrap().document = xml_document_from_text(r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1" s="1"><v>1</v></c><c r="B1" s="0"><v>2</v></c><c r="C1" s="99"><v>3</v></c></row></sheetData></worksheet>"#).unwrap();
    let worksheet = cell_address::xlsx_worksheet_address(&snapshot, "Sheet").unwrap();
    let visible = xlsx_visible_cells(&snapshot, &worksheet, 0..1, 0..2).unwrap();
    let formats = number_format::prepare_number_formats(&snapshot).unwrap();
    let get = |column| formats.get(*visible[&(1, column)].style_index.as_ref().unwrap()).unwrap();
    assert_eq!(get(0).format_id, 164);
    assert_eq!(get(1).format_id, 0);
    assert!(!visible.contains_key(&(1, 2)));
    assert_eq!(get(0).format_code.as_deref(), Some("0.0% \"source\""));
    let invalid = xlsx_visible_cells(&snapshot, &worksheet, 0..1, 2..3).unwrap();
    assert!(formats.get(*invalid[&(1, 2)].style_index.as_ref().unwrap()).is_err());
}

#[test]
fn standard_number_presentation_matches_libreoffice_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔢️number-format/📊️display.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["id"].as_u64().unwrap() as u32;
        let code = match id { 1 => "0", 2 => "0.00", 3 => "#,##0", 4 => "#,##0.00", 9 => "0%", 10 => "0.00%", _ => unreachable!() };
        let format = number_format::XlsxCellNumberFormat { style_index: 1, format_id: id, format_code: Some(code.into()), base_style_index: Some(0), apply_number_format: None, date_system: None };
        let value = case["value"].as_f64().unwrap();
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            assert_eq!(number_format::format_standard_number(value, &format, locale).as_deref(), case[key].as_str());
            let formula = XlsxCellValue::Formula { expr: "1/8".into(), cached: Some(Box::new(XlsxCellValue::Number(value))) };
            assert_eq!(render_xlsx_cell_presentation(&formula, &[], Some(&format), Some(locale)).as_deref(), case[key].as_str());
            assert_eq!(render_xlsx_cell_value(&formula, &[], Some(locale)), "=1/8");
        }
        let mut custom = format.clone();
        custom.format_code = Some("0.000 custom".into());
        assert_eq!(number_format::format_standard_number(value, &custom, Locale::En), None);
        assert_eq!(render_xlsx_cell_presentation(&XlsxCellValue::Formula { expr: "1/8".into(), cached: None }, &[], Some(&format), Some(Locale::En)), None);
    }
}

#[test]
fn cell_presentation_preserves_formula_and_literal_drafts() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔢️number-format/📊️cell-presentation.json")).unwrap();
    for cell in fixture["cells"].as_array().unwrap() {
        let input = cell["input"].as_str().unwrap();
        let shared = [input.to_owned()];
        let formula = |cached| XlsxCellValue::Formula { expr: input.into(), cached: Some(Box::new(cached)) };
        let text = || cell["text"].as_str().unwrap().to_owned();
        let value = match cell["kind"].as_str().unwrap() {
            "formula-number" => formula(XlsxCellValue::Number(cell["number"].as_f64().unwrap())),
            "formula-text" => formula(XlsxCellValue::InlineString(text())),
            "formula-error" => formula(XlsxCellValue::Error(text())),
            "inline" => XlsxCellValue::InlineString(input.into()),
            "shared" => XlsxCellValue::SharedString(0),
            kind => panic!("unexpected presentation fixture kind {kind}"),
        };
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let expected_draft = if matches!(value, XlsxCellValue::Formula { .. }) { format!("={input}") } else { format!("'{input}") };
            assert_eq!(render_xlsx_cell_value(&value, &shared, Some(locale)), expected_draft);
            assert_eq!(render_xlsx_cell_presentation(&value, &shared, None, Some(locale)).as_deref(), cell[key].as_str());
        }
    }
    let formula = XlsxCellValue::Formula { expr: "USER_FUNCTION()".into(), cached: None };
    assert_eq!(render_xlsx_cell_presentation(&formula, &[], None, Some(Locale::En)), None);
}

#[test]
fn cell_presentation_preserves_empty_cache_on_save_and_reopen() {
    use calamine::Reader;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_snapshot_workbook;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔢️number-format/📊️cell-presentation.json")).unwrap();
    let mut snapshot = XlsxEditor::decode_natural_file(include_bytes!("../../../🧪️tests/🧫️fixtures/🔢️number-format/openpyxl.xlsx")).unwrap();
    let worksheet = cell_address::xlsx_worksheet_address(&snapshot, "Sheet").unwrap();
    snapshot.xml_part_mut(&worksheet.part_path).unwrap().document = xml_document_from_text(fixture["cacheWorksheet"].as_str().unwrap()).unwrap();

    let bytes = XlsxEditor::encode_natural_file(&snapshot).unwrap();
    let reopened = XlsxEditor::decode_natural_file(&bytes).unwrap();
    let workbook = project_snapshot_workbook(&reopened).unwrap();
    let cells = &workbook.sheets[0].cells;
    let expected = fixture["cached"].as_array().unwrap();
    assert_eq!(cells.len(), expected.len());
    for (cell, cached) in cells.iter().zip(expected) {
        assert_eq!(render_xlsx_cell_value(&cell.value, &[], None), "=\"\"");
        let expected = cached.as_bool().unwrap().then_some(String::new());
        assert_eq!(render_xlsx_cell_presentation(&cell.value, &[], None, Some(Locale::En)), expected);
    }

    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    let formulas = oracle.worksheet_formula("Sheet").unwrap();
    assert_eq!(formulas.rows().next().unwrap(), &["\"\"", "\"\"", "\"\""]);
}


#[test]
fn editor_applies_authored_formats_to_values_and_formula_caches() {
    use number_format::{XlsxCellNumberFormat, XlsxDateSystem};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔢️number-format/authored-display.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let format = XlsxCellNumberFormat {
            style_index: 1,
            format_id: case["id"].as_u64().unwrap() as u32,
            format_code: Some(case["code"].as_str().unwrap().into()),
            base_style_index: None,
            apply_number_format: None,
            date_system: match case["system"].as_u64() {
                Some(1900) => Some(XlsxDateSystem::Calendar1900),
                Some(1904) => Some(XlsxDateSystem::Calendar1904),
                None => None,
                Some(_) => unreachable!(),
            },
        };
        let value = case["value"].as_f64().unwrap();
        let number = XlsxCellValue::Number(value);
        let formula = XlsxCellValue::Formula { expr: "A1".into(), cached: Some(Box::new(number.clone())) };
        for (locale,key) in [(Locale::En,"en"),(Locale::De,"de")] {
            for cell in [&number,&formula] {
                assert_eq!(render_xlsx_cell_presentation(cell, &[], Some(&format), Some(locale)).as_deref(), case[key].as_str());
            }
        }
        assert_eq!(render_xlsx_cell_value(&formula, &[], Some(Locale::En)), "=A1");
    }
}


#[test]
fn editor_presents_builtin_fraction_and_calendar_styles() {
    use number_format::{XlsxCellNumberFormat, XlsxDateSystem};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔢️number-format/extended-display.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let format_id = case["id"].as_u64().unwrap() as u32;
        let format = XlsxCellNumberFormat {
            style_index: 1,
            format_id,
            format_code: Some(case["formatCode"].as_str().unwrap().into()),
            base_style_index: None,
            apply_number_format: None,
            date_system: Some(XlsxDateSystem::Calendar1900),
        };
        let number = XlsxCellValue::Number(case["value"].as_f64().unwrap());
        for (locale,key) in [(Locale::En,"en"),(Locale::De,"de")] {
            assert_eq!(render_xlsx_cell_presentation(&number, &[], Some(&format), Some(locale)).as_deref(), case[key].as_str());
        }
    }
}

#[test]
fn built_in_time_presentation_matches_clock_and_elapsed_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔢️number-format/🕰️time-display.json")).unwrap();
    for cell in fixture["cells"].as_array().unwrap() {
        let format_id = cell["format"].as_u64().unwrap() as u32;
        let code = match format_id { 20 => "h:mm", 21 => "h:mm:ss", 45 => "mm:ss", 46 => "[h]:mm:ss", _ => unreachable!() };
        let format = number_format::XlsxCellNumberFormat { style_index: 1, format_id, format_code: Some(code.into()), base_style_index: None, apply_number_format: None, date_system: None };
        let number = XlsxCellValue::Number(cell["value"].as_f64().unwrap());
        for locale in [Locale::En, Locale::De] {
            assert_eq!(render_xlsx_cell_presentation(&number, &[], Some(&format), Some(locale)).as_deref(), cell["display"].as_str());
        }
        assert_eq!(number_format::format_standard_number(-1.0, &format, Locale::En), None);
        assert_eq!(number_format::format_standard_number(f64::INFINITY, &format, Locale::En), None);
    }
}

#[test]
fn built_in_date_presentation_matches_workbook_date_systems() {
    use number_format::{XlsxCellNumberFormat, XlsxDateSystem};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔢️number-format/📅️date-display.json")).unwrap();
    let mut snapshot = XlsxEditor::decode_natural_file(include_bytes!("../../../🧪️tests/🧫️fixtures/🔢️number-format/openpyxl.xlsx")).unwrap();
    let workbook_path = snapshot.workbook_part_path().unwrap();
    for (flag, date_system) in [("", Some(XlsxDateSystem::Calendar1900)), (" date1904=\"1\"", Some(XlsxDateSystem::Calendar1904)), (" date1904=\"invalid\"", None)] {
        let part = snapshot.xml_part_mut(&workbook_path).unwrap();
        part.document = xml_document_from_text(&format!(r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><workbookPr{flag}/></workbook>"#)).unwrap();
        assert_eq!(number_format::prepare_number_formats(&snapshot).unwrap().get(0).unwrap().date_system, date_system);
    }
    for cell in fixture["cells"].as_array().unwrap() {
        let date_system = match cell["system"].as_u64().unwrap() { 1900 => XlsxDateSystem::Calendar1900, 1904 => XlsxDateSystem::Calendar1904, _ => unreachable!() };
        let format_id = cell["format"].as_u64().unwrap() as u32;
        let code = match format_id { 14 => "mm-dd-yy", 22 => "m/d/yy h:mm", _ => unreachable!() };
        let format = XlsxCellNumberFormat { style_index: 1, format_id, format_code: Some(code.into()), base_style_index: None, apply_number_format: None, date_system: Some(date_system) };
        let value = cell["value"].as_f64().unwrap();
        assert_eq!(number_format::format_standard_number(value, &format, Locale::En).as_deref(), cell["display"].as_str());
    }
}

#[test]
fn duplicate_sheet_name_cannot_bind_grid_to_another_part() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, inferences::workbook::project_worksheet_index, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧬️mutations/🧭️cell-address/duplicate-sheet-name.json")).unwrap();
    let sheets = fixture["sheets"].as_array().unwrap().iter().map(|sheet| XlsxSheet { name: sheet["name"].as_str().unwrap().into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::Number(sheet["value"].as_f64().unwrap()) }] }).collect();
    let snapshot = build_minimal_xlsx(XlsxWorkbook { sheets, ..Default::default() });
    let index = project_worksheet_index(&snapshot).unwrap();
    let selected = fixture["selected"].as_u64().unwrap() as usize;
    let error = match main::render_indexed(&snapshot, Locale::En, &semio_plugin::TreeWindows::unhosted(), main::BASE_CONTROLLER_ID, semio_plugin::UiPublicationRevision(23), &index, Some(selected), None) { Ok(_) => panic!("ambiguous worksheet must be refused"), Err(error) => error };
    assert!(error.to_string().contains(fixture["expect"].as_str().unwrap()));
}

#[test]
fn ordinary_array_edit_creates_array_or_preserves_blocker() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🌊️automatic-spill.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut cells = if case["blocked"].as_bool().unwrap() { vec![XlsxCell { row: 2, col: 2, value: XlsxCellValue::Number(99.0) }] } else { vec![] };
        for source in case["source"].as_array().into_iter().flatten() {
            cells.push(XlsxCell {
                row: source[0].as_u64().unwrap() as u32,
                col: source[1].as_u64().unwrap() as u32,
                value: XlsxCellValue::Number(source[2].as_f64().unwrap()),
            });
        }
        cells.sort_unstable_by_key(|cell| (cell.row, cell.col));
        let snapshot = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "S".into(), cells }], shared_strings: vec![] });
        let address = cell_address::xlsx_cell_vacancy_address(&snapshot, "S", 1, 1).unwrap();
        let command = XlsxEditorCommand::SetCell { sheet_name: "S".into(), row: 1, column: 1, revision: address.worksheet.revision.clone(), value: case["formula"].as_str().unwrap().into() };
        let emit = xlsx_set_cell_command_emit(&snapshot, &command, None, "stdio.xlsx").unwrap();
        let footprint = semio_plugin::plugin_app_close_prelude::store::os_store::one_item::ArtifactStoreOneItemFootprint::for_gesture::<XlsxSnapshot, XlsxMutation>(&emit.artifact_mutations).unwrap();
        assert!(footprint.is_admissible());
        assert!(footprint.work_items <= semio_s_artifact_stdio_xlsx_base_commands::xlsx_native_edit_work_items("set-cell"));
        if case["blocked"].as_bool().unwrap() {
            assert!(matches!(emit.artifact_mutations.first(), Some(XlsxMutation::InsertCell(insert)) if matches!(&insert.value, XlsxCellValue::Formula { cached: Some(cached), .. } if **cached == XlsxCellValue::Error("#SPILL!".into()))));
        } else {
            assert!(matches!(emit.artifact_mutations.first(), Some(XlsxMutation::CreateArrayFormula(create)) if create.dynamic));
            let expected: Vec<_> = case["values"].as_array().unwrap().iter().map(|value| XlsxCellValue::Number(value.as_f64().unwrap())).collect();
            assert!(emit.artifact_mutations.iter().any(|mutation| matches!(mutation, XlsxMutation::UpdateArrayFormula(update) if update.cache.as_ref() == Some(&expected))));
        }
        let mut after = snapshot.clone();
        for mutation in &emit.artifact_mutations { assert!(apply_xlsx_mutation(&mut after, mutation).messages().is_empty()); }
        let book = after.project_workbook().unwrap();
        if case["blocked"].as_bool().unwrap() { assert!(book.sheets[0].cells.iter().any(|cell| cell.row == 2 && cell.col == 2 && cell.value == XlsxCellValue::Number(99.0))); }
        let stale = XlsxEditorCommand::SetCell { sheet_name: "S".into(), row: 1, column: 1, revision: "stale".into(), value: case["formula"].as_str().unwrap().into() };
        assert!(xlsx_set_cell_command_emit(&snapshot, &stale, None, "stdio.xlsx").is_err());
        for formula in ["=SEQUENCE(A1)", "=1+SEQUENCE(2)", "=FILTER(A1:A3,A1:A3>0)"] {
            let unsupported = XlsxEditorCommand::SetCell { sheet_name: "S".into(), row: 1, column: 1, revision: address.worksheet.revision.clone(), value: formula.into() };
            assert!(xlsx_set_cell_command_emit(&snapshot, &unsupported, None, "stdio.xlsx").is_err());
        }
    }
}

#[test]
fn sequence_edit_replaces_scalar_and_resizes_owned_extent_atomically() {
    use protocol::ColdMutation;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    let source: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🌊️automatic-spill.json")).unwrap();
    let apply = |snapshot: &mut XlsxSnapshot, mutations: &[XlsxMutation]| {
        let mut inverse = Vec::new();
        for mutation in mutations {
            inverse.push(<XlsxMutation as ColdMutation<XlsxSnapshot>>::inverse(mutation, snapshot).unwrap());
            assert!(apply_xlsx_mutation(snapshot, mutation).messages().is_empty());
        }
        inverse
    };
    for case in source["replacement"].as_array().unwrap() {
        let mut cells = Vec::new();
        if case["id"] == "scalar-anchor" { cells.push(XlsxCell { row: 1, col: 1, value: XlsxCellValue::Number(42.0) }); }
        if case["blocked"].as_bool().unwrap_or(false) { cells.push(XlsxCell { row: 3, col: 2, value: XlsxCellValue::Number(99.0) }); }
        let mut snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "S".into(), cells }], shared_strings: vec![] });
        if let Some(formula) = case["legacyFormula"].as_str() {
            let worksheet = cell_address::xlsx_worksheet_address(&snapshot, "S").unwrap();
            let legacy = XlsxMutation::CreateArrayFormula(CreateArrayFormula {
                worksheet, first_row: 1, first_col: 1, last_row: 2, last_col: 2, dynamic: false, formula: formula.into(),
            });
            apply(&mut snapshot, &[legacy]);
        } else if case["id"] != "scalar-anchor" {
            let vacancy = cell_address::xlsx_cell_vacancy_address(&snapshot, "S", 1, 1).unwrap();
            let initial = XlsxEditorCommand::SetCell { sheet_name: "S".into(), row: 1, column: 1, revision: vacancy.worksheet.revision, value: "=SEQUENCE(2,2)".into() };
            let emit = xlsx_set_cell_command_emit(&snapshot, &initial, None, "stdio.xlsx").unwrap();
            apply(&mut snapshot, &emit.artifact_mutations);
        }
        let before = snapshot.clone();
        let address = cell_address::xlsx_cell_address(&snapshot, "S", 1, 1).unwrap();
        let command = XlsxEditorCommand::SetCell { sheet_name: "S".into(), row: 1, column: 1, revision: address.revision, value: "=SEQUENCE(3,2)".into() };
        let result = xlsx_set_cell_command_emit(&snapshot, &command, None, "stdio.xlsx");
        if case["expected"] == "refused" {
            let error = result.err().expect("fixed or blocked array replacement was admitted");
            if case["legacyFormula"].is_string() { assert!(error.to_string().contains(edit_rules::ARRAY_RANGE_REQUIRED)); }
            assert_eq!(snapshot, before);
            continue;
        }
        let emitted = result.unwrap();
        assert!(emitted.artifact_mutations.iter().any(|mutation| matches!(mutation, XlsxMutation::CreateArrayFormula(create) if (create.last_row, create.last_col) == (3, 2))));
        let inverses = apply(&mut snapshot, &emitted.artifact_mutations);
        let book = snapshot.project_workbook().unwrap();
        assert!(book.sheets[0].cells.iter().any(|cell| cell.row == 3 && cell.col == 2 && cell.value == XlsxCellValue::Number(6.0)));
        for group in inverses.into_iter().rev() { for inverse in group { assert!(apply_xlsx_mutation(&mut snapshot, &inverse).messages().is_empty()); } }
        assert_eq!(snapshot, before);
    }
}

#[test]
fn dynamic_spill_metadata_and_reference_survive_xlsx_round_trip() {
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::xlsx_draft_array_ranges;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️formula-recalculation/🌊️automatic-spill.json")).unwrap();
    let fixture = &fixture["roundTrip"];
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "S".into(), cells: vec![] }], shared_strings: vec![] });
    let enter = |snapshot: &mut XlsxSnapshot, row, column, value: &str| {
        let revision = xlsx_cell_address(snapshot, "S", row, column).map(|address| address.revision)
            .or_else(|_| xlsx_cell_vacancy_address(snapshot, "S", row, column).map(|vacancy| vacancy.worksheet.revision)).unwrap();
        let command = XlsxEditorCommand::SetCell { sheet_name: "S".into(), row, column, revision, value: value.into() };
        let emit = xlsx_set_cell_command_emit(snapshot, &command, None, "stdio.xlsx").unwrap();
        for mutation in &emit.artifact_mutations { assert!(apply_xlsx_mutation(snapshot, mutation).messages().is_empty()); }
    };
    enter(&mut snapshot, 1, 0, &fixture["initialRows"].to_string());
    enter(&mut snapshot, 2, 1, fixture["anchor"].as_str().unwrap());
    let mut reopened = decode_xlsx(&encode_xlsx(&snapshot).unwrap()).unwrap();
    assert!(reopened.xml_part(fixture["metadataPart"].as_str().unwrap()).is_some());
    let workbook = reopened.project_workbook().unwrap();
    let groups = xlsx_draft_array_ranges(&reopened, &workbook).unwrap();
    assert_eq!(groups.len(), 1);
    assert!(groups[0].dynamic);
    enter(&mut reopened, 1, 5, fixture["reference"].as_str().unwrap());
    let verify = |snapshot: &XlsxSnapshot, expected_rows: u32, result: f64| {
        let workbook = snapshot.project_workbook().unwrap();
        let groups = xlsx_draft_array_ranges(snapshot, &workbook).unwrap();
        assert_eq!(groups.len(), 1);
        assert!(groups[0].dynamic && groups[0].last_row == expected_rows + 1);
        let expected = XlsxCellValue::Formula {
            expr: fixture["storedReference"].as_str().unwrap().into(),
            cached: Some(Box::new(XlsxCellValue::Number(result))),
        };
        assert!(workbook.sheets[0].cells.iter().any(|cell| cell.row == 1 && cell.col == 5 && cell.value == expected));
        assert!(!workbook.sheets[0].cells.iter().any(|cell| cell.row > expected_rows + 1 && (1..=3).contains(&cell.col) && cell.value != XlsxCellValue::Empty));
    };
    let mut reopened = decode_xlsx(&encode_xlsx(&reopened).unwrap()).unwrap();
    verify(&reopened, fixture["initialRows"].as_u64().unwrap() as u32, fixture["result"].as_f64().unwrap());
    for edit in fixture["resize"].as_array().unwrap() {
        enter(&mut reopened, 1, 0, &edit["rows"].to_string());
        reopened = decode_xlsx(&encode_xlsx(&reopened).unwrap()).unwrap();
        verify(&reopened, edit["rows"].as_u64().unwrap() as u32, edit["result"].as_f64().unwrap());
    }
}

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<XlsxEditor>>(create_xlsx_editor).await;
}

#[test]
fn worksheet_styles_materialize_only_requested_formats_with_full_validation() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/💡️inferences/🔢️number-format/🧪️tests/viewport-styles.json")).unwrap();
    let mut snapshot = XlsxEditor::decode_natural_file(include_bytes!("../../../🧪️tests/🧫️fixtures/🔢️number-format/openpyxl.xlsx")).unwrap();
    let count = fixture["styleCount"].as_u64().unwrap() as usize;
    let indices = |name| fixture[name].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize).collect::<Vec<_>>();
    let code = |index| format!("{}{index}{}", fixture["formatPrefix"].as_str().unwrap(), fixture["formatSuffix"].as_str().unwrap());
    let authored = (1..=count).map(|index| {
        let code = code(index).replace('"', "&quot;");
        format!(r#"<numFmt numFmtId="{}" formatCode="{code}"/>"#, 163 + index)
    }).collect::<String>();
    let style_sheet = |bad: Option<usize>| {
        let entries = (1..=count).map(|index| if Some(index) == bad {
            let item = &fixture["invalid"];
            format!(r#"<xf {}="{}"/>"#, item["attribute"].as_str().unwrap(), item["value"].as_str().unwrap())
        } else {
            format!(r#"<xf xfId="0" numFmtId="{}"/>"#, 163 + index)
        }).collect::<String>();
        format!(r#"<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><numFmts>{authored}</numFmts><cellStyleXfs><xf numFmtId="0"/></cellStyleXfs><cellXfs><xf numFmtId="0"/>{entries}</cellXfs></styleSheet>"#)
    };
    snapshot.xml_part_mut("xl/styles.xml").unwrap().document = xml_document_from_text(&style_sheet(None)).unwrap();
    let workbook = snapshot.workbook_part_path().unwrap();
    snapshot.xml_part_mut(&workbook).unwrap().document = xml_document_from_text(
        r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><workbookPr date1904="1"/></workbook>"#,
    ).unwrap();
    let requested = indices("requested");
    let retained = indices("retained");
    let sparse = number_format::prepare_number_formats_for(&snapshot, requested.clone()).unwrap();
    let full = number_format::prepare_number_formats(&snapshot).unwrap();
    for index in 0..=count {
        if retained.contains(&index) {
            let format = sparse.get(index).unwrap();
            assert_eq!(format, full.get(index).unwrap());
            assert_eq!(format.date_system, Some(number_format::XlsxDateSystem::Calendar1904));
            if index > 0 { assert_eq!(format.format_code.as_deref(), Some(code(index).as_str())); }
        } else {
            assert!(sparse.get(index).is_err());
        }
    }
    let invalid = fixture["invalid"]["style"].as_u64().unwrap() as usize;
    snapshot.xml_part_mut("xl/styles.xml").unwrap().document = xml_document_from_text(&style_sheet(Some(invalid))).unwrap();
    assert_eq!(number_format::prepare_number_formats_for(&snapshot, requested).err().as_deref(), fixture["invalid"]["error"].as_str());
}

#[cfg(test)]
mod worksheet_merge_projection_tests {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::array_groups::{covered_merge_anchor, worksheet_merge_ranges};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{SML_NS, SML_NS_STRICT, attr};

    #[test]
    fn merged_ranges_resolve_only_covered_coordinates_after_validation() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../../../🧬️schema/💡️inferences/🧭️cell-address/🧮️array-groups/🔗️merges/merge-coverage.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let namespace = if case["strict"] == true { SML_NS_STRICT } else { SML_NS };
            let ranges = case["ranges"].as_array().unwrap().iter().map(|reference| XmlNode::Element {
                name: "m:mergeCell".into(),
                attrs: reference.as_str().map(|value| vec![attr("ref", value)]).unwrap_or_default(),
                children: Vec::new(),
            }).collect();
            let mut containers = Vec::new();
            if let Some(reference) = case["foreign"].as_str() {
                containers.push(XmlNode::Element {
                    name: "m:mergeCells".into(), attrs: vec![attr("xmlns:m", "urn:fixture:foreign")],
                    children: vec![XmlNode::Element { name: "m:mergeCell".into(), attrs: vec![attr("ref", reference)], children: Vec::new() }],
                });
            }
            containers.push(XmlNode::Element { name: "m:mergeCells".into(), attrs: vec![attr("xmlns:m", namespace)], children: ranges });
            let sheet = XmlNode::Element { name: "worksheet".into(), attrs: vec![attr("xmlns", namespace)], children: containers };
            let actual = worksheet_merge_ranges(&sheet);
            if let Some(error) = case["error"].as_str() {
                assert_eq!(actual.as_ref().err().copied(), Some(error), "{}", case["name"]);
                continue;
            }
            let actual = actual.unwrap();
            let expected: Vec<(u32, u32, u32, u32)> = serde_json::from_value(case["bounds"].clone()).unwrap();
            assert_eq!(actual, expected, "{}", case["name"]);
            for cell in case["cells"].as_array().unwrap() {
                let (row, column) = serde_json::from_value(cell["point"].clone()).unwrap();
                let anchor: Option<(u32, u32)> = serde_json::from_value(cell["anchor"].clone()).unwrap();
                assert_eq!(covered_merge_anchor(&actual, row, column), anchor, "{}", case["name"]);
            }
        }
    }
}
