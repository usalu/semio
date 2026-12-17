"""🧪 Compare the staged panel helper against SQLite's column ordering."""
from pathlib import Path
from zipfile import ZipFile
import sqlite3
import subprocess

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = generated / "wgpu-mounted-canvas-desktop-panel-rect-candidate-dec13.zip"
with ZipFile(source) as archive:
    entry, = (name for name in archive.namelist() if name.endswith("view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs"))
    text = archive.read(entry).decode()
    start = text.index("    pub fn desktop_panel_rect(")
    end = text.index("\n    }", start) + len("\n    }")
    helper = text[start:end]
    assert "Self::desktop_panel_rect(self.dock, anchor, body, theme, self.dock.anchor_content_height(anchor, theme))" in text

with sqlite3.connect(":memory:") as db:
    db.execute("create table anchors (idx integer, col integer)")
    db.executemany("insert into anchors values (?, ?)", enumerate([0,0,0,1,1,2,2,2]))
    fixtures = []
    for mask in range(256):
        for anchor in range(8):
            count, index = db.execute("select count(*), coalesce(sum(case when idx < ? then 1 else 0 end), 0) from anchors where col = (select col from anchors where idx = ?) and (? & (1 << idx)) != 0", (anchor, anchor, mask)).fetchone()
            if not (mask & (1 << anchor)):
                index = 0
            fixtures.append(f"({mask}u16, {anchor}usize, {max(count, 1)}usize, {index}usize)")

header = r'''
#[derive(Clone, Copy, PartialEq, Eq)] struct PanelAnchor(usize);
impl PanelAnchor { fn horizontal(self) -> usize { [0,0,0,1,1,2,2,2][self.0] } }
const ANCHOR_COLUMN_ORDER: [PanelAnchor; 8] = [PanelAnchor(0),PanelAnchor(1),PanelAnchor(2),PanelAnchor(3),PanelAnchor(4),PanelAnchor(5),PanelAnchor(6),PanelAnchor(7)];
struct AnchorState { size: f32 }
struct ShellDockState { mask: u16, state: AnchorState }
impl ShellDockState { fn anchor_open(&self, a: PanelAnchor) -> bool { self.mask & (1 << a.0) != 0 } fn anchor_state(&self, _: PanelAnchor) -> &AnchorState { &self.state } }
#[derive(Clone, Copy, Debug, PartialEq)] struct Rect { count: usize, index: usize, body: f32, size: f32, content: Option<f32> }
struct Theme;
fn panel_band(_: PanelAnchor, body: Rect, _: &Theme) -> Rect { body }
fn anchor_panel_rect(_: PanelAnchor, size: f32, content: Option<f32>, count: usize, index: usize, body: Rect, _: &Theme) -> Rect { Rect { count, index, size, content, ..body } }
struct ChromeViewCtx;
impl ChromeViewCtx {
'''
body = r'''
}
#[test]
fn actual_helper_matches_sqlite_column_fixture() {
    let body = Rect { count: 99, index: 99, body: 14.0, size: 0.0, content: None };
    for (mask, anchor, count, index) in FIXTURES {
        let dock = ShellDockState { mask, state: AnchorState { size: 23.0 } };
        for content in [None, Some(31.0)] {
            let rect = ChromeViewCtx::desktop_panel_rect(&dock, PanelAnchor(anchor), body, &Theme, content);
            assert_eq!(rect, Rect { count, index, size: 23.0, content, ..body }, "mask={mask}, anchor={anchor}");
        }
    }
}
'''.replace("FIXTURES", "[" + ",".join(fixtures) + "]")
out = generated / "panel-rect-test"
out.mkdir(exist_ok=True)
entry = out / "check.rs"
entry.write_text(header + helper + body)
binary = out / "check"
subprocess.run(["repo", "capacity", "run", "--memory=512", "--", "repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "-Awarnings", "--test", str(entry), "-o", str(binary)], check=True)
subprocess.run([str(binary)], check=True)
print(f"Validated {len(fixtures) * 2} cases against SQLite")
