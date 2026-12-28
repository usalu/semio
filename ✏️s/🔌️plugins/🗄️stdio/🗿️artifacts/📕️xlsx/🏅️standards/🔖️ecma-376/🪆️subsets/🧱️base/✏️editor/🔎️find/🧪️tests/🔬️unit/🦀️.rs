use super::*;

#[test]
fn fragmented_find_matches_the_neutral_fixture_at_every_grant() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/matches.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let pattern = Pattern::new(case["query"].as_str().unwrap(), case["matchCase"].as_bool().unwrap(), case["wholeCell"].as_bool().unwrap()).unwrap();
        for grant in [1, 2, 7] {
            let mut cursor = Matcher::new(&pattern);
            for part in case["parts"].as_array().unwrap() {
                let part = part.as_str().unwrap();
                let mut offset = 0;
                while offset < part.len() || cursor.has_pending() {
                    let used = cursor.advance(part, &mut offset, grant).unwrap();
                    assert!(used > 0 && used <= grant);
                }
            }
            assert_eq!(cursor.finish(), case["expected"].as_bool().unwrap(), "{case}");
        }
    }
}

#[test]
fn find_rejects_empty_or_oversized_queries_and_stops_when_cancelled() {
    assert!(Pattern::new("", false, false).is_none());
    assert!(Pattern::new(&"a".repeat(256), false, false).is_none());
    let pattern = Pattern::new("needle", false, false).unwrap();
    let mut cursor = Matcher::new(&pattern);
    cursor.advance("needle", &mut 0, 12).unwrap();
    assert!(cursor.finish());
    cursor.next_cell().unwrap();
    cursor.advance("no match", &mut 0, 16).unwrap();
    assert!(!cursor.finish());
    cursor.cancel();
    assert!(cursor.next_cell().is_err());
    let mut offset = 0;
    assert!(cursor.advance("needle", &mut offset, 1).is_err());
    assert_eq!(offset, 0);
    assert!(!cursor.finish());
}

#[test]
fn repeated_prefixes_make_progress_under_single_character_grants() {
    let pattern = Pattern::new(&format!("{}b", "a".repeat(254)), true, false).unwrap();
    let text = format!("{}b", "a".repeat(100_000));
    let mut matcher = Matcher::new(&pattern);
    let mut offset = 0;
    while offset < text.len() || matcher.has_pending() { assert_eq!(matcher.advance(&text, &mut offset, 1).unwrap(), 1); }
    assert!(matcher.finish());
}

#[test]
fn find_input_is_localized_and_targets_the_displayed_sheet() {
    use semio_ui_locale::Locale;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/engagement.json")).unwrap();
    let window = fixture["window"].as_str().unwrap();
    let id = fixture["sheetId"].as_str().unwrap();
    let name = fixture["sheetName"].as_str().unwrap();
    assert!(view::engagement(None, window, id, name, Locale::En, "controller").is_none());
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let input = view::engagement(Some(view::TOOL_ID), window, id, name, locale, "controller").unwrap().input.unwrap();
        assert_eq!(input.placeholder.as_deref(), fixture[key].as_str());
        let action = input.on_submit.unwrap();
        assert_eq!((action.controller_id.as_str(), action.action.as_str()), ("controller", view::ACTION));
        assert_eq!(action.args, Some(semio_plugin::DslValue::object([("sheetId".into(), semio_plugin::DslValue::String(id.into())), ("sheetName".into(), semio_plugin::DslValue::String(name.into()))])));
    }
}

#[test]
fn find_selection_targets_both_domains_and_resumes_only_in_same_sheet() {
    use super::selection::{start, writes};
    use crate::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::{CELLS_DOMAIN, CELL_GRANULARITY};
    use crate::worksheet_pin::SHEETS_DOMAIN;
    let mut interaction = protocol::InteractionState::default();
    interaction.selection.insert(CELLS_DOMAIN.into(), protocol::DomainSelection { anchor_id: Some("rId2!B7".into()), granularity: CELL_GRANULARITY.into(), ids: vec!["rId2!B7".into()] });
    assert_eq!(start(&interaction, "rId2"), Some((7, 1)));
    assert_eq!(start(&interaction, "rId1"), None);
    let result = writes("sheet-window", "rId2", 1, 7, 1);
    assert_eq!(result.len(), 2);
    assert_eq!(result[0].domain, SHEETS_DOMAIN);
    assert_eq!(result[1].domain, CELLS_DOMAIN);
}

#[test]
fn find_command_roundtrips_with_its_worksheet_identity() {
    use semio_s_artifact_stdio_xlsx_base_commands::XlsxEditorCommand;
    use protocol::OpBinary;
    let command = XlsxEditorCommand::Find { sheet_name: "Daten".into(), sheet_id: "rId2".into(), query: "Straße".into() };
    let wire = command.encode_op().unwrap();
    assert_eq!(XlsxEditorCommand::decode_op(&wire).unwrap(), command);
    assert_eq!(command.action_id(), "find-cells");
}

#[test]
fn find_engagement_arguments_form_a_valid_bounded_command() {
    use super::{job, view};
    use semio_framework_value::DslValue;
    use semio_s_artifact_stdio_xlsx_base_commands::XlsxEditorCommand;
    let args = DslValue::object([("sheetName".into(), DslValue::String("Daten".into())), ("sheetId".into(), DslValue::String("rId2".into())), ("value".into(), DslValue::String("Straße".into()))]);
    assert_eq!(job::parse(Some(&args)).unwrap(), XlsxEditorCommand::Find { sheet_name: "Daten".into(), sheet_id: "rId2".into(), query: "Straße".into() });
    assert_eq!(job::ACTION, view::ACTION);
    let invalid = DslValue::object([("sheetName".into(), DslValue::String("Daten".into())), ("sheetId".into(), DslValue::String("rId2".into())), ("value".into(), DslValue::String("a".repeat(256)))]);
    assert!(job::parse(Some(&invalid)).is_err());
}

#[semio_framework_async_macros::async_test]
async fn find_address_survives_single_and_multiple_selection_modes() {
    use crate::editor::xlsx::standards::v_ecma_376::subsets::base::clipboard::{parse_id, selected_range};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("goto.json")).unwrap();
    let case = &fixture["publication"];
    let sheet = case["sheet"].as_str().unwrap();
    let row = case["row"].as_u64().unwrap() as u32;
    let column = case["column"].as_u64().unwrap() as u32;
    let write = super::selection::write(
        case["operation"].as_u64().unwrap(), case["window"].as_str().unwrap(), sheet,
        row, column, row - 1, column,
    );
    assert_eq!(write.domain, case["cellDomain"].as_str().unwrap());
    assert_ne!(write.domain, crate::worksheet_pin::SHEETS_DOMAIN);
    assert_eq!(write.targets[0].id, case["scope"].as_str().unwrap());
    let pick = semio_plugin::app::TableCellPick::parse(&write.targets[1].id).unwrap();
    assert_eq!(pick.operation, case["operation"].as_u64().unwrap());
    assert_eq!(pick.window, case["window"].as_str().unwrap());
    assert_eq!(pick.scope, case["scope"].as_str().unwrap());
    assert_eq!(pick.table, case["table"].as_str().unwrap());
    let spec = protocol::SelectionSpec { modes: vec![protocol::SelectionMode::Multiple, protocol::SelectionMode::Single], methods: vec![protocol::SelectionMethod::Pick], merges: vec![protocol::MergeMode::Replace], transitive: false, broadcast: true };
    for mode in [protocol::SelectionMode::Multiple, protocol::SelectionMode::Single] {
        let input = protocol::SelectionInput { targets: write.targets.clone(), merge: write.merge, mode };
        let next = protocol::next_selection(&spec, &protocol::DomainSelection::default(), &protocol::DomainTopology::default(), &input).await;
        assert_eq!(next.ids.len(), if mode == protocol::SelectionMode::Single { 1 } else { 2 });
        assert!(next.ids.iter().all(|id| parse_id(id) == Some((sheet, row, column))));
        assert_eq!(selected_range(sheet, &next.ids).as_deref(), case["address"].as_str());
    }
}

#[test]
fn go_to_cell_parses_current_sheet_addresses_and_preserves_wire_identity() {
    use protocol::OpBinary;
    use semio_framework_value::DslValue;
    use semio_s_artifact_stdio_contract::editing::SnapshotEditingCommand;
    use semio_s_artifact_stdio_xlsx_base_commands::{XlsxEditorCommand, xlsx_native_edit_encoded_size};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("goto.json")).unwrap();
    let arguments = |value: &str| DslValue::object([
        ("sheetName".into(), DslValue::String("Daten".into())),
        ("sheetId".into(), DslValue::String("rId2".into())),
        ("value".into(), DslValue::String(value.into())),
        ("locale".into(), DslValue::String("de".into())),
    ]);
    for case in fixture["valid"].as_array().unwrap() {
        let input = case["input"].as_str().unwrap();
        let row = case["target"][0].as_u64().unwrap() as u32;
        let column = case["target"][1].as_u64().unwrap() as u32;
        let command = super::job::parse_goto(Some(&arguments(input))).unwrap();
        assert_eq!(command, XlsxEditorCommand::GoTo { sheet_name: "Daten".into(), sheet_id: "rId2".into(), row, column });
        let wire = command.encode_op().unwrap();
        assert_eq!(XlsxEditorCommand::decode_op(&wire).unwrap(), command);
        let wrapped = SnapshotEditingCommand::Native(command);
        assert_eq!(xlsx_native_edit_encoded_size(&wrapped), Some(wrapped.encode_op().unwrap().len()));
    }
    for case in fixture["invalid"].as_array().unwrap() {
        assert!(super::job::parse_goto(Some(&arguments(case.as_str().unwrap()))).is_err());
    }
    let goto = super::view::engagement(Some(super::view::GOTO_TOOL_ID), "grid", "rId2", "Daten", semio_ui_locale::Locale::De, "editor").unwrap();
    assert_eq!(goto.input.unwrap().on_submit.unwrap().action, "go-to-cell");
}

#[test]
fn retained_visibility_maps_physical_points_and_refuses_hidden_cells() {
    use super::visibility::{VisibilityPoint, VisibilityPointCursor};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧬️schema/💡️inferences/📘️workbook/hidden-axis-viewer.json")).unwrap();
    let document = xml_document_from_text(fixture["xml"].as_str().unwrap()).unwrap();
    let root = document.root.as_ref().unwrap();
    for (row,column,expected) in [
        (1,0,VisibilityPoint::Visible{row:0,column:0}),
        (3,2,VisibilityPoint::Visible{row:1,column:1}),
        (40,2,VisibilityPoint::Visible{row:38,column:1}),
        (2,1,VisibilityPoint::Hidden),
    ] {
        let mut cursor=VisibilityPointCursor::new(row,column).unwrap();
        let mut outcome=None;
        for _ in 0..100_000 { if let Some(value)=cursor.advance(root).unwrap(){outcome=Some(value);break} }
        assert_eq!(outcome,Some(expected));
    }
}

#[test]
fn editor_profiles_publish_the_scoped_find_shortcut() {
    use crate::editor::xlsx::standards::v_ecma_376::subsets::base::create_xlsx_editor;
    use semio_plugin::manifest::shortcuts::{app_find, AppFind, APP_FIND_ACTION_ID};
    use semio_s_artifact_stdio_xlsx_strict::editor::xlsx::standards::v_ecma_376::subsets::strict::create_xlsx_strict_editor;
    use semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::create_xlsx_transitional_editor;

    for app in [create_xlsx_editor(), create_xlsx_strict_editor(), create_xlsx_transitional_editor()] {
        let bindings: Vec<_> = app.keybindings.iter().filter(|binding| binding.action.action == APP_FIND_ACTION_ID).collect();
        let [binding] = bindings.as_slice() else { panic!("expected one Find shortcut in {}", app.id) };
        assert_eq!(binding.keys, "mod+f");
        assert_eq!(binding.action.controller_id, app.controller_id);
        let Some(AppFind::Tool { tool_id, window_kind_id, input_id_prefix }) = app_find(&binding.action.action, binding.action.args.as_ref()) else { panic!("invalid worksheet Find declaration") };
        assert_eq!(tool_id, super::view::TOOL_ID);
        assert!(app.window_kinds.iter().any(|kind| kind.id == window_kind_id));
        for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
            let input = super::view::engagement(Some(&tool_id), "window", "sheet", "Sheet", locale, &app.controller_id).unwrap().input.unwrap();
            assert!(input.id.unwrap().starts_with(&input_id_prefix));
        }
    }
}
