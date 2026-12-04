from pathlib import Path
import json, sqlite3, subprocess
root=Path.cwd()
test=root/"🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🧵️sew/🧪️tests"
source=(test.parent/"🦀️.rs").read_text()
start=source.index("fn get_or_create_vertex(")
end=source.index("\n}\n",start)+2
function=source[start:end]
rows=json.loads((test/"🔣️vertex-tolerance.json").read_text())
db=sqlite3.connect(":memory:")
for row in rows:
 a,b=row["a"],row["b"]
 distance=db.execute("select (?1-?4)*(?1-?4)+(?2-?5)*(?2-?5)+(?3-?6)*(?3-?6) <= ?7*?7",(*a,*b,row["tolerance"])).fetchone()[0]
 assert bool(distance)==row["same"],row["id"]
header="""use std::collections::HashMap;
#[derive(Copy,Clone,PartialEq,Eq,Hash,Debug)] struct VertexId(usize);
#[derive(Copy,Clone)] struct Pnt3{x:f64,y:f64,z:f64}
impl std::ops::Sub for Pnt3 {type Output=Self; fn sub(self,b:Self)->Self {Self{x:self.x-b.x,y:self.y-b.y,z:self.z-b.z}}}
impl Pnt3 {fn norm(self)->f64 {(self.x*self.x+self.y*self.y+self.z*self.z).sqrt()}}
#[derive(Copy,Clone)] struct Tol(f64); impl Tol{fn value(self)->f64{self.0}}
struct Vertex{position:Pnt3} struct Vertices(Vec<Vertex>);impl Vertices{fn get(&self,id:VertexId)->Option<&Vertex>{self.0.get(id.0)}}
struct Body{vertices:Vertices} struct OpRecorder;
fn make_vertex(body:&mut Body,p:Pnt3,_:Tol,_:&mut OpRecorder)->VertexId{let id=VertexId(body.vertices.0.len());body.vertices.0.push(Vertex{position:p});id}
"""
calls=[]
for row in rows:
 a,b=row["a"],row["b"]; fmt=lambda p:"Pnt3{x:%r,y:%r,z:%r}"%tuple(float(x) for x in p)
 calls.append("{ let mut body=Body{vertices:Vertices(vec![])}; let mut map=HashMap::new(); let mut rec=OpRecorder; let tol=Tol(%r); let a=get_or_create_vertex(&mut body,%s,1.0/tol.value(),tol,&mut map,&mut rec); let b=get_or_create_vertex(&mut body,%s,1.0/tol.value(),tol,&mut map,&mut rec); assert_eq!(a==b,%s,%s); }"%(float(row["tolerance"]),fmt(a),fmt(b),str(row["same"]).lower(),json.dumps(row["id"])))
calls.append("""{ let mut body=Body{vertices:Vertices(vec![])}; let mut map=HashMap::new(); let mut rec=OpRecorder; let tol=Tol(1.0); let a=get_or_create_vertex(&mut body,Pnt3{x:0.01,y:0.01,z:0.01},1.0,tol,&mut map,&mut rec); let b=get_or_create_vertex(&mut body,Pnt3{x:0.99,y:0.99,z:0.99},1.0,tol,&mut map,&mut rec); let c=get_or_create_vertex(&mut body,Pnt3{x:0.98,y:0.98,z:0.98},1.0,tol,&mut map,&mut rec); assert_ne!(a,b); assert_eq!(b,c); }""")
out=Path(__file__).parent/"🗑️generated"/"sew-tolerance-witness";out.mkdir(parents=True,exist_ok=True)
rust=out/"main.rs";rust.write_text(header+function+"\nfn main(){\n"+"\n".join(calls)+"\n}")
rustc=root/".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
subprocess.run([str(rustc),"--edition=2021",str(rust),"-o",str(out/"witness")],check=True)
subprocess.run([str(out/"witness")],check=True)
print("SQLite oracle and actual extracted production vertex function passed",len(rows),"vectors")
