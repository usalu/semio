"""🧪 Prepare a ticket-local native Forest reconstruction using the actual CAD helper."""
import hashlib
import json
from pathlib import Path

TICKET = Path(__file__).resolve().parent
CAD = Path("✏️s/🔌️plugins/📐️cad")
source = next(CAD.glob("**/🧬️schema/📐️geometry/🦀️.rs"))
asset = next(CAD.glob("**/📚️examples/🖼️assets/🎮️play/🔣️.json"))
inputs = {p: p.read_bytes() for p in (source, asset)}
code = "fn to_vec3(" + inputs[source].decode().split("fn to_vec3(", 1)[1].split("pub fn import_geometry_handles(", 1)[0]
geometry = next(r["model"]["geometry"] for r in json.loads(inputs[asset])["models"] if r["id"] == "spatial.shape")
rust = lambda v: json.dumps(v, ensure_ascii=False)
strings = lambda v: "vec![" + ", ".join(rust(x) + ".into()" for x in v) + "]"
point = lambda v: "[" + ", ".join(repr(float(x)) for x in v) + "]"
rows = lambda n, f: ",\n".join("(" + rust(r["id"]) + ".into(), " + f(r) + ")" for r in geometry[n])
data = {
    "VERTICES": rows("vertices", lambda r: point(r["position"])),
    "EDGES": rows("edges", lambda r: "CadEdge { vertex_ids: " + strings(r["vertexIds"]) + " }"),
    "WIRES": rows("wires", lambda r: "CadWire { edge_ids: " + strings(r["edgeIds"]) + " }"),
    "FACES": rows("faces", lambda r: "CadFace { wire_ids: " + strings(r["wireIds"]) + ", surface: CadPlaneSurface { normal: " + point(r["surface"]["normal"]) + " } }"),
    "SHELL": strings(geometry["shells"][0]["faceIds"]),
}
assert len(geometry["shells"]) == 1 and len(geometry["shells"][0]["faceIds"]) == len(geometry["faces"]) == 57
assert set(geometry["shells"][0]["faceIds"]) == {r["id"] for r in geometry["faces"]}
declarations = """
use std::collections::HashMap;
use semio_framework_3d_brep_engine::{Brep, BrepKernel, mesh_data_from_mesh_transfer};
use semio_framework_mesh_engine::io::text::mesh_to_obj;
type Vec3 = [f64; 3];
struct CadEdge { vertex_ids: Vec<String> }
struct CadWire { edge_ids: Vec<String> }
struct CadPlaneSurface { normal: Vec3 }
struct CadFace { wire_ids: Vec<String>, surface: CadPlaneSurface }
"""
check = """
fn main() {
    let vertices = HashMap::from([VERTICES]);
    let edges: HashMap<String, CadEdge> = HashMap::from([EDGES]);
    let wires: HashMap<String, CadWire> = HashMap::from([WIRES]);
    let edge_refs = edges.iter().map(|(key, edge)| (key.clone(), edge)).collect();
    let wire_refs = wires.iter().map(|(key, wire)| (key.clone(), wire)).collect::<HashMap<_, _>>();
    let faces: Vec<(String, CadFace)> = vec![FACES];
    let mut kernel = Brep::new();
    let handles: HashMap<_, _> = faces.iter().map(|(id, face)| {
        let points = face_boundary_points(face, &wire_refs, &edge_refs, &vertices);
        (id.clone(), kernel.planar_face_from_points(&points).expect("planar face"))
    }).collect();
    let shell: Vec<String> = SHELL;
    let handles: Vec<_> = shell.iter().map(|id| handles[id].clone()).collect();
    println!("faces: {}", handles.len());
    let solid = kernel.sew_faces(&handles, 0.01).expect("sew faces");
    let transfer = kernel.tessellate(&solid, 0.1).expect("tessellate");
    let mesh = mesh_data_from_mesh_transfer(&transfer).expect("mesh transfer");
    println!("vertices: {}, triangles: {}", mesh.positions.len() / 3, mesh.indices.len() / 3);
    let obj = mesh_to_obj(&mesh, "forest");
    match kernel.import_obj(&obj, 0.01) {
        Ok(_) => println!("strict reimport: success"),
        Err(error) => { println!("strict reimport: {error:?}"); std::process::exit(1); }
    }
}
"""
for name, value in data.items():
    check = check.replace(name, value)
out = TICKET / "🗑️generated/obj-native-forest"
out.mkdir(parents=True, exist_ok=True)
(out / "probe.rs").write_text(declarations + code + check)
for path, before in inputs.items():
    assert path.read_bytes() == before
    print(hashlib.sha256(before).hexdigest(), path)
print(out / "probe.rs")
