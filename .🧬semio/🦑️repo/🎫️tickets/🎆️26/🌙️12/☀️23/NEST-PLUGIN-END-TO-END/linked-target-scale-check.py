from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

root = Path("✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any")
fixture = json.loads(next(root.rglob("linked-target-scale.json")).read_text())
scale = fixture["after"]
points = list(zip(*[iter(fixture["positions"])] * 3))
triangles = list(zip(*[iter(fixture["indices"])] * 3))
with sqlite3.connect(":memory:") as db:
    db.execute("CREATE TABLE vertex(id INTEGER PRIMARY KEY,x REAL,y REAL,z REAL)")
    db.executemany("INSERT INTO vertex VALUES (?,?,?,?)", [(i,*point) for i,point in enumerate(points)])
    db.execute("""CREATE TEMP TABLE scaled AS SELECT id,
                  MIN(x) OVER () + (x-MIN(x) OVER ())*? AS x,
                  MIN(y) OVER () + (y-MIN(y) OVER ())*? AS y,
                  MIN(z) OVER () + (z-MIN(z) OVER ())*? AS z FROM vertex""", scale)
    assert db.execute("SELECT MIN(x),MIN(y),MIN(z),MAX(x),MAX(y),MAX(z) FROM scaled").fetchone() == tuple(fixture["minimum"]+fixture["maximum"])
    origin = db.execute("SELECT x,y,z FROM scaled WHERE id=0").fetchone()
    transformed = {idx:tuple(v-origin[i] for i,v in enumerate(row)) for idx,*row in db.execute("SELECT id,x,y,z FROM scaled")}
    db.execute("CREATE TABLE volume(six REAL)")
    for i, j, k in triangles:
        (ax, ay, az), (bx, by, bz), (cx, cy, cz) = transformed[i], transformed[j], transformed[k]
        db.execute("INSERT INTO volume SELECT ?*(?*?-?*?)+?*(?*?-?*?)+?*(?*?-?*?)",
                   (ax, by, cz, bz, cy, ay, bz, cx, bx, cz, az, bx, cy, by, cx))
    assert db.execute("SELECT ABS(SUM(six))/6 FROM volume").fetchone()[0] == fixture["volume"]

snapshot = (root / "🧬️schema/📸️snapshot/🦀️.rs").read_text()
position_math = snapshot.split("pub fn mesh_bounds", 1)[1].split("/// 🔺️ Validates", 1)[0]
scale_methods = snapshot.split("impl ContainerShape3d {", 1)[1].split("impl Default for ContainerShape3d", 1)[0]
program = """
enum ContainerShape3d {
    Box,
    Mesh { positions:Vec<f64>, source_id:String, scale:[f64;3] },
    MeshChild { child:String, scale:[f64;3] },
}
fn inventory_row_source(child: &String) -> String { child.clone() }
fn positive(values:&[f64]) -> bool { values.iter().all(|value| value.is_finite() && *value>0.0) }
""" + "pub fn mesh_bounds" + position_math + "impl ContainerShape3d {" + scale_methods + """
fn main() {
    let source = "linked";
    let before = [1.0;3];
    let after = [2.0,0.5,3.0];
    let mut target=ContainerShape3d::MeshChild{child:source.into(),scale:before};
    assert!(!target.scale_mesh("replacement",before,after));
    assert!(!target.scale_mesh(source,before,[0.0,1.0,1.0]));
    assert!(target.scale_mesh(source,before,after));
    assert_eq!(target.mesh_scale_source(), Some((source.into(),after)));
    assert!(!target.scale_mesh(source,before,after));
    assert!(target.scale_mesh(source,after,before));
    let vertices = vec![5.0,7.0,11.0,7.0,7.0,11.0,5.0,11.0,11.0,5.0,7.0,17.0];
    let scaled = scaled_mesh_positions(&vertices, after).unwrap();
    assert_eq!(mesh_bounds(&scaled),Some(([5.0,7.0,11.0],[9.0,9.0,29.0])));
    let mut inline=ContainerShape3d::Mesh{positions:vertices,source_id:"inline".into(),scale:before};
    assert!(inline.scale_mesh("inline",before,after));
}
"""
output = Path(__file__).parent / "🗑️generated"
output.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=output) as temp:
    binary = Path(temp) / "check"
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition=2021", "-Awarnings", "-o", str(binary), "-"], input=program, text=True, check=True)
    subprocess.run([str(binary)], check=True)
if not any(output.iterdir()):
    output.rmdir()
print("SQLite linked scale bounds and volume and extracted Rust scale/guard checks passed.")
