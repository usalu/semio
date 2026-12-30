"""Check the exact projected gizmo algorithm against independent fixture arithmetic."""

import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d")
fixture = json.loads(next(root.glob("**/live-gizmo.json")).read_text())
target = [position + size / 2 for position, size in zip(fixture["heldAt"], fixture["boxSize"])]
assert target == fixture["visibleCentre"]
layout = next(root.glob("**/✏️editor/**/🧊️layout/🦀️.rs")).read_text()
paint = next(root.glob("**/🎨️paint/🦀️.rs")).read_text()
pivot = layout[layout.index("fn projected_pivot("):layout.index("fn selection_for_projection(")]
waiting = paint[paint.index("fn apply_waiting_drag("):paint.index("fn visible_in(")]
preamble = """
use std::collections::{BTreeMap, BTreeSet};
type V3 = [f64; 3];
type PlacementKey = u32;
#[derive(Clone)]
struct Pose { x: f64, y: f64, z: f64 }
#[derive(Clone)]
struct Row { copy: u32, pose: Pose }
impl Row { fn placement_key(&self) -> PlacementKey { self.copy } }
#[derive(Clone)]
struct Body { id: String, row: Row, staged: bool, min: V3, max: V3 }
impl Body { fn centre(&self) -> V3 { [0, 1, 2].map(|i| (self.min[i] + self.max[i]) / 2.0) } }
mod scene {
    pub fn parse_key(id: &str) -> Option<(&str, u32)> {
        let (kind, copy) = id.strip_prefix("copy:")?.rsplit_once('#')?;
        Some((kind, copy.parse().ok()?))
    }
}
"""


def coords(numbers):
    return repr(list(map(float, numbers)))


main = f"""
fn main() {{
    let held = {coords(fixture["heldAt"])};
    let size = {coords(fixture["boxSize"])};
    let id = String::from("copy:{fixture['stockKind']}#{fixture['copy']}");
    let row = Row {{ copy: {fixture['copy']}, pose: Pose {{ x: 0.0, y: 0.0, z: 0.0 }} }};
    let mut bodies = [Body {{ id: id.clone(), row: row.clone(), staged: true, min: [0.0; 3], max: size }}];
    let expected = {coords(target)};
    assert_ne!(projected_pivot(&bodies, std::slice::from_ref(&id)), Some(expected));
    apply_waiting_drag(&mut bodies, &BTreeMap::from([(row.copy, held)]));
    assert_eq!(projected_pivot(&bodies, std::slice::from_ref(&id)), Some(expected));
    assert_eq!(projected_pivot(&[], std::slice::from_ref(&id)), None);
    let placed = {coords(fixture["placedCentre"])};
    let waiting = {coords(fixture["waitingCentre"])};
    let placed_id = String::from("copy:stock#1");
    let group = [
        Body {{ id: placed_id.clone(), row: row.clone(), staged: false, min: placed, max: placed }},
        Body {{ id: id.clone(), row, staged: true, min: waiting, max: waiting }},
    ];
    assert_eq!(projected_pivot(&group, &[id.clone(), placed_id]), Some(placed));
    assert_eq!(projected_pivot(&group, &[id, "copy:missing#0".to_owned()]), None);
}}
"""
directory = Path(__file__).parent / "🗑️generated"
directory.mkdir(exist_ok=True)
try:
    with TemporaryDirectory(dir=directory) as temp:
        binary = Path(temp).resolve() / "gizmo"
        subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", "-o", str(binary), "-"], input=preamble + waiting + pivot + main, text=True, check=True)
        subprocess.run([str(binary)], check=True)
finally:
    if not any(directory.iterdir()):
        directory.rmdir()
print("Live projection passed held movement, playback visibility, and placed-copy pivot checks.")
