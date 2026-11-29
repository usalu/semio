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
