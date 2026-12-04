"""🧪 Run the live direct OBJ parser against the neutral corner-normal corpus."""
import json,subprocess,sys
from pathlib import Path
ROOT=Path.cwd();TICKET=Path(__file__).resolve().parent;unit=ROOT/"🧰️framework/🔨️modules/🏗️mesh-engine/🚪️io/📝️text";source=(unit/"🦀️.rs").read_text()
def extract(name):
 start=source.index(name);end=source.index("\n}",start)+2;return source[start:end]
parser=extract("pub fn mesh_from_obj(")+extract("fn obj_resolve_index(");rows=json.loads((unit/"🧪️tests/🧬️ownership/🔣️obj-normals.json").read_text())
mesh_source=(ROOT/"🧰️framework/🔨️modules/🏗️mesh-engine/🦀️.rs").read_text()
normal_methods=mesh_source[mesh_source.index("    pub fn vertex_count(&self)"):mesh_source.index("    pub fn aabb(&self)")]
mesh_type="#[derive(Default)] struct MeshData{positions:Vec<f32>,normals:Vec<f32>,indices:Vec<u32>} impl MeshData{"+normal_methods+"}"
tests=[]
for row in rows:
 text=json.dumps(row["text"],ensure_ascii=True);positions=str([float(x) for x in row["positions"]]);normals=str([float(x) for x in row["normals"]]);name=row["id"]
 tests.append("{let m=mesh_from_obj("+text+").unwrap();let expand=|v:&Vec<f32>| m.indices.iter().flat_map(|&i|v[(i as usize)*3..(i as usize)*3+3].iter().copied()).collect::<Vec<_>>();assert_eq!(expand(&m.positions),"+positions+",\""+name+" positions\");assert_eq!(expand(&m.normals),"+normals+",\""+name+" normals\");}")
tests.append("{let m=mesh_from_obj(\"v 0 0 0\\nv 2 0 0\\nv 0 3 0\\nf 1 2 3\\n\").unwrap();assert_eq!(m.positions,[0.,0.,0.,2.,0.,0.,0.,3.,0.]);assert_eq!(m.indices,[0,1,2]);}")
tests.append("assert!(mesh_from_obj(\"v 0 0 0\\nf 1 2 3\\n\").is_err());assert!(mesh_from_obj(\"v 0 0 0\\nv 1 0 0\\nv 0 1 0\\nf 1//1 2//1 3//1\\n\").is_err());")
tests.append("{let m=mesh_from_obj(\"v 0 0 0\\nv 2 0 0\\nv 0 3 0\\nvn 0 0 1\\nf 1//1 2 3\\n\").unwrap();assert_eq!(m.positions,[0.,0.,0.,2.,0.,0.,0.,3.,0.]);assert_eq!(m.indices,[0,1,2]);}")
code=mesh_type+parser+"fn main(){\n"+"\n".join(tests)+"\n}";compiler=ROOT/".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc";output=TICKET/"🗑️generated/obj-normal-witness"
r=subprocess.run([str(compiler),"--edition=2021","-","-o",str(output)],input=code,text=True,capture_output=True)
if r.returncode:print(r.stderr,file=sys.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(output)],capture_output=True,text=True);print(r.stdout,end="");print(r.stderr,end="");print("OBJ corner-normal corpus","passed" if r.returncode==0 else "failed");raise SystemExit(r.returncode)
