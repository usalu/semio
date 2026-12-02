//! 🗣️ Context-menu selection laws over the language-agnostic `🧫️fixtures/🔣️.json` (ICU-checked by `🟦️.ts`): the Rust glossary
//! is exactly the fixture's, every phrase case and delete row reproduces, and `Menu` resolves declared rows in the caller's
//! axes with a disabled row carrying its reason.

use super::*;

const CONTEXT_MENU_SELECTION_JSON: &str = include_str!("🧫️fixtures/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(CONTEXT_MENU_SELECTION_JSON).expect("the context-menu selection fixture")
}

fn locale_of(value: &serde_json::Value) -> Locale {
    match value.as_str() {
        Some("en") => Locale::En,
        Some("de") => Locale::De,
        other => panic!("the fixture names an unknown locale {other:?}"),
    }
}

fn kind_of(value: &serde_json::Value) -> SelectionKind {
    SelectionKind::ALL.into_iter().find(|kind| value.as_str() == Some(kind.key())).unwrap_or_else(|| panic!("the fixture names an unknown kind {value}"))
}

fn ids(count: u64, prefix: &str) -> Vec<String> {
    (0..count).map(|index| format!("{prefix}{index}")).collect()
}

/// ⚖️ LAW: the Rust selection-kind table and labels are exactly the fixture glossary, both ways, in both locales.
#[test]
fn the_selection_glossary_is_the_fixture_glossary() {
    let fixture = fixture();
    let kinds = fixture["kinds"].as_object().expect("kinds");
    assert_eq!(kinds.len(), SelectionKind::ALL.len(), "every fixture kind has a Rust variant");
    for kind in SelectionKind::ALL {
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let forms = &kinds[kind.key()][key];
            assert_eq!(kind.words(locale), (forms["one"].as_str().expect("one"), forms["other"].as_str().expect("other")), "{} {key}", kind.key());
            assert_eq!(delete_selection().resolve(Terminology::Native, locale), fixture["labels"]["deleteSelection"][key].as_str().expect("delete label"));
            assert_eq!(nothing_selected().resolve(Terminology::Native, locale), fixture["labels"]["nothingSelected"][key].as_str().expect("reason"));
        }
    }
}

/// ⚖️ LAW: every fixture phrase case reproduces, including the uncounted `None`.
#[test]
fn every_selection_phrase_case_reproduces() {
    for case in fixture()["cases"].as_array().expect("cases") {
        let counts: Vec<(usize, SelectionKind)> = case["counts"].as_array().expect("counts").iter().map(|entry| (entry["count"].as_u64().expect("count") as usize, kind_of(&entry["kind"]))).collect();
        assert_eq!(selection_count_phrase(locale_of(&case["locale"]), &counts).as_deref(), case["expected"].as_str(), "{}", case["name"]);
    }
}

/// ⚖️ LAW: every fixture delete row reproduces under both dispatches; an empty selection is disabled with its reason and no
/// action, and a selection names its ids in the one `delete` row.
#[test]
fn every_delete_row_case_reproduces_and_an_empty_selection_never_dispatches() {
    for case in fixture()["deleteRows"].as_array().expect("delete rows") {
        let locale = locale_of(&case["locale"]);
        let (nodes, edges) = (ids(case["nodes"].as_u64().expect("nodes"), "n"), ids(case["edges"].as_u64().expect("edges"), "e"));
        for dispatch in [NodeGraphDeleteDispatch::Direct, NodeGraphDeleteDispatch::ViaNodeGraphEdit] {
            let row = node_graph_delete_selection_spec(delete_selection().resolve(Terminology::Native, locale), &ViewModel::new(locale, Terminology::Native), &nodes, &edges, dispatch);
            assert_eq!(row.label.as_deref(), case["label"].as_str(), "{}", case["name"]);
            assert_eq!(row.reason.as_deref(), case["reason"].as_str(), "{}", case["name"]);
            assert_eq!((row.id.as_str(), row.destructive), ("delete-selection", Some(true)));
            match case["reason"].as_str() {
                Some(_) => assert_eq!((row.disabled, row.action.as_deref(), row.args.is_none()), (Some(true), None, true), "{}", case["name"]),
                None => {
                    assert_eq!(row.disabled, None, "{}", case["name"]);
                    let expected_action = match dispatch {
                        NodeGraphDeleteDispatch::Direct => "deleteSelection",
                        NodeGraphDeleteDispatch::ViaNodeGraphEdit => "nodeGraphEdit",
                    };
                    assert_eq!(row.action.as_deref(), Some(expected_action));
                }
            }
        }
    }
}

/// ⚖️ LAW: `Menu` resolves a declared row in the caller's locale and keeps a disabled row's reason in that locale.
#[test]
fn a_menu_resolves_declared_rows_and_reasons_in_the_callers_locale() {
    let mut registry = AppActionRegistry::default();
    registry.actions.insert("clearSelection".to_string(), ActionDefinition::bounded_catalog("clearSelection", LocalizedLabel::native("Clear selection", "Auswahl aufheben"), ActionKind::View));
    for (locale, label, because) in [(Locale::En, "Clear selection", "Nothing selected"), (Locale::De, "Auswahl aufheben", "Nichts ausgewählt")] {
        let rows = Menu::of(&registry, &ViewModel::new(locale, Terminology::Native)).action("clearSelection").destructive("clearSelection").disabled_because(&nothing_selected()).build();
        assert_eq!(rows.len(), 2);
        assert_eq!((rows[0].label.as_deref(), rows[0].disabled, rows[0].reason.as_deref()), (Some(label), None, None));
        assert_eq!((rows[1].label.as_deref(), rows[1].disabled, rows[1].reason.as_deref(), rows[1].action.as_deref(), rows[1].destructive), (Some(label), Some(true), Some(because), Some("clearSelection"), Some(true)));
    }
}

/// 🎛️ Declared commands retain their localized presentation and dispatch payload.
#[test]
fn commands_resolve_and_carry_arguments() {
    let case: serde_json::Value = serde_json::from_str(include_str!("command-cases.json")).unwrap();
    let id = case["id"].as_str().unwrap();
    let en = case["labels"]["en"].as_str().unwrap();
    let de = case["labels"]["de"].as_str().unwrap();
    let icon = case["icon"].as_str().unwrap();
    let mut registry = AppActionRegistry::default();
    registry.app_commands.insert(id.into(), CommandDefinition::new(id, LocalizedLabel::native(en, de), "object", icon, ActionKind::Mutation));
    let args = &case["args"];
    for (locale, label) in [(Locale::En, en), (Locale::De, de)] {
        let rows = Menu::of(&registry, &ViewModel::new(locale, Terminology::Native)).command(id).command_args(id, DslValue::from(args)).destructive_command(id).build();
        assert_eq!(rows.len(), 3);
        for row in &rows {
            assert_eq!((row.id.as_str(), row.label.as_deref(), row.icon.as_deref(), row.action.as_deref()), (id, Some(label), Some(icon), Some(id)));
        }
        assert_eq!(rows[0].args, None);
        assert_eq!(rows[1].args, Some(DslValue::from(args)));
        assert_eq!(rows[2].destructive, Some(true));
    }
}

/// 🚫 Unknown declarations panic in debug and leave preceding rows untouched in release.
#[test]
fn unknown_rows_do_not_modify_the_previous_row() {
    let registry = AppActionRegistry::default();
    let axes = ViewModel::new(Locale::En, Terminology::Native);
    for variant in 0..4 {
        let build = || {
            let menu = Menu::of(&registry, &axes).item(ContextMenuItemSpec { id: "prior".into(), ..Default::default() });
            match variant {
                0 => menu.destructive_command("unknown"),
                1 => menu.destructive("unknown"),
                2 => menu.checked("unknown", true),
                _ => menu.command("unknown").disabled_because(&nothing_selected()),
            }.build()
        };
        if cfg!(debug_assertions) {
            let error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(build)).unwrap_err();
            let message = error.downcast_ref::<String>().map(String::as_str).or_else(|| error.downcast_ref::<&str>().copied()).unwrap();
            assert!(message.contains(if variant == 0 || variant == 3 { "Menu::command: unknown command id" } else { "Menu::action: unknown action id" }));
        } else {
            let rows = build();
            assert_eq!(rows.len(), 1);
            assert_eq!((rows[0].id.as_str(), rows[0].destructive, rows[0].checked, rows[0].disabled), ("prior", None, None, None));
        }
    }
}
