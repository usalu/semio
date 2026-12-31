from pathlib import Path
import json, subprocess, sys
root=Path.cwd(); ticket=Path(__file__).parent
rows=json.loads((ticket/"🧫️axis-linework-cases.json").read_text())
def point(xs): return "["+",".join(repr(float(x)) for x in xs)+"]"
cases=",\n".join("Case{name:"+json.dumps(row["name"])+",start:"+point(row["start"])+",end:"+point(row["end"])+",origin:"+point(row["origin"])+",direction:"+point(row["direction"])+",accepted:"+str(row["accepted"]).lower()+"}" for row in rows)
linework=root/"✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🔺️direct-glb/📐️linework/🦀️.rs"
source="\n".join(linework.read_text().replace("pub(in super::super)","pub(crate)").splitlines()[1:])
program=r"""
use std::io::Write;
#[derive(Clone,Copy)] struct Point {x:f64,y:f64,z:f64}
struct Vertex{id:String,point:Point} enum BrepCurve{Line{origin:Point,direction:Point},Other}
struct Edge{start_vertex:String,end_vertex:String,curve:BrepCurve} struct SemioBrepSnapshot{vertices:Vec<Vertex>,edges:Vec<Edge>}
fn finite(a:[f64;3])->bool{a.iter().all(|x|x.is_finite())} fn sub(a:[f64;3],b:[f64;3])->[f64;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
mod linework { @SOURCE@ }
struct Case {name:&'static str,start:[f64;3],end:[f64;3],origin:[f64;3],direction:[f64;3],accepted:bool}
fn main(){
 let cases=[@CASES@];let mut output=std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap();write!(output,"[").unwrap();let mut first=true;
 for case in cases {
  let point=|[x,y,z]:[f64;3]|Point{x,y,z};let snapshot=SemioBrepSnapshot{vertices:vec![Vertex{id:"a".into(),point:point(case.start)},Vertex{id:"b".into(),point:point(case.end)}],edges:vec![Edge{start_vertex:"a".into(),end_vertex:"b".into(),curve:BrepCurve::Line{origin:point(case.origin),direction:point(case.direction)}}]};
  let result=linework::ExactLines::from_snapshot(&snapshot,2,2);assert_eq!(result.is_some(),case.accepted,"{}",case.name);
  if let Some(lines)=result{let mut buffer=[0;linework::LINEWORK_LIMIT];let bytes=lines.encode(&mut buffer).unwrap();if !first{write!(output,",").unwrap()}first=false;write!(output,"{{\"name\":\"{}\",\"payload\":{} }}",case.name,std::str::from_utf8(bytes).unwrap()).unwrap();}
 }
 write!(output,"]").unwrap();println!("PASS live exact linework source cases");
}
""".replace("@SOURCE@",source).replace("@CASES@",cases)
out=ticket/"🗑️generated";out.mkdir(exist_ok=True);binary=out/"axis-linework"
r=subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2021","-o",str(binary),"-"],input=program,text=True)
if r.returncode: sys.exit(r.returncode)
subprocess.run([str(binary),str(out/"axis-linework.json")],check=True)
subprocess.run(["repo","tools","exec","--light","bun","--",str(ticket/"🧪️axis-linework-oracle.ts")],check=True)
