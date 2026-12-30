from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

root = next(Path("✏️s").glob("*plugins/*nest/*artifacts/*2d/*standards/*1/*subsets/*any"))
fixture = json.loads(next(root.glob("*editor/*tests/*fixtures/*tools/drag-across-sheets.json")).read_text())
scene = next(root.glob("*scene/*.rs")).read_text()
operations = next(root.glob("*editor/*operations/*.rs")).read_text()

def section(source, start, end):
    return source[source.index(start):source.index(end, source.index(start))]

def point(values):
    return "[" + ", ".join(repr(float(n)) for n in values) + "]"

def result(row):
    if row is None:
        return "None"
    return f'Some(({row["copy"]}, {float(row["x"])}, {float(row["y"])}))'

width, height = fixture["sheetSize"]
with sqlite3.connect(":memory:") as db:
    db.execute("create table stock (copy integer primary key, x real, y real, width real, height real)")
    db.executemany("insert into stock values (?, ?, ?, ?, ?)", [(i, *offset, width, height) for i, offset in enumerate(fixture["offsets"])])
    for step in fixture["steps"]:
        dx, dy = [p - g for p, g in zip(step["pointer"], fixture["grab"])]
        center_x, center_y = [c + d for c, d in zip(fixture["shapeCenter"], (dx, dy))]
        chosen = db.execute("""
            select copy, ? - x, ? - y,
              max(x-?, 0, ?-x-width) + max(y-?, 0, ?-y-height) as distance
            from stock order by distance, copy limit 1
        """, (dx, dy, center_x, center_x, center_y, center_y)).fetchone()
        for name in ("preview", "drop"):
            actual = dict(zip(("copy", "x", "y"), chosen[:3])) if name == "preview" or chosen[3] == 0 else None
            assert actual == step[name], (step, name, actual)

cases = ", ".join(f'({point(step["pointer"])}, {result(step["preview"])}, {result(step["drop"])})' for step in fixture["steps"])
sheets = ", ".join(f'Sheet {{ stock: 0, copy: {i}, offset: {point(offset)}, local: [0., 0., {float(width)}, {float(height)}] }}' for i, offset in enumerate(fixture["offsets"]))
types = """
type Contour = Vec<[f64;2]>;
fn ring(contour: &Contour) -> Contour { contour.clone() }
fn engine_contour(contour: &Contour) -> &Contour { contour }
fn stock_contour(stock: &Stock) -> Contour { stock.outline.clone() }
#[derive(Clone)]
struct Stock { id: String, outline: Contour, holes: Vec<Contour> }
#[derive(Clone)]
struct Pose { x: f64, y: f64 }
#[derive(Clone)]
struct Nest2dPlacement { stock_id: String, stock_copy: u32, pose: Pose, pinned: bool }
struct Nest2dSnapshot { stock: Vec<Stock>, placements: Vec<Nest2dPlacement> }
mod conversion {
    use super::*;
    pub(super) fn engine_placement(_: &Nest2dSnapshot, _: &Nest2dPlacement) -> Option<()> { None }
    pub(super) fn problem(_: &Nest2dSnapshot) {}
    pub(super) fn engine_placements(_: &Nest2dSnapshot, _: &[Nest2dPlacement]) -> Vec<()> { Vec::new() }
}
mod planar {
    pub(super) fn nearest_valid(_: &(), _: &[()], _: ()) -> Option<super::Pose> { None }
}
"""
cx, cy = fixture["shapeCenter"]
code = types + f"""
mod scene {{
    use super::*;
    pub(super) struct Shape {{ pub outline: Contour }}
    pub(super) fn shape_of(_: &Nest2dSnapshot, p: &Nest2dPlacement, offset: [f64; 2]) -> Option<Shape> {{
        let [x, y] = [p.pose.x + offset[0], p.pose.y + offset[1]];
        Some(Shape {{ outline: vec![[x,y],[x+{2*float(cx)},y],[x+{2*float(cx)},y+{2*float(cy)}],[x,y+{2*float(cy)}]] }})
    }}
    {section(scene, "pub fn bounds<", "/// 📐️ Unsigned area")}
    {section(scene, "pub fn contains(", "//#endregion 🔖️Geometry")}
    {section(scene, "pub struct Sheet", "/// 📐️ Resize handles")}
    {section(scene, "pub fn sheet_of", "/// 🧩️ One placed copy")}
}}
mod operations {{
    use super::*;
    {section(operations, "fn translated(", "/// 🛡️ Freezes")}
    {section(operations, "/// 🖱️ Chooses free-movement", "fn reshaped")}
}}
use operations::*;
use scene::Sheet;
fn main() {{
    let document = Nest2dSnapshot {{
        stock: vec![Stock {{ id: "board".into(), outline: vec![[0.,0.],[{float(width)},0.],[{float(width)},{float(height)}],[0.,{float(height)}]], holes: vec![] }}],
        placements: Vec::new(),
    }};
    let sheets = [{sheets}];
    let grabbed = [Nest2dPlacement {{ stock_id: "board".into(), stock_copy: 0, pose: Pose {{x:0.,y:0.}}, pinned:false }}];
    let origin = {point(fixture["grab"])};
    for (pointer, preview, drop) in [{cases}] {{
        for (intent, expected, pinned) in [(DragIntent::Preview, preview, false), (DragIntent::Drop {{ pin:true, snap:false }}, drop, true)] {{
            let rows = drag_positions_at(&document, &sheets, &grabbed, origin, pointer, intent);
            assert!(rows.len() <= 1);
            let actual = rows.first().map(|row| {{ assert_eq!(row.pinned, pinned); (row.stock_copy, row.pose.x, row.pose.y) }});
            assert_eq!(actual, expected, "{{pointer:?}}");
        }}
    }}
}}
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
with tempfile.TemporaryDirectory(prefix="planar-drag-", dir=generated) as work:
    harness, binary = Path(work) / "geometry.rs", Path(work) / "geometry"
    harness.write_text(code)
    subprocess.run([str(rust), "--edition=2021", "-Awarnings", str(harness), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("Actual drag and stock hit functions and SQLite agree on preview and drop for all five positions.")
