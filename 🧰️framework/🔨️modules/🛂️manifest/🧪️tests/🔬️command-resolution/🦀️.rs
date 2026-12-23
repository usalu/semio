//! 🧲️ The command resolution rule, driven by the language-agnostic `🧫️fixtures/🧭️command-resolution.json` every implementation answers — the TypeScript twin `resolveProgramCommandAddressV1` reads the SAME rows.

use super::*;
use crate::testkit::app_with;
use semio_framework_manifest_actions::{ActionDefinition, ActionKind, CommandDefinition};
use semio_framework_manifest_address::CommandOwnerAddress;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Fixture {
    #[allow(dead_code)]
    why: String,
    plugin_id: String,
    app: FixtureApp,
    #[allow(dead_code)]
    plugin_commands: Vec<String>,
    cases: Vec<Case>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FixtureApp {
    id: String,
    actions: Vec<String>,
    window_kind_actions: Vec<String>,
    commands: Vec<String>,
    modes: Vec<FixtureMode>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FixtureMode {
    id: String,
    commands: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Case {
    name: String,
    id: String,
    active_mode_id: Option<String>,
    expected: Option<serde_json::Value>,
}

fn command(id: &str) -> CommandDefinition {
    CommandDefinition::new_catalog(id, LocalizedLabel::data(id), "document", ActionKind::Mutation)
}

fn encoded(address: Option<semio_framework_manifest_address::CommandAddress>) -> Option<serde_json::Value> {
    address.map(|address| {
        let owner = match address.owner {
            CommandOwnerAddress::Plugin { plugin_id } => serde_json::json!({ "plugin": { "pluginId": plugin_id } }),
            CommandOwnerAddress::App { plugin_id, app_id } => serde_json::json!({ "app": { "pluginId": plugin_id, "appId": app_id } }),
            CommandOwnerAddress::Mode { plugin_id, app_id, mode_id } => serde_json::json!({ "mode": { "pluginId": plugin_id, "appId": app_id, "modeId": mode_id } }),
            CommandOwnerAddress::Os => serde_json::json!("os"),
        };
        serde_json::json!({ "owner": owner, "commandId": address.command_id })
    })
}

#[semio_framework_async_macros::async_test]
async fn every_row_of_the_command_resolution_fixture_resolves_identically() {
    let fixture: Fixture = serde_json::from_str(include_str!("../🧫️fixtures/🧭️command-resolution.json")).expect("the command-resolution fixture must parse");
    let window_actions: Vec<ActionDefinition> = fixture.app.window_kind_actions.iter().map(|id| ActionDefinition::new_catalog(id, LocalizedLabel::data(id), ActionKind::View)).collect();
    let mut app = app_with(window_actions, vec![]).await;
    app.id = fixture.app.id.clone();
    app.actions = fixture.app.actions.iter().map(|id| ActionDefinition::new_catalog(id, LocalizedLabel::data(id), ActionKind::Mutation)).collect();
    app.commands = fixture.app.commands.iter().map(|id| command(id)).collect();
    let mut modes = fixture.app.modes.iter().map(|mode| crate::ModeDefinition { id: mode.id.clone(), label: LocalizedLabel::data(&mode.id), icon_id: "pencil".into(), tools: Vec::new(), layout_id: None, commands: mode.commands.iter().map(|id| command(id)).collect() }).collect::<Vec<_>>();
    let first = modes.remove(0);
    app.modes = Modes::new(first, modes);
    for case in &fixture.cases {
        let answered = resolve_declared_command_address(&fixture.plugin_id, &app, case.active_mode_id.as_deref(), &case.id);
        assert_eq!(encoded(answered), case.expected, "{}", case.name);
    }
}

/// 🫥️ Only an argument a person can enter opens the staged form; the twin of the React `actionRequiresStagedForm` law.
#[test]
fn only_a_shown_argument_opens_the_staged_form() {
    use semio_framework_manifest_arg_schema::ActionArgDef;
    let shown = ActionArgDef::text("name", LocalizedLabel::native("Name", "Name")).required();
    let hidden = ActionArgDef::text("id", LocalizedLabel::native("Id", "Id")).required().hidden();
    assert!(!args_require_staged_form(&[]));
    assert!(!args_require_staged_form(std::slice::from_ref(&hidden)));
    assert!(args_require_staged_form(&[hidden, shown]));
}
