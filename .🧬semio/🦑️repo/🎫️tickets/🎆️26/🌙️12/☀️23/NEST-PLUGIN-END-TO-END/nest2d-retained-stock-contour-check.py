from pathlib import Path
import json, sqlite3, subprocess, tempfile

root=Path.cwd();nest=root/"✏️s/🔌️plugins/🪺️nest";engine=nest/"⚙️engine";geometry=engine/"🔷️geometry"
subset=next((nest/"🗿️artifacts").glob("*2d/*standards/*1/*subsets/*any"))
conversion=(subset/"🧬️schema/💡️inferences/🔄️conversion/🦀️.rs").read_text()
anchor=(subset/"🧬️schema/🔺️diff/🪡️anchor/🦀️.rs").read_text()
fixture=json.loads((subset/"🧬️schema/🧬️mutations/🧪️tests/🧫️fixtures/contour-anchor.json").read_text())

def block(source, marker):
    start=source.index(marker);brace=source.index("{",start);depth,end=1,brace+1
    while depth:
        depth+=(source[end]=="{")-(source[end]=="}");end+=1
    return source[start:end]
def point(value): return "["+",".join(repr(float(n)) for n in value)+"]"
def contour(value):
    parts=[]
    for seg in value["segments"]:
        kind,data=next(iter(seg.items()))
        if kind=="Line": parts.append("Nest2dSegment::Line(Line{to:"+point(data["to"])+"})")
        elif kind=="Arc": parts.append("Nest2dSegment::Arc(ArcSegment{to:"+point(data["to"])+",bulge:"+repr(float(data["bulge"]))+"})")
        else: parts.append("Nest2dSegment::Cubic(Cubic{to:"+point(data["to"])+",control1:"+point(data["control1"])+",control2:"+point(data["control2"])+"})")
    return "Nest2dContour{start:"+point(value["start"])+",segments:vec!["+",".join(parts)+"]}"

checks=[]
with sqlite3.connect(":memory:") as db:
    for case in fixture["cases"]:
        if "after" not in case: continue
        before=case["before"];after=case["after"];a=case["anchor"];dx,dy=case["delta"]
        p=before["start"] if a==0 else next(iter(before["segments"][a-1].values()))["to"]
        replacement=db.execute("select ? + ?, ? + ?",(*[p[0],dx,p[1],dy],)).fetchone()
        target=after["start"] if a==0 else next(iter(after["segments"][a-1].values()))["to"]
        assert replacement==tuple(target)
        n=len(before["segments"]);explicit=next(iter(before["segments"][-1].values()))["to"]==before["start"]
        incoming=(n-1 if explicit else None) if a==0 else a-1;outgoing=a if a<n else None
        for index,key in [(incoming,"control2"),(outgoing,"control1")]:
            if index is None:continue
            original=next(iter(before["segments"][index].values()));actual=next(iter(after["segments"][index].values()))
            if key in original:
                x,y=original[key];assert db.execute("select ?+?, ?+?",(x,dx,y,dy)).fetchone()==tuple(actual[key])
        checks.append("check("+contour(before)+","+contour(after)+","+str(a)+","+point(replacement)+");")

geo="\n".join(line for line in anchor.splitlines() if not line.lstrip().startswith(("use ","#[","//!")))
geo=geo.replace("pub struct ContourPointChange", "#[derive(Clone,Copy,Debug,PartialEq)]\npub struct ContourPointChange").replace("pub struct ContourAnchorEdit", "#[derive(Clone,Debug,PartialEq)]\npub struct ContourAnchorEdit")
path=lambda p:json.dumps(str(p.resolve()),ensure_ascii=False)
source=r"""
extern crate self as semio_s_plugin_nest_foundation;
extern crate self as semio_s_plugin_nest_engine;
#[path = TRIG] pub mod trig;
#[path = PROBLEM] pub mod problem;
#[path = SHAPE] pub mod shape;
pub mod planar { pub use crate::shape; pub use crate::problem::{Contour,Edge}; }
use planar::{Contour,Edge};use shape::ContourSource;use std::sync::Arc;
type Nest2dPoint=[f64;2];
#[derive(Clone,Copy,Debug,PartialEq)] struct Line {to:Nest2dPoint}
#[derive(Clone,Copy,Debug,PartialEq)] struct ArcSegment {to:Nest2dPoint,bulge:f64}
#[derive(Clone,Copy,Debug,PartialEq)] struct Cubic {to:Nest2dPoint,control1:Nest2dPoint,control2:Nest2dPoint}
#[derive(Clone,Copy,Debug,PartialEq)] enum Nest2dSegment {Line(Line),Arc(ArcSegment),Cubic(Cubic)}
impl Nest2dSegment {fn to(&self)->Nest2dPoint {match self {Self::Line(s)=>s.to,Self::Arc(s)=>s.to,Self::Cubic(s)=>s.to}}}
#[derive(Clone,Debug,PartialEq)] struct Nest2dContour {start:Nest2dPoint,segments:Vec<Nest2dSegment>}
#[derive(Clone,Debug)] enum Nest2dStockOutline {Rectangle,Contour(Nest2dContour)}
#[derive(Clone,Debug)] struct Nest2dStock {outline:Nest2dStockOutline}
#[derive(Clone,Debug)] struct Nest2dSnapshot {stock:Vec<Nest2dStock>}
mod diff {pub use crate::ContourAnchorEdit; pub mod contour_anchor {pub use crate::ContourAnchorProjection;}}
GEOMETRY
ENGINE_EDGE
SOURCE_STRUCT
SOURCE_IMPL
SOURCE_TRAIT
ENGINE_CONTOUR
fn check(contour:Nest2dContour,expected:Nest2dContour,anchor:u32,replacement:Nest2dPoint){
 let edit=ContourAnchorEdit::from_drag(&contour,anchor,replacement).unwrap();let mut applied=contour.clone();assert!(edit.apply(&mut applied));assert_eq!(applied,expected);
 let snapshot=Arc::new(Nest2dSnapshot{stock:vec![Nest2dStock{outline:Nest2dStockOutline::Contour(contour)}]});
 let source=RetainedStockContourSource::new(snapshot.clone(),0,&edit).unwrap();assert_eq!(source.start(),expected.start);let engine=engine_contour(&expected);for (i,edge) in engine.edges.iter().enumerate(){assert_eq!(source.edge(i),Some(*edge));}assert_eq!(source.edge(engine.edges.len()),None);
 for budget in [1,2,7] {let mut cursor=shape::FlattenCursor::display(RetainedStockContourSource::new(snapshot.clone(),0,&edit).unwrap(),0.5);while cursor.advance(budget)==shape::FlattenStatus::Pending{assert!(cursor.pages().flatten().flatten().all(|v|v.is_finite()));}assert_eq!(cursor.finish(),Some(shape::flatten(&engine,0.5)));}
 let mut cursor=shape::FlattenCursor::checked(RetainedStockContourSource::new(snapshot.clone(),0,&edit).unwrap(),0.1);while cursor.advance(1)==shape::FlattenStatus::Pending{}let got=cursor.finish();let mut baseline=shape::FlattenCursor::checked(&engine,0.1);while baseline.advance(7)==shape::FlattenStatus::Pending{}assert_eq!(got,baseline.finish());
 let mut cursor=shape::FlattenCursor::display(RetainedStockContourSource::new(snapshot.clone(),0,&edit).unwrap(),0.5);cursor.advance(1);assert_eq!(Arc::strong_count(&snapshot),3);drop(cursor);drop(source);assert_eq!(Arc::strong_count(&snapshot),1);
 let mut stale=edit.clone();stale.point.expected[0]+=1.;assert!(RetainedStockContourSource::new(snapshot.clone(),0,&stale).is_none());let mut invalid=edit.clone();invalid.point.replacement[0]=f64::NAN;assert!(RetainedStockContourSource::new(snapshot.clone(),0,&invalid).is_none());assert!(RetainedStockContourSource::new(snapshot.clone(),1,&edit).is_none());
 if edit.outgoing.is_some() || edit.incoming.is_some() {let mut forged=edit.clone();if let Some(c)=&mut forged.outgoing{c.expected[0]+=1.}else{forged.incoming.as_mut().unwrap().expected[0]+=1.;}assert!(RetainedStockContourSource::new(snapshot.clone(),0,&forged).is_none());}
}
fn main(){ CHECKS println!("Actual retained source: fixture, cursor, local guards, finite output and abandon passed"); }
"""
source=source.replace("TRIG",path(engine/"🏛️foundation/📐️trig/🦀️.rs")).replace("PROBLEM",path(geometry/"🧩️problem/🦀️.rs")).replace("SHAPE",path(geometry/"📐️shape/🦀️.rs"))
source=source.replace("GEOMETRY",geo).replace("ENGINE_EDGE",block(conversion,"fn engine_edge(")).replace("SOURCE_STRUCT",block(conversion,"pub struct RetainedStockContourSource")).replace("SOURCE_IMPL",block(conversion,"impl RetainedStockContourSource")).replace("SOURCE_TRAIT",block(conversion,"impl semio_s_plugin_nest_engine::planar::shape::ContourSource for RetainedStockContourSource")).replace("ENGINE_CONTOUR",block(conversion,"pub fn engine_contour(")).replace("CHECKS","\n".join(checks))
generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="retained-contour-",dir=generated) as work:
    file=Path(work)/"check.rs";binary=Path(work)/"check";file.write_text(source)
    subprocess.run(["rustup","run","stable","rustc","--edition=2021","-Awarnings",str(file),"-o",str(binary)],check=True)
    subprocess.run([str(binary)],check=True)
print("SQLite independently verified anchor and adjacent control translations")
