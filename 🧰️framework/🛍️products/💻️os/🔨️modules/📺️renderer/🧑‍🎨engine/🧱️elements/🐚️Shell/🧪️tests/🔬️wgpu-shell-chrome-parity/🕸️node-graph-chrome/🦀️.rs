/// 🕸️ The node graph's shell chrome: the evaluation pill and its control, the graph chords, the tidy menu item and the tidy action the shell keeps.

#[test]
fn the_evaluation_pill_and_its_control_say_what_the_shared_cases_say() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../🕸️NodeGraph/⏳️evaluation/🧫️fixtures/🔣️.json")).expect("shared evaluation cases");
    let theme = resolve_theme("dark");
    let bounds = Rect::new(0.0, 0.0, 640.0, 480.0);
    for case in fixture["cases"].as_array().expect("cases").iter().filter(|case| case["button"].is_string()) {
        let running = case["expected"]["phase"] == "running";
        let count = |key: &str| usize::try_from(case["expected"][key].as_u64().expect("count")).expect("count fits");
        for (is_de, expected) in [(false, case), (true, &case["de"])] {
            let overlays = semio_renderer_wgpu_shell_view_chrome::graph_evaluation_overlays_for(&[("graph", bounds, running, count("done"), count("total"))], &[], &theme, is_de);
            let [(pill, rect, control, origin)] = overlays.as_slice() else { panic!("one graph, one pill") };
            assert_eq!(pill.phase_text, expected["text"].as_str().expect("text"));
            assert_eq!(control.label, expected["button"].as_str().expect("button"));
            assert_eq!(control.control_id, "shell.graph.evaluation::graph");
            assert_eq!(origin.x, rect.x + rect.w, "the control shares the pill's trailing edge");
        }
    }
}

#[test]
fn shift_escape_cancels_a_running_evaluation_and_shift_l_tidies() {
    let shift = PointerModifiers { shift: true, ctrl: false, alt: false, meta: false, repeat: false, physical: None };
    let plain = PointerModifiers { shift: false, ..shift };
    let chord = |action: &KeyAction, modifiers: &PointerModifiers, cancel: Option<&str>| semio_renderer_wgpu_shell_pointer::node_graph_chord_action(action, modifiers, cancel, "flow", "surface", "window");
    let cancelled = chord(&KeyAction::Escape, &shift, Some("flowEvalCancel")).expect("a running evaluation is cancelled");
    assert_eq!((cancelled.controller_id.as_str(), cancelled.action.as_str()), ("flow", "flowEvalCancel"));
    let mut scoped = cancelled;
    semio_renderer_wgpu_shell_window_actions::scope_action_to_window(&mut scoped, "window");
    let args = scoped.args.as_ref().expect("scoped cancellation arguments");
    assert_eq!(args.get("surfaceId").and_then(|value| value.as_str()), Some("surface"));
    assert_eq!(args.get("windowId").and_then(|value| value.as_str()), Some("window"));
    assert!(chord(&KeyAction::Escape, &shift, None).is_none(), "nothing runs");
    assert!(chord(&KeyAction::Escape, &plain, Some("flowEvalCancel")).is_none());
    let tidy = chord(&KeyAction::Char("L".to_string()), &shift, None).expect("Shift+L tidies");
    assert_eq!(tidy.action, semio_renderer_wgpu_shell_vocab::NODE_GRAPH_TIDY_ACTION_ID);
    assert!(chord(&KeyAction::Char("l".to_string()), &plain, None).is_none());
}

#[test]
fn the_tidy_menu_item_needs_two_selected_nodes_and_names_its_window() {
    for (is_de, label) in [(false, "Tidy up selection"), (true, "Auswahl anordnen")] {
        let item = semio_renderer_wgpu_shell_pointer::node_graph_tidy_menu_item("window", 2, is_de);
        assert_eq!((item.label.as_str(), item.disabled), (label, false));
        assert_eq!(item.action.expect("an action").action, semio_renderer_wgpu_shell_vocab::NODE_GRAPH_TIDY_ACTION_ID);
    }
    assert!(semio_renderer_wgpu_shell_pointer::node_graph_tidy_menu_item("window", 1, false).disabled);
}

#[test]
fn the_shell_keeps_the_tidy_action_to_itself() {
    let mut shell = host_test_shell();
    let tidy = ActionDescriptor { controller_id: "framework".into(), action: semio_renderer_wgpu_shell_vocab::NODE_GRAPH_TIDY_ACTION_ID.into(), args: Some(semio_framework::dsl_value!({ "windowId": "no-graph" })) };
    assert_eq!(semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(tidy)), Ok(()));
    assert!(shell.chrome.error.is_none());
}
