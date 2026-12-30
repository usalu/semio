import json
from pathlib import Path
import sqlite3
import subprocess
import tempfile

root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d")
subset = next(root.glob("🏅️standards/🔖️1/🪆️subsets/✳️any"))
fixture = subset / "👁️viewer/🖼️scene/🧪️tests/🧫️fixtures/linked-mesh-report.json"
case = json.loads(fixture.read_text())
positions = list(zip(*[iter(case["positions"])] * 3))
indices = list(zip(*[iter(case["indices"])] * 3))
with sqlite3.connect(":memory:") as db:
    db.execute("create table point (idx integer, x real, y real, z real)")
    db.execute("create table face (a integer, b integer, c integer)")
    db.executemany("insert into point values (?, ?, ?, ?)", ((i, *xyz) for i, xyz in enumerate(positions)))
    db.executemany("insert into face values (?, ?, ?)", indices)
    volume, = db.execute("""
      select abs(sum(a.x*(b.y*c.z-b.z*c.y)+a.y*(b.z*c.x-b.x*c.z)+a.z*(b.x*c.y-b.y*c.x)))/6.0
      from face f join point a on f.a=a.idx join point b on f.b=b.idx join point c on f.c=c.idx
    """).fetchone()
    x, y, z = case["translation"]
    centre = db.execute("select avg(x)+?, avg(y)+?, avg(z)+? from point", (x, y, z)).fetchone()
    height, side = db.execute("select max(z)+?, max(x+y+z)+? from point", (z, x+y+z)).fetchone()
    assert volume == case["expectedVolume"] and centre == tuple(case["expectedCentre"])
    assert height == case["expectedHeight"] and volume / (volume * case["containerScale"] ** 3) == case["expectedFill"]
    assert side < case["containerScale"] < case["outsideX"]

problem = (root / "🔨️modules/🧮️problem/🦀️.rs").read_text()
resolver = problem[problem.index("pub enum LinkedMeshSlot"):problem.index("/// 🛑️ Why")]
constructor = problem[problem.index("    pub fn with_linked_meshes"):problem.index("        let mut parts: Vec<&Part3d> = document.parts.iter().collect();")]
data = problem[problem.index("fn mesh("):problem.index("/// 🎯️ The engine's local origin")]
source = """
type V3 = [f64; 3];
#[derive(Debug,Eq,PartialEq)] enum MeshChildGeometryError {Absent,InvalidGeometry}
struct Nest3dSnapshot;
struct Nest3dProblem;
#[derive(Debug)] enum Nest3dProblemError {Invalid}
""" + resolver + data + "impl Nest3dProblem {" + constructor + """
let capture=capture.ok_or(Nest3dProblemError::Invalid)?;
let data=capture(LinkedMeshSlot::Part,"part");
captured_mesh(data).map_err(|_|Nest3dProblemError::Invalid)?;
Ok(Self)
}}
"""
positions_rust = ",".join(f"{coordinate:.1f}" for coordinate in case["positions"])
indices_rust = ",".join(map(str, case["indices"]))
source += f"""fn main() {{
let positions = vec![{positions_rust}]; let indices=vec![{indices_rust}];
let valid=captured_mesh(Some((&positions,&indices))).unwrap();
assert_eq!(valid.0.len(),4); assert_eq!(valid.1.len(),4);
assert_eq!(captured_mesh(None).unwrap_err(), MeshChildGeometryError::Absent);
assert_eq!(captured_mesh(Some((&positions[1..],&indices))).unwrap_err(), MeshChildGeometryError::InvalidGeometry);
assert_eq!(captured_mesh(Some((&positions,&[0,1,99]))).unwrap_err(), MeshChildGeometryError::InvalidGeometry);
assert!(Nest3dProblem::with_linked_meshes(&Nest3dSnapshot, |_,_| Some((&positions,&indices))).is_ok());
}}"""
rustc = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    binary = Path(work) / "check"
    subprocess.run([str(rustc), "--edition=2021", "-o", str(binary), "-"], input=source, text=True, check=True)
    subprocess.run([str(binary)], check=True)
print("SQLite tetrahedron and extracted Rust mesh resolver, malformed inputs and borrow lifetime passed.")
