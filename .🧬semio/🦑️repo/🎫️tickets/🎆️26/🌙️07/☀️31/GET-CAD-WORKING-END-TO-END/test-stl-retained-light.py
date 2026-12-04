"""🧪 Run the live retained STL validation method over neutral fixture bytes."""
import base64,json,subprocess,sys
from pathlib import Path
ROOT=Path.cwd();TICKET=Path(__file__).resolve().parent;unit=ROOT/"🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/📦️mesh-io";original=(unit/"📥️original-stl/🦀️.rs").read_text();shared=(unit/"🦀️.rs").read_text()
def extract(source,name,indent=""):
 start=source.index(indent+"fn "+name+"(");end=source.index("\n"+indent+"}",start)+len(indent)+2;return source[start:end]
validate=extract(original,"validate","    ");helpers=extract(original,"sextet")+extract(original,"quartet");prefix=shared[shared.index("#[derive(Clone, Copy, Default)]\nenum StlPrefixState"):shared.index("fn is_ascii_stl(")] if "struct StlPrefix" in shared else ""
rows=json.loads((unit/"🧪️tests/🔬️unit/🔣️stl-prefix.json").read_text());statements=[]
for row in rows:
 prefix_bytes=bytes.fromhex(row["prefixHex"]);data=(prefix_bytes+(b"SOLID test\n" if row["encoding"]=="ascii-upper" else b"solid test\n")+b"facet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 2 0 0\nvertex 0 3 0\nendloop\nendfacet\nendsolid test\n") if row["encoding"]!="binary" else prefix_bytes+bytes(80-len(prefix_bytes))+(1).to_bytes(4,"little")+bytes(50)
 encoded=base64.b64encode(data).decode();expected="false" if row["encoding"]=="binary" else "true"
 statements.append("{let mut decoder=StlDecode::default();for _ in 0..10000 {if decoder.phase!=Phase::Validate{break;}decoder.validate(b\""+encoded+"\").unwrap();}assert_eq!(decoder.is_ascii,"+expected+",\""+row["id"]+"\");}")
zero=base64.b64encode(b"solid"+bytes(79)).decode();statements.append("{let mut decoder=StlDecode::default();let mut refused=false;for _ in 0..100 {match decoder.validate(b\""+zero+"\") {Ok(())=>{},Err(_)=>{refused=true;break;}}}assert!(refused);assert!(!decoder.is_ascii);}")
stub="#[derive(Debug)] struct ValueError; fn invalid()->ValueError{ValueError} const SCAN:usize=16;const MAX_VERTICES:usize=300000;#[derive(Clone,Copy,PartialEq,Eq)] enum Phase{Validate,CountAscii,Reserve} struct StlDecode{phase:Phase,group:usize,decoded_length:usize,header:[u8;84],is_ascii:bool,vertices:usize,PREFIX_FIELD} impl Default for StlDecode{fn default()->Self{Self{phase:Phase::Validate,group:0,decoded_length:0,header:[0;84],is_ascii:false,vertices:0,PREFIX_INIT}}} impl StlDecode{fn start_reserve(&mut self)->Result<(),ValueError>{if self.vertices==0{return Err(invalid());}self.phase=Phase::Reserve;Ok(())} VALIDATE}"
stub=stub.replace("PREFIX_FIELD","prefix:StlPrefix" if "self.prefix" in validate else "").replace("PREFIX_INIT","prefix:StlPrefix::default()" if "self.prefix" in validate else "").replace("VALIDATE",validate);code=prefix+stub+helpers+"\nfn main(){\n"+"\n".join(statements)+"\n}\n";compiler=ROOT/".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc";output=TICKET/"🗑️generated/stl-retained-classifier"
r=subprocess.run([str(compiler),"--edition=2021","-","-o",str(output)],input=code,text=True,capture_output=True)
if r.returncode:print(r.stderr,file=sys.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(output)],capture_output=True,text=True);print(r.stderr,end="");print("retained STL validation vectors","passed" if r.returncode==0 else "failed");raise SystemExit(r.returncode)
