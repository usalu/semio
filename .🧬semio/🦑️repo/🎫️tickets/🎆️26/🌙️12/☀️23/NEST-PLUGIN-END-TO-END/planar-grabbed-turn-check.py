from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

root = next(Path("✏️s").glob("🔌*/🪺*/🗿*/◻*/🏅*/🔖*/🪆*/✳*/✏*"))
operations = next(root.glob("🧮*/🦀*")).read_text()
commands = next(root.glob("🧾*/🦀*")).read_text()
fixture = json.loads(next(root.glob("🧪*/🧫*/live-turn.json")).read_text())
with sqlite3.connect(":memory:") as db:
    for source, expected in [("to", "turnDegrees"), ("second", "secondDegrees")]:
        px, py = fixture["pivot"]
        ax, ay = fixture["from"]
        bx, by = fixture[source]
        actual, = db.execute("select degrees(atan2(?, ?) - atan2(?, ?))", (by - py, bx - px, ay - py, ax - px)).fetchone()
        assert abs(actual - fixture[expected]) < 1e-9

functions = [
    operations[operations.index("fn reshaped("):operations.index("/// 🔄️ Turns every named copy")],
    operations[operations.index("fn distance_degrees("):operations.index("/// 🔄️ One entry finishing a rotate drag")],
    commands[commands.index("impl DragOrigin {"):commands.index("struct DragTool {")],
]
driver = """
#![allow(dead_code, private_interfaces)]
use std::cell::Cell;
thread_local! { static FINGERPRINTS: Cell<u32> = const { Cell::new(0) }; }
#[derive(Clone)] struct Nest2dPose { x: f64, y: f64, angle: f64 }
#[derive(Clone)] struct Nest2dPlacement { part_id: String, stock_id: String, pose: Nest2dPose }
#[derive(Debug)] struct Step { degrees: f64 }
#[derive(Debug)] struct List { degrees: Vec<f64> }
#[derive(Debug)] enum Nest2dOrientation { Free, Fixed, Step(Step), List(List) }
struct Nest2dPart { id: String, outline: u32, holes: u32, orientation: Nest2dOrientation, mirrorable: bool, grain_degrees: f64, spacing: f64 }
struct Nest2dStock { id: String, outline: u32, holes: u32, zones: u32, margin: u32, grain_degrees: f64 }
struct Nest2dSnapshot { parts: Vec<Nest2dPart>, stock: Vec<Nest2dStock>, placements: Vec<Nest2dPlacement> }
struct DragOrigin { authored: Vec<Nest2dPlacement>, grabbed: Vec<Nest2dPlacement>, part_sources: Vec<String>, stock_sources: Vec<DragStockSource> }
struct DragStockSource { id: String, geometry: String }
mod schema { pub mod snapshot {
    use super::super::*;
    pub fn inventory_row_source(text: &str) -> String {
        FINGERPRINTS.with(|count| count.set(count.get() + 1));
        text.into()
    }
    pub fn part<'a>(document: &'a Nest2dSnapshot, id: &str) -> Option<&'a Nest2dPart> { document.parts.iter().find(|row| row.id == id) }
    pub fn stock<'a>(document: &'a Nest2dSnapshot, id: &str) -> Option<&'a Nest2dStock> { document.stock.iter().find(|row| row.id == id) }
}}
use schema::snapshot::part;
const SNAP_DEGREES: f64 = 15.0;
fn targets(document: &Nest2dSnapshot, ids: &[String]) -> Vec<Nest2dPlacement> {
    document.placements.iter().filter(|row| ids.contains(&row.part_id)).cloned().collect()
}
fn local_bounds(document: &Nest2dSnapshot, row: &Nest2dPlacement) -> Option<[f64; 4]> {
    part(document, &row.part_id)?;
    let radians = row.pose.angle.to_radians();
    let (sin, cos) = radians.sin_cos();
    let (min_x, min_y, max_x, max_y) = [(0.0, 0.0), (12.0, 0.0), (0.0, 8.0), (12.0, 8.0)].into_iter().map(|(x,y)| (x*cos-y*sin+row.pose.x,x*sin+y*cos+row.pose.y))
        .fold((f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY), |(l,b,r,t),(x,y)| (l.min(x),b.min(y),r.max(x),t.max(y)));
    Some([min_x,min_y,max_x,max_y])
}
CHECK_FUNCTIONS
fn main() {
    let stock = (0..4096).rev().map(|index| Nest2dStock { id: format!("stock-{index:04}"), outline: index, holes: 0, zones: 0, margin: 0, grain_degrees: 0.0 }).collect();
    let mut document = Nest2dSnapshot { parts: vec![Nest2dPart { id: "part".into(), outline: 1, holes: 0, orientation: Nest2dOrientation::Step(Step { degrees: 90.0 }), mirrorable: false, grain_degrees: 0.0, spacing: 0.0 }], stock, placements: Vec::new() };
    let row = Nest2dPlacement { part_id: "part".into(), stock_id: "stock-0100".into(), pose: Nest2dPose { x: 30.0, y: 40.0, angle: 0.0 } };
    let (angle, placed) = turn_grabbed(&document, &[row.clone()], TURN, true);
    assert_eq!(angle, TURN);
    assert_eq!(placed.len(), 1);
    let bounds = |row| local_bounds(&document, row).unwrap();
    let centre = |row| { let b = bounds(row); [(b[0]+b[2])/2.,(b[1]+b[3])/2.] };
    assert_eq!(centre(&placed[0]), centre(&row));
    let (_, twice) = turn_grabbed(&document, &[row.clone()], SECOND, false);
    assert_eq!(twice[0].pose.angle, SECOND);

    let origin = DragOrigin::new(&document, Vec::new(), vec![row.clone()], false);
    assert_eq!(origin.stock_sources.len(), 1);
    assert_eq!(FINGERPRINTS.with(Cell::get), 2);
    FINGERPRINTS.with(|count| count.set(0));
    let duplicates = vec![row.clone(); 100];
    assert!(origin.sources_match(&document, &duplicates));
    assert_eq!(FINGERPRINTS.with(Cell::get), 2);

    let drag = DragOrigin::new(&document, Vec::new(), vec![row.clone()], true);
    assert_eq!(drag.stock_sources.len(), 4096);
    let mut target = row;
    target.stock_id = "stock-2000".into();
    assert!(drag.stock_sources_match(&document, &[target.clone()]));
    document.stock.iter_mut().find(|row| row.id == target.stock_id).unwrap().outline += 1;
    assert!(!drag.stock_sources_match(&document, &[target]));
    println!("Actual turn and gesture helpers passed solver-only rotation, held centre, unique stock guards, and stale destination checks.");
}
"""
source = driver.replace("CHECK_FUNCTIONS", chr(10).join(functions))
source = source.replace("SECOND", str(float(fixture["secondDegrees"]))).replace("TURN", str(float(fixture["turnDegrees"])))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(dir=generated) as work:
        main = Path(work) / "check.rs"
        binary = main.with_suffix("")
        main.write_text(source)
        subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", str(main), "-o", str(binary)], check=True)
        subprocess.run([str(binary)], check=True)
finally:
    if not any(generated.iterdir()):
        generated.rmdir()
