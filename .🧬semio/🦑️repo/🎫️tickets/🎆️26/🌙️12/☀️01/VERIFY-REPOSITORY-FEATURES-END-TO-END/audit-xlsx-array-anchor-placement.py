"""🧪 Exercise the live array anchor placement against an independent XML parser."""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import xml.etree.ElementTree as ET

ticket = Path(__file__).parent
repo = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
cases = json.loads((ticket / "xlsx-array-anchor-placement-law.json").read_text())
module = next(repo.rglob("🧭️canonical-edit/🦀️.rs")).read_text()
placement = next(repo.rglob("📐️cell-placement/🦀️.rs")).read_text()
vocab = next(repo.rglob("🗣️vocabulary/🦀️.rs"))
lexemes = (vocab.parent/"array-anchor-lexemes.rs").read_text()
coordinates = "use std::io::{Cursor, Write};\n" + lexemes[lexemes.index("const REFERENCE_BYTES"):lexemes.index("/// 🏷")].replace("pub(super) fn decimal_row","fn decimal_row")
column = vocab.read_text()
start = column.index("fn column_letter_in(")
coordinates += "\nconst XLSX_MAX_COLUMN:u32=16_383; const XLSX_MAX_ROW:u32=1_048_576;\n" + column[start:column.index("\n}",start)+2]

site = module[module.index("#[non_exhaustive]\npub struct ArrayAnchorPlacement"):module.index("///", module.index("pub struct ArrayAnchorPlacement"))]
methods = module[module.index("    pub fn anchor_placement("):module.index("    /// 📍 Projects the exact validated original part")] + module[module.index("    fn insertion_site("):module.index("    /// 📦️ Prepares the forward diff")]
probe = placement[placement.index("#[derive(Clone, Copy, Debug, Default)]"):placement.index("/// 📐️ Finds the span")]
helpers = r'''
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct ProbeAllocator;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for ProbeAllocator {
 unsafe fn alloc(&self, layout: Layout)->*mut u8 { ALLOCATIONS.fetch_add(1,Ordering::Relaxed); unsafe {System.alloc(layout)} }
 unsafe fn dealloc(&self, ptr:*mut u8, layout:Layout) {unsafe {System.dealloc(ptr,layout)}}
}
#[global_allocator] static ALLOCATOR: ProbeAllocator = ProbeAllocator;
fn allocation_free<R>(f: impl FnOnce()->R)->R {
 let before=ALLOCATIONS.load(Ordering::Relaxed);
 let value=f();
 assert_eq!(ALLOCATIONS.load(Ordering::Relaxed),before);
 value
}
mod cell_address { pub struct XlsxWorksheetAddress {pub node_path: Vec<usize>} }
struct Part { document: Document }
struct Document { root: Option<XmlNode> }
struct Snapshot { xml_parts: Vec<Part> }
struct Creation { worksheet: cell_address::XlsxWorksheetAddress, first_row:u32, first_col:u32, last_row:u32, last_col:u32 }
struct Vacancy { site:usize, row:Option<usize>, probe:WorksheetInsertionProbe }
impl Vacancy {
 fn is_retiring(&self)->bool{false}
 fn is_complete(&self)->bool{true}
 fn sheet_data_index(&self,_:&XmlNode)->Result<usize,&'static str>{Ok(self.site)}
 fn insertion_placement(&self)->Result<(Option<usize>,WorksheetInsertionProbe),&'static str>{Ok((self.row,self.probe))}
}
struct ArrayCreationPreview {refused:bool, vacancy:Vacancy, creation:Option<Creation>, snapshot:Arc<Snapshot>, part_index:usize, scratch:usize}
impl ArrayCreationPreview {fn matches_snapshot(&self,owner:&Arc<XlsxSnapshot>)->bool{Arc::ptr_eq(&self.snapshot,owner)}}
enum XmlNode { Element { name:String, children:Vec<XmlNode> } }
enum WorksheetAxis { Rows, Columns(u32) }
impl WorksheetAxis { fn implicit_static(&self,previous:Option<u32>)->Result<u32,&'static str>{Ok(previous.map_or(1,|x|x+1))} }
fn element(name:&str,children:Vec<XmlNode>)->XmlNode { XmlNode::Element{name:name.into(),children} }
'''
preview = next(repo.rglob("🎮️commands/array-preview.rs")).read_text()
def receiver_method(name):
    start=preview.index("    pub fn "+name)
    return preview[start:preview.index("\n    }",start)+7]
receiver = "\n".join(receiver_method(name) for name in ("anchor_placement_demand(", "anchor_placement<'a>("))

host = r'''use std::{mem::size_of,sync::Arc};
type XlsxSnapshot=Snapshot;
#[derive(Clone, Copy, Default)] struct RetirementDemand {copy_bytes:usize,depth:usize}
#[derive(Default)] struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
struct RetainedWorkOutcome{result:Result<RetainedCloneStep,ValueError>,work:u64}
#[derive(Debug)] struct ValueError(&'static str);
impl ValueError{fn invariant(value:&'static str)->Self{Self(value)}}
type OriginalTurnFailure=ValueError;
struct Effect(u64);
impl Effect{
 fn performed(&mut self, work:u64)->Result<bool,ValueError>{self.0+=work;Ok(true)}
 fn performed_work(&self)->u64{self.0}
}
struct StepContext<'a>{source:u8,cap:usize,items:usize,work:u64,cancelled:bool,receipt_refused:bool,marker:std::marker::PhantomData<&'a()>}
impl StepContext<'_>{fn new(source:u8,cap:usize)->Self{Self{source,cap,items:1,work:0,cancelled:false,receipt_refused:false,marker:std::marker::PhantomData}}}
struct OriginalWorksheetRead{source:u8,lease:(usize,u16,u64),owner:Arc<XlsxSnapshot>}
impl OriginalWorksheetRead{
 fn matches_turn(&self,cx:&StepContext<'_>)->bool{self.source==cx.source}
 fn lease(&self)->Option<(usize,u16,u64)>{Some(self.lease)}
 fn matches(&self,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>)->bool{generation==1&&revision==[2;32]&&Arc::ptr_eq(&self.owner,owner)}
}
struct Binding(u8);
impl Binding{fn matches(&self,cx:&StepContext<'_>)->bool{self.0==cx.source}}
struct NumericPreview{preview:Option<ArrayCreationPreview>,settled:bool,binding:Binding,lease:(usize,u16,u64),overlap_growth:Option<()>}
mod lookup{pub mod scratch{
 use crate::*;
 pub fn run_work(cx:&mut StepContext<'_>,d:RetirementDemand,run:impl FnOnce(&mut Effect)->RetainedWorkOutcome)->Result<bool,OriginalTurnFailure>{
  if cx.cancelled||cx.items==0||cx.cap<d.copy_bytes{return Ok(false)}
  let mut effect=Effect(0);
  let turn=run(&mut effect);
  cx.work+=turn.work;
  if cx.receipt_refused{return Err(ValueError::invariant("receipt refused"));}
  Ok(match turn.result?{
   RetainedCloneStep::Progress(p)=>{assert_eq!(p.copied_items,0);false},
   RetainedCloneStep::Complete(p)=>{assert_eq!((p.copied_items,p.copied_bytes),(1,d.copy_bytes));true},
  })
 }
}}
'''
placed = preview[preview.index("fn paid_anchor_placement"):preview.index("fn pay_formula_return")]
tests = []
for case in cases:
    root = ET.fromstring(case["xml"])
    names = {node.tag.split("}")[-1]: i for i, node in enumerate(root)}
    sheet_data = root[names["sheetData"]]
    row = next((i for i, node in enumerate(sheet_data) if node.attrib.get("r") == str(case["row"])), None)
    if row is None:
        siblings = list(sheet_data)
        target = case["row"]
        positions = [int(x.attrib["r"]) for x in siblings]
        parent = sheet_data
    else:
        siblings = list(sheet_data[row])
        target = case["column"]
        positions = [ord(x.attrib["r"][0])-ord("A") for x in siblings]
        parent = sheet_data[row]
    index = next((i for i, pos in enumerate(positions) if pos >= target), len(positions))
    rows = ", ".join('element("row",vec!['+",".join('element("c",vec![])' for _ in r)+'])' for r in sheet_data)
    row_code = "None" if row is None else f"Some({row})"
    records = "".join(f"probe.record({i},{ordinal},true,{target});" for i, ordinal in enumerate(positions))
    parent_name = parent.tag.split("}")[-1]
    tests.append(f'''{{
      let mut probe=WorksheetInsertionProbe::default();{records}
      let mut preview=ArrayCreationPreview{{refused:false,vacancy:Vacancy{{site:1,row:{row_code},probe}},
        creation:Some(Creation{{worksheet:cell_address::XlsxWorksheetAddress{{node_path:vec![0]}},first_row:{case["row"]},first_col:{case["column"]},last_row:{case["row"]},last_col:{case["column"]}}}),
        snapshot:Arc::new(Snapshot{{xml_parts:vec![Part{{document:Document{{root:Some(element("worksheet",vec![element("other",vec![]),element("sheetData",vec![{rows}])]))}}}}]}}),
        part_index:0,scratch:0}};
      assert!(allocation_free(|| preview.anchor_placement()).is_err());
      preview.creation.as_mut().unwrap().worksheet.node_path[0]=1;
      preview.scratch=1;
      assert!(allocation_free(|| preview.anchor_placement()).is_err());
      preview.scratch=0;
      let site=allocation_free(|| preview.anchor_placement()).unwrap();
      assert_eq!((site.row_index,site.child_index,site.parent_name),({row_code},{index},"{parent_name}"));

      let owner=Arc::clone(&preview.snapshot);
      let read=OriginalWorksheetRead{{source:1,lease:(11,2,7),owner:Arc::clone(&owner)}};
      let numeric=NumericPreview{{preview:Some(preview),settled:true,binding:Binding(1),lease:read.lease,overlap_growth:None}};
      let demand=NumericPreview::anchor_placement_demand();
      for (cap,items,cancelled) in [(demand.copy_bytes-1,1,false),(demand.copy_bytes,0,false),(demand.copy_bytes,1,true)] {{
       let mut cx=StepContext::new(1,cap);cx.items=items;cx.cancelled=cancelled;
       assert!(allocation_free(|| numeric.anchor_placement(&read,1,[2;32],&owner,&mut cx)).unwrap().is_none());
       assert_eq!(cx.work,0);
      }}
      let foreign=OriginalWorksheetRead{{source:1,lease:(11,2,8),owner:Arc::clone(&owner)}};
      let mut cx=StepContext::new(1,demand.copy_bytes);
      assert!(allocation_free(|| numeric.anchor_placement(&foreign,1,[2;32],&owner,&mut cx)).is_err());
      assert!(allocation_free(|| numeric.anchor_placement(&read,2,[2;32],&owner,&mut cx)).is_err());
      assert_eq!(cx.work,0);
      cx.receipt_refused=true;
      assert!(allocation_free(|| numeric.anchor_placement(&read,1,[2;32],&owner,&mut cx)).is_err());
      cx.receipt_refused=false;
      assert_eq!(cx.work,1);
      let site=allocation_free(|| numeric.anchor_placement(&read,1,[2;32],&owner,&mut cx)).unwrap().unwrap();
      assert_eq!((site.row_index,site.child_index,site.parent_name),({row_code},{index},"{parent_name}"));
      assert_eq!(cx.work,2);
      assert_eq!(site.coordinates.reference(),"{chr(65+case["column"])}{case["row"]}");
    }}''')
with tempfile.TemporaryDirectory(prefix="anchor-placement-", dir=ticket / "🗑️generated") as work:
    place = Path(work)
    code = place / "law.rs"
    executable = place / ("law.exe" if __import__("sys").platform == "win32" else "law")
    code.write_text(helpers + host + probe + coordinates + site + 'impl NumericPreview {\n'+receiver+'}\n'+placed + "impl ArrayCreationPreview {fn next_release_bytes(&self)->usize{self.scratch}\n" + methods + " }\nfn main(){\n" + "\n".join(tests) + "}\n")
    subprocess.run([shutil.which("rustc"), "--edition=2021", "-Awarnings", str(code), "-o", str(executable)], check=True, timeout=30)
    subprocess.run([str(executable)], check=True, timeout=10)
print(f"Live anchor placement matched {len(cases)} independent XML insertion sites, with forged path and scratch refusal.")
