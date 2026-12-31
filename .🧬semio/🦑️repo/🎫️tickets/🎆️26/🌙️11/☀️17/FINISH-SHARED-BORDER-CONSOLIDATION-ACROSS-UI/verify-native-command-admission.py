"""🧪 Run the native command owner gate independently from renderer and GPU initialization."""
import json
import subprocess
import sys
from pathlib import Path


def main():
    fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    native = Path(sys.argv[2]).read_text(encoding="utf-8")
    topology = Path(sys.argv[3]).read_text(encoding="utf-8")
    session = Path(sys.argv[4]).read_text(encoding="utf-8")
    out = Path(sys.argv[5])
    gate = native[native.index("            let owner_plugin_id ="):native.index("            if !semio_framework::manifest::command_host_ingress_available")]
    activation = topology[topology.index("    pub fn activation_owner("):topology.index("    pub(crate) fn tool_owner_key(")].split("    ///")[0]
    same_session = session[session.index("pub fn same_session("):].split("\n\n", 1)[0]
    prelude = """
#![allow(dead_code)]
mod semio_framework {
    #[derive(PartialEq)]
    pub enum ActionKind { Shell, View }
    pub const SAVE_ARTIFACT_FILE_ACTION_ID: &str = "saveArtifactFile";
    pub const OPEN_ARTIFACT_FILE_ACTION_ID: &str = "openArtifactFile";
    pub mod manifest {
        pub const EXPORT_ARTIFACT_DOCUMENT_ACTION_ID: &str = "exportArtifactDocument";
        pub const IMPORT_ARTIFACT_DOCUMENT_ACTION_ID: &str = "importArtifactDocument";
        pub const EXPORT_MEDIA_FILE_ACTION_ID: &str = "exportMediaFile";
        pub const EXPORT_SNAPSHOT_FILE_ACTION_ID: &str = "exportSnapshotFile";
        pub enum CommandOwnerAddress {
            Plugin { plugin_id: String },
            App { plugin_id: String, app_id: String },
            Mode { plugin_id: String, app_id: String, mode_id: String },
            Os,
        }
    }
}
use semio_framework::manifest::CommandOwnerAddress;
#[derive(Clone)]
struct Command { id: String }
#[derive(Clone)]
struct Mode { id: String, commands: Vec<Command> }
#[derive(Clone)]
struct App { id: String, commands: Vec<Command>, modes: Vec<Mode>, default_mode_id: String }
#[derive(Clone)]
struct View { active_mode_id: Option<String> }
#[derive(Clone)]
pub struct ActiveSession { plugin_id: String, instance_id: u32, app: App, view_state: View }
struct Manifest { commands: Vec<Command> }
struct Program { plugin_id: String, manifest: Manifest }
struct Plugins { space_mode: bool, plugins: Vec<Program> }
struct Docs { session: Option<ActiveSession>, spawned_session: Option<ActiveSession> }
struct Context { docs: Docs, plugins: Plugins }
struct Address { owner: CommandOwnerAddress, command_id: String }
struct Invocation { address: Address }
impl Docs {
    fn is_primary_session(&self, live: &ActiveSession) -> bool {
        self.session.as_ref().is_some_and(|session| same_session(session, live))
    }
"""
    cases = []
    for row in fixture["cases"]:
        expected = "Ok(())"
        if row.get("retired"):
            expected = 'Err("command has no mounted app owner".into())'
        elif row["expect"] != "applied":
            expected = 'Err("command is not declared by its owner".into())'
        arguments = [
            json.dumps(row["owner"]), json.dumps(row.get("commandId", fixture["commandId"])), str(row["declared"]).lower(), str(row["foreign"]).lower(),
            str(row.get("foreignApp", False)).lower(), str(row.get("retired", False)).lower(),
            str(row.get("inactiveMode", False)).lower(), str(row.get("switchWhileLoading", False)).lower(), expected,
        ]
        cases.append("  verify(" + ", ".join(arguments) + ");")
    plugin = json.dumps(fixture["pluginId"])
    app = json.dumps(fixture["appId"])
    mode = json.dumps(fixture["activeModeId"])
    tests = """
fn verify(scope: &str, command: &str, declared: bool, foreign: bool, foreign_app: bool, retired: bool, inactive: bool, switch_while_loading: bool, expected: Result<(), String>) {
    let owner_plugin = if foreign { "unrelated" } else { PLUGIN }.to_owned();
    let owner_app = if foreign_app { "another-app" } else { APP }.to_owned();
    let commands = |for_scope| (declared && scope == for_scope).then(|| Command { id: command.into() }).into_iter().collect();
    let target = ActiveSession {
        plugin_id: PLUGIN.into(), instance_id: 7,
        app: App { id: APP.into(), commands: commands("app"), default_mode_id: MODE.into(),
            modes: vec![Mode { id: MODE.into(), commands: commands("mode") }, Mode { id: "browse".into(), commands: vec![] }],
        },
        view_state: View { active_mode_id: Some(if inactive { "browse" } else { MODE }.into()) },
    };
    let mut live = target.clone();
    if retired { live.instance_id += 1; }
    if switch_while_loading { live.view_state.active_mode_id = Some("browse".into()); }
    let ctx = Context {
        docs: Docs { session: Some(live), spawned_session: None },
        plugins: Plugins { space_mode: false, plugins: vec![Program {
            plugin_id: PLUGIN.into(), manifest: Manifest { commands: commands("plugin") },
        }] },
    };
    let owner = match scope {
        "plugin" => CommandOwnerAddress::Plugin { plugin_id: owner_plugin },
        "app" => CommandOwnerAddress::App { plugin_id: owner_plugin, app_id: owner_app },
        "mode" => CommandOwnerAddress::Mode { plugin_id: owner_plugin, app_id: owner_app, mode_id: MODE.into() },
        _ => unreachable!(),
    };
    assert_eq!(ctx.admit(Invocation { address: Address { owner, command_id: command.into() } }, target), expected);
}
"""
    constants = f"const PLUGIN: &str = {plugin};\nconst APP: &str = {app};\nconst MODE: &str = {mode};\n"
    body = prelude + activation + "}\n" + same_session + "\n"
    body += "impl Context { fn admit(&self, invocation: Invocation, session: ActiveSession) -> Result<(), String> {\n"
    body += gate + "let _ = definition; Ok(())\n} }\n" + constants + tests
    if len(sys.argv) > 6:
        transfer_fixture = json.loads(Path(sys.argv[6]).read_text(encoding="utf-8"))
        start = native.index("            if matches!(&invocation.address.owner, semio_framework::manifest::CommandOwnerAddress::App")
        end = native.index("                let args = (!invocation.arguments.is_empty())", start)
        route = native[start:end]
        body += "fn transfer_by_shell(invocation: Invocation, kind: semio_framework::ActionKind) -> bool {\n"
        body += "let shell_command = kind == semio_framework::ActionKind::Shell;\n" + route + "true } else { false }\n}\n"
        for row in transfer_fixture["cases"]:
            command_id = json.dumps(row["commandId"])
            operation = f"Invocation {{ address: Address {{ owner, command_id: {command_id}.into() }} }}"
            cases.append('  let owner = CommandOwnerAddress::App { plugin_id: PLUGIN.into(), app_id: APP.into() };')
            cases.append(f'  assert!(transfer_by_shell({operation}, semio_framework::ActionKind::Shell), "{row["commandId"]}");')
            cases.append('  let owner = CommandOwnerAddress::Plugin { plugin_id: PLUGIN.into() };')
            cases.append(f'  assert!(!transfer_by_shell({operation}, semio_framework::ActionKind::Shell));')
            if row["commandId"] in {"exportMediaFile", "exportSnapshotFile"}:
                cases.append('  let owner = CommandOwnerAddress::App { plugin_id: PLUGIN.into(), app_id: APP.into() };')
                cases.append(f'  assert!(!transfer_by_shell({operation}, semio_framework::ActionKind::View));')
    body += "fn main() {\n" + "\n".join(cases) + '\nprintln!("Native command admission and transfer assertions passed");\n}\n'
    source = out / "native-command-admission.rs"
    binary = out / ("native-command-admission.exe" if sys.platform == "win32" else "native-command-admission")
    source.write_text(body, encoding="utf-8")
    subprocess.run(["rustc", "--edition=2021", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary.resolve())], check=True)


if __name__ == "__main__":
    main()
