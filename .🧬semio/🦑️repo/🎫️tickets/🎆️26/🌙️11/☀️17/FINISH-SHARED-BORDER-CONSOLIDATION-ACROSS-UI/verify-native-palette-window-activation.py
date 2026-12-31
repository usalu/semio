"""🎯 Check captured palette and menu addresses against independent owner selection."""
import json
import sqlite3
import subprocess
import sys
from pathlib import Path

ticket = Path(__file__).parent
staging = Path(sys.argv[1])
menu = (staging / "📄️docs/🍔️menu-bar/🦀️.rs").read_text(encoding="utf-8")
docs = (staging / "📄️docs/🧩️session-and-topology/🦀️.rs").read_text(encoding="utf-8")


def extract(source, start):
    """✂️ Take a complete production function."""
    first = source.index(start)
    return source[first:source.index("\n\n", first)]


rust = """
use std::collections::BTreeMap;

#[macro_export]
macro_rules! action_args_json {
    ({ $($key:literal : $value:expr),+ $(,)? }) => {
        Some(BTreeMap::from([$(($key.into(), DslValue::from($value.clone()))),+]))
    };
}
mod semio_renderer_wgpu_host_base { pub use crate::action_args_json; }
mod semio_framework {
    pub const FOCUS_WINDOW_ACTION_ID: &str = "focusWindow";
    pub const FOCUS_WINDOW_ARG_KIND: &str = "windowKindId";
}
const SHELL_MENU_CONTROLLER_ID: &str = "shell.menu";

enum DslValue { Text(String), Number(u32) }
impl From<&str> for DslValue { fn from(value: &str) -> Self { Self::Text(value.into()) } }
impl From<String> for DslValue { fn from(value: String) -> Self { Self::Text(value) } }
impl From<u32> for DslValue { fn from(value: u32) -> Self { Self::Number(value) } }
impl DslValue {
    fn as_str(&self) -> Option<&str> { match self { Self::Text(value) => Some(value), _ => None } }
    fn as_f64(&self) -> Option<f64> { match self { Self::Number(value) => Some(f64::from(*value)), _ => None } }
}
struct ActionDescriptor { controller_id: String, action: String, args: Option<BTreeMap<String, DslValue>> }
struct App { id: String, controller_id: String }
struct ActiveSession { plugin_id: String, app: App, instance_id: u32 }
struct DocumentState { session: Option<ActiveSession>, spawned_session: Option<ActiveSession> }
struct PluginState { space_mode: bool }
"""
rust += extract(menu, "pub fn window_focus_descriptor") + "\nimpl DocumentState {\n"
rust += extract(menu, "    pub fn window_focus_activation") + "\n"
for method in ("activation_owner", "is_primary_session"):
    rust += extract(docs, f"    pub fn {method}") + "\n"
rust += """
}

fn check(origin: &str, live: &str, expected: Option<u32>) {
    let active = |id, app: &str| ActiveSession { plugin_id: "editor".into(), app: App { id: app.into(), controller_id: "shared".into() }, instance_id: id };
    let captured = if origin == "guest" { active(2, "guest") } else { active(1, "home") };
    let descriptor = window_focus_descriptor(&captured, "preview");
    assert_eq!(descriptor.controller_id, SHELL_MENU_CONTROLLER_ID);
    let docs = DocumentState {
        session: Some(active(if live == "duplicate-address" { 2 } else { 1 }, "home")),
        spawned_session: (live != "closed").then(|| active(if live == "replaced-instance" { 3 } else { 2 }, if live == "replaced-app" { "new" } else { "guest" })),
    };
    let result = docs.window_focus_activation(&descriptor, &PluginState { space_mode: live != "standalone" });
    assert_eq!(result.as_ref().map(|(_, (_, id))| *id), expected);
    if let Some((action, (plugin, _))) = result {
        assert_eq!(plugin, "editor");
        assert_eq!(action.controller_id, "shared");
        assert_eq!(action.action, "focusWindow");
        let args = action.args.unwrap();
        assert_eq!(args.len(), 1);
        assert_eq!(args["windowKindId"].as_str(), Some("preview"));
    }
}
fn main() {
"""

cases = json.loads((ticket / "native-palette-window-activation-cases.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    for row in cases:
        expected = db.execute("""
            with mounts(instance, app, hosted) as (
                select iif(:live = 'duplicate-address', 2, 1), 'home', 0
                union all select iif(:live = 'replaced-instance', 3, 2), iif(:live = 'replaced-app', 'new', 'guest'), 1
                where :live <> 'closed'
            ), candidates as (
                select * from mounts where instance = iif(:origin = 'guest', 2, 1)
            )
            select instance from candidates where (select count(*) from candidates) = 1
                and app = :origin and (hosted = 0 or :live <> 'standalone')
        """, row).fetchone()
        assert (expected[0] if expected else None) == row["expected"]
        result = "None" if expected is None else f"Some({expected[0]})"
        rust += f"check({json.dumps(row['origin'])}, {json.dumps(row['live'])}, {result});\n"

output = ticket / "🗑️generated"
output.mkdir(exist_ok=True)
fixture = output / "native-palette-window-activation.rs"
program = output / "native-palette-window-activation"
fixture.write_text(rust + "}\n", encoding="utf-8")
subprocess.run(["rustc", "--edition=2024", "-o", str(program), str(fixture)], check=True)
subprocess.run([str(program)], check=True)
print(f"Rust and SQLite agreed on {len(cases)} captured focus addresses")
