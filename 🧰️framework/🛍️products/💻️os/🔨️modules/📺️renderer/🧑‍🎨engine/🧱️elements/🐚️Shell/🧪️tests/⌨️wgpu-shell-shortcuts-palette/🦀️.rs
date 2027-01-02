//! ⌨️🔍️ Laws for the wgpu shell's shortcut table and command palette against the React shell
//! (packet W1c of ticket 26/09/17/WGPU-RENDERER-REACT-PARITY).
//!
//! Two contracts are pinned here:
//! - `SHELL_SHORTCUT_ROWS` is the executable chrome subset of React's `SHELL_KEYBINDINGS`
//!   (`🔨️modules/🖱️ui/🔨️modules/🕹️control-keybinding-context/🟦️.tsx`), every row resolves to a verb that
//!   actually runs, and every row's chord is reserved against app keybindings — a row can never be
//!   reserved-but-dead or dispatched-but-shadowable.
//! - the palette lists and EXECUTES every in-palette command of every owner, and ranks its rows with the
//!   very algorithm React's `UISearch` uses (`🔨️modules/🖱️ui/🔨️modules/🔎️fuzzy-ranking/🟦️.ts`).

use semio_renderer_wgpu_shell_keys::PointerKeyboard as _;
use semio_renderer_wgpu_fixtures::shell::{host_test_shell, split_pane_shell, test_app, tree_pointer_record};
use semio_renderer_wgpu_shell_window_actions::WindowActionsCtx;
use super::*;
use semio_framework::{ActionArgDef, ActionArgOption, ActionKind, CommandDefinition, CommandOwnerAddress};
use semio_framework::kernel::{ClipboardFragment, Effect};

fn workspace_clipboard_fragment(label: &str) -> ClipboardFragment {
    ClipboardFragment {
        schema: "puzzle.2d.clipboard.v1".into(),
        media_type: semio_framework::MediaType { class: semio_framework::MediaClass::TwoD, form: semio_framework::MediaForm::Design },
        dsl_text: "{}".into(),
        pack_bytes: None,
        source_app: "puzzle.2d".into(),
        label: label.into(),
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn held_clipboard_writes_preserve_order_and_wait_for_original_deferred_source() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🛠️ShellHelpers/🧪️tests/🧫️fixtures/📋️clipboard-order.json")).unwrap();
    let expected: Vec<&str> = fixture["copied"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
    let mut shell = host_test_shell();
    let session = shell.docs.session.as_ref().map(|session| (session.plugin_id.clone(), session.instance_id));
    let effects: Vec<_> = expected.iter().map(|label| {
        let mut fragment = workspace_clipboard_fragment(label);
        fragment.dsl_text = (*label).into();
        Effect::ClipboardWrite { fragment }
    }).collect();
    let original = effects.as_ptr();
    shell.settle.held_host_effects.push_back(semio_renderer_wgpu_shell_surfaces::DeferredHostEffects { operation: None, command_receipt: None, backbone_binding: None, backbone_retry: None, session, action_owner: None, dialog_origin: None, controller_id: "puzzle.2d".into(), effects: effects.into_iter(), cause: None });
    assert!(!WindowActionsCtx::of(&mut shell).poll_deferred_document_effects());
    assert!(shell.docs.workspace_clipboard.is_none());
    let mut caller = semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    let mut input = InputState::<ActionDescriptor>::default();
    let mut writes = Vec::new();
    for (index, label) in expected.iter().enumerate() {
        let admitted = caller.turn_funded(64, |cx| {
            let epoch = cx.original_source_epoch().unwrap();
            if !input.bind_original_clipboard_dispatch(cx, epoch)? { return Ok(false); }
            shell.docs.native_clipboard.bind(input.original_clipboard_source.unwrap(), cx)
        }).unwrap();
        assert!(admitted);
        assert!(WindowActionsCtx::of(&mut shell).poll_deferred_document_effects());
        assert_eq!(shell.docs.workspace_clipboard.as_ref().unwrap().dsl_text, *label);
        if index == 0 {
            assert_eq!(shell.settle.held_host_continuation.as_ref().unwrap().effects.as_slice().as_ptr(), original.wrapping_add(1));
            assert!(!WindowActionsCtx::of(&mut shell).poll_deferred_document_effects());
        }
        let mut complete = false;
        for _ in 0..64 {
            let pending = caller.turn_funded(64, |cx| {
                let docs = &mut shell.docs;
                docs.native_clipboard.advance(docs.workspace_clipboard.as_ref().map(|fragment| fragment.dsl_text.as_str()), input.original_clipboard_source, true, cx, |text| writes.push(text))
            }).unwrap();
            if !pending { complete = true; break; }
        }
        assert!(complete);
    }
    assert_eq!(writes, expected);
    assert!(shell.settle.held_host_continuation.is_none());
    caller.finish();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn held_clipboard_write_from_a_replaced_session_is_discarded() {
    let mut shell = host_test_shell();
    let session = shell.docs.session.as_ref().map(|session| (session.plugin_id.clone(), session.instance_id));
    shell.settle.held_host_effects.push_back(semio_renderer_wgpu_shell_surfaces::DeferredHostEffects {
        command_receipt: None,
        backbone_binding: None,
        backbone_retry: None,
        operation: None, session, action_owner: None, dialog_origin: None,
        controller_id: "puzzle.2d".into(), effects: vec![Effect::ClipboardWrite { fragment: workspace_clipboard_fragment("stale") }].into_iter(), cause: None,
    });
    shell.docs.session.as_mut().unwrap().instance_id += 1;
    assert!(WindowActionsCtx::of(&mut shell).poll_deferred_document_effects());
    assert!(shell.docs.workspace_clipboard.is_none());
    assert!(shell.settle.held_host_effects.is_empty());
}

#[test]
fn workspace_clipboard_keeps_the_latest_effect_and_preserves_paste_placement() {
    use semio_framework_value::ToValue;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🛠️ShellHelpers/🧪️tests/🧫️fixtures/📋️clipboard-order.json")).unwrap();
    let mut shell = host_test_shell();
    let effects = fixture["copied"].as_array().unwrap().iter().map(|label| Effect::ClipboardWrite { fragment: workspace_clipboard_fragment(label.as_str().unwrap()) }).collect();
    WindowActionsCtx::of(&mut shell).queue_host_effects("puzzle.2d", effects);
    let placement = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::from_json_str(&fixture["placement"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let mut paste = semio_framework::manifest::CommandInvocation {
        address: semio_framework::manifest::CommandAddress { owner: CommandOwnerAddress::App { plugin_id: "puzzle.2d".into(), app_id: "editor".into() }, command_id: "paste".into() },
        arguments: placement.as_object().unwrap().iter().cloned().collect(),
    };
    shell.docs.bind_workspace_paste(&mut paste).unwrap();
    let args = &paste.arguments;
    let latest = workspace_clipboard_fragment(fixture["pasted"][1].as_str().unwrap()).to_value();
    assert_eq!(args.get("fragment"), Some(&latest));
    for (key, value) in placement.as_object().unwrap() {
        assert_eq!(args.get(key), Some(value));
    }
    let supplied = workspace_clipboard_fragment("explicit fragment").to_value();
    paste.arguments.insert("fragment".into(), supplied.clone());
    shell.docs.bind_workspace_paste(&mut paste).unwrap();
    assert_eq!(paste.arguments.get("fragment"), Some(&supplied));
}

#[test]
fn workspace_paste_routes_platform_text_and_preserves_exact_command_arguments() {
    use semio_framework_value::{DslValue, ToValue};
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../../🛠️ShellHelpers/🧪️tests/🧫️fixtures/📋️clipboard-text-routing.json")).unwrap();
    let mut shell = host_test_shell();
    for row in rows {
        let retained_text = row["retained"].as_str().unwrap();
        let system_text = row["system"].as_str().unwrap();
        let mut retained = workspace_clipboard_fragment("rich");
        retained.dsl_text = retained_text.into();
        retained.pack_bytes = Some(vec![0, 128, 255]);
        let retained_value = retained.to_value();
        shell.docs.workspace_clipboard = Some(retained);
        let mut paste = semio_framework::manifest::CommandInvocation {
            address: semio_framework::manifest::CommandAddress {
                owner: CommandOwnerAddress::App { plugin_id: "puzzle.2d".into(), app_id: "editor".into() },
                command_id: "paste".into(),
            },
            arguments: [
                ("windowId".into(), DslValue::String("blueprint-2".into())),
                ("anchor".into(), DslValue::String("top-left".into())),
                ("systemText".into(), DslValue::String(system_text.into())),
            ].into(),
        };
        let address = paste.address.clone();
        shell.docs.bind_workspace_paste(&mut paste).unwrap();
        assert_eq!(paste.address, address);
        assert_eq!(paste.arguments.get("anchor").and_then(DslValue::as_str), Some("top-left"));
        assert_eq!(paste.arguments.get("windowId").and_then(DslValue::as_str), Some("blueprint-2"));
        assert!(!paste.arguments.contains_key("systemText"));
        let fragment = &paste.arguments["fragment"];
        if row["keep"].as_bool().unwrap() {
            assert_eq!(fragment, &retained_value);
        } else {
            assert_eq!(fragment.get("schema").and_then(DslValue::as_str), Some("text.plain"));
            assert_eq!(fragment.get("dslText").and_then(DslValue::as_str), Some(system_text));
            assert!(fragment.get("packBytes").is_none());
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn workspace_paste_reuses_the_original_request_and_refuses_a_replaced_window() {
    use semio_framework_value::DslValue;
    use semio_renderer_wgpu_shell_docs::WorkspacePasteRequest;
    use semio_renderer_wgpu_ui_engine::retained_document_consumer::UiSurfaceToken;
    use semio_ui_wgpu_input::ClipboardIntentRecipient;

    let invocation = semio_framework::manifest::CommandInvocation {
        address: semio_framework::manifest::CommandAddress {
            owner: CommandOwnerAddress::App { plugin_id: "puzzle.2d".into(), app_id: "editor".into() },
            command_id: "paste".into(),
        },
        arguments: [
            ("windowId".into(), DslValue::String("blueprint-2".into())),
            ("anchor".into(), DslValue::String("top-left".into())),
        ].into(),
    };
    let address = invocation.address.clone();
    let surface = UiSurfaceToken::new(0, 3);
    let mut request = WorkspacePasteRequest::capture(invocation, ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), 12, surface).unwrap();
    assert!(request.accepts_target(12, Some(surface)));
    assert!(!request.accepts_target(13, Some(surface)));
    assert!(!request.accepts_target(12, Some(UiSurfaceToken::new(0, 4))));
    assert!(!request.accepts_target(12, None));
    let mut input = InputState::<ActionDescriptor>::default();
    let mut caller = semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    caller.turn_funded(64, |cx| {
        let epoch = cx.original_source_epoch().unwrap();
        assert!(input.bind_original_clipboard_dispatch(cx, epoch).unwrap());
    });
    assert!(!caller.turn_funded(64, |cx| request.advance(&mut input, cx)).unwrap());
    let intent = input.original_clipboard_intents.iter_mut().find_map(Option::take).unwrap();
    let ClipboardIntentRecipient::Workspace(token) = intent.recipient else { panic!("workspace receipt") };
    let text = String::from("✏️ system text");
    let text_pointer = text.as_ptr();
    input.record_workspace_clipboard_result(token, Ok(Some(text))).unwrap();
    for _ in 0..8 {
        if caller.turn_funded(64, |cx| request.advance(&mut input, cx)).unwrap() { break; }
    }
    assert!(request.ready());
    assert!(request.start());
    assert!(!request.start());
    let shell = host_test_shell();
    {
        let (wire, view) = request.prepare_wire(&shell.docs).unwrap();
        assert_eq!(view, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
        assert!(wire.contains("blueprint-2"));
    }
    let resumed = request.invocation();
    assert_eq!(resumed.address, address);
    assert_eq!(resumed.arguments.get("windowId").and_then(DslValue::as_str), Some("blueprint-2"));
    assert_eq!(resumed.arguments.get("anchor").and_then(DslValue::as_str), Some("top-left"));
    let text = resumed.arguments["fragment"].get("dslText").and_then(DslValue::as_str).unwrap();
    assert_eq!(text, "✏️ system text");
    assert_eq!(text.as_ptr(), text_pointer);
    let mut retired = false;
    for _ in 0..512 {
        if caller.turn_funded(64, |cx| request.close(&mut input, cx)).unwrap() {
            retired = true;
            break;
        }
    }
    assert!(retired);
    caller.finish();
}

thread_local! {
    static CLIPBOARD_INVOCATIONS: std::cell::RefCell<Vec<serde_json::Value>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn clipboard_fixture_command(instance: u32, payload: &str, view: &ViewModel) -> Result<semio_framework::kernel::InvocationResult, String> {
    let mut invocation: serde_json::Value = serde_json::from_str(payload).map_err(|error| error.to_string())?;
    let mut response = accept_find_fixture_action(instance, payload, view)?;
    response.ui_scope = semio_framework::kernel::UiDirtyScope::None;
    if invocation["address"]["commandId"] == "copy" {
        response.requested_effects.push(Effect::ClipboardWrite { fragment: workspace_clipboard_fragment("copied from shortcut") });
    }
    invocation["windowProjection"] = serde_json::json!({ "windowId": view.window_id, "kind": view.active_window_kind_id, "utility": view.active_utility_id });
    CLIPBOARD_INVOCATIONS.with(|log| log.borrow_mut().push(invocation));
    Ok(response)
}

#[test]
fn workspace_clipboard_keeps_copy_through_the_next_paste_shortcut() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🛠️ShellHelpers/🧪️tests/🧫️fixtures/📋️clipboard-order.json")).unwrap();
    let projection = &fixture["windowProjection"];
    CLIPBOARD_INVOCATIONS.with(|log| log.borrow_mut().clear());
    let mut shell = host_test_shell();
    shell.plugins.app_catalogue_instance = shell.docs.session.as_ref().map(|session| session.instance_id);
    let app = &mut shell.docs.session.as_mut().unwrap().app;
    app.commands = semio_framework::clipboard_command_definitions();
    app.keybindings = app.commands.iter().flat_map(|command| command.keybindings.iter().map(|binding| {
        semio_framework::manifest::Keybinding {
            keys: binding.chord.clone(),
            action: ActionDescriptor { controller_id: app.controller_id.clone(), action: command.id.clone(), args: None },
        }
    })).collect();
    shell.plugins.plugins.iter_mut().find(|program| program.plugin_id == "space").unwrap().install_fixture_command(clipboard_fixture_command);
    shell.dock.dock.root = semio_renderer_wgpu_dock::DockNode::Stack { windows: vec![DockStackTab::new("main")], active: "main".into() };
    shell.dock.dock.active_window_id = Some("main".into());
    shell.windows.active_window_id = Some("main".into());
    SessionCtx::of(&mut shell).sync_dock_tabs();
    let view = &mut shell.docs.session.as_mut().unwrap().view_state;
    view.window_id = Some(projection["target"].as_str().unwrap().into());
    view.active_window_kind_id = Some(projection["previousKind"].as_str().unwrap().into());
    view.active_utility_id = Some(projection["previousUtility"].as_str().unwrap().into());
    let mut input = InputState::<ActionDescriptor>::default();
    for chord in ["mod+c", "mod+v"] {
        let (action, modifiers) = chord_event(chord);
        semio_framework_async::block_on(PointerCtx::of(&mut shell).handle_keyboard_async(action, &modifiers, &mut input)).unwrap();
    }
    CLIPBOARD_INVOCATIONS.with(|log| {
        let invocations = log.borrow();
        assert_eq!(invocations.len(), 2, "{invocations:?}");
        assert_eq!(invocations[0]["address"]["commandId"], "copy");
        assert_eq!(invocations[1]["address"]["commandId"], "paste");
        assert_eq!(invocations[1]["arguments"]["windowId"], projection["target"]);
        assert_eq!(invocations[1]["arguments"]["fragment"]["label"], "copied from shortcut");
        for invocation in invocations.iter() {
            assert_eq!(invocation["windowProjection"]["windowId"], projection["target"]);
            assert_eq!(invocation["windowProjection"]["kind"], projection["expectedKind"]);
            assert_eq!(invocation["windowProjection"]["utility"], projection["expectedUtility"]);
        }
    });
    shell.docs.retire_documents_outside(&[], true, &mut shell.chrome).unwrap();
    shell.docs.retire_documents_outside(&[], false, &mut shell.chrome).unwrap();
    let auxiliary = std::mem::take(&mut shell.docs.window_actions_documents)
        .into_values()
        .chain(std::mem::take(&mut shell.docs.window_search_documents).into_values())
        .chain(std::mem::take(&mut shell.docs.window_measures_documents).into_values());
    for document in auxiliary {
        shell.docs.retire_one_surface_document(Some(document)).unwrap();
    }
    shell.docs.drain_retained_document_arenas();
}

//#region ⌨️ChordTable

/// ⌨️ Parses one chord of the shared table into the key event this target would receive.
fn chord_event(chord: &str) -> (semio_ui_wgpu_input::KeyAction, PointerModifiers) {
    let mut modifiers = PointerModifiers::default();
    let mut key = "";
    for token in chord.split('+') {
        match token {
            "mod" | "meta" | "cmd" => modifiers.meta = true,
            "ctrl" => modifiers.ctrl = true,
            "shift" => modifiers.shift = true,
            "alt" | "option" => modifiers.alt = true,
            other => key = other,
        }
    }
    let action = match key {
        "enter" => semio_ui_wgpu_input::KeyAction::Enter,
        "backspace" => semio_ui_wgpu_input::KeyAction::Backspace,
        "escape" => semio_ui_wgpu_input::KeyAction::Escape,
        "tab" => semio_ui_wgpu_input::KeyAction::Tab,
        "up" | "arrowup" => semio_ui_wgpu_input::KeyAction::ArrowUp,
        "down" | "arrowdown" => semio_ui_wgpu_input::KeyAction::ArrowDown,
        "left" | "arrowleft" => semio_ui_wgpu_input::KeyAction::ArrowLeft,
        "right" | "arrowright" => semio_ui_wgpu_input::KeyAction::ArrowRight,
        other => semio_ui_wgpu_input::KeyAction::Char(other.to_string()),
    };
    (action, modifiers)
}

/// ⚖️ LAW: the wgpu table is React's executable chrome-control subset. OS commands are excluded:
/// their platform-scoped `CommandDefinition.keybindings` are matched by the command route itself.
#[test]
fn the_shortcut_table_transcribes_every_react_shell_keybinding_row() {
    let expected: Vec<(&str, &str)> = vec![
        ("ui.search.toggle", "mod+p"),
        ("ui.find.toggle", "mod+f"),
        ("ui.shortcuts.open", "shift+?"),
        ("ui.nav.back", "mod+["),
        ("ui.nav.forward", "mod+]"),
        ("ui.nav.up", "mod+up"),
        ("ui.shell.panelAnchor.topLeft", "ctrl+b,meta+b"),
        ("ui.shell.panelAnchor.topMiddle", "ctrl+m,meta+m"),
        ("ui.shell.panelAnchor.topRight", "ctrl+shift+b,meta+shift+b"),
        ("ui.shell.panelAnchor.rightMiddle", "ctrl+shift+m,meta+shift+m"),
        ("ui.shell.panelAnchor.bottomRight", "ctrl+alt+shift+b,meta+alt+shift+b"),
        ("ui.shell.panelAnchor.bottomMiddle", "ctrl+alt+m,meta+alt+m"),
        ("ui.shell.panelAnchor.bottomLeft", "ctrl+alt+b,meta+alt+b"),
        ("ui.shell.panelAnchor.leftMiddle", "ctrl+alt+shift+m,meta+alt+shift+m"),
        ("ui.window.close", "mod+shift+w"),
        ("ui.window.focus", "mod+shift+enter"),
        ("ui.window.newWindow", "mod+shift+n"),
        ("ui.shell.mode.next", "mod+alt+arrowright"),
        ("ui.shell.mode.previous", "mod+alt+arrowleft"),
        ("playground.navbar.roles.editor", "mod+alt+e"),
        ("playground.navbar.roles.viewer", "mod+alt+v"),
        ("ui.timeTravel.accept", "alt+enter"),
        ("ui.timeTravel.discard", "alt+backspace"),
        ("ui.timeTravel.exit", "alt+shift+backspace"),
    ];
    assert_eq!(SHELL_SHORTCUT_ROWS.to_vec(), expected, "every executable chrome accelerator row");
    assert!(!SHELL_SHORTCUT_ROWS.iter().any(|(id, _)| *id == "os.toggleFullscreen"));
}

/// ⚖️ LAW: every row resolves to a verb, every chord of every row resolves to that same verb, and every
/// chord is reserved against app-declared keybindings. No row may be listed without being dispatchable.
#[test]
fn every_row_dispatches_its_verb_and_outranks_app_keybindings() {
    let mut chords = 0;
    for (control_id, keys) in SHELL_SHORTCUT_ROWS {
        let expected = shell_shortcut_for_control_id(control_id).unwrap_or_else(|| panic!("{control_id} names no shell verb"));
        for chord in keys.split(',') {
            let (action, modifiers) = chord_event(chord);
            assert_eq!(shell_shortcut_for(&action, &modifiers), Some(expected), "{control_id} / {chord}");
            assert!(is_reserved_shell_chord(&action, &modifiers), "{control_id} / {chord}: a shell chord is never an app's to shadow");
            chords += 1;
        }
    }
    assert_eq!(chords, 31, "23 rows, eight of which spell both the ctrl and the meta accelerator");
}

/// ⚖️ LAW: the two verbs with hand-written chord helpers (the surface-role and mode-cycle axes, kept as
/// named helpers because the chrome-parity fixture asserts them directly) agree with the table.
#[test]
fn the_role_and_mode_helpers_agree_with_the_table() {
    for (chord, expected) in [
        ("mod+alt+e", ShellShortcut::SurfaceRole(semio_framework::AppRole::Editor)),
        ("mod+alt+v", ShellShortcut::SurfaceRole(semio_framework::AppRole::Viewer)),
        ("mod+alt+arrowright", ShellShortcut::ModeStep(1)),
        ("mod+alt+arrowleft", ShellShortcut::ModeStep(-1)),
    ] {
        let (action, modifiers) = chord_event(chord);
        assert_eq!(shell_shortcut_for(&action, &modifiers), Some(expected), "{chord}");
    }
}

/// 🧷️ A mode chord follows the focused hosted app and preserves its selected tool.
#[test]
fn mode_chord_switches_only_the_focused_program() {
    let mut shell = split_pane_shell();
    let mut hosted = shell.docs.session.clone().unwrap();
    hosted.plugin_id = "hosted-editor".into();
    hosted.app.id = "hosted-editor".into();
    hosted.app.default_mode_id = "edit".into();
    let mut edit = hosted.app.modes.iter().next().unwrap().clone();
    edit.id = "edit".into();
    let mut inspect = edit.clone();
    inspect.id = "inspect".into();
    hosted.app.modes = semio_framework::Modes::new(edit, vec![inspect]);
    hosted.view_state.active_tool_id = Some("paintBrush".into());
    hosted.view_state.window_instances = vec![semio_framework::ViewWindowInstance { id: "hosted::pane".into(), window_kind_id: "main".into() }];
    shell.docs.replace_spawned_session(Some(hosted));
    shell.plugins.space_mode = true;
    shell.windows.active_window_id = Some("hosted::pane".into());
    let prior = shell.docs.session.as_ref().unwrap().view_state.active_mode_id.clone();
    let (key, modifiers) = chord_event("mod+alt+arrowright");
    let shortcut = shell_shortcut_for(&key, &modifiers).unwrap();
    let result = semio_framework_async::block_on(PointerCtx::of(&mut shell).apply_async_shell_shortcut(shortcut));
    assert_eq!(result.unwrap_err(), "session program missing");
    let hosted = shell.docs.spawned_session.as_ref().unwrap();
    assert_eq!(hosted.view_state.active_mode_id.as_deref(), Some("inspect"));
    assert_eq!(hosted.view_state.active_tool_id.as_deref(), Some("paintBrush"));
    assert_eq!(shell.docs.session.as_ref().unwrap().view_state.active_mode_id, prior);
}

/// 📬️ Explicit commands and retained actions resolve the same mounted dock owner.
#[test]
fn commands_and_actions_share_the_live_window_owner() {
    let mut shell = split_pane_shell();
    let primary = shell.docs.session.as_ref().unwrap();
    let controller = primary.app.controller_id.clone();
    let address = CommandOwnerAddress::Plugin { plugin_id: primary.plugin_id.clone() };
    let mut guest = primary.clone();
    guest.instance_id += 1;
    guest.app.id = "guest-app".into();
    guest.view_state.window_id = Some("guest::pane".into());
    guest.view_state.window_instances = vec![semio_framework::ViewWindowInstance { id: "guest::pane".into(), window_kind_id: "main".into() }];
    let guest_id = guest.instance_id;
    shell.docs.replace_spawned_session(Some(guest));
    shell.plugins.space_mode = true;
    for (window, expected) in [("pane-top", Some(1)), ("guest::pane", Some(guest_id)), ("closed", None)] {
        let command = shell.dock.command_window_session(&shell.docs, &shell.plugins, &address, window).map(|session| session.instance_id);
        let action = shell.dock.mounted_window_action_owner(&shell.docs, &shell.plugins, window, &controller).map(|(_, instance)| instance);
        assert_eq!(command, expected, "{window} command");
        assert_eq!(action, expected, "{window} action");
    }
    assert_eq!(shell.dock.focused_command_session(&shell.docs, &shell.plugins, &address, None).map(|session| session.instance_id), Some(1));
    assert_eq!(shell.dock.focused_command_session(&shell.docs, &shell.plugins, &address, Some("guest::pane")).map(|session| session.instance_id), Some(guest_id));
    assert!(shell.dock.focused_command_session(&shell.docs, &shell.plugins, &address, Some("closed")).is_none());
    let guest_address = CommandOwnerAddress::App { plugin_id: "pane".into(), app_id: "guest-app".into() };
    assert_eq!(shell.dock.focused_command_session(&shell.docs, &shell.plugins, &guest_address, Some("pane-top")).map(|session| session.instance_id), Some(guest_id));
    assert!(shell.dock.focused_command_session(&shell.docs, &shell.plugins, &guest_address, Some("closed")).is_none());
    shell.docs.spawned_session.as_mut().unwrap().view_state.window_instances[0].id = "pane-top".into();
    assert!(shell.dock.command_window_session(&shell.docs, &shell.plugins, &address, "pane-top").is_none());
    assert!(shell.dock.mounted_window_action_owner(&shell.docs, &shell.plugins, "pane-top", &controller).is_none());
    shell.docs.spawned_session.as_mut().unwrap().view_state.window_instances.clear();
    assert!(shell.dock.command_window_session(&shell.docs, &shell.plugins, &address, "spawned").is_none());
}

struct OwnedToolHook;

impl semio_framework::PluginShellHooks for OwnedToolHook {
    fn handle_key(&self, _: &semio_framework::ShellKeyEvent) -> semio_framework::ShellKeyOutcome {
        semio_framework::ShellKeyOutcome::verb(semio_framework::SET_ACTIVE_TOOL_ACTION_ID, [("toolId".into(), "paintBrush".into())])
    }

    fn handle_touch(&self, _: &semio_framework::ShellTouchEvent) -> semio_framework::ShellKeyOutcome {
        semio_framework::ShellKeyOutcome::verb(semio_framework::SET_ACTIVE_TOOL_ACTION_ID, [("toolId".into(), "paintBrush".into())])
    }
}

/// 🪪️ A plugin hook changes the focused program even when another instance shares its controller.
#[test]
fn keyboard_focus_and_touch_origin_keep_their_program_owner() {
    for touch in [false, true] {
        let mut shell = split_pane_shell();
        let primary = shell.docs.session.as_mut().unwrap();
        primary.app.tools = vec![semio_framework::ToolDefinition { id: "paintBrush".into(), label: LocalizedLabel::data("Brush"), icon_id: "pencil".into(), keys: None, run: None }];
        primary.view_state.active_tool_id = None;
        let mut guest = primary.clone();
        guest.instance_id += 1;
        guest.view_state.window_instances = vec![semio_framework::ViewWindowInstance { id: "guest::pane".into(), window_kind_id: "main".into() }];
        let plugin_id = guest.plugin_id.clone();
        shell.docs.replace_spawned_session(Some(guest));
        shell.plugins.space_mode = true;
        shell.windows.active_window_id = Some(if touch { "main" } else { "guest::pane" }.into());
        shell.dock.shell_hooks.registry.install(plugin_id, std::sync::Arc::new(OwnedToolHook));
        let mut input = InputState::<ActionDescriptor>::default();
        let result = if touch {
            semio_framework_async::block_on(PointerCtx::of(&mut shell).handle_touch_gesture("guest::pane", semio_framework::ShellTouchGesture::Tap, 0.0, 0.0))
        } else {
            let (key, modifiers) = chord_event("q");
            semio_framework_async::block_on(PointerCtx::of(&mut shell).handle_keyboard_async(key, &modifiers, &mut input))
        };
        assert!(result.is_ok() || result.as_ref().err().map(String::as_str) == Some("action program missing"), "{result:?}");
        assert_eq!(shell.docs.session.as_ref().unwrap().view_state.active_tool_id, None, "touch={touch}");
        assert_eq!(shell.docs.spawned_session.as_ref().unwrap().view_state.active_tool_id.as_deref(), Some("paintBrush"), "touch={touch}");
    }
}

/// ⚖️ LAW: undo/redo are the framework's UNIVERSAL chords, never reserved ones — React dispatches them
/// after the app-keybinding loop precisely so an app that declares `mod+z` itself keeps it.
#[test]
fn the_edit_chords_are_shadowable_and_carry_the_react_redo_alias() {
    for (chord, expected) in [("mod+z", ShellEditVerb::Undo), ("mod+shift+z", ShellEditVerb::Redo), ("mod+y", ShellEditVerb::Redo)] {
        let (action, modifiers) = chord_event(chord);
        assert_eq!(shell_edit_verb_for(&action, &modifiers), Some(expected), "{chord}");
        assert!(!is_reserved_shell_chord(&action, &modifiers), "{chord}: an app keybinding may shadow the universal edit chords");
        assert_eq!(shell_shortcut_for(&action, &modifiers), None, "{chord} is not a shell-chrome row");
    }
    let (action, modifiers) = chord_event("mod+alt+z");
    assert_eq!(shell_edit_verb_for(&action, &modifiers), None, "mod+alt+z is nobody's undo — React's branch refuses the alt axis");
    assert_eq!(ShellEditVerb::Undo.action_id(), "undo");
    assert_eq!(ShellEditVerb::Redo.action_id(), "redo");
}

/// ⚖️ LAW: a chord only fires when the user is NOT typing, and a bare key is never a shell chord.
#[test]
fn a_focused_content_field_swallows_every_shell_chord() {
    let mut shell = ShellState::new(Vec::new(), String::new(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let mut input = InputState::<ActionDescriptor>::default();
    input.focused_id = Some("app.content.field".into());
    let (action, modifiers) = chord_event("meta+b");
    PointerCtx::of(&mut shell).handle_keyboard(action, &modifiers, &mut input);
    assert!(!shell.dock.anchor_open(PanelAnchor::TopLeft), "a chord never fires while a content field has focus");
    assert_eq!(shell_shortcut_for(&semio_ui_wgpu_input::KeyAction::Char("b".into()), &PointerModifiers::default()), None, "a bare `b` is ordinary text");
}

//#endregion ⌨️ChordTable

//#region 🧭️PanelAndWindowChords

/// ⚖️ LAW: all EIGHT panel anchors have a chord, and each toggles ITS OWN anchor. Before this wave only
/// two of the eight rows existed (`mod+b`/`mod+shift+b`) and they flipped a whole side's visibility flag
/// rather than an anchor, so no chord could ever reach the Display, Settings or Command anchors.
/// An anchor carrying no tab is a witnessed no-op rather than an empty panel over the canvas.
///
/// 🎛️ The bottom-middle Command anchor is React's own home for the command panel, and `ctrl+alt+m` is
/// React's own chord for it — neither existed on this renderer before this wave.
///
/// 🖥️ Bottom-left always carries the framework Display branch (React's `frameworkDisplayTabs` are
/// framework chrome, not an app contribution), so its chord always has something to open — even for
/// a fixture that declares no Display-group tab of its own.
///
/// 🧭️ An anchor NO source assigns a tab to stays shut: left-middle carries none in either renderer.
#[test]
fn each_panel_anchor_chord_toggles_its_own_anchor() {
    let mut shell = palette_shell();
    SessionCtx::of(&mut shell).sync_dock_tabs();
    let mut input = InputState::<ActionDescriptor>::default();
    let press = |shell: &mut ShellState, chord: &str, input: &mut InputState<ActionDescriptor>| {
        let (action, modifiers) = chord_event(chord);
        PointerCtx::of(shell).handle_keyboard(action, &modifiers, input);
    };

    press(&mut shell, "ctrl+b", &mut input);
    assert!(shell.dock.anchor_open(PanelAnchor::TopLeft), "ctrl+b opens the top-left (Workbench) anchor");
    press(&mut shell, "ctrl+b", &mut input);
    assert!(!shell.dock.anchor_open(PanelAnchor::TopLeft), "and the same chord folds it shut again");

    press(&mut shell, "meta+shift+b", &mut input);
    assert!(shell.dock.anchor_open(PanelAnchor::TopRight), "mod+shift+b opens the top-right anchor");
    assert!(!shell.dock.anchor_open(PanelAnchor::TopLeft), "without disturbing another anchor");

    press(&mut shell, "ctrl+alt+m", &mut input);
    assert!(shell.dock.anchor_open(PanelAnchor::BottomMiddle), "ctrl+alt+m opens the bottom-middle Command anchor");
    assert_eq!(shell.dock.anchor_state(PanelAnchor::BottomMiddle).path.first().map(String::as_str), Some("framework.category.command"));

    press(&mut shell, "ctrl+alt+b", &mut input);
    assert!(shell.dock.anchor_open(PanelAnchor::BottomLeft), "ctrl+alt+b opens the bottom-left Display anchor");
    assert_eq!(shell.dock.anchor_state(PanelAnchor::BottomLeft).path.first().map(String::as_str), Some("framework.category.display"));

    let before = shell.dock.open_anchors();
    press(&mut shell, "ctrl+alt+shift+m", &mut input);
    assert_eq!(shell.dock.open_anchors(), before, "a chord for an empty anchor opens nothing");
}

/// ⚖️ LAW: the palette/find toggles still own their chords through the table, including the second press
/// that closes them (the regression `🔬️wgpu-shell-input` pins for `mod+p` — re-asserted here for `mod+f`).
#[test]
fn the_overlay_chords_toggle_through_the_same_table() {
    let mut shell = ShellState::new(Vec::new(), String::new(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let mut input = InputState::<ActionDescriptor>::default();
    let (action, modifiers) = chord_event("mod+f");
    PointerCtx::of(&mut shell).handle_keyboard(action.clone(), &modifiers, &mut input);
    assert_eq!(shell.input.overlay_state, OverlayState::Find);
    assert_eq!(input.focused_id.as_deref(), Some("ui.find.input"));
    PointerCtx::of(&mut shell).handle_keyboard(action, &modifiers, &mut input);
    assert_eq!(shell.input.overlay_state, OverlayState::None, "the same chord closes it");
    assert_eq!(input.focused_id, None);
}

#[test]
fn dismissing_and_reopening_a_palette_preserves_its_query() {
    let mut shell = ShellState::new(Vec::new(), String::new(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let mut input = InputState::<ActionDescriptor>::default();
    let (action, modifiers) = chord_event("mod+p");
    PointerCtx::of(&mut shell).handle_keyboard(action.clone(), &modifiers, &mut input);
    shell.commands.set_palette_query(ShellPaletteKind::Search, "Rück".into(), &mut input, &mut shell.input);
    PointerCtx::of(&mut shell).handle_keyboard(action.clone(), &modifiers, &mut input);
    assert_eq!(shell.commands.search_query, "Rück", "dismissal preserves the editable query");
    PointerCtx::of(&mut shell).handle_keyboard(action, &modifiers, &mut input);
    assert_eq!(shell.commands.search_query, "Rück", "reopening seeds the preserved query");
    assert_eq!(input.focused_id.as_deref(), Some("ui.search.input"));
}

fn two_window_shell() -> ShellState {
    let mut shell = ShellState::new(Vec::new(), String::new(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let app = test_app(Vec::new(), Vec::new());
    shell.dock.dock.root = semio_renderer_wgpu_dock::DockNode::Stack { windows: vec![DockStackTab::new("main"), DockStackTab::new("side")], active: "main".into() };
    shell.dock.dock.active_window_id = Some("main".into());
    shell.windows.active_window_id = Some("main".into());
    shell.docs.session = Some(ActiveSession { plugin_id: "test".into(), instance_id: 1, app, view_state: ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) });
    shell
}

/// ⚖️ LAW: the three window chords React binds — close, focus (maximize) and open-in-new-window — do on
/// wgpu exactly what the window's own chrome controls do. None of the three existed here before.
#[test]
fn the_window_chords_close_maximize_and_open_a_new_instance() {
    let mut input = InputState::<ActionDescriptor>::default();
    let press = |shell: &mut ShellState, chord: &str, input: &mut InputState<ActionDescriptor>| {
        let (action, modifiers) = chord_event(chord);
        PointerCtx::of(shell).handle_keyboard(action, &modifiers, input);
    };

    let mut shell = two_window_shell();
    press(&mut shell, "mod+shift+enter", &mut input);
    assert_eq!(shell.dock.dock.maximized_stack, Some(Vec::new()), "mod+shift+enter maximizes the active window's stack (the root stack, path `[]`)");
    press(&mut shell, "mod+shift+enter", &mut input);
    assert_eq!(shell.dock.dock.maximized_stack, None, "and the same chord restores it");

    let mut shell = two_window_shell();
    press(&mut shell, "mod+shift+n", &mut input);
    let instances = shell.dock.dock.window_instances();
    assert!(instances.iter().any(|(id, kind)| id == "main-2" && kind == "main"), "a second INSTANCE of the same kind, not a tab of an undeclared kind: {instances:?}");
    assert_eq!(shell.windows.active_window_id.as_deref(), Some("main-2"), "the new instance takes focus, exactly as React's SET_ACTIVE_WINDOW_ID does");

    let mut shell = two_window_shell();
    press(&mut shell, "mod+shift+w", &mut input);
    assert_eq!(shell.dock.dock.window_instances().into_iter().map(|(id, _)| id).collect::<Vec<_>>(), vec!["side".to_string()], "mod+shift+w closes the active window");
    let first_close = shell.settle.deferred_actions.last().expect("the shortcut journals its exact closed window");
    assert_eq!(first_close.action, "noteShellCommand");
    assert_eq!(first_close.args.as_ref().and_then(|args| args.get("commandId")).and_then(DslValue::as_str), Some("shell.windowClose"));
    assert_eq!(first_close.args.as_ref().and_then(|args| args.get("detail")).and_then(|detail| detail.get("windowId")).and_then(DslValue::as_str), Some("main"));
    press(&mut shell, "mod+shift+w", &mut input);
    assert!(shell.dock.dock.window_instances().is_empty(), "and keeps closing: React's `closeWindow` has no last-window guard, so an empty mode is reachable by chord too");
    assert_eq!(shell.settle.deferred_actions.len(), 2, "each successful shortcut close queues one journal note");
}

//#endregion 🧭️PanelAndWindowChords

//#region 🔎️FuzzyRanking

fn ranked(items: &[&'static str], query: &str) -> Vec<&'static str> {
    rank_fuzzy_items(items.to_vec(), query, &[(|item: &&str| Some(*item), 1.0)], FUZZY_SEARCH_THRESHOLD, FUZZY_SEARCH_LIMIT)
}

/// ⚖️ LAW: the Rust ranker answers the TypeScript branches — exact, prefix, substring, gapped
/// subsequence and a bounded typo — with the same shape of score, LOWER being better.
#[test]
fn the_ranker_answers_the_same_branches_as_the_typescript_twin() {
    let threshold = FUZZY_SEARCH_THRESHOLD;
    assert_eq!(fuzzy_token_score("set locale", "set locale", threshold), Some(0.0), "an exact match scores zero");
    let prefix = fuzzy_token_score("set", "set locale", threshold).expect("prefix matches");
    let substring = fuzzy_token_score("locale", "set locale", threshold).expect("substring matches");
    let subsequence = fuzzy_token_score("stlc", "set locale", threshold).expect("the gapped subsequence still matches");
    assert!(prefix < substring, "a prefix beats a substring: {prefix} vs {substring}");
    assert!(substring < subsequence, "a substring beats a gapped subsequence: {substring} vs {subsequence}");
    assert!(fuzzy_token_score("locl", "set locale", threshold).is_some(), "a one-edit typo inside the threshold still matches");
    assert_eq!(fuzzy_token_score("zzzz", "set locale", threshold), None, "an unrelated query matches nothing");
}

/// ⚖️ LAW: an empty query keeps declaration order (React's `items.slice(0, limit)`), a no-match query
/// returns NOTHING — the former hand-rolled scorer had no threshold and so returned the whole palette —
/// and ties break on declaration order.
#[test]
fn the_palette_ranking_bounds_and_orders_the_way_react_does() {
    let items = ["Set Locale", "Set Appearance", "Reset Dock Layout"];
    assert_eq!(ranked(&items, ""), items.to_vec(), "a cold palette is the declared list");
    assert_eq!(ranked(&items, "   "), items.to_vec(), "whitespace is an empty query");
    assert!(ranked(&items, "zzzz").is_empty(), "a query matching nothing shows nothing");
    assert_eq!(ranked(&items, "set").first().copied(), Some("Set Locale"), "prefix matches rank first, ties on declaration order");
    assert_eq!(ranked(&items, "stlc").first().copied(), Some("Set Locale"), "a gapped subsequence still finds its command");
    assert_eq!(ranked(&items, "reset dock").first().copied(), Some("Reset Dock Layout"), "every token must match, and both do here");
    let many: Vec<String> = (0..40).map(|index| format!("Command {index}")).collect();
    assert_eq!(rank_fuzzy_items(many, "command", &[(|item: &String| Some(item.as_str()), 2.0)], FUZZY_SEARCH_THRESHOLD, FUZZY_SEARCH_LIMIT).len(), FUZZY_SEARCH_LIMIT, "React's limit of 20 is this target's limit too");
}

#[test]
fn fuzzy_normalization_matches_the_neutral_nfkd_oracle() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🔎️ShellSearch/🧪️tests/🧫️fixtures/🔣️.json")).expect("neutral palette fixture");
    for row in fixture["normalization"]["cases"].as_array().expect("normalization cases") {
        let value = row["value"].as_str().expect("normalization value");
        let expected = row["expected"].as_str().expect("normalization expected");
        assert_eq!(normalize_fuzzy_text(value), expected, "{value:?}");
    }
    assert_eq!(normalize_fuzzy_text("Rückgängig"), normalize_fuzzy_text("Ru\u{308}ckga\u{308}ngig"));
}

#[test]
fn built_in_command_labels_match_the_neutral_react_locale_oracle() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🔎️ShellSearch/🧪️tests/🧫️fixtures/🔣️.json")).expect("neutral palette fixture");
    let mut shell = ShellState::new(Vec::new(), String::new(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    for row in fixture["producer"]["localizedCommands"].as_array().expect("localized command rows") {
        let command_id = row["id"].as_str().expect("localized command id");
        for locale in ["en", "de"] {
            shell.prefs.locale_id = locale.to_string();
            let actual = shell.docs.build_os_commands(&shell.chrome).into_iter().find(|command| command.id == command_id).expect("native registry contains the canonical React command").label.resolve(shell.prefs.active_terminology(), shell.prefs.active_locale()).to_string();
            assert_eq!(actual, row["labels"][locale].as_str().expect("localized command label"), "{command_id}:{locale}");
        }
    }
}

/// ⚖️ LAW: the weighted fields are React's — a hit in the label outranks the same hit in the group
/// heading, which is what makes typing a command's name beat typing its category.
#[test]
fn a_label_hit_outranks_the_same_hit_in_a_lower_weighted_field() {
    #[derive(Clone)]
    struct Row {
        label: &'static str,
        group: &'static str,
    }
    let rows = vec![Row { label: "Reset Dock Layout", group: "Layout" }, Row { label: "Set Appearance", group: "Appearance" }];
    let ranked = rank_fuzzy_items(rows, "appearance", &[(|row: &Row| Some(row.label), 2.0), (|row: &Row| Some(row.group), 0.5)], FUZZY_SEARCH_THRESHOLD, FUZZY_SEARCH_LIMIT);
    assert_eq!(ranked.first().map(|row| row.label), Some("Set Appearance"), "the label hit wins over the group hit");
}

//#endregion 🔎️FuzzyRanking

//#region 🎛️CommandPalette

fn select_arg(id: &str) -> ActionArgDef {
    ActionArgDef::select(id, LocalizedLabel::data("Choice"), vec![ActionArgOption { value: "one".into(), label: LocalizedLabel::data("One") }, ActionArgOption { value: "two".into(), label: LocalizedLabel::data("Two") }]).required()
}

fn palette_shell() -> ShellState {
    let commands = vec![
        CommandDefinition::new("app.fire", LocalizedLabel::data("Fire"), "app", "play", ActionKind::Shell),
        CommandDefinition::new("app.pick", LocalizedLabel::data("Pick"), "app", "play", ActionKind::Shell).with_args([select_arg("value")]),
        CommandDefinition::new("app.compose", LocalizedLabel::data("Compose"), "app", "play", ActionKind::Shell).with_args([select_arg("value"), ActionArgDef::text("note", LocalizedLabel::data("Note"))]),
        CommandDefinition::new("app.rename", LocalizedLabel::data("Rename"), "app", "play", ActionKind::Shell).with_args([ActionArgDef::text("name", LocalizedLabel::data("Name"))]),
    ];
    let mut shell = ShellState::new(Vec::new(), String::new(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    shell.docs.session = Some(ActiveSession { plugin_id: "test".into(), instance_id: 1, app: test_app(commands, Vec::new()), view_state: ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) });
    shell
}

fn accept_find_fixture_action(_instance_id: u32, _action_json: &str, _view_state: &ViewModel) -> Result<semio_framework::kernel::InvocationResult, String> {
    Ok(semio_framework::kernel::InvocationResult {
        output: DslValue::Null,
        mutations: Vec::new(),
        inverse_group: semio_framework::kernel::UndoGroup { invocation_id: semio_framework::kernel::InvocationId(String::new()), mutations: Vec::new(), inverse_mutations: Vec::new(), member_edits: Vec::new() },
        diagnostics: Vec::new(),
        requested_effects: Vec::new(),
        events: Vec::new(),
        ui_scope: semio_framework::kernel::UiDirtyScope::default(),
        history_patch: None,
    })
}

/// ⚖️ LAW: every in-palette command of every owner is REACHABLE. Arg-carrying App/Plugin/Mode-scope
/// commands used to be dropped on the (stale) premise that the plugin bridge had no `handle_command`
/// RPC — it has one on both backends, and `dispatch_command` has always driven it.
#[test]
fn the_palette_lists_and_executes_every_in_palette_command() {
    let shell = palette_shell();
    let items = shell.docs.command_search_items(shell.windows.active_window_id.as_deref(), &shell.chrome, &shell.plugins, &shell.prefs);
    let by_id = |id: &str| items.iter().find(|item| item.id == id).unwrap_or_else(|| panic!("{id} is missing from the palette: {:?}", items.iter().map(|item| item.id.as_str()).collect::<Vec<_>>()));

    let fire = by_id("command.app.test.test-app.app.fire");
    assert_eq!(fire.label, "Fire", "a zero-arg command carries its plain label");
    assert!(fire.action.as_deref().is_some_and(|action| action.starts_with("command:")), "and fires across the command boundary: {:?}", fire.action);

    for (id, label) in [("command.app.test.test-app.app.pick", "Pick…"), ("command.app.test.test-app.app.compose", "Compose…"), ("command.app.test.test-app.app.rename", "Rename…")] {
        let row = by_id(id);
        assert_eq!(row.label, label, "a command whose args cannot be expanded carries React's `…` suffix");
        assert!(row.action.as_deref().is_some_and(|action| action.starts_with("command-form:")), "and redirects to its staged form rather than firing a guess: {:?}", row.action);
    }
}

/// ⚖️ LAW: an arg-carrying os command is the same single staged row React publishes; only a
/// zero-arg os command routes to the local os funnel.
#[test]
fn os_arg_commands_are_single_staged_rows() {
    let shell = palette_shell();
    let items = shell.docs.command_search_items(shell.windows.active_window_id.as_deref(), &shell.chrome, &shell.plugins, &shell.prefs);
    let appearance: Vec<&SearchPaletteItem> = items.iter().filter(|item| item.id.starts_with("command.os.os.setAppearance")).collect();
    assert_eq!(appearance.len(), 1);
    assert_eq!(appearance[0].label, "Set Appearance…");
    assert_eq!(appearance[0].action.as_deref(), Some("command-form:os:os.setAppearance"));
    let fullscreen = items.iter().find(|item| item.id == "command.os.os.toggleFullscreen").expect("the fullscreen command is in the palette");
    assert!(fullscreen.description.is_some(), "React's palette row shows the command's resolved chords as its description");
    assert!(matches!(fullscreen.category, Some(CommandOwnerAddress::Os)));
}

/// ⚖️ LAW: picking an arg-carrying command opens the Commands surface expanded on that command — the
/// wgpu spelling of React's `SET_PANEL_VISIBLE` + `SET_PANEL_PATH` + `SET_COMMAND_EXPANDED` trio.
#[test]
fn picking_an_arg_carrying_command_opens_its_form() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut shell = palette_shell();
    SessionCtx::of(&mut shell).sync_dock_tabs();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🔎️ShellSearch/🧪️tests/🧫️fixtures/🔣️.json")).expect("neutral palette fixture");
    let staged = &fixture["producer"]["stagedCommand"];
    let surface = staged["categorySurfaceId"].as_str().expect("category surface id");
    let initial = SessionCtx::of(&mut shell).publish_shell_panel_document(surface).expect("initial Command category publication").expect("Command category owns a retained document");
    let before = initial.header().expect("published Command category header");
    shell.docs.panel_documents.insert(surface.to_string(), initial);
    shell.input.overlay_state = OverlayState::Search;
    shell.commands.search_query = "Set Theme".into();
    let index = SessionCtx::of(&mut shell).filtered_search_items().iter().position(|item| item.id == staged["id"].as_str().expect("staged command id")).expect("the query finds the command");
    let vacancy = shell.docs.closing_documents.first_vacant_index().expect("retirement vacancy");
    shell.docs.closing_documents.epochs[vacancy] = u64::MAX;
    let error = semio_framework_async::block_on(PointerCtx::of(&mut shell).activate_search_item(index)).expect_err("retirement refusal rejects the staged replacement");
    assert!(error.contains("retirement registry refused"));
    assert_eq!(shell.docs.panel_documents.get(surface).unwrap().header().unwrap(), before, "refusal keeps the exact readable category owner");
    assert_eq!(shell.commands.expanded_command_id, None, "refusal restores the exact prior expansion");
    assert_eq!(shell.input.overlay_state, OverlayState::Search, "refusal keeps the palette available for an exact retry");
    assert_eq!(shell.commands.search_query, "Set Theme");

    shell.docs.closing_documents.epochs[vacancy] = 0;
    semio_framework_async::block_on(PointerCtx::of(&mut shell).activate_search_item(index)).expect("activating a form redirect never faults");
    assert!(shell.dock.anchor_open(PanelAnchor::BottomMiddle), "the bottom-middle Command anchor — React's own home for the command panel");
    assert_eq!(shell.dock.anchor_state(PanelAnchor::BottomMiddle).path.first().map(String::as_str), Some("framework.category.command"));
    assert_eq!(shell.dock.anchor_state(PanelAnchor::BottomMiddle).path.last().map(String::as_str), Some(surface));
    assert_eq!(shell.commands.expanded_command_id.as_deref(), staged["expandedKey"].as_str());
    assert_eq!(shell.input.overlay_state, OverlayState::None, "and the palette closes behind it");

    let after = shell.docs.panel_documents.get(surface).expect("mounted Command category successor").header().expect("published Command category successor header");
    assert!(after.generation > before.generation && after.revision != before.revision, "activation atomically replaces the mounted category document");
    let read = shell.docs.panel_documents.get(surface).expect("mounted Command category successor").try_read().expect("Command category successor is readable");
    let keys = (0..read.len()).filter_map(|ordinal| read.node_at(ordinal).map(|record| record.key.as_str().to_string())).collect::<Vec<_>>();
    for field in ["formId", "executeId", "resetId"] {
        let id = staged[field].as_str().expect("retained staged form id");
        assert!(keys.iter().any(|key| key.ends_with(&format!("/{id}"))), "activation successor contains {id}: {keys:?}");
    }
    let unexpanded = staged["unexpandedRowId"].as_str().expect("unexpanded row id");
    assert!(!keys.iter().any(|key| key.ends_with(&format!("/{unexpanded}"))), "the expanded command is absent from the successor list: {keys:?}");
    assert!(shell.docs.closing_documents.terminal_is_empty(), "the exact replaced category owner retires after the retry");
    drop(read);
    semio_renderer_wgpu_fixtures::shell::retire_shell_documents(&mut shell);
}

fn publish_palette_chrome(shell: &mut ShellState, input: &mut InputState<ActionDescriptor>) {
    let mut turns = semio_renderer_wgpu_fixtures::shell::PointerFixtureTurns::default();
    publish_palette_chrome_in(&mut turns, shell, input);
    turns.finish();
}

fn publish_palette_chrome_in(turns: &mut semio_renderer_wgpu_fixtures::shell::PointerFixtureTurns, shell: &mut ShellState, input: &mut InputState<ActionDescriptor>) {
    let caller = turns.turn();
    while input.retire_hit_step() {}
    shell.chrome.screen_w = 1280.0;
    shell.chrome.screen_h = 720.0;
    let mut frame = ShellChromeFrameCursor::default();
    let mut draw = DrawList::default();
    let mut overlay = DrawList::default();
    let mut atlas = FontAtlas::builtin();
    let icons = IconAtlas::default();
    let theme = Theme::light();
    let mut world_resources = infinite_world::world::World3dBuildContext::new(infinite_world::world::WorldCursorWakeAuthority::new());
    for _ in 0..65_536 {
        if caller.turn_funded(1 << 20, |cx|PanelsViewCtx::of(shell).render_chrome_step(&mut frame, &mut draw, &mut overlay, &mut atlas, &icons, input, &theme, &mut world_resources, cx)).expect("original fixture caller turn") {
            PanelsViewCtx::of(shell).publish_retained_hit_registry(input);
            caller.retire_world(&mut world_resources);
            return;
        }
    }
    panic!("palette chrome walk did not reach publication");
}

/// ⚖️ LAW: the normal chrome walk publishes a real dialog textbox and row; the accessibility
/// value route filters that SAME plan, and Enter activates the existing command funnel before the
/// next publication retires the dialog.
#[test]
fn the_command_palette_publishes_filters_and_activates_through_normal_chrome() {
    let mut shell = palette_shell();
    SessionCtx::of(&mut shell).sync_dock_tabs();
    let mut input = InputState::<ActionDescriptor>::default();
    let (action, modifiers) = chord_event("mod+p");
    PointerCtx::of(&mut shell).handle_keyboard(action, &modifiers, &mut input);
    assert_eq!(input.focused_id.as_deref(), Some("ui.search.input"), "the authored React textbox owns focus immediately");
    assert!(shell.input.chrome_surface_census(&shell.chrome, &shell.dock).iter().any(|(id, level, _)| id == "ui.search.dialog" && *level == "dialog"), "the open command surface is a dialog in the chrome census");

    publish_palette_chrome(&mut shell, &mut input);
    let input_hit = input.hits().iter().find(|hit| hit.control_id.as_deref() == Some("ui.search.input") && hit.kind == HitKind::Input).expect("the normal walk published the palette textbox");
    assert!((input_hit.rect.w - 512.0).abs() < 0.01, "React's sm:max-w-lg width is the hit geometry too: {:?}", input_hit.rect);
    assert!(input.hits().iter().any(|hit| hit.control_id.as_deref().is_some_and(|id| id.starts_with("ui.search.item."))), "the normal walk publishes command rows, not empty glass");
    let input_node = PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(input.hits()).into_iter().find(|node| node.key == "ui.search.input").expect("palette textbox is projected to accessibility");
    assert_eq!(input_node.role, "combobox");
    assert!(input_node.editable);
    assert_eq!(input_node.controls.as_deref(), Some("ui.search.list"));
    assert_eq!(input_node.value_text.as_deref(), Some(""));
    assert!(input_node.focused, "shortcut focus and accessibility focus are the same input");
    let target =
        ui_render::AccessibilityTarget { window_id: semio_renderer_wgpu_ui_engine_dump::chrome_ledger::SHELL_CHROME_ACCESSIBILITY_WINDOW_ID.to_string(), window_generation: shell.chrome.presented_chrome_accessibility_generation, node_id: input_node.node_id, node_key: input_node.key };
    assert!(semio_framework_async::block_on(PointerCtx::of(&mut shell).handle_accessibility_event(&target, &ui_render::AccessibilityEvent::Value("Set Theme".into()), &mut input)).expect("palette accessibility value"));
    assert_eq!(shell.commands.search_query, "Set Theme");

    publish_palette_chrome(&mut shell, &mut input);
    let rows = PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(input.hits()).into_iter().filter(|node| node.role == "option").collect::<Vec<_>>();
    assert_eq!(rows.len(), 1, "the query is reflected by the published row set: {rows:?}");
    assert_eq!(rows[0].key, fixture_staged_palette_id());
    assert_eq!(rows[0].label.as_deref(), Some("Set Theme…"), "the deterministic result is the staged command");
    semio_framework_async::block_on(PointerCtx::of(&mut shell).handle_keyboard_async(semio_ui_wgpu_input::KeyAction::Enter, &PointerModifiers::default(), &mut input)).expect("palette activation");
    assert_eq!(shell.input.overlay_state, OverlayState::None);
    assert_eq!(input.focused_id, None, "closing the dialog retires textbox focus");
    assert!(shell.dock.anchor_open(PanelAnchor::BottomMiddle), "activation reaches the existing Command panel funnel");
    assert_eq!(shell.dock.anchor_state(PanelAnchor::BottomMiddle).path.last().map(String::as_str), Some("command.category.appearance"));
    assert_eq!(shell.commands.expanded_command_id.as_deref(), Some("os:os.setThemeId"));
    publish_palette_chrome(&mut shell, &mut input);
    assert!(!shell.input.chrome_surface_census(&shell.chrome, &shell.dock).iter().any(|(_, level, _)| *level == "dialog"), "the closed palette is absent from the next dialog census");
    assert!(!input.hits().iter().any(|hit| hit.control_id.as_deref().is_some_and(|id| id.starts_with("ui.search."))), "its published textbox and rows retire together");
}

/// ⚖️ LAW: Find uses the same published textbox/row plan as Search, and a physical row click
/// activates its existing selection funnel and retires the modal focus owner.
#[test]
fn find_publishes_filters_and_activates_with_a_physical_row_click() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut turns = semio_renderer_wgpu_fixtures::shell::PointerFixtureTurns::default();
    let mut shell = host_test_shell();
    shell.plugins.plugins.iter_mut().find(|program| program.plugin_id == "space").expect("host fixture guest program").install_fixture_action(accept_find_fixture_action);
    shell.dock.dock.root = semio_renderer_wgpu_dock::DockNode::Stack { windows: vec![DockStackTab::new("main")], active: "main".into() };
    shell.dock.dock.active_window_id = Some("main".into());
    shell.windows.active_window_id = Some("main".into());
    SessionCtx::of(&mut shell).sync_dock_tabs();
    let window_id = shell.dock.dock.window_instances().first().map(|(id, _)| id.clone()).expect("the app contributes one mounted window");
    let mut graph: semio_ui_scene_node_graph::NodeGraphScene = serde_json::from_value(serde_json::json!({
        "nodes": [],
        "edges": [],
        "viewport": { "x": 0.0, "y": 0.0, "zoom": 1.0 }
    }))
    .expect("NodeGraph find fixture decodes");
    graph.find_items.push(semio_ui_scene_node_graph::NodeGraphFindItem { id: "media.node".into(), label: "Media Node".into(), category: "Nodes".into() });
    let surface = semio_ui_scene_surface::encode(ui_contract::SurfaceKind::NodeGraph, &graph).expect("bounded NodeGraph find scene encodes");
    let records = vec![tree_pointer_record(1, "find-node-graph", ui_contract::Component::Surface(surface), &[], None)];
    let document = shell.windows.publish_surface_records(&window_id, records).expect("NodeGraph production ingress");
    turns.turn().own_surface(&window_id);
    shell.docs.window_ui.insert(window_id, document);
    let mut input = InputState::<ActionDescriptor>::default();
    let (action, modifiers) = chord_event("mod+f");
    PointerCtx::of(&mut shell).handle_keyboard(action, &modifiers, &mut input);
    publish_palette_chrome_in(&mut turns, &mut shell, &mut input);
    let input_node = PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(input.hits()).into_iter().find(|node| node.key == "ui.find.input").expect("Find textbox projects to accessibility");
    assert_eq!(input_node.role, "combobox");
    let target =
        ui_render::AccessibilityTarget { window_id: semio_renderer_wgpu_ui_engine_dump::chrome_ledger::SHELL_CHROME_ACCESSIBILITY_WINDOW_ID.to_string(), window_generation: shell.chrome.presented_chrome_accessibility_generation, node_id: input_node.node_id, node_key: input_node.key };
    assert!(semio_framework_async::block_on(PointerCtx::of(&mut shell).handle_accessibility_event(&target, &ui_render::AccessibilityEvent::Value("Media".into()), &mut input)).expect("Find accessibility value"));
    publish_palette_chrome_in(&mut turns, &mut shell, &mut input);
    let row = input.hits().iter().find(|hit| hit.control_id.as_deref() == Some("ui.find.item.0")).expect("filtered Find row publishes a physical hit").rect;
    let find_row = shell.commands.filtered_find_items().first().expect("the Find result remains live").clone();
    let row_key = find_row.id.clone();
    assert!(find_row.owner.is_some());
    assert!(semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_node_graph_find_is_live(&find_row.window_id, find_row.window_generation, &find_row.host_id, &find_row.surface_id, &find_row.node_id));
    assert_eq!(PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(input.hits()).into_iter().find(|node| node.key == row_key).and_then(|node| node.label), Some("Media Node".into()));
    let x = row.x + row.w * 0.5;
    let y = row.y + row.h * 0.5;
    semio_framework_async::block_on(ChromeViewCtx::of(&mut shell).handle_pointer_button(x, y, true, 0, &mut input, &Theme::light())).expect("Find physical row press");
    assert_eq!(shell.input.overlay_state, OverlayState::Find, "press only arms the click");
    semio_framework_async::block_on(ChromeViewCtx::of(&mut shell).handle_pointer_button(x, y, false, 0, &mut input, &Theme::light())).expect("Find physical row release");
    assert_eq!(shell.input.overlay_state, OverlayState::None);
    assert_eq!(input.focused_id, None);
    semio_renderer_wgpu_fixtures::shell::retire_shell_documents(&mut shell);
    turns.finish();
    assert!(!semio_renderer_wgpu_ui_engine::retained_ui_engine::retained_node_graph_find_is_live(&find_row.window_id, find_row.window_generation, &find_row.host_id, &find_row.surface_id, &find_row.node_id));
}

fn fixture_staged_palette_id() -> String {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🔎️ShellSearch/🧪️tests/🧫️fixtures/🔣️.json")).expect("neutral palette fixture");
    fixture["producer"]["stagedCommand"]["id"].as_str().expect("staged palette id").to_string()
}

#[test]
fn palette_dialog_absorbs_interior_clicks_and_rows_activate_only_on_same_row_release() {
    let mut shell = palette_shell();
    shell.input.overlay_state = OverlayState::Search;
    shell.commands.search_open = true;
    shell.commands.search_query = "Fire".into();
    let mut input = InputState::<ActionDescriptor>::default();
    publish_palette_chrome(&mut shell, &mut input);
    let dialog = input.hits().iter().find(|hit| hit.control_id.as_deref() == Some("ui.search.dialog")).expect("full dialog background hit").rect;
    let row = input.hits().iter().find(|hit| hit.control_id.as_deref() == Some("ui.search.item.0")).expect("first row").rect;
    let group = SessionCtx::of(&mut shell)
        .command_palette_plan(&Theme::light(), 1280.0, 720.0)
        .expect("open palette plan")
        .entries
        .into_iter()
        .find_map(|entry| match entry {
            ShellPalettePlanEntry::Group { rect, .. } => Some(rect),
            _ => None,
        })
        .expect("palette group heading");
    let heading_point = (group.x + group.w * 0.5, group.y + group.h * 0.5);
    assert_eq!(input.hit_at(heading_point.0, heading_point.1).and_then(|hit| hit.control_id.as_deref()), Some("ui.search.dialog"), "group/padding area belongs to the dialog");
    semio_framework_async::block_on(ChromeViewCtx::of(&mut shell).handle_pointer_button(heading_point.0, heading_point.1, true, 0, &mut input, &Theme::light())).expect("dialog interior press");
    assert_eq!(shell.input.overlay_state, OverlayState::Search, "interior glass does not dismiss its dialog");

    let x = row.x + row.w * 0.5;
    let y = row.y + row.h * 0.5;
    semio_framework_async::block_on(ChromeViewCtx::of(&mut shell).handle_pointer_button(x, y, true, 0, &mut input, &Theme::light())).expect("row press");
    semio_framework_async::block_on(ChromeViewCtx::of(&mut shell).handle_pointer_button(dialog.x + 1.0, dialog.y + dialog.h - 1.0, false, 0, &mut input, &Theme::light())).expect("cancelled release");
    assert_eq!(shell.input.overlay_state, OverlayState::Search, "release away from the armed row cancels activation");
    assert_eq!(shell.commands.search_query, "Fire", "cancellation preserves the query");
    assert_eq!(shell.commands.search_selected, 0, "cancellation preserves the selected row");
    semio_framework_async::block_on(ChromeViewCtx::of(&mut shell).handle_pointer_button(0.0, 0.0, true, 0, &mut input, &Theme::light())).expect("outside press");
    assert_eq!(shell.input.overlay_state, OverlayState::None, "an outside press dismisses the modal even over underlying chrome");
    assert_eq!(shell.commands.search_query, "Fire", "outside dismissal preserves the query");
}

#[test]
fn palette_accessibility_is_a_dialog_tree_with_close_list_groups_status_and_stable_items() {
    let mut shell = palette_shell();
    shell.input.overlay_state = OverlayState::Search;
    shell.commands.search_open = true;
    let mut input = InputState::<ActionDescriptor>::default();
    publish_palette_chrome(&mut shell, &mut input);
    let nodes = PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(input.hits());
    assert_eq!(nodes.first().map(|node| (node.key.as_str(), node.role.as_str(), node.depth)), Some(("ui.search.dialog", "dialog", 0)));
    let close = nodes.iter().find(|node| node.key == "ui.search.close").expect("accessible Close");
    assert_eq!((close.role.as_str(), close.depth, close.actionable), ("button", 1, true));
    let input_node = nodes.iter().find(|node| node.key == "ui.search.input").expect("editable combobox");
    assert_eq!((input_node.role.as_str(), input_node.depth, input_node.editable, input_node.controls.as_deref()), ("combobox", 1, true, Some("ui.search.list")));
    let list = nodes.iter().find(|node| node.key == "ui.search.list").expect("owned listbox");
    assert_eq!((list.role.as_str(), list.depth), ("listbox", 1));
    assert!(nodes.iter().any(|node| node.role == "group" && node.depth == 2));
    assert!(nodes.iter().any(|node| node.role == "option" && node.depth == 3 && node.key.starts_with("command.")), "option keys are canonical palette item IDs");
    assert!(input_node.active_descendant.as_ref().is_some_and(|key| nodes.iter().any(|node| &node.key == key && node.selected == Some(true))));

    shell.commands.set_palette_query(ShellPaletteKind::Search, "zzzz".into(), &mut input, &mut shell.input);
    publish_palette_chrome(&mut shell, &mut input);
    let empty_nodes = PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(input.hits());
    assert!(empty_nodes.iter().any(|node| node.role == "status" && node.live == "polite"), "no-results is an announced status");
    let close = empty_nodes.iter().find(|node| node.key == "ui.search.close").expect("accessible close after filtering");
    let target =
        ui_render::AccessibilityTarget { window_id: semio_renderer_wgpu_ui_engine_dump::chrome_ledger::SHELL_CHROME_ACCESSIBILITY_WINDOW_ID.to_string(), window_generation: shell.chrome.presented_chrome_accessibility_generation, node_id: close.node_id, node_key: close.key.clone() };
    assert!(semio_framework_async::block_on(PointerCtx::of(&mut shell).handle_accessibility_event(&target, &ui_render::AccessibilityEvent::Activate, &mut input)).expect("accessible Close activation"));
    assert_eq!(shell.input.overlay_state, OverlayState::None);
    assert_eq!(shell.commands.search_query, "zzzz", "Close preserves the query");
}

/// ⚖️ LAW: the palette's own rows come in React's declaration order — panels, windows, commands, then
/// the host-app verbs — because that order is what the ranker breaks ties on and what a cold palette shows.
#[test]
fn the_palette_rows_follow_the_react_declaration_order() {
    let mut shell = host_test_shell();
    assert!(shell.plugins.space_mode);
    let items = SessionCtx::of(&mut shell).build_search_items();
    items.iter().fold(0usize, |rank, item| {
        let bucket = match item.id.split('.').next() {
            Some("panel") => 0,
            Some("window") => 1,
            Some("command") => 2,
            Some("spawn") => 3,
            Some("studio") => 4,
            other => panic!("unknown palette row family {other:?}"),
        };
        assert!(bucket >= rank, "palette row {} is out of React's declaration order", item.id);
        bucket
    });
    let ids = items.iter().map(|item| item.id.as_str()).collect::<Vec<_>>();
    assert_eq!(&ids[ids.len() - 5..], ["spawn.space", "spawn.space", "studio.undo", "studio.redo", "studio.home"]);
    assert!(!ids.iter().any(|id| id.starts_with("keybinding.") || matches!(*id, "studio.commitCheckpoint" | "studio.goHome")));
    let home = items.iter().find(|item| item.id == "studio.home").expect("home row");
    assert_eq!(home.group, "Navigation");

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🔎️ShellSearch/🧪️tests/🧫️fixtures/🔣️.json")).expect("neutral palette fixture");
    let staged = &fixture["producer"]["stagedCommand"];
    let staged_id = staged["id"].as_str().expect("staged fixture id");
    let staged_row = items.iter().find(|item| item.id == staged_id).expect("native producer publishes the fixture's canonical React id");
    assert_eq!(staged_row.label, staged["label"].as_str().expect("staged fixture label"));
    let staged_action = format!("{}{}", staged["actionPrefix"].as_str().unwrap(), staged["expandedKey"].as_str().unwrap());
    assert_eq!(staged_row.action.as_deref(), Some(staged_action.as_str()));
    for forbidden in fixture["producer"]["forbiddenIds"].as_array().expect("forbidden fixture ids") {
        assert!(!ids.contains(&forbidden.as_str().expect("forbidden id")));
    }
}

#[test]
fn a_palette_without_a_session_is_empty_like_react() {
    let mut shell = ShellState::new(Vec::new(), String::new(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    assert!(SessionCtx::of(&mut shell).build_search_items().is_empty());
}

//#endregion 🎛️CommandPalette

/// ▶️ A key whose arguments complete its action runs it at once; any other opens the form.
#[test]
fn a_key_with_complete_arguments_runs_without_the_form() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️keybinding-arguments/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let defs: Vec<semio_framework::ActionArgDef> = case["args"]
            .as_array()
            .unwrap()
            .iter()
            .map(|arg| {
                let id = arg["id"].as_str().unwrap();
                let label = semio_ui_locale::LocalizedLabel::data(id);
                let def = match arg["schema"]["options"].as_array() {
                    Some(options) => semio_framework::ActionArgDef::select(id, label, options.iter().map(|option| semio_framework::ActionArgOption::new(option.as_str().unwrap(), semio_ui_locale::LocalizedLabel::data(option.as_str().unwrap()))).collect()),
                    None => semio_framework::ActionArgDef::number(id, label),
                };
                if arg["required"] == true { def.required() } else { def }
            })
            .collect();
        let args = (!case["binding"].is_null()).then(|| semio_framework::DslValue::from(case["binding"].clone()));
        assert_eq!(semio_renderer_wgpu_shell_pointer::keybinding_invokes_with_args(&defs, args.as_ref()), case["runs"].as_bool().unwrap(), "{}", case["id"]);
    }
}

#[test]
fn a_row_with_arguments_shows_the_binding_its_arguments_match() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🗣️Interpreter/🖱️surface-menu/🧪️tests/🧫️fixtures/⌨️shortcuts.json")).unwrap();
    let dsl = |value: &serde_json::Value| (!value.is_null()).then(|| semio_framework::DslValue::from(value.clone()));
    let bindings: Vec<semio_framework::Keybinding> = fixture["bindings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|binding| semio_framework::Keybinding {
            keys: binding["keys"].as_str().unwrap().to_string(),
            action: semio_ui_declaration::layout::ActionDescriptor { controller_id: "test".into(), action: binding["action"]["action"].as_str().unwrap().to_string(), args: dsl(&binding["action"]["args"]) },
        })
        .collect();
    for case in fixture["cases"].as_array().unwrap() {
        let args = dsl(&case["args"]).unwrap();
        assert_eq!(semio_renderer_wgpu_shell_pointer::argument_shortcut_keys(&bindings, case["action"].as_str().unwrap(), &args), case["keys"].as_str(), "{case}");
    }
    let rows = fixture["cases"].as_array().unwrap().iter().map(|case| semio_ui_declaration::ui::ContextMenuItemSpec { id: case.to_string(), action: Some(case["action"].as_str().unwrap().into()), args: dsl(&case["args"]), ..Default::default() }).collect();
    let submenu = semio_ui_declaration::ui::ContextMenuItemSpec { id: "submenu".into(), children: Some(rows), ..Default::default() };
    let mut items = [semio_renderer_wgpu_shell_pointer::shell_context_menu_item_from_spec(submenu, "test", false)];
    semio_renderer_wgpu_shell_pointer::fill_context_menu_shortcuts(&mut items, &bindings);
    for (item, case) in items[0].children.iter().zip(fixture["cases"].as_array().unwrap()) {
        assert_eq!(item.shortcut, case["keys"].as_str().map(semio_renderer_wgpu_shell_chrome_state::format_keybinding_shortcut), "submenu {case}");
    }
}
