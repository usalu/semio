"""🧹 Verify the deferred close keeps the exact native pane lifetime."""
import json
import sqlite3
import subprocess
import sys
from pathlib import Path

ticket = Path(__file__).parent
staging = Path(sys.argv[1])
baseline = "--baseline" in sys.argv


def source(path):
    """📚 Read one production input or its previously archived form."""
    file = staging / path
    return subprocess.check_output(["git", "show", f"HEAD:{file}"], text=True) if baseline else file.read_text(encoding="utf-8")


def extract(text, start):
    """✂️ Take a complete production definition."""
    first = text.index(start)
    end = "\n" + start[:len(start) - len(start.lstrip())] + "}\n"
    return text[first:text.index(end, first) + len(end)]


mounts = source("🔲️windows/🧬️component/🦀️.rs")
payloads = source("🫧️surfaces/🧬️component/🦀️.rs")
queue = source("🫧️surfaces/🧩️session-and-topology/🦀️.rs")
session = source("🚶️session/⌨️keyboard-and-palette/🦀️.rs")
rust = """
use std::collections::{HashMap, VecDeque};

struct App { id: String, controller_id: String }
struct ActiveSession { plugin_id: String, instance_id: u32, app: App }
struct Docs { session: ActiveSession }
impl Docs {
    fn input_session(&self, _: Option<&str>, _: &Plugins) -> Option<&ActiveSession> { Some(&self.session) }
    fn is_primary_session(&self, _: &ActiveSession) -> bool { true }
}
struct Plugin { plugin_id: String }
struct Plugins { plugins: Vec<Plugin> }
struct Kind { id: String }
struct DockTree { kind: Option<Kind> }
impl DockTree {
    fn window_kind_id(&self, _: &str) -> Option<&str> { self.kind.as_ref().map(|kind| kind.id.as_str()) }
}
struct Dock { dock: DockTree }
impl Dock {
    fn mounted_window<'a>(&'a self, docs: &'a Docs, _: &Plugins, _: &str) -> Option<(&'a ActiveSession, &'a Kind)> {
        Some((&docs.session, self.dock.kind.as_ref()?))
    }
}
struct Windows { window_control_mounts: WindowControlMounts }
struct SessionCtx<'a> { docs: &'a Docs, dock: &'a Dock, plugins: &'a Plugins, windows: &'a Windows }
struct SettleState { deferred_window_closes: VecDeque<DeferredWindowClose> }
type ActionDescriptor = ();
mod semio_framework { pub const HOST_EVENT_KIND_RETIRING: &str = "retiring"; }
mod semio_renderer_wgpu_shell_windows { pub fn window_host_event_action(_: &str, _: &str, _: &str) {} }
mod semio_renderer_wgpu_shell_surfaces { pub use super::DeferredWindowClose; }
"""
rust += "#[derive(Default)]\n" + extract(mounts, "pub struct WindowControlMounts") + "\nimpl WindowControlMounts {\n"
for method in ("get", "admit", "accepts", "retire"):
    rust += extract(mounts, f"    pub fn {method}") + "\n"
rust += "}\n" + extract(payloads, "pub struct DeferredWindowClose") + "\nimpl SettleState {\n"
rust += "const MAX_DEFERRED_WINDOW_CLOSES: usize = 64; fn owe_settle(&mut self) {}\n"
rust += extract(queue, "    pub fn reserve_window_close") + "\n}\nimpl SessionCtx<'_> {\n"
for method in ("capture_dock_window_close", "dock_window_retirement_event"):
    rust += extract(session, f"    pub fn {method}") + "\n"
rust += """
}

fn check(transition: &str, event: bool, queued: usize) {
    let mut docs = Docs { session: ActiveSession { plugin_id: "editor".into(), instance_id: 7, app: App { id: "app".into(), controller_id: "editor".into() } } };
    let mut dock = Dock { dock: DockTree { kind: Some(Kind { id: "canvas".into() }) } };
    let plugins = Plugins { plugins: vec![Plugin { plugin_id: "editor".into() }] };
    let mut windows = Windows { window_control_mounts: WindowControlMounts::default() };
    windows.window_control_mounts.admit("pane");
    let captured = SessionCtx { docs: &docs, dock: &dock, plugins: &plugins, windows: &windows }.capture_dock_window_close("pane", "close").unwrap();
    match transition {
        "reopened" => { windows.window_control_mounts.retire("pane"); windows.window_control_mounts.admit("pane"); }
        "unmounted" => windows.window_control_mounts.retire("pane"),
        "gone" => dock.dock.kind = None,
        "kind" => dock.dock.kind.as_mut().unwrap().id = "list".into(),
        "app" => docs.session.app.id = "new".into(),
        _ => {}
    }
    let context = SessionCtx { docs: &docs, dock: &dock, plugins: &plugins, windows: &windows };
    assert_eq!(context.dock_window_retirement_event(&captured).is_some(), event, "{transition}");
    let mut settle = SettleState { deferred_window_closes: VecDeque::new() };
    assert!(settle.reserve_window_close(captured));
    if let Some(replacement) = context.capture_dock_window_close("pane", "close") {
        assert!(settle.reserve_window_close(replacement));
    }
    assert_eq!(settle.deferred_window_closes.len(), queued, "{transition}");
}
fn main() {
"""

cases = json.loads((ticket / "native-deferred-window-close-cases.json").read_text(encoding="utf-8"))
with sqlite3.connect(":memory:") as db:
    for row in cases:
        event, queued = db.execute("""
            with queue(kind, app, mount) as (
                values ('canvas', 'app', 1)
                union select iif(:transition = 'kind', 'list', 'canvas'), iif(:transition = 'app', 'new', 'app'), iif(:transition = 'reopened', 2, 1)
                where :transition not in ('gone', 'unmounted')
            )
            select :transition = 'unchanged', count(*) from queue
        """, row).fetchone()
        assert (bool(event), queued) == (row["event"], row["queued"])
        rust += f"check({json.dumps(row['transition'])}, {json.dumps(bool(event))}, {queued});\n"

output = ticket / "🗑️generated"
output.mkdir(exist_ok=True)
suffix = "-baseline" if baseline else ""
fixture = output / f"native-deferred-window-close{suffix}.rs"
program = output / f"native-deferred-window-close{suffix}"
fixture.write_text(rust + "}\n", encoding="utf-8")
subprocess.run(["rustc", "--edition=2024", "-Adead_code", "-o", str(program), str(fixture)], check=True)
subprocess.run([str(program)], check=True)
print(f"Rust and SQLite agreed on {len(cases)} deferred close transitions")
