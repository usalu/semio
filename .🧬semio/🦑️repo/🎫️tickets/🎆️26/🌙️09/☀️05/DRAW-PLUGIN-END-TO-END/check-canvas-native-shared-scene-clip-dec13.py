"""🔍 Check the shared native paint slot against an independent SQLite calculation."""
import csv
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
archive = generated / "wgpu-mounted-canvas-retained-scene-clip-candidate-dec13.zip"
with ZipFile(archive) as source:
    names = source.namelist()
    def read(suffix):
        name, = (name for name in names if name.endswith(suffix))
        return source.read(name).decode()
    candidate = read("🏁️ui-state-and-presented-input/🦀️.rs")
    owned = read("🎞️frame-step/🦀️.rs")
    host = read("🖥️frame-into-step-and-frame/🦀️.rs")
    assert candidate.count("retained_scene_slot_for_paint(") == 2
    for entry in (owned, host):
        assert entry.count("retained_scene_slot_for_paint(") == 1
        assert "slot.visible_rect = visible_rect;" in entry
    resolver = "fn retained_scene_slot_for_paint" + candidate.split(
        "pub(super) fn retained_scene_slot_for_paint",1
    )[1].split("\n///",1)[0].replace("semio_ui_theme::geometry::Rect","Rect")
    visible = "pub fn visible_scene_rect" + read("📨️scene_slots/🦀️.rs").split(
        "pub fn visible_scene_rect",1
    )[1].split("\n///",1)[0]

with (ticket / "canvas-retained-scene-clip-dec13.csv").open() as file:
    rows = list(csv.DictReader(file))
db = sqlite3.connect(":memory:")
query = """
with e(l,t,r,b) as (
    values (:bx, :by, :bx+:bw, :by+:bh), (:vx, :vy, :vx+:vw, :vy+:vh)
    union all select :cx,:cy,:cx+:cw,:cy+:ch where :cx is not null
), intersection as (
    select max(l) x, max(t) y, min(r)-max(l) w, min(b)-max(t) h from e
    having min(r-l)>0 and min(b-t)>0 and count(l)=count(*)
)
select x,y,w,h from intersection where w>0 and h>0
"""
def ints(text):
    return tuple(map(int,text.split()))

def rect(values):
    return "Rect::new(" + ",".join(f"{n}.0" for n in values) + ")"

def optional_rect(values):
    return f"Some({rect(values)})" if values else "None"

cases = []
for row in rows:
    case, layout, origin, viewport, ancestor, expected = row.values()
    layout, origin, viewport, ancestor, expected = map(ints, (layout, origin, viewport, ancestor, expected))
    vx, vy, _, _ = viewport
    placed = (layout[0] + origin[0] + vx, layout[1] + origin[1] + vy, *layout[2:]) if layout else (None,)*4
    clipped = (ancestor[0] + vx, ancestor[1] + vy, *ancestor[2:]) if ancestor else (None,)*4
    values = dict(zip(("bx","by","bw","bh","vx","vy","vw","vh","cx","cy","cw","ch"), placed + viewport + clipped))
    assert db.execute(query, values).fetchone() == (expected or None), case
    cases.append(
        f'assert_eq!(retained_scene_slot_for_paint(&UiTree{{layout:{optional_rect(layout)},clip:{optional_rect(ancestor)}}},'
        f'1,({origin[0]}.0,{origin[1]}.0),{rect(viewport)}).map(|slot|slot.visible_rect),'
        f'{optional_rect(expected)},"{case}");'
    )

program = """
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect { x: f32, y: f32, w: f32, h: f32 }
impl Rect {
    fn new(x:f32,y:f32,w:f32,h:f32)->Self {Self{x,y,w,h}}
}
type NodeId = u64;
struct UiTree { layout: Option<Rect>, clip: Option<Rect> }
fn retained_node_clip(tree:&UiTree,_:NodeId)->Option<Rect> {tree.clip}
fn offset_rect(rect:Rect,x:f32,y:f32)->Rect {Rect::new(rect.x+x,rect.y+y,rect.w,rect.h)}
mod semio_ui_wgpu_hosting {
    pub mod scene_slots {
        use super::super::{NodeId,Rect,UiTree,offset_rect};
        pub(crate) struct SceneSlot<'tree> {pub rect:Rect,pub visible_rect:Rect,_tree:&'tree UiTree}
        pub(crate) fn scene_slot_for_node(tree:&UiTree,_:NodeId,x:f32,y:f32)->Option<SceneSlot<'_>> {
            let rect = offset_rect(tree.layout?,x,y);
            Some(SceneSlot{rect,visible_rect:rect,_tree:tree})
        }
""" + visible + "\n}}\n" + resolver + "\nfn main(){\n" + "\n".join(cases) + "\n}"
rustc = shutil.which("rustc") or str(Path.home() / ".cargo/bin/rustc")
binary = generated / ("canvas-native-shared-scene-clip-dec13" + (".exe" if os.name == "nt" else ""))
try:
    subprocess.run([rustc, "--edition=2021", "-o", str(binary), "-"], input=program, text=True, check=True)
    subprocess.run([str(binary)], check=True)
finally:
    binary.unlink(missing_ok=True)

rust_sources = [name for name in names if name.endswith(".rs")]
with ZipFile(archive) as source:
    for name in rust_sources:
        result = subprocess.run([rustc, "--edition=2021", "--crate-type=lib", "-Zunpretty=ast-tree", "-"],
                                input=source.read(name), stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
                                env={**os.environ, "RUSTC_BOOTSTRAP": "1"})
        assert result.returncode == 0, (name,result.stderr.decode())
print(f"{len(rows)} Rust/SQLite vectors matched, {len(rust_sources)} Rust sources parsed")
