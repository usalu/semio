from pathlib import Path
import json, subprocess, sys
root = Path.cwd()
source = (root / "🧰️framework/🔨️modules/🏗️mesh-engine/🚪️io/💾️binary/🧊️stream/🦀️.rs").read_text()
trait = source[source.index("pub struct GlbAttachment"):source.index("impl GlbSource for crate::MeshData")]
cursor = source[source.index("const TURN_BYTES: usize"):].replace("semio_framework_value::artifact_retire_leaf!(GlbCursor);", "")
harness = r"""
use stream::*;
struct Source { first: Vec<u8>, second: Vec<u8> }
impl GlbSource for Source {
 fn read_work(&self)->u64{1} fn valid_layout(&self)->bool{true} fn vertices(&self)->usize{3} fn indices(&self)->usize{3} fn has_normals(&self)->bool{true}
 fn position(&self,i:usize)->(Option<[f32;3]>,u64){([Some([0.,0.,0.]),Some([1.,0.,0.]),Some([0.,1.,0.])][i],1)}
 fn normal(&self,_:usize)->(Option<[f32;3]>,u64){(Some([0.,0.,1.]),1)}
 fn index(&self,i:usize)->(Option<u32>,u64){(Some(i as u32),1)}
 fn attachment(&self)->Option<GlbAttachment<'_>>{Some(GlbAttachment{name:"SEMIO_brep",bytes:&self.first})}
 fn additional_attachment(&self)->Option<GlbAttachment<'_>>{Some(GlbAttachment{name:"SEMIO_brep_topology",bytes:&self.second})}
}
fn write_glb(path: String, s: Source) {
    let mut c = GlbCursor::new(&s).unwrap();
    let mut buf = Vec::new();
    let mut normals = [[0.; 3]; 3];
    loop {
        let mut out = [0];
        let r = c.advance(&s, &mut normals, &mut out, 1, c.next_copy_demand(), 1, c.next_work_demand(&s)).unwrap();
        if r.written == 1 { buf.push(out[0]); }
        if r.complete { break; }
    }
    std::fs::write(path, buf).unwrap();
}
fn main() {
    let mut args = std::env::args().skip(1);
    write_glb(args.next().unwrap(), Source { first: vec![1, 2, 3, 4, 5], second: vec![6, 7, 8] });
    let (tetra, triangle) = fixture_lines();
    write_glb(args.next().unwrap(), Source { first: ORIGINAL.to_vec(), second: tetra });
    std::fs::write(args.next().unwrap(), triangle).unwrap();
}
"""
linework_source = root / "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🔺️direct-glb/📐️linework/🦀️.rs"
case_root = root / "✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid"
fixture = json.loads((case_root / "🔣️.json").read_text())
topology = fixture["topology"]
pairs = sorted({tuple(sorted((a, b))) for face in topology["faces"]
                for a, b in zip(face["vertices"], face["vertices"][1:] + face["vertices"][:1])})
vectors = ", ".join(str(tuple(float(v) for v in point)) for point in topology["vertices"])
edges = ", ".join(str(pair) for pair in pairs)
linework_harness = r"""
struct Point { x: f64, y: f64, z: f64 }
struct Vertex { id: String, point: Point }
enum BrepCurve { Line { origin: Point, direction: Point }, Other }
struct Edge { start_vertex: String, end_vertex: String, curve: BrepCurve }
struct SemioBrepSnapshot { vertices: Vec<Vertex>, edges: Vec<Edge> }
fn finite(a:[f64;3])->bool { a.iter().all(|x|x.is_finite()) }
fn sub(a:[f64;3],b:[f64;3])->[f64;3] { [a[0]-b[0],a[1]-b[1],a[2]-b[2]] }
fn fixture_lines() -> (Vec<u8>, Vec<u8>) {
    let source = [@VERTICES@];
    let point = |(x, y, z)| Point { x, y, z };
    let vertices = source.into_iter().enumerate().map(|(i, value)| Vertex { id: i.to_string(), point: point(value) }).collect();
    let edges = [@EDGES@].map(|(i, j)| {
        let (x, y, z) = source[i];
        let (u, v, w) = source[j];
        Edge { start_vertex: i.to_string(), end_vertex: j.to_string(), curve: BrepCurve::Line { origin: point((x, y, z)), direction: point((u-x, v-y, w-z)) } }
    }).into();
    let mut snapshot = SemioBrepSnapshot { vertices, edges };
    let mut out = [0; linework::LINEWORK_LIMIT];
    let bytes = linework::ExactLines::from_snapshot(&snapshot, 2, 2).unwrap().encode(&mut out).unwrap().to_vec();
    snapshot.edges.retain(|edge| edge.start_vertex != "3" && edge.end_vertex != "3");
    let mut triangle_out = [0; linework::LINEWORK_LIMIT];
    let triangle = linework::ExactLines::from_snapshot(&snapshot, 2, 2).unwrap().encode(&mut triangle_out).unwrap();
    assert_eq!(std::str::from_utf8(triangle).unwrap().matches("\"kind\":\"line\"").count(), 3);
    if let BrepCurve::Line { origin, .. } = &mut snapshot.edges[0].curve { origin.z += 1e-8; }
    assert!(linework::ExactLines::from_snapshot(&snapshot, 2, 2).is_none());
    let triangle = triangle.to_vec();
    snapshot.edges[0].curve = BrepCurve::Other;
    assert!(linework::ExactLines::from_snapshot(&snapshot, 2, 2).is_none());
    (bytes, triangle)
}
""".replace("@VERTICES@", vectors).replace("@EDGES@", edges)
source_id = fixture["sourceId"].encode()
pack = (case_root / "🎒️.pack.semio").read_bytes()
carrier = b"SBRP\x01\x02\x02" + len(source_id).to_bytes(2, "little") + len(pack).to_bytes(4, "little") + source_id + pack
linework_harness += "const ORIGINAL: &[u8] = &" + str(list(carrier)) + ";"
program = 'const EMPTY_SCENE_JSON: &[u8]=b"{}"; mod stream { use std::fmt::Write; ' + trait + cursor + '} ' + harness + ' mod linework { ' + chr(10).join(linework_source.read_text().replace("pub(in super::super)", "pub(crate)").splitlines()[1:]) + "} " + linework_harness
out = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🗑️generated"
out.mkdir(parents=True, exist_ok=True)
binary = out / "dual-glb-oracle"
cmd = ["repo","tools","exec","--light","rustc","--","--edition=2021","-o",str(binary),"-"]
result = subprocess.run(cmd, input=program, text=True, timeout=900)
if result.returncode: sys.exit(result.returncode)
subprocess.run([str(binary),str(out / "dual-glb.glb"),str(out / "tetra-linework.glb"),str(out / "planar-lines.json")],check=True)
print("PASS native cursor and linework harness; emitted both dual GLBs")
subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(Path(__file__).with_name("🧪️dual-glb-oracle.ts").resolve())], check=True)
