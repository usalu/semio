//! 🧪️ Per-window worksheet choice against the workbook order fixture.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::build_minimal_xlsx;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxSheet, XlsxWorkbook};
use semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx;

#[test]
fn saved_active_sheet_is_used_until_a_local_choice_overrides_it() {
    use crate::{displayed_index, protocol, WorksheetPin, SHEETS_DOMAIN};
    use semio_plugin::app::{InteractionHoverState, InteractionView, PeerPresenceRoot};
    use semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/active-tab.json")).unwrap();
    let (hover, peers, references) = (InteractionHoverState::default(), PeerPresenceRoot::EMPTY, std::collections::BTreeMap::new());
    for case in fixture.as_array().unwrap() {
        let bytes: &[u8] = match case["file"].as_str() {
            Some("hidden") => include_bytes!("🧫️fixtures/active-hidden.xlsx"),
            Some("out-of-range") => include_bytes!("🧫️fixtures/active-out-of-range.xlsx"),
            _ => include_bytes!("🧫️fixtures/active-tab.xlsx"),
        };
        let workbook = decode_xlsx(bytes).unwrap();
        let index = project_worksheet_index(&workbook).unwrap();
        let mut state = protocol::InteractionState::default();
        if let Some(id) = case["navigator"].as_str() {
            state.selection.insert(SHEETS_DOMAIN.into(), protocol::DomainSelection { anchor_id: Some(id.into()), granularity: "worksheet".into(), ids: vec![id.into()] });
        }
        let pin = WorksheetPin { relationship_id: case["pin"].as_str().map(str::to_string) };
        let interaction = InteractionView::new(&state, &hover, &peers, &references);
        let result = displayed_index(&workbook, &index, Some(&pin), &interaction).unwrap();
        assert_eq!(index[result].1, case["expected"].as_str().unwrap(), "{case}");
    }
}

#[test]
fn each_grid_resolves_its_pin_before_the_shared_navigator() {
    use calamine::Reader;
    use crate::{resolve, WorksheetPin};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let index: Vec<(String, String)> = case["index"].as_array().unwrap().iter().map(|sheet| (sheet[0].as_str().unwrap().into(), sheet[1].as_str().unwrap().into())).collect();
        let pin = WorksheetPin { relationship_id: case["pin"].as_str().map(str::to_string) };
        let fallback = (!index.is_empty()).then_some(0);
        let result = resolve(&index, Some(&pin), case["navigator"].as_str(), fallback);
        assert_eq!(result.map(|position| index[position].0.as_str()), case["expected"].as_str(), "{}", case["name"]);
        assert_eq!(resolve(&index, None, case["navigator"].as_str(), fallback), resolve(&index, Some(&WorksheetPin::default()), case["navigator"].as_str(), fallback));
        if let Some(position) = result {
            let workbook = XlsxWorkbook { date_1904: false, sheets: index.iter().map(|(_, name)| XlsxSheet { name: name.clone(), cells: Vec::new() }).collect(), shared_strings: Vec::new() };
            let bytes = encode_xlsx(&build_minimal_xlsx(workbook)).unwrap();
            let reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
            assert_eq!(reference.sheet_names()[position], index[position].1, "{}", case["name"]);
        }
    }
    let index = vec![("rId1".into(), "First".into()), ("rId2".into(), "Second".into())];
    let first = WorksheetPin { relationship_id: Some("rId1".into()) };
    let second = WorksheetPin { relationship_id: Some("rId2".into()) };
    assert_eq!((resolve(&index, Some(&first), Some("rId2"), Some(0)), resolve(&index, Some(&second), Some("rId1"), Some(0))), (Some(0), Some(1)));
}

fn lifecycle_index(names: &[String]) -> Vec<(String, String)> {
    names.iter().enumerate().map(|(position, name)| (format!("rId{}", position + 1), name.clone())).collect()
}

fn lifecycle_names(value: &serde_json::Value) -> Vec<String> {
    value.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_string()).collect()
}

fn lifecycle_stem(locale: &str) -> &'static str {
    use crate::lifecycle::lifecycle_labels;
    use semio_ui_locale::Locale;
    lifecycle_labels(if locale == "de" { Locale::De } else { Locale::En }).default_name.as_str()
}

#[test]
fn navigator_rows_plan_moves_removal_and_default_names_from_the_fixture() {
    use crate::lifecycle::{default_name, plan};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔁️lifecycle.json")).unwrap();
    for case in fixture["plans"].as_array().unwrap() {
        let index = lifecycle_index(&lifecycle_names(&case["sheets"]));
        let rows = plan(&index);
        let expected = case["rows"].as_array().unwrap();
        assert_eq!(rows.len(), expected.len(), "{}", case["name"]);
        for (row, expected) in rows.iter().zip(expected) {
            assert_eq!(row.name, expected["name"].as_str().unwrap(), "{}", case["name"]);
            assert_eq!(row.move_up.map(u64::from), expected["moveUp"].as_u64(), "{} {}", case["name"], row.name);
            assert_eq!(row.move_down.map(u64::from), expected["moveDown"].as_u64(), "{} {}", case["name"], row.name);
            assert_eq!(row.remove, expected["remove"].as_bool().unwrap(), "{} {}", case["name"], row.name);
        }
        assert_eq!(default_name(&index, lifecycle_stem(case["locale"].as_str().unwrap())), case["addName"].as_str().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn navigator_default_names_fill_gaps_without_matching_noncanonical_numbers() {
    use crate::lifecycle::default_name;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔁️lifecycle.json")).unwrap();
    for case in fixture["defaultNames"].as_array().unwrap() {
        let stem = lifecycle_stem(case["locale"].as_str().unwrap());
        let names = match case.get("sheets") {
            Some(sheets) => lifecycle_names(sheets),
            None => {
                let start = case["series"]["start"].as_u64().unwrap();
                let count = case["series"]["count"].as_u64().unwrap();
                let upper = stem.to_uppercase();
                (start..start + count).map(|number| format!("{upper}{number}")).collect()
            }
        };
        assert_eq!(default_name(&lifecycle_index(&names), stem), case["expected"].as_str().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn navigator_bindings_replay_the_fixture_sequences_in_the_order_calamine_reads() {
    use crate::lifecycle::{default_name, plan};
    use calamine::Reader;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔁️lifecycle.json")).unwrap();
    for sequence in fixture["sequences"].as_array().unwrap() {
        let mut names = lifecycle_names(&sequence["initial"]);
        for step in sequence["steps"].as_array().unwrap() {
            let index = lifecycle_index(&names);
            let rows = plan(&index);
            let (args, control) = (&step["args"], step["via"]["control"].as_str().unwrap());
            let row = step["via"]["row"].as_str().map(|name| rows.iter().find(|row| row.name == name).unwrap_or_else(|| panic!("{} has no row {name}", sequence["name"])));
            match (control, step["command"].as_str().unwrap(), row) {
                ("rename", "rename-worksheet", Some(row)) => {
                    assert_eq!(args["name"].as_str().unwrap(), row.name);
                    let position = names.iter().position(|name| *name == row.name).unwrap();
                    names[position] = args["value"].as_str().unwrap().to_string();
                }
                ("moveUp" | "moveDown", "move-worksheet", Some(row)) => {
                    let destination = if control == "moveUp" { row.move_up } else { row.move_down }.expect("the row offers this move");
                    assert_eq!((args["name"].as_str().unwrap(), args["position"].as_u64().unwrap()), (row.name.as_str(), u64::from(destination)));
                    let from = names.iter().position(|name| *name == row.name).unwrap();
                    let moved = names.remove(from);
                    names.insert(destination as usize - 1, moved);
                }
                ("remove", "remove-worksheet", Some(row)) => {
                    assert!(row.remove);
                    assert_eq!(args["name"].as_str().unwrap(), row.name);
                    names.retain(|name| *name != row.name);
                }
                ("add", "add-worksheet", None) => {
                    assert_eq!(args["name"].as_str().unwrap(), default_name(&index, lifecycle_stem(sequence["locale"].as_str().unwrap())));
                    names.push(args["name"].as_str().unwrap().to_string());
                }
                other => panic!("unknown step {other:?}"),
            }
            assert_eq!(names, lifecycle_names(&step["after"]), "{} {}", sequence["name"], step["command"]);
        }
        let workbook = XlsxWorkbook { date_1904: false, sheets: names.iter().map(|name| XlsxSheet { name: name.clone(), cells: Vec::new() }).collect(), shared_strings: Vec::new() };
        let bytes = encode_xlsx(&build_minimal_xlsx(workbook)).unwrap();
        let reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
        assert_eq!(reference.sheet_names(), names, "{}", sequence["name"]);
    }
}

#[test]
fn lifecycle_labels_exist_in_english_and_german_without_a_default_language() {
    use crate::lifecycle::lifecycle_labels;
    use semio_ui_locale::Locale;
    let (english, german) = (lifecycle_labels(Locale::En), lifecycle_labels(Locale::De));
    let mut count = 0;
    english.for_each_label(|name, label| {
        count += 1;
        let mut other = None;
        german.for_each_label(|german_name, german_label| if german_name == name { other = Some(german_label.as_str().to_string()) });
        assert!(!label.as_str().is_empty() && other.is_some_and(|text| !text.is_empty() && text != label.as_str()), "{name}");
    });
    assert_eq!(count, 7);
}

#[test]
fn viewer_choices_preserve_visible_physical_workbook_indexes() {
    use crate::{protocol, viewer_displayed_index, viewer_worksheets, WorksheetPin, SHEETS_DOMAIN};
    use semio_plugin::app::{InteractionHoverState, InteractionView, PeerPresenceRoot};
    use semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_catalogue;
    let document = decode_xlsx(include_bytes!("🧫️fixtures/active-tab.xlsx")).unwrap();
    let catalogue = project_worksheet_catalogue(&document).unwrap();
    assert_eq!(catalogue.visible, [true, true, false]);
    assert_eq!(catalogue.initial, Some(1));
    let prepared = catalogue.prepare("rId2").unwrap();
    let direct = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::prepare_selected_worksheet(&document, "rId2").unwrap();
    assert_eq!(prepared.name, "Active");
    assert_eq!(prepared.used_extent(), direct.used_extent());
    assert_eq!(prepared.source().0, direct.source().0);
    assert!(std::ptr::eq(prepared.source().1, direct.source().1));
    assert!(catalogue.prepare("missing").is_err());
    let visible = viewer_worksheets(&document).unwrap();
    assert_eq!(visible.iter().map(|(_, name)| name.as_str()).collect::<Vec<_>>(), ["First", "Active"]);
    let (hover, peers, references) = (InteractionHoverState::default(), PeerPresenceRoot::EMPTY, std::collections::BTreeMap::new());
    let mut state = protocol::InteractionState::default();
    state.selection.insert(SHEETS_DOMAIN.into(), protocol::DomainSelection { anchor_id: Some("rId1".into()), granularity: "worksheet".into(), ids: vec!["rId1".into()] });
    let interaction = InteractionView::new(&state, &hover, &peers, &references);
    let hidden = WorksheetPin { relationship_id: Some("rId3".into()) };
    assert_eq!(viewer_displayed_index(&catalogue, Some(&hidden), &interaction), Some(0));
    let active = WorksheetPin { relationship_id: Some("rId2".into()) };
    assert_eq!(viewer_displayed_index(&catalogue, Some(&active), &interaction), Some(1));
    let empty = protocol::InteractionState::default();
    let follow = InteractionView::new(&empty, &hover, &peers, &references);
    assert_eq!(viewer_displayed_index(&catalogue, Some(&hidden), &follow), Some(1));
}

#[test]
fn editor_open_collapses_xml_whitespace_in_saved_tab_and_skips_hidden_tabs() {
    use crate::{displayed_index, protocol};
    use semio_plugin::app::{InteractionHoverState, InteractionView, PeerPresenceRoot};
    use semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::project_worksheet_index;
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
    fn set_active(node: &mut XmlNode, value: &str) -> bool {
        let XmlNode::Element { name, attrs, children } = node else { return false };
        if name == "workbookView" {
            let Some(active) = attrs.iter_mut().find(|attr| attr.name == "activeTab") else { return false };
            active.value = value.into();
            return true;
        }
        children.iter_mut().any(|child| set_active(child, value))
    }
    fn set_hidden_state(node: &mut XmlNode, value: &str) -> bool {
        let XmlNode::Element { name, attrs, children } = node else { return false };
        if name == "sheet" {
            if let Some(state) = attrs.iter_mut().find(|attr| attr.name == "state" && attr.value == "hidden") {
                state.value = value.into();
                return true;
            }
        }
        children.iter_mut().any(|child| set_hidden_state(child, value))
    }
    let (hover, peers, references) = (InteractionHoverState::default(), PeerPresenceRoot::EMPTY, std::collections::BTreeMap::new());
    let state = protocol::InteractionState::default();
    let interaction = InteractionView::new(&state, &hover, &peers, &references);
    for hidden_state in ["hidden", "veryHidden"] {
        for (lexical, expected) in [("  +1  ", 1), ("\t2\r\n", 0), ("1 0", 0), ("4294967296", 0)] {
            let mut document = decode_xlsx(include_bytes!("🧫️fixtures/active-tab.xlsx")).unwrap();
            let path = document.workbook_part_path().unwrap();
            let root = document.xml_part_mut(&path).unwrap().document.root.as_mut().unwrap();
            assert!(set_active(root, lexical));
            assert!(set_hidden_state(root, hidden_state));
            let index = project_worksheet_index(&document).unwrap();
            assert_eq!(displayed_index(&document, &index, None, &interaction), Some(expected), "{hidden_state} {lexical:?}");
        }
    }
}
