"""🪟️ Compare the native hosted focus dispatcher with the mounted-pane fixture in SQLite."""

import json
import shutil
import sqlite3
import subprocess
import sys
from pathlib import Path

ticket = Path(__file__).parent
staging = Path(sys.argv[1])
fixture = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
hosted = fixture["hosted"]
layout = staging / "🔀️actions/🎬️shell-actions/🎯️dispatch-action/🪟️layouts/🦀️.rs"
dock = staging / "⚓️dock/⌨️keyboard-and-palette/🦀️.rs"
docs = staging / "📄️docs/🧩️session-and-topology/🦀️.rs"


def definition(path, start):
    """✂️ Read one complete neighboring Rust definition from the checked source."""
    source = path.read_text(encoding="utf-8")
    first = source.index(start)
    return source[first:source.index("\n\n", first)]


source = """
#![allow(dead_code)]
extern crate self as semio_framework;
extern crate self as semio_framework_value;
extern crate self as semio_renderer_wgpu_shell_dock;
use std::collections::BTreeMap;
const FOCUS_WINDOW_ACTION_ID: &str = "focusWindow";
const FOCUS_WINDOW_ARG_KIND: &str = "windowKindId";
const FOCUS_WINDOW_ARG_FALLBACK: &str = "fallbackWindowKindId";
const WINDOW_FOCUS_REFUSED_CODE: &str = "refused";
const WINDOW_FOCUS_ANNOUNCED_CODE: &str = "raised";
struct DslValue(String);
impl DslValue { fn as_str(&self) -> Option<&str> { Some(&self.0) } }
struct ActionDescriptor { controller_id: String, args: Option<BTreeMap<String, DslValue>> }
struct Label(String);
impl Label { fn resolve(&self, _: (), _: ()) -> &str { &self.0 } }
struct Kind { id: String, label: Label }
struct App { id: String, controller_id: String, window_kinds: Vec<Kind> }
struct WindowInstance { id: String, window_kind_id: String }
struct View { window_instances: Vec<WindowInstance> }
struct ActiveSession { plugin_id: String, instance_id: u32, app: App, view_state: View }
struct DocumentState { session: Option<ActiveSession>, spawned_session: Option<ActiveSession> }
struct PluginState { space_mode: bool }
struct WindowState { active_window_id: Option<String> }
struct Input { accessibility_focused_control_id: Option<String> }
enum UiDirtyScope { Full }
enum WindowKindFocus { Raised { window_id: String }, Opened { window_id: String } }
enum Severity { Warning, Info }
#[derive(Clone, Copy)]
struct Device;
impl Device { fn id(&self) -> &str { "desktop" } fn vocab_key(&self) -> &str { "desktop" } }
struct Prefs { locale_id: String }
impl Prefs { fn active_terminology(&self) {} fn active_locale(&self) {} }
struct Chrome;
impl Chrome { fn show_transient_notice(&mut self, _: String, _: Severity, _: Option<&str>) {} }
fn shell_chrome_string<'a>(key: &'a str, _: bool) -> &'a str { key }
struct Settle;
impl Settle { fn owe_refresh(&mut self, _: UiDirtyScope) {} fn owe_settle(&mut self) {} }
struct Dock;
impl Dock {
    fn resolve_window_kind_for_device(&self, _: &DocumentState, requested: &str, _: Option<&str>, _: Device) -> Option<String> { Some(requested.into()) }
    fn focus_window_of_kind(&mut self, _: &DocumentState, _: &str, _: &mut WindowState, _: &mut Settle) -> Result<WindowKindFocus, String> { panic!("hosted request entered the primary dock"); }
    fn stage_hosted_window(&mut self, _: &DocumentState, session: &ActiveSession, kind: &str) -> Result<WindowKindFocus, String> {
        Ok(match session.view_state.window_instances.iter().find(|window| window.window_kind_id == kind) {
            Some(window) => WindowKindFocus::Raised { window_id: window.id.clone() },
            None => WindowKindFocus::Opened { window_id: format!("hosted::{kind}") },
        })
    }
}
struct ActionsCtx<'a> {
    docs: &'a DocumentState, plugins: &'a PluginState, prefs: Prefs, chrome: Chrome,
    dock: Dock, settle: &'a mut Settle, windows: &'a mut WindowState, input: Input,
}
impl DocumentState {
    fn action_session(&self, _: &ActionDescriptor, _: &PluginState) -> Option<&ActiveSession> { self.session.as_ref() }
"""
for method in ("is_primary_session", "action_session_for_owner"):
    source += definition(docs, f"    pub fn {method}") + "\n"
source += "}\n" + definition(dock, "pub fn resolve_device_window_kind") + """
impl ActionsCtx<'_> {
    fn focus_device(&self) -> Device { Device }
"""
source += definition(layout, "    pub(super) fn framework_focus_window").replace("pub(super) fn", "fn", 1)
source += """
}
fn check(requested: &str, fallback: Option<&str>, expected: bool, mounted: &str, declared: &[&str]) {
    let session = |instance_id| ActiveSession {
        plugin_id: "editor".into(), instance_id,
        app: App { id: "app".into(), controller_id: "editor".into(), window_kinds: declared.iter().map(|id| Kind { id: (*id).into(), label: Label((*id).into()) }).collect() },
        view_state: View { window_instances: vec![WindowInstance { id: "hosted-pane".into(), window_kind_id: mounted.into() }] },
    };
    let docs = DocumentState { session: Some(session(1)), spawned_session: Some(session(2)) };
    let mut windows = WindowState { active_window_id: Some(mounted.into()) };
    let mut settle = Settle;
    let mut context = ActionsCtx {
        docs: &docs, plugins: &PluginState { space_mode: true }, prefs: Prefs { locale_id: "en".into() },
        chrome: Chrome, dock: Dock, settle: &mut settle, windows: &mut windows, input: Input { accessibility_focused_control_id: Some("toolbar".into()) },
    };
    let mut args = BTreeMap::from([(FOCUS_WINDOW_ARG_KIND.into(), DslValue(requested.into()))]);
    if let Some(fallback) = fallback { args.insert(FOCUS_WINDOW_ARG_FALLBACK.into(), DslValue(fallback.into())); }
    let action = ActionDescriptor { controller_id: "editor".into(), args: Some(args) };
    assert!(context.framework_focus_window(&action, Some(("editor", 99))).is_err());
    assert_eq!(context.framework_focus_window(&action, Some(("editor", 2))).is_ok(), expected);
    assert_eq!(context.windows.active_window_id.as_deref(), Some(if expected && requested == mounted { "hosted-pane" } else { mounted }));
    assert_eq!(context.input.accessibility_focused_control_id.is_none(), expected);
}
fn main() {
"""

kinds = [kind["id"] for kind in fixture["windowKinds"]]
with sqlite3.connect(":memory:") as db:
    db.execute("create table declared (kind text)")
    db.executemany("insert into declared values (?)", [(kind,) for kind in kinds])
    for row in hosted["cases"]:
        actual = bool(db.execute("select exists(select 1 from declared where kind=?)",
                                 (row["requested"],)).fetchone()[0])
        assert actual == row["raised"]
        fallback = "None" if row["fallback"] is None else f'Some({json.dumps(row["fallback"])})'
        source += f'check({json.dumps(row["requested"])}, {fallback}, {str(actual).lower()}, {json.dumps(hosted["kind"])}, &{json.dumps(kinds)});\n'
source += f'println!("Rust and SQLite agreed on {len(hosted["cases"])} hosted focus cases");\n}}\n'

output = ticket / "🗑️generated"
output.mkdir(exist_ok=True)
rust = output / "native-hosted-focus.rs"
binary = output / ("native-hosted-focus.exe" if sys.platform == "win32" else "native-hosted-focus")
rust.write_text(source, encoding="utf-8")
rustup = shutil.which("rustup")
rustc = subprocess.check_output([rustup, "which", "rustc"], text=True).strip() if rustup else "rustc"
subprocess.run([rustc, "--edition=2021", str(rust), "-o", str(binary)], check=True)
subprocess.run([str(binary.resolve())], check=True)
