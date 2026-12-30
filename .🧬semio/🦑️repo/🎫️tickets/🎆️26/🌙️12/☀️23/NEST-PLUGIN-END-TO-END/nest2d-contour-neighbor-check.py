from pathlib import Path
import json, sqlite3, subprocess, tempfile
root=Path.cwd();nest=root/"✏️s/🔌️plugins/🪺️nest";engine=nest/"⚙️engine";geometry=engine/"🔷️geometry";subset=next((nest/"🗿️artifacts").glob("*2d/*standards/*1/*subsets/*any"))
anchor=(subset/"🧬️schema/🔺️diff/🪡️anchor/🦀️.rs").read_text();neighbor=(subset/"🖼️scene/🪡️contour-handles/📈️neighbors/🦀️.rs").read_text()
fixture=json.loads((subset/"🧬️schema/🧬️mutations/🧪️tests/🧫️fixtures/contour-anchor.json").read_text());handles=json.loads((subset/"🖼️scene/🪡️contour-handles/🧪️tests/🧫️fixtures/handles.json").read_text());offset=handles["offset"]
def point(value): return "["+",".join(repr(float(n)) for n in value)+"]"
def contour(value):
 parts=[]
 for seg in value["segments"]:
  kind,data=next(iter(seg.items()))
  if kind=="Line": parts.append("Nest2dSegment::Line(Line{to:"+point(data["to"])+"})")
  elif kind=="Arc": parts.append("Nest2dSegment::Arc(Arc{to:"+point(data["to"])+",bulge:"+repr(float(data["bulge"]))+"})")
  else: parts.append("Nest2dSegment::Cubic(Cubic{to:"+point(data["to"])+",control1:"+point(data["control1"])+",control2:"+point(data["control2"])+"})")
 return "Nest2dContour{start:"+point(value["start"])+",segments:vec!["+",".join(parts)+"]}"
checks=[]
with sqlite3.connect(":memory:") as db:
 for case in fixture["cases"]:
  if "after" not in case:continue
  before=case["before"];after=case["after"];a=case["anchor"];original=before["start"] if a==0 else next(iter(before["segments"][a-1].values()))["to"]
  x,y=db.execute("select ?+?, ?+?",(original[0],case["delta"][0],original[1],case["delta"][1])).fetchone(); expected=after["start"] if a==0 else next(iter(after["segments"][a-1].values()))["to"];assert [x,y]==expected
  wx,wy=db.execute("select ?+?, ?+?",(x,offset[0],y,offset[1])).fetchone();checks.append("check("+contour(before)+","+contour(after)+","+str(a)+","+point([x,y])+","+point([wx,wy])+");")
geo="\n".join(line for line in anchor.splitlines() if not line.lstrip().startswith(("use ","#[","//!")))
geo=geo.replace("pub struct ContourPointChange", "#[derive(Clone,Copy,Debug,PartialEq)]\npub struct ContourPointChange").replace("pub struct ContourAnchorEdit", "#[derive(Clone,Debug,PartialEq)]\npub struct ContourAnchorEdit")
neighbor="\n".join(line for line in neighbor.splitlines() if not line.lstrip().startswith(("use ","//!")))
path=lambda p:json.dumps(str(p.resolve()),ensure_ascii=False)
source=r"""
extern crate self as semio_s_plugin_nest_foundation;
#[path = TRIG] pub mod trig;
#[path = PROBLEM] pub mod problem;
#[path = SHAPE] pub mod shape;
mod planar { pub use crate::shape; pub use crate::problem::{Contour,Edge}; }
use planar::{Contour,Edge};type Nest2dPoint=[f64;2];
#[derive(Clone,Copy,Debug,PartialEq)] struct Line {to:Nest2dPoint}
#[derive(Clone,Copy,Debug,PartialEq)] struct Arc {to:Nest2dPoint,bulge:f64}
#[derive(Clone,Copy,Debug,PartialEq)] struct Cubic {to:Nest2dPoint,control1:Nest2dPoint,control2:Nest2dPoint}
#[derive(Clone,Copy,Debug,PartialEq)] enum Nest2dSegment {Line(Line),Arc(Arc),Cubic(Cubic)}
impl Nest2dSegment {fn to(&self)->Nest2dPoint{match self {Self::Line(s)=>s.to,Self::Arc(s)=>s.to,Self::Cubic(s)=>s.to}}}
#[derive(Clone,Debug,PartialEq)] struct Nest2dContour {start:Nest2dPoint,segments:Vec<Nest2dSegment>}
GEOMETRY
mod scene {pub const DISPLAY_TOLERANCE:f64=0.5;pub mod handles {pub mod neighbors {use crate::{ContourAnchorEdit,ContourAnchorProjection,Nest2dContour,Nest2dSegment};use crate::planar::{self,Contour,Edge}; NEIGHBOR }}}
fn engine_edge(s:&Nest2dSegment)->Edge {match s {Nest2dSegment::Line(s)=>Edge::Line{to:s.to},Nest2dSegment::Arc(s)=>Edge::Arc{to:s.to,bulge:s.bulge},Nest2dSegment::Cubic(s)=>Edge::Cubic{first:s.control1,second:s.control2,to:s.to}}}
fn reference(c:&Nest2dContour,index:Option<usize>)->Vec<[f64;2]>{let (start,edge)=if let Some(i)=index{(if i==0{c.start}else{c.segments[i-1].to()},engine_edge(&c.segments[i]))}else{(c.segments.last().unwrap().to(),Edge::Line{to:c.start})};let end=edge.to();let mut points=shape::flatten(&Contour{start,edges:vec![edge]},0.5).0;if points.last().copied()!=Some(end){points.push(end);}for p in &mut points{p[0]+=OFFSET[0];p[1]+=OFFSET[1];}points}
fn check(before:Nest2dContour,after:Nest2dContour,anchor:u32,target:[f64;2],world:[f64;2]){
 let edit=ContourAnchorEdit::from_drag(&before,anchor,target).unwrap();let paths=scene::handles::neighbors::draft_neighbors(&before,&edit,OFFSET).unwrap();assert_eq!(paths.len(),2);assert_eq!(paths[0].last().copied(),Some(world));assert_eq!(paths[1].first().copied(),Some(world));assert!(paths.iter().all(|p|p.len()<=258 && p.iter().flatten().all(|v|v.is_finite())));
 let n=after.segments.len();let a=anchor as usize;let explicit=after.segments.last().unwrap().to()==after.start;let incoming=if a==0{if explicit{Some(n-1)}else{None}}else{Some(a-1)};let outgoing=if a<n{Some(a)}else{None};assert_eq!(paths[0],reference(&after,incoming));assert_eq!(paths[1],reference(&after,outgoing));
 let mut committed=before.clone();assert!(edit.apply(&mut committed));assert_eq!(committed,after);let mut stale=edit.clone();stale.point.expected[0]+=1.;assert!(scene::handles::neighbors::draft_neighbors(&before,&stale,OFFSET).is_none());assert!(scene::handles::neighbors::draft_neighbors(&before,&edit,[f64::NAN,0.]).is_none());
}
fn main(){CHECKS
 let last=Nest2dContour{start:[0.,0.],segments:vec![Nest2dSegment::Line(Line{to:[10.,0.]}),Nest2dSegment::Line(Line{to:[10.,10.]}),Nest2dSegment::Line(Line{to:[0.,10.]})]};let edit=ContourAnchorEdit::from_drag(&last,3,[-1.,11.]).unwrap();let paths=scene::handles::neighbors::draft_neighbors(&last,&edit,[0.,0.]).unwrap();assert_eq!(paths[0],vec![[10.,10.],[-1.,11.]]);assert_eq!(paths[1],vec![[-1.,11.],[0.,0.]]);
 let single=Nest2dContour{start:[0.,0.],segments:vec![Nest2dSegment::Cubic(Cubic{control1:[1.,0.],control2:[0.,1.],to:[0.,0.]})]};let edit=ContourAnchorEdit::from_drag(&single,0,[1.,1.]).unwrap();let paths=scene::handles::neighbors::draft_neighbors(&single,&edit,[0.,0.]).unwrap();assert_eq!(paths.len(),1);assert_eq!(paths[0].first().copied(),Some([1.,1.]));assert_eq!(paths[0].last().copied(),Some([1.,1.]));
 let huge=Nest2dContour{start:[0.,0.],segments:vec![Nest2dSegment::Arc(Arc{to:[200000000.,0.],bulge:1.}),Nest2dSegment::Line(Line{to:[0.,100.]})]};let edit=ContourAnchorEdit::from_drag(&huge,1,[200000000.,1.]).unwrap();let paths=scene::handles::neighbors::draft_neighbors(&huge,&edit,[0.,0.]).unwrap();assert!(paths[0].len()>200 && paths[0].len()<=258);assert!(paths.iter().flatten().flatten().all(|v|v.is_finite()));
 let mut large=Nest2dContour{start:[0.,0.],segments:(1..=20000).map(|i|Nest2dSegment::Line(Line{to:[i as f64,1.]})).collect()};let edit=ContourAnchorEdit::from_drag(&large,10000,[10001.,2.]).unwrap();let result=scene::handles::neighbors::draft_neighbors(&large,&edit,[0.,0.]).unwrap();assert_eq!(result.len(),2);assert!(result.iter().all(|p|p.len()<=258));assert_eq!(large.segments[9999].to(),[10000.,1.]);large.segments[9999]=Nest2dSegment::Line(Line{to:[5.,1.]});assert!(scene::handles::neighbors::draft_neighbors(&large,&edit,[0.,0.]).is_none());
 println!("Actual bounded draft neighbors match applied line/arc/cubic and closure fixtures");}
"""
source=source.replace("TRIG",path(engine/"🏛️foundation/📐️trig/🦀️.rs")).replace("PROBLEM",path(geometry/"🧩️problem/🦀️.rs")).replace("SHAPE",path(geometry/"📐️shape/🦀️.rs")).replace("GEOMETRY",geo).replace("NEIGHBOR",neighbor).replace("CHECKS","\n".join(checks)).replace("OFFSET",point(offset))
generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="contour-neighbors-",dir=generated) as work:
 file=Path(work)/"check.rs";binary=Path(work)/"check";file.write_text(source)
 subprocess.run(["rustup","run","stable","rustc","--edition=2021","-Awarnings",str(file),"-o",str(binary)],check=True);subprocess.run([str(binary)],check=True)
print("SQLite independently verified authored and layout marker coordinates")
