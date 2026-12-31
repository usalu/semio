import json
import os
from pathlib import Path
import sqlite3
import subprocess

ticket = Path(__file__).parent.resolve()
root = ticket.parents[6]
engine, = root.glob("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine")
elements = engine / "🧱️elements"
wgpu = elements / "🐚️Shell/🎯️targets/🧊️wgpu/📥️staging"
fixture = json.loads((elements / "🏛️ShellHost/🏗️dock-assembly/🧪️tests/tool-dock-projection.json").read_text())


def section(path, start, end):
    source = (wgpu / path).read_text()
    offset = source.index(start)
    return source[offset:source.index(end, offset)]


projection = section("🚶️session/⚓️dock-model-and-measures/🦀️.rs", "pub fn mobile_panel_reconcile_path", "/// 🌳️")
desktop = section("⚓️dock/⚓️dock-model-and-measures/🦀️.rs", "    pub fn default_path", "\n}\n")
desktop_projection = section("🚶️session/⚙️settings-and-dock-persistence/🦀️.rs", "    fn project_desktop_tool_dock", "    /// 🎯️ Completes")
tab_lookup = section("⚓️dock/⚓️dock-model-and-measures/🦀️.rs", "pub fn dock_tab_path", "//#endregion")
target = fixture["moved"]
source = """
use std::collections::HashMap;
const FRAMEWORK_CATEGORY_TOOL_ID: &str = "framework.category.tool";
const FRAMEWORK_TOOL_PANEL_TAB_PREFIX: &str = "tool.";
pub struct DockTabNode { id: String, order: i32, children: Vec<Self> }
#[derive(Clone, Copy, PartialEq)]
enum PanelAnchor { Source = 0, Target = 1 }
impl PanelAnchor {
    const ALL: [Self; 2] = [Self::Source, Self::Target];
    fn as_str(self) -> &'static str { match self { Self::Source => "source", Self::Target => "target" } }
}
struct ShellDock { tabs: [Vec<DockTabNode>; 2] }
impl ShellDock {
    fn tabs(&self, anchor: PanelAnchor) -> &[DockTabNode] { &self.tabs[anchor as usize] }
    fn locate(&self, id: &str) -> Option<(PanelAnchor, Vec<String>)> {
        PanelAnchor::ALL.into_iter().find_map(|anchor| dock_tab_path(self.tabs(anchor), id).map(|path| (anchor, path)))
    }
    DESKTOP
}
struct PanelAnchorState { path: Vec<String>, visible: bool }
impl PanelAnchorState {
    fn active_tab(&self) -> Option<&str> { self.path.last().map(String::as_str) }
}
struct DockState {
    dock_tabs: ShellDock,
    states: [PanelAnchorState; 2],
    dock_collapsed_branches: HashMap<String, bool>,
}
impl DockState {
    fn anchor_state(&self, anchor: PanelAnchor) -> &PanelAnchorState { &self.states[anchor as usize] }
    fn anchor_state_mut(&mut self, anchor: PanelAnchor) -> &mut PanelAnchorState { &mut self.states[anchor as usize] }
}
struct SessionCtx { dock: DockState }
impl SessionCtx { DESKTOP_PROJECTION }
LOOKUP
PROJECTION
fn path(parts: &[&str]) -> Vec<String> { parts.iter().map(|value| value.to_string()).collect() }
fn leaf(id: &str) -> DockTabNode { DockTabNode { id: id.into(), order: 0, children: vec![] } }
fn main() {
    let branch = path(&["framework.category.tool"]);
    let leaf = path(&["framework.category.tool", "tool.paintBrush"]);
    let tabs = vec![DockTabNode { id: branch[0].clone(), order: 0, children: vec![DockTabNode { id: leaf[1].clone(), order: 0, children: vec![] }] }];
    let dock = ShellDock { tabs: [tabs, vec![]] };
    let home = PanelAnchor::Source;
    let memory = HashMap::from([(branch[0].clone(), leaf[1].clone())]);
    assert_eq!(dock.reconcile_path(home, &[]), branch);
    assert_eq!(dock.reconcile_path_with(home, &branch, &memory), branch);
    assert_eq!(dock.reconcile_path(home, &leaf), leaf);
    assert_eq!(mobile_panel_reconcile_path(dock.tabs(home), &[], &memory), branch);
    assert_eq!(mobile_panel_reconcile_path(dock.tabs(home), &branch, &memory), branch);
    assert_eq!(mobile_panel_reconcile_path(dock.tabs(home), &leaf, &memory), leaf);
""".replace("DESKTOP_PROJECTION", desktop_projection).replace("DESKTOP", desktop).replace("LOOKUP", tab_lookup).replace("PROJECTION", projection)

source += f"""
    let destination = PanelAnchor::Target;
    let short = path(&{json.dumps(target['parent'])});
    let moved = path(&{json.dumps(target['leaf'])});
    let mut dock = dock;
    dock.tabs[1].push(DockTabNode {{ id: short[0].clone(), order: 0, children: vec![crate::leaf(&moved[1])] }});
    let mut session = SessionCtx {{ dock: DockState {{
        dock_tabs: dock,
        states: [PanelAnchorState {{ path: leaf, visible: true }}, PanelAnchorState {{ path: short.clone(), visible: false }}],
        dock_collapsed_branches: HashMap::new(),
    }} }};
    session.project_desktop_tool_dock(Some(&moved[1]), true);
    assert_eq!(session.dock.anchor_state(home).path, branch);
    assert_eq!(session.dock.anchor_state(destination).path, moved);
    assert!(session.dock.anchor_state(destination).visible);
    session.project_desktop_tool_dock(None, true);
    assert_eq!(session.dock.anchor_state(destination).path, short);
"""

database = sqlite3.connect(":memory:")
for key in ("branch", "desktopBranch"):
    branch = fixture[key]
    for step in fixture["steps"]:
        before, armed, available, selected = (step[field] for field in ("previous", "active", "available", "selected"))
        projected, revealed = database.execute("""
            WITH input(previous, active, selected) AS (SELECT ?, CASE WHEN ? THEN ? END, ?)
            SELECT CASE WHEN selected <> 'command' OR (active IS NOT NULL AND active IS NOT previous)
                        THEN coalesce('tool.' || active, 'framework.category.tool') ELSE selected END,
                   selected = 'command' AND active IS NOT NULL AND active IS NOT previous
            FROM input
        """, (before, available, armed, selected)).fetchone()
        assert (projected, bool(revealed)) == (step["next"], step["reveal"]), step

        def parts(tab):
            return ["command"] if tab == "command" else branch if tab == branch[-1] else branch + [tab]

        active_path = f"Some(path(&{json.dumps(parts('tool.' + armed))}))" if armed and available else "None"
        source += f"""
    let branch = path(&{json.dumps(branch)});
    let selected = path(&{json.dumps(parts(selected))});
    let active: Option<Vec<String>> = {active_path};
    let (projected, revealed) = project_tool_dock_path(&selected, &branch, active.as_deref(), {str(before != armed).lower()}).unwrap_or((&selected, false));
    assert_eq!(projected, path(&{json.dumps(parts(projected))}));
    assert_eq!(revealed, {str(bool(revealed)).lower()});
"""

generated = ticket / "🗑️generated"
program = generated / "tool_dock_projection.rs"
binary = generated / ("tool_dock_projection.exe" if os.name == "nt" else "tool_dock_projection")
program.write_text(source + "}")
subprocess.run(["rustc", "--edition=2024", "-o", binary, program], check=True)
subprocess.run([binary], check=True)
print("Sixteen dock projections agree with SQLite. Six native path reconciliations and four moved-leaf checks passed.")
