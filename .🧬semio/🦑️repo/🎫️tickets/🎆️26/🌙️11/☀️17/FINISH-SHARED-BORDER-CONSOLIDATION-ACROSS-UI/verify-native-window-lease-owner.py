"""🪟 Verify production native witness ownership with a SQLite oracle."""
import json, sqlite3, subprocess, sys
from pathlib import Path
ticket = Path(__file__).parent
component = Path(sys.argv[1]).read_text()
start = component.index("    pub fn capture_native_window(")
body = component[start:component.index("\n\n", start)]
rust = """
#![allow(dead_code)]
extern crate self as semio_framework;
extern crate self as semio_renderer_wgpu_program_bridge;
use std::collections::BTreeMap;
struct Window { id: String }
struct ViewModel { window_instances: Vec<Window> }
struct App { id: String }
struct Session { plugin_id: String, instance_id: u32, app: App, view_state: ViewModel }
struct NativeWindowRegistry;
struct NativeWindowWitness;
impl NativeWindowRegistry {
    fn issue(&self, _: &str, _: u32, _: &str, _: &str) -> Option<NativeWindowWitness> { Some(NativeWindowWitness) }
}
struct DocumentState { session: Option<Session>, spawned_session: Option<Session>, window_ui: BTreeMap<String, ()>, native_window_registry: NativeWindowRegistry }
impl DocumentState {
""" + body + """
}
fn check(owner: &str, window: &str, in_view: bool, body: bool, expected: bool) {
    let entry = |id: &str| Window { id: id.into() };
    let session = |plugin: &str, instance, ids: &[&str]| Session { plugin_id: plugin.into(), instance_id: instance, app: App { id: "editor".into() }, view_state: ViewModel { window_instances: ids.iter().map(|id| entry(id)).collect() } };
    let docs = DocumentState { session: Some(session("primary", 1, &["primary-pane"])), spawned_session: Some(session("guest", 2, &["hosted-a", "hosted-b"])), window_ui: body.then_some((window.into(), ())).into_iter().collect(), native_window_registry: NativeWindowRegistry };
    let view = ViewModel { window_instances: if in_view { vec![entry(window)] } else { vec![] } };
    let instance = if owner == "primary" { 1 } else { 2 };
    assert_eq!(docs.capture_native_window(owner, instance, "editor", &view, window).is_some(), expected);
}
fn main() {
"""
cases = json.loads((ticket / "native-window-lease-owner-cases.json").read_text())
with sqlite3.connect(":memory:") as db:
    db.execute("create table owners (window text, owner text)")
    db.executemany("insert into owners values (?,?)", [("primary-pane","primary"),("hosted-a","guest"),("hosted-b","guest")])
    for case in cases:
        row = db.execute("select exists(select 1 from owners where window=? and owner=?)", (case["window"],case["owner"])).fetchone()[0]
        expected = bool(row and case["inView"] and case["body"])
        assert expected == case["expected"]
        rust += "check(" + ", ".join([json.dumps(case["owner"]),json.dumps(case["window"]),str(case["inView"]).lower(),str(case["body"]).lower(),str(expected).lower()]) + ");\n"
rust += f'println!("Rust and SQLite agreed on {len(cases)} window witness cases");\n}}\n'
out = ticket / "🗑️generated"
out.mkdir(exist_ok=True)
src = out / "native-window-lease-owner.rs"
binary = out / ("native-window-lease-owner.exe" if sys.platform == "win32" else "native-window-lease-owner")
src.write_text(rust)
subprocess.run(["rustc", "--edition=2024", "-o", str(binary), str(src)], check=True)
subprocess.run([str(binary.resolve())], check=True)
