"""🧪 Prepare the exact CAD snapshot bridge plus cached stdio OBJ path."""
from pathlib import Path
import hashlib

TICKET = Path(__file__).resolve().parent
cad = next(Path("✏️s/🔌️plugins/📐️cad").glob("**/✳️any/🚪️io/🦀️.rs"))
source = cad.read_bytes()
text = source.decode()
bridge = "fn semio_mesh_snapshot_from_solids(" + text.split("fn semio_mesh_snapshot_from_solids(", 1)[1].split("/// 🌉️ Real AP214", 1)[0]
old = (TICKET / "🗑️generated/obj-native-forest/probe.rs").read_text()
old = old.replace("use semio_framework_3d_brep_engine::{Brep, BrepKernel, mesh_data_from_mesh_transfer};\nuse semio_framework_mesh_engine::io::text::mesh_to_obj;", """use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology, STDIO_SEMIOMESH_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::obj::v3_0::any::SemioMeshToObj;
use semio_s_artifact_stdio_obj::standards::v3_0::engine::encode_obj;
use semio_plugin::ArtifactSerializer;""")
start = old.index("    let transfer = kernel.tessellate(&solid, 0.1).expect(\"tessellate\");")
end = old.index("    match kernel.import_obj(&obj, 0.01)", start)
replacement = """    let snapshot = semio_mesh_snapshot_from_solids(&mut kernel, &[solid], 0.1).expect("CAD tessellation bridge");
    let primitives = &snapshot.meshes[0].primitives[0];
    println!("vertices: {}, triangles: {}", primitives.positions.len(), primitives.indices.len() / 3);
    let obj_snapshot = semio_framework_async::poll::resolve_ready(SemioMeshToObj::serialize(&snapshot)).expect("stdio serializer");
    let obj = encode_obj(&obj_snapshot);
"""
old = old[:start] + replacement + old[end:]
old += "\n" + bridge
out = TICKET / "🗑️generated/obj-native-stdio"
out.mkdir(parents=True, exist_ok=True)
(out / "probe.rs").write_text(old)
assert cad.read_bytes() == source
print("CAD io", hashlib.sha256(source).hexdigest(), cad)
print("bridge", hashlib.sha256(bridge.encode()).hexdigest())
print(out / "probe.rs")
