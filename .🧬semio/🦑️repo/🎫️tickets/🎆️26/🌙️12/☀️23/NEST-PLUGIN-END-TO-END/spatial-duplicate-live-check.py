import json
from pathlib import Path
import sqlite3
import subprocess
import tempfile

root = next(Path("✏️s").rglob("🧊️3d"))
fixture = next(root.rglob("spatial-duplicate-live.json"))
case = json.loads(fixture.read_text())
editor = fixture.parents[2]
source = (editor / "🧮️operations" / "🦀️.rs").read_text()


def definition(label):
    start = source.index(label)
    opening = source.index("{", start)
    depth = 1
    for end in range(opening + 1, len(source)):
        depth += (source[end] == "{") - (source[end] == "}")
        if depth == 0:
            return source[start:end + 1]
    raise ValueError(label)


with sqlite3.connect(":memory:") as database:
    database.execute("create table picked (copy integer primary key, staged integer, x real, width real)")
    database.executemany("insert into picked values (:copy, :staged, :x, :width)", case["picked"])
    rows = database.execute("select ? + row_number() over(order by copy) - 1, staged, x + width from picked", (case["before"],)).fetchall()
    assert case["before"] + len(rows) == case["after"]
    assert [i for i, stage, _ in rows if stage] == case["waiting"]
    assert [{"copy": i, "x": x, "pinned": False} for i, stage, x in rows if not stage] == case["placed"]

program = r"""
#![allow(dead_code, private_interfaces)]
use std::collections::BTreeMap;
type V3 = [f64; 3];
#[derive(Clone, Debug, Default)]
struct Pose { x: f64, y: f64, z: f64 }
#[derive(Clone, Debug)]
struct Placement3d { copy: u32, pose: Pose, pinned: bool }
#[derive(Clone)]
struct Body { part: usize, row: Placement3d, staged: bool, min: V3, max: V3 }
struct Part { id: String, quantity: u32 }
struct Nest3dSnapshot { parts: Vec<Part> }
struct SetPartQuantity { id: String, expected: u32, quantity: u32, restore: Vec<Placement3d>, expected_pruned: Option<Vec<Placement3d>> }
enum Nest3dMutation { SetPartQuantity(SetPartQuantity) }
fn chosen_on_waiting_page(_: &Nest3dSnapshot, _: &[Placement3d], _: &[String], _: u32) -> Vec<Body> {
    vec![FIXTURE_BODIES]
}
FUNCTIONS
fn main() {
    let mut document = Nest3dSnapshot { parts: vec![Part { id: PART.into(), quantity: BEFORE }] };
    let events = duplicate(&document, &[], &[], 0).unwrap();
    let [Nest3dMutation::SetPartQuantity(change)] = events.as_slice() else { panic!("expected one atomic stock event") };
    assert_eq!((change.expected, change.quantity), (BEFORE, AFTER));
    assert!(change.expected_pruned.is_none());
    assert_eq!(change.restore.iter().map(|row| (row.copy, row.pose.x, row.pinned)).collect::<Vec<_>>(), vec![EXPECTED]);
    document.parts[0].quantity = u32::MAX;
    assert!(duplicate(&document, &[], &[], 0).is_err());
}
"""
body = lambda item: f'Body {{ part: 0, row: Placement3d {{ copy: {item["copy"]}, pose: Pose {{ x: {float(item["x"])}, ..Default::default() }}, pinned: {str(item["pinned"]).lower()} }}, staged: {str(item["staged"]).lower()}, min: [0.0; 3], max: [{float(item["width"])}; 3] }}'
for key, contents in {"FIXTURE_BODIES": ", ".join(map(body, reversed(case["picked"]))), "PART": json.dumps(case["part"]), "BEFORE": str(case["before"]), "AFTER": str(case["after"]), "EXPECTED": ", ".join(f'({row["copy"]}, {float(row["x"])}, {str(row["pinned"]).lower()})' for row in case["placed"])}.items():
    program = program.replace(key, contents)
program = program.replace("FUNCTIONS", "\n".join(definition(name) for name in ("fn translated(", "fn along(", "pub fn duplicate(")))
rustc = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    source = Path(work) / "duplicate.rs"
    binary = Path(work) / "duplicate"
    source.write_text(program)
    subprocess.run([rustc, "--edition=2021", source, "-o", binary], check=True)
    subprocess.run([binary], check=True)
print("PASS real duplication reducer and independent SQLite copy allocation")
