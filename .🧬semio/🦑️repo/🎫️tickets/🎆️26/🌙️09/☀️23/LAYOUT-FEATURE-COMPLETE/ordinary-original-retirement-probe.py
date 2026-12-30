"""🧪 Exercise the production placement and retirement transitions without rebuilding the guest."""
import json
from pathlib import Path
import subprocess
import sys


editor, scratch = map(Path, sys.argv[1:3])
scratch.mkdir(parents=True, exist_ok=True)
plane = editor / "⚙️engine/📤️export/🖼️original-image"
fidelity = (plane / "🦀️.rs").read_text(encoding="utf-8")
work = editor / "📤️export-tool-job/🧵️retained"
queue = (work / "🦀️.rs").read_text(encoding="utf-8")
original = (work / "🖼️original-image.rs").read_text(encoding="utf-8")
picture = (editor / "⚙️engine/📤️export/🎨️faithful-primitives/🦀️.rs").read_text(encoding="utf-8")
law = json.loads((plane / "ordinary-preview.json").read_text(encoding="utf-8"))
policy = [
    dict(row, original=row["enabled"] and row["state"] == "ready" and row["artifact"] == ""
         and (not row["proxy"] or row["address"].startswith("blake3:")))
    for row in law["sourceChoices"]
]
assert law["sourceChoices"] == policy
assert all(case["fallback"] == (case["reason"] != "corrupt") for case in law["rejections"])


def between(source, first, last):
    return source[source.index(first):source.index(last, source.index(first) + len(first))]


prepare = between(fidelity, "fn ordinary_image_prefers_original", "impl LayoutExportJob {")
choice = between(fidelity, "    pub(super) fn requires_original_image", "    /// 📏 Quotes the signature")
retire = between(original, "    pub(super) fn reject(", "    pub(super) fn close_demand(")
empty = between(original, "    pub(super) fn terminal_is_empty(", "    fn move_demand<T>")
finish = between(queue, " fn finished_image_demand(", " fn close_demand(")
decline = between(queue, "fn rejection_allows_ordinary_preview", "impl LayoutOriginalExportWork {")
codec = between(picture, "pub(super) const UNREADABLE_IMAGE", "fn image_proxy_fields")
prefix = r"""
use std::{marker::PhantomData,mem::size_of};
#[derive(Clone,Copy,Debug)] enum DocumentOriginalReadRejection{Missing{link_known:bool},Unavailable,Corrupt}
#[derive(Clone,Copy,Debug)] struct ValueError(&'static str);
#[derive(Clone,Copy,Debug)] enum ValueRefusalKind{InvalidValue}
impl ValueError {
 fn literal(_:ValueRefusalKind,message:&'static str)->Self{Self(message)}
 fn invariant(message:&'static str)->Self{Self(message)}
}
type OriginalTurnFailure=ValueError;
fn invalid(message:&'static str)->ValueError{ValueError(message)}
#[derive(Clone,Copy,Default)] struct RetirementDemand{copy_bytes:usize,depth:usize}
#[derive(Default)] struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
fn sum(a:RetirementDemand,b:RetirementDemand)->Result<RetirementDemand,ValueError>{
 Ok(RetirementDemand{copy_bytes:a.copy_bytes+b.copy_bytes,depth:a.depth.max(b.depth)})
}
struct StepContext<'a>{operation:usize,fuel:u64,copy:usize,depth:usize,cancelled:bool,used:usize,life:PhantomData<&'a ()>}
impl StepContext<'_>{
 fn operation(&self)->usize{self.operation}
 fn generation(&self)->usize{1}
 fn is_cancelled(&self)->bool{self.cancelled}
 fn should_yield(&self)->bool{false}
 fn fuel_remaining(&self)->u64{self.fuel}
 fn admit_work_step(&self,demand:RetirementDemand)->Result<bool,ValueError>{Ok(demand.copy_bytes<=self.copy&&demand.depth<=self.depth)}
 fn consume_retained(&mut self,progress:RetainedCloneProgress)->Result<(),ValueError>{self.used+=progress.copied_items;self.copy=self.copy.checked_sub(progress.copied_bytes).ok_or(ValueError("unfunded copy"))?;Ok(())}
 fn consume_fuel(&mut self,amount:u64){self.fuel-=amount;}
}
#[derive(Clone,Copy,PartialEq,Eq)] enum LayoutExportKind{Svg}
#[derive(PartialEq,Eq)] enum ExportStage{Encode}
struct ImageLink{state:Option<String>,artifact_kind:String,artifact_ref:String,hash:String,proxy_data_url:Option<String>}
struct Snapshot{links:Vec<ImageLink>}
struct Request{snapshot:Snapshot,kind:LayoutExportKind}
struct Cards;
impl Cards{fn wanted_original(&self)->Option<usize>{None}}
struct PaintOwners{pending_svg:Option<()>,pending_raster:Option<()>}
struct FidelityState{item:usize,prepared:bool,owners:PaintOwners,original_decoder:Option<()>}
enum PdfItem{Image{link:Option<usize>,proxy:Option<String>,placeholder:bool,original_preview:bool,raster:Option<()>},Other}
struct Plan(Vec<PdfItem>);
impl Plan{
 fn get(&self,at:usize)->Option<&PdfItem>{self.0.get(at)}
 fn get_mut(&mut self,at:usize)->Option<&mut PdfItem>{self.0.get_mut(at)}
 fn entry_depth(&self,at:usize)->Result<usize,ValueError>{self.get(at).map(|_|2).ok_or(ValueError("no item depth"))}
}
struct LayoutExportJob{source_identity:(usize,usize),closing:bool,original_images:bool,cards:Cards,stage:ExportStage,fidelity:Option<FidelityState>,pdf_items:Plan,request:Option<Request>}
impl LayoutExportJob{
 fn admit_image_owner(&self,index:usize,kind:LayoutExportKind,cx:&StepContext<'_>)->Result<(),ValueError>{
   if (cx.operation(),cx.generation())!=self.source_identity||self.required_original_image()!=Some(index)||self.request.as_ref().is_none_or(|request|request.kind!=kind){Err(ValueError("owner changed"))}else{Ok(())}
 }
 fn wants_card_original(&self,_:usize)->bool{false}
 fn reject_corrupt_original_card_asset(&mut self,_:usize){panic!("ordinary test reached card")}
 fn reject_original_card_asset(&mut self,_:usize){panic!("ordinary test reached card")}
LAYOUT_CHOICE
}
struct ControlledRetirement(bool);
impl ControlledRetirement{fn terminal_is_empty(&self)->bool{self.0}}
struct OriginalImage{index:usize,card:bool,releasing:bool,rejection:Option<DocumentOriginalReadRejection>,reader:ControlledRetirement,pages:Option<ControlledRetirement>}
impl OriginalImage{
RETIRE_READER
}
struct LayoutOriginalExportWork{image:Option<OriginalImage>,inner:Option<LayoutExportJob>}
impl LayoutOriginalExportWork{
 fn transition<T>()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<T>(),depth:1}}
 fn consume(cx:&mut StepContext<'_>,demand:RetirementDemand,_:usize)->Result<(),ValueError>{
  cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes})
 }
FINISH_IMAGE
}
REJECT_POLICY
UNREADABLE
"""


def literal(value):
    return json.dumps(value, ensure_ascii=False)


choose = ",\n".join(
    "(" + ",".join([literal(row["enabled"]), literal(row["state"]), literal(row["address"]), literal(row["proxy"]),
                     literal(row["artifact"]), literal(row["original"])]) + ")" for row in law["sourceChoices"]
)
reason = {
    "missing-known": "DocumentOriginalReadRejection::Missing{link_known:true}",
    "missing-unknown": "DocumentOriginalReadRejection::Missing{link_known:false}",
    "unavailable": "DocumentOriginalReadRejection::Unavailable",
    "corrupt": "DocumentOriginalReadRejection::Corrupt",
}
rejections = ",\n".join("(" + reason[row["reason"]] + "," + literal(row["fallback"]) + ")" for row in law["rejections"])
main = r"""
fn run(rejection:DocumentOriginalReadRejection,fall_back:bool,allow_preview:bool) {
 let link=ImageLink{state:Some("ready".into()),artifact_kind:String::new(),artifact_ref:String::new(),
   hash:"blake3:address".into(),proxy_data_url:allow_preview.then(||"preview".into())};
 let frame=||PdfItem::Image{link:Some(0),proxy:None,placeholder:false,original_preview:false,raster:None};
 let job=LayoutExportJob{source_identity:(4,1),closing:false,original_images:true,cards:Cards,stage:ExportStage::Encode,
   fidelity:Some(FidelityState{item:0,prepared:false,owners:PaintOwners{pending_svg:None,pending_raster:None},original_decoder:None}),
   pdf_items:Plan(vec![frame(),frame()]),request:Some(Request{snapshot:Snapshot{links:vec![link]},kind:LayoutExportKind::Svg})};
 let image=OriginalImage{index:0,card:false,releasing:false,rejection:None,reader:ControlledRetirement(false),pages:Some(ControlledRetirement(false))};
 let mut work=LayoutOriginalExportWork{image:Some(image),inner:Some(job)};
 work.image.as_mut().unwrap().reject(rejection);
 assert!(work.image.as_ref().unwrap().is_releasing());
 let mut cx=StepContext{operation:4,fuel:100,copy:2000,depth:100,cancelled:false,used:0,life:PhantomData};
 assert!(work.finish_image(&mut cx).is_err());
 work.image.as_mut().unwrap().reader.0=true;
 assert!(work.finish_image(&mut cx).is_err());
 assert_eq!(cx.used,0,"cannot decide fallback while either owner is retained");
 work.image.as_mut().unwrap().pages.as_mut().unwrap().0=true;

 if fall_back&&allow_preview {
   let (image,inner)=(work.image.as_ref().unwrap(),work.inner.as_ref().unwrap());
   let demand=LayoutOriginalExportWork::finished_image_demand(image,inner).unwrap();
   assert_eq!(demand.copy_bytes, size_of::<OriginalImage>()+size_of::<bool>());
   assert_eq!(demand.depth,2);
   cx.cancelled=true;
   work.finish_image(&mut cx).unwrap();
   assert_eq!(work.inner.as_ref().unwrap().required_original_image(),Some(0));
   cx.cancelled=false;
   cx.copy=0;
   work.finish_image(&mut cx).unwrap();
   assert!(work.image.is_some());
   assert_eq!(cx.used,0);
   cx.copy=2000;
   cx.fuel=1;
   work.finish_image(&mut cx).unwrap();
   assert!(work.image.is_some(),"a placement may not switch under a one-turn fuel remainder");
   assert_eq!(work.inner.as_ref().unwrap().required_original_image(),Some(0));
   cx.fuel=100;
   cx.operation=5;
   assert!(work.finish_image(&mut cx).is_err());
   assert_eq!(work.inner.as_ref().unwrap().required_original_image(),Some(0));
   cx.operation=4;
   work.finish_image(&mut cx).unwrap();
   assert_eq!(cx.used,2);
   assert!(work.image.is_none());
   let inner=work.inner.as_mut().unwrap();
   assert_eq!(inner.required_original_image(),None);
   inner.fidelity.as_mut().unwrap().item=1;
   assert_eq!(inner.required_original_image(),Some(0));
 }else{
   let error=work.finish_image(&mut cx).unwrap_err();
   assert!(error.0.contains(if fall_back {"preview are unavailable"} else {"integrity check"}));
   assert_eq!(cx.used,0);
   assert_eq!(work.inner.as_ref().unwrap().required_original_image(),Some(0));
 }
}
fn main(){
 for (enabled,state,address,proxy,artifact,expected) in [CHOOSE] {
  let link=ImageLink{state:Some(state.into()),artifact_kind:artifact.into(),artifact_ref:String::new(),
    hash:address.into(),proxy_data_url:proxy.then(||"preview".into())};
  assert_eq!(ordinary_image_prefers_original(enabled,&link),expected);
 }
 for (rejection,expected) in [REJECTIONS] {
  assert_eq!(rejection_allows_ordinary_preview(rejection),expected);
  run(rejection,expected,true);
  run(rejection,expected,false);
 }
 let (mut placeholder,mut mark)=(false,String::new());
 assert!(unreadable(&mut placeholder,&mut mark,true).is_err());
 assert!(!placeholder);
 assert!(unreadable(&mut placeholder,&mut mark,false).is_ok());
 assert!(placeholder);
}
""".replace("CHOOSE", choose).replace("REJECTIONS", rejections)
witness = prefix.replace("LAYOUT_CHOICE", choice).replace("RETIRE_READER", retire + empty).replace("FINISH_IMAGE", finish).replace("REJECT_POLICY", decline).replace("UNREADABLE", codec).replace("pub(super) ", "")
exe = scratch / ("placed-original.exe" if sys.platform == "win32" else "placed-original")
subprocess.run(
    ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2024", "-Awarnings", "-o", str(exe), "-"],
    text=True, input="\n".join([prepare, witness, main]), check=True,
)
subprocess.run([str(exe.resolve())], check=True)
print("Actual placement policy and release decisions preserve two exact owners, cancellation, grants, scope, per-placement state, and corruption refusal.")
