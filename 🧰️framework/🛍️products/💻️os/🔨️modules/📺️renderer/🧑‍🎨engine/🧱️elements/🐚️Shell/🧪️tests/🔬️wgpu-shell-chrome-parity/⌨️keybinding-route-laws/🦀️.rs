/// ⌨️ Keybinding route laws: one matched app chord routed over the language-agnostic fixture the React `routeAppKeybindingV1` answers too.

const KEYBINDING_ROUTE_FIXTURE: &str = include_str!("../../../../🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️keybinding-route/🔣️.json");

fn keybinding_route_command(id: &str) -> semio_framework::CommandDefinition {
    semio_framework::CommandDefinition::new_catalog(id, LocalizedLabel::native(id, id), "document", semio_framework::ActionKind::Mutation)
}

#[test]
fn every_row_of_the_keybinding_route_fixture_routes_identically() {
    let fixture: Value = serde_json::from_str(KEYBINDING_ROUTE_FIXTURE).expect("⌨️ the shared keybinding-route fixture parses");
    let strings = |value: &Value| -> Vec<String> { value.as_array().expect("⌨️ fixture id list").iter().map(|id| id.as_str().expect("⌨️ fixture id").to_string()).collect() };
    let mut app = parity_app("note.editor", AppRole::Editor, dialectless(), "note", "note", &["edit"]);
    app.id = fixture["app"]["id"].as_str().expect("⌨️ fixture app id").into();
    let kinds: Vec<WindowKindDefinition> = fixture["app"]["windowKinds"].as_array().expect("⌨️ fixture kinds").iter().map(|kind| {
        let id = kind["id"].as_str().expect("⌨️ fixture kind id");
        WindowKindDefinition {
            initial_utility_id: None,
            id: id.into(),
            label: LocalizedLabel::native(id, id),
            body_key: format!("{id}.body"),
            surface_kind: semio_ui_declaration::ui::SurfaceKind::Canvas2d,
            icon_id: "app-window".into(),
            options: Default::default(),
            actions: strings(&kind["actions"]).iter().map(|action| semio_framework::ActionDefinition::new(action, LocalizedLabel::native(action, action), semio_framework::ActionKind::Mutation, "create")).collect(),
            utilities: vec![],
            interactions: vec![],
            params_schema: None,
            artifact_snapshot_schema: None,
            input_event_schema: None,
            output_schema: None,
            capabilities: vec![],
        }
    }).collect();
    app.window_kinds = WindowKinds::try_from(kinds).expect("⌨️ a fixture app declares at least one window kind");
    app.commands = strings(&fixture["app"]["commands"]).iter().map(|id| keybinding_route_command(id)).collect();
    let mut modes: Vec<ModeDefinition> = fixture["app"]["modes"].as_array().expect("⌨️ fixture modes").iter().map(|mode| {
        let id = mode["id"].as_str().expect("⌨️ fixture mode id");
        ModeDefinition { id: id.into(), label: LocalizedLabel::native(id, id), icon_id: "pencil".into(), tools: Vec::new(), layout_id: None, commands: strings(&mode["commands"]).iter().map(|command| keybinding_route_command(command)).collect() }
    }).collect();
    let first = modes.remove(0);
    app.modes = Modes::new(first, modes);
    let mounted: Vec<WindowScopeInstanceV1> = fixture["mounted"].as_array().expect("⌨️ fixture mounted").iter().map(|instance| WindowScopeInstanceV1 { id: instance["id"].as_str().expect("⌨️ mounted id").into(), window_kind_id: instance["windowKindId"].as_str().expect("⌨️ mounted kind").into() }).collect();
    let plugin_id = fixture["pluginId"].as_str().expect("⌨️ fixture plugin id");
    for case in fixture["cases"].as_array().expect("⌨️ fixture cases") {
        let route = route_app_keybinding_v1(plugin_id, &app, case["activeModeId"].as_str(), &mounted, case["focusedWindowId"].as_str(), case["actionId"].as_str().expect("⌨️ case action"), case["editableFocused"].as_bool().expect("⌨️ case editable"));
        let expected = &case["expected"];
        match (expected["kind"].as_str().expect("⌨️ expected kind"), route) {
            ("suppressed", AppKeybindingRouteV1::Suppressed) | ("command", AppKeybindingRouteV1::Command) | ("unowned", AppKeybindingRouteV1::Unowned) => {}
            ("window", AppKeybindingRouteV1::Window(_, window_id)) => assert_eq!(Some(window_id.as_str()), expected["windowId"].as_str(), "{}", case["name"]),
            (kind, other) => panic!("{}: expected {kind}, routed {other:?}", case["name"]),
        }
    }
}

const UTILITY_SHORTCUT_FIXTURE: &str = include_str!("../../../../🏛️ShellHost/🧪️tests/🧫️fixtures/🧰️utility-shortcuts/🔣️.json");
const TOOL_SHORTCUT_FIXTURE: &str = include_str!("../../../../🏛️ShellHost/🧪️tests/🧫️fixtures/🛠️tool-shortcuts/🔣️.json");

/// ⌨️ A fixture DOM event as this renderer's key and modifiers, with `ctrlKey`/`metaKey` read as the host accelerator.
fn fixture_key_event(event: &Value) -> (KeyAction, PointerModifiers) {
    let flag = |name: &str| event[name].as_bool().unwrap_or(false);
    let accelerator = flag("ctrlKey") || flag("metaKey");
    let apple = semio_renderer_wgpu_host_base::host_platform_uses_meta();
    let modifiers = PointerModifiers { ctrl: accelerator && !apple, meta: accelerator && apple, shift: flag("shiftKey"), alt: flag("altKey"), repeat: false, physical: event["code"].as_str().and_then(ui_render::chord_physical_v1) };
    (KeyAction::Char(event["key"].as_str().expect("⌨️ event key").to_string()), modifiers)
}

#[test]
fn every_page_row_of_the_utility_shortcut_fixture_resolves_identically() {
    let fixture: Value = serde_json::from_str(UTILITY_SHORTCUT_FIXTURE).expect("🧰️ the shared utility-shortcut fixture parses");
    for case in fixture["cases"].as_array().expect("🧰️ cases").iter().filter(|case| case["focus"] == "page" && case["event"]["isComposing"] != true) {
        let (action, modifiers) = fixture_key_event(&case["event"]);
        let resolved = fixture["bindings"].as_array().expect("🧰️ bindings").iter().filter(|binding| binding["action"]["action"] == semio_framework::SET_ACTIVE_UTILITY_ACTION_ID).find(|binding| semio_renderer_wgpu_shell_docs::key_event_matches_chord(&action, &modifiers, binding["keys"].as_str().expect("🧰️ keys"))).and_then(|binding| binding["action"]["args"]["utilityId"].as_str());
        assert_eq!(resolved, case["expected"].as_str(), "{}", case["name"]);
    }
}

#[test]
fn a_utility_chord_arms_the_offering_window_and_keeps_an_armed_utility() {
    let fixture: Value = serde_json::from_str(UTILITY_SHORTCUT_FIXTURE).expect("🧰️ the shared utility-shortcut fixture parses");
    let windows = &fixture["windows"];
    let mut app = parity_app("note.editor", AppRole::Editor, dialectless(), "note", "note", &["edit"]);
    let kinds: Vec<WindowKindDefinition> = windows["kinds"].as_array().expect("🧰️ kinds").iter().map(|kind| {
        let id = kind["id"].as_str().expect("🧰️ kind id");
        WindowKindDefinition {
            initial_utility_id: None,
            id: id.into(),
            label: LocalizedLabel::native(id, id),
            body_key: format!("{id}.body"),
            surface_kind: semio_ui_declaration::ui::SurfaceKind::Canvas2d,
            icon_id: "app-window".into(),
            options: Default::default(),
            actions: Vec::new(),
            utilities: kind["utilities"].as_array().expect("🧰️ utilities").iter().map(|utility| semio_framework::UtilityRef::from(utility.as_str().expect("🧰️ utility id"))).collect(),
            interactions: vec![],
            params_schema: None,
            artifact_snapshot_schema: None,
            input_event_schema: None,
            output_schema: None,
            capabilities: vec![],
        }
    }).collect();
    app.window_kinds = WindowKinds::try_from(kinds).expect("🧰️ a fixture app declares at least one window kind");
    let mounted: Vec<WindowScopeInstanceV1> = windows["mounted"].as_array().expect("🧰️ mounted").iter().map(|instance| WindowScopeInstanceV1 { id: instance["id"].as_str().expect("🧰️ mounted id").into(), window_kind_id: instance["windowKindId"].as_str().expect("🧰️ mounted kind").into() }).collect();
    for case in windows["cases"].as_array().expect("🧰️ window cases") {
        let armed = case["armed"].as_array().expect("🧰️ armed");
        let chord = resolve_utility_chord_v1(&app, &mounted, case["focused"].as_str(), case["utility"].as_str().expect("🧰️ utility"), |window| armed.iter().any(|id| id == window));
        let window = case["expected"]["windowId"].as_str().map(str::to_string);
        let expected = match case["expected"]["kind"].as_str().expect("🧰️ kind") {
            "arm" => UtilityChordV1::Arm(window.expect("🧰️ window")),
            "keep" => UtilityChordV1::Keep(window.expect("🧰️ window")),
            _ => UtilityChordV1::Unowned,
        };
        assert_eq!(chord, expected, "{}", case["name"]);
    }
}

#[test]
fn shifted_bracket_and_digit_chords_match_the_shared_rows() {
    let fixture: Value = serde_json::from_str(TOOL_SHORTCUT_FIXTURE).expect("🛠️ the shared tool-shortcut fixture parses");
    let rows: Vec<&Value> = fixture["shiftedDigitChords"].as_array().expect("🛠️ rows").iter().collect();
    assert!(!rows.is_empty(), "🛠️ the fixture names shifted rows");
    for row in rows {
        let (action, modifiers) = fixture_key_event(&row["event"]);
        assert_eq!(semio_renderer_wgpu_shell_docs::key_event_matches_chord(&action, &modifiers, row["chord"].as_str().expect("🛠️ chord")), row["matches"].as_bool().expect("🛠️ matches"), "{} {}", row["chord"], row["event"]["key"]);
    }
}

const CHORD_KEY_FIXTURE: &str = include_str!("../../../../🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️chord-key/🔣️.json");

/// ⚖️ LAW: the dispatched chord key of every shared row matches the chord exactly when React's matcher does, and an Alt-typed bracket matches none.
#[test]
fn alt_composed_keys_match_and_typed_brackets_do_not() {
    let fixture: Value = serde_json::from_str(CHORD_KEY_FIXTURE).expect("⌨️ the shared chord-key fixture parses");
    let previous = semio_renderer_wgpu_host_base::host_platform_uses_meta();
    for row in fixture["rows"].as_array().expect("⌨️ rows") {
        semio_renderer_wgpu_host_base::set_host_platform_uses_meta(row["platform"] == "mac");
        let event = &row["event"];
        let flag = |name: &str| event[name].as_bool().unwrap_or(false);
        let modifiers = PointerModifiers { ctrl: flag("ctrlKey"), meta: flag("metaKey"), shift: flag("shiftKey"), alt: flag("altKey"), repeat: false, physical: None };
        let action = KeyAction::Char(row["chordKey"].as_str().expect("⌨️ chord key").to_string());
        let matched = semio_renderer_wgpu_shell_docs::key_event_matches_chord(&action, &modifiers, row["chord"].as_str().expect("⌨️ chord"));
        assert_eq!(matched, row["matches"].as_bool().expect("⌨️ matches"), "{row}");
    }
    semio_renderer_wgpu_host_base::set_host_platform_uses_meta(previous);
}

#[test]
fn run_chords_use_the_addressed_pane_then_the_armed_mode_tool() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("../../../../🛠️ShellHelpers/⏯️tool-run-window/🧫️fixtures/run-chord.json")).expect("⌨️ run chord cases");
    for row in rows {
        let tools = row["tools"].as_array().unwrap().iter().map(|id| id.as_str().unwrap());
        let allowed = row["allowed"].as_array().unwrap();
        let choice = semio_renderer_wgpu_shell_commands::run_chord_id_v1(
            row["bound"].as_str(), row["active"].as_str(), |id| id == "brush" && allowed.iter().any(|entry| entry == id),
            row["armed"].as_str(), tools,
        );
        assert_eq!(choice, row["expected"].as_str(), "{}", row["name"]);
    }
}

const HISTORY_KEY_ROUTE_FIXTURE: &str = include_str!("../../../../🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️history-key-route/🔣️.json");

#[test]
fn history_shortcut_projection_matches_the_shared_corpus() {
    let fixture: Value = serde_json::from_str(HISTORY_KEY_ROUTE_FIXTURE).expect("⌨️ history fixture");
    for row in fixture["nativeProjection"].as_array().expect("⌨️ native projection rows") {
        let mut overrides = std::collections::HashMap::new();
        if let Some(keys) = row["override"].as_str() {
            overrides.insert("undo".to_string(), keys.to_string());
        }
        let keys = semio_renderer_wgpu_shell_chrome_state::history_effective_keys(&overrides, "undo", row["declared"].as_str().unwrap());
        let actual = semio_renderer_wgpu_shell_chrome_state::history_shortcut_aria(keys, row["platform"] == "mac");
        assert_eq!(actual.as_deref(), row["expected"].as_str(), "{}", row["id"]);
    }
}
