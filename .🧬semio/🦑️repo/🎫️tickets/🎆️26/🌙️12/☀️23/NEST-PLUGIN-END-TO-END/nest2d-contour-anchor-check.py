from pathlib import Path
import json, subprocess, tempfile

root = Path.cwd()
subset = next(root.glob("✏️s/*plugins/*nest/*artifacts/*2d/*standards/*1/*subsets/*any"))
geometry = next(subset.glob("*schema/*diff/*anchor/*.rs")).read_text()
diff = next(subset.glob("*schema/*diff/*.rs")).read_text()
mutation = next(subset.glob("*schema/*mutations/*move-stock-anchor/*.rs")).read_text()
fixture = json.loads(next(subset.glob("*schema/*mutations/*tests/*fixtures/contour-anchor.json")).read_text())

stock_edit = next(subset.glob("*schema/*mutations/*change-stock/🦀️.rs")).read_text()
stock_successor = next(subset.glob("*schema/*mutations/*change-stock/*diff/*.rs")).read_text()
fields = json.loads((subset / "🧪️tests/🧫️fixtures/stock-field-concurrency.json").read_text())

def block(source, marker):
    start = source.index(marker)
    brace = source.index("{", start)
    depth, end = 1, brace + 1
    while depth:
        depth += (source[end] == "{") - (source[end] == "}")
        end += 1
    return source[start:end]

def point(p): return "[" + ",".join(repr(float(x)) for x in p) + "]"
def contour(c):
    segments=[]
    for seg in c["segments"]:
        kind, data = next(iter(seg.items()))
        if kind == "Line": segments.append("Nest2dSegment::Line(Line{to:"+point(data["to"])+"})")
        elif kind == "Arc": segments.append("Nest2dSegment::Arc(Arc{to:"+point(data["to"])+",bulge:"+repr(float(data["bulge"]))+"})")
        else: segments.append("Nest2dSegment::Cubic(Cubic{to:"+point(data["to"])+",control1:"+point(data["control1"])+",control2:"+point(data["control2"])+"})")
    return "Nest2dContour{start:"+point(c["start"])+",segments:vec!["+",".join(segments)+"]}"

geo="\n".join(line for line in geometry.splitlines() if not line.lstrip().startswith(("use ","#[", "//!")))
geo=geo.replace("pub struct ContourPointChange", "#[derive(Clone,Copy,Debug,PartialEq)]\npub struct ContourPointChange").replace("pub struct ContourAnchorEdit", "#[derive(Clone,Debug,PartialEq)]\npub struct ContourAnchorEdit")
patch="#[derive(Clone,Debug,Default,PartialEq)]\n"+block(diff,"pub struct Nest2dStockPatch")+"\n"+block(diff,"impl Nest2dStockPatch")+"\n"+block(diff,"impl protocol::list_delta::RowPatch<Nest2dStock>")
event="#[derive(Clone,Debug,PartialEq)]\n"+block(mutation,"pub struct MoveStockAnchor")+"\n"+block(mutation,"impl MoveStockAnchor")
margin_macro = block(diff, "macro_rules! nest_patch")
margin_macro = "\n".join(line for line in margin_macro.splitlines() if not line.lstrip().startswith("#[value"))
margin_macro = margin_macro.replace("ToValue, FromValue, protocol::__value_derive::RetireOwned", "")
margin_decl = "nest_patch!(Nest2dMarginPatch for Nest2dMargin { plain { left: f64, right: f64, top: f64, bottom: f64 } optional { } });"
field_edit = "#[derive(Clone,Debug,PartialEq)]\n"+block(stock_edit,"pub enum StockFieldEdit")+"\n"+block(stock_edit,"impl StockFieldEdit")
change_stock = "#[derive(Clone,Debug,PartialEq)]\n"+block(stock_edit,"pub struct ChangeStock")+"\n"+block(stock_edit,"impl ChangeStock")
stock_changed = block(stock_successor, "pub(super) fn changed").replace("pub(super) fn changed(payload: &super::ChangeStock", "fn changed(payload: &ChangeStock")
checks=[]
for case in fixture["cases"]:
    if "after" not in case: continue
    index=case["anchor"];c=case["before"];old=c["start"] if index==0 else next(iter(c["segments"][index-1].values()))["to"]
    target=[old[i]+case["delta"][i] for i in range(2)]
    checks.append("{ let original="+contour(c)+"; let expected="+contour(case["after"])+"; let edit=ContourAnchorEdit::from_drag(&original,"+str(index)+","+point(target)+").unwrap(); let mut after=original.clone(); assert!(edit.apply(&mut after)); assert_eq!(after,expected); assert!(edit.inverse().apply(&mut after)); assert_eq!(after,original); }")
code=r"""
type Nest2dPoint=[f64;2];
#[derive(Clone,Copy,Debug,PartialEq)] struct Line{to:Nest2dPoint}
#[derive(Clone,Copy,Debug,PartialEq)] struct Arc{to:Nest2dPoint,bulge:f64}
#[derive(Clone,Copy,Debug,PartialEq)] struct Cubic{to:Nest2dPoint,control1:Nest2dPoint,control2:Nest2dPoint}
#[derive(Clone,Copy,Debug,PartialEq)] enum Nest2dSegment{Line(Line),Arc(Arc),Cubic(Cubic)}
impl Nest2dSegment{fn to(&self)->Nest2dPoint{match self{Self::Line(s)=>s.to,Self::Arc(s)=>s.to,Self::Cubic(s)=>s.to}}}
#[derive(Clone,Debug,PartialEq)] struct Nest2dContour{start:Nest2dPoint,segments:Vec<Nest2dSegment>}
#[derive(Clone,Debug,PartialEq)] enum Nest2dStockOutline{Contour(Nest2dContour),Rectangle}
#[derive(Clone,Debug,PartialEq,Default)] struct Nest2dZone;
#[derive(Clone,Debug,PartialEq,Default)] struct Nest2dMargin{left:f64,right:f64,top:f64,bottom:f64}
#[derive(Clone,Debug,PartialEq,Default)] struct Nest2dOptionalText{value:Option<String>}
#[derive(Clone,Debug,PartialEq,Default)] struct Nest2dOptionalNumber{value:Option<f64>}
#[derive(Clone,Debug,PartialEq)] struct Nest2dStock{id:String,outline:Nest2dStockOutline,holes:Vec<Nest2dContour>,zones:Vec<Nest2dZone>,quantity:u32,cost:f64,remnant:bool,margin:Nest2dMargin,label:Option<String>,material:Option<String>,thickness:Option<f64>,grain_degrees:Option<f64>}
#[derive(Debug)] struct Nest2dRefusal;
impl Nest2dRefusal { fn new(_: &str,_:&str,_:&str,_:&str)->Self{Self} }
fn inventory_row_source<T:std::fmt::Debug>(row:&T)->String{format!("{:?}",row)}
fn validate_stock(_: &Nest2dStock)->Result<(),Nest2dRefusal>{Ok(())}
mod protocol {
 #[derive(Clone,Copy)] pub struct ApplyCapability;
 #[derive(Debug)] pub struct MutationApplyError;
 impl MutationApplyError { pub fn new(_: &str,_:&str)->Self{Self} }
 pub mod list_delta { use super::*; pub trait RowPatch<R>{fn commit_into(&self,row:&mut R,capability:ApplyCapability)->Result<(),MutationApplyError>;fn inverse(&self,row:&R)->Self;fn absorb(&mut self,later:Self);fn is_empty(&self)->bool;} }
}
use protocol::list_delta::RowPatch;
GEOMETRY
MARGIN
PATCH
STOCK_FIELD
EVENT
fn main(){
 CHECKS
 let original=BASE;
 let edit=ContourAnchorEdit::from_drag(&original,2,[12.,11.]).unwrap();
 let mut stock=Nest2dStock{id:"sheet".into(),outline:Nest2dStockOutline::Contour(original.clone()),holes:vec![],zones:vec![],quantity:1,cost:4.,remnant:false,margin:Nest2dMargin::default(),label:None,material:None,thickness:None,grain_degrees:None};
 let event=MoveStockAnchor{id:stock.id.clone(),source:inventory_row_source(&stock.outline),edit:edit.clone()};
 stock.cost=7.;let after=event.changed(&stock).unwrap();assert_eq!(after.cost,7.);assert!(event.changed(&after).is_err());
 let mut first=Nest2dStockPatch{contour_edits:vec![edit.clone()],..Default::default()};
 let second=Nest2dStockPatch{contour_edits:vec![edit.inverse()],..Default::default()};
 first.absorb(second);let mut composed=stock.clone();first.commit_into(&mut composed,protocol::ApplyCapability).unwrap();assert_eq!(composed,stock);
 let mut forward=stock.clone();let patch=Nest2dStockPatch{contour_edits:vec![edit],..Default::default()};patch.commit_into(&mut forward,protocol::ApplyCapability).unwrap();let undo=patch.inverse(&stock);undo.commit_into(&mut forward,protocol::ApplyCapability).unwrap();assert_eq!(forward,stock);
 let replacement=Nest2dStockPatch{outline:Some(Nest2dStockOutline::Rectangle),..Default::default()};let mut composed=patch;composed.absorb(replacement);let mut after=stock.clone();composed.commit_into(&mut after,protocol::ApplyCapability).unwrap();assert_eq!(after.outline,Nest2dStockOutline::Rectangle);
 let mut later=Nest2dStockPatch{outline:Some(Nest2dStockOutline::Contour(original.clone())),..Default::default()};let fresh=ContourAnchorEdit::from_drag(&original,2,[12.,11.]).unwrap();later.absorb(Nest2dStockPatch{contour_edits:vec![fresh],..Default::default()});let mut replaced=stock.clone();replaced.outline=Nest2dStockOutline::Rectangle;let before=replaced.clone();let reverse=later.inverse(&before);later.commit_into(&mut replaced,protocol::ApplyCapability).unwrap();assert_ne!(replaced,before);reverse.commit_into(&mut replaced,protocol::ApplyCapability).unwrap();assert_eq!(replaced,before);
 let mut forged=ContourAnchorEdit::from_drag(&original,2,[12.,11.]).unwrap();forged.outgoing.as_mut().unwrap().replacement[0]+=1.;let mut untouched=original.clone();assert!(!forged.apply(&mut untouched));assert_eq!(untouched,original);
 let mut precise=original.clone();if let Nest2dSegment::Cubic(c)=&mut precise.segments[2]{c.control1=[1e16,3.141592653589793];}let exact=precise.clone();let rounded=ContourAnchorEdit::from_drag(&precise,2,[10.1,10.1]).unwrap();assert!(rounded.apply(&mut precise));assert!(rounded.inverse().apply(&mut precise));assert_eq!(precise,exact);
 let mut implicit=IMPLICIT;let last=implicit.segments.len() as u32;let bad=ContourAnchorEdit::from_drag(&implicit,last,implicit.start).unwrap();assert!(!bad.apply(&mut implicit));
 stock.cost=COST_BEFORE;
 stock.margin=Nest2dMargin{left:LEFT_BEFORE,right:RIGHT_BEFORE,top:2.0,bottom:3.0};
 let cost=ChangeStock{id:stock.id.clone(),edit:StockFieldEdit::Cost{expected:stock.cost,replacement:COST_AFTER}};
 let left=ChangeStock{id:stock.id.clone(),edit:StockFieldEdit::MarginLeft{expected:stock.margin.left,replacement:LEFT_AFTER}};
 let right=ChangeStock{id:stock.id.clone(),edit:StockFieldEdit::MarginRight{expected:stock.margin.right,replacement:RIGHT_AFTER}};
 let moved=event.changed(&stock).unwrap();
 let with_cost=changed(&cost,&moved).unwrap();
 assert_eq!(with_cost,event.changed(&changed(&cost,&stock).unwrap()).unwrap());
 let undo=ChangeStock{id:stock.id.clone(),edit:cost.edit.inverse()};
 assert_eq!(changed(&undo,&with_cost).unwrap(),moved);
 assert!(changed(&cost,&with_cost).is_err());
 let left_first=changed(&left,&stock).unwrap();
 let both=changed(&right,&left_first).unwrap();
 assert_eq!(both,changed(&left,&changed(&right,&stock).unwrap()).unwrap());
 assert_eq!(both.margin.top,2.0);
 let mut patch=Nest2dStockPatch::between(&stock,&left_first);
 patch.absorb(Nest2dStockPatch::between(&left_first,&both));
 assert!(patch.margin.as_ref().unwrap().top.is_none());
 let mut applied=stock.clone();
 patch.commit_into(&mut applied,protocol::ApplyCapability).unwrap();
 assert_eq!(applied,both);
 let inverse=patch.inverse(&stock);
 inverse.commit_into(&mut applied,protocol::ApplyCapability).unwrap();
 assert_eq!(applied,stock);
 let label=ChangeStock{id:stock.id.clone(),edit:StockFieldEdit::Label{expected:None,replacement:Some(LABEL_AFTER.into())}};
 assert_eq!(changed(&label,&stock).unwrap().label.as_deref(),Some(LABEL_AFTER));
 println!("Actual contour and guarded stock edits, inverse and ordered stock patch composition passed");
}
"""
code=code.replace("GEOMETRY",geo).replace("MARGIN",margin_macro+"\n"+margin_decl).replace("PATCH",patch).replace("STOCK_FIELD",field_edit+"\n"+change_stock+"\n"+stock_changed).replace("EVENT",event).replace("CHECKS","\n".join(checks)).replace("BASE",contour(fixture["cases"][0]["before"])).replace("IMPLICIT",contour(fixture["cases"][2]["before"]))
for symbol, value in {
    "COST_BEFORE": fields["cost"]["expected"], "COST_AFTER": fields["cost"]["replacement"],
    "LEFT_BEFORE": fields["marginLeft"]["expected"], "LEFT_AFTER": fields["marginLeft"]["replacement"],
    "RIGHT_BEFORE": fields["marginRight"]["expected"], "RIGHT_AFTER": fields["marginRight"]["replacement"],
    "LABEL_AFTER": fields["label"]["replacement"],
}.items():
    code = code.replace(symbol, json.dumps(value))

generated=Path(__file__).parent/"🗑️generated";generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="contour-anchor-",dir=generated) as work:
    source=Path(work)/"check.rs";binary=Path(work)/"check";source.write_text(code)
    subprocess.run(["rustup","run","stable","rustc","--edition=2021","-Awarnings",str(source),"-o",str(binary)],check=True)
    subprocess.run([str(binary)],check=True)
