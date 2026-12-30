from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any")
fixture = json.loads((root / "✏️editor/🧪️tests/🧫️fixtures/primitive-target-kind.json").read_text())
dispatch = (root / "✏️editor/🧭️dispatch/🦀️.rs").read_text()
snapshot = (root / "🧬️schema/📸️snapshot/🦀️.rs").read_text()
change = dispatch[dispatch.index("fn change_primitive_target_kind"):dispatch.index("fn resize_primitive_target")]
validation = snapshot[snapshot.index("    pub fn validate_with_shape"):snapshot.index("impl Rules3d {\n    /// ✅️ Whether the rules")]
for name in ("change-container", "resize-container"):
    owner = next((root / "🧬️schema/🧬️mutations").glob(f"*{name}"))
    code = "\n".join(p.read_text() for p in owner.rglob("*.rs"))
    assert "validate_with_shape(" in code and "let mut changed = old.clone()" not in code

stub = r"""
type Fault = String;
fn invalid(message: impl Into<String>) -> Fault { message.into() }
fn refusal(_: &str, message: impl Into<String>) -> Fault { message.into() }
#[derive(Clone, Debug)]
enum ContainerShape3d {
    Box { width: f64, depth: f64, height: f64 },
    Cylinder { radius: f64, height: f64 },
    Mesh { positions: Vec<f64>, indices: Vec<u32>, source_id: String, scale: [f64; 3] },
    MeshChild { child: MeshChild, scale: [f64; 3] },
}
#[derive(Clone, Debug)]
struct MeshChild { child_id: String }
struct Obstacle { id: String }
impl Obstacle { fn is_valid(&self) -> bool { !self.id.is_empty() } }
struct Container3d {
    id: String, shape: ContainerShape3d, cost: f64, wall_clearance: f64, max_mass: Option<f64>, obstacles: Vec<Obstacle>,
}
struct ChangeContainer { id: String, expected: ContainerShape3d, shape: ContainerShape3d }
fn mesh_source_id(_: &[f64], _: &[u32]) -> String { unreachable!("primitive conversion needs no mesh scan") }
fn valid_mesh_geometry(_: &[f64], _: &[u32], _: [f64; 3]) -> bool { unreachable!("primitive conversion needs no mesh scan") }
fn positive(values: &[f64]) -> bool { values.iter().all(|n| n.is_finite() && *n > 0.0) }
fn non_negative(values: &[f64]) -> bool { values.iter().all(|n| n.is_finite() && *n >= 0.0) }
impl Container3d {
VALIDATION
CHANGE
fn main() {
    use ContainerShape3d::{Box, Cylinder, Mesh};
    let args: Vec<_> = std::env::args().skip(1).collect();
    let number = |i: usize| args[i].parse::<f64>().unwrap();
    let shape = match args[0].as_str() {
        "box" => Box { width: number(2), depth: number(3), height: number(5) },
        "cylinder" => Cylinder { radius: number(4), height: number(5) },
        _ => Mesh { positions: vec![0.0; 1_000_000], indices: Vec::new(), source_id: String::new(), scale: [1.0; 3] },
    };
    let target = Container3d { id: "target".into(), shape, cost: 0.0, wall_clearance: 0.0, max_mass: None, obstacles: vec![Obstacle { id: "keep".into() }] };
    match change_primitive_target_kind(&target, &args[1]) {
        Err(_) => print!("refused"),
        Ok(None) => print!("same"),
        Ok(Some(edit)) => {
            assert_eq!(edit.id, target.id);
            assert_eq!(std::mem::discriminant(&edit.expected), std::mem::discriminant(&target.shape));
            let dimensions = match edit.shape {
                Box { width, depth, height } => vec![width, depth, height],
                Cylinder { radius, height } => vec![radius, height],
                _ => panic!("a primitive shape was expected"),
            };
            print!("changed");
            for value in dimensions { print!(" {value}"); }
        }
    }
}
"""

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work, sqlite3.connect(":memory:") as db:
    test = Path(work) / "check.rs"
    binary = test.with_suffix("")
    test.write_text(stub.replace("VALIDATION", validation).replace("CHANGE", change))
    subprocess.run(["rustup", "run", "stable", "rustc", "-Adead_code", "--edition", "2021", str(test), "-o", str(binary)], check=True)
    for case in fixture:
        args = tuple(case.get(k, 0) for k in ("before", "selected", "width", "depth", "radius", "height"))
        expected = db.execute("""
            select case
                when ?1 = 'mesh' or (?1 = 'cylinder' and ?2 = 'box' and 2*?5 > 1.7976931348623157e308) then 'refused'
                when ?1 = ?2 then 'same'
                else 'changed'
            end, min(?3,?4)/2.0, 2.0*?5, ?6
        """, args).fetchone()
        state, *dimensions = subprocess.check_output([str(binary), *map(str, args)], text=True).split()
        assert state == case["state"] == expected[0], case
        if state == "changed":
            independent = [expected[1], expected[3]] if case["selected"] == "cylinder" else [expected[2], expected[2], expected[3]]
            assert list(map(float, dimensions)) == case["dimensions"] == independent, case
print("Five primitive target-kind cases match SQLite without copying the target")
