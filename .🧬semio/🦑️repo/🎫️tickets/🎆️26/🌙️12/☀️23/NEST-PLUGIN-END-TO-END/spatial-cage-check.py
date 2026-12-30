"""Compare bounded preview cages with a Python set/sort oracle."""

from pathlib import Path
from random import Random
import subprocess
from tempfile import TemporaryDirectory

root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d")
paint = next(root.glob("**/🎨️paint/🦀️.rs")).read_text()
cage = paint[paint.index("fn mesh_cage("):paint.index("fn container_edges_with(")]
limit = paint[paint.index("const CONTAINER_EDGES:"):].splitlines()[0]
random = Random(379)
count = 260
triangles = [random.sample(range(count), 3) for _ in range(1300)]
triangles += [[1, 0, count], [count + 1, 2, 3]]
expected = sorted({
    tuple(sorted(edge))
    for a, b, c in triangles
    if max(a, b, c) < count
    for edge in [(a, b), (b, c), (c, a)]
})
source = """
use std::collections::BTreeSet;
type V3 = [f64; 3];
mod export {
    pub fn scaled_mesh_bounds(_: &[f64], _: [f64; 3]) -> Option<([f64; 3], [f64; 3])> {
        Some(([0.0; 3], [1.0; 3]))
    }
}
""" + limit + cage + f"""
fn main() {{
 let positions: Vec<_> = (0..{count}).flat_map(|i| [f64::from(i), 0.0, 0.0]).collect();
 let indices = {repr([i for triangle in triangles for i in triangle])};
 let edges = mesh_cage(&positions, &indices, [1.0; 3]);
 for (a, b) in edges {{ println!("{{}} {{}}", a[0], b[0]); }}
 assert!(mesh_cage(&positions, &[0, 1, {count}], [1.0; 3]).is_empty());
}}
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with TemporaryDirectory(dir=generated) as temp:
        binary = Path(temp).resolve() / "cage"
        subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", "-o", str(binary), "-"], input=source, text=True, check=True)
        result = subprocess.check_output([str(binary)], text=True)
    parsed = [tuple(map(int, line.split())) for line in result.splitlines()]
    assert parsed == expected[:int(limit.split("=")[1].strip(" ;"))]
finally:
    if not any(generated.iterdir()):
        generated.rmdir()
print("Bounded cage matches Python edge ordering and skips invalid triangles.")
