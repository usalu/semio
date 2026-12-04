"""🧪 Exercise actual group, vacancy, worksheet, merge and overlap cursors in isolation."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

cache=Path.home()/".cache/uv/archive-v0";sys.path[:0]=[str(p) for p in cache.glob("*") if any((p/n/"__init__.py").is_file() for n in ("openpyxl","et_xmlfile"))]
from openpyxl import Workbook
from openpyxl.worksheet.formula import ArrayFormula
from openpyxl.utils.cell import range_boundaries
oracle=Workbook().active;oracle["B1"]=ArrayFormula(ref="B1:C1",text="=A1");bounds=range_boundaries(oracle.array_formulae["B1"])
assert [bounds[0]-1<=col<=bounds[2]-1 and bounds[1]<=1<=bounds[3] for col in range(4)]==[False,True,True,False]
oracle.title="First";second=oracle.parent.create_sheet("Second");second["A2"]=ArrayFormula(ref="A2:A3",text="=1");assert [(s.title,list(s.array_formulae.items())) for s in oracle.parent.worksheets]==[("First",[("B1","B1:C1")]),("Second",[("A2","A2:A3")])]

ticket = Path(__file__).resolve().parent
repo = Path.cwd()
base = next(repo.glob("✏️s/**/📕️xlsx/**/🧱️base/🧬️schema/💡️inferences/🧭️cell-address/🦀️.rs")).parents[2]
address = (base / "💡️inferences/🧭️cell-address/🦀️.rs").read_text()
names = (base / "🗣️vocabulary/🏷️qualified-names/🦀️.rs").read_text()
names = names[names.index("/// 🏷️ Incrementally splits"):]
attrs = address[address.index("/// 🏷️ Resumable selection of a sheet"):address.index("/// 📄️ Resumable selection of the first named")]
vocabulary = (base / "🗣️vocabulary/🦀️.rs").read_text()
axis = vocabulary[vocabulary.index("/// 🧭️ Specifies which sheetData coordinate"):vocabulary.index("/// 🧭️ Visits the first qualified sheetData")]
cell_path = base / "💡️inferences/🧭️cell-address/🔎️worksheet-cells/🦀️.rs"
range_path = base / "💡️inferences/🧮️array-formula/📐️range/🦀️.rs"
range_text = range_path.read_text()
range_text = range_text[range_text.index("#[derive"):range_text.index("#[cfg(test)]")]
overlap = (base / "🗣️vocabulary/📏️overlap/🦀️.rs").read_text()
group_override = None
if "--overlap-removal-rewalk" in sys.argv:
    import runpy
    script = ticket / "stage-xlsx-overlap-removal-rewalk.py"
    previous = sys.argv
    try:
        sys.argv = [str(script)]
        overlap = runpy.run_path(str(script))["source"]
    finally:
        sys.argv = previous
elif "--overlap-active-rewalk" in sys.argv:
    import runpy
    script = ticket / "stage-xlsx-overlap-active-rewalk.py"
    previous = sys.argv
    try:
        sys.argv = [str(script)]
        overlap = runpy.run_path(str(script))["source"]
    finally:
        sys.argv = previous
elif "--overlap-rewalk" in sys.argv:
    import runpy
    script = ticket / "stage-xlsx-overlap-record-rewalk.py"
    previous = sys.argv
    try:
        sys.argv = [str(script)]
        result = runpy.run_path(str(script))
        overlap, group_override = result["source"], result["group"]
    finally:
        sys.argv = previous
elif "--overlap-record" in sys.argv:
    import runpy
    script = ticket / "stage-xlsx-overlap-record-integration.py"
    previous = sys.argv
    try:
        sys.argv = [str(script)]
        result = runpy.run_path(str(script))
        overlap, group_override = result["overlap"], result["group"]
    finally:
        sys.argv = previous
elif any(flag in sys.argv for flag in ("--overlap-left", "--overlap-predecessor", "--overlap-expiry", "--overlap-receipt", "--overlap-active", "--overlap-heap-up", "--overlap-pending-remove", "--overlap-active-remove")):
    import runpy
    script = ticket / ("stage-xlsx-overlap-active-remove.py" if "--overlap-active-remove" in sys.argv else "stage-xlsx-overlap-pending-remove.py" if "--overlap-pending-remove" in sys.argv else "stage-xlsx-overlap-heap-up.py" if "--overlap-heap-up" in sys.argv else "stage-xlsx-overlap-active-insert.py" if "--overlap-active" in sys.argv else "stage-xlsx-overlap-receipt.py" if "--overlap-receipt" in sys.argv else "stage-xlsx-overlap-expiry.py" if "--overlap-expiry" in sys.argv else "stage-xlsx-overlap-predecessor.py" if "--overlap-predecessor" in sys.argv else "stage-xlsx-overlap-left-walk.py")
    previous = sys.argv
    try:
        sys.argv = [str(script)]
        overlap = runpy.run_path(str(script))["source"]
    finally:
        sys.argv = previous
overlap = overlap[overlap.index("use std::cmp"):overlap.find("#[cfg(test)]") if "#[cfg(test)]" in overlap else len(overlap)]
overlap = overlap.replace('#[path = "growth.rs"]\npub mod growth;\n', "")
placement = (base / "💡️inferences/📐️cell-placement/🦀️.rs").read_text()
placement = placement[placement.index("/// 📏️ Retains"):placement.index("/// 📐️ Finds the span")]
group_dir = base / "💡️inferences/🧭️cell-address/🧮️array-groups"
merge = (group_dir / "🔗️merges/🦀️.rs").read_text()
merge = merge[merge.index("/// 🔎️"):merge.find("#[cfg(test)]") if "#[cfg(test)]" in merge else len(merge)]
cases = json.loads((ticket / "xlsx-array-one-unit-cases.json").read_text())
fixture = ",\n".join(f'({json.dumps(x["id"])}, {x["kind"]}, ({",".join(map(str,x["target"]))}), {json.dumps(x["expected"])})' for x in cases)

head = r'''
#![allow(dead_code, private_interfaces)]
struct CountingAllocator;
static ALLOCS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
unsafe impl std::alloc::GlobalAlloc for CountingAllocator {
 unsafe fn alloc(&self, layout:std::alloc::Layout)->*mut u8 { ALLOCS.fetch_add(1,std::sync::atomic::Ordering::Relaxed); unsafe {std::alloc::System.alloc(layout)} }
 unsafe fn dealloc(&self, ptr:*mut u8, layout:std::alloc::Layout) { unsafe {std::alloc::System.dealloc(ptr,layout)} }
 unsafe fn realloc(&self,ptr:*mut u8,layout:std::alloc::Layout,size:usize)->*mut u8 { ALLOCS.fetch_add(1,std::sync::atomic::Ordering::Relaxed); unsafe {std::alloc::System.realloc(ptr,layout,size)} }
}
#[global_allocator] static ALLOCATOR:CountingAllocator=CountingAllocator;
extern crate self as semio_s_artifact_stdio_xml;
pub mod schema { pub mod snapshot {
 #[derive(Clone, Debug)] pub struct XmlAttr { pub name:String, pub value:String }
 #[derive(Clone, Debug)] pub enum XmlNode { Element { name:String, attrs:Vec<XmlAttr>, children:Vec<XmlNode> }, Text }
} }
use schema::snapshot::{XmlAttr, XmlNode};
const OFFICE_RELATIONSHIP_NAMESPACES:[&str;0]=[];
const SPREADSHEETML_NAMESPACES:[&str;2]=["http://schemas.openxmlformats.org/spreadsheetml/2006/main","http://purl.oclc.org/ooxml/spreadsheetml/main"];
const XLSX_MAX_ROW:u32=1_048_576;
const XLSX_MAX_COLUMN:u32=16_383;
fn namespace_scope(parent:&[(String,String)],node:&XmlNode)->Vec<(String,String)> {
 let mut scope=parent.to_vec();
 if let XmlNode::Element{attrs,..}=node { for a in attrs { if let Some(prefix)=a.name.strip_prefix("xmlns:").or_else(||(a.name=="xmlns").then_some("")) {scope.push((prefix.into(),a.value.clone()));} } }
 scope
}
fn element_matches(node:&XmlNode,scope:&[(String,String)],namespaces:&[&str],expected:&str)->Result<bool,String>{
 let XmlNode::Element{name,..}=node else{return Ok(false)};
 let(prefix,local)=name.split_once(':').unwrap_or(("",name));
 let ns=scope.iter().rev().find(|(k,_)|k==prefix).map(|(_,v)|v.as_str()).unwrap_or("");
 Ok(local==expected&&namespaces.contains(&ns))
}
fn attribute_value<'a>(node:&'a XmlNode,_:&[(String,String)],_:&[&str],name:&str)->Result<Option<&'a str>,String>{
 let XmlNode::Element{attrs,..}=node else{return Ok(None)};Ok(attrs.iter().find(|a|a.name==name).map(|a|a.value.as_str()))
}
type Rectangle=(u32,u32,u32,u32);
fn rectangle_intersects(a:Rectangle,b:Rectangle)->bool{a.0<=b.2&&b.0<=a.2&&a.1<=b.3&&b.1<=a.3}
#[derive(Clone,Debug)]
struct ArrayFormulaGroup{anchor_path:Vec<usize>,first_row:u32,first_col:u32,last_row:u32,last_col:u32}
'''
law = r'''
fn element(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode {
 XmlNode::Element{name:name.into(),attrs:attrs.iter().map(|(k,v)|XmlAttr{name:(*k).into(),value:(*v).into()}).collect(),children}
}
fn document(kind:u8,ns:&str)->XmlNode{
 let formula=match kind {2=>vec![element("f",&[("t","array"),("ref","A1:B2")],vec![])],4=>vec![element("f",&[("t","array"),("ref","A2:B3")],vec![])],_=>vec![]};
 let data=element("sheetData",&[],vec![element("row",&[("r","1")],vec![element("c",&[("r","A1")],formula)])]);
 let mut children=vec![data];
 if kind==3 {children.push(element("mergeCells",&[],vec![element("mergeCell",&[("ref","A1:B1")],vec![])]));}
 element("worksheet",&[("xmlns",ns)],children)
}
fn run(root:&XmlNode,target:Rectangle,budget:usize)->(String,usize,usize){
 let mut c=group::ArrayCreationVacancyCursor::new(target); let mut turns=0;let mut total=0;let mut zeroes=0;
 loop {
  turns+=1;assert!(turns<100_000,"stalled at {budget}");
  let before=ALLOCS.load(std::sync::atomic::Ordering::Relaxed);
  let result=c.advance(root,budget);
  assert_eq!(ALLOCS.load(std::sync::atomic::Ordering::Relaxed),before,"vacancy scan allocated");
  match result {
   Err(error)=>return(error.to_owned(),total,turns),
   Ok((work,status))=>{
    assert!(work<=budget,"budget exceeded");
    total+=work;
    match status {
     group::ArrayGroupStatus::Complete=>return("ok".into(),total,turns),
     group::ArrayGroupStatus::NeedStorage(demand)=>{let expected=c.storage_demand(demand);assert_eq!(c.reserve(demand).unwrap(),expected);},
     group::ArrayGroupStatus::NeedBudget(n)=>panic!("grant {budget} refused, need {n}"),
     group::ArrayGroupStatus::Progress=>{if work==0{zeroes+=1;assert!(zeroes<8,"zero-work stall")}else{zeroes=0}},
    }
   }
  }
 }
}
fn member(root:&XmlNode,row:u32,col:u32)->bool{
 let mut cursor=group::ArrayCreationVacancyCursor::new((row,col,row,col));
 assert_eq!(cursor.membership(),None);
 for _ in 0..100_000 {
  let before=ALLOCS.load(std::sync::atomic::Ordering::Relaxed);
  let (work,status)=cursor.advance_membership(root,1).unwrap();
  assert!(work<=1);
  assert_eq!(ALLOCS.load(std::sync::atomic::Ordering::Relaxed),before);
  match status {
   group::ArrayGroupStatus::NeedStorage(demand)=>{cursor.reserve(demand).unwrap();},
   group::ArrayGroupStatus::Complete=>return cursor.membership().unwrap(),
   _=>{}
  }
 }
 panic!("membership did not finish")
}
fn main(){
 for ns in SPREADSHEETML_NAMESPACES {
  let occupied=document(0,ns);assert!(!member(&occupied,1,0));assert!(!member(&occupied,2,1));
  let grouped=document(2,ns);assert!(member(&grouped,1,0));assert!(member(&grouped,2,1));assert!(!member(&grouped,3,1));
  let merged=document(3,ns);assert!(!member(&merged,1,0));
 }
 for (axis,reference,expected) in [
  (WorksheetAxis::Rows,"1",Ok(1)),
  (WorksheetAxis::Rows,"+42",Ok(42)),
  (WorksheetAxis::Rows,"0",Err("SpreadsheetML coordinate 0 is outside 1..=1048576")),
  (WorksheetAxis::Rows,"bad",Err("invalid SpreadsheetML row reference \"bad\"")),
  (WorksheetAxis::Columns(1),"A1",Ok(0)),
  (WorksheetAxis::Columns(1),"XFD1",Ok(16383)),
  (WorksheetAxis::Columns(1),"A2",Err("SpreadsheetML cell \"A2\" does not belong to row 1")),
  (WorksheetAxis::Columns(1),"XFE1",Err("SpreadsheetML coordinate 16384 is outside 0..=16383")),
 ] {
  let mut cursor=WorksheetCoordinateCursor::default();while !cursor.advance(axis,reference,1).1 {}
  let cold=cursor.position(axis,reference); assert_eq!(cold.as_ref().copied().map_err(String::as_str),expected);
  assert_eq!(cursor.position_static(axis,reference).ok(),cold.ok());
 }
 assert_eq!(WorksheetAxis::Rows.implicit_static(Some(1048576)),Err("SpreadsheetML coordinate out of range"));
 assert_eq!(WorksheetAxis::Columns(1).implicit_static(None),Ok(0));
 for ns in SPREADSHEETML_NAMESPACES {
  for &(id,kind,target,expected) in &[CASES] {
   let root=document(kind,ns);
   let baseline=run(&root,target,64);
   assert_eq!(baseline.0,expected,"{id}");
   for budget in [1,2,7] {
    let actual=run(&root,target,budget);
    assert_eq!(actual.0,baseline.0,"{id} budget {budget}");
    assert!(actual.1>0);
   }
   let mut zero=group::ArrayCreationVacancyCursor::new(target);
   assert_eq!(zero.advance(&root,0).unwrap().0,0);
   for cut in [0,1,2,10,50] {
    let mut cancelled=group::ArrayCreationVacancyCursor::new(target);
    for _ in 0..cut {
     match cancelled.advance(&root,1) {
      Ok((_,group::ArrayGroupStatus::NeedStorage(demand)))=>{cancelled.reserve(demand).unwrap();},
      Ok((_,group::ArrayGroupStatus::Complete))|Err(_)=>break,
      _=>{}
     }
    }
    cancelled.release_storage(0);
    assert_eq!(cancelled.advance(&root,1).unwrap_err(),"array vacancy is closing");
   }
  }
  let bad_row=element("worksheet",&[("xmlns",ns)],vec![element("sheetData",&[],vec![element("row",&[("r","999999999999999999999")],vec![])])]);
  assert_eq!(run(&bad_row,(5,0,5,0),1).0,"invalid SpreadsheetML row reference");
  let bad_cell=element("worksheet",&[("xmlns",ns)],vec![element("sheetData",&[],vec![element("row",&[("r","1")],vec![element("c",&[("r","A2")],vec![])])])]);
  assert_eq!(run(&bad_cell,(5,0,5,0),1).0,"SpreadsheetML cell does not belong to row");
  let unbound=element("worksheet",&[("xmlns",ns)],vec![element("missing:other",&[],vec![])]);
  assert_eq!(run(&unbound,(5,0,5,0),1).0,"unbound XML namespace prefix in merge element");
  let mut rows=Vec::new();
  for i in 1..=8 {
   let row=i.to_string();let address=format!("A{i}");let reference=format!("A{i}:B{i}");
   let f=element("f",&[("t","array"),("ref",&reference)],vec![]);
   let c=element("c",&[("r",&address)],vec![f]);
   rows.push(element("row",&[("r",&row)],vec![c]));
  }
  let root=element("worksheet",&[("xmlns",ns)],vec![element("sheetData",&[],rows)]);
  for budget in [1,2,7,64]{assert_eq!(run(&root,(20,0,20,0),budget).0,"ok");}
  let overlap_rows=vec![
   element("row",&[("r","1")],vec![element("c",&[("r","A1")],vec![element("f",&[("t","array"),("ref","A1:A3")],vec![])])]),
   element("row",&[("r","2")],vec![element("c",&[("r","A2")],vec![element("f",&[("t","array"),("ref","A2:A4")],vec![])])]),
  ];
  let root=element("worksheet",&[("xmlns",ns)],vec![element("sheetData",&[],overlap_rows)]);
  for budget in [1,2,7,64]{assert_eq!(run(&root,(20,0,20,0),budget).0,"overlapping array formula ranges");}
 }
}
'''.replace("CASES", fixture)
if "--measure-overlap" in sys.argv:
    if "--overlap-record" in sys.argv:
        measure='println!("bytes overlap={} record={} insertion={} removal={} group={} vacancy={}",std::mem::size_of::<ArrayOverlapSweep>(),std::mem::size_of::<RecordJob>(),std::mem::size_of::<ActiveInsert>(),std::mem::size_of::<TreeRemove>(),std::mem::size_of::<group::ArrayGroupCursor>(),std::mem::size_of::<group::ArrayCreationVacancyCursor>());'
    else:
        measure='println!("bytes overlap={} group={} vacancy={}",std::mem::size_of::<ArrayOverlapSweep>(),std::mem::size_of::<group::ArrayGroupCursor>(),std::mem::size_of::<group::ArrayCreationVacancyCursor>());'
    law=law.replace("fn main(){","fn main(){"+measure,1)
gen=ticket/"🗑️generated"
gen.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="array-real-",dir=gen) as work:
    work=Path(work)
    staged=work/"staged"
    group=group_override if group_override is not None else (group_dir/"🦀️.rs").read_text()
    vacancy=(group_dir/"🕳️vacancy/🦀️.rs").read_text()
    if "dispatch_paid" not in group or "dispatch_paid" not in vacancy:
        subprocess.run([sys.executable,str(ticket/"stage-xlsx-array-one-unit.py"),str(staged)],check=True)
        group=(staged/"array-groups.rs").read_text()
        vacancy=(staged/"vacancy.rs").read_text()
    group=group[group.index("const OVERLAP:"):]
    vacancy=vacancy[vacancy.index("/// 📐️ Validates"):]
    start=vacancy.index("    /// 💾 Selects and advances replacement backing")
    end=vacancy.index("    /// 📏️ Quotes the capacity",start)
    vacancy=vacancy[:start]+vacancy[end:]
    revision=(base / "🗣️vocabulary/🧭️revision/🦀️.rs").read_text(); view=revision[revision.index("pub trait XmlRevisionView"):revision.index("/// 🔤️ A resumable length-prefixed")]
    insertion=(base / "🗣️vocabulary/🧭️revision/insertion.rs").read_text();insertion=insertion[insertion.index("/// 📍 Physical insertion site"):].replace("impl StableRevisionView for WorksheetInsertionView<'_> {}","")
    insertion="mod insertion {use super::*;"+insertion+"}"
    view_law=r"""
fn insertion_membership_law(){
 let ns=SPREADSHEETML_NAMESPACES[0];let root=element("worksheet",&[("xmlns",ns)],vec![element("sheetData",&[],vec![element("row",&[("r","1")],vec![element("c",&[("r","A1")],vec![]),element("c",&[("r","D1")],vec![])])])]);
 let anchor=element("c",&[("r","B1")],vec![element("f",&[("t","array"),("ref","B1:C1")],vec![])]);let view=insertion::WorksheetInsertionView::new(&root,&anchor,insertion::WorksheetChildInsertion::Cell{sheet_data:0,row:0,cell:1}).unwrap();
 for (col,expected) in [(0,false),(1,true),(2,true),(3,false)]{let mut cursor=group::ArrayCreationVacancyCursor::new((1,col,1,col));for _ in 0..20000{let (work,status)=cursor.advance_membership_in(&view,1).unwrap();assert!(work<=1);match status{group::ArrayGroupStatus::NeedStorage(d)=>{cursor.reserve(d).unwrap();},group::ArrayGroupStatus::Complete=>break,_=>{}}}assert_eq!(cursor.membership(),Some(expected));}
 let mut stream=group::ArrayCreationVacancyCursor::new_streaming();let mut groups=Vec::new();for _ in 0..20000{let(work,status)=stream.advance_membership_in(&view,1).unwrap();assert!(work<=1);if let Some((position,bounds))=stream.ready_group(){assert_eq!(stream.advance_membership_in(&view,1).unwrap().0,0);groups.push((position.path,bounds));assert!(stream.acknowledge_group());}match status{group::ArrayGroupStatus::NeedStorage(d)=>{stream.reserve(d).unwrap();},group::ArrayGroupStatus::Complete=>break,_=>{}}}assert_eq!(groups,vec![([0,0,1],[1,1,1,2])]);
 let invalid=element("worksheet",&[("xmlns",ns)],vec![element("sheetData",&[],vec![element("row",&[("r","1")],vec![element("c",&[("r","A1")],vec![element("f",&[("t","array"),("ref","invalid")],vec![])])])])]);let mut retired=group::ArrayCreationVacancyCursor::new((1,0,1,0));retired.reserve(OverlapStorage::Nodes(2)).unwrap();retired.reserve(OverlapStorage::Expires(2)).unwrap();let mut refused=false;for _ in 0..10000{match retired.advance_membership(&invalid,1){Err(_)=>{refused=true;break},Ok((_,group::ArrayGroupStatus::NeedStorage(d)))=>{retired.reserve(d).unwrap();},_=>{}}}assert!(refused);retired.begin_retirement();assert!(!retired.retirement_ready());let bytes=retired.next_release_bytes();assert!(bytes>0);assert_eq!(retired.release_storage(bytes-1),0);assert!(retired.take_retirement_diagnostic().is_some());while retired.next_release_bytes()>0{let bytes=retired.next_release_bytes();assert_eq!(retired.release_storage(bytes),bytes)}assert!(retired.retirement_ready());
 let mut original=group::ArrayCreationVacancyCursor::new((1,1,1,1));for _ in 0..20000{let(_,status)=original.advance_membership(&root,1).unwrap();match status{group::ArrayGroupStatus::NeedStorage(d)=>{original.reserve(d).unwrap();},group::ArrayGroupStatus::Complete=>break,_=>{}}}assert_eq!(original.membership(),Some(false));
}
"""
    law=law.replace("fn main(){",view_law+"\nfn main(){insertion_membership_law();",1)
    body="\n".join([head,view,insertion,names,attrs,axis,range_text,overlap,placement,f'#[path = "{cell_path}"] mod worksheet_cells;', "mod group { use super::*; use super::worksheet_cells::{WorksheetCellCursor,WorksheetCellPosition,WorksheetCellStatus}; mod merges { use super::*;",merge,"} use merges::MergeOverlapCursor; mod vacancy { use super::*;",vacancy,"} pub use vacancy::*;",group,"}",law])
    src=work/"law.rs"
    src.write_text(body)
    exe=work/("law.exe" if sys.platform=="win32" else "law")
    subprocess.run(["rustc","--edition=2024","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60)
    subprocess.run([str(exe)],check=True,timeout=10)
print("real scanner one-unit and larger-grant outcomes passed in both namespaces")
