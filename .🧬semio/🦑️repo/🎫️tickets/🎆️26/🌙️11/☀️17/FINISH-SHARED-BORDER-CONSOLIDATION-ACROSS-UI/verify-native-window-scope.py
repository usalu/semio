"""🪟 Check the native window action gate and command resolution without GPU initialization."""
import json
import subprocess
import sys
from pathlib import Path


def main():
    fixture = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    native = Path(sys.argv[2]).read_text(encoding="utf-8")
    manifest = Path(sys.argv[3]).read_text(encoding="utf-8")
    output = Path(sys.argv[4])
    action = native[native.index("    pub fn session_action_invocation"):].split("\n\n", 1)[0]
    command = manifest[manifest.index("pub fn resolve_declared_command_address("):manifest.index("//#endregion 🔖️action-args")]
    source = """
#![allow(dead_code)]
pub struct ActionInvocation { address: ActionAddress }
struct ActionAddress { window_instance_id: String, window_kind_id: String }
struct ActionDescriptor { action: String }
struct WindowInstance { id: String, window_kind_id: String }
struct ViewModel { window_instances: Vec<WindowInstance> }
pub struct AppDefinition { id: String, actions: Vec<Declaration>, window_kinds: Vec<Window>, modes: Vec<Mode>, commands: Vec<Declaration> }
pub struct Declaration { id: String, staging: Option<Staging> }
struct Mode { id: String, commands: Vec<Declaration> }
pub struct Window { id: String, actions: Vec<Declaration> }
struct Staging;
impl Staging { fn requires_fixed_revision(&self) -> bool { false } }
struct ActiveSession { app: AppDefinition }
mod semio_framework {
    pub mod manifest { pub use crate::ActionInvocation; }
    pub fn window_kind_actions<'a>(app: &'a crate::AppDefinition, kind: &'a crate::Window) -> Vec<&'a crate::Declaration> {
        kind.actions.iter().chain(app.actions.iter()).collect()
    }
}
mod semio_framework_manifest_address {
    pub struct CommandAddress { pub owner: CommandOwnerAddress, pub command_id: String }
    pub enum CommandOwnerAddress {
        App { plugin_id: String, app_id: String },
        Mode { plugin_id: String, app_id: String, mode_id: String },
    }
}
struct Prefs;
impl Prefs {
    fn session_surface_invocation(&self, session: &ActiveSession, _: &ActionDescriptor, view: &ViewModel) -> Result<ActionInvocation, String> {
        let address = view.window_instances.first().map(|window| ActionAddress { window_kind_id: window.window_kind_id.clone(), window_instance_id: window.id.clone() })
            .unwrap_or_else(|| ActionAddress { window_kind_id: session.app.window_kinds[0].id.clone(), window_instance_id: session.app.window_kinds[0].id.clone() });
        Ok(ActionInvocation { address })
    }
"""
    tests = """
fn verify(canvas: &str, list: &str, focused: Option<&str>, verb: &str, explicit: bool, expected: &str) {
    let declaration = || Declaration { id: verb.into(), staging: None };
    let app = AppDefinition {
        id: "editor".into(), actions: vec![], modes: vec![], commands: vec![declaration()],
        window_kinds: vec![Window { id: canvas.into(), actions: vec![declaration()] }, Window { id: list.into(), actions: vec![] }],
    };
    let session = ActiveSession { app };
    let view = ViewModel { window_instances: focused.map(|kind| WindowInstance {
        id: format!("{kind}-instance"), window_kind_id: kind.into(),
    }).into_iter().collect() };
    let request = ActionDescriptor { action: verb.into() };
    let actual = if explicit || resolve_declared_command_address("plugin", &session.app, None, verb).is_some() {
        "command"
    } else if Prefs.session_action_invocation(&session, &request, &view).is_ok() {
        "action"
    } else {
        "refused"
    };
    assert_eq!(actual, expected, "{focused:?}, explicit: {explicit}");
}
fn main() {
"""
    canvas, sidebar = map(json.dumps, fixture["windowKinds"])
    calls = []
    for row in fixture["cases"]:
        focus = "None" if row["windowKind"] is None else f'Some({json.dumps(row["windowKind"])})'
        calls.append("    verify(" + ", ".join((
            canvas, sidebar, focus, json.dumps(fixture["actionId"]), str(row["explicitCommand"]).lower(),
            json.dumps(row["route"]),
        )) + ");")
    source += action + "\n}\n" + command + "\n" + tests + "\n".join(calls)
    source += '\n    println!("Native action gate verified ' + str(len(calls)) + ' scenarios");\n}\n'
    rust = output / "native-window-scope.rs"
    binary = output / ("native-window-scope.exe" if sys.platform == "win32" else "native-window-scope")
    rust.write_text(source, encoding="utf-8")
    subprocess.run(["rustc", "--edition=2021", str(rust), "-o", str(binary)], check=True)
    subprocess.run([str(binary.resolve())], check=True)


if __name__ == "__main__":
    main()
