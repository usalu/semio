import json
import os
from pathlib import Path
import sqlite3
import subprocess

ticket = Path(__file__).parent.resolve()
root = ticket.parents[6]
os.chdir(root)
engine, = root.glob("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine")
elements = engine / "🧱️elements"
wgpu = elements / "🐚️Shell/🎯️targets/🧊️wgpu/📥️staging"
fixture = json.loads((elements / "🏛️ShellHost/🎯️input-ledger/🧪️tests/tool-activation.json").read_text())


def section(path, start, end):
    source = (wgpu / path).read_text()
    offset = source.index(start)
    return source[offset:source.index(end, offset)]


methods = section("📄️docs/🧩️session-and-topology/🦀️.rs", "    pub fn activation_owner", "    /// 🪟️ Refreshes")
methods = methods[:methods.index("    /// 🎚️ Builds")] + methods[methods.index("    /// 🛠️ Writes"):]
toggle = section("🔲️windows/🧰️window-actions-and-commands/🦀️.rs", "    pub fn resolve_utility_activation", "    }\n") + "    }"
replacement = section("📄️docs/🧬️component/🦀️.rs", "    pub fn replace_session", "    /// 🪟️ Takes")
replacement = "\n".join(line for line in replacement.splitlines() if "native_window_registry" not in line and "#[cfg" not in line)
dispatch = section("🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs", "                let next = WindowState::resolve_utility_activation", "            } else if action.action")
assert 'action_args_json!({ "toolId": next })' in dispatch

database = sqlite3.connect(":memory:")
database.execute("CREATE TABLE tools (owner TEXT PRIMARY KEY, value TEXT, generation INTEGER NOT NULL)")
database.executemany("INSERT INTO tools VALUES (?, NULL, 0)", [(owner,) for owner in fixture["owners"]])
source = """
use std::collections::HashMap;
#[derive(Clone)]
struct Tool { id: String }
#[derive(Clone)]
struct App { id: String, tools: Vec<Tool> }
#[derive(Clone)]
struct View { active_tool_id: Option<String> }
#[derive(Clone)]
struct ActiveSession { plugin_id: String, instance_id: u32, app: App, view_state: View }
struct DocumentState {
    session: Option<ActiveSession>,
    spawned_session: Option<ActiveSession>,
    tool_generations: HashMap<(String, String, u32), u64>,
}
struct UiDirtyScope;
struct WindowState;
impl WindowState { TOGGLE }
impl DocumentState {
    METHODS
    REPLACEMENT
    fn activation_refresh_scope(_: &ActiveSession, _: Option<&str>) -> UiDirtyScope { UiDirtyScope }
}
fn owner(instance_id: u32) -> ActiveSession {
    ActiveSession {
        plugin_id: "same-plugin".into(),
        app: App { id: "same-app".into(), tools: vec![Tool { id: "paintBrush".into() }] },
        instance_id,
        view_state: View { active_tool_id: None },
    }
}
fn main() {
    let mut docs = DocumentState { session: Some(owner(1)), spawned_session: Some(owner(2)), tool_generations: HashMap::new() };
""".replace("METHODS", methods).replace("TOGGLE", toggle).replace("REPLACEMENT", replacement)

for step in fixture["steps"]:
    target = step["owner"]
    prior, generation = database.execute("SELECT value, generation FROM tools WHERE owner = ?", (target,)).fetchone()
    expected = step.get("expectedGeneration", generation)
    request = step["toolId"]
    value, = database.execute(
        "SELECT CASE WHEN ? = 'press' AND ? IS ? THEN NULL ELSE NULLIF(?, '') END",
        (step["kind"], request, prior, request),
    ).fetchone()
    changed = database.execute(
        """UPDATE tools SET generation = generation + (value IS NOT ?), value = ?
           WHERE owner = ? AND generation = ? RETURNING value, generation""",
        (value, value, target, expected),
    ).fetchone()
    assert (changed is not None, *(changed or (prior, generation))) == (step["accepted"], step["value"], step["generation"]), step
    instance = fixture["owners"].index(target) + 1
    expected_value = "None" if step["value"] is None else f'Some("{step["value"]}")'
    source += f"""
    let instance = {instance};
    let session = docs.activation_owner(|session| session.instance_id == instance).unwrap();
    let request = "{request}";
    let next = {"WindowState::resolve_utility_activation(session.view_state.active_tool_id.as_deref(), request, false)" if step["kind"] == "press" else "(!request.is_empty()).then_some(request)"};
    if docs.tool_generation(session) == {expected} {{
        docs.write_active_tool(|session| session.instance_id == instance, next);
    }}
    let session = docs.activation_owner(|session| session.instance_id == instance).unwrap();
    assert_eq!(session.view_state.active_tool_id.as_deref(), {expected_value});
    assert_eq!(docs.tool_generation(session), {step["generation"]});
"""

source += """
    assert_eq!(docs.tool_generation(&owner(1)), 3);
    docs.replace_spawned_session(None);
    assert_eq!(docs.tool_generation(&owner(2)), 0);
    assert_eq!(docs.tool_generation(&owner(1)), 3);
    docs.replace_session(None);
    assert_eq!(docs.tool_generation(&owner(1)), 0);
}
"""
generated = ticket / "🗑️generated"
program = generated / "app_tool_register.rs"
binary = generated / ("app_tool_register.exe" if os.name == "nt" else "app_tool_register")
program.write_text(source)
subprocess.run(["rustc", "--edition=2024", "-o", binary, program], check=True)
subprocess.run([binary], check=True)
print(f"{len(fixture['steps'])} activation steps agree with SQLite, plus primary and detached retirement.")
