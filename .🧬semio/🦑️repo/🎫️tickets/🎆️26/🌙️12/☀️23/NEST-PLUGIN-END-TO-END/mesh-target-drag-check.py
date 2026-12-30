import json
from pathlib import Path
import subprocess
import tempfile

root = next(Path("✏️s").rglob("🧊️3d"))
editor = next(p for p in root.rglob("✏️editor") if (p / "🧾️command-enum").exists())
commands = (editor / "🧾️command-enum" / "🦀️.rs").read_text()
snapshot = (next(p for p in root.rglob("📸️snapshot") if "🧬️schema" in str(p)) / "🦀️.rs").read_text()
fixture = json.loads(next(root.rglob("mesh-scale.json")).read_text())


def definition(source, label):
    start = source.index(label)
    opening = source.index("{", start)
    depth = 1
    for end in range(opening + 1, len(source)):
        depth += (source[end] == "{") - (source[end] == "}")
        if depth == 0:
            return source[start:end + 1]
    raise ValueError(label)


model = r"""
#![allow(dead_code)]
const UNIT: f64 = 0.001;
#[derive(Clone, Debug, PartialEq)]
enum ContainerShape3d {
    Box { width: f64, depth: f64, height: f64 },
    Cylinder { radius: f64, height: f64 },
    Mesh { positions: Vec<f64>, indices: Vec<u32>, source_id: String, scale: [f64; 3] },
    MeshChild {},
}
#[derive(Clone, Debug, PartialEq)]
struct MovePlacements;
#[derive(Clone)]
struct Container3d { id: String, shape: ContainerShape3d }
impl Container3d { fn validate(&self) -> Result<(), ()> { Ok(()) } }
struct Nest3dSnapshot { containers: Vec<Container3d> }
impl Nest3dSnapshot { fn container(&self, id: &str) -> Option<&Container3d> { self.containers.iter().find(|row| row.id == id) } }
enum Nest3dMutation { ResizeContainer(ResizeContainer), ScaleMeshContainer(ScaleMeshContainer), Unrelated }
struct ResizeContainer { id: String, expected: ContainerShape3d, shape: ContainerShape3d }
struct ScaleMeshContainer { id: String, expected_source_id: String, expected_scale: [f64; 3], scale: [f64; 3] }
mod schema {
    pub mod snapshot {
        pub use crate::mesh_bounds;
        pub fn mesh_source_id(_: &[f64], _: &[u32]) -> String { "authored-mesh".into() }
    }
    pub mod mutations {
        pub mod resize_container { pub(crate) use crate::ResizeContainer; }
        pub mod scale_mesh_container { pub(crate) use crate::ScaleMeshContainer; }
    }
}
"""
values = lambda sequence: repr([float(value) for value in sequence])
check = r"""
fn main() {
    let positions = vec!POSITIONS;
    let indices = vec!INDICES;
    let source_id = "authored-mesh".into();
    let shape = ContainerShape3d::Mesh { positions, indices, source_id, scale: [1.0; 3] };
    let container = Container3d { id: "goal".into(), shape };
    let origin = DragOrigin::target(&container).unwrap();
    let mut document = Nest3dSnapshot { containers: vec![container] };
    assert!(!target_edit_changes_shape(&origin.target_leaf(&document, [0.0; 3]).unwrap()));
    assert!(origin.target_leaf(&document, [-2.0 * UNIT, 0.0, 0.0]).is_none());
    assert!(origin.target_leaf(&document, [f64::INFINITY, 0.0, 0.0]).is_none());
    let leaf = origin.target_leaf(&document, [2.0, 6.0, -2.0].map(|step| step * UNIT)).unwrap();
    let Nest3dMutation::ScaleMeshContainer(change) = leaf else { panic!("expected a mesh scale") };
    assert_eq!(change.expected_scale, [1.0; 3]);
    assert_eq!(change.scale, EXPECTED);
    let ContainerShape3d::Mesh { positions, scale, .. } = &mut document.containers[0].shape else { unreachable!() };
    let original = positions.clone();
    assert_eq!(scaled_mesh_positions(positions, change.scale).unwrap(), VERTICES);
    assert_eq!(*positions, original);
    *scale = change.scale;
    assert!(!origin.target_matches(&document));
    let ContainerShape3d::Mesh { source_id, scale, .. } = &mut document.containers[0].shape else { unreachable!() };
    *scale = [1.0; 3];
    *source_id = "replacement".into();
    assert!(!origin.target_matches(&document));
}
""".replace("POSITIONS", values(fixture["positions"])).replace("INDICES", repr(fixture["indices"])).replace("EXPECTED", values(fixture["scale"])).replace("VERTICES", values([v for point in fixture["vertices"] for v in point]))
geometry = [definition(snapshot, label) for label in ("pub fn mesh_bounds", "fn valid_mesh_scale", "pub fn scaled_mesh_positions")]
drag = [definition(commands, label) for label in ("enum DragOrigin", "impl DragOrigin", "fn target_edit_changes_shape", "fn resized_target")]
rustc = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated") as folder:
    source = Path(folder) / "mesh-drag.rs"
    binary = Path(folder) / "mesh-drag"
    source.write_text("\n".join([model, *geometry, *drag, check]))
    subprocess.run([rustc, "--edition=2021", source, "-o", binary], check=True)
    subprocess.run([binary], check=True)
print("PASS anchored cumulative mesh resize, stale guard, no-op, invalid extent and coordinate preservation")
