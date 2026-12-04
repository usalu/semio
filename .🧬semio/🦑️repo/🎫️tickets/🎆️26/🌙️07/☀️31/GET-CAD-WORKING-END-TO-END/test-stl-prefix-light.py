"""🧪 Run the live STL classifier with neutral vectors using the pinned standalone compiler."""
import json,subprocess,sys
from pathlib import Path
ROOT=Path.cwd();TICKET=Path(__file__).resolve().parent
unit=ROOT/"🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/📦️mesh-io";source=(unit/"🦀️.rs").read_text();start=source.index("fn is_ascii_stl(");opening=source.index("{",start);depth=0
for end in range(opening,len(source)):
 if source[end]=="{":depth+=1
 elif source[end]=="}":
  depth-=1
  if depth==0:break
function=source[source.index("#[derive(Clone, Copy, Default)]\nenum StlPrefixState"):end+1]
def extract(name):
 start=source.index("fn "+name+"(");end=source.index("\n}",start)+2;return source[start:end]
parser="\n".join(extract(name) for name in ("read_ascii_stl","parse_vec3_token","parse_point3_token","parse_f64_token"));rows=json.loads((unit/"🧪️tests/🔬️unit/🔣️stl-prefix.json").read_text());statements=[]
for row in rows:
 prefix=bytes.fromhex(row["prefixHex"]);data=(prefix+(b"SOLID test\n" if row["encoding"]=="ascii-upper" else b"solid test\n")+b"facet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 2 0 0\nvertex 0 3 0\nendloop\nendfacet\nendsolid test\n") if row["encoding"]!="binary" else prefix+bytes(80-len(prefix))+(1).to_bytes(4,"little")+bytes(50)
 statements.append("assert_eq!(is_ascii_stl(&"+str(list(data))+"),"+("false" if row["encoding"]=="binary" else "true")+",\""+row["id"]+"\");")
 if row["encoding"]!="binary":statements.append("let mesh=read_ascii_stl(&"+str(list(data))+").unwrap();assert_eq!(mesh.positions,vec![Pnt3::new(0.,0.,0.),Pnt3::new(2.,0.,0.),Pnt3::new(0.,3.,0.)]);assert_eq!(mesh.indices,vec![0,1,2]);")
statements.append("let mut zero=[0u8;84];zero[..5].copy_from_slice(b\"solid\");assert!(!is_ascii_stl(&zero));zero[80..84].copy_from_slice(&u32::MAX.to_le_bytes());assert!(is_ascii_stl(&zero));assert!(read_ascii_stl(&zero).is_err());")
types="#[derive(Debug)] enum KernelError{Operation(String)} #[derive(Clone,Copy,Debug,PartialEq)] struct Pnt3(f64,f64,f64); impl Pnt3{fn new(x:f64,y:f64,z:f64)->Self{Self(x,y,z)}} #[derive(Clone,Copy,Debug)] struct Vec3(f64,f64,f64); impl Vec3{const Z:Self=Self(0.,0.,1.);fn new(x:f64,y:f64,z:f64)->Self{Self(x,y,z)}} #[derive(Default)] struct TriangleMesh{positions:Vec<Pnt3>,normals:Vec<Vec3>,indices:Vec<u32>}"
code=types+function+parser+"\nfn main(){\n"+"\n".join(statements)+"\n}\n";compiler=ROOT/".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc";output=TICKET/"🗑️generated/stl-prefix-classifier"
result=subprocess.run([str(compiler),"--edition=2021","-","-o",str(output)],input=code,text=True,capture_output=True)
if result.returncode:print(result.stderr,file=sys.stderr);raise SystemExit(result.returncode)
result=subprocess.run([str(output)],capture_output=True,text=True);print(result.stderr,end="");print("classifier and ASCII geometry vectors","passed" if result.returncode==0 else "failed");raise SystemExit(result.returncode)
