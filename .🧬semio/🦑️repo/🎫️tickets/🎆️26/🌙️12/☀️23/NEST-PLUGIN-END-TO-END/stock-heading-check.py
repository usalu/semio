from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any")
fixture = json.loads((root / "🖼️scene/🧪️tests/🧫️fixtures/🔣️stock-hit.json").read_text())
scene = (root / "🖼️scene/🦀️.rs").read_text()
dispatch = (root / "✏️editor/🧭️dispatch/🦀️.rs").read_text()
assert (root / "🖼️scene/🎨️paint/🦀️.rs").read_text().count("stock_heading(sheet, painter.fit.scale)") == 1
assert dispatch.count("scene::stock_heading_hit(") == 2

with sqlite3.connect(":memory:") as db:
    for case in fixture["headingCases"]:
        x, y = case["local"]
        matched, = db.execute("select ? * ? + (? - 30) * (? - 30) < 100", (x, x, y, y)).fetchone()
        assert bool(matched) == case["hit"]

cases = ", ".join(f"([{float(row['local'][0])}, {float(row['local'][1])}], {str(row['hit']).lower()})" for row in fixture["headingCases"])
body = scene[scene.index("pub struct Sheet {"):scene.index("/// 📐️ Resize handles")]
reach = next(line for line in scene.splitlines() if line.startswith("pub const HANDLE_REACH"))
source = """
struct Stock { id: String }
pub struct Nest2dSnapshot { stock: Vec<Stock> }
struct Fit { scale: f64 }
pub struct Projection { sheets: Vec<Sheet>, fit: Fit }
""" + reach + "\n" + body + """
fn main() {
    let document = Nest2dSnapshot { stock: vec![Stock { id: "sheet:中".into() }] };
    let projection = Projection {
        fit: Fit { scale: 1.0 },
        sheets: vec![
            Sheet { stock: 0, copy: 0, offset: [100.0, 30.0], local: [0.0, 0.0, 20.0, 20.0] },
            Sheet { stock: 0, copy: 1, offset: [160.0, 30.0], local: [0.0, 0.0, 20.0, 20.0] },
        ],
    };
    for sheet in &projection.sheets {
        for ([x, y], expected) in [""" + cases + """] {
            let at = [x + sheet.offset[0], y + sheet.offset[1]];
            assert_eq!(stock_heading_hit(&document, &projection, at).as_deref(), expected.then_some("stock:sheet:中"));
        }
    }
}
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    driver = Path(work) / "stock.rs"
    binary = Path(work) / "stock"
    driver.write_text(source)
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2024", "-Adead_code", str(driver), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("PASS shared stock heading pick across copies and independent SQLite hit geometry")
