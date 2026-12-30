from pathlib import Path
import json
import runpy
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).parent
base = runpy.run_path(str(ticket / "nest2d-contour-handle-check.py"))
subset, block = base["subset"], base["block"]
inspector = subset / "✏️editor/📌️panels/🔍️inspection"
fixture = json.loads((inspector / "🧪️tests/🧫️fixtures/outline-point.json").read_text())
with sqlite3.connect(":memory:") as db:
    points = fixture["points"]
    assert points[0] == points[-1]
    anchor, selected = db.execute(
        "select cast(? as integer)-1, format('stock-contour:%s:%d', ?, cast(? as integer)-1)",
        (fixture["focus"], fixture["stockId"], fixture["focus"]),
    ).fetchone()
    assert selected == fixture["selection"]
    coordinate = db.execute("select cast(? as real)", (fixture["value"],)).fetchone()[0]
    assert [coordinate, points[anchor][1]] == fixture["expected"]

panel = (inspector / "🦀️.rs").read_text()
routes = block(panel, "pub enum OutlinePointCommand") + "\n" + block(panel, "impl OutlinePointCommand")
scene = (subset / "🖼️scene/🦀️.rs").read_text()
projection = "\n".join(block(scene, key) for key in ("pub fn selected_stock_target", "pub fn stock_outline_points", "pub fn stock_outline_sheet", "pub fn stock_outline_point_hit"))
code = base["code"].split("fn main(){")[0]
code += r"""
use handles as contour_handles;
struct Nest2dSnapshot { stock: Vec<Nest2dStock> }
enum Nest2dMutation { MoveStockAnchor(MoveStockAnchor) }
mod semio_plugin { pub type Fault = String; }
mod operations {
    pub mod fields {
        pub fn refusal(_: &str, message: &str) -> String { message.into() }
        pub fn finite(value: &str) -> Result<f64, String> {
            let number: f64 = value.parse().map_err(|_| value.to_string())?;
            number.is_finite().then_some(number).ok_or_else(|| value.into())
        }
    }
}
struct Sheet { stock: usize, offset: [f64; 2] }
struct Fit { scale: f64 }
struct Projection { sheets: Vec<Sheet>, fit: Fit }
const HANDLE_REACH: f64 = 8.0;
"""
routes = routes.replace("crate::operations::stock::StockAnchorDrag", "StockAnchorDrag")
stock_ops = (subset / "✏️editor/🧮️operations/🪵️stock/🦀️.rs").read_text()
release = "impl StockAnchorDrag {\n" + block(stock_ops, "fn contour<'a>") + "\n" + block(stock_ops, "pub fn release(") + "\n}"
code += projection + "\n" + routes + "\n" + release.replace("super::Nest2dContour", "Nest2dContour")
fixture_rust = {
    "STOCK": json.dumps(fixture["stockId"]), "NUMBER": json.dumps(fixture["focus"]),
    "FOCUS": json.dumps(fixture["selection"]), "AXIS": json.dumps(fixture["axis"]),
    "VALUE": json.dumps(fixture["value"]), "EXPECTED": str([float(x) for x in fixture["expected"]]),
    "POINTS": str([[float(x) for x in row] for row in fixture["points"]]),
    "BAD_FOCUS": json.dumps(fixture["invalidFocus"]), "BAD_VALUES": json.dumps(fixture["invalidValue"]),
}
driver = r"""
fn main() {
    let points = POINTS;
    let stock = Nest2dStock { id: STOCK.into(), cost: 0.0, outline: Nest2dStockOutline::Contour(Nest2dContour {
        start: points[0], segments: points[1..].iter().map(|&to| Nest2dSegment::Line(Line { to })).collect(),
    }) };
    let document = Nest2dSnapshot { stock: vec![stock] };
    let Some(Ok(OutlinePointCommand::Select(target))) = OutlinePointCommand::parse(&document, STOCK, "contourAnchor", NUMBER) else { panic!() };
    assert_eq!(target, FOCUS);
    let visual = Projection { sheets: vec![Sheet { stock: 0, offset: [45.0,-30.0] }], fit: Fit { scale: 2.0 } };
    let (id, selected, painted) = stock_outline_points(&document, &visual.sheets, [target.as_str()]).unwrap();
    assert_eq!((id, selected), (STOCK, Some(1)));
    assert_eq!(painted.handles.len(), 4);
    let anchor = painted.handles[1];
    assert_eq!(anchor.position, [65.0,-30.0]);
    assert_eq!(stock_outline_point_hit(&document, &visual, [target.as_str()], anchor.position), Some(target.clone()));
    assert_eq!(stock_outline_point_hit(&document, &visual, [target.as_str()], [0.,0.]), None);
    let Some(Ok(OutlinePointCommand::Move(Some(Nest2dMutation::MoveStockAnchor(edit))))) = OutlinePointCommand::parse(&document, &target, AXIS, VALUE) else { panic!() };
    assert_eq!(edit.edit.point.expected, points[1]);
    assert_eq!(edit.edit.point.replacement, EXPECTED);
    assert!(matches!(OutlinePointCommand::parse(&document, &target, AXIS, "20"), Some(Ok(OutlinePointCommand::Move(None)))));
    for value in BAD_FOCUS { assert!(matches!(OutlinePointCommand::parse(&document, STOCK, "contourAnchor", value), Some(Err(_)))); }
    for value in BAD_VALUES { assert!(matches!(OutlinePointCommand::parse(&document, &target, AXIS, value), Some(Err(_)))); }
    let pointer = anchor.position;
    let drag = StockAnchorDrag::capture(&document.stock[0], anchor.anchor, visual.sheets[0].offset, pointer).unwrap();
    let drag = StockAnchorDrag::from_gesture(&target, &drag.gesture_base(), pointer).unwrap();
    assert!(drag.release(&document, pointer).is_none());
    let to = [pointer[0] + EXPECTED[0] - points[1][0], pointer[1]];
    let released = drag.release(&document, to).unwrap();
    assert_eq!(released.edit.point.replacement, EXPECTED);
    let mut latest = Nest2dSnapshot { stock: document.stock.clone() };
    latest.stock[0].cost += 5.0;
    assert!(drag.release(&latest, to).unwrap().changed(&latest.stock[0]).is_ok());
    if let Nest2dStockOutline::Contour(outline) = &mut latest.stock[0].outline {
        outline.segments[0] = Nest2dSegment::Line(Line { to: [21.0, 0.0] });
    }
    assert!(drag.release(&latest, to).is_none());
    println!("Actual point command, canvas picking and released drag share the authored anchor and exact coordinate");
}
"""
import re
for key, value in fixture_rust.items():
    driver = re.sub(r"\b" + key + r"\b", lambda _: value, driver)
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="outline-inspector-", dir=generated) as work:
    source, binary = Path(work) / "check.rs", Path(work) / "check"
    source.write_text(code + driver)
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", "-Awarnings", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("SQLite independently verified point number, stable target ID and exact coordinate")
