"""🧪 Exercise the staged viewport carrier against an independent SQLite truth table."""
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile
import sqlite3
import subprocess
import sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
with ZipFile(generated / "wgpu-canvas-panel-route-model-dec13.zip") as archive:
    name, = (n for n in archive.namelist() if n.endswith("/🎁️frame-output/🦀️.rs"))
    source = archive.read(name).decode()
start = source.index("#[derive(Clone, Copy, Debug, PartialEq, Eq)]")
end = source.index("\n\n\npub trait SceneFrameEffects", start)
exact = source[start:end]
fixture = """
#[derive(Clone, Copy, Debug, PartialEq)] struct Rect { x:f32, y:f32, w:f32, h:f32 }
#[derive(Clone, Copy, Debug, PartialEq)] enum Level { Window, Panel, Other }
""" + exact + """
fn main() {
    let rect=Rect{x:0.,y:0.,w:20.,h:10.};
    for (level, code) in [(Level::Window,0), (Level::Panel,1), (Level::Other,2)] {
        for panel in [false,true] { for dock in [false,true] {
            let viewport=SceneFrameViewport::from_paint(rect,level).unwrap();
            let route=panel.then_some(PanelDocumentRoute::Desktop{anchor:3});
            let dock_route=dock.then_some(DockDocumentRoute{publication:[1,2],entry:3});
            let admitted=viewport.with_panel_route(route).and_then(|v|v.with_dock_route(dock_route));
            println!("{} {} {} {}",code,panel as u8,dock as u8,admitted.is_some() as u8);
            if let Some(v)=admitted { assert_eq!(v.panel_route(),route); assert_eq!(v.dock_route(),dock_route); }
        }}
    }
    assert!(SceneFrameViewport::from_paint(Rect{x:0.,y:0.,w:f32::NAN,h:1.},Level::Panel).is_none());
    assert!(SceneFrameViewport::from_paint(rect,Level::Panel).unwrap().with_panel_route(Some(PanelDocumentRoute::Mobile)).is_some());
}
"""
with TemporaryDirectory(dir=generated, prefix="panel-route-") as temporary:
    binary = Path(temporary) / ("check.exe" if sys.platform == "win32" else "check")
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024", "-", "-o", str(binary)], input=fixture, text=True, check=True)
    output = subprocess.run([str(binary)], text=True, capture_output=True, check=True).stdout
with sqlite3.connect(":memory:") as sql:
    for line in output.splitlines():
        level, panel, dock, admitted = map(int, line.split())
        expected, = sql.execute("select (? = 0 or ? = 1) and (? = 0 or ? = 0) and not (? and ?)", (panel, level, dock, level, panel, dock)).fetchone()
        assert admitted == expected, line
print("Exact staged viewport carrier matched independent SQLite admission table")
