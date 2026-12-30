from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any")
fixture = json.loads((root / "✏️editor/🧪️tests/🧫️fixtures/linear-target-drag.json").read_text())
scene = (root / "🖼️scene/🦀️.rs").read_text()
dispatch = (root / "✏️editor/🧭️dispatch/🦀️.rs").read_text()
interaction = root / "🖼️scene/🔑️interaction.rs"
paint = (root / "🖼️scene/🎨️paint/🦀️.rs").read_text()
assert paint.count("linear_target_grip(&linear.curve, painter.fit.scale)") == 1
assert dispatch.count("linear_edit_vertex(session, &plan.curve, point, projection.fit.scale)") == 2

with sqlite3.connect(":memory:") as db:
    distance, = db.execute("select abs(?)", (fixture["gripOffset"],)).fetchone()
    assert distance > 2 * 8

source = r'''
use std::collections::BTreeMap;
type Point = [f64; 2];
struct Fit { scale: f64, offset: Point }
struct Element { part_id: String, copy: u32, start: Point, end: Point }
struct Plan { curve: Vec<Point>, elements: Vec<Element> }
struct Rules { linear: Option<Plan> }
pub struct Nest2dSnapshot { rules: Rules }
struct Key { part_id: String, copy: u32 }
struct Placement { instance: Key, translation: Point, angle: f64 }
mod inferences { pub mod linear { pub struct Nest2dLinearResult { pub(crate) placements: Vec<crate::Placement> } } }
mod tools { pub mod transform { pub const TOOL_ID: &str = "transform"; } }
struct Cfg { active_tool: String }
struct Session<'a> { config: &'a Cfg, selection: &'a [String] }
#[path = INTERACTION] mod interaction;
mod scene {
    use super::*;
    use super::interaction;
    SCENE
}
FIT
EDIT
fn main() {
    let curve = COVERED;
    let [start, end] = curve;
    let cfg = Cfg { active_tool: "transform".into() };
    let session = Session { config: &cfg, selection: &[] };
    let doc = Nest2dSnapshot { rules: Rules { linear: Some(Plan {
        curve: curve.to_vec(), elements: vec![Element { part_id: "beam".into(), copy: 0, start, end }],
    }) } };
    let frame = inferences::linear::Nest2dLinearResult { placements: vec![
        Placement { instance: Key { part_id: "beam".into(), copy: 0 }, translation: [0.0, 0.0], angle: 0.0 },
    ] };
    for scale in [0.01, 1.0, 1000.0] {
        let fit = Fit { scale, offset: [100.0, -100.0] };
        let [x, y] = fit.canvas(start);
        let grip = fit.layout([x, y + OFFSET]);
        assert_eq!(linear_edit_vertex(&session, &curve, grip, scale), Some(0));
        let body = [(start[0] + end[0]) / 2.0, (start[1] + end[1]) / 2.0];
        assert_eq!(linear_edit_vertex(&session, &curve, body, scale), None);
        assert_eq!(scene::linear_hit(&doc, Some(&frame), body, 8.0 / scale).as_deref(), Some("linear:copy:beam#0"));
        let pin = Cfg { active_tool: "pin".into() };
        assert_eq!(linear_edit_vertex(&Session { config: &pin, selection: &[] }, &curve, grip, scale), None);
    }
}
'''
source = source.replace("INTERACTION", json.dumps(str(interaction.resolve()), ensure_ascii=False))
source = source.replace("SCENE", scene[scene.index("pub fn linear_target_grip("):scene.index("fn prepared_linear_curve(")])
fit_source = scene[scene.index("impl Fit {"):]
end_fit = fit_source.index(chr(10) + "}" + chr(10))
source = source.replace("FIT", fit_source[:end_fit + 2])
source = source.replace("EDIT", dispatch[dispatch.index("fn linear_edit_vertex("):dispatch.index("fn pressed(")])
source = source.replace("COVERED", json.dumps([[float(value) for value in point] for point in fixture["coveredCurve"]]))
source = source.replace("OFFSET", str(float(fixture["gripOffset"])))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    driver = Path(work) / "grip.rs"
    binary = Path(work) / "grip"
    driver.write_text(source)
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2024", str(driver), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("PASS production Rust grip, curve picking, projection, transform-only priority, and independent SQLite grip offset")
