from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).parent
base = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any")
fixture = json.loads(next(base.rglob("linked-mesh-report.json")).read_text())
points = list(zip(*[iter(fixture["positions"])] * 3))
triangles = list(zip(*[iter(fixture["indices"])] * 3))
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE totals(six REAL)")
    for i, j, k in triangles:
        (ax, ay, az), (bx, by, bz), (cx, cy, cz) = points[i], points[j], points[k]
        db.execute("INSERT INTO totals SELECT ?*(?*?-?*?)+?*(?*?-?*?)+?*(?*?-?*?)",
                   (ax, by, cz, bz, cy, ay, bz, cx, bx, cz, az, bx, cy, by, cx))
    assert abs(db.execute("SELECT ABS(SUM(six))/6 FROM totals").fetchone()[0] - fixture["expectedVolume"]) < 1e-10
    db.executescript("""
        CREATE TABLE stock(id TEXT, linked INTEGER);
        CREATE TABLE targets(id TEXT, linked INTEGER);
        CREATE TABLE placements(part TEXT, target TEXT);
        INSERT INTO stock VALUES ('used', 1), ('waiting', 1), ('primitive', 0);
        INSERT INTO targets VALUES ('target', 1), ('unused', 1);
        INSERT INTO placements VALUES ('used','target'), ('used','target'), ('primitive','target');
    """)
    assert db.execute("SELECT DISTINCT id FROM stock JOIN placements ON id=part WHERE linked").fetchall() == [("used",)]
    assert db.execute("SELECT DISTINCT id FROM targets JOIN placements ON id=target WHERE linked").fetchall() == [("target",)]

source = (base / "✏️editor/🔁️exchange/🦀️.rs").read_text().split("fn export_layout", 1)[1].split("/// 📤️", 1)[0]
prelude = r"""
use std::{borrow::Cow,collections::BTreeSet};
#[derive(Clone)] struct SemioMeshSnapshot;
#[derive(Clone)] struct ArtifactChild<T>(T);
#[derive(Clone)] enum Shape3d { Box, Mesh { positions:Vec<f64>, indices:Vec<u32> }, MeshChild { child: ArtifactChild<SemioMeshSnapshot> } }
#[derive(Clone)] enum ContainerShape3d { Box, Mesh { positions: Vec<f64>, indices: Vec<u32>, source_id: String, scale: [f64;3] }, MeshChild { child: ArtifactChild<SemioMeshSnapshot>, scale: [f64;3] } }
#[derive(Clone)] struct Part { id: String, shape: Shape3d }
#[derive(Clone)] struct Target { id: String, shape: ContainerShape3d }
#[derive(Clone)] struct Row { part_id: String, container_id: String }
#[derive(Clone)] struct Nest3dSnapshot { parts: Vec<Part>, containers: Vec<Target>, placements: Vec<Row> }
struct ViewerChildMesh { positions: Vec<f64>, indices: Vec<u32> }
#[derive(Debug)] enum MeshChildGeometryError { Absent }
mod export { #[derive(Debug)] pub enum ExportError { MeshChild { id:String, reason:super::MeshChildGeometryError } } }
fn mesh_source_id(_: &[f64], _: &[u32]) -> String { "mesh".into() }
"""
main = r"""
fn main() {
    let child = || ArtifactChild(SemioMeshSnapshot);
    let doc = Nest3dSnapshot {
        parts: ["used","waiting"].iter().map(|id| Part { id: (*id).into(), shape: Shape3d::MeshChild { child:child() } }).collect(),
        containers: vec![Target { id:"target".into(), shape:ContainerShape3d::MeshChild { child:child(), scale:[2.0,0.5,3.0] } }],
        placements: vec![Row {part_id:"used".into(),container_id:"target".into()};2],
    };
    let primitive = Nest3dSnapshot { parts: vec![Part { id:"used".into(), shape:Shape3d::Box }], containers: vec![Target { id:"target".into(), shape:ContainerShape3d::Box }], placements:doc.placements.clone() };
    assert!(matches!(export_layout(&primitive,true,|_,_|panic!()),Ok(Cow::Borrowed(_))));
    assert!(matches!(export_layout(&doc,true,|_,_|None),Err(export::ExportError::MeshChild{id,..}) if id=="used"));
    let part = |slot: &str, _: &ArtifactChild<SemioMeshSnapshot>| (slot == "parts").then(|| ViewerChildMesh { positions: vec![1.0], indices:vec![0] });
    let packed = export_layout(&doc,false,part).unwrap();
    assert!(matches!(&packed.parts[0].shape,Shape3d::Mesh {positions,indices} if positions==&[1.0] && indices==&[0]));
    assert!(matches!(packed.parts[1].shape,Shape3d::MeshChild{..}));
    assert!(matches!(export_layout(&doc,true,part),Err(export::ExportError::MeshChild{id,..}) if id=="target"));
    let packed = export_layout(&doc,true,|_,_|part("parts",&child())).unwrap();
    assert!(matches!(&packed.containers[0].shape,ContainerShape3d::Mesh {source_id,scale,positions,indices} if source_id=="mesh" && *scale==[2.0,0.5,3.0] && positions==&[1.0] && indices==&[0]));
    assert!(matches!(doc.containers[0].shape,ContainerShape3d::MeshChild{..}));
}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    binary = Path(work) / "check"
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", "-Awarnings", "-o", str(binary), "-"],
                   input=prelude + "fn export_layout" + source + main, text=True, check=True)
    subprocess.run([str(binary)], check=True)
if not any(generated.iterdir()):
    generated.rmdir()
print("SQLite tetrahedron and used geometry fixture passed; extracted Rust projection passed.")
