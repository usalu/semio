"""🎚 Verify native tool context projection and pending-focus rules in isolation."""
import json
import os
from pathlib import Path
import subprocess

root = Path(__file__).parent
generated = root / "🗑️generated"
generated.mkdir(exist_ok=True)
framework = Path("🧰️framework/🔨️modules")
os_root = Path("🧰️framework/🛍️products/💻️os")
renderer = os_root / "🔨️modules/📺️renderer/🧑‍🎨engine"
staging = renderer / "🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging"
view_model = (framework / "🛂️manifest/🖼️view-model/🦀️.rs").read_text(encoding="utf-8")
pump = (staging / "🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs").read_text(encoding="utf-8")
refresh = (staging / "🪝️window-actions/🧩️session-and-topology/🦀️.rs").read_text(encoding="utf-8")
fixture = json.loads((renderer / "🧪️tests/🫀️settle-pump/tool-measure-focus.json").read_text(encoding="utf-8"))

def method(source, name):
    start = source.index(f" fn {name}(")
    while source[source.index(")", start) + 1:].lstrip().startswith("-> bool;"):
        start = source.index(f" fn {name}(", start + 1)
    end = source.index("\n    }", start) + len("\n    }")
    return "    fn " + source[start + len(" fn "):end]

code = """#![allow(dead_code)]
use std::collections::BTreeMap;
#[derive(Clone)]
struct Window { id: String, window_kind_id: String }
#[derive(Clone)]
struct ViewModel {
    window_id: Option<String>,
    focused_window_id: Option<String>,
    active_window_kind_id: Option<String>,
    active_utility_id: Option<String>,
    window_instances: Vec<Window>,
    active_utility_by_window_id: BTreeMap<String, Option<String>>,
}
impl ViewModel {
""" + "\n".join(method(view_model, name) for name in ("for_panel", "for_focused_window", "for_window_instance")) + """
}
struct WindowState { active_window_id: Option<String>, tool_measures_window_id: Option<String> }
struct App { tools: Vec<&'static str> }
struct Session { app: App }
struct Docs { session: Option<Session> }
impl Docs { fn input_session(&self, _: Option<&str>, _: &()) -> Option<&Session> { self.session.as_ref() } }
struct PointerCtx { windows: WindowState, docs: Docs, plugins: () }
impl PointerCtx {
""" + method(pump, "focused_tool_measures_owed") + """
}
struct ReadAhead { tools: Option<(Option<String>, ())> }
fn stale_tool_reply(primary: bool, read_ahead: ReadAhead, tool_view: &ViewModel) -> bool {
""" + next(line.strip()[3:-2].strip() for line in refresh.splitlines() if "if primary && read_ahead.tools.as_ref()" in line) + """
}
#[test]
fn focused_scope() {
    let ids = [FIRST, SECOND];
    let mut ctx = PointerCtx {
        windows: WindowState { active_window_id: Some(ids[0].into()), tool_measures_window_id: Some(ids[0].into()) },
        docs: Docs { session: Some(Session { app: App { tools: vec!["brush"] } }) }, plugins: (),
    };
    let before = ctx.focused_tool_measures_owed();
    ctx.windows.active_window_id = Some(ids[1].into());
    let switched = ctx.focused_tool_measures_owed();
    ctx.windows.tool_measures_window_id = ctx.windows.active_window_id.clone();
    assert_eq!([before, switched, ctx.focused_tool_measures_owed()], EXPECTED);
    let mut view = ViewModel {
        window_id: Some(ids[0].into()), focused_window_id: Some(ids[1].into()),
        active_window_kind_id: Some("left".into()), active_utility_id: Some("select".into()),
        window_instances: ids.iter().map(|id| Window { id: (*id).into(), window_kind_id: (*id).into() }).collect(),
        active_utility_by_window_id: [(ids[0].into(), Some("select".into())), (ids[1].into(), Some("pan".into()))].into(),
    };
    let current = view.for_focused_window();
    assert_eq!(current.window_id.as_deref(), Some(ids[1]));
    assert_eq!(current.active_utility_id.as_deref(), Some("pan"));
    for (reply, expected) in [(ids[0], true), (ids[1], false)] {
        assert_eq!(stale_tool_reply(true, ReadAhead { tools: Some((Some(reply.into()), ())) }, &current), expected);
    }
    view.focused_window_id = Some("retired".into());
    let retired = view.for_focused_window();
    assert_eq!((retired.window_id, retired.focused_window_id, retired.active_utility_id), (None, None, None));
}
"""
code = code.replace("FIRST", json.dumps(fixture["windows"][0])).replace("SECOND", json.dumps(fixture["windows"][1])).replace("EXPECTED", json.dumps(fixture["needsRefresh"]))
source = generated / "tool-focus-harness.rs"
binary = generated / ("tool-focus-harness.exe" if os.name == "nt" else "tool-focus-harness")
source.write_text(code, encoding="utf-8")
subprocess.run(["rustc", "--edition=2021", "--crate-name", "native_tool_focus", "--test", str(source), "-o", str(binary)], check=True)
subprocess.run([str(binary.resolve())], check=True)
