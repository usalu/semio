use semio_plugin::kernel::{ClipboardError, ClipboardFragment, PasteAnchor, PastePlacement};
use semio_plugin::{MediaClass, MediaForm, MediaType};
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::*;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::{create_xlsx_editor, XlsxEditor};
use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx;
use semio_s_artifact_stdio_xlsx_base::worksheet_pin::{SHEETS_DOMAIN, displayed_index, windows::{SHEET_GRANULARITY, sheet_topology}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxSnapshot, XlsxWorkbook};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{apply_xlsx_mutation, XlsxMutation};

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");
const PREFIX: &str = "stdio.xlsx";

fn cell(row: u32, col: u32, value: XlsxCellValue) -> XlsxCell {
    XlsxCell { row, col, value }
}

fn formula(expr: &str, cached: f64) -> XlsxCellValue {
    XlsxCellValue::Formula { expr: expr.into(), cached: Some(Box::new(XlsxCellValue::Number(cached))) }
}

fn base() -> XlsxSnapshot {
    build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![
            XlsxSheet { name: "Sheet1".into(), cells: vec![cell(1, 0, XlsxCellValue::InlineString("Name".into())), cell(1, 1, XlsxCellValue::Number(10.0)), cell(2, 1, XlsxCellValue::Number(20.0)), cell(3, 1, formula("SUM(B1:B2)", 30.0))] },
            XlsxSheet { name: "Data!1".into(), cells: Vec::new() },
        ],
        ..Default::default()
    })
}

fn ids(cells: &[&str]) -> Vec<String> {
    cells.iter().map(|id| id.to_string()).collect()
}

fn applied(snapshot: &XlsxSnapshot, mutations: &[XlsxMutation]) -> XlsxSnapshot {
    let mut next = snapshot.clone();
    mutations.iter().for_each(|mutation| drop(apply_xlsx_mutation(&mut next, mutation)));
    next
}

fn undone(base: &XlsxSnapshot, mutations: &[XlsxMutation]) -> XlsxSnapshot {
    let mut current = applied(base, mutations);
    for (index, mutation) in mutations.iter().enumerate().rev() {
        let before = applied(base, &mutations[..index]);
        for inverse in <XlsxMutation as protocol::ColdMutation<XlsxSnapshot>>::inverse(mutation, &before).expect("invertible clipboard mutation") {
            apply_xlsx_mutation(&mut current, &inverse);
        }
    }
    current
}

fn value(snapshot: &XlsxSnapshot, sheet: &str, row: u32, column: u32) -> Option<XlsxCellValue> {
    snapshot.project_workbook().unwrap().sheets.iter().find(|candidate| candidate.name == sheet).unwrap().cells.iter().find(|cell| cell.row == row && cell.col == column).map(|cell| cell.value.clone())
}

fn text_fragment(text: &str) -> ClipboardFragment {
    ClipboardFragment { schema: "text".into(), media_type: MediaType { class: MediaClass::Text, form: MediaForm::Document }, dsl_text: text.into(), pack_bytes: None, source_app: "outside".into(), label: String::new() }
}

fn at(column: u32, row: u32, sheet: usize) -> PastePlacement {
    PastePlacement { anchor: PasteAnchor::Original, position: Some([f64::from(column), f64::from(row), sheet as f64]) }
}

#[test]
fn a_range_copies_as_displayed_tab_separated_text_and_a_native_packet_keeping_formulas() {
    let fragment = copy(&base(), &ids(&["rId1!A1", "rId1!B1", "rId1!A2", "rId1!B2", "rId1!A3", "rId1!B3"]), "test", None).unwrap();
    assert_eq!(fragment.dsl_text, "Name\t10\n\t20\n\t30");
    assert_eq!(fragment.label, "Sheet1!A1:B3");
    assert_eq!(fragment.schema, SCHEMA);
    let packet: serde_json::Value = serde_json::from_slice(fragment.pack_bytes.as_deref().unwrap()).unwrap();
    assert_eq!(packet["cells"], serde_json::json!([["Name", 10.0], [null, 20.0], [null, {"formula": "SUM(B1:B2)"}]]));
    assert_eq!((packet["sheet"].as_str(), packet["row"].as_u64(), packet["column"].as_u64()), (Some("Sheet1"), Some(1), Some(0)));
    assert_eq!(copy(&base(), &ids(&["rId1!B2"]), "test", None).unwrap().dsl_text, "20");
}

#[test]
fn native_clipboard_distinguishes_error_values_from_the_same_literal_text() {
    use calamine::{Data, Reader};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/typed-cells.json")).unwrap();
    let error = fixture["error"].as_str().unwrap();
    let error_value = XlsxCellValue::Error(error.into());
    let literal = XlsxCellValue::InlineString(error.into());
    let snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false,
        sheets: vec![
            XlsxSheet { name: "Source".into(), cells: vec![cell(1, 0, error_value.clone()), cell(2, 0, literal.clone())] },
            XlsxSheet { name: "Target".into(), cells: vec![cell(1, 0, literal.clone()), cell(2, 0, error_value.clone())] },
        ],
        shared_strings: Vec::new(),
    });
    let source = serde_json::from_value::<Vec<String>>(fixture["source"].clone()).unwrap();
    let fragment = copy(&snapshot, &source, "test", None).unwrap();
    assert_eq!(fragment.dsl_text, fixture["plainText"].as_str().unwrap());
    assert_eq!(serde_json::from_slice::<serde_json::Value>(fragment.pack_bytes.as_ref().unwrap()).unwrap(), fixture["nativePacket"]);

    let operations = paste(&snapshot, &fragment, &at(0, 1, 1), PREFIX, None).unwrap();
    let pasted = applied(&snapshot, &operations);
    assert_eq!(value(&pasted, "Target", 1, 0), Some(error_value));
    assert_eq!(value(&pasted, "Target", 2, 0), Some(literal.clone()));
    assert_eq!(undone(&snapshot, &operations), snapshot);

    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(encode_xlsx(&pasted).unwrap())).unwrap();
    let cells = oracle.worksheet_range("Target").unwrap();
    assert!(matches!(cells.get_value((0, 0)), Some(Data::Error(_))));
    assert_eq!(cells.get_value((1, 0)), Some(&Data::String(error.into())));

    let text_operations = paste(&snapshot, &text_fragment(&fragment.dsl_text), &at(0, 1, 1), PREFIX, None).unwrap();
    let text_pasted = applied(&snapshot, &text_operations);
    assert_eq!(value(&text_pasted, "Target", 1, 0), Some(literal.clone()));
    assert_eq!(value(&text_pasted, "Target", 2, 0), Some(literal));
}

#[test]
fn a_selection_that_is_empty_malformed_or_across_worksheets_is_refused_without_a_fragment() {
    assert!(matches!(copy(&base(), &[], "test", None), Err(ClipboardError::EmptySelection)));
    assert!(matches!(copy(&base(), &ids(&["rId1!A0"]), "test", None), Err(ClipboardError::ParseFailed(_))));
    assert!(matches!(copy(&base(), &ids(&["nowhere"]), "test", None), Err(ClipboardError::ParseFailed(_))));
    assert!(matches!(copy(&base(), &ids(&["rId1!A1", "rId2!A1"]), "test", None), Err(ClipboardError::ParseFailed(_))));
    assert!(matches!(copy(&base(), &ids(&["Missing!A1"]), "test", None), Err(ClipboardError::ParseFailed(_))));
    assert!(matches!(copy(&base(), &ids(&["rId1!A1", "rId1!XFD1048576"]), "test", None), Err(ClipboardError::ParseFailed(_))));
    assert!(cut(&base(), &[], PREFIX).is_empty());
}

#[test]
fn a_worksheet_name_containing_an_exclamation_mark_addresses_its_cells() {
    assert_eq!(parse_id("rId2!C7"), Some(("rId2", 7, 2)));
    assert_eq!(cell_id("rId2", 7, 2), "rId2!C7");
    assert_eq!(copy(&base(), &ids(&["rId2!C7"]), "test", None).unwrap().label, "Data!1!C7:C7");
}

#[test]
fn cut_clears_the_selected_cells_recalculates_dependents_and_undoes_in_one_step() {
    let snapshot = base();
    let mutations = cut(&snapshot, &ids(&["rId1!B1", "rId1!B2"]), PREFIX);
    let cleared = applied(&snapshot, &mutations);
    assert_eq!((value(&cleared, "Sheet1", 1, 1), value(&cleared, "Sheet1", 2, 1)), (None, None));
    assert_eq!(value(&cleared, "Sheet1", 3, 1), Some(formula("SUM(B1:B2)", 0.0)));
    assert_eq!(value(&cleared, "Sheet1", 1, 0), Some(XlsxCellValue::InlineString("Name".into())));
    assert_eq!(undone(&snapshot, &mutations), snapshot);
    assert!(cut(&snapshot, &ids(&["rId1!D9"]), PREFIX).is_empty(), "vacant cells have nothing to clear");
}

#[test]
fn disjoint_picks_leave_neighboring_cells_out_of_copy_and_cut() {
    use calamine::{Data, Reader};
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let case = &fixture["disjointPick"];
    let snapshot = base();
    for key in ["selected", "selectedWithDuplicate"] {
        let selected: Vec<String> = serde_json::from_value(case[key].clone()).unwrap();
        assert!(matches!(copy(&snapshot, &selected, "test", None), Err(ClipboardError::Refused(fault)) if fault.code.as_str() == "stdio.xlsx.clipboard.disjoint-selection"));
        let mutations = cut(&snapshot, &selected, PREFIX);
        assert!(mutations.is_empty());
        let bytes = encode_xlsx(&applied(&snapshot, &mutations)).unwrap();
        let mut book: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
        let values = book.worksheet_range(case["worksheet"].as_str().unwrap()).unwrap();
        let cell = &case["unselectedCell"];
        let row = cell["row"].as_u64().unwrap() as u32 - 1;
        let column = cell["column"].as_u64().unwrap() as u32;
        assert_eq!(values.get_value((row, column)), Some(&Data::Float(cell["value"].as_f64().unwrap())));
    }
}

#[test]
fn creation_matches_the_independent_array_in_both_profiles() {
    use semio_framework_value::DslValue;
    use semio_plugin::ArtifactEditor;
    use semio_s_artifact_stdio_contract::editing::{BoundedNativeEditingEditor, SnapshotEditingCommand};
    use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::{modes::edit::windows::main, xlsx_cell_command_from_action, xlsx_set_cell_command_emit, XlsxEditorCommand};
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::stamp_workbook_namespaces;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/🔣️.json")).unwrap();
    let definition = create_xlsx_editor();
    let action = definition.commands.iter().find(|command| command.id == main::CREATE_ARRAY_FORMULA).unwrap();
    assert!(!action.in_palette);
    let args = DslValue::Object([
        ("sheetName".into(), DslValue::String(fixture["worksheet"].as_str().unwrap().into())),
        ("range".into(), DslValue::String(fixture["range"].as_str().unwrap().into())),
        ("value".into(), DslValue::String(format!("={}", fixture["formula"].as_str().unwrap()))),
    ].into_iter().collect());
    let combined = DslValue::Object([
        ("sheetName".into(), DslValue::String(fixture["worksheet"].as_str().unwrap().into())),
        ("value".into(), DslValue::String(format!("{} ={}", fixture["range"].as_str().unwrap(), fixture["formula"].as_str().unwrap()))),
    ].into_iter().collect());
    assert!(xlsx_cell_command_from_action(&action.id, Some(&combined)).is_err(), "the range is its own argument");
    let command = xlsx_cell_command_from_action(&action.id, Some(&args)).unwrap();
    let classified = SnapshotEditingCommand::Native(command.clone());
    assert_eq!(XlsxEditor::command_id(&classified), "create-array-formula");
    assert!(XlsxEditor::bounded_first_step_tool_proofs().iter().any(|proof| proof.tool_id() == "create-array-formula"));
    assert!(<XlsxEditor as BoundedNativeEditingEditor>::native_edit_extent(&classified, &base(), &protocol::InteractionState::default()).is_some());
    let bytes = protocol::OpBinary::encode_op(&command).unwrap();
    assert_eq!(<XlsxEditorCommand as protocol::OpBinary>::decode_op(&bytes).unwrap(), command);
    let vacant = decode_xlsx(include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/vacant.xlsx")).unwrap();
    let occupied = decode_xlsx(include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/occupied.xlsx")).unwrap();
    let merged = decode_xlsx(include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/merged.xlsx")).unwrap();
    let expected = decode_xlsx(include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/created.xlsx")).unwrap().project_workbook().unwrap();
    for strict in [false, true] {
        let vacant = stamp_workbook_namespaces(vacant.clone(), strict);
        let occupied = stamp_workbook_namespaces(occupied.clone(), strict);
        let merged = stamp_workbook_namespaces(merged.clone(), strict);
        let run = |snapshot| xlsx_set_cell_command_emit(snapshot, &command, Some(semio_ui_locale::Locale::En), PREFIX);
        let edits = run(&vacant).unwrap().artifact_mutations;
        assert!(matches!(edits.first(), Some(XlsxMutation::CreateArrayFormula(_))));
        let saved = decode_xlsx(&encode_xlsx(&applied(&vacant, &edits)).unwrap()).unwrap();
        assert_eq!(saved.project_workbook().unwrap().sheets, expected.sheets);
        assert!(run(&saved).is_err());
        assert!(run(&occupied).is_err());
        assert!(run(&merged).is_err());
        assert_eq!(undone(&vacant, &edits), vacant);
    }
}

#[semio_framework_async_macros::async_test]
async fn clipboard_operations_respect_array_group_boundaries_in_both_profiles() {
    use semio_plugin::{ArtifactEditor, BuiltNode, Component, TreeWindows, Trigger, UiValue};
    use semio_s_artifact_stdio_contract::editing::{BoundedNativeEditingEditor, SnapshotEditingCommand};
    use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::windows::main::render_for_controller;
    use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::{xlsx_set_cell_emit_fields, XlsxEditorCommand};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::stamp_workbook_namespaces, vocabulary::{SML_NS, SML_NS_STRICT}};
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_cell_target_revision;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️array-formulas/🔣️.json")).unwrap();
    let group = &fixture["groups"][0];
    let sheet = fixture["sheet"].as_str().unwrap();
    let replacement = fixture["cases"].as_array().unwrap().iter().find(|case| case["id"] == "whole-scalar-replace").unwrap();
    let update = fixture["cases"].as_array().unwrap().iter().find(|case| case["id"] == "whole-replace").unwrap();
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    assert!(XlsxEditor::bounded_first_step_tool_proofs().iter().any(|proof| proof.tool_id() == "set-array-formula"));
    fn has_bound_array_editor(node: &BuiltNode, controller: &str, range: &str) -> bool {
        (matches!(node.component, Component::Input(_)) && node.bindings.iter().any(|binding| {
            binding.trigger == Trigger::Commit && binding.action.name.as_str() == "set-array-formula" && binding.action.scope.as_str() == controller
                && matches!(&binding.args, Some(UiValue::Map(args)) if args.iter().any(|(key, value)| key.as_str() == "range" && matches!(value, UiValue::Text(value) if value.as_str() == range)))
        })) || node.children.iter().any(|child| has_bound_array_editor(child, controller, range))
    }
    for profile in fixture["profiles"].as_array().unwrap() {
        let strict = profile == "strict";
        let ns = if strict { SML_NS_STRICT } else { SML_NS };
        let mut snapshot = stamp_workbook_namespaces(base(), strict);
        let xml = format!(r#"<worksheet xmlns="{ns}"><sheetData><row r="2"><c r="A2"><v>1</v></c><c r="{}"><f t="array" ref="{}">{}</f><v>2</v></c></row><row r="4"><c r="B4"><v>6</v></c></row></sheetData></worksheet>"#,
            group["anchor"].as_str().unwrap(), group["range"].as_str().unwrap(), group["formula"].as_str().unwrap());
        snapshot.xml_parts.iter_mut().find(|part| part.path == "xl/worksheets/sheet1.xml").unwrap().document = xml_document_from_text(&xml).unwrap();
        let controller = if strict { "s.stdio.xlsx@ecma-376/strict#editor" } else { "s.stdio.xlsx@ecma-376/transitional#editor" };
        let tree = render_for_controller(&snapshot, semio_ui_locale::Locale::En, &TreeWindows::unhosted(), controller, semio_plugin::UiPublicationRevision(23)).unwrap();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree), |root| {
            assert!(has_bound_array_editor(root, controller, group["range"].as_str().unwrap()));
        });
        for row in 2..=4 {
            let revision = xlsx_cell_target_revision(&snapshot, sheet, row, 1).unwrap();
            let refused = xlsx_set_cell_emit_fields(&snapshot, sheet, row, 1, &revision, "99", None, PREFIX);
            assert!(matches!(refused, Err(fault) if fault.code.as_str() == "stdio.xlsx.array-partial"));
        }
        let revision = xlsx_cell_target_revision(&snapshot, sheet, 2, 1).unwrap();
        let expr = update["formula"].as_str().unwrap();
        let text = format!("={expr}");
        let command = |revision: &str, range: &str| XlsxEditorCommand::SetArrayFormula { sheet_name: sheet.into(), row: 2, column: 1, revision: revision.into(), value: text.clone(), range: range.into() };
        let run = |command| <XlsxEditor as BoundedNativeEditingEditor>::native_edit_mutations(&SnapshotEditingCommand::Native(command), &snapshot);
        assert!(run(command(&revision, "B2:B3")).is_err());
        assert!(run(command("stale", "B2:B4")).is_err());
        let direct = command(&revision, "B2:B4");
        let encoded = protocol::OpBinary::encode_op(&direct).unwrap();
        let decoded = <XlsxEditorCommand as protocol::OpBinary>::decode_op(&encoded).unwrap();
        assert_eq!(decoded, direct);
        let refilled = run(decoded).unwrap();
        let updated = applied(&snapshot, &refilled.artifact_mutations);
        let xml = updated.part_text("xl/worksheets/sheet1.xml").unwrap();
        assert!(xml.contains("t=\"array\"") && xml.contains("ref=\"B2:B4\"") && xml.contains(expr));
        assert_eq!(undone(&snapshot, &refilled.artifact_mutations), snapshot);
        assert!(cut(&snapshot, &ids(&["rId1!B3", "rId1!B4"]), PREFIX).is_empty());
        assert!(paste(&snapshot, &text_fragment("99"), &at(1, 3, 0), PREFIX, None).is_err());
        let cleared = cut(&snapshot, &ids(&["rId1!B2", "rId1!B3", "rId1!B4"]), PREFIX);
        assert!(!cleared.is_empty(), "{profile} the complete selection can clear the sparse array");
        let after_clear = applied(&snapshot, &cleared);
        assert!((2..=4).all(|row| value(&after_clear, sheet, row, 1).is_none()));
        assert_eq!(value(&after_clear, sheet, 2, 0), Some(XlsxCellValue::Number(1.0)));
        assert_eq!(undone(&snapshot, &cleared), snapshot);
        let replaced = paste(&snapshot, &text_fragment(replacement["text"].as_str().unwrap()), &at(1, 2, 0), PREFIX, None).unwrap();
        let after_paste = applied(&snapshot, &replaced);
        for (reference, expected) in replacement["expectedValues"].as_object().unwrap() {
            let id = format!("{sheet}!{reference}");
            let (_, row, column) = parse_id(&id).unwrap();
            assert_eq!(value(&after_paste, sheet, row, column), Some(XlsxCellValue::Number(expected.as_f64().unwrap())));
        }
        assert!(!after_paste.part_text("xl/worksheets/sheet1.xml").unwrap().contains("t=\"array\""));
        assert_eq!(undone(&snapshot, &replaced), snapshot);
    }
}

#[test]
fn a_native_paste_writes_values_and_keeps_formulas_as_formulas_that_recalculate() {
    let snapshot = base();
    let fragment = copy(&snapshot, &ids(&["rId1!B1", "rId1!B2", "rId1!B3"]), "test", None).unwrap();
    let mutations = paste(&snapshot, &fragment, &at(3, 1, 1), PREFIX, None).unwrap();
    let pasted = applied(&snapshot, &mutations);
    assert_eq!(value(&pasted, "Data!1", 1, 3), Some(XlsxCellValue::Number(10.0)));
    assert_eq!(value(&pasted, "Data!1", 2, 3), Some(XlsxCellValue::Number(20.0)));
    assert_eq!(value(&pasted, "Data!1", 3, 3), Some(formula("SUM(D1:D2)", 30.0)), "the relative range follows the paste offset");
    assert_eq!(value(&pasted, "Sheet1", 3, 1), Some(formula("SUM(B1:B2)", 30.0)), "the source stays untouched");
    let inside = paste(&snapshot, &text_fragment("=B1+B2\t=SUM(B1:B3)"), &at(3, 5, 0), PREFIX, None).unwrap();
    let recalculated = applied(&snapshot, &inside);
    assert_eq!(value(&recalculated, "Sheet1", 5, 3), Some(formula("B1+B2", 30.0)));
    assert_eq!(value(&recalculated, "Sheet1", 5, 4), Some(formula("SUM(B1:B3)", 60.0)));
}

#[test]
fn pasting_over_inputs_recalculates_the_dependent_formula_caches_and_undoes_in_one_step() {
    let snapshot = base();
    let mutations = paste(&snapshot, &text_fragment("100\n200"), &at(1, 1, 0), PREFIX, None).unwrap();
    let pasted = applied(&snapshot, &mutations);
    assert_eq!(value(&pasted, "Sheet1", 3, 1), Some(formula("SUM(B1:B2)", 300.0)));
    assert_eq!(undone(&snapshot, &mutations), snapshot);
    let empty = paste(&snapshot, &text_fragment("\t"), &at(1, 1, 0), PREFIX, None).unwrap();
    assert_eq!(value(&applied(&snapshot, &empty), "Sheet1", 1, 1), None, "an empty field clears its target like an emptied typed entry");
    assert!(paste(&snapshot, &text_fragment("10"), &at(1, 1, 0), PREFIX, None).unwrap().is_empty(), "pasting what is already there changes nothing");
}

#[test]
fn outside_tab_separated_text_parses_exactly_like_the_independent_fixture_rows() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    for case in fixture["tabSeparated"].as_array().unwrap() {
        let expected: Vec<Vec<String>> = serde_json::from_value(case["rows"].clone()).unwrap();
        assert_eq!(parse_tab_separated(case["text"].as_str().unwrap()).unwrap(), expected, "{}", case["id"]);
        assert_eq!(parse_tab_separated(&tab_separated(&expected)).unwrap(), expected, "{} survives a round trip", case["id"]);
    }
    assert!(parse_tab_separated("\"open").is_err());
}

#[test]
fn copied_tab_separated_text_respects_the_escaped_byte_capacity() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let capacity = &fixture["tabSeparatedOutputCapacity"];
    let rows = capacity["recordCount"].as_u64().unwrap() as u32;
    let token = capacity["fieldToken"].as_str().unwrap();
    let snapshot = |case: &str| {
        let field = token.repeat(capacity[case].as_u64().unwrap() as usize);
        build_minimal_xlsx(XlsxWorkbook {
            sheets: vec![XlsxSheet {
                name: "Sheet1".into(),
                cells: (1..=rows).map(|row| cell(row, 0, XlsxCellValue::Formula {
                    expr: "SUM(0)".into(),
                    cached: Some(Box::new(XlsxCellValue::InlineString(field.clone()))),
                })).collect(),
            }],
            ..Default::default()
        })
    };
    let selection: Vec<_> = (1..=rows).map(|row| format!("rId1!A{row}")).collect();
    let accepted = copy(&snapshot("acceptedTokenCount"), &selection, "test", None).unwrap();
    assert_eq!(accepted.dsl_text.len() as u64, capacity["acceptedBytes"].as_u64().unwrap());
    assert!(matches!(copy(&snapshot("rejectedTokenCount"), &selection, "test", None), Err(ClipboardError::ParseFailed(_))));
}

#[test]
fn outside_tab_separated_text_respects_the_cell_capacity() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let limit = &fixture["tabSeparatedCapacity"];
    let record = limit["record"].as_str().unwrap();
    let allowed = limit["allowedRecords"].as_u64().unwrap() as usize;
    assert_eq!(parse_tab_separated(&record.repeat(allowed)).unwrap().len(), allowed);
    assert!(parse_tab_separated(&record.repeat(allowed + 1)).is_err());
}

#[test]
fn pasted_text_infers_types_identically_to_typed_entry_and_saves_what_calamine_and_the_fixture_expect() {
    use calamine::{Data, Reader};
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let case = &fixture["paste"];
    let empty = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], ..Default::default() });
    let address = format!("Sheet1!{}", case["at"].as_str().unwrap());
    let target = parse_id(&address).unwrap();
    let mutations = paste(&empty, &text_fragment(case["text"].as_str().unwrap()), &at(target.2, target.1, 0), PREFIX, None).unwrap();
    let pasted = applied(&empty, &mutations);
    let bytes = encode_xlsx(&pasted).unwrap();
    if let Ok(directory) = std::env::var("SEMIO_XLSX_CLIPBOARD_ORACLE_OUT") {
        std::fs::write(std::path::Path::new(&directory).join("pasted.xlsx"), &bytes).unwrap();
    }
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    let values = reference.worksheet_range("Sheet1").unwrap();
    let formulas = reference.worksheet_formula("Sheet1").unwrap();
    for (address, expected) in case["cells"].as_object().unwrap() {
        let (_, row, column) = parse_id(&format!("Sheet1!{address}")).unwrap();
        let position = (row - 1, column);
        let (native, shown) = (value(&pasted, "Sheet1", row, column).unwrap(), values.get_value(position).unwrap());
        match expected["type"].as_str().unwrap() {
            "n" => assert_eq!((&native, shown), (&XlsxCellValue::Number(expected["value"].as_f64().unwrap()), &Data::Float(expected["value"].as_f64().unwrap())), "{address}"),
            "b" => assert_eq!((&native, shown), (&XlsxCellValue::Boolean(true), &Data::Bool(true)), "{address}"),
            "s" => assert_eq!((native, shown), (XlsxCellValue::InlineString(expected["value"].as_str().unwrap().into()), &Data::String(expected["value"].as_str().unwrap().into())), "{address}"),
            "f" => {
                assert_eq!(native, formula(expected["formula"].as_str().unwrap(), expected["cached"].as_f64().unwrap()), "{address}");
                assert_eq!(formulas.get_value(position).map(String::as_str), expected["formula"].as_str(), "{address}");
                assert_eq!(shown, &Data::Float(expected["cached"].as_f64().unwrap()), "{address}");
            }
            other => panic!("unknown fixture type {other}"),
        }
    }
    let typed = |text: &str| match text {
        "42" => XlsxCellValue::Number(42.0),
        "-1.5" => XlsxCellValue::Number(-1.5),
        "TRUE" => XlsxCellValue::Boolean(true),
        "false" => XlsxCellValue::Boolean(false),
        "=1+1" => XlsxCellValue::Formula { expr: "1+1".into(), cached: Some(Box::new(XlsxCellValue::Number(2.0))) },
        "'007" => XlsxCellValue::InlineString("007".into()),
        other => XlsxCellValue::InlineString(other.into()),
    };
    for text in ["42", "-1.5", "TRUE", "false", "=1+1", "'007", "plain", "1,5", "  "] {
        let sheet = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], ..Default::default() });
        let one = applied(&sheet, &paste(&sheet, &text_fragment(text), &at(0, 1, 0), PREFIX, None).unwrap());
        assert_eq!(value(&one, "Sheet1", 1, 0).unwrap(), typed(text), "'{text}' pastes as it types");
    }
}

#[test]
fn a_paste_skips_vacancies_and_unchanged_cells_while_refreshing_changed_inputs() {
    use calamine::{Data, Reader};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/no-op-paste.json")).unwrap();
    let snapshot = base();
    let paste_text = |key: &str| paste(&snapshot, &text_fragment(fixture[key].as_str().unwrap()), &at(0, 1, 0), PREFIX, None).unwrap();
    assert!(paste_text("unchanged").is_empty());
    let changes = paste_text("changed");
    assert_eq!(changes.len(), 2);
    let next = applied(&snapshot, &changes);
    let expected_input = fixture["input"].as_f64().unwrap();
    let expected_formula = fixture["formula"].as_str().unwrap();
    let expected_cache = fixture["cache"].as_f64().unwrap();
    assert_eq!(value(&next, "Sheet1", 2, 0), None);
    assert_eq!(value(&next, "Sheet1", 2, 1), Some(XlsxCellValue::Number(expected_input)));
    assert_eq!(value(&next, "Sheet1", 3, 1), Some(formula(expected_formula, expected_cache)));
    assert_eq!(undone(&snapshot, &changes), snapshot);
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(encode_xlsx(&next).unwrap())).unwrap();
    let cells = oracle.worksheet_range("Sheet1").unwrap();
    assert!(matches!(cells.get_value((1, 0)), Some(Data::Empty) | None));
    assert_eq!(cells.get_value((1, 1)), Some(&Data::Float(expected_input)));
    assert_eq!(cells.get_value((2, 1)), Some(&Data::Float(expected_cache)));
    assert_eq!(oracle.worksheet_formula("Sheet1").unwrap().get_value((2, 1)).map(String::as_str), Some(expected_formula));
}

#[test]
fn a_native_round_trip_through_copy_and_paste_reproduces_text_that_only_looks_like_other_types() {
    let snapshot = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![cell(1, 0, XlsxCellValue::InlineString("007".into())), cell(1, 1, XlsxCellValue::InlineString("=literal".into())), cell(1, 2, XlsxCellValue::Boolean(true)), cell(1, 3, XlsxCellValue::InlineString("tab\there".into()))] }],
        ..Default::default()
    });
    let fragment = copy(&snapshot, &ids(&["rId1!A1", "rId1!B1", "rId1!C1", "rId1!D1"]), "test", None).unwrap();
    assert_eq!(fragment.dsl_text, "'007\t'=literal\tTRUE\t\"tab\there\"");
    let copied = applied(&snapshot, &paste(&snapshot, &fragment, &at(0, 3, 0), PREFIX, None).unwrap());
    for column in 0..4 {
        assert_eq!(value(&copied, "Sheet1", 3, column), value(&snapshot, "Sheet1", 1, column), "column {column}");
    }
}

#[test]
fn placement_anchors_the_paste_at_the_top_left_of_the_selection_unless_a_position_is_named() {
    let snapshot = base();
    let resolved = placement(&snapshot, &ids(&["rId2!D4", "rId2!C6"]), PastePlacement::default());
    assert_eq!(resolved.position, Some([2.0, 4.0, 1.0]));
    assert_eq!(placement(&snapshot, &ids(&["rId2!D4"]), at(9, 9, 0)).position, Some([9.0, 9.0, 0.0]));
    assert_eq!(placement(&snapshot, &[], PastePlacement::default()).position, None);
    let grid = text_fragment("a\tb\nc\td");
    let anchored = |anchor| PastePlacement { anchor, position: Some([4.0, 5.0, 0.0]) };
    for (anchor, top_left) in [(PasteAnchor::TopLeft, (5, 4)), (PasteAnchor::BottomRight, (4, 3)), (PasteAnchor::TopRight, (5, 3)), (PasteAnchor::BottomLeft, (4, 4))] {
        let pasted = applied(&snapshot, &paste(&snapshot, &grid, &anchored(anchor), PREFIX, None).unwrap());
        assert_eq!(value(&pasted, "Sheet1", top_left.0, top_left.1), Some(XlsxCellValue::InlineString("a".into())), "{anchor:?}");
    }
    assert!(paste(&snapshot, &grid, &at(16_383, 1, 0), PREFIX, None).is_err(), "a paste may not leave the column grid");
    assert!(paste(&snapshot, &grid, &at(0, 1_048_576, 0), PREFIX, None).is_err(), "a paste may not leave the row grid");
    assert!(paste(&snapshot, &grid, &at(0, 1, 7), PREFIX, None).is_err(), "the target worksheet must exist");
    assert!(paste(&snapshot, &text_fragment(""), &at(0, 1, 0), PREFIX, None).is_err(), "empty text holds no cells");
    assert!(paste(&snapshot, &ClipboardFragment { schema: SCHEMA.into(), pack_bytes: None, ..text_fragment("x") }, &at(0, 1, 0), PREFIX, None).is_err());
}

#[test]
fn the_editor_wires_copy_cut_and_paste_through_the_framework_selection_domain() {
    use semio_plugin::app::{InteractionHoverState, InteractionView};
    use semio_plugin::{ArtifactEditor, ArtifactView, ConfigView, HistoryView, NoConfig};
    let snapshot = base();
    let selection = |cells: &[&str]| {
        let mut state = protocol::InteractionState::default();
        state.selection.insert(CELLS_DOMAIN.into(), protocol::DomainSelection { anchor_id: cells.first().map(|id| id.to_string()), granularity: CELL_GRANULARITY.into(), ids: ids(cells) });
        let sheet = cells.first().and_then(|id| parse_id(id)).map(|(id, _, _)| id.to_string());
        state.selection.insert(SHEETS_DOMAIN.into(), protocol::DomainSelection { anchor_id: sheet.clone(), granularity: SHEET_GRANULARITY.into(), ids: sheet.into_iter().collect() });
        state
    };
    let (hover, history, config) = (InteractionHoverState::default(), HistoryView::empty(), NoConfig::default());
    let document = ArtifactView::new(&snapshot, &history);
    let configuration = ConfigView { snapshot: &config, window: None };
    let peers = semio_plugin::app::PeerPresenceRoot::EMPTY;
    let references = std::collections::BTreeMap::new();
    let state = selection(&["rId1!B1", "rId1!B2"]);
    let view = InteractionView::new(&state, &hover, &peers, &references);
    assert!(XlsxEditor::clipboard_media_type().is_some());
    let fragment = XlsxEditor::copy_fragment(&document, &configuration, &view).unwrap();
    assert_eq!(fragment.dsl_text, "10\n20");
    let cut = XlsxEditor::cut_operations(&document, &configuration, &view);
    assert_eq!(cut.len(), 3, "two removals and the recalculated dependent");
    let target = selection(&["rId2!C2"]);
    let target_view = InteractionView::new(&target, &hover, &peers, &references);
    let resolved = XlsxEditor::paste_placement(&document, &configuration, &target_view, PastePlacement::default()).unwrap();
    let emitted = XlsxEditor::paste_emit(&document, &configuration, &fragment, &resolved).unwrap();
    let pasted = applied(&snapshot, &emitted.artifact_mutations);
    assert_eq!((value(&pasted, "Data!1", 2, 2), value(&pasted, "Data!1", 3, 2)), (Some(XlsxCellValue::Number(10.0)), Some(XlsxCellValue::Number(20.0))));
    let definition = create_xlsx_editor();
    assert!(definition.interactions.iter().any(|interaction| interaction.id == CELLS_DOMAIN));
    assert!(definition.window_kinds.iter().any(|window| window.interactions.iter().any(|reference| reference.as_str() == CELLS_DOMAIN)));
}

#[test]
fn pasted_formulas_shift_relative_references_like_the_independent_translator_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    for case in fixture["shift"].as_array().unwrap() {
        let (_, from_row, from_column) = parse_id(&format!("S!{}", case["from"].as_str().unwrap())).unwrap();
        let (_, to_row, to_column) = parse_id(&format!("S!{}", case["to"].as_str().unwrap())).unwrap();
        let shifted = shift::shift_formula(&case["formula"].as_str().unwrap()[1..], i64::from(to_row) - i64::from(from_row), i64::from(to_column) - i64::from(from_column));
        assert_eq!(format!("={shifted}"), case["expected"].as_str().unwrap(), "{}", case["id"]);
    }
    for case in fixture["shiftOffGrid"].as_array().unwrap() {
        let (rows, columns) = (case["rows"].as_i64().unwrap(), case["columns"].as_i64().unwrap());
        assert_eq!(shift::shift_formula(&case["formula"].as_str().unwrap()[1..], rows, columns), case["expected"].as_str().unwrap()[1..], "{}", case["id"]);
    }
}

#[test]
fn a_native_paste_moves_relative_references_with_the_offset_and_keeps_absolute_ones() {
    let snapshot = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![cell(1, 0, XlsxCellValue::Number(2.0)), cell(1, 1, XlsxCellValue::Number(3.0)), cell(1, 2, formula("A1*$B$1", 6.0))] }],
        ..Default::default()
    });
    let fragment = copy(&snapshot, &ids(&["rId1!C1"]), "test", None).unwrap();
    let down = applied(&snapshot, &paste(&snapshot, &fragment, &at(2, 2, 0), PREFIX, None).unwrap());
    assert_eq!(value(&down, "Sheet1", 2, 2), Some(formula("A2*$B$1", 0.0)));
    let off = paste(&snapshot, &fragment, &at(0, 1, 0), PREFIX, None).unwrap();
    assert!(matches!(value(&applied(&snapshot, &off), "Sheet1", 1, 0), Some(XlsxCellValue::Formula { expr, .. }) if expr == "#REF!*$B$1"));
}

#[test]
fn clipboard_copy_reads_arrays_from_the_selected_worksheet_part() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let case = &fixture["arrayCopyByRelationship"];
    let parts = case["parts"].as_array().unwrap();
    let title = case["worksheetName"].as_str().unwrap();
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook {
        sheets: parts.iter().map(|_| XlsxSheet { name: title.into(), cells: Vec::new() }).collect(),
        ..Default::default()
    });
    for part in parts {
        let path = part["path"].as_str().unwrap();
        snapshot.xml_parts.iter_mut().find(|entry| entry.path == path).unwrap().document =
            xml_document_from_text(part["xml"].as_str().unwrap()).unwrap();
    }
    let protected = ids(&[case["protectedPick"].as_str().unwrap()]);
    assert!(matches!(copy(&snapshot, &protected, "test", None), Err(ClipboardError::Refused(fault)) if fault.code.as_str() == "stdio.xlsx.clipboard.array-partial"));
    let selected = ids(&[case["selectedPick"].as_str().unwrap()]);
    let fragment = copy(&snapshot, &selected, "test", None).unwrap();
    assert_eq!(fragment.dsl_text, case["expectedText"].as_str().unwrap());
    assert_eq!(serde_json::from_slice::<serde_json::Value>(fragment.pack_bytes.as_ref().unwrap()).unwrap()["arrays"], serde_json::json!([]));
    let cut_picks: Vec<String> = serde_json::from_value(case["cutPicks"].clone()).unwrap();
    assert!(cut(&snapshot, &cut_picks, PREFIX).is_empty());
    let (column, row, ordinal): (u32, u32, usize) = serde_json::from_value(case["pasteTarget"].clone()).unwrap();
    assert!(matches!(paste(&snapshot, &fragment, &at(column, row, ordinal), PREFIX, None), Err(ClipboardError::ParseFailed(_))));
}

#[test]
fn native_array_copy_preserves_group_and_relocates_formula_atomically() {
    use calamine::Reader;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::stamp_workbook_namespaces;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{SML_NS, SML_NS_STRICT};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let case = &fixture["arrayClipboard"];
    for strict in [false, true] {
        let mut snapshot = stamp_workbook_namespaces(base(), strict);
        let ns = if strict { SML_NS_STRICT } else { SML_NS };
        let xml = format!(r#"<worksheet xmlns="{ns}"><sheetData><row r="2"><c r="A2"><v>1</v></c><c r="B2"><f t="array" ref="B2:B4">{}</f><v>2</v></c></row><row r="3"><c r="A3"><v>2</v></c><c r="B3"><v>4</v></c></row><row r="4"><c r="A4"><v>3</v></c><c r="B4"><v>6</v></c></row></sheetData></worksheet>"#, case["sourceFormula"].as_str().unwrap());
        snapshot.xml_parts.iter_mut().find(|part| part.path == "xl/worksheets/sheet1.xml").unwrap().document = xml_document_from_text(&xml).unwrap();
        for selected in [ids(&["rId1!B2", "rId1!B3"]), ids(&["rId1!B3"])] {
            assert!(matches!(copy(&snapshot, &selected, "test", None), Err(ClipboardError::Refused(fault)) if fault.code.as_str() == "stdio.xlsx.clipboard.array-partial"));
        }
        let fragment = copy(&snapshot, &ids(&["rId1!A2", "rId1!B2", "rId1!A3", "rId1!B3", "rId1!A4", "rId1!B4"]), "test", None).unwrap();
        assert_eq!(fragment.dsl_text, case["text"].as_str().unwrap());
        let edits = paste(&snapshot, &fragment, &at(3, 6, 0), PREFIX, None).unwrap();
        assert!(edits.iter().any(|edit| matches!(edit, XlsxMutation::CreateArrayFormula(_))));
        let pasted = applied(&snapshot, &edits);
        let xml = pasted.part_text("xl/worksheets/sheet1.xml").unwrap();
        assert!(xml.contains(r#"ref="E6:E8""#) && xml.contains(case["destinationFormula"].as_str().unwrap()));
        assert_eq!(undone(&snapshot, &edits), snapshot);
        let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(encode_xlsx(&pasted).unwrap())).unwrap();
        let formulas = oracle.worksheet_formula("Sheet1").unwrap();
        let values = oracle.worksheet_range("Sheet1").unwrap();
        assert_eq!(formulas.get_value((5, 4)).map(String::as_str), case["destinationFormula"].as_str());
        for (i, expected) in case["cached"].as_array().unwrap().iter().enumerate() {
            assert_eq!(values.get_value((5 + i as u32, 4)), Some(&calamine::Data::Float(expected.as_f64().unwrap())));
        }
        assert!(paste(&snapshot, &fragment, &at(0, 2, 0), PREFIX, None).unwrap().is_empty());
        let mut replacement = fragment.clone();
        let mut packet: serde_json::Value = serde_json::from_slice(fragment.pack_bytes.as_ref().unwrap()).unwrap();
        packet["arrays"][0]["formula"] = case["replacementFormula"].clone();
        packet["cells"][0][1]["formula"] = case["replacementFormula"].clone();
        replacement.pack_bytes = Some(serde_json::to_vec(&packet).unwrap());
        let updates = paste(&snapshot, &replacement, &at(0, 2, 0), PREFIX, None).unwrap();
        assert!(matches!(updates.first(), Some(XlsxMutation::UpdateArrayFormula(_))));
        let replaced = applied(&snapshot, &updates);
        assert_eq!(undone(&snapshot, &updates), snapshot);
        let mut replaced_oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(encode_xlsx(&replaced).unwrap())).unwrap();
        let replaced_formulas = replaced_oracle.worksheet_formula("Sheet1").unwrap();
        assert_eq!(replaced_formulas.get_value((1, 1)).map(String::as_str), case["replacementFormula"].as_str());
        let replaced_values = replaced_oracle.worksheet_range("Sheet1").unwrap();
        for (offset, expected) in case["replacementCached"].as_array().unwrap().iter().enumerate() {
            assert_eq!(replaced_values.get_value((1 + offset as u32, 1)), Some(&calamine::Data::Float(expected.as_f64().unwrap())));
        }
        let occupied = applied(&snapshot, &paste(&snapshot, &text_fragment("99"), &at(4, 7, 0), PREFIX, None).unwrap());
        assert!(paste(&occupied, &fragment, &at(3, 6, 0), PREFIX, None).is_err());
        let plain = applied(&snapshot, &paste(&snapshot, &text_fragment(&fragment.dsl_text), &at(3, 6, 0), PREFIX, None).unwrap());
        assert!(!plain.part_text("xl/worksheets/sheet1.xml").unwrap().contains(r#"ref="E6:E8""#));
        let mut malformed = fragment.clone();
        let mut packet: serde_json::Value = serde_json::from_slice(malformed.pack_bytes.as_ref().unwrap()).unwrap();
        let mut extra_key = packet.clone();
        extra_key["arrays"][0]["unexpected"] = true.into();
        malformed.pack_bytes = Some(serde_json::to_vec(&extra_key).unwrap());
        assert!(matches!(paste(&snapshot, &malformed, &at(3, 6, 0), PREFIX, None), Err(ClipboardError::ParseFailed(_))));
        extra_key = packet.clone();
        extra_key["sheet"] = 2.into();
        malformed.pack_bytes = Some(serde_json::to_vec(&extra_key).unwrap());
        assert!(matches!(paste(&snapshot, &malformed, &at(3, 6, 0), PREFIX, None), Err(ClipboardError::ParseFailed(_))));
        let mut overlapping = packet.clone();
        overlapping["arrays"].as_array_mut().unwrap().push(packet["arrays"][0].clone());
        malformed.pack_bytes = Some(serde_json::to_vec(&overlapping).unwrap());
        assert!(matches!(paste(&snapshot, &malformed, &at(3, 6, 0), PREFIX, None), Err(ClipboardError::ParseFailed(_))));
        packet["arrays"][0]["bottom"] = 999999.into();
        malformed.pack_bytes = Some(serde_json::to_vec(&packet).unwrap());
        assert!(paste(&snapshot, &malformed, &at(3, 6, 0), PREFIX, None).is_err());
    }
}

#[semio_framework_async_macros::async_test]
async fn worksheet_navigation_selects_the_existing_sheet_and_falls_back_when_stale() {
    use calamine::Reader;
    use semio_plugin::app::{InteractionHoverState, InteractionView};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/worksheet-selection.json")).unwrap();
    assert_eq!(fixture["domain"], SHEETS_DOMAIN);
    assert_eq!(fixture["granularity"], SHEET_GRANULARITY);
    let grid = fixture["grid"].as_str().unwrap();
    let navigator = fixture["navigator"].as_str().unwrap();
    let definition = create_xlsx_editor();
    for window in &definition.window_kinds {
        let has_sheet_domain = window.interactions.iter().any(|domain| domain.as_str() == SHEETS_DOMAIN);
        assert_eq!(has_sheet_domain, window.id == grid || window.id == navigator, "{}", window.id);
        if window.id == navigator { assert!(!window.interactions.iter().any(|domain| domain.as_str() == CELLS_DOMAIN)); }
    }
    assert!(definition.actions.iter().any(|action| action.id == "interactionSelect"));
    let worksheet_domain = definition.interactions.iter().find(|domain| domain.id == SHEETS_DOMAIN).unwrap();
    assert!(matches!(worksheet_domain.hierarchy, semio_plugin::HierarchyProvider::Topology));
    let outline = worksheet_domain.outline().await;
    for id in fixture["gridOptions"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()) {
        assert!(definition.window_kinds.iter().find(|window| window.id == grid).unwrap().actions.iter().any(|action| action.id == id), "{id} is a grid action");
        assert!(!definition.window_kinds.iter().find(|window| window.id == navigator).unwrap().actions.iter().any(|action| action.id == id));
        assert!(!definition.actions.iter().any(|action| action.id == id));
    }
    for id in fixture["cellCommands"].as_array().unwrap().iter().chain(fixture["transferCommands"].as_array().unwrap()).map(|id| id.as_str().unwrap()) {
        assert!(definition.commands.iter().any(|command| command.id == id), "{id} is an app command");
        assert!(definition.window_kinds.iter().all(|window| window.actions.iter().all(|action| action.id != id)), "{id} is on no window kind");
    }
    let hover = InteractionHoverState::default();
    let peers = semio_plugin::app::PeerPresenceRoot::EMPTY;
    let references = std::collections::BTreeMap::new();
    for case in fixture["cases"].as_array().unwrap() {
        let index: Vec<(String, String)> = case["sheets"].as_array().unwrap().iter().map(|sheet| (sheet[0].as_str().unwrap().into(), sheet[1].as_str().unwrap().into())).collect();
        let topology = sheet_topology(&index);
        let actual: Vec<_> = topology.domains[SHEETS_DOMAIN].ordered.iter().map(|node| node.id.as_str()).collect();
        let expected: Vec<_> = index.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(actual, expected);
        let workbook = XlsxWorkbook { date_1904: false, sheets: index.iter().map(|(_, name)| XlsxSheet { name: name.clone(), cells: Vec::new() }).collect(), shared_strings: Vec::new() };
        let snapshot = build_minimal_xlsx(workbook);
        if !index.is_empty() {
            let bytes = encode_xlsx(&snapshot).unwrap();
            let reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
            assert_eq!(reference.sheet_names(), index.iter().map(|(_, name)| name.as_str()).collect::<Vec<_>>());
        }
        let ids = case["selected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect::<Vec<_>>();
        let mut state = protocol::InteractionState::default();
        state.selection.insert(SHEETS_DOMAIN.into(), protocol::DomainSelection { anchor_id: ids.first().cloned(), granularity: SHEET_GRANULARITY.into(), ids });
        let view = InteractionView::new(&state, &hover, &peers, &references);
        assert_eq!(displayed_index(&snapshot, &index, None, &view).map(|position| index[position].1.as_str()), case["expected"].as_str());
        let validated = protocol::validate_state(&[outline.clone()], &topology, &state).await;
        let retained = validated.selection.get(SHEETS_DOMAIN).map(|selection| selection.ids.as_slice()).unwrap_or_default();
        let expected_ids: Vec<_> = state.selection[SHEETS_DOMAIN].ids.iter().filter(|id| index.iter().any(|(sheet_id, _)| sheet_id == *id)).cloned().collect();
        assert_eq!(retained, expected_ids);
    }
}

#[test]
fn worksheet_relationship_identity_survives_rename_and_reorder() {
    use calamine::Reader;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{move_sheet::MoveSheet, rename_sheet::RenameSheet};
    let original = base();
    let before = project_worksheet_index(&original).unwrap();
    let renamed = applied(&original, &[XlsxMutation::RenameSheet(RenameSheet { name: "Data!1".into(), new_name: "Renamed".into() })]);
    let moved = applied(&renamed, &[XlsxMutation::MoveSheet(MoveSheet { name: "Renamed".into(), index: 0 })]);
    let after = project_worksheet_index(&moved).unwrap();
    assert_eq!(after[0], (before[1].0.clone(), "Renamed".into()));
    assert_eq!(after[1], before[0]);
    let bytes = encode_xlsx(&moved).unwrap();
    let reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(reference.sheet_names(), after.iter().map(|(_, name)| name.as_str()).collect::<Vec<_>>());
}

#[test]
fn picked_cell_survives_worksheet_rename_and_move_for_clipboard_operations() {
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{move_sheet::MoveSheet, rename_sheet::RenameSheet};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/worksheet-selection.json")).unwrap();
    let cell = &fixture["cellSelection"];
    let selected = vec![format!("{}!{}", cell["relationshipId"].as_str().unwrap(), cell["address"].as_str().unwrap())];
    let original = base();
    let renamed = applied(&original, &[XlsxMutation::RenameSheet(RenameSheet { name: "Sheet1".into(), new_name: cell["renamed"].as_str().unwrap().into() })]);
    let moved = applied(&renamed, &[XlsxMutation::MoveSheet(MoveSheet { name: cell["renamed"].as_str().unwrap().into(), index: 1 })]);
    for (snapshot, ordinal) in [(&original, 0.0), (&renamed, 0.0), (&moved, 1.0)] {
        assert_eq!(copy(snapshot, &selected, "test", None).unwrap().dsl_text, cell["expectedText"].as_str().unwrap());
        assert_eq!(placement(snapshot, &selected, PastePlacement::default()).position, Some([1.0, 1.0, ordinal]));
        assert!(!cut(snapshot, &selected, PREFIX).is_empty());
    }
}

#[test]
fn a_new_worksheet_does_not_reuse_the_identity_of_a_deleted_sheet() {
    use calamine::Reader;
    use protocol::ColdMutation;
    use semio_s_artifact_stdio_contract::editing::SnapshotEditingEditor;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{insert_sheet::InsertSheet, remove_sheet::RemoveSheet};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/worksheet-selection.json")).unwrap();
    let case = &fixture["identityNonReuse"];
    let operation = |seed: &str| semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: case["document"].as_str().unwrap().into(), operation_id: 1, generation: 1, canonical_base_revision: [0; 32], authoring_seed: seed.into(), retained: semio_s_artifact_stdio_contract::editing::ample_close_grant() };
    let name = case["worksheet"].as_str().unwrap();
    let before = base();
    let insert = |snapshot: &XlsxSnapshot, seed: &str| {
        let sheet = XlsxSheet { name: name.into(), cells: Vec::new() };
        let raw = XlsxMutation::InsertSheet(InsertSheet::minted(snapshot, sheet, None).unwrap());
        let emit = semio_plugin::Emit { artifact_mutations: vec![raw], ..Default::default() };
        XlsxEditor::finalize_edit_emission(emit, snapshot, &operation(seed)).unwrap().artifact_mutations
    };
    let first = applied(&before, &insert(&before, case["firstSeed"].as_str().unwrap()));
    let same_base_second = applied(&before, &insert(&before, case["secondSeed"].as_str().unwrap()));
    let old_id = project_worksheet_index(&first).unwrap().last().unwrap().0.clone();
    assert_ne!(old_id, project_worksheet_index(&same_base_second).unwrap().last().unwrap().0);
    let removal = XlsxMutation::RemoveSheet(RemoveSheet { name: name.into() });
    let inverse = removal.inverse(&first).unwrap();
    let deleted = applied(&first, &[removal]);
    let restored = applied(&deleted, &inverse);
    assert_eq!(project_worksheet_index(&restored).unwrap().last().unwrap().0, old_id);
    let replacement = applied(&deleted, &insert(&deleted, case["secondSeed"].as_str().unwrap()));
    let new_id = project_worksheet_index(&replacement).unwrap().last().unwrap().0.clone();
    assert_ne!(old_id, new_id);
    let index = project_worksheet_index(&replacement).unwrap();
    let state = protocol::InteractionState { selection: [(SHEETS_DOMAIN.into(), protocol::DomainSelection { anchor_id: Some(old_id.clone()), granularity: SHEET_GRANULARITY.into(), ids: vec![old_id] })].into_iter().collect(), ..Default::default() };
    let hover = semio_plugin::app::InteractionHoverState::default();
    let peers = semio_plugin::app::PeerPresenceRoot::EMPTY;
    let references = std::collections::BTreeMap::new();
    let view = semio_plugin::app::InteractionView::new(&state, &hover, &peers, &references);
    assert_eq!(displayed_index(&replacement, &index, None, &view), Some(0));
    let bytes = encode_xlsx(&replacement).unwrap();
    let reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(reference.sheet_names(), index.iter().map(|(_, name)| name.as_str()).collect::<Vec<_>>());
}

#[test]
fn worksheet_operation_identity_uses_the_bound_relationship_attribute() {
    use calamine::Reader;
    use semio_s_artifact_stdio_contract::editing::SnapshotEditingEditor;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{inferences::workbook::project_worksheet_index, vocabulary::R_NS};
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::insert_sheet::InsertSheet;
    use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/worksheet-operation-identity.json")).unwrap();
    let snapshot = base();
    for case in cases.as_array().unwrap() {
        let field = |key: &str| case[key].as_str().unwrap();
        let operation = semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "worksheet".into(), operation_id: 1, generation: 1, canonical_base_revision: [0; 32], authoring_seed: "worksheet namespace".into(), retained: semio_s_artifact_stdio_contract::editing::ample_close_grant() };
        let mut insert = InsertSheet::minted(&snapshot, XlsxSheet { name: "New".into(), cells: Vec::new() }, None).unwrap();
        let slot = insert.slot.as_mut().unwrap();
        let old = slot.relationship.id.clone();
        let XmlNode::Element { attrs, .. } = &mut slot.entry else { panic!("worksheet element") };
        let namespace = field("namespace");
        let prefix = field("prefix");
        let foreign_name = format!("{prefix}:id");
        attrs.insert(0, XmlAttr { name: format!("xmlns:{prefix}"), value: namespace.into() });
        attrs.insert(1, XmlAttr { name: foreign_name.clone(), value: old.clone() });
        if field("binding") == "local" {
            let relationship = attrs.iter_mut().find(|attr| attr.name == "r:id").unwrap();
            relationship.name = "local:id".into();
            attrs.insert(0, XmlAttr { name: "xmlns:local".into(), value: R_NS.into() });
        }
        let write = semio_plugin::InteractionWrite::replace(SHEETS_DOMAIN, SHEET_GRANULARITY, [old.clone()]);
        let emission = semio_plugin::Emit { artifact_mutations: vec![XlsxMutation::InsertSheet(insert)], interaction_writes: vec![write], ..Default::default() };
        let finalized = XlsxEditor::finalize_edit_emission(emission, &snapshot, &operation).unwrap();
        let [XlsxMutation::InsertSheet(new)] = finalized.artifact_mutations.as_slice() else { panic!("worksheet insertion") };
        let slot = new.slot.as_ref().unwrap();
        let changed = slot.relationship.id.clone();
        assert_ne!(changed, old, "{}", field("name"));
        assert_eq!(finalized.interaction_writes[0].targets[0].id, changed);
        let XmlNode::Element { attrs, .. } = &slot.entry else { panic!("worksheet element") };
        assert_eq!(attrs.iter().find(|attr| attr.name == foreign_name).unwrap().value, old);
        let updated = applied(&snapshot, &finalized.artifact_mutations);
        assert_eq!(project_worksheet_index(&updated).unwrap().last().unwrap().0, changed);
        let reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(encode_xlsx(&updated).unwrap())).unwrap();
        assert_eq!(reference.sheet_names().last().unwrap(), "New");
    }
}

#[test]
fn paste_without_a_local_sheet_choice_targets_the_saved_active_sheet() {
    use calamine::{Data, Reader};
    use semio_plugin::{ArtifactEditor, ArtifactView, ConfigView, HistoryView, NoConfig};
    use semio_plugin::app::{InteractionHoverState, InteractionView, PeerPresenceRoot};
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
    let snapshot = decode_xlsx(include_bytes!("../../../../📌️worksheet-pin/🧪️tests/🧫️fixtures/active-tab.xlsx")).unwrap();
    let (state, hover, history, config) = (protocol::InteractionState::default(), InteractionHoverState::default(), HistoryView::empty(), NoConfig::default());
    let references = std::collections::BTreeMap::new();
    let view = InteractionView::new(&state, &hover, &PeerPresenceRoot::EMPTY, &references);
    let document = ArtifactView::new(&snapshot, &history);
    let configuration = ConfigView { snapshot: &config, window: None };
    let placement = XlsxEditor::paste_placement(&document, &configuration, &view, PastePlacement::default()).unwrap();
    assert_eq!(placement.position, Some([0.0, 1.0, 1.0]));
    let edited = applied(&snapshot, &paste(&snapshot, &text_fragment("42"), &placement, PREFIX, None).unwrap());
    let bytes = encode_xlsx(&edited).unwrap();
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(reference.worksheet_range("Active").unwrap().get_value((0, 0)), Some(&Data::Float(42.0)));
    assert_eq!(reference.worksheet_range("First").unwrap().get_value((0, 0)), Some(&Data::String("first".into())));
}

#[test]
fn clipboard_routes_to_the_visible_worksheet_after_switching() {
    use calamine::{Data, Reader};
    use semio_plugin::app::{InteractionHoverState, InteractionView};
    use semio_plugin::{ArtifactEditor, ArtifactView, ConfigView, HistoryView, NoConfig};
    use semio_s_artifact_stdio_xlsx_strict::editor::xlsx::standards::v_ecma_376::subsets::strict::XlsxStrictEditor;
    use semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::XlsxTransitionalEditor;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/worksheet-selection.json")).unwrap();
    let snapshot = base();
    let (hover, history, config) = (InteractionHoverState::default(), HistoryView::empty(), NoConfig::default());
    let peers = semio_plugin::app::PeerPresenceRoot::EMPTY;
    let references = std::collections::BTreeMap::new();
    let document = ArtifactView::new(&snapshot, &history);
    let configuration = ConfigView { snapshot: &config, window: None };
    for case in fixture["clipboardRouting"].as_array().unwrap() {
        let mut state = protocol::InteractionState::default();
        let selection = |granularity: &str, ids: Vec<String>| protocol::DomainSelection { anchor_id: ids.first().cloned(), granularity: granularity.into(), ids };
        let sheets = case["sheet"].as_str().map(|id| vec![id.to_string()]).unwrap_or_default();
        let cells = case["cells"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect();
        state.selection.insert(SHEETS_DOMAIN.into(), selection(SHEET_GRANULARITY, sheets));
        state.selection.insert(CELLS_DOMAIN.into(), selection(CELL_GRANULARITY, cells));
        let view = InteractionView::new(&state, &hover, &peers, &references);
        let copy = XlsxEditor::copy_fragment(&document, &configuration, &view);
        match case["copy"].as_str() {
            Some(text) => assert_eq!(copy.unwrap().dsl_text, text, "{}", case["name"]),
            None => { assert!(matches!(copy, Err(ClipboardError::EmptySelection)), "{}", case["name"]); assert!(XlsxEditor::cut_operations(&document, &configuration, &view).is_empty()); }
        }
        let explicit = case["explicit"].as_array().map(|position| [position[0].as_f64().unwrap(), position[1].as_f64().unwrap(), position[2].as_f64().unwrap()]);
        for copy in [XlsxStrictEditor::copy_fragment(&document, &configuration, &view), XlsxTransitionalEditor::copy_fragment(&document, &configuration, &view)] {
            match case["copy"].as_str() {
                Some(text) => assert_eq!(copy.unwrap().dsl_text, text, "{}", case["name"]),
                None => assert!(matches!(copy, Err(ClipboardError::EmptySelection)), "{}", case["name"]),
            }
        }
        if case["copy"].is_null() {
            assert!(XlsxStrictEditor::cut_operations(&document, &configuration, &view).is_empty());
            assert!(XlsxTransitionalEditor::cut_operations(&document, &configuration, &view).is_empty());
        }
        let requested = PastePlacement { position: explicit, ..Default::default() };
        if case["refused"].as_bool() == Some(true) {
            assert!(XlsxEditor::paste_placement(&document, &configuration, &view, requested.clone()).is_err());
            assert!(XlsxStrictEditor::paste_placement(&document, &configuration, &view, requested.clone()).is_err());
            assert!(XlsxTransitionalEditor::paste_placement(&document, &configuration, &view, requested).is_err());
            continue;
        }
        let strict = XlsxStrictEditor::paste_placement(&document, &configuration, &view, requested.clone()).unwrap();
        let transitional = XlsxTransitionalEditor::paste_placement(&document, &configuration, &view, requested.clone()).unwrap();
        let resolved = XlsxEditor::paste_placement(&document, &configuration, &view, requested).unwrap();
        assert_eq!(strict, resolved);
        assert_eq!(transitional, resolved);
        let expected = case["position"].as_array().unwrap();
        let position = [expected[0].as_f64().unwrap(), expected[1].as_f64().unwrap(), expected[2].as_f64().unwrap()];
        assert_eq!(resolved.position, Some(position), "{}", case["name"]);
        let edited = applied(&snapshot, &paste(&snapshot, &text_fragment("42"), &resolved, PREFIX, None).unwrap());
        let bytes = encode_xlsx(&edited).unwrap();
        let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
        let names = reference.sheet_names();
        assert_eq!(reference.worksheet_range(&names[position[2] as usize]).unwrap().get_value((position[1] as u32 - 1, position[0] as u32)), Some(&Data::Float(42.0)));
    }
}


#[test]
fn sparse_paste_anchors_on_the_selection_without_applying_copy_limits() {
    use calamine::{Data, Reader};
    use semio_plugin::{ArtifactEditor, ArtifactView, ConfigView, HistoryView, NoConfig};
    use semio_plugin::app::{InteractionHoverState, InteractionView, PeerPresenceRoot};
    use semio_s_artifact_stdio_xlsx_strict::editor::xlsx::standards::v_ecma_376::subsets::strict::XlsxStrictEditor;
    use semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::XlsxTransitionalEditor;

    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/sparse-paste-placement.json")).unwrap();
    let snapshot = base();
    let history = HistoryView::empty();
    let config = NoConfig::default();
    let document = ArtifactView::new(&snapshot, &history);
    let configuration = ConfigView { snapshot: &config, window: None };
    let hover = InteractionHoverState::default();
    let references = std::collections::BTreeMap::new();
    let read = |snapshot: &XlsxSnapshot| {
        let bytes = encode_xlsx(snapshot).unwrap();
        let mut workbook: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
        workbook.worksheet_range("Sheet1").unwrap()
    };
    let baseline = read(&snapshot);
    for case in cases.as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let ids = serde_json::from_value::<Vec<String>>(case["cells"].clone()).unwrap();
        let state = protocol::InteractionState {
            selection: [(CELLS_DOMAIN.into(), protocol::DomainSelection {
                anchor_id: ids.first().cloned(), granularity: CELL_GRANULARITY.into(), ids: ids.clone(),
            })].into_iter().collect(),
            ..Default::default()
        };
        let view = InteractionView::new(&state, &hover, &PeerPresenceRoot::EMPTY, &references);
        let requested = PastePlacement::default();
        let expected = serde_json::from_value::<[u32; 3]>(case["position"].clone()).unwrap();
        let resolved = XlsxEditor::paste_placement(&document, &configuration, &view, requested.clone()).unwrap();
        assert_eq!(resolved.position, Some(expected.map(f64::from)), "{name}");
        assert_eq!(placement(&snapshot, &ids, requested.clone()), resolved, "{name}");
        assert_eq!(XlsxStrictEditor::paste_placement(&document, &configuration, &view, requested.clone()).unwrap(), resolved, "{name}");
        assert_eq!(XlsxTransitionalEditor::paste_placement(&document, &configuration, &view, requested).unwrap(), resolved, "{name}");
        let copy = XlsxEditor::copy_fragment(&document, &configuration, &view);
        match case["copyError"].as_str().unwrap() {
            "disjoint" => assert!(matches!(copy, Err(ClipboardError::Refused(_))), "{name}"),
            expected => assert!(matches!(copy, Err(ClipboardError::ParseFailed(message)) if message == expected), "{name}"),
        }
        assert!(XlsxEditor::cut_operations(&document, &configuration, &view).is_empty(), "{name}");
        let result = applied(&snapshot, &paste(&snapshot, &text_fragment("42"), &resolved, PREFIX, None).unwrap());
        let reference = read(&result);
        assert_eq!(reference.get_value((expected[1] - 1, expected[0])), Some(&Data::Float(42.0)), "{name}");
        assert_eq!(reference.get_value((0, 0)), baseline.get_value((0, 0)), "{name}");
        let [column, row] = serde_json::from_value::<[u32; 2]>(case["untouched"].clone()).unwrap();
        assert_eq!(reference.get_value((row - 1, column)), baseline.get_value((row - 1, column)), "{name}");
    }
}

#[test]
fn copying_one_sheet_does_not_read_an_unrelated_missing_worksheet_part() {
    let mut snapshot = base();
    let unrelated = semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::xlsx_worksheet_address(&snapshot, "Data!1").unwrap().part_path;
    snapshot.xml_parts.retain(|part| part.path != unrelated);
    assert!(snapshot.project_workbook().is_err());
    assert_eq!(copy(&snapshot, &ids(&["rId1!B1"]), "test", None).unwrap().dsl_text, "10");
}

#[test]
fn clipboard_uses_pin_over_navigator() {
    use calamine::{Data, Reader};
    use semio_plugin::app::{InteractionHoverState, InteractionView, PeerPresenceRoot};
    use semio_s_artifact_stdio_xlsx_base::worksheet_pin::WorksheetPin;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/worksheet-selection.json")).unwrap();
    let case = &fixture["pinnedClipboard"];
    let select = |granularity: &str, field: &str| {
        let id = case[field].as_str().unwrap().to_owned();
        protocol::DomainSelection { anchor_id: Some(id.clone()), granularity: granularity.into(), ids: vec![id] }
    };
    let state = protocol::InteractionState {
        selection: [
            (SHEETS_DOMAIN.into(), select(SHEET_GRANULARITY, "navigator")),
            (CELLS_DOMAIN.into(), select(CELL_GRANULARITY, "cell")),
        ].into_iter().collect(),
        ..Default::default()
    };
    let hover = InteractionHoverState::default();
    let references = std::collections::BTreeMap::new();
    let view = InteractionView::new(&state, &hover, &PeerPresenceRoot::EMPTY, &references);
    let pin = WorksheetPin { relationship_id: case["pin"].as_str().map(str::to_owned) };
    let snapshot = base();
    assert_eq!(copy_active(&snapshot, Some(&pin), &view, PREFIX).unwrap().dsl_text, case["source"].as_str().unwrap());
    assert!(!cut_active(&snapshot, Some(&pin), &view, PREFIX).is_empty());
    let resolved = placement_active(&snapshot, Some(&pin), &view, PastePlacement::default()).unwrap();
    let coords = case["position"].as_array().unwrap();
    let expected = [coords[0].as_f64().unwrap(), coords[1].as_f64().unwrap(), coords[2].as_f64().unwrap()];
    assert_eq!(resolved.position, Some(expected));
    let fragment = text_fragment(&case["replacement"].to_string());
    let edited = applied(&snapshot, &paste(&snapshot, &fragment, &resolved, PREFIX, None).unwrap());
    let bytes = encode_xlsx(&edited).unwrap();
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    let name = case["worksheet"].as_str().unwrap();
    let data = reference.worksheet_range(name).unwrap();
    assert_eq!(data.get_value((expected[1] as u32 - 1, expected[0] as u32)), Some(&Data::Float(case["replacement"].as_f64().unwrap())));
}

#[test]
fn each_editor_exposes_one_app_activity_panel() {
    use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::activity;
    use semio_s_artifact_stdio_xlsx_strict::editor::xlsx::standards::v_ecma_376::subsets::strict::create_xlsx_strict_editor;
    use semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::create_xlsx_transitional_editor;

    for definition in [create_xlsx_editor(), create_xlsx_strict_editor(), create_xlsx_transitional_editor()] {
        let activity_count = definition.panel_tabs.iter()
            .filter(|tab| tab.body_key.as_deref() == Some(activity::BODY_KEY))
            .count();
        assert_eq!(activity_count, 1, "{}", definition.id);
        assert!(definition.window_kinds.iter().all(|kind| kind.body_key != activity::BODY_KEY));
    }
}

#[test]
fn editor_profiles_preserve_native_clipboard_types_under_either_locale() {
    use semio_plugin::{ArtifactEditor, ArtifactView, ConfigView, HistoryView, NoConfig};
    use semio_plugin::app::editor_clipboard_emit;
    use semio_s_artifact_stdio_xlsx_strict::editor::xlsx::standards::v_ecma_376::subsets::strict::XlsxStrictEditor;
    use semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::XlsxTransitionalEditor;
    use semio_ui_locale::Locale;
    use serde_json::json;

    fn emission<E: ArtifactEditor<Snapshot = XlsxSnapshot, Config = NoConfig, Mutation = XlsxMutation>>(
        snapshot: &XlsxSnapshot, args: &semio_framework_value::DslValue, locale: Locale,
    ) -> Vec<XlsxMutation> {
        let history = HistoryView::empty();
        let config = NoConfig::default();
        let document = ArtifactView::new(snapshot, &history);
        let config = ConfigView { snapshot: &config, window: None };
        editor_clipboard_emit::<E>("paste", Some(args), &document, &config, &protocol::InteractionState::default(), Some(locale)).unwrap().artifact_mutations
    }

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/localized-paste.json")).unwrap();
    let snapshot = base();
    let fragment = ClipboardFragment {
        schema: SCHEMA.into(), pack_bytes: Some(serde_json::to_vec(&json!({"sheet":"Sheet1","row":1,"column":0,"cells":[fixture["native"]],"arrays":[]})).unwrap()),
        ..text_fragment(fixture["input"].as_str().unwrap())
    };
    let args = semio_framework_value::DslValue::from(&json!({"fragment":fragment,"anchor":"original","position":[0,1,1]}));
    for locale in [Locale::En, Locale::De] {
        let outcomes = [
            emission::<XlsxEditor>(&snapshot, &args, locale),
            emission::<XlsxStrictEditor>(&snapshot, &args, locale),
            emission::<XlsxTransitionalEditor>(&snapshot, &args, locale),
        ];
        for operations in outcomes {
            let result = applied(&snapshot, &operations);
            assert_eq!(value(&result, "Data!1", 1, 0), Some(XlsxCellValue::Number(1.5)));
            let bytes = encode_xlsx(&result).unwrap();
            use calamine::Reader;
            let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
            let range = reference.worksheet_range("Data!1").unwrap();
            assert_eq!(range.get_value((0, 0)), Some(&calamine::Data::Float(1.5)));
            assert_eq!(range.get_value((0, 1)), Some(&calamine::Data::String("1,5".into())));
            assert_eq!(range.get_value((0, 2)), Some(&calamine::Data::Bool(true)));
        }
    }
}

#[test]
fn copied_plain_text_is_locale_round_trippable_when_the_native_packet_is_missing() {
    use calamine::Reader;
    use semio_plugin::{ArtifactEditor, ArtifactView, ConfigView, HistoryView, NoConfig};
    use semio_plugin::app::editor_clipboard_emit;
    use semio_plugin::kernel::Effect;
    use semio_s_artifact_stdio_xlsx_strict::editor::xlsx::standards::v_ecma_376::subsets::strict::XlsxStrictEditor;
    use semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::XlsxTransitionalEditor;
    use semio_ui_locale::Locale;

    fn export<E: ArtifactEditor<Snapshot = XlsxSnapshot, Config = NoConfig, Mutation = XlsxMutation>>(
        workbook: &XlsxSnapshot, ids: &[String], operation: &str, locale: Option<Locale>,
    ) -> (ClipboardFragment, Vec<XlsxMutation>) {
        let history = HistoryView::empty();
        let config = NoConfig::default();
        let document = ArtifactView::new(workbook, &history);
        let config = ConfigView { snapshot: &config, window: None };
        let selection = protocol::DomainSelection { anchor_id: ids.first().cloned(), granularity: CELL_GRANULARITY.into(), ids: ids.to_vec() };
        let state = protocol::InteractionState { selection: [(CELLS_DOMAIN.into(), selection)].into_iter().collect(), ..Default::default() };
        let result = editor_clipboard_emit::<E>(operation, None, &document, &config, &state, locale).unwrap();
        let fragment = result.effects.into_iter().find_map(|effect| match effect {
            Effect::ClipboardWrite { fragment } => Some(fragment),
            _ => None,
        }).unwrap();
        (fragment, result.artifact_mutations)
    }

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/localized-copy.json")).unwrap();
    let mut workbook = base().project_workbook().unwrap();
    let cells = fixture["cells"].as_array().unwrap().iter().enumerate().map(|(column, value)| {
        let value = match value[0].as_str().unwrap() {
            "number" => XlsxCellValue::Number(value[1].as_f64().unwrap()),
            "formula" => formula(value[1].as_str().unwrap(), value[2].as_f64().unwrap()),
            "boolean" => XlsxCellValue::Boolean(value[1].as_bool().unwrap()),
            "text" => XlsxCellValue::InlineString(value[1].as_str().unwrap().into()),
            "shared" => {
                let index = workbook.shared_strings.len();
                workbook.shared_strings.push(value[1].as_str().unwrap().into());
                XlsxCellValue::SharedString(index)
            }
            _ => unreachable!(),
        };
        cell(5, column as u32, value)
    }).collect::<Vec<_>>();
    let ids = (0..cells.len()).map(|column| cell_id("rId1", 5, column as u32)).collect::<Vec<_>>();
    workbook.sheets[0].cells.extend(cells);
    let workbook = build_minimal_xlsx(workbook);
    let (baseline, _) = export::<XlsxEditor>(&workbook, &ids, "copy", None);
    for case in fixture["cases"].as_array().unwrap() {
        let locale = case["locale"].as_str().and_then(Locale::parse);
        let outputs = [
            export::<XlsxEditor>(&workbook, &ids, "copy", locale).0,
            export::<XlsxStrictEditor>(&workbook, &ids, "copy", locale).0,
            export::<XlsxTransitionalEditor>(&workbook, &ids, "copy", locale).0,
        ];
        for output in outputs {
            let expected = serde_json::from_value::<Vec<String>>(case["fields"].clone()).unwrap();
            assert_eq!(parse_tab_separated(&output.dsl_text).unwrap(), vec![expected]);
            assert_eq!(output.pack_bytes, baseline.pack_bytes);
            let operations = paste(&workbook, &text_fragment(&output.dsl_text), &at(0, 1, 1), PREFIX, locale).unwrap();
            let saved = encode_xlsx(&applied(&workbook, &operations)).unwrap();
            let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(saved)).unwrap();
            let range = reference.worksheet_range("Data!1").unwrap();
            for (column, expected) in fixture["pasted"].as_array().unwrap().iter().enumerate() {
                let expected = match expected {
                    serde_json::Value::Number(number) => calamine::Data::Float(number.as_f64().unwrap()),
                    serde_json::Value::Bool(flag) => calamine::Data::Bool(*flag),
                    serde_json::Value::String(text) => calamine::Data::String(text.clone()),
                    _ => unreachable!(),
                };
                assert_eq!(range.get_value((0, column as u32)), Some(&expected), "{locale:?} column {column}");
            }
        }
        let (cut_fragment, cut) = export::<XlsxEditor>(&workbook, &ids, "cut", locale);
        assert_eq!(cut_fragment, export::<XlsxEditor>(&workbook, &ids, "copy", locale).0);
        assert!(!cut.is_empty());
    }
}

#[test]
fn merged_cell_overwrites_are_refused_and_empty_paste_padding_preserves_covered_cells() {
    use calamine::Reader;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_set_cell_plan;
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::array_groups::worksheet_merge_ranges;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::{resolve_xlsx_cell_address, xlsx_cell_address, xlsx_cell_vacancy_address, xlsx_worksheet_part_path};
    use semio_ui_locale::Locale;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/merged-paste.json")).unwrap();
    let mut snapshot = base();
    let sheet = fixture["sheet"].as_str().unwrap();
    let part = xlsx_worksheet_part_path(&snapshot, sheet).unwrap();
    let merge = fixture["merge"].as_str().unwrap();
    let [anchor_row, anchor_column] = serde_json::from_value::<[u32; 2]>(fixture["anchor"].clone()).unwrap();
    let [covered_row, covered_column] = serde_json::from_value::<[u32; 2]>(fixture["covered"].clone()).unwrap();
    let [vacant_row, vacant_column] = serde_json::from_value::<[u32; 2]>(fixture["vacant"].clone()).unwrap();
    let anchor_value = fixture["anchorValue"].as_f64().unwrap();
    let replacement = fixture["replacement"].as_f64().unwrap();
    let xml = format!(r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="2"><c r="B2"><v>{anchor_value}</v></c><c r="C2" s="0"/></row></sheetData><mergeCells><mergeCell ref="{merge}"/></mergeCells></worksheet>"#);
    snapshot.xml_part_mut(&part).unwrap().document = xml_document_from_text(&xml).unwrap();

    let covered = xlsx_cell_address(&snapshot, sheet, covered_row, covered_column).unwrap();
    let vacant = xlsx_cell_vacancy_address(&snapshot, sheet, vacant_row, vacant_column).unwrap();
    for (row, column, revision) in [(covered_row, covered_column, &covered.revision), (vacant_row, vacant_column, &vacant.worksheet.revision)] {
        let refusal = xlsx_set_cell_plan(&snapshot, sheet, row, column, revision, &replacement.to_string(), Some(Locale::En), PREFIX).unwrap_err();
        assert_eq!(refusal.code.as_str(), "stdio.xlsx.merged-cell-anchor");
    }
    let fragment = text_fragment(&format!("{replacement}\t99"));
    let refusal = paste(&snapshot, &fragment, &at(anchor_column, anchor_row, 0), PREFIX, Some(Locale::En));
    assert!(matches!(refusal, Err(ClipboardError::Refused(fault)) if fault.code.as_str() == "stdio.xlsx.merged-cell-anchor"));
    let padded = text_fragment(&format!("{replacement}\t\n\t"));
    let edits = paste(&snapshot, &padded, &at(anchor_column, anchor_row, 0), PREFIX, Some(Locale::En)).unwrap();
    let saved = applied(&snapshot, &edits);
    let bytes = encode_xlsx(&saved).unwrap();
    let mut book: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes.as_slice())).unwrap();
    let range = book.worksheet_range(sheet).unwrap();
    assert_eq!(range.get_value((anchor_row - 1, anchor_column)), Some(&calamine::Data::Float(replacement)));
    let reopened = decode_xlsx(&bytes).unwrap();
    let root = reopened.xml_part(&part).unwrap().document.root.as_ref().unwrap();
    assert_eq!(worksheet_merge_ranges(root).unwrap(), vec![(anchor_row, anchor_column, vacant_row, vacant_column)]);
    let after = xlsx_cell_address(&reopened, sheet, covered_row, covered_column).unwrap();
    assert_eq!(
        resolve_xlsx_cell_address(&snapshot, &covered).unwrap().node,
        resolve_xlsx_cell_address(&reopened, &after).unwrap().node,
    );
}

#[test]
fn tab_separated_grammar_is_strict_and_counts_fields_before_paste() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/tab-separated.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let text = row["text"].as_str().unwrap();
        let parsed = parse_tab_separated(text);
        if let Some(expected) = row["error"].as_str() {
            assert!(matches!(parsed, Err(ClipboardError::ParseFailed(message)) if message == expected), "{}", row["name"]);
        } else {
            let expected: Vec<Vec<String>> = serde_json::from_value(row["rows"].clone()).unwrap();
            assert_eq!(parsed.unwrap(), expected, "{}", row["name"]);
        }
    }
    let limit = fixture["limits"]["cells"].as_u64().unwrap() as usize;
    let field = fixture["limits"]["field"].as_str().unwrap();
    let delimiter = fixture["limits"]["delimiter"].as_str().unwrap();
    assert_eq!(parse_tab_separated(&vec![field; limit].join(delimiter)).unwrap()[0].len(), limit);
    assert!(matches!(parse_tab_separated(&vec![field; limit + 1].join(delimiter)), Err(ClipboardError::ParseFailed(_))));
}

#[path = "funded-input.rs"]
mod funded_input;
#[path = "funded-rows.rs"]
mod funded_rows;

#[test]
fn native_paste_packet_requires_a_real_source_range_and_array_witness() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/native-paste-packet.json")).unwrap();
    let snapshot = base();
    for case in fixture["shape"].as_array().unwrap().iter().filter(|case| !case["accepted"].as_bool().unwrap()) {
        let wire = case["wire"].as_str().unwrap();
        let fragment = ClipboardFragment { schema: SCHEMA.into(), pack_bytes: Some(wire.as_bytes().to_vec()), ..text_fragment("untouched") };
        assert!(matches!(paste(&snapshot, &fragment, &at(3, 10, 0), PREFIX, None), Err(ClipboardError::ParseFailed(_))), "{}", case["id"]);
        assert_eq!(snapshot, base());
    }
    let wire = fixture["shape"][0]["wire"].as_str().unwrap();
    let fragment = ClipboardFragment { schema: SCHEMA.into(), pack_bytes: Some(wire.as_bytes().to_vec()), ..text_fragment("") };
    let edits = paste(&snapshot, &fragment, &at(3, 10, 0), PREFIX, None).unwrap();
    let after = applied(&snapshot, &edits);
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(encode_xlsx(&after).unwrap())).unwrap();
    let cells = oracle.worksheet_range("Sheet1").unwrap();
    assert_eq!(cells.get_value((9, 3)), Some(&calamine::Data::Float(12.0)));
    assert_eq!(cells.get_value((9, 4)), Some(&calamine::Data::Bool(true)));
    assert_eq!(cells.get_value((9, 6)), Some(&calamine::Data::String("A\t\"é".into())));
    assert_eq!(undone(&snapshot, &edits), snapshot);

    let count = fixture["maximumCells"].as_u64().unwrap() as usize;
    let packet = serde_json::json!({"sheet":"Source","row":1,"column":0,"arrays":[],"cells":[vec![0; count + 1]]});
    let extra = ClipboardFragment { schema: SCHEMA.into(), pack_bytes: Some(serde_json::to_vec(&packet).unwrap()), ..text_fragment("") };
    assert!(matches!(paste(&snapshot, &extra, &at(0, 1, 0), PREFIX, None), Err(ClipboardError::ParseFailed(_))));
}

#[test]
fn native_copy_streams_escaped_fields_and_refuses_oversized_hidden_formula_payloads() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/native-copy-output.json")).unwrap();
    let value = fixture["field"].as_str().unwrap();
    let name = fixture["sheet"].as_str().unwrap();
    let make = |cells| build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: name.into(), cells }],
        ..Default::default()
    });
    let snapshot = make(vec![cell(1, 0, XlsxCellValue::InlineString(value.into()))]);
    let fragment = copy(&snapshot, &ids(&["rId1!A1"]), "copy-test", None).unwrap();
    let bytes = fragment.pack_bytes.unwrap();
    let decoded: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(decoded, serde_json::json!({"sheet":name,"row":1,"column":0,"cells":[[value]],"arrays":[]}));
    assert_eq!(parse_tab_separated(&fragment.dsl_text).unwrap(), vec![vec![value.to_string()]]);
    for case in fixture["cases"].as_array().unwrap() {
        let count = case["rowCount"].as_u64().unwrap() as u32;
        let expression = format!("\"{}\"", case["expressionCharacter"].as_str().unwrap().repeat(case["expressionLength"].as_u64().unwrap() as usize));
        let snapshot = make((1..=count).map(|row| cell(row, 0, XlsxCellValue::Formula { expr: expression.clone(), cached: None })).collect());
        let selection: Vec<_> = (1..=count).map(|row| cell_id("rId1", row, 0)).collect();
        assert_eq!(copy(&snapshot, &selection, "copy-test", None).is_ok(), case["accepted"].as_bool().unwrap(), "{}", case["id"]);
    }
}

#[test]
fn native_paste_preserves_defined_names_that_look_like_out_of_grid_cells() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/defined-name-shift.json")).unwrap();
    let before = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![cell(1, 0, formula(case["formula"].as_str().unwrap(), 0.0)), cell(2, 1, XlsxCellValue::Number(0.0))] }],
        ..Default::default()
    });
    let fragment = copy(&before, &ids(&["rId1!A1"]), "test", None).unwrap();
    let operations = paste(&before, &fragment, &at(1, 2, 0), PREFIX, None).unwrap();
    let after = applied(&before, &operations);
    assert!(matches!(value(&after, "Sheet1", 2, 1), Some(XlsxCellValue::Formula { expr, .. }) if expr == case["expected"].as_str().unwrap()));
    assert_eq!(undone(&before, &operations), before);
}

#[test]
fn native_clipboard_preserves_iso_cell_type_and_authored_text() {
    let source = XlsxCellValue::IsoDate("2025-03-04T15:06:07.123".into());
    let snapshot = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![
            XlsxSheet { name: "Source".into(), cells: vec![cell(1, 0, source.clone())] },
            XlsxSheet { name: "Target".into(), cells: Vec::new() },
        ],
        ..Default::default()
    });
    let fragment = copy(&snapshot, &ids(&["rId1!A1"]), "test", None).unwrap();
    let packet: serde_json::Value = serde_json::from_slice(fragment.pack_bytes.as_ref().unwrap()).unwrap();
    assert_eq!(packet["cells"], serde_json::json!([[{"isoDate": "2025-03-04T15:06:07.123"}]]));
    let operations = paste(&snapshot, &fragment, &at(0, 1, 1), PREFIX, None).unwrap();
    let pasted = applied(&snapshot, &operations);
    assert_eq!(value(&pasted, "Target", 1, 0), Some(source));
    assert_eq!(undone(&snapshot, &operations), snapshot);
}

/// 🔏 Preserves locked cells and permits explicit, row and column unlocked styles through editing and clipboard.
#[test]
fn worksheet_protection_refuses_locked_edits_atomically() {
    use calamine::Reader;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::xlsx_set_cell_plan;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxXmlPart;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::{xlsx_cell_address, xlsx_worksheet_part_path};
    use semio_ui_locale::Locale;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/protected-worksheet.json")).unwrap();
    let mut snapshot = base();
    let sheet = fixture["sheet"].as_str().unwrap();
    let path = xlsx_worksheet_part_path(&snapshot, sheet).unwrap();
    snapshot.xml_part_mut(&path).unwrap().document = xml_document_from_text(fixture["worksheet"].as_str().unwrap()).unwrap();
    let workbook_path = snapshot.workbook_part_path().unwrap();
    let content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml";
    snapshot.opc.add_relationship(&workbook_path, "rIdFixtureStyles", "http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles", "styles.xml");
    snapshot.opc.content_types.set_override("xl/styles.xml", content_type);
    snapshot.xml_parts.push(XlsxXmlPart {
        path: "xl/styles.xml".into(),
        content_type: content_type.into(),
        document: xml_document_from_text(fixture["styles"].as_str().unwrap()).unwrap(),
    });

    let address = xlsx_cell_address(&snapshot, sheet, 1, 0).unwrap();
    let replacement = fixture["replacement"].as_i64().unwrap().to_string();
    let fault = xlsx_set_cell_plan(&snapshot, sheet, 1, 0, &address.revision, &replacement, Some(Locale::En), PREFIX).unwrap_err();
    assert_eq!(fault.code.as_str(), "stdio.xlsx.worksheet-cell-protected");
    let draft = text_fragment(&format!("{replacement}\t99"));
    assert!(matches!(paste(&snapshot, &draft, &at(0, 1, 0), PREFIX, Some(Locale::En)),
        Err(ClipboardError::Refused(fault)) if fault.code.as_str() == "stdio.xlsx.worksheet-cell-protected"));
    assert!(cut(&snapshot, &ids(&["rId1!A1", "rId1!B1"]), PREFIX).is_empty());

    for (row, column) in [(1, 1), (1, 2), (2, 0)] {
        let address = xlsx_cell_address(&snapshot, sheet, row, column).unwrap();
        let edits = xlsx_set_cell_plan(&snapshot, sheet, row, column, &address.revision, &replacement, Some(Locale::En), PREFIX).unwrap();
        assert_eq!(edits.len(), 1);
    }
    let edits = paste(&snapshot, &text_fragment(&replacement), &at(1, 1, 0), PREFIX, Some(Locale::En)).unwrap();
    let after = applied(&snapshot, &edits);
    let bytes = encode_xlsx(&after).unwrap();
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
    let cells = reference.worksheet_range(sheet).unwrap();
    assert_eq!(cells.get_value((0, 0)), Some(&calamine::Data::Float(fixture["locked"].as_f64().unwrap())));
    assert_eq!(cells.get_value((0, 1)), Some(&calamine::Data::Float(fixture["replacement"].as_f64().unwrap())));
}

#[test]
fn compact_pick_authority_matches_current_visible_axes() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧬️schema/💡️inferences/📘️workbook/hidden-axis-viewer.json")).unwrap();
    let document = xml_document_from_text(fixture["xml"].as_str().unwrap()).unwrap();
    let root = document.root.as_ref().unwrap();
    let table = semio_s_artifact_stdio_xlsx_base::worksheet_pin::windows::editor_grid_key("rId1");
    let id = |row, column, scope| semio_plugin::app::TableCellPick { operation: 1, row, column, window: "window", table: &table, scope }.id();
    assert_eq!(visible_selection_ids(root, "rId1", &[id(1,1,"rId1!C3")]).unwrap(), vec!["rId1!C3"]);
    assert!(visible_selection_ids(root, "rId1", &[id(2,2,"rId1!C3")]).is_err());
    assert!(visible_selection_ids(root, "rId1", &[id(1,1,"rId1!B2")]).is_err());
}

#[test]
fn implicit_paste_refuses_stale_selection_without_losing_empty_default() {
    use semio_plugin::app::{InteractionHoverState, InteractionView, PeerPresenceRoot, TableCellPick};
    use semio_s_artifact_stdio_xlsx_base::worksheet_pin::WorksheetPin;
    let snapshot = base();
    let pin = WorksheetPin { relationship_id: Some("rId1".into()) };
    let table = semio_s_artifact_stdio_xlsx_base::worksheet_pin::windows::editor_grid_key("rId1");
    let stale = TableCellPick { operation: 1, row: 4, column: 4, window: "window", table: &table, scope: "rId1!C3" }.id();
    let state = protocol::InteractionState { selection: [(CELLS_DOMAIN.into(), protocol::DomainSelection { anchor_id: Some(stale.clone()), granularity: CELL_GRANULARITY.into(), ids: vec![stale] })].into_iter().collect(), ..Default::default() };
    let empty = protocol::InteractionState::default();
    let hover = InteractionHoverState::default();
    let references = std::collections::BTreeMap::new();
    let view = InteractionView::new(&state, &hover, &PeerPresenceRoot::EMPTY, &references);
    let empty_view = InteractionView::new(&empty, &hover, &PeerPresenceRoot::EMPTY, &references);
    assert!(placement_active(&snapshot, Some(&pin), &view, PastePlacement::default()).is_err());
    let explicit = at(0, 1, 0);
    assert_eq!(placement_active(&snapshot, Some(&pin), &view, explicit.clone()).unwrap(), explicit);
    let placement = placement_active(&snapshot, Some(&pin), &empty_view, PastePlacement::default()).unwrap();
    assert_eq!(placement.position, Some([0.0, 1.0, 0.0]));
    assert!(paste(&snapshot, &text_fragment("9"), &placement, PREFIX, None).is_ok());
}

#[test]
fn paste_refuses_hidden_destination_cells() {
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧬️schema/💡️inferences/📘️workbook/hidden-axis-viewer.json")).unwrap();
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], ..Default::default() });
    snapshot.xml_part_mut("xl/worksheets/sheet1.xml").unwrap().document = xml_document_from_text(fixture["xml"].as_str().unwrap()).unwrap();
    assert!(paste(&snapshot, &text_fragment("9"), &at(1,2,0), PREFIX, None).is_err());
    assert!(paste(&snapshot, &text_fragment("9\t8"), &at(0,1,0), PREFIX, None).is_err());
    assert!(paste(&snapshot, &text_fragment("9"), &at(2,3,0), PREFIX, None).is_ok());
}

#[test]
fn clipboard_owner_preserves_placement_refusal() {
    use semio_plugin::{ArtifactView, ConfigView, HistoryView, NoConfig};
    use semio_plugin::app::editor_clipboard_emit;
    use serde_json::json;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/placement-refusal.json")).unwrap();
    let snapshot = base();
    let history = HistoryView::empty();
    let config = NoConfig::default();
    let document = ArtifactView::new(&snapshot, &history);
    let config = ConfigView { snapshot: &config, window: None };
    let id = fixture["selection"].as_str().unwrap().to_string();
    let selection = protocol::DomainSelection { anchor_id: Some(id.clone()), granularity: CELL_GRANULARITY.into(), ids: vec![id] };
    let state = protocol::InteractionState { selection: [(CELLS_DOMAIN.into(), selection)].into_iter().collect(), ..Default::default() };
    let fragment = text_fragment(fixture["text"].as_str().unwrap());
    let args = semio_framework_value::DslValue::from(&json!({"fragment":fragment,"anchor":"original"}));
    let result = editor_clipboard_emit::<XlsxEditor>("paste", Some(&args), &document, &config, &state, None);
    assert!(matches!(result, Err(fault) if fault.code.as_str() == fixture["fault"].as_str().unwrap()));
}
