from pathlib import Path
import json,subprocess,sys
root=Path.cwd();ticket=Path(__file__).parent;out=ticket/"🗑️generated";out.mkdir(exist_ok=True)
bits=json.loads((ticket/"🧫️linework-f64-bits.json").read_text())
source=(root/"✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🔺️direct-glb/📐️linework/🦀️.rs").read_text().replace("pub(in super::super)","pub(crate)")
source="\n".join(source.splitlines()[1:])
program=r"""
use std::io::Write;
#[derive(Clone,Copy)]struct Point{x:f64,y:f64,z:f64}struct Vertex{id:String,point:Point}enum BrepCurve{Line{origin:Point,direction:Point},Other}struct Edge{start_vertex:String,end_vertex:String,curve:BrepCurve}struct SemioBrepSnapshot{vertices:Vec<Vertex>,edges:Vec<Edge>}
fn finite(a:[f64;3])->bool{a.iter().all(|x|x.is_finite())}fn sub(a:[f64;3],b:[f64;3])->[f64;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
mod linework{@SOURCE@}
fn main(){
 let mut bits=vec![@BITS@];let mut seed=0x9e3779b97f4a7c15u64;
 for _ in 0..5000{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;if f64::from_bits(seed).is_finite(){bits.push(seed)}}
 let mut out=std::fs::File::create(std::env::args().nth(1).unwrap()).unwrap();write!(out,"[").unwrap();
 for (i,bits) in bits.into_iter().enumerate(){let value=f64::from_bits(bits);let origin=Point{x:0.,y:0.,z:value};let end=Point{x:1.,y:0.,z:value};let snapshot=SemioBrepSnapshot{vertices:vec![Vertex{id:"a".into(),point:origin},Vertex{id:"b".into(),point:end}],edges:vec![Edge{start_vertex:"a".into(),end_vertex:"b".into(),curve:BrepCurve::Line{origin,direction:Point{x:1.,y:0.,z:0.}}}]};let lines=linework::ExactLines::from_snapshot(&snapshot,1,1).unwrap();let mut buf=[0;linework::LINEWORK_LIMIT];let encoded=lines.encode(&mut buf).unwrap();let payload=std::str::from_utf8(encoded).unwrap();let token=payload.split("\"origin\":[").nth(1).unwrap().split(']').next().unwrap().split(',').nth(2).unwrap();let parsed=token.parse::<f64>().unwrap();assert_eq!(parsed.to_bits(),bits,"{bits:016x} {token}");assert_eq!(token,format!("{value:e}"),"not shortest exponent: {bits:016x}");assert!(token.len()<=format!("{value:.17e}").len(),"not compact: {token}");if i>0{write!(out,",").unwrap()}write!(out,"{{\"bits\":\"{bits:016x}\",\"payload\":{payload}}}").unwrap();}
 write!(out,"]").unwrap();println!("PASS live serializer finite-f64 Rust round trips");
}
""".replace("@SOURCE@",source).replace("@BITS@",",".join("0x"+b+"u64" for b in bits))
binary=out/"linework-f64";r=subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2021","-o",str(binary),"-"],input=program,text=True)
if r.returncode:sys.exit(r.returncode)
subprocess.run([str(binary),str(out/"linework-f64.json")],check=True)
subprocess.run(["repo","tools","exec","--light","bun","--",str(ticket/"🧪️linework-f64-oracle.ts")],check=True)
