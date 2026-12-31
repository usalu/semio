"""🧮️ Compare the native command owner selector against a SQLite join."""
import json
from pathlib import Path
import re
import sqlite3
import subprocess

elements = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements")
fixture = elements / (
    "🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️dispatch-target-and-view-state/"
    "🧪️tests/command-program.json"
)
source = elements / "🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📄️docs/🧩️session-and-topology/🦀️.rs"
selector = re.search(r"    pub fn command_session[^\n]*\n.*?\n    }", source.read_text(), re.DOTALL).group()
cases = json.loads(fixture.read_text())["cases"]
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE mounts (pane TEXT, app TEXT, default_rank INTEGER)")
    checks = []
    for case in cases:
        db.execute("DELETE FROM mounts")
        db.executemany("INSERT INTO mounts VALUES (?, ?, ?)", [
            ("primary", "editor", 0), ("detached", "editor" if case["shared"] else "other", 1)
        ])
        result = db.execute("""
            SELECT pane FROM mounts WHERE app = 'editor'
            ORDER BY pane IS NOT COALESCE(:window, :focus), default_rank LIMIT 1
        """, case).fetchone()[0]
        assert result == case["owner"], case
        context = case["window"] or case["focus"]
        hint = {None: "None", "primary": "docs.session.as_ref()", "detached": "docs.spawned_session.as_ref()"}[context]
        fallback = "" if case["window"] else ".or_else(|| docs.command_session(&owner, None, &plugins))"
        child = "editor" if case["shared"] else "other"
        checks.append(
            f'let docs = DocumentState {{ session: Some(mount("primary", "editor")), spawned_session: Some(mount("detached", "{child}")) }};'
            f'assert_eq!(docs.command_session(&owner, {hint}, &plugins){fallback}.unwrap().view_state.window_instances[0].id, "{result}");'
        )

stub = """
mod semio_framework {
    pub mod manifest {
        #[allow(dead_code)]
        pub enum CommandOwnerAddress {
            Os, Plugin { plugin_id: String }, App { plugin_id: String, app_id: String },
            Mode { plugin_id: String, app_id: String }
        }
    }
}
use semio_framework::manifest::CommandOwnerAddress;
struct PluginState { space_mode: bool }
struct App { id: String }
struct Window { id: String }
struct View { window_instances: Vec<Window> }
struct ActiveSession { app: App, plugin_id: String, view_state: View }
struct DocumentState { session: Option<ActiveSession>, spawned_session: Option<ActiveSession> }
fn mount(pane: &str, app: &str) -> ActiveSession {
    ActiveSession {
        app: App { id: app.into() }, plugin_id: "plugin".into(),
        view_state: View { window_instances: vec![Window { id: pane.into() }] }
    }
}
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
harness = generated / "palette-command-owner.rs"
harness.write_text(
    stub + "impl DocumentState {\n" + selector + "\n}\n"
    'fn main() { let owner = CommandOwnerAddress::App { plugin_id: "plugin".into(), app_id: "editor".into() };'
    'let plugins = PluginState { space_mode: true };' + "\n".join(checks) + "}"
)
executable = generated / "palette-command-owner-check"
subprocess.run(["rustc", "--edition=2024", "-o", str(executable), str(harness)], check=True)
subprocess.run([str(executable)], check=True)
print(f"{len(cases)} native command owner decisions matched SQLite")
