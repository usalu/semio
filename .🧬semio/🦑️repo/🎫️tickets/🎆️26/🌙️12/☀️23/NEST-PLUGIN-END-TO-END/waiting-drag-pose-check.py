import json
from pathlib import Path
import sqlite3
import subprocess
import tempfile

root = next(Path("✏️s").rglob("🧊️3d"))
fixture = next(root.rglob("waiting-drag-pose.json"))
case = json.loads(fixture.read_text())
paint = fixture.parents[2] / "🦀️.rs"
source = paint.read_text()
pose = source[source.index("fn apply_waiting_drag("):source.index("\nfn visible_in(")]
with sqlite3.connect(":memory:") as database:
    for axis, (old, new) in enumerate(zip(case["authoredPosition"], case["heldPosition"])):
        minimum, maximum = database.execute("select ? + (? - ?), ? + (? - ?)", (case["initialBounds"][0][axis], new, old, case["initialBounds"][1][axis], new, old)).fetchone()
        assert [minimum, maximum] == [corner[axis] for corner in case["heldBounds"]]

program = r"""
use std::collections::BTreeMap;
type V3 = [f64; 3];
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct PlacementKey(u32);
#[derive(Clone, Debug, PartialEq)]
struct Pose { x: f64, y: f64, z: f64 }
#[derive(Clone, Debug, PartialEq)]
struct Row { pose: Pose }
impl Row { fn placement_key(&self) -> PlacementKey { PlacementKey(0) } }
#[derive(Clone, Debug, PartialEq)]
struct Body { staged: bool, row: Row, min: V3, max: V3 }
FN
fn main() {
    let [x, y, z] = ORIGINAL;
    let waiting = Body { staged: true, row: Row { pose: Pose { x, y, z } }, min: MINIMUM, max: MAXIMUM };
    let packed = Body { staged: false, ..waiting.clone() };
    let mut scene = [waiting.clone(), packed.clone()];
    let position = DRAGGED;
    apply_waiting_drag(&mut scene, &BTreeMap::from([(PlacementKey(0), position)]));
    let waiting_view = &scene[0];
    assert_eq!(waiting_view.min, NEW_MIN);
    assert_eq!(waiting_view.max, NEW_MAX);
    assert_eq!([waiting_view.row.pose.x, waiting_view.row.pose.y, waiting_view.row.pose.z], position);
    assert_eq!(scene[1], packed);
    let mut released = [waiting.clone()];
    apply_waiting_drag(&mut released, &BTreeMap::new());
    assert_eq!(released[0], waiting);
}
"""
arrays = {"ORIGINAL": case["authoredPosition"], "MINIMUM": case["initialBounds"][0], "MAXIMUM": case["initialBounds"][1], "DRAGGED": case["heldPosition"], "NEW_MIN": case["heldBounds"][0], "NEW_MAX": case["heldBounds"][1]}
for label, value in arrays.items():
    program = program.replace(label, repr([float(number) for number in value]))
program = program.replace("FN", pose)
rustc = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    source = Path(work) / "waiting-drag.rs"
    binary = Path(work) / "waiting-drag"
    source.write_text(program)
    subprocess.run([rustc, "--edition=2021", source, "-o", binary], check=True)
    subprocess.run([binary], check=True)
print("PASS real waiting-pose projection and independent SQLite world-bounds calculation")
