//! 🪟️ LAW: every window pane carries React's own overlay rows — a top row `Actions · Search ·
//! Window Options` and a bottom row `Utilities · Projection` — at React's `Pane` anchors, dispatching
//! React's own per-window control ids; and the footer carries NO utility rail, because React has no
//! footer counterpart for one at all.
//!
//! Oracle: `🐚️Shell/🧫️fixtures/🪟️window-pane-chrome/🔣️.json` — the chip table and anchor insets are
//! read off React's `Pane`/`Window`/`World3dHost` sources and its measured DOM geometry, derived
//! independently of this implementation.

use semio_renderer_wgpu_fixtures::shell::{actions_shell, engaged_pane_shell, split_pane_app, split_pane_shell};
use super::*;
use semio_framework::UtilityDefinition;
use semio_renderer_wgpu_shell_session::project_tool_dock_path;
use semio_ui_layout::layout::{Axis, WindowLayout, WindowLayoutNode};
use semio_ui_wgpu_input::InputState;

fn pane_fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🪟️window-pane-chrome/🔣️.json")).expect("window pane chrome fixture")
}

/// 🎥️ Every projection template row reads the shared en/de fixture the React templates are tested against, in the table's own order.
#[test]
fn projection_template_labels_match_the_shared_fixture_in_both_languages() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🎥️projection-labels/🔣️.json")).expect("projection labels fixture");
    let rows = fixture["templates"].as_array().expect("fixture templates");
    assert_eq!(rows.len(), semio_renderer_wgpu_shell_docs::WORLD_PROJECTION_TEMPLATES.len(), "🎥️ one fixture row per template row");
    for (declared, template) in rows.iter().zip(semio_renderer_wgpu_shell_docs::WORLD_PROJECTION_TEMPLATES) {
        let id = declared["id"].as_str().expect("template id");
        assert_eq!(template.label_key, format!("projection.{id}"), "🎥️ {id} key");
        assert_eq!(template.label(false), declared["en"].as_str().expect("en"), "🎥️ {id} label (en)");
        assert_eq!(template.label(true), declared["de"].as_str().expect("de"), "🎥️ {id} label (de)");
    }
}

/// 🧰️ Guest assignments are idempotent while actual user presses retain their toggle behavior.
#[test]
fn guest_utility_assignments_preserve_armed_tools_and_window_scope() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧰️utility-assignment/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut shell = split_pane_shell();
        shell.docs.session.as_mut().unwrap().view_state.active_tool_id = Some("paintBrush".into());
        let session = shell.docs.session.clone().unwrap();
        for step in case["steps"].as_array().unwrap() {
            let window = step["windowId"].as_str().unwrap();
            let utility = step["utilityId"].as_str().unwrap();
            if step["kind"] == "set" {
                WindowActionsCtx::of(&mut shell).queue_host_effects(&session.app.controller_id, vec![semio_framework::kernel::Effect::SetActiveUtility { window_id: window.into(), utility_id: utility.into() }]);
            } else {
                let action = ActionDescriptor {
                    controller_id: session.app.controller_id.clone(),
                    action: semio_framework::SET_ACTIVE_UTILITY_ACTION_ID.into(),
                    args: semio_renderer_wgpu_host_base::action_args_json!({ "windowId": window, "utilityId": utility, "select": step["select"].as_bool().unwrap_or(false) }),
                };
                let result = semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(action));
                assert_eq!(result.unwrap_err(), "action program missing");
            }
            assert_eq!(shell.docs.session.as_ref().unwrap().view_state.active_tool_id.as_deref(), Some("paintBrush"));
            for window in fixture["windowIds"].as_array().unwrap() {
                let window = window.as_str().unwrap();
                let expected = step["expected"][window].as_str();
                assert_eq!(shell.windows.active_utility_for_window(window), expected, "{}: {} at {window}", case["id"], step["kind"]);
                let pressed: Vec<_> = shell.dock.derive_window_utility_nodes(&session, window, &shell.prefs, &shell.windows).into_iter().filter_map(|node| match node {
                    UtilityNode::Toggle { id, pressed: Some(true), .. } => Some(id),
                    _ => None,
                }).collect();
                assert_eq!(pressed, expected.into_iter().map(String::from).collect::<Vec<_>>());
            }
        }
    }
}

/// 🛠️ Tool branches in the dispatch and guest-effects paths own one app register.
#[test]
fn app_tool_transitions_preserve_window_utilities() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧰️utility-assignment/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut shell = split_pane_shell();
    let controller_id = shell.docs.session.as_ref().unwrap().app.controller_id.clone();
    shell.plugins.plugins.clear();
    let window = fixture["windowIds"][0].as_str().unwrap();
    let utility = fixture["cases"][0]["steps"][0]["utilityId"].as_str().unwrap();
    shell.windows.set_active_utility(window, Some(utility), &mut shell.chrome, &mut shell.docs);
    let invalid = ActionDescriptor {
        controller_id: controller_id.clone(),
        action: semio_framework::SET_ACTIVE_TOOL_ACTION_ID.into(),
        args: semio_renderer_wgpu_host_base::action_args_json!({ "toolId": "foreign" }),
    };
    assert!(semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(invalid)).unwrap_err().contains("does not own tool"));
    assert!(shell.docs.session.as_ref().unwrap().view_state.active_tool_id.is_none());
    for step in fixture["toolTransitions"].as_array().unwrap() {
        let tool_id = step["toolId"].as_str().unwrap();
        if step["kind"] == "set" {
            let captured = shell.docs.session.clone();
            let effects = vec![semio_framework::kernel::Effect::SetActiveTool { tool_id: tool_id.into() }];
            assert!(matches!(shell.docs.host_effect_earned_scope(&effects), UiDirtyScope::Partial { tools: true, engagements: true, measures: true, .. }));
            WindowActionsCtx::of(&mut shell).queue_host_effects(&controller_id, effects);
            let _ = semio_framework_async::block_on(ActionsCtx::of(&mut shell).apply_ops_inner(&[], true, UiDirtyScope::None, captured));
        } else {
            let action = ActionDescriptor {
                controller_id: controller_id.clone(),
                action: semio_framework::SET_ACTIVE_TOOL_ACTION_ID.into(),
                args: semio_renderer_wgpu_host_base::action_args_json!({ "toolId": tool_id }),
            };
            let result = semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(action));
            assert_eq!(result.unwrap_err(), "action program missing");
        }
        let session = shell.docs.session.as_ref().unwrap();
        assert_eq!(session.view_state.active_tool_id.as_deref(), step["expected"].as_str());
        assert_eq!(shell.windows.active_utility_for_window(window), Some(utility));
        let other = fixture["windowIds"][1].as_str().unwrap();
        assert_eq!(shell.windows.active_utility_for_window(other), None);
    }
}

/// 🎚️ Tool controls compare against the addressed instance even when sibling apps share a controller.
#[test]
fn tool_activation_generation_belongs_to_the_app_instance() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🏛️ShellHost/🎯️input-ledger/🧪️tests/tool-activation.json")).unwrap();
    let mut shell = split_pane_shell();
    let primary = shell.docs.session.clone().unwrap();
    let mut detached = primary.clone();
    detached.instance_id += 1;
    detached.view_state.focused_window_id = Some("pane-detached".into());
    detached.view_state.window_instances = vec![semio_framework::ViewWindowInstance { id: "pane-detached".into(), window_kind_id: "main".into() }];
    shell.docs.replace_spawned_session(Some(detached.clone()));
    shell.plugins.space_mode = true;
    shell.plugins.plugins.clear();
    for step in fixture["steps"].as_array().unwrap() {
        let target = if step["owner"] == "primary" { &primary } else { &detached };
        let sibling = if step["owner"] == "primary" { &detached } else { &primary };
        let sibling_generation = shell.docs.tool_generation(sibling);
        let tool = step["toolId"].as_str().unwrap();
        if step["kind"] == "assign" {
            shell.docs.write_active_tool(|session| session.instance_id == target.instance_id, (!tool.is_empty()).then_some(tool));
        } else {
            shell.windows.active_window_id = Some(if target.instance_id == primary.instance_id { "pane-top" } else { "pane-detached" }.into());
            let mut action = shell.docs.tool_press(target, tool);
            action.args = semio_renderer_wgpu_host_base::action_args_json!({ "toolId": tool, "expectedGeneration": step["expectedGeneration"].as_u64().unwrap() });
            let owner = Some((target.plugin_id.clone(), target.instance_id));
            let result = semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action_for_owner(action, owner));
            if step["accepted"] == true {
                assert_eq!(result.unwrap_err(), "action program missing");
            } else {
                assert!(result.is_ok());
            }
        }
        let current = shell.docs.activation_owner(|session| session.instance_id == target.instance_id).unwrap();
        assert_eq!(current.view_state.active_tool_id.as_deref(), step["value"].as_str());
        assert_eq!(shell.docs.tool_generation(target), step["generation"].as_u64().unwrap());
        assert_eq!(shell.docs.tool_generation(sibling), sibling_generation);
    }
    shell.docs.replace_spawned_session(None);
    assert_eq!(shell.docs.tool_generation(&detached), 0);
    assert_eq!(shell.docs.tool_generation(&primary), 3);
}

/// 🛰️ Tool notifications use the exact projected view of the owning app's focused pane.
#[test]
fn tool_activation_notifies_only_the_live_owned_pane() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️program-of-window/🧪️tests/tool-notification.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut shell = split_pane_shell();
        let mut main = shell.docs.session.clone().unwrap();
        let mut detached = main.clone();
        detached.instance_id += 1;
        detached.view_state.window_instances = ["pane-review", "pane-detail"].map(|id| semio_framework::ViewWindowInstance { id: id.into(), window_kind_id: "main".into() }).into();
        let target = if row["owner"] == "primary" { &mut main } else { &mut detached };
        target.view_state.window_id = row["remembered"].as_str().map(str::to_owned);
        target.view_state.focused_window_id = row["focusedGuest"].as_str().map(str::to_owned);
        target.view_state.window_instances = row["open"].as_array().unwrap().iter().map(|id| semio_framework::ViewWindowInstance {
            id: id.as_str().unwrap().into(), window_kind_id: "main".into(),
        }).collect();
        let mut view = target.view_state.clone();
        view.active_tool_id = Some("paintBrush".into());
        for id in row["open"].as_array().unwrap().iter().filter_map(Value::as_str) {
            view.active_utility_by_window_id.insert(id.into(), fixture["panes"][id].as_str().map(str::to_owned));
        }
        let session = target.clone();
        shell.docs.replace_session(Some(main));
        shell.docs.replace_spawned_session(Some(detached));
        shell.plugins.space_mode = true;
        shell.windows.active_window_id = row["nativeFocus"].as_str().map(str::to_owned);
        let projected = SessionCtx::of(&mut shell).tool_action_view(&session, &view);
        let expected = row["expected"].as_str();
        assert_eq!(projected.as_ref().and_then(|view| view.window_id.as_deref()), expected, "{row}");
        if let Some(projected) = projected {
            let id = expected.unwrap();
            assert_eq!(projected.active_utility_id.as_deref(), fixture["panes"][id].as_str());
            assert_eq!(projected.active_tool_id.as_deref(), Some("paintBrush"));
            let action = ActionDescriptor {
                controller_id: session.app.controller_id.clone(), action: semio_framework::SET_ACTIVE_TOOL_ACTION_ID.into(),
                args: semio_renderer_wgpu_host_base::action_args_json!({ "toolId": "paintBrush" }),
            };
            let invocation = shell.prefs.session_action_invocation(&session, &action, &projected).unwrap();
            assert_eq!(invocation.address.window_instance_id, id);
            assert_eq!(invocation.arguments.keys().map(String::as_str).collect::<Vec<_>>(), ["toolId"]);
        }
    }
}

/// 🪟️ Closing every pane leaves the app-wide Tool register available.
#[test]
fn windowless_app_tool_press_commits_without_a_guest_pane() {
    let mut shell = split_pane_shell();
    shell.dock.dock = Default::default();
    shell.windows.active_window_id = None;
    shell.plugins.plugins.clear();
    let session = shell.docs.session.clone().unwrap();
    for (request, expected) in [("paintBrush", Some("paintBrush")), ("paintBrush", None)] {
        let action = shell.docs.tool_press(&session, request);
        semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(action)).unwrap();
        assert_eq!(shell.docs.session.as_ref().unwrap().view_state.active_tool_id.as_deref(), expected);
        assert!(matches!(shell.settle.take_owed_refresh(), UiDirtyScope::Partial { tools: true, engagements: true, measures: true, .. }));
    }
    assert_eq!(shell.docs.tool_generation(&session), 2);
}

/// 📨 A program command must be declared by the requested owner and needs no open pane.
#[test]
fn declared_app_and_plugin_commands_keep_their_typed_windowless_route() {
    use semio_framework::manifest::{CommandAddress, CommandInvocation, CommandOwnerAddress};
    use std::sync::Mutex;

    static OBSERVED: Mutex<Vec<(u32, Value)>> = Mutex::new(Vec::new());
    fn observe(instance: u32, payload: &str, view: &ViewModel) -> Result<semio_framework::kernel::InvocationResult, String> {
        assert!(view.window_id.is_none());
        assert!(view.active_utility_id.is_none());
        assert!(view.window_instances.is_empty());
        OBSERVED.lock().unwrap().push((instance, serde_json::from_str(payload).unwrap()));
        Err("command fixture reached".into())
    }

    let fixture: Value = serde_json::from_str(include_str!("../../../🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧪️tests/plugin-command-admission.json")).unwrap();
    let plugin_id = fixture["pluginId"].as_str().unwrap();
    let app_id = fixture["appId"].as_str().unwrap();
    let active_mode = fixture["activeModeId"].as_str().unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let command_id = row["commandId"].as_str().or(fixture["commandId"].as_str()).unwrap();
        let command = semio_framework::CommandDefinition::new_catalog(command_id, semio_ui_locale::LocalizedLabel::data("Catalogue command"), "document", semio_framework::ActionKind::View);
        let mut shell = host_test_shell();
        let declared = row["declared"].as_bool().unwrap();
        let plugin_scope = row["owner"] == "plugin";
        let mode_scope = row["owner"] == "mode";
        let foreign = row["foreign"].as_bool().unwrap();
        let retired = row["retired"].as_bool().unwrap_or(false);
        let session = shell.docs.session.as_mut().unwrap();
        session.plugin_id = plugin_id.into();
        session.instance_id = 7;
        session.app.id = app_id.into();
        session.app.commands = (declared && !plugin_scope && !mode_scope).then(|| command.clone()).into_iter().collect();
        let mut mode = session.app.modes.iter().next().unwrap().clone();
        mode.id = active_mode.into();
        mode.commands = (declared && mode_scope).then(|| command.clone()).into_iter().collect();
        let mut other_mode = mode.clone();
        other_mode.id = "browse".into();
        other_mode.commands.clear();
        session.app.modes = semio_framework::Modes::try_from(vec![mode, other_mode]).unwrap();
        session.app.default_mode_id = active_mode.into();
        session.view_state.active_mode_id = Some(if row["inactiveMode"] == true { "browse" } else { active_mode }.into());
        let target = session.clone();
        let program = &mut shell.plugins.plugins[0];
        program.plugin_id = plugin_id.into();
        program.manifest.plugin_id = plugin_id.into();
        program.manifest.apps = vec![target.app.clone()];
        program.manifest.commands = (declared && plugin_scope).then(|| command.clone()).into_iter().collect();
        program.install_fixture_command(observe);
        shell.dock.dock = Default::default();
        shell.windows.active_window_id = None;
        let plugin_id = if foreign { "unrelated" } else { plugin_id }.to_owned();
        let app_id = if row["foreignApp"] == true { "another-app" } else { app_id }.to_owned();
        let owner = if plugin_scope { CommandOwnerAddress::Plugin { plugin_id } }
            else if mode_scope { CommandOwnerAddress::Mode { plugin_id, app_id, mode_id: active_mode.into() } }
            else { CommandOwnerAddress::App { plugin_id, app_id } };
        let invocation = CommandInvocation { address: CommandAddress { owner, command_id: command_id.into() }, arguments: Default::default() };
        if retired {
            let mut replacement = target.clone();
            replacement.instance_id += 1;
            shell.docs.replace_session(Some(replacement));
        }
        if row["switchWhileLoading"] == true {
            shell.docs.session.as_mut().unwrap().view_state.active_mode_id = Some("browse".into());
        }
        let outcome = semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_session_command(invocation, target)).unwrap_err();
        let calls = core::mem::take(&mut *OBSERVED.lock().unwrap());
        if row["expect"] == "applied" {
            assert!(outcome.contains("command fixture reached"), "{outcome}");
            assert_eq!(calls.len(), 1);
            assert_eq!(calls[0].0, 7);
            assert_eq!(calls[0].1["address"]["commandId"], command_id);
            assert!(calls[0].1["address"]["owner"].get(row["owner"].as_str().unwrap()).is_some());
        } else {
            assert!(calls.is_empty());
            assert_eq!(outcome, if retired { "command has no mounted app owner" } else { "command is not declared by its owner" });
        }
    }
}

/// 🗃️ App file and archive commands enter the same shell transfer routes as surface events.
#[test]
fn app_file_commands_enter_the_shell_transfer_route() {
    use semio_framework::manifest::{CommandAddress, CommandInvocation, CommandOwnerAddress};
    let fixture: Value = serde_json::from_str(include_str!("../../../🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧪️tests/app-file-command-routing.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut shell = split_pane_shell();
        let command_id = row["commandId"].as_str().unwrap();
        let session = shell.docs.session.as_mut().unwrap();
        session.app.commands = vec![semio_framework::CommandDefinition::new_catalog(command_id, semio_ui_locale::LocalizedLabel::data("Transfer"), "transfer", semio_framework::ActionKind::Shell)];
        let target = session.clone();
        shell.plugins.plugins.clear();
        let address = CommandAddress { owner: CommandOwnerAddress::App { plugin_id: target.plugin_id.clone(), app_id: target.app.id.clone() }, command_id: command_id.into() };
        let arguments = row["windowId"].as_str()
            .map(|window| ("windowId".into(), semio_framework_value::DslValue::String(window.into())))
            .into_iter().collect();
        let command = CommandInvocation { address, arguments };
        let error = semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_session_command(command, target)).unwrap_err();
        assert_eq!(error, row["refusal"].as_str().unwrap(), "{row}");
    }
}

/// 🪢️ A bare verb stays local when the app also declares a command with that ID.
#[test]
fn shared_verbs_keep_the_window_action_and_app_command_routes() {
    use semio_framework::manifest::{CommandAddress, CommandInvocation, CommandOwnerAddress};

    fn action(_: u32, _: &str, _: &ViewModel) -> Result<semio_framework::kernel::InvocationResult, String> {
        Err("window action fixture reached".into())
    }

    fn command(_: u32, _: &str, _: &ViewModel) -> Result<semio_framework::kernel::InvocationResult, String> {
        Err("app command fixture reached".into())
    }

    let fixture: Value = serde_json::from_str(include_str!("../../../🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧪️tests/window-command-collision.json")).unwrap();
    let verb = fixture["actionId"].as_str().unwrap();
    let kinds = fixture["windowKinds"].as_array().unwrap();
    let label = semio_ui_locale::LocalizedLabel::data("Inspect");
    for row in fixture["cases"].as_array().unwrap() {
        let mut shell = host_test_shell();
        let mut target = shell.docs.session.clone().unwrap();
        target.instance_id += 1;
        target.app.commands = vec![semio_framework::CommandDefinition::new_catalog(verb, label.clone(), "view", semio_framework::ActionKind::View)];
        let mut canvas = target.app.window_kinds.first().clone();
        canvas.id = kinds[0].as_str().unwrap().into();
        let mut list = canvas.clone();
        list.id = kinds[1].as_str().unwrap().into();
        list.actions.clear();
        canvas.actions = vec![semio_framework::ActionDefinition::new_catalog(verb, label.clone(), semio_framework::ActionKind::View)];
        target.app.window_kinds = semio_framework::WindowKinds::try_from(vec![canvas, list]).unwrap();
        target.view_state.window_instances = kinds.iter().map(|kind| {
            let id = kind.as_str().unwrap();
            semio_framework::ViewWindowInstance { id: format!("{id}-instance"), window_kind_id: id.into() }
        }).collect();
        let focus = row["windowKind"].as_str().map(|kind| format!("{kind}-instance"));
        if focus.is_none() { target.view_state.window_instances.clear(); }
        target.view_state.window_id = focus.clone();
        target.view_state.focused_window_id = focus.clone();
        shell.docs.replace_spawned_session(Some(target.clone()));
        shell.plugins.plugins[0].install_fixture_action(action);
        shell.plugins.plugins[0].install_fixture_command(command);
        let mut ctx = ActionsCtx::of(&mut shell);
        let result = if row["explicitCommand"] == true {
            let owner = CommandOwnerAddress::App { plugin_id: target.plugin_id.clone(), app_id: target.app.id.clone() };
            semio_framework_async::block_on(ctx.dispatch_session_command(CommandInvocation {
                address: CommandAddress { owner, command_id: verb.into() }, arguments: Default::default(),
            }, target))
        } else {
            let request = ActionDescriptor {
                controller_id: target.app.controller_id.clone(), action: verb.into(),
                args: focus.as_deref().and_then(|id| semio_renderer_wgpu_host_base::action_args_json!({ "windowId": id })),
            };
            semio_framework_async::block_on(ctx.dispatch_action_for_owner(request, Some((target.plugin_id, target.instance_id))))
        };
        let detail = result.unwrap_err();
        let expected = match row["route"].as_str().unwrap() {
            "action" => "window action fixture reached",
            "command" => "app command fixture reached",
            "refused" if row["windowKind"].is_null() => "action.window-owner",
            "refused" => "does not own action",
            route => panic!("unknown route {route}"),
        };
        assert!(detail.contains(expected), "{row}: {detail}");
    }
}

/// 🔎️ App Find retains the active worksheet mount and yields to a declared command.
#[test]
fn worksheet_find_keeps_command_and_tool_owners() {
    fn accept_tool(_: u32, _: &str, _: &ViewModel) -> Result<semio_framework::kernel::InvocationResult, String> {
        Ok(semio_framework::kernel::InvocationResult {
            output: semio_framework_value::DslValue::Null,
            mutations: Vec::new(),
            inverse_group: semio_framework::kernel::UndoGroup { invocation_id: semio_framework::kernel::InvocationId(String::new()), mutations: Vec::new(), inverse_mutations: Vec::new(), member_edits: Vec::new() },
            diagnostics: Vec::new(),
            requested_effects: Vec::new(),
            events: Vec::new(),
            ui_scope: UiDirtyScope::None,
            history_patch: None,
        })
    }

    fn observe_command(_: u32, _: &str, _: &ViewModel) -> Result<semio_framework::kernel::InvocationResult, String> {
        Err("declared Find command reached".into())
    }

    let fixture: Value = serde_json::from_str(include_str!("../../../🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧪️tests/app-find-ownership.json")).unwrap();
    let tool_id = fixture["toolId"].as_str().unwrap();
    let prefix = fixture["inputIdPrefix"].as_str().unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut shell = split_pane_shell();
        let mut host = host_test_shell();
        let mut program = host.plugins.plugins.pop().unwrap();
        let session = shell.docs.session.as_mut().unwrap();
        session.app.tools[0].id = tool_id.into();
        session.app.modes.first_mut().tools = vec![tool_id.into()];
        if row["armed"] == true { session.view_state.active_tool_id = Some(tool_id.into()); }
        let verb = semio_framework::manifest::shortcuts::APP_FIND_ACTION_ID;
        if row["command"] == true {
            session.app.commands = vec![semio_framework::CommandDefinition::new_catalog(verb, semio_ui_locale::LocalizedLabel::data("Find"), "view", semio_framework::ActionKind::View)];
        }
        program.plugin_id = session.plugin_id.clone();
        program.install_fixture_action(accept_tool);
        program.install_fixture_command(observe_command);
        shell.plugins.plugins.push(program);
        let window = if row["requested"] == "sheet-two" { "pane-perspective" } else { "pane-top" };
        shell.windows.active_window_id = Some(window.into());
        if row["mounted"] == false { shell.dock.dock = Default::default(); }
        let window_kind = if row["kind"] == "other" { "other" } else { "main" };
        let descriptor = ActionDescriptor {
            controller_id: session.app.controller_id.clone(), action: verb.into(),
            args: semio_renderer_wgpu_host_base::action_args_json!({ "toolId": tool_id, "windowKindId": window_kind, "inputIdPrefix": prefix }),
        };
        let result = semio_framework_async::block_on(PointerCtx::of(&mut shell).dispatch_app_keybinding(descriptor));
        if row["expect"] == "command" {
            assert!(result.unwrap_err().contains("declared Find command reached"));
        } else if row["expect"] == "applied" {
            assert!(result.unwrap(), "{row}");
            assert_eq!(shell.docs.session.as_ref().unwrap().view_state.active_tool_id.as_deref(), Some(tool_id));
            let pending = shell.input.pending_app_find_focus.as_ref().unwrap();
            assert_eq!(pending.window_id, window);
            assert!(shell.windows.window_control_mounts.accepts(window, Some(&pending.window_mount)));
        } else {
            assert!(!result.unwrap(), "{row}");
            assert!(shell.docs.session.as_ref().unwrap().view_state.active_tool_id.is_none());
            assert!(shell.input.pending_app_find_focus.is_none());
        }
    }
}

/// 📯 A guest notification failure still refreshes surfaces reading the committed host register.
#[test]
fn committed_tool_refresh_survives_guest_notification_failure() {
    let mut shell = split_pane_shell();
    shell.plugins.plugins.clear();
    let session = shell.docs.session.clone().unwrap();
    let action = shell.docs.tool_press(&session, "paintBrush");
    let outcome = semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(action));
    assert_eq!(outcome.unwrap_err(), "action program missing");
    assert_eq!(shell.docs.session.as_ref().unwrap().view_state.active_tool_id.as_deref(), Some("paintBrush"));
    assert!(matches!(shell.settle.take_owed_refresh(), UiDirtyScope::Partial { tools: true, engagements: true, measures: true, .. }));
}

/// 🧭️ Desktop and mobile both follow the exact focused register and retain unrelated browsing.
#[test]
fn tool_dock_projection_follows_the_focused_instance() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🏛️ShellHost/🏗️dock-assembly/🧪️tests/tool-dock-projection.json")).unwrap();
    for branch in ["branch", "desktopBranch"] {
        let branch: Vec<String> = serde_json::from_value(fixture[branch].clone()).unwrap();
        let tab = |leaf: &str| match leaf {
            "command" => vec![leaf.to_owned()],
            "framework.category.tool" => branch.clone(),
            _ => branch.iter().cloned().chain([leaf.to_owned()]).collect(),
        };
        for step in fixture["steps"].as_array().unwrap() {
            let current = tab(step["selected"].as_str().unwrap());
            let active = step["active"].as_str();
            let armed = active.filter(|_| step["available"].as_bool().unwrap()).map(|tool| tab(&format!("tool.{tool}")));
            let changed = active != step["previous"].as_str();
            let (path, reveal) = project_tool_dock_path(&current, &branch, armed.as_deref(), changed).unwrap_or((&current, false));
            assert_eq!(path, tab(step["next"].as_str().unwrap()));
            assert_eq!(reveal, step["reveal"].as_bool().unwrap());
        }
    }

    for (width, height) in [(1200.0, 900.0), (390.0, 760.0)] {
        let mut shell = split_pane_shell();
        shell.chrome.screen_w = width;
        shell.chrome.screen_h = height;
        let mobile = shell.chrome.mobile_panel_active();
        let mut detached = shell.docs.session.clone().unwrap();
        detached.instance_id += 1;
        detached.view_state.window_id = Some("pane-detached".into());
        detached.view_state.focused_window_id = Some("pane-detached".into());
        detached.view_state.window_instances = vec![semio_framework::ViewWindowInstance { id: "pane-detached".into(), window_kind_id: "main".into() }];
        shell.docs.replace_spawned_session(Some(detached));
        shell.plugins.space_mode = true;
        SessionCtx::of(&mut shell).sync_focused_tool_dock();
        let anchor = PanelAnchor::BottomMiddle;
        let path = |shell: &ShellState| if mobile { shell.dock.mobile_panel_path.clone() } else { shell.dock.anchor_state(anchor).path.clone() };
        let primary = shell.docs.session.as_ref().unwrap().instance_id;
        shell.docs.write_active_tool(|session| session.instance_id == primary, Some("paintBrush"));
        SessionCtx::of(&mut shell).sync_focused_tool_dock();
        assert_eq!(path(&shell).last().map(String::as_str), Some("tool.paintBrush"));

        shell.windows.active_window_id = Some("pane-detached".into());
        SessionCtx::of(&mut shell).sync_focused_tool_dock();
        assert_eq!(path(&shell).last().map(String::as_str), Some("framework.category.tool"));
        assert!(shell.docs.spawned_session.as_ref().unwrap().view_state.active_tool_id.is_none());

        shell.windows.active_window_id = None;
        SessionCtx::of(&mut shell).sync_focused_tool_dock();
        assert_eq!(path(&shell).last().map(String::as_str), Some("tool.paintBrush"));
        shell.docs.write_active_tool(|session| session.instance_id == primary, None);
        SessionCtx::of(&mut shell).sync_focused_tool_dock();
        assert_eq!(path(&shell).last().map(String::as_str), Some("framework.category.tool"));
        if !mobile {
            let theme = semio_ui_theme::Theme::mono(false);
            assert_eq!(shell.dock.anchor_content_height(anchor, &theme), Some(theme.control_height));
        }
    }
}

/// 📌 A tool moved out of the Tool category still follows its app's register.
#[test]
fn moved_tool_leaf_reveals_at_its_own_anchor() {
    let mut shell = split_pane_shell();
    shell.chrome.screen_w = 1200.0;
    shell.chrome.screen_h = 900.0;
    let anchor = PanelAnchor::LeftMiddle;
    let tool = "tool.paintBrush";
    SessionCtx::of(&mut shell).sync_focused_tool_dock();
    assert!(SessionCtx::of(&mut shell).move_dock_tab(tool, &DockTabMoveTarget { anchor, parent_path: vec![], index: 0 }));
    SessionCtx::of(&mut shell).sync_focused_tool_dock();
    assert_ne!(shell.dock.anchor_state(anchor).active_tab(), Some(tool));
    shell.dock.anchor_state_mut(anchor).visible = false;
    shell.docs.write_active_tool(|_| true, Some("paintBrush"));
    SessionCtx::of(&mut shell).sync_focused_tool_dock();
    assert!(shell.dock.anchor_open(anchor));
    assert_eq!(shell.dock.anchor_state(anchor).active_tab(), Some(tool));
    shell.docs.write_active_tool(|_| true, None);
    SessionCtx::of(&mut shell).sync_focused_tool_dock();
    assert_ne!(shell.dock.anchor_state(anchor).active_tab(), Some(tool));
}

/// 🛠️ A tool switch refreshes the engagements, so a window line offered under one tool appears and disappears with it.
#[test]
fn app_tool_activation_refreshes_engagements_like_measures() {
    let mut shell = split_pane_shell();
    for tool in [Some("arrayFormula"), None] {
        let scope = shell.docs.write_active_tool(|_| true, tool).expect("the register moved");
        assert!(matches!(scope, UiDirtyScope::Partial { tools: true, engagements: true, measures: true, .. }), "{tool:?}");
        assert_eq!(shell.docs.session.as_ref().unwrap().view_state.active_tool_id.as_deref(), tool);
    }
    assert!(shell.docs.write_active_tool(|_| true, None).is_none(), "an unchanged tool refreshes nothing");
}

/// 🛠️ Tool and utility activation refreshes the declared Tool Runs body without widening unrelated panels.
#[test]
fn activation_refreshes_declared_tool_run_panel_and_preserves_guest_scope() {
    use semio_framework::{PanelGroup, PanelTabDefinition, PanelTabKind};
    let mut shell = split_pane_shell();
    let session = shell.docs.session.as_mut().unwrap();
    let panel = |id: &str, body: &str| PanelTabDefinition {
        kind: PanelTabKind::App(id.into()),
        label: semio_ui_locale::LocalizedLabel::data(id),
        group: PanelGroup::Details,
        body_key: Some(body.into()),
        children: vec![],
    };
    session.app.panel_tabs = vec![
        panel(semio_ui_declaration::layout::FRAMEWORK_PANEL_TAB_TOOL_RUN_ID, "framework.body.toolRun"),
        panel("other", "example.other"),
    ];
    let scope = shell.docs.write_active_tool(|_| true, Some("fill")).unwrap();
    assert!(scope.wants_panel_body("framework.body.toolRun"));
    assert!(!scope.wants_panel_body("example.other"));
    let guest = UiDirtyScope::Partial { window_bodies: vec![], panel_bodies: vec!["example.other".into()], utilities: false, tools: false, engagements: false, measures: false, labels: false };
    let merged = guest.merged_with(scope);
    assert!(merged.wants_panel_body("framework.body.toolRun"));
    assert!(merged.wants_panel_body("example.other"));
    let session = shell.docs.session.as_ref().unwrap();
    let utility_scope = semio_renderer_wgpu_shell_docs::DocumentState::activation_refresh_scope(session, Some("main"));
    assert!(utility_scope.wants_panel_body("framework.body.toolRun"));
}

fn chip_of(name: &str) -> WindowPaneChip {
    match name {
        "actions" => WindowPaneChip::Actions,
        "search" => WindowPaneChip::Search,
        "windowOptions" => WindowPaneChip::WindowOptions,
        "utilities" => WindowPaneChip::Utilities,
        "projection" => WindowPaneChip::Projection,
        other => panic!("🪟️ the fixture names a chip this renderer has no variant for: {other}"),
    }
}

/// 📐️ The two pane bodies this frame's dock plans at the React reference viewport.
fn planned_panes(shell: &mut ShellState, theme: &Theme, atlas: &mut FontAtlas, width: f32, height: f32) -> Vec<(String, Rect)> {
    shell.chrome.screen_w = width;
    ChromeViewCtx::of(shell).plan_dock_windows(Rect::new(0.0, theme.navbar_height, width, height - theme.navbar_height - theme.footer_height), theme, atlas);
    shell.dock.dock_window_plan.clone()
}

/// 🪟️ **The chip table pin.** Anchor, icon, both locales' label and BOTH fold states' control id, chip
/// by chip against the shared fixture. wgpu painted none of these rows at all: the only per-pane chrome
/// was an icon-only `settings-2` square with no label and no band.
#[test]
fn pane_chips_match_the_react_pane_fixture() {
    let fixture = pane_fixture();
    let chips = fixture["paneChips"].as_array().expect("fixture pane chips");
    assert_eq!(chips.len(), WindowPaneChip::ALL.len(), "🪟️ every chip the fixture declares has a variant, and no more");
    for (declared, chip) in chips.iter().zip(WindowPaneChip::ALL) {
        let name = declared["chip"].as_str().expect("chip name");
        assert_eq!(chip_of(name), chip, "🪟️ chip {name} keeps React's own mount order");
        assert_eq!(chip.anchor().as_str(), declared["anchor"].as_str().expect("chip anchor"), "🪟️ {name} anchor");
        assert_eq!(chip.icon_id(), declared["icon"].as_str().expect("chip icon"), "🪟️ {name} icon");
        assert_eq!(shell_chrome_string(chip.label_key(), false), declared["label"]["en"].as_str().expect("chip label en"), "🪟️ {name} label (en)");
        assert_eq!(shell_chrome_string(chip.label_key(), true), declared["label"]["de"].as_str().expect("chip label de"), "🪟️ {name} label (de)");
        let expected = declared["controlId"].as_str().expect("chip control id").replace("{windowSegment}", "paneTop");
        assert_eq!(chip.control_id("pane-top", true), expected, "🪟️ {name} folded control id");
        if let Some(open) = declared["controlIdOpen"].as_str() {
            assert_eq!(chip.control_id("pane-top", false), open.replace("{windowSegment}", "paneTop"), "🪟️ {name} unfolded control id");
        }
    }
}

/// 📏️ Pane bodies and hit targets share the same edges at every tested editor size.
#[test]
fn editor_pane_geometry_matches_shared_window_edges() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧫️fixtures/🪟️pane-geometry.json")).unwrap();
    let theme = Theme::light();
    let inset = fixture["edgeInsetPx"].as_f64().unwrap() as f32;
    let seam = fixture["seamPx"].as_f64().unwrap() as f32;
    for layout in fixture["layouts"].as_array().unwrap() {
        let body = Rect::new(17.0, 29.0, layout["width"].as_f64().unwrap() as f32, layout["height"].as_f64().unwrap() as f32);
        for anchor in [PanelAnchor::TopLeft, PanelAnchor::TopMiddle, PanelAnchor::TopRight, PanelAnchor::BottomRight] {
            let chip = window_pane_chip_rect(&theme, body, anchor, theme.control_height);
            let pane = anchor.pane_body_rect(body, &theme, 300.0, body.h);
            let bottom = body.y + body.h;
            if anchor.vertical() == "top" {
                assert!((chip.y - body.y - inset).abs() < 0.01);
                assert!((pane.y - chip.y - chip.h - seam).abs() < 0.01);
            } else {
                assert!((bottom - chip.y - chip.h - inset).abs() < 0.01);
                assert!((chip.y - pane.y - pane.h - seam).abs() < 0.01);
            }
            assert!(pane.x >= body.x && pane.x + pane.w <= body.x + body.w + 0.01);
            assert!(pane.y >= body.y + theme.control_height - 0.01);
            assert!(pane.y + pane.h <= bottom - theme.control_height + 0.01);
        }
    }
}

/// 📐️ **The banding pin.** Every chip sits on its anchor's own two edges — React's
/// `anchorPositionStyle` — inside the pane it belongs to, for BOTH panes of a two-pane split at
/// 1440×900, and the two rows never overlap each other or leave the body.
#[test]
fn pane_chip_rects_meet_the_edges_of_both_split_panes() {
    let fixture = pane_fixture();
    let (width, height) = (fixture["viewport"]["width"].as_f64().expect("fixture width") as f32, fixture["viewport"]["height"].as_f64().expect("fixture height") as f32);
    let theme = Theme::light();
    let mut atlas = FontAtlas::builtin();
    let mut shell = split_pane_shell();
    let panes = planned_panes(&mut shell, &theme, &mut atlas, width, height);
    assert_eq!(panes.len(), 2, "📐️ the authored row split plans two panes");
    for (window_id, body) in &panes {
        let mut rows: Vec<(WindowPaneChip, Rect)> = Vec::new();
        for chip in WindowPaneChip::ALL {
            let item = ChromeGroupItem { control_id: "", icon_id: Some(chip.icon_id()), label: Some(shell_chrome_string(chip.label_key(), false)), active: false, disabled: false, kind: HitKind::Toggle };
            let chip_width = retained_chrome_group_item_width(&mut atlas, &theme, &item).expect("a chip label fits the retained chrome boundary");
            let rect = window_pane_chip_rect(&theme, *body, chip.anchor(), chip_width);
            let sides = fixture["paneAnchorInsets"][chip.anchor().as_str()].as_array().expect("fixture pane anchor insets");
            match sides[0].as_str().expect("horizontal edge") {
                "left" => assert!((rect.x - (body.x)).abs() < 0.01, "📐️ {window_id}/{:?} hugs the pane's leading edge", chip),
                "right" => assert!(((rect.x + rect.w) - (body.x + body.w)).abs() < 0.01, "📐️ {window_id}/{:?} ends at the pane's trailing edge", chip),
                _ => assert!((rect.x + rect.w * 0.5 - (body.x + body.w * 0.5)).abs() < 0.01, "📐️ {window_id}/{:?} centres on the pane", chip),
            }
            match sides[1].as_str().expect("vertical edge") {
                "top" => assert!((rect.y - (body.y)).abs() < 0.01, "📐️ {window_id}/{:?} rides the pane's top row", chip),
                _ => assert!(((rect.y + rect.h) - (body.y + body.h)).abs() < 0.01, "📐️ {window_id}/{:?} rides the pane's bottom row", chip),
            }
            assert!(rect.x >= body.x && rect.x + rect.w <= body.x + body.w + 0.01, "📐️ {window_id}/{:?} never leaves its own pane", chip);
            rows.push((chip, rect));
        }
        for row in [0.0_f32, 1.0] {
            let mut band: Vec<(WindowPaneChip, Rect)> = rows.iter().filter(|(chip, _)| (chip.anchor().vertical() == "bottom") == (row > 0.5)).cloned().collect();
            band.sort_by(|left, right| left.1.x.total_cmp(&right.1.x));
            for pair in band.windows(2) {
                assert!(pair[0].1.x + pair[0].1.w <= pair[1].1.x + 0.01, "📐️ {window_id}: {:?} and {:?} never overlap", pair[0].0, pair[1].0);
            }
        }
    }
}

/// 🪟️ **The mount pin.** React mounts `Window Options` only for a window that projects measures,
/// `Utilities` always (its toggle disabled when the window derives no utility bar) and the projection
/// pane only from inside a world surface. `Projection` is ENABLED wherever it mounts — see
/// `🧭️wgpu-navbar-footer-parity/🦀️.rs`'s hit-target law for why.
///
/// 🎬️ React mounts these two `Pane`s only when their PROP is defined, and both props are
/// `undefined` for an empty payload — an unmounted pane is not a disabled one, so the bare
/// fixture (no engagement, no panel-eligible action) must carry neither chip, and the same
/// pane with a payload must carry both, enabled.
///
/// 🧰️ The Actions chip's OTHER half of React's `engagement || actionPane`: a kind that declares a
/// panel-eligible action mounts it with no engagement payload at all, and the Search chip — which
/// reads only the engagement — still does not.
#[test]
fn pane_chips_mount_exactly_where_react_mounts_them() {
    let fixture = pane_fixture();
    let mut shell = split_pane_shell();
    let mounted = SessionCtx::of(&mut shell).window_pane_chips("pane-top");
    let mut engaged = engaged_pane_shell();
    let engaged_chips = SessionCtx::of(&mut engaged).window_pane_chips("pane-top");
    for declared in fixture["paneChips"].as_array().expect("fixture pane chips") {
        let chip = chip_of(declared["chip"].as_str().expect("chip name"));
        let entry = mounted.iter().find(|(candidate, _, _)| *candidate == chip);
        match declared["mounted"].as_str().expect("chip mount rule") {
            "always" => {
                let (_, folded, disabled) = entry.copied().expect("🪟️ an `always` chip mounts on every pane");
                assert!(folded, "🪟️ every pane rail starts folded, as React's `useState(true)` does");
                assert!(!disabled || declared["disabledWithoutBody"].as_bool().unwrap_or(false), "🪟️ only a chip the fixture allows to lose its body is ever disabled");
            }
            rule @ ("withEngagementOrActionPane" | "withSearchSpec") => {
                assert!(entry.is_none(), "🎬️ a pane with no engagement and no panel-eligible action mounts no {rule} chip");
                let (_, folded, disabled) = engaged_chips.iter().find(|(candidate, _, _)| *candidate == chip).copied().unwrap_or_else(|| panic!("🎬️ a pane whose engagement carries a status line AND a typed line mounts the {rule} chip"));
                assert!(folded && !disabled, "🎬️ and it mounts folded and pressable, never React's disabled-toggle case");
            }
            _ => assert!(entry.is_none(), "🪟️ a pane with no world surface mounts no projection chip"),
        }
    }
    let mut action_only = actions_shell();
    let action_chips = SessionCtx::of(&mut action_only).window_pane_chips("pane-top");
    assert!(action_chips.iter().any(|(chip, _, _)| *chip == WindowPaneChip::Actions), "🧰️ `actionPane` alone mounts the Actions pane");
    assert!(!action_chips.iter().any(|(chip, _, _)| *chip == WindowPaneChip::Search), "🔎️ and it never mounts the Search pane, which React drives from the engagement's own spec");
    let mut bare = split_pane_shell();
    if let Some(session) = bare.docs.session.as_mut() {
        session.app.utilities = Vec::new();
    }
    assert!(SessionCtx::of(&mut bare).window_pane_chips("pane-top").iter().any(|(chip, _, disabled)| *chip == WindowPaneChip::Utilities && *disabled), "🪟️ a window with no utility bar keeps the chip and disables its toggle");
    assert!(mounted.iter().any(|(chip, _, disabled)| *chip == WindowPaneChip::Utilities && !*disabled), "🪟️ a window that DOES declare utilities keeps its toggle live");
    assert!(mounted.iter().any(|(chip, _, disabled)| *chip == WindowPaneChip::WindowOptions && *disabled), "🪟️ a window that projects no measures document keeps the chip and disables its toggle");
}

/// 🎛️ **The fold-round-trip pin.** The Window Options chip is registered on BOTH sides of the fold, so
/// a rail that defaults folded is still reachable, and the ids are exactly the
/// `framework.window.<segment>.measures.{unfold,fold}` React mints. Painted through the
/// real chip row, so the glass region and the hit come from the code the boot runs.
///
/// 🩸️ Nothing painted this chip with a LABEL at all: the pre-parity renderer drew a bare `settings-2`
/// square, which is why the rail read as a stray icon against React's `Window Options`.
///
/// 🎯️ Deferred to `pane_overlay_hits` — see `ShellChromeFramePhase::PaneOverlayHits`.
#[test]
fn the_window_options_chip_registers_both_sides_of_its_fold() {
    let theme = Theme::light();
    let window = Rect::new(0.0, 0.0, 800.0, 600.0);
    let paint = |shell: &mut ShellState| {
        let mut input = InputState::<ActionDescriptor>::default();
        let mut draw = DrawList::default();
        let mut atlas = FontAtlas::builtin();
        let icons = IconAtlas::default();
        let mut cursor = ShellChromeChildCursor::default();
        for _ in 0..4096 {
            if OverlaysViewCtx::of(shell).paint_window_pane_chips_step(&mut cursor, &mut draw, &mut atlas, &icons, &mut input, &theme, "pane-top", window) {
                break;
            }
        }
        (shell.input.pane_overlay_hits.iter().filter_map(|hit| hit.control_id.clone()).collect::<Vec<_>>(), draw.glass_regions.len())
    };
    let mut shell = engaged_pane_shell();
    shell.windows.measures_folded.insert("pane-top".into(), true);
    shell.docs.window_measures_documents.clear();
    let (folded_ids, glass) = paint(&mut shell);
    let pane_hits = shell.input.pane_overlay_hits.clone();
    let semantic = PanelsViewCtx::of(&mut shell).chrome_accessibility_nodes(&pane_hits);
    let fixture = pane_fixture();
    for (chip, folded, disabled) in SessionCtx::of(&mut shell).window_pane_chips("pane-top") {
        if disabled {
            continue;
        }
        let key = chip.control_id("pane-top", folded);
        let node = semantic.iter().find(|node| node.key == key).expect("painted pane chip accessibility");
        let declared = fixture["paneChips"].as_array().unwrap().iter().find(|row| chip_of(row["chip"].as_str().unwrap()) == chip).unwrap();
        assert_eq!(node.role, "button");
        assert_eq!(node.label.as_deref(), declared["label"]["en"].as_str());
        assert!(node.pressed.is_none() && node.checked.is_none() && node.selected.is_none());
    }
    assert_eq!(glass, SessionCtx::of(&mut shell).window_pane_chips("pane-top").len(), "🪟️ every MOUNTED chip is its own glass region (no world surface, so no projection chip)");
    assert!(!folded_ids.iter().any(|id| id.starts_with("framework.window.paneTop.measures.")), "🎛️ a window that projects no measures mounts the chip DISABLED and registers no hit");
    shell.windows.measures_folded.insert("pane-top".into(), false);
    assert!(!shell.windows.measures_rail_folded("pane-top"));
    assert_eq!(WindowPaneChip::WindowOptions.control_id("pane-top", false), "framework.window.paneTop.measures.fold");
    assert!(folded_ids.iter().any(|id| id == "framework.window.paneTop.engagement.toggle"), "🎛️ the enabled chips do register their hits: {folded_ids:?}");
}

/// 🎯️ **The dispatch pin.** Each chip's control id flips ONLY its own window's state — the fold
/// lane React gives each pane, the measures fold and the utility-bar fold.
#[test]
fn each_pane_chip_dispatches_its_own_window_state() {
    let mut shell = split_pane_shell();
    let press = |shell: &mut ShellState, control_id: String| {
        let hit = HitTarget { rect: Rect::new(0.0, 0.0, 10.0, 10.0), event: None, control_id: Some(control_id), kind: HitKind::Toggle, drag_axis: None, drag_data: None };
        assert!(semio_framework_async::block_on(PointerCtx::of(shell).handle_shell_hit(&hit, &InputState::<ActionDescriptor>::default())).expect("a pane chip press never errors"), "🎯️ the shell claims its own pane chip");
    };
    assert!(shell.windows.window_actions_folded("pane-top") && shell.windows.window_search_folded("pane-top") && shell.windows.utility_bar_folded("pane-top") && shell.windows.measures_rail_folded("pane-top"), "🪟️ every pane rail starts folded, as React's `useState(true)` does");
    press(&mut shell, WindowPaneChip::Actions.control_id("pane-top", true));
    assert!(!shell.windows.window_actions_folded("pane-top") && shell.windows.window_actions_folded("pane-perspective"), "🎯️ Actions unfolds only its own pane");
    press(&mut shell, WindowPaneChip::Search.control_id("pane-perspective", true));
    assert!(!shell.windows.window_search_folded("pane-perspective") && shell.windows.window_actions_folded("pane-perspective"), "🎯️ Search unfolds only its own pane");
    assert_eq!(shell.windows.active_window_id.as_deref(), Some("pane-perspective"), "🎯️ pressing any chip activates its own window, as React's `onPointerDownCapture` → `onActivate` does");
    assert!(!shell.commands.search_open && matches!(shell.input.overlay_state, OverlayState::None), "🎯️ and it opens the WINDOW's search pane, never the shell's centred `⌘K` palette");
    press(&mut shell, WindowPaneChip::Utilities.control_id("pane-top", true));
    assert!(!shell.windows.utility_bar_folded("pane-top") && shell.windows.utility_bar_folded("pane-perspective"), "🎯️ Utilities unfolds only its own pane");
    press(&mut shell, WindowPaneChip::Utilities.control_id("pane-top", false));
    assert!(shell.windows.utility_bar_folded("pane-top"), "🎯️ the unfolded chip carries the fold id");
    press(&mut shell, WindowPaneChip::WindowOptions.control_id("pane-perspective", true));
    assert!(!shell.windows.measures_rail_folded("pane-perspective") && shell.windows.measures_rail_folded("pane-top"), "🎯️ Window Options unfolds only its own pane");
}

/// 🪟️ **The stacking law.** A pane chip's hit row is NOT registered where it is painted: it is held in
/// `pane_overlay_hits` and flushed in its own chrome phase, which runs after the window BODIES and
/// BEFORE the docked panels. `InputState::hit_at` resolves in reverse registration order, so that one
/// order is React's whole three-level stack: `--z-window: 10` under `--z-pane: 20` under
/// `--z-panel: 30` (`🖱️ui/🎨️styling/🖌️ui/🎨️.css:834-836`). A chip therefore takes the pointer from
/// the world surface it is painted over, and a docked panel floating over the chip takes it back —
/// React says so where it mounts them: "window pane toggles stay on their authored anchors behind
/// anchored chrome panels; panels paint above `z-window` and occlude overlap without shifting pane
/// chrome" (`🪟️Window/🟦️.tsx:200`).
///
/// 🩸️ The rows used to be flushed AFTER the panels, which made a covered chip outrank the panel over
/// it. Measured on the React reference with the Catalogue panel open over the top pane, pressing
/// `framework.window.puzzle3dMainTop.{engagement,search}.toggle` journalled the catalogue row's own
/// `addObjectKind` and left every fold closed (`🗑️generated/parity-run-12/steps.json` steps 9-10) —
/// the press never reaches the chip there, and on this renderer it did
/// (`📓️w12d-pane-chip-ids-and-projection-toggle.md` §1).
///
/// 🎯️ The window's own body row is already registered when the chips are flushed, so a chip
/// outranks the surface it floats on.
///
/// 📑️ The docked panels are walked AFTER this phase, so the very same point answers the PANEL —
/// React's `z-panel: 30` over `z-pane: 20`.
#[test]
fn a_pane_chips_hit_row_is_flushed_after_its_window_body_and_before_the_panels_that_occlude_it() {
    let theme = Theme::light();
    let window = Rect::new(0.0, 0.0, 800.0, 600.0);
    let mut shell = engaged_pane_shell();
    let mut input = InputState::<ActionDescriptor>::default();
    let mut draw = DrawList::default();
    let mut atlas = FontAtlas::builtin();
    let icons = IconAtlas::default();
    let mut cursor = ShellChromeChildCursor::default();
    for _ in 0..4096 {
        if OverlaysViewCtx::of(&mut shell).paint_window_pane_chips_step(&mut cursor, &mut draw, &mut atlas, &icons, &mut input, &theme, "pane-top", window) {
            break;
        }
    }
    assert!(input.staged_hits().is_empty(), "🪟️ painting a chip registers NOTHING where it paints");
    let deferred: Vec<String> = shell.input.pane_overlay_hits.iter().filter_map(|hit| hit.control_id.clone()).collect();
    assert!(deferred.iter().any(|id| id == &WindowPaneChip::Actions.control_id("pane-top", true)), "🪟️ the Actions chip's row is held for its own registration phase: {deferred:?}");
    assert!(shell.input.pane_overlay_hits.iter().all(|hit| hit.kind == HitKind::Toggle && hit.rect.w > 0.0), "🪟️ and it is a complete row, not a placeholder");

    let body = HitTarget { rect: window, event: None, control_id: Some("pane-top".into()), kind: HitKind::ScrollRegion, drag_axis: None, drag_data: None };
    input.register_hit(body);
    let mut frame = ShellChromeFrameCursor { phase: ShellChromeFramePhase::PaneOverlayHits, setup: 0, child: ShellChromeChildCursor::default(), ..ShellChromeFrameCursor::default() };
    let mut overlay = DrawList::default();
    let mut world_resources = infinite_world::world::World3dBuildContext::new(infinite_world::world::WorldCursorWakeAuthority::new());
    let mut caller=semio_renderer_wgpu_ui_engine_tests::fixture_original_turn::FixtureTurnV1::new(ui_contract::UI_WORKER_RETIREMENT_POLICY);
    for _ in 0..4096 {
        caller.turn_funded(1 << 20, |cx|PanelsViewCtx::of(&mut shell).render_chrome_step(&mut frame,&mut draw,&mut overlay,&mut atlas,&icons,&mut input,&theme,&mut world_resources,cx)).expect("original fixture chrome caller");
        if !matches!(frame.phase, ShellChromeFramePhase::PaneOverlayHits) {
            break;
        }
    }
    for _ in 0..128{if world_resources.terminal_is_empty(){break}caller.turn(|cx|world_resources.close_step(cx)).expect("original fixture world retirement");}
    assert!(world_resources.terminal_is_empty());
    caller.finish();
    assert!(matches!(frame.phase, ShellChromeFramePhase::Panels), "🪟️ the chips' rows are flushed BEFORE the panels that occlude them, never after");
    assert!(shell.input.pane_overlay_hits.is_empty(), "🪟️ and the whole held row is drained in that one phase");
    let registered: Vec<String> = input.staged_hits().iter().filter_map(|hit| hit.control_id.clone()).collect();
    let chip_index = registered.iter().position(|id| id == &WindowPaneChip::Actions.control_id("pane-top", true)).expect("🪟️ the Actions chip registered its row");
    let body_index = registered.iter().position(|id| id == "pane-top").expect("🪟️ the window body registered its own row");
    assert!(body_index < chip_index, "🪟️ the body is registered first, so `hit_at`'s reverse scan answers the chip over it: {registered:?}");
    let chip_rect = input.staged_hits()[chip_index].rect;
    let centre = (chip_rect.x + chip_rect.w * 0.5, chip_rect.y + chip_rect.h * 0.5);
    let frame_rows: Vec<HitTarget<ActionDescriptor>> = input.staged_hits().to_vec();
    input.publish_hits();
    assert_eq!(input.hit_at(centre.0, centre.1).and_then(|hit| hit.control_id.clone()), Some(WindowPaneChip::Actions.control_id("pane-top", true)), "🪟️ and a point on the chip answers the chip, not the body under it");
    for row in frame_rows {
        input.register_hit(row);
    }
    input.register_hit(HitTarget { rect: window, event: None, control_id: Some("framework.panelTab.framework.panel.catalogue".into()), kind: HitKind::PanelTab, drag_axis: None, drag_data: None });
    input.publish_hits();
    assert_eq!(input.hit_at(centre.0, centre.1).and_then(|hit| hit.control_id.clone()), Some("framework.panelTab.framework.panel.catalogue".to_string()), "📑️ a panel floating over a chip takes the pointer from it, exactly as React's stacking does");
}

/// 🆔️ **The id round-trip law.** Every chip's published id decodes back to the very window instance and
/// chip it was minted for, and only for a window this shell actually carries. React resolves its chips
/// through closures; a canvas renderer has nothing but the id, so the id has to be BOTH React's exact
/// spelling and losslessly resolvable — `elementIdSegment` is not invertible, so the segment is matched
/// against the live instances instead (ticket 26/09/17/WGPU-RENDERER-REACT-PARITY,
/// `📓️w9c-behaviour-parity-run-2.md` steps 9–12).
#[test]
fn every_pane_chip_id_decodes_back_to_its_own_window_and_chip() {
    let shell = split_pane_shell();
    for chip in WindowPaneChip::ALL {
        for folded in [true, false] {
            let id = chip.control_id("pane-top", folded);
            assert!(id.starts_with("framework."), "🆔️ {chip:?} publishes React's namespace, never a shell-private one: {id}");
            assert_eq!(shell.dock.window_pane_chip_target(&id, &shell.docs), Some(("pane-top".to_string(), chip)), "🆔️ {id} decodes to its own window and chip");
            assert_eq!(shell.dock.window_pane_chip_target(&chip.control_id("pane-perspective", folded), &shell.docs), Some(("pane-perspective".to_string(), chip)), "🆔️ and the sibling pane is never confused with it");
        }
    }
    assert_eq!(shell.dock.window_pane_chip_target("framework.window.paneGone.engagement.toggle", &shell.docs), None, "🆔️ a window this shell no longer carries resolves to nothing");
    assert_eq!(shell.dock.window_pane_chip_target("framework.window.paneTop.windowControls.close", &shell.docs), None, "🆔️ and a window control is not a pane chip");
    assert_eq!(shell.dock.window_pane_chip_target("framework.window.paneTop.pane.fold", &shell.docs), None, "🆔️ the projection fold is only a projection fold under its own parent id");
}

/// 🧰️ **The utilities-move pin.** A pane's Utilities rail derives the app's utilities scoped to THAT
/// pane's window kind and marks that pane's own active utility pressed — React's per-instance
/// `resolveUtilityNodes`. Two panes of one kind never share a pressed utility.
#[test]
fn a_panes_utility_rail_is_derived_per_pane() {
    let mut shell = split_pane_shell();
    shell.windows.toggle_active_utility("pane-top", "pane.brush", &mut shell.chrome, &mut shell.docs);
    let session = shell.docs.session.clone().expect("fixture session");
    let pressed = |shell: &ShellState, window_id: &str| {
        shell.dock
            .derive_window_utility_nodes(&session, window_id, &shell.prefs, &shell.windows)
            .into_iter()
            .filter_map(|node| match node {
                UtilityNode::Toggle { id, pressed, .. } => pressed.unwrap_or(false).then_some(id),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(pressed(&shell, "pane-top"), vec!["pane.brush".to_string()], "🧰️ the pane that armed the utility shows it pressed");
    assert!(pressed(&shell, "pane-perspective").is_empty(), "🧰️ its sibling pane of the same kind does not");
}

/// 🧰️ A pane resolves labels from the app while preserving its own membership and ordering.
#[test]
fn pane_utility_groups_resolve_the_app_registry_in_both_languages() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🛂️manifest/🧫️fixtures/🧰️utility-group-label.json")).unwrap();
    let mut shell = split_pane_shell();
    for row in fixture["paneCases"].as_array().unwrap() {
        let mut session = shell.docs.session.clone().unwrap();
        session.app.utility_groups = serde_json::from_value(fixture["utilityGroups"].clone()).unwrap();
        session.app.utilities = serde_json::from_value(fixture["utilities"].clone()).unwrap();
        if row["omitInline"] == true {
            for utility in &mut session.app.utilities { utility.group_label = None; }
        }
        let visible = row["visible"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>();
        session.app.window_kinds.first_mut().utilities = visible.iter().map(|id| (*id).into()).collect();
        for locale in ["en", "de"] {
            shell.prefs.locale_id = locale.into();
            let nodes = shell.dock.derive_window_utility_nodes(&session, "pane-top", &shell.prefs, &shell.windows);
            let (label, leaves) = match nodes.as_slice() {
                [UtilityNode::Collection { label, children, .. }] => (label, children.as_slice()),
                [UtilityNode::Toggle { label, .. }] => (label, nodes.as_slice()),
                _ => panic!("expected exactly one group or leaf"),
            };
            assert_eq!(label.as_deref(), row["expected"][locale].as_str());
            let ids = leaves.iter().map(|node| match node {
                UtilityNode::Toggle { id, .. } => id.as_str(),
                _ => panic!("expected utility toggle"),
            }).collect::<Vec<_>>();
            assert_eq!(ids, visible);
        }
    }
}

/// 🧰️ A retained utility hit carries its pane identity through the same shell route as accessibility.
#[test]
fn utility_pointer_dispatch_preserves_the_originating_pane() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🧰️utility-pointer/🔣️.json")).unwrap();
    let window = fixture["windowId"].as_str().unwrap();
    let other = fixture["otherWindowId"].as_str().unwrap();
    let utility = fixture["utilityId"].as_str().unwrap();
    let key = semio_renderer_wgpu_shell_windows::WindowState::utility_key(window, utility);
    assert_eq!(format!("{WINDOW_UTILITY_RAIL_PARENT}toggle.{key}"), fixture["controlId"].as_str().unwrap());
    let mut shell = split_pane_shell();
    shell.windows.active_window_id = Some(other.to_string());
    let session = shell.docs.session.clone().unwrap();
    let active = shell.dock.derive_utility_nodes(&session, &shell.prefs, &shell.windows);
    assert!(active.iter().any(|node| matches!(node, UtilityNode::Toggle { id, on_change, .. }
        if id == utility && on_change.args.as_ref().and_then(|args| args.get("windowId")).and_then(|value| value.as_str()) == Some(other))));
    assert!(shell.dock.derive_window_utility_nodes(&session, "removed", &shell.prefs, &shell.windows).is_empty());
    let mut rendered = std::collections::HashMap::new();
    for step in fixture["presses"].as_array().unwrap() {
        let version = step["rendered"].as_u64().unwrap();
        let hit = rendered.entry(version).or_insert_with(|| {
            let nodes = shell.dock.derive_window_utility_nodes(&session, window, &shell.prefs, &shell.windows);
            let action = nodes.into_iter().find_map(|node| match node {
                UtilityNode::Toggle { id, on_change, .. } if id == utility => Some(on_change),
                _ => None,
            }).expect("fixture utility");
            assert_eq!(action.action, fixture["action"].as_str().unwrap());
            let args = action.args.as_ref().unwrap();
            assert_eq!(args.get("windowId").and_then(|v| v.as_str()), Some(window));
            assert_eq!(args.get("utilityId").and_then(|v| v.as_str()), Some(utility));
            assert_eq!(args.get("expectedGeneration").and_then(|v| v.as_u64()), Some(version));
            HitTarget { rect: Rect::new(0.0, 0.0, 10.0, 10.0), event: Some(action), control_id: Some(fixture["controlId"].as_str().unwrap().into()), kind: HitKind::Toggle, drag_axis: None, drag_data: None }
        });
        let result = semio_framework_async::block_on(PointerCtx::of(&mut shell).handle_shell_hit(hit, &InputState::<ActionDescriptor>::default()));
        if let Err(error) = result { assert_eq!(error, "action program missing"); }
        assert_eq!(shell.windows.active_utility_for_window(window), step["active"].as_str());
        assert_eq!(shell.windows.utility_generation(window), step["generation"].as_u64().unwrap());
        assert_eq!(shell.windows.active_utility_for_window(other), None);
        assert_eq!(shell.windows.utility_generation(other), 0);
    }
}

/// 🔚️ **The footer pin.** Painting a whole footer registers no utility hit at all and no
/// `framework.sync.*` leaf — React's footer has neither (its sync leaves live on the bottom-left
/// `s-sync-status` tab's card). The wgpu boot read `Transform · Brush · Volume Brush · Relocate ·
/// File · Folder · Remote` there.
#[test]
fn the_footer_carries_no_utility_rail() {
    let fixture = pane_fixture();
    let theme = Theme::light();
    let mut shell = split_pane_shell();
    shell.sync.sync_backbone_uri = Some("folder:///tmp/fixture".into());
    shell.dock.dock_override = None;
    SessionCtx::of(&mut shell).sync_dock_tabs();
    let mut draw = DrawList::default();
    let mut atlas = FontAtlas::builtin();
    let icons = IconAtlas::default();
    let mut input = InputState::<ActionDescriptor>::default();
    let mut cursor = ShellChromeChildCursor::default();
    let (width, height) = (1440.0_f32, 900.0_f32);
    for _ in 0..4096 {
        if PanelsViewCtx::of(&mut shell).render_footer_step(&mut cursor, &mut draw, &mut atlas, &icons, &mut input, &theme, width, height) {
            break;
        }
    }
    let ids: Vec<String> = input.staged_hits().iter().filter_map(|hit| hit.control_id.clone()).collect();
    assert!(!ids.is_empty(), "🔚️ the footer registers its own tab chips");
    for forbidden in fixture["footerComposition"]["forbiddenControlIds"].as_array().expect("fixture forbidden ids").iter().map(|value| value.as_str().expect("forbidden id")) {
        assert!(!ids.iter().any(|id| id.starts_with(forbidden)), "🔚️ the footer must carry no {forbidden} chip: {ids:?}");
    }
    for forbidden in fixture["footerComposition"]["forbiddenUtilityIds"].as_array().expect("fixture forbidden utilities").iter().map(|value| value.as_str().expect("forbidden utility")) {
        assert!(!ids.iter().any(|id| id.contains(forbidden)), "🔚️ the footer must carry no {forbidden} toggle: {ids:?}");
        assert!(
            !shell.windows.active_utilities.iter().any(|node| matches!(node, UtilityNode::Toggle { id, .. } | UtilityNode::Button { id, .. } | UtilityNode::Collection { id, .. } | UtilityNode::Separator { id, .. } if id == forbidden)),
            "🔚️ the shell's utility roster no longer carries the framework sync leaves either"
        );
    }
}

/// 🏷️ **The cap-label pin.** A pane's cap reads the authored INSTANCE title (`Top`, `Perspective`),
/// not the window kind's manifest label — React's `windowTitlesById[instance.id] ?? instance.title`.
/// wgpu read `Puzzle 3D` on both panes because `stack_from_node` dropped the node's own title.
#[test]
fn window_caps_read_the_authored_instance_title() {
    let shell = split_pane_shell();
    let (labels, _) = shell.dock.dock_chrome_maps(&shell.prefs, &shell.docs, &shell.windows);
    assert_eq!(labels.get("pane-top").map(String::as_str), Some("Top"));
    assert_eq!(labels.get("pane-perspective").map(String::as_str), Some("Perspective"));
    let bare = {
        let mut app = split_pane_app();
        app.default_layout = None;
        let mut shell = ShellState::new(Vec::new(), String::new(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        shell.docs.session = Some(ActiveSession { plugin_id: "pane".into(), instance_id: 1, app, view_state: ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) });
        SessionCtx::of(&mut shell).sync_dock();
        shell.dock.dock_chrome_maps(&shell.prefs, &shell.docs, &shell.windows).0
    };
    assert_eq!(bare.get("main").map(String::as_str), Some("Main"), "🏷️ a bare window KIND still wears its manifest label");
}

#[test]
fn projection_template_creation_names_each_new_window_and_moving_keeps_its_chrome() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🛠️ShellHelpers/🧪️tests/🧫️fixtures/🌐️instance-title/🔣️.json")).expect("instance title fixture");
    for physical in [false, true] {
        for instance in fixture["instances"].as_array().unwrap() {
            let mut shell = split_pane_shell();
            let template = format!("world-projection:{}", instance["initialProjection"]);
            let window_id = shell.dock.allocate_window_instance_id("main");
            if physical {
                let payload = DockDragPayload { kind: DockDragKind::NewWindow, window_id: window_id.clone(), window_kind_id: "main".into(), template_id: Some(template.clone()), source_path: Vec::new(), tab_index: 0, ghost_label: String::new() };
                shell.dock.dock_drag = Some(DockDragState { payload, x: 10.0, y: 10.0, drop_zone: Some(DockDropZone::RootSplit { side: semio_renderer_wgpu_dock::DockSide::Right }) });
                semio_framework_async::block_on(PointerCtx::of(&mut shell).finish_dock_drag(10.0, 10.0, &InputState::default())).unwrap();
            } else {
                assert!(shell.dock.open_display_window("main", Some(&template), &mut shell.settle, &shell.docs, &mut shell.windows, false));
            }
            SessionCtx::of(&mut shell).sync_dock();
            let (titles, icons) = shell.dock.dock_chrome_maps(&shell.prefs, &shell.docs, &shell.windows);
            assert_eq!(titles.get(&window_id).unwrap(), instance["projectionTitle"].as_str().unwrap(), "template title, physical={physical}");
            assert_eq!(icons.get(&window_id).unwrap(), instance["projectionIcon"].as_str().unwrap());
            assert_eq!(titles["pane-top"], "Top");
            assert_eq!(titles["pane-perspective"], "Perspective");
            assert!(shell.dock.apply_window_title_host_command(&window_id, "Custom view", &shell.docs, &mut shell.windows));
            assert!(shell.dock.apply_window_icon_host_command(&window_id, "projection-isometric", &shell.docs, &mut shell.windows));
            let source_path = shell.dock.dock_stack_path_for(&window_id).unwrap();
            let payload = DockDragPayload { kind: DockDragKind::Tab, window_id: window_id.clone(), window_kind_id: "main".into(), template_id: Some(template), source_path, tab_index: 0, ghost_label: "Custom view".into() };
            shell.dock.dock_drag = Some(DockDragState { payload, x: 10.0, y: 10.0, drop_zone: Some(DockDropZone::RootSplit { side: semio_renderer_wgpu_dock::DockSide::Left }) });
            semio_framework_async::block_on(PointerCtx::of(&mut shell).finish_dock_drag(10.0, 10.0, &InputState::default())).unwrap();
            SessionCtx::of(&mut shell).sync_dock();
            let (titles, icons) = shell.dock.dock_chrome_maps(&shell.prefs, &shell.docs, &shell.windows);
            assert_eq!(titles[&window_id], "Custom view");
            assert_eq!(icons[&window_id], "projection-isometric");
        }
    }
}

#[test]
fn locale_roundtrip_preserves_instance_titles_and_localizes_singletons() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🛠️ShellHelpers/🧪️tests/🧫️fixtures/🌐️instance-title/🔣️.json")).expect("instance title fixture");
    let mut app = split_pane_app();
    let kind_id = fixture["windowKind"].as_str().unwrap();
    app.window_kinds.first_mut().id = kind_id.into();
    app.window_kinds.first_mut().label = LocalizedLabel::native("Puzzle 3D", "Puzzle 3D");
    let mut singleton = app.window_kinds[0].clone();
    singleton.id = fixture["singleton"]["id"].as_str().unwrap().into();
    singleton.label = LocalizedLabel::native(fixture["singleton"]["en"].as_str().unwrap(), fixture["singleton"]["de"].as_str().unwrap());
    app.window_kinds.push(singleton);
    let mut children: Vec<_> = fixture["instances"].as_array().unwrap().iter().map(|instance| WindowLayoutNode::Stack {
        size: Some(0.3), active_window_id: None,
        children: vec![WindowLayoutNode::Window { window_kind_id: kind_id.into(), title: Some(instance["title"].as_str().unwrap().into()), instance_id: Some(instance["id"].as_str().unwrap().into()), template_id: None, corner: None }],
    }).collect();
    children.push(WindowLayoutNode::Stack {
        size: Some(0.4), active_window_id: None,
        children: vec![WindowLayoutNode::Window { window_kind_id: fixture["singleton"]["id"].as_str().unwrap().into(), title: None, instance_id: None, template_id: None, corner: None }],
    });
    app.default_layout = Some(WindowLayout { root: WindowLayoutNode::Split { axis: Axis::Horizontal, size: None, children } });
    let ids: Vec<&str> = fixture["instances"].as_array().unwrap().iter().map(|instance| instance["id"].as_str().unwrap()).chain(std::iter::once(fixture["singleton"]["id"].as_str().unwrap())).collect();
    let mut shell = ShellState::new(Vec::new(), String::new(), semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    shell.docs.session = Some(ActiveSession { plugin_id: "instance-title-fixture".into(), instance_id: 1, app, view_state: ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) });
    for transition in fixture["transitions"].as_array().unwrap() {
        shell.prefs.locale_id = transition["locale"].as_str().unwrap().into();
        SessionCtx::of(&mut shell).sync_dock();
        let (labels, _) = shell.dock.dock_chrome_maps(&shell.prefs, &shell.docs, &shell.windows);
        let expected: Vec<_> = transition["titles"].as_array().unwrap().iter().map(|title| title.as_str().unwrap()).collect();
        assert_eq!(ids.iter().map(|id| labels.get(*id).unwrap().as_str()).collect::<Vec<_>>(), expected);
        let identity = shell.dock.dock_input_identity.as_ref().unwrap().mode_layout.as_ref().unwrap();
        let WindowLayoutNode::Split { axis: Axis::Horizontal, children, .. } = &identity.root else { panic!("row identity") };
        let leaves: Vec<_> = children
            .iter()
            .flat_map(|child| match child {
                WindowLayoutNode::Stack { children: windows, .. } => windows.iter().map(|leaf| match leaf { WindowLayoutNode::Window { window_kind_id, title, .. } => (window_kind_id.as_str(), title.as_deref()), _ => panic!("window identity") }).collect::<Vec<_>>(),
                _ => panic!("stack identity"),
            })
            .collect();
        assert_eq!(leaves, ids.iter().map(|id| (*id, None)).collect::<Vec<_>>(), "React Mode's identity keys every leaf by its instance id and carries no presentation title, so a locale switch never remounts it");
        assert_eq!(children.iter().map(|child| match child { WindowLayoutNode::Stack { size, .. } => *size, _ => None }).collect::<Vec<_>>(), [Some(0.3), Some(0.3), Some(0.4)]);
    }
}

/// 🧰️ **The rail-paint pin.** Unfolding a pane's Utilities chip paints the app's own utility chips on
/// that pane's bottom row, to the RIGHT of the chip and inside the pane — the place React's
/// `bottom-left` `Pane` body grows into. Folded, the rail paints nothing at all.
#[test]
fn an_unfolded_pane_utility_rail_paints_inside_its_own_pane() {
    let theme = Theme::light();
    let mut shell = split_pane_shell();
    let mut atlas = FontAtlas::builtin();
    let panes = planned_panes(&mut shell, &theme, &mut atlas, 1440.0, 900.0);
    let (window_id, body) = panes.first().cloned().expect("the split plans a first pane");
    let rail = |shell: &mut ShellState| {
        let mut draw = DrawList::default();
        let mut atlas = FontAtlas::builtin();
        let icons = IconAtlas::default();
        let mut input = InputState::<ActionDescriptor>::default();
        let mut cursor = ShellChromeChildCursor::default();
        for _ in 0..4096 {
            if ChromeViewCtx::of(shell).paint_window_utilities_step(&mut cursor, &mut draw, &mut atlas, &icons, &mut input, &theme, &window_id, body) {
                break;
            }
        }
        input.staged_hits().iter().filter(|hit| hit.control_id.as_deref().is_some_and(|id| id.starts_with("framework.utility."))).map(|hit| (hit.control_id.clone().unwrap_or_default(), hit.rect)).collect::<Vec<_>>()
    };
    assert!(rail(&mut shell).is_empty(), "🧰️ a folded rail paints nothing");
    shell.windows.utility_bar_folded.insert(window_id.clone(), false);
    let painted = rail(&mut shell);
    assert_eq!(painted.len(), 2, "🧰️ the unfolded rail paints the app's own two utilities: {painted:?}");
    let chip = ChromeGroupItem { control_id: "", icon_id: Some(WindowPaneChip::Utilities.icon_id()), label: Some(shell_chrome_string(WindowPaneChip::Utilities.label_key(), false)), active: true, disabled: false, kind: HitKind::Toggle };
    let chip_rect = window_pane_chip_rect(&theme, body, PanelAnchor::BottomLeft, retained_chrome_group_item_width(&mut atlas, &theme, &chip).expect("the Utilities chip fits"));
    let mut previous_right = chip_rect.x + chip_rect.w;
    for (id, rect) in &painted {
        assert!((rect.x - previous_right).abs() < 0.01, "🧰️ {id} shares the edge of the adjacent rail control");
        assert!(rect.x + rect.w <= body.x + body.w, "🧰️ {id} stays inside its own pane");
        assert!((rect.y + rect.h - (body.y + body.h)).abs() < 0.01, "🧰️ {id} rides the pane's bottom row");
        previous_right = rect.x + rect.w;
    }
}

/// 🎛️ **The fold-independence law.** One chip press flips ONE fold. React gives every `Pane` its own
/// `useState(true)` and couples exactly two of them — `Actions` and `Search` share `actionsFolded`
/// (`setEngagementBarFolded`, `🪟️Window/🟦️.tsx:373`/`:388`) — so no chip closes another pane's rail,
/// and no chip opens or closes a SURFACE.
///
/// 🩸️ The packet that opened this lane read run 14's React column as "the projection toggle closes
/// three surfaces". It does not: React resolves no control for the journey's `projection.toggle` key
/// at all (it spells that chip `framework.worldOrbit.projection.<segment>.pane.fold`), and the three
/// surfaces that vanished in that one run were the React host remounting mid-journey — ten earlier
/// runs record the same step as `absent` with an empty delta
/// (`🗑️generated/parity-run-{1..12}/steps.json`, `📓️w12d-pane-chip-ids-and-projection-toggle.md` §5).
#[test]
fn one_pane_chip_press_flips_one_fold_and_moves_no_surface() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture = pane_fixture();
    let shared: Vec<WindowPaneChip> = fixture["paneFolds"]["sharedFold"].as_array().expect("fixture shared fold").iter().map(|name| chip_of(name.as_str().expect("chip name"))).collect();
    let independent: Vec<WindowPaneChip> = fixture["paneFolds"]["independentFolds"].as_array().expect("fixture independent folds").iter().map(|name| chip_of(name.as_str().expect("chip name"))).collect();
    assert!(fixture["paneFolds"]["surfacesMovedByAnyChip"].as_array().expect("fixture surface moves").is_empty(), "🎛️ the fixture states that no chip moves a surface");
    let folds =
        |shell: &ShellState, window_id: &str| (shell.windows.window_actions_folded(window_id), shell.windows.window_search_folded(window_id), shell.windows.measures_rail_folded(window_id), shell.windows.utility_bar_folded(window_id), shell.windows.projection_pane_folded(window_id));
    let press = |shell: &mut ShellState, chip: WindowPaneChip, window_id: &str| {
        let control_id = chip.control_id(
            window_id,
            match chip {
                WindowPaneChip::Actions => shell.windows.window_actions_folded(window_id),
                WindowPaneChip::Search => shell.windows.window_search_folded(window_id),
                WindowPaneChip::WindowOptions => shell.windows.measures_rail_folded(window_id),
                WindowPaneChip::Utilities => shell.windows.utility_bar_folded(window_id),
                WindowPaneChip::Projection => shell.windows.projection_pane_folded(window_id),
            },
        );
        let hit = HitTarget { rect: Rect::new(0.0, 0.0, 10.0, 10.0), event: None, control_id: Some(control_id), kind: HitKind::Toggle, drag_axis: None, drag_data: None };
        assert!(semio_framework_async::block_on(PointerCtx::of(shell).handle_shell_hit(&hit, &InputState::<ActionDescriptor>::default())).expect("a pane chip press never errors"), "🎯️ the shell claims {chip:?}");
    };
    for chip in WindowPaneChip::ALL {
        let mut shell = split_pane_shell();
        let surfaces_before = shell.input.chrome_surface_census(&shell.chrome, &shell.dock);
        let before = folds(&shell, "pane-top");
        press(&mut shell, chip, "pane-top");
        let after = folds(&shell, "pane-top");
        let moved = [after.0 != before.0, after.1 != before.1, after.2 != before.2, after.3 != before.3, after.4 != before.4];
        let expected = [chip == WindowPaneChip::Actions, chip == WindowPaneChip::Search, chip == WindowPaneChip::WindowOptions, chip == WindowPaneChip::Utilities, chip == WindowPaneChip::Projection];
        assert_eq!(moved, expected, "🎛️ {chip:?} flips its OWN fold and no other: {before:?} -> {after:?}");
        assert_eq!(folds(&shell, "pane-perspective"), (true, true, true, true, true), "🎛️ and never the sibling pane's");
        assert_eq!(shell.input.chrome_surface_census(&shell.chrome, &shell.dock), surfaces_before, "🎛️ {chip:?} opens and closes no surface");
        assert!(!shell.commands.search_open && matches!(shell.input.overlay_state, OverlayState::None), "🎛️ and raises no shell overlay");
        semio_renderer_wgpu_fixtures::shell::retire_shell_documents(&mut shell);
    }
    assert!(shared.is_empty(), "🎛️ the mounted React panes share no fold");
    for chip in &independent {
        assert!(!shared.contains(chip), "🎛️ a fold is shared or independent, never both");
    }
}

/// 🧰️ **The rail-census law.** Unfolding the `Utilities` chip publishes exactly what React's unfolded
/// `Pane` names: the chip flipping to its `…utilityBar.fold` id, and ONE row per enabled utility leaf
/// carrying that leaf's own framework element id. Folding it again removes precisely those rows.
///
/// ⚖️ React's DOM census counts 14 further `data-slot` scaffolding nodes on the same gesture
/// (`ribbon-zone`, `inline-label`, …). They name no control and are not published here — the same
/// reading `📓️w9c-behaviour-parity-run-2.md` §3 established for the panels.
#[test]
fn unfolding_the_utilities_chip_publishes_reacts_own_rail_census() {
    let fixture = pane_fixture();
    let census = &fixture["utilityRailCensus"];
    assert!(census["leafElementIdIsUtilityId"].as_bool().expect("fixture leaf id rule"), "🧰️ React names a leaf by its utility id");
    let theme = Theme::light();
    let mut shell = split_pane_shell();
    let mut atlas = FontAtlas::builtin();
    let panes = planned_panes(&mut shell, &theme, &mut atlas, 1440.0, 900.0);
    let (window_id, body) = panes.first().cloned().expect("the split plans a first pane");
    let published = |shell: &mut ShellState| {
        let mut draw = DrawList::default();
        let mut atlas = FontAtlas::builtin();
        let icons = IconAtlas::default();
        let mut input = InputState::<ActionDescriptor>::default();
        let mut chips = ShellChromeChildCursor::default();
        for _ in 0..4096 {
            if OverlaysViewCtx::of(shell).paint_window_pane_chips_step(&mut chips, &mut draw, &mut atlas, &icons, &mut input, &theme, &window_id, body) {
                break;
            }
        }
        let mut rail = ShellChromeChildCursor::default();
        for _ in 0..4096 {
            if ChromeViewCtx::of(shell).paint_window_utilities_step(&mut rail, &mut draw, &mut atlas, &icons, &mut input, &theme, &window_id, body) {
                break;
            }
        }
        let mut ids: Vec<String> = shell.input.pane_overlay_hits.drain(..).chain(input.staged_hits().iter().cloned()).filter_map(|hit| hit.control_id.clone()).collect();
        ids.sort();
        ids
    };
    let folded = published(&mut shell);
    shell.windows.utility_bar_folded.insert(window_id.clone(), false);
    let unfolded = published(&mut shell);
    let added: Vec<&String> = unfolded.iter().filter(|id| !folded.contains(id)).collect();
    let removed: Vec<&String> = folded.iter().filter(|id| !unfolded.contains(id)).collect();
    let session = shell.docs.session.clone().expect("fixture session");
    let leaves: Vec<String> = shell.dock
        .derive_window_utility_nodes(&session, &window_id, &shell.prefs, &shell.windows)
        .into_iter()
        .filter_map(|node| match node {
            UtilityNode::Toggle { id, .. } | UtilityNode::Button { id, .. } => Some(id),
            _ => None,
        })
        .collect();
    assert!(!leaves.is_empty(), "🧰️ the fixture app declares utilities to publish");
    let mut expected_added: Vec<String> = census["addedControlIds"].as_array().expect("fixture added ids").iter().map(|id| id.as_str().expect("added id").replace("{windowSegment}", &semio_framework::element_id_segment(&window_id))).collect();
    expected_added.extend(leaves.iter().map(|id| format!("{WINDOW_UTILITY_RAIL_PARENT}toggle.{id}")));
    expected_added.sort();
    let mut added_owned: Vec<String> = added.into_iter().cloned().collect();
    added_owned.sort();
    assert_eq!(added_owned, expected_added, "🧰️ unfolding publishes the fold chip and one row per utility leaf, and nothing else");
    let expected_removed: Vec<String> = census["removedControlIds"].as_array().expect("fixture removed ids").iter().map(|id| id.as_str().expect("removed id").replace("{windowSegment}", &semio_framework::element_id_segment(&window_id))).collect();
    assert_eq!(removed.into_iter().cloned().collect::<Vec<String>>(), expected_removed, "🧰️ and the unfold chip is the only row it takes away");
    for leaf in &leaves {
        assert!(expected_added.iter().any(|id| id.ends_with(&format!(".{leaf}"))), "🧰️ every published row is tailed by React's own element id for that utility: {leaf}");
    }
}

/// 🧰️ **The rail-routing law.** A utility row is painted INSIDE a world pane's rect, so — like the
/// pane chips before it — a press on one only reaches the shell if the ownership predicate claims its
/// id. It carries the `framework.utility.` routing namespace for exactly that reason; without it every
/// press on `Transform`/`Brush` was handed to `enqueue_world3d_event` and the utility never armed
/// (`📓️w12d-pane-chip-ids-and-projection-toggle.md` §3).
#[test]
fn a_pane_utility_row_is_claimed_by_the_shell_and_not_by_the_world_under_it() {
    let rect = Rect::new(10.0, 10.0, 80.0, 24.0);
    for (control_id, kind) in
        [(format!("{WINDOW_UTILITY_RAIL_PARENT}toggle.4:panebrush"), HitKind::Toggle), (format!("{WINDOW_UTILITY_RAIL_PARENT}button.4:paneundo"), HitKind::Button), (format!("{WINDOW_UTILITY_RAIL_PARENT}collection.4:panegroup"), HitKind::Button)]
    {
        let hit = HitTarget { rect, event: None, control_id: Some(control_id.clone()), kind, drag_axis: None, drag_data: None };
        assert!(pointer_press_belongs_to_shell_chrome(Some(&hit)), "🧰️ {control_id} is chrome, not surface");
    }
    let world = HitTarget { rect, event: None, control_id: Some("pane-top".into()), kind: HitKind::World3d, drag_axis: None, drag_data: None };
    assert!(!pointer_press_belongs_to_shell_chrome(Some(&world)), "🌍️ and the surface under the rail still owns its own presses");
}

/// 🪪️ **The window-control law.** Neither renderer publishes a window control GROUP in this shell: the
/// dock hands its windows no `onClose`/`onMaximize`/`onOpenInNewWindow` (focus and close live on the
/// dock TAB), and React mints the group only when it carries a control — so
/// `framework.window.<segment>.windowControls` names nothing on either side.
///
/// 🩸️ React used to mint it unconditionally from `showControls`, publishing an empty 2px-wide box in
/// every DOM census (`🗑️generated/w11a-parity-run-14/steps.json` step `pane-chip-windowcontrols`,
/// `rect: [524, 65, 2, 16]`) that a canvas renderer could only ever report as `absent`. The prop is
/// gone (`🪟️Window/🟦️.tsx:270`).
#[test]
fn no_window_publishes_an_empty_window_control_group() {
    let fixture = pane_fixture();
    let controls = &fixture["windowControls"];
    assert!(!controls["publishedInShell"].as_bool().expect("fixture window-control rule"), "🪪️ the fixture states the OS shell mints no window control group");
    let group = controls["controlId"].as_str().expect("fixture window-control id").replace("{windowSegment}", "paneTop");
    let theme = Theme::light();
    let window = Rect::new(0.0, 0.0, 800.0, 600.0);
    let mut shell = split_pane_shell();
    let mut draw = DrawList::default();
    let mut atlas = FontAtlas::builtin();
    let icons = IconAtlas::default();
    let mut input = InputState::<ActionDescriptor>::default();
    let mut cursor = ShellChromeChildCursor::default();
    for _ in 0..4096 {
        if OverlaysViewCtx::of(&mut shell).paint_window_pane_chips_step(&mut cursor, &mut draw, &mut atlas, &icons, &mut input, &theme, "pane-top", window) {
            break;
        }
    }
    let ids: Vec<String> = shell.input.pane_overlay_hits.iter().filter_map(|hit| hit.control_id.clone()).chain(input.staged_hits().iter().filter_map(|hit| hit.control_id.clone())).collect();
    assert!(!ids.iter().any(|id| id.contains(".windowControls")), "🪪️ a pane publishes no window control row: {ids:?}");
    assert_eq!(shell.dock.window_pane_chip_target(&group, &shell.docs), None, "🪪️ and the group id resolves to no pane chip either");
    for item in controls["items"].as_array().expect("fixture window-control items") {
        let id = format!("{group}.{}", item.as_str().expect("window control item"));
        assert_eq!(shell.dock.window_pane_chip_target(&id, &shell.docs), None, "🪪️ {id} is a window control, never a pane chip");
    }
}

/// 🧭️ The same owner matrix drives native invocation and browser diagnostics.
#[test]
fn action_invocation_requires_the_addressed_window_owner() {
    use semio_framework::{ActionDefinition, ActionKind, WindowKinds};
    let mut shell = split_pane_shell();
    let session = shell.docs.session.as_mut().unwrap();
    let action = |id: &str| ActionDefinition::new_catalog(id, semio_ui_locale::LocalizedLabel::data(id), ActionKind::View);
    let kind = |id: &str, verb: &str| {
        let mut kind = session.app.window_kinds.first().clone();
        kind.id = id.into();
        kind.actions = vec![action(verb)];
        kind
    };
    session.app.window_kinds = WindowKinds::try_from(vec![kind("generation3d-generations", "addGeneration"), kind("procedural-main", "nodeGraphEdit")]).unwrap();
    let cases: Value = serde_json::from_str(include_str!("../../../../🧪️tests/📖️procedural-descriptors/dispatch.cases.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let id = row["action"].as_str().unwrap();
        let target = row["target"].as_str().unwrap();
        session.app.actions = vec![action(id)];
        session.view_state.window_instances = vec![semio_framework::ViewWindowInstance { id: "secondary".into(), window_kind_id: target.into() }];
        let descriptor = ActionDescriptor {
            controller_id: session.app.controller_id.clone(),
            action: id.into(),
            args: semio_renderer_wgpu_host_base::action_args_json!({ "windowId": "secondary" }),
        };
        let result = shell.prefs.session_action_invocation(session, &descriptor, &session.view_state);
        assert_eq!(result.is_ok(), row["allowed"].as_bool().unwrap(), "{row}");
        if let Ok(invocation) = result {
            assert_eq!(invocation.address.window_instance_id, "secondary");
            assert_eq!(invocation.address.window_kind_id, target);
        }
    }
}

/// 🪟️ A staged action on the second instance of a kind reaches dispatch even with focus on its sibling.
#[test]
fn staged_action_uses_its_pane_instance() {
    let mut shell = actions_shell();
    shell.plugins.plugins.clear();
    let result = semio_framework_async::block_on(ActionsCtx::of(&mut shell).execute_staged_action("pane-perspective", "addObjectKind"));
    assert_eq!(result.unwrap_err(), "action program missing");
}

#[test]
fn fixed_stage_without_native_frontier_is_refused_and_refresh_is_allowed() {
    use semio_framework::{ActionDefinition, ActionKind};
    let mut shell = split_pane_shell();
    let owner = shell.docs.session.clone().unwrap();
    let view = SessionCtx::of(&mut shell).live_view_state(&owner);
    let session = shell.docs.session.as_mut().unwrap();
    let mut action = ActionDefinition::new_catalog("fixedStage", semio_ui_locale::LocalizedLabel::data("Stage"), ActionKind::View).with_staging("framework.action.form");
    for (policy, accepted) in [("fixed", false), ("refresh", true)] {
        action.staging.as_mut().unwrap().revision_policy = Some(serde_json::from_value(serde_json::json!(policy)).unwrap());
        session.app.actions = vec![action.clone()];
        session.app.window_kinds.first_mut().actions = vec![action.clone()];
        let descriptor = ActionDescriptor { controller_id: session.app.controller_id.clone(), action: action.id.clone(), args: None };
        assert_eq!(shell.prefs.session_action_invocation(session, &descriptor, &view).is_ok(), accepted);
    }
}

#[test]
fn effect_switches_require_the_emitting_instance_and_window_roster() {
    use semio_framework::kernel::Effect;
    let fixture: Value = serde_json::from_str(include_str!("../../🧰️utility-assignment/🧪️tests/🧫️fixtures/effect-owners.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let mut shell = split_pane_shell();
        let window = row[4].as_str().unwrap();
        if let Some(initial) = row[8].as_str() {
            shell.windows.set_active_utility(window, Some(initial), &mut shell.chrome, &mut shell.docs);
        }
        let owner = (row[0].as_str().unwrap().to_owned(), row[1].as_u64().unwrap() as u32);
        WindowActionsCtx::of(&mut shell).queue_owned_host_effects(row[2].as_str().unwrap(), vec![
            Effect::SetActiveTool { tool_id: row[3].as_str().unwrap().into() },
            Effect::SetActiveUtility { window_id: window.into(), utility_id: row[5].as_str().unwrap().into() },
        ], Some(owner));
        assert_eq!(shell.docs.session.as_ref().unwrap().view_state.active_tool_id.as_deref(), row[6].as_str(), "{row}");
        assert_eq!(shell.windows.active_utility_for_window(window), row[7].as_str(), "{row}");
    }
}

#[test]
fn dock_admits_initial_utility_once_and_preserves_a_clear() {
    let mut shell = split_pane_shell();
    let session = shell.docs.session.as_mut().unwrap();
    let kind = session.app.window_kinds.iter_mut().find(|kind| kind.id == "pane-top").unwrap();
    kind.initial_utility_id = Some("pane.brush".into());
    session.instance_id += 1;
    SessionCtx::of(&mut shell).sync_dock();
    assert_eq!(shell.windows.active_utility_for_window("pane-top"), Some("pane.brush"));
    assert_eq!(shell.windows.active_utility_for_window("pane-perspective"), None);

    shell.windows.set_active_utility("pane-top", None, &mut shell.chrome, &mut shell.docs);
    SessionCtx::of(&mut shell).sync_dock();
    let mut view = shell.docs.session.as_ref().unwrap().view_state.clone();
    view.window_instances = vec![semio_framework::ViewWindowInstance { id: "pane-top".into(), window_kind_id: "pane-top".into() }];
    shell.windows.project_window_utilities(&mut view);
    assert_eq!(view.active_utility_by_window_id.get("pane-top"), Some(&None));
}

#[test]
fn stale_command_rows_cannot_stage_or_collapse_another_form() {
    let mut shell = split_pane_shell();
    let key = "os:os.setLocale";
    shell.commands.expanded_command_id = Some(key.into());
    for (action, args) in [
        ("stageCommandArg", semio_renderer_wgpu_host_base::action_args_json!({ "command": key, "arg": "unknown", "value": "de" })),
        ("stageCommandArg", semio_renderer_wgpu_host_base::action_args_json!({ "command": "missing", "arg": "locale", "value": "de" })),
        ("executeStagedCommand", semio_renderer_wgpu_host_base::action_args_json!({ "value": "missing" })),
    ] {
        let descriptor = ActionDescriptor { controller_id: "framework".into(), action: action.into(), args };
        semio_framework_async::block_on(ActionsCtx::of(&mut shell).dispatch_action(descriptor)).unwrap();
    }
    assert!(shell.commands.staged_command_args.is_empty());
    assert_eq!(shell.commands.expanded_command_id.as_deref(), Some(key));
}

/// 🧰️ A hosted utility chord belongs to its focused pane and preserves its sibling.
#[test]
fn hosted_sibling_utility_chords_use_the_hosted_roster() {
    let mut shell = split_pane_shell();
    let mut guest = shell.docs.session.as_ref().unwrap().clone();
    guest.instance_id += 1;
    guest.view_state.window_instances = ["guest::first", "guest::second"].into_iter().map(|id| semio_framework::ViewWindowInstance { id: id.into(), window_kind_id: "main".into() }).collect();
    guest.view_state.window_id = Some("guest::first".into());
    guest.view_state.focused_window_id = Some("guest::first".into());
    let controller = guest.app.controller_id.clone();
    shell.plugins.space_mode = true;
    shell.docs.replace_spawned_session(Some(guest));
    for id in ["guest::first", "guest::second"] {
        shell.windows.window_control_mounts.admit(id);
        shell.windows.admit_window_utility(id, || None);
    }
    let descriptor = || ActionDescriptor { controller_id: controller.clone(), action: semio_framework::SET_ACTIVE_UTILITY_ACTION_ID.into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "utilityId": "pane.brush" }) };
    shell.windows.active_window_id = Some("guest::first".into());
    assert!(semio_framework_async::block_on(PointerCtx::of(&mut shell).dispatch_app_keybinding(descriptor())).is_err());
    assert_eq!(shell.windows.active_utility_for_window("guest::first"), Some("pane.brush"));
    assert_eq!(shell.windows.active_utility_for_window("guest::second"), None);
    shell.windows.active_window_id = Some("guest::second".into());
    assert!(semio_framework_async::block_on(PointerCtx::of(&mut shell).dispatch_app_keybinding(descriptor())).is_err());
    assert_eq!(shell.windows.active_utility_for_window("guest::first"), Some("pane.brush"));
    assert_eq!(shell.windows.active_utility_for_window("guest::second"), Some("pane.brush"));
    assert!(semio_framework_async::block_on(PointerCtx::of(&mut shell).dispatch_app_keybinding(descriptor())).unwrap());
}

/// 🎫️ Windowless Open is bound to the exact issued session, including same-ID replacement.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_open_session_witness_tracks_exact_primary_and_hosted_incarnations() {
    let mut shell = split_pane_shell();
    let primary = shell.docs.session.clone().expect("primary fixture");
    shell.docs.replace_session(Some(primary.clone()));
    let old = shell.docs.capture_native_session(&primary.plugin_id, primary.instance_id, &primary.app.id).expect("primary witness");
    assert!(old.is_live());
    assert!(shell.docs.capture_native_session(&primary.plugin_id, primary.instance_id + 1, &primary.app.id).is_none());
    let mut hosted = primary.clone();
    hosted.instance_id += 1;
    shell.docs.replace_spawned_session(Some(hosted.clone()));
    let other = shell.docs.capture_native_session(&hosted.plugin_id, hosted.instance_id, &hosted.app.id).expect("hosted witness");
    shell.docs.replace_session(Some(primary.clone()));
    let replacement = shell.docs.capture_native_session(&primary.plugin_id, primary.instance_id, &primary.app.id).expect("new incarnation");
    assert!(!old.is_live() && replacement.is_live() && other.is_live());
    shell.docs.replace_spawned_session(Some(primary.clone()));
    assert!(!other.is_live());
    assert!(shell.docs.capture_native_session(&primary.plugin_id, primary.instance_id, &primary.app.id).is_none(), "ambiguous owners must be refused");
    shell.docs.replace_spawned_session(None);
    assert!(replacement.is_live());
    shell.docs.replace_session(None);
    assert!(!replacement.is_live());
}
