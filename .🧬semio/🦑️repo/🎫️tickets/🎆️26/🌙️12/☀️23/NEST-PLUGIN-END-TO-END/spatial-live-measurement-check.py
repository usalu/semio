"""Compare visible selection centres with the shared measurement fixture."""

import json
from math import dist
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d")
fixture = json.loads(next(root.glob("**/live-measurement.json")).read_text())
assert dist(*fixture["centres"]) == fixture["distance"]
assert f'{fixture["distance"]:.1f} mm' == fixture["label"]
paint = next(root.glob("**/🎨️paint/🦀️.rs")).read_text()
production = paint[paint.index("pub(crate) fn selection_measurement"):paint.index("/// 📐️ A command")]
preamble = """
type V3 = [f64; 3];
struct Body { id: String, point: V3 }
impl Body { fn centre(&self) -> V3 { self.point } }
"""
a, b = [list(map(float, c)) for c in fixture["centres"]]
main = f"""
fn main() {{
 let bodies = [
   Body {{ id: "ignored".into(), point: [0.0; 3] }},
   Body {{ id: "invalid".into(), point: [f64::INFINITY, 0.0, 0.0] }},
   Body {{ id: "first".into(), point: {a} }},
   Body {{ id: "second".into(), point: {b} }},
 ];
 assert_eq!(selection_measurement(&bodies, |id| id != "ignored"), Some([{a}, {b}]));
 assert_eq!(selection_measurement(&bodies[..3], |id| id != "ignored"), None);
 assert_eq!(selection_measurement(&bodies, |id| id == "second"), None);
}}
"""
directory = Path(__file__).parent / "🗑️generated"
directory.mkdir(exist_ok=True)
try:
    with TemporaryDirectory(dir=directory) as temp:
        binary = Path(temp).resolve() / "measurement"
        subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", "-o", str(binary), "-"], input=preamble+production+main, text=True, check=True)
        subprocess.run([str(binary)], check=True)
finally:
    if not any(directory.iterdir()):
        directory.rmdir()
print("Visible-selection measurement passed the centre, distance, and missing-copy checks.")
