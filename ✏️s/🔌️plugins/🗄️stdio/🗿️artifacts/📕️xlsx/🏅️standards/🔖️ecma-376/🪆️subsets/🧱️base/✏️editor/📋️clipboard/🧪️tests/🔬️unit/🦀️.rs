use semio_plugin::kernel::{ClipboardError, ClipboardFragment, PasteAnchor, PastePlacement};
use semio_plugin::{MediaClass, MediaForm, MediaType};
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::*;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::{create_xlsx_editor, XlsxEditor};
use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx;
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
    let fragment = copy(&base(), &ids(&["Sheet1!A1", "Sheet1!B3"]), "test").unwrap();
    assert_eq!(fragment.dsl_text, "Name\t10\n\t20\n\t30");
    assert_eq!(fragment.label, "Sheet1!A1:B3");
    assert_eq!(fragment.schema, SCHEMA);
    let packet: serde_json::Value = serde_json::from_slice(fragment.pack_bytes.as_deref().unwrap()).unwrap();
    assert_eq!(packet["cells"], serde_json::json!([["Name", "10"], ["", "20"], ["", "=SUM(B1:B2)"]]));
    assert_eq!((packet["sheet"].as_str(), packet["row"].as_u64(), packet["column"].as_u64()), (Some("Sheet1"), Some(1), Some(0)));
    assert_eq!(copy(&base(), &ids(&["Sheet1!B2"]), "test").unwrap().dsl_text, "20");
}

#[test]
fn a_selection_that_is_empty_malformed_or_across_worksheets_is_refused_without_a_fragment() {
    assert!(matches!(copy(&base(), &[], "test"), Err(ClipboardError::EmptySelection)));
    assert!(matches!(copy(&base(), &ids(&["Sheet1!A0"]), "test"), Err(ClipboardError::ParseFailed(_))));
    assert!(matches!(copy(&base(), &ids(&["nowhere"]), "test"), Err(ClipboardError::ParseFailed(_))));
    assert!(matches!(copy(&base(), &ids(&["Sheet1!A1", "Data!1!A1"]), "test"), Err(ClipboardError::ParseFailed(_))));
    assert!(matches!(copy(&base(), &ids(&["Missing!A1"]), "test"), Err(ClipboardError::ParseFailed(_))));
    assert!(matches!(copy(&base(), &ids(&["Sheet1!A1", "Sheet1!XFD1048576"]), "test"), Err(ClipboardError::ParseFailed(_))));
    assert!(cut(&base(), &[], PREFIX).is_empty());
}

#[test]
fn a_worksheet_name_containing_an_exclamation_mark_addresses_its_cells() {
    assert_eq!(parse_id("Data!1!C7"), Some(("Data!1", 7, 2)));
    assert_eq!(cell_id("Data!1", 7, 2), "Data!1!C7");
}

#[test]
fn cut_clears_the_selected_cells_recalculates_dependents_and_undoes_in_one_step() {
    let snapshot = base();
    let mutations = cut(&snapshot, &ids(&["Sheet1!B1", "Sheet1!B2"]), PREFIX);
    let cleared = applied(&snapshot, &mutations);
    assert_eq!((value(&cleared, "Sheet1", 1, 1), value(&cleared, "Sheet1", 2, 1)), (None, None));
    assert_eq!(value(&cleared, "Sheet1", 3, 1), Some(formula("SUM(B1:B2)", 0.0)));
    assert_eq!(value(&cleared, "Sheet1", 1, 0), Some(XlsxCellValue::InlineString("Name".into())));
    assert_eq!(undone(&snapshot, &mutations), snapshot);
    assert!(cut(&snapshot, &ids(&["Sheet1!D9"]), PREFIX).is_empty(), "vacant cells have nothing to clear");
}

#[test]
fn palette_creation_matches_the_independent_array_in_both_profiles() {
    use semio_framework_value::DslValue;
    use semio_plugin::ArtifactEditor;
    use semio_s_artifact_stdio_contract::editing::{BoundedNativeEditingEditor, SnapshotEditingCommand};
    use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::{modes::edit::windows::main, xlsx_cell_command_from_action, xlsx_set_cell_command_emit, XlsxEditorCommand};
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::stamp_workbook_namespaces;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/🔣️.json")).unwrap();
    let action = main::definition().actions.into_iter().find(|action| action.id == "create-array-formula").unwrap();
    assert!(action.in_palette);
    let args = DslValue::Object([
        ("sheetName".into(), DslValue::String(fixture["worksheet"].as_str().unwrap().into())),
        ("range".into(), DslValue::String(fixture["range"].as_str().unwrap().into())),
        ("value".into(), DslValue::String(format!("={}", fixture["formula"].as_str().unwrap()))),
    ].into_iter().collect());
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
            assert!(matches!(refused, Err(fault) if fault.message.contains("whole range")));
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
        assert!(cut(&snapshot, &ids(&["Sheet1!B3", "Sheet1!B4"]), PREFIX).is_empty());
        assert!(paste(&snapshot, &text_fragment("99"), &at(1, 3, 0), PREFIX).is_err());
        let cleared = cut(&snapshot, &ids(&["Sheet1!B2", "Sheet1!B4"]), PREFIX);
        assert!(!cleared.is_empty(), "{profile} the complete selection can clear the sparse array");
        let after_clear = applied(&snapshot, &cleared);
        assert!((2..=4).all(|row| value(&after_clear, sheet, row, 1).is_none()));
        assert_eq!(value(&after_clear, sheet, 2, 0), Some(XlsxCellValue::Number(1.0)));
        assert_eq!(undone(&snapshot, &cleared), snapshot);
        let replaced = paste(&snapshot, &text_fragment(replacement["text"].as_str().unwrap()), &at(1, 2, 0), PREFIX).unwrap();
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
    let fragment = copy(&snapshot, &ids(&["Sheet1!B1", "Sheet1!B3"]), "test").unwrap();
    let mutations = paste(&snapshot, &fragment, &at(3, 1, 1), PREFIX).unwrap();
    let pasted = applied(&snapshot, &mutations);
    assert_eq!(value(&pasted, "Data!1", 1, 3), Some(XlsxCellValue::Number(10.0)));
    assert_eq!(value(&pasted, "Data!1", 2, 3), Some(XlsxCellValue::Number(20.0)));
    assert_eq!(value(&pasted, "Data!1", 3, 3), Some(formula("SUM(D1:D2)", 30.0)), "the relative range follows the paste offset");
    assert_eq!(value(&pasted, "Sheet1", 3, 1), Some(formula("SUM(B1:B2)", 30.0)), "the source stays untouched");
    let inside = paste(&snapshot, &text_fragment("=B1+B2\t=SUM(B1:B3)"), &at(3, 5, 0), PREFIX).unwrap();
    let recalculated = applied(&snapshot, &inside);
    assert_eq!(value(&recalculated, "Sheet1", 5, 3), Some(formula("B1+B2", 30.0)));
    assert_eq!(value(&recalculated, "Sheet1", 5, 4), Some(formula("SUM(B1:B3)", 60.0)));
}

#[test]
fn pasting_over_inputs_recalculates_the_dependent_formula_caches_and_undoes_in_one_step() {
    let snapshot = base();
    let mutations = paste(&snapshot, &text_fragment("100\n200"), &at(1, 1, 0), PREFIX).unwrap();
    let pasted = applied(&snapshot, &mutations);
    assert_eq!(value(&pasted, "Sheet1", 3, 1), Some(formula("SUM(B1:B2)", 300.0)));
    assert_eq!(undone(&snapshot, &mutations), snapshot);
    let empty = paste(&snapshot, &text_fragment("\t"), &at(1, 1, 0), PREFIX).unwrap();
    assert_eq!(value(&applied(&snapshot, &empty), "Sheet1", 1, 1), None, "an empty field clears its target like an emptied typed entry");
    assert!(paste(&snapshot, &text_fragment("10"), &at(1, 1, 0), PREFIX).unwrap().is_empty(), "pasting what is already there changes nothing");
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
fn pasted_text_infers_types_identically_to_typed_entry_and_saves_what_calamine_and_the_fixture_expect() {
    use calamine::{Data, Reader};
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let case = &fixture["paste"];
    let empty = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], ..Default::default() });
    let address = format!("Sheet1!{}", case["at"].as_str().unwrap());
    let target = parse_id(&address).unwrap();
    let mutations = paste(&empty, &text_fragment(case["text"].as_str().unwrap()), &at(target.2, target.1, 0), PREFIX).unwrap();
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
        let one = applied(&sheet, &paste(&sheet, &text_fragment(text), &at(0, 1, 0), PREFIX).unwrap());
        assert_eq!(value(&one, "Sheet1", 1, 0).unwrap(), typed(text), "'{text}' pastes as it types");
    }
}

#[test]
fn a_native_round_trip_through_copy_and_paste_reproduces_text_that_only_looks_like_other_types() {
    let snapshot = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![cell(1, 0, XlsxCellValue::InlineString("007".into())), cell(1, 1, XlsxCellValue::InlineString("=literal".into())), cell(1, 2, XlsxCellValue::Boolean(true)), cell(1, 3, XlsxCellValue::InlineString("tab\there".into()))] }],
        ..Default::default()
    });
    let fragment = copy(&snapshot, &ids(&["Sheet1!A1", "Sheet1!D1"]), "test").unwrap();
    assert_eq!(fragment.dsl_text, "007\t=literal\tTRUE\t\"tab\there\"");
    let copied = applied(&snapshot, &paste(&snapshot, &fragment, &at(0, 3, 0), PREFIX).unwrap());
    for column in 0..4 {
        assert_eq!(value(&copied, "Sheet1", 3, column), value(&snapshot, "Sheet1", 1, column), "column {column}");
    }
}

#[test]
fn placement_anchors_the_paste_at_the_top_left_of_the_selection_unless_a_position_is_named() {
    let snapshot = base();
    let resolved = placement(&snapshot, &ids(&["Data!1!D4", "Data!1!C6"]), PastePlacement::default());
    assert_eq!(resolved.position, Some([2.0, 4.0, 1.0]));
    assert_eq!(placement(&snapshot, &ids(&["Data!1!D4"]), at(9, 9, 0)).position, Some([9.0, 9.0, 0.0]));
    assert_eq!(placement(&snapshot, &[], PastePlacement::default()).position, None);
    let grid = text_fragment("a\tb\nc\td");
    let anchored = |anchor| PastePlacement { anchor, position: Some([4.0, 5.0, 0.0]) };
    for (anchor, top_left) in [(PasteAnchor::TopLeft, (5, 4)), (PasteAnchor::BottomRight, (4, 3)), (PasteAnchor::TopRight, (5, 3)), (PasteAnchor::BottomLeft, (4, 4))] {
        let pasted = applied(&snapshot, &paste(&snapshot, &grid, &anchored(anchor), PREFIX).unwrap());
        assert_eq!(value(&pasted, "Sheet1", top_left.0, top_left.1), Some(XlsxCellValue::InlineString("a".into())), "{anchor:?}");
    }
    assert!(paste(&snapshot, &grid, &at(16_383, 1, 0), PREFIX).is_err(), "a paste may not leave the column grid");
    assert!(paste(&snapshot, &grid, &at(0, 1_048_576, 0), PREFIX).is_err(), "a paste may not leave the row grid");
    assert!(paste(&snapshot, &grid, &at(0, 1, 7), PREFIX).is_err(), "the target worksheet must exist");
    assert!(paste(&snapshot, &text_fragment(""), &at(0, 1, 0), PREFIX).is_err(), "empty text holds no cells");
    assert!(paste(&snapshot, &ClipboardFragment { schema: SCHEMA.into(), pack_bytes: None, ..text_fragment("x") }, &at(0, 1, 0), PREFIX).is_err());
}

#[test]
fn the_editor_wires_copy_cut_and_paste_through_the_framework_selection_domain() {
    use semio_plugin::app::{InteractionHoverState, InteractionView};
    use semio_plugin::{ArtifactEditor, ArtifactView, ConfigView, HistoryView, NoConfig};
    let snapshot = base();
    let selection = |cells: &[&str]| {
        let mut state = protocol::InteractionState::default();
        state.selection.insert(CELLS_DOMAIN.into(), protocol::DomainSelection { anchor_id: cells.first().map(|id| id.to_string()), granularity: CELL_GRANULARITY.into(), ids: ids(cells) });
        state
    };
    let (hover, history, config) = (InteractionHoverState::default(), HistoryView::empty(), NoConfig::default());
    let document = ArtifactView::new(&snapshot, &history);
    let configuration = ConfigView { snapshot: &config, window: None };
    let peers = semio_plugin::app::PeerPresenceRoot::EMPTY;
    let references = std::collections::BTreeMap::new();
    let state = selection(&["Sheet1!B1", "Sheet1!B2"]);
    let view = InteractionView::new(&state, &hover, &peers, &references);
    assert!(XlsxEditor::clipboard_media_type().is_some());
    let fragment = XlsxEditor::copy_fragment(&document, &configuration, &view).unwrap();
    assert_eq!(fragment.dsl_text, "10\n20");
    let cut = XlsxEditor::cut_operations(&document, &configuration, &view);
    assert_eq!(cut.len(), 3, "two removals and the recalculated dependent");
    let target = selection(&["Data!1!C2"]);
    let target_view = InteractionView::new(&target, &hover, &peers, &references);
    let resolved = XlsxEditor::paste_placement(&document, &target_view, PastePlacement::default());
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
    let fragment = copy(&snapshot, &ids(&["Sheet1!C1"]), "test").unwrap();
    let down = applied(&snapshot, &paste(&snapshot, &fragment, &at(2, 2, 0), PREFIX).unwrap());
    assert_eq!(value(&down, "Sheet1", 2, 2), Some(formula("A2*$B$1", 0.0)));
    let off = paste(&snapshot, &fragment, &at(0, 1, 0), PREFIX).unwrap();
    assert!(matches!(value(&applied(&snapshot, &off), "Sheet1", 1, 0), Some(XlsxCellValue::Formula { expr, .. }) if expr == "#REF!*$B$1"));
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
        for selected in [ids(&["Sheet1!B2", "Sheet1!B3"]), ids(&["Sheet1!B3"])] {
            assert!(matches!(copy(&snapshot, &selected, "test"), Err(ClipboardError::Refused(fault)) if fault.code.as_str() == "stdio.xlsx.clipboard.array-partial"));
        }
        let fragment = copy(&snapshot, &ids(&["Sheet1!A2", "Sheet1!B4"]), "test").unwrap();
        assert_eq!(fragment.dsl_text, case["text"].as_str().unwrap());
        let edits = paste(&snapshot, &fragment, &at(3, 6, 0), PREFIX).unwrap();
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
        assert!(paste(&snapshot, &fragment, &at(0, 2, 0), PREFIX).is_err());
        let occupied = applied(&snapshot, &paste(&snapshot, &text_fragment("99"), &at(4, 7, 0), PREFIX).unwrap());
        assert!(paste(&occupied, &fragment, &at(3, 6, 0), PREFIX).is_err());
        let plain = applied(&snapshot, &paste(&snapshot, &text_fragment(&fragment.dsl_text), &at(3, 6, 0), PREFIX).unwrap());
        assert!(!plain.part_text("xl/worksheets/sheet1.xml").unwrap().contains(r#"ref="E6:E8""#));
        let mut malformed = fragment.clone();
        let mut packet: serde_json::Value = serde_json::from_slice(malformed.pack_bytes.as_ref().unwrap()).unwrap();
        let mut extra_key = packet.clone();
        extra_key["arrays"][0]["unexpected"] = true.into();
        malformed.pack_bytes = Some(serde_json::to_vec(&extra_key).unwrap());
        assert!(matches!(paste(&snapshot, &malformed, &at(3, 6, 0), PREFIX), Err(ClipboardError::ParseFailed(_))));
        extra_key = packet.clone();
        extra_key["sheet"] = 2.into();
        malformed.pack_bytes = Some(serde_json::to_vec(&extra_key).unwrap());
        assert!(matches!(paste(&snapshot, &malformed, &at(3, 6, 0), PREFIX), Err(ClipboardError::ParseFailed(_))));
        packet["arrays"][0]["bottom"] = 999999.into();
        malformed.pack_bytes = Some(serde_json::to_vec(&packet).unwrap());
        assert!(paste(&snapshot, &malformed, &at(3, 6, 0), PREFIX).is_err());
    }
}
