from pathlib import Path
import json, sqlite3, subprocess, tempfile, re
root=Path.cwd();subset=next(root.glob("✏️s/*plugins/*nest/*artifacts/*2d/*standards/*1/*subsets/*any"))
scene=(subset/"🖼️scene/🪡️contour-handles/🦀️.rs").read_text()
stock=(subset/"✏️editor/🧮️operations/🪵️stock/🦀️.rs").read_text()
geometry=(subset/"🧬️schema/🔺️diff/🪡️anchor/🦀️.rs").read_text()
mutation=(subset/"🧬️schema/🧬️mutations/🪡️move-stock-anchor/🦀️.rs").read_text()
fixture=json.loads((subset/"🖼️scene/🪡️contour-handles/🧪️tests/🧫️fixtures/handles.json").read_text())
with sqlite3.connect(":memory:") as db:
    count=fixture["segments"]+1;selected=fixture["selected"]
    page,pages,start,end=db.execute("select (? - 1) / 30, (? - 2 + 29) / 30, 1 + ((? - 1)/30)*30, min(30 + ((? - 1)/30)*30, ? - 2)",(selected,count,selected,selected,count)).fetchone()
    assert (page,pages,start,end)==tuple(fixture[k] for k in ("page","pages","expectedFirstInterior","expectedLastInterior"))
    dx,dy=db.execute("select (? - ?) - (? - ?), (? - ?) - (? - ?)",(fixture["pointer"][0],fixture["offset"][0],fixture["origin"][0],fixture["offset"][0],fixture["pointer"][1],fixture["offset"][1],fixture["origin"][1],fixture["offset"][1])).fetchone()
    assert [dx,dy]==fixture["expectedDelta"]

def block(source,marker):
    start=source.index(marker);brace=source.index("{",start);depth,end=1,brace+1
    while depth: depth+=(source[end]=="{")-(source[end]=="}");end+=1
    return source[start:end]
geo="\n".join(line for line in geometry.splitlines() if not line.lstrip().startswith(("use ","#[","//!")))
geo=geo.replace("pub struct ContourPointChange", "#[derive(Clone,Copy,Debug,PartialEq)]\npub struct ContourPointChange").replace("pub struct ContourAnchorEdit", "#[derive(Clone,Debug,PartialEq)]\npub struct ContourAnchorEdit")
scene=scene[:scene.index("#[cfg(test)]")];scene=scene.replace('#[path = "📈️neighbors/🦀️.rs"]\nmod neighbors;\npub use neighbors::draft_neighbors;\n', "");scene="\n".join(line for line in scene.splitlines() if not line.lstrip().startswith(("use ","//!")))
drag="\n".join(line for line in stock.splitlines() if line.startswith("const CONTOUR_GESTURE") or line.startswith("const SOURCE_PREFIX") or line.startswith("const FLOAT_WITNESS_BYTES"))+"\n"+block(stock,"pub struct StockAnchorDrag")+"\n"+block(stock,"impl StockAnchorDrag")
move="#[derive(Clone,Debug,PartialEq)]\n"+block(mutation,"pub struct MoveStockAnchor")+"\n"+block(mutation,"impl MoveStockAnchor")
code=r"""
extern crate self as semio_s_artifact_nest_2d_mut_any;
pub mod diff { pub use crate::{ContourAnchorEdit,ContourPointChange}; }
type Nest2dPoint=[f64;2];
#[derive(Clone,Copy,Debug,PartialEq)] struct Line {to:Nest2dPoint}
#[derive(Clone,Copy,Debug,PartialEq)] struct Arc {to:Nest2dPoint,bulge:f64}
#[derive(Clone,Copy,Debug,PartialEq)] struct Cubic {to:Nest2dPoint,control1:Nest2dPoint,control2:Nest2dPoint}
#[derive(Clone,Copy,Debug,PartialEq)] enum Nest2dSegment {Line(Line),Arc(Arc),Cubic(Cubic)}
impl Nest2dSegment {fn to(&self)->Nest2dPoint{match self {Self::Line(s)=>s.to,Self::Arc(s)=>s.to,Self::Cubic(s)=>s.to}}}
#[derive(Clone,Debug,PartialEq)] struct Nest2dContour {start:Nest2dPoint,segments:Vec<Nest2dSegment>}
#[derive(Clone,Debug,PartialEq)] enum Nest2dStockOutline {Rectangle,Contour(Nest2dContour)}
#[derive(Clone,Debug,PartialEq)] struct Nest2dStock {id:String,outline:Nest2dStockOutline,cost:f64}
#[derive(Debug)] struct Nest2dRefusal;
impl Nest2dRefusal {fn new(_: &str,_:&str,_:&str,_:&str)->Self{Self}}
static HASHES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn inventory_row_source(outline:&Nest2dStockOutline)->String{HASHES.fetch_add(1,std::sync::atomic::Ordering::SeqCst);let checksum=format!("{:?}",outline).bytes().fold(0u64,|acc,v|acc.wrapping_mul(31).wrapping_add(v as u64));format!("nest2d-kind-v1:{:064x}",checksum)}
fn validate_stock(_: &Nest2dStock)->Result<(),Nest2dRefusal>{Ok(())}
GEOMETRY
MOVE
DRAG
mod handles {use super::*; SCENE}
mod scene {pub mod contour_handles {pub use crate::handles::{target_id,parse_target_id};}}
fn main(){
 let count=COUNT;let contour=Nest2dContour{start:[0.,0.],segments:(1..=count).map(|i|Nest2dSegment::Line(Line{to:[i as f64,2.*i as f64]})).collect()};
 let page=handles::page(&contour,OFFSET,Some(SELECTED)).unwrap();assert_eq!((page.page,page.pages),(PAGE,PAGES));assert_eq!(page.handles.len(),32);assert_eq!((page.handles[0].anchor,page.handles[1].anchor,page.handles[30].anchor,page.handles[31].anchor),(0,START,END,count));
 for anchor in 0..=count {let page=handles::page(&contour,OFFSET,Some(anchor)).unwrap();let h=*page.handles.iter().find(|h|h.anchor==anchor).unwrap();let p=handles::anchor_point(&contour,anchor).unwrap();assert_eq!(h.position,[p[0]+OFFSET[0],p[1]+OFFSET[1]]);assert_eq!(handles::hit(&page.handles,h.position,0.),Some(h));}
 let id=STOCK_ID;let target=handles::target_id(id,SELECTED);assert_eq!(handles::parse_target_id(&target),Some((id,SELECTED)));assert!(handles::parse_target_id("stock-contour::4").is_none());
 let mut explicit=contour.clone();explicit.segments.push(Nest2dSegment::Line(Line{to:explicit.start}));assert_eq!(handles::anchor_count(&explicit),count as usize+1);assert!(handles::anchor_point(&explicit,count+1).is_none());
 let square=Nest2dContour{start:[0.,0.],segments:vec![Nest2dSegment::Line(Line{to:[20.,0.]}),Nest2dSegment::Line(Line{to:[20.,20.]}),Nest2dSegment::Line(Line{to:[0.,20.]})]};let stock=Nest2dStock{id:id.into(),outline:Nest2dStockOutline::Contour(square),cost:0.};
 let drag=StockAnchorDrag::capture(&stock,1,OFFSET,ORIGIN).unwrap();let event=drag.at(POINTER).unwrap();assert_eq!(event.edit.point.expected,[20.,0.]);assert_eq!(event.edit.point.replacement,[23.,-2.]);assert!(event.changed(&stock).is_ok());let mut peer=stock.clone();if let Nest2dStockOutline::Contour(c)=&mut peer.outline{c.start[0]-=1.;}assert!(event.changed(&peer).is_err());peer=stock.clone();peer.cost=7.;assert!(event.changed(&peer).is_ok());assert_eq!(drag.to_local([7.,9.]).unwrap().edit.point.replacement,[7.,9.]);assert!(drag.to_local([f64::INFINITY,0.]).is_none());let target=drag.gesture_target();let witness=drag.gesture_base();assert_eq!(witness.len(),10);assert_eq!(witness[0],"stock-contour-v1");let before=HASHES.load(std::sync::atomic::Ordering::SeqCst);let restored=StockAnchorDrag::from_gesture(&target,&witness,ORIGIN).unwrap();for _ in 0..100 {assert_eq!(restored.at(POINTER).unwrap(),event);assert_eq!(restored.marker(POINTER),Some([123.,-22.]));}assert_eq!(HASHES.load(std::sync::atomic::Ordering::SeqCst),before);let mut invalid=witness.clone();invalid[4]="1".into();assert!(StockAnchorDrag::from_gesture(&target,&invalid,ORIGIN).is_none());invalid=witness.clone();invalid[1]="bad".into();assert!(StockAnchorDrag::from_gesture(&target,&invalid,ORIGIN).is_none());invalid=witness.clone();invalid[2]="NaN".into();assert!(StockAnchorDrag::from_gesture(&target,&invalid,ORIGIN).is_none());assert!(StockAnchorDrag::from_gesture("stock-contour::1",&witness,ORIGIN).is_none());invalid=witness.clone();invalid[2]="1".repeat(33);assert!(StockAnchorDrag::from_gesture(&target,&invalid,ORIGIN).is_none());invalid=witness.clone();invalid[1].replace_range(15..16,"F");assert!(StockAnchorDrag::from_gesture(&target,&invalid,ORIGIN).is_none());assert!(StockAnchorDrag::from_gesture(&target,&witness[..9],ORIGIN).is_none());assert!(StockAnchorDrag::from_gesture(&target,&witness,[f64::INFINITY,0.]).is_none());assert!(drag.at([f64::NAN,0.]).is_none());assert!(StockAnchorDrag::capture(&stock,4,OFFSET,ORIGIN).is_none());
 let cubic=Nest2dContour{start:[0.,0.],segments:vec![Nest2dSegment::Cubic(Cubic{control1:[2.,0.],control2:[8.,0.],to:[10.,0.]}),Nest2dSegment::Cubic(Cubic{control1:[10.,2.],control2:[10.,8.],to:[10.,10.]}),Nest2dSegment::Line(Line{to:[0.,10.]})]};let cubic_stock=Nest2dStock{id:"cubic".into(),outline:Nest2dStockOutline::Contour(cubic),cost:0.};let cubic_drag=StockAnchorDrag::capture(&cubic_stock,1,[0.,0.],[10.,0.]).unwrap();let restored=StockAnchorDrag::from_gesture(&cubic_drag.gesture_target(),&cubic_drag.gesture_base(),[10.,0.]).unwrap();let event=restored.to_local([12.,3.]).unwrap();assert_eq!(event.edit.point.replacement,[12.,3.]);assert_eq!(event.edit.incoming.unwrap().replacement,[10.,3.]);assert_eq!(event.edit.outgoing.unwrap().replacement,[12.,5.]);assert!(event.changed(&cubic_stock).is_ok());
 println!("Actual bounded projection, exact hit, copy-local guarded edit and peer refusal passed");
}
"""
code=code.replace("GEOMETRY",geo).replace("MOVE",move).replace("DRAG",drag).replace("SCENE",scene)
for key,value in [("COUNT",fixture["segments"]),("SELECTED",fixture["selected"]),("PAGE",fixture["page"]),("PAGES",fixture["pages"]),("START",fixture["expectedFirstInterior"]),("END",fixture["expectedLastInterior"]),("STOCK_ID",fixture["stockId"]),("OFFSET",fixture["offset"]),("ORIGIN",fixture["origin"]),("POINTER",fixture["pointer"])]:
    if isinstance(value,list): value="["+",".join(str(float(x)) for x in value)+"]"
    else: value=json.dumps(value)
    code=re.sub(r"\b"+key+r"\b",lambda _:value,code)
generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="contour-handles-",dir=generated) as work:
    source=Path(work)/"check.rs";binary=Path(work)/"check";source.write_text(code)
    subprocess.run(["rustup","run","stable","rustc","--edition=2021","-Awarnings",str(source),"-o",str(binary)],check=True)
    subprocess.run([str(binary)],check=True)
print("SQLite independently verified page range and copy-local pointer delta")
