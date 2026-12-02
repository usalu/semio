"""🧪 Exercise actual group, vacancy, worksheet, merge and overlap cursors in isolation."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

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
if True:
    import runpy
    script = ticket / "stage-xlsx-overlap-lifecycle.py"
    previous = sys.argv
    try:
        sys.argv = [str(script)]
        result = runpy.run_path(str(script))
        overlap, group_override, vacancy_override = result["overlap"], result["group"], result["vacancy"]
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
overlap = overlap[overlap.index("use std::cmp"):overlap.index("#[cfg(test)]")]
placement = (base / "💡️inferences/📐️cell-placement/🦀️.rs").read_text()
placement = placement[placement.index("/// 📏️ Retains"):placement.index("/// 📐️ Finds the span")]
group_dir = base / "💡️inferences/🧭️cell-address/🧮️array-groups"
merge = (group_dir / "🔗️merges/🦀️.rs").read_text()
merge = merge[merge.index("/// 🔎️"):merge.index("#[cfg(test)]")]
cases = json.loads((ticket / "xlsx-array-one-unit-cases.json").read_text())
fixture = ",\n".join(f'({json.dumps(x["id"])}, {x["kind"]}, ({",".join(map(str,x["target"]))}), {json.dumps(x["expected"])})' for x in cases)

head = r'''
#![allow(dead_code, private_interfaces)]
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
  match c.advance(root,budget) {
   Err(error)=>return(error,total,turns),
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
fn main(){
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
  let target=(20,0,20,0);
  let bytes=group::ArrayCreationVacancyCursor::birth_copy_bytes();
  assert!(bytes>0);
  assert!(group::ArrayCreationVacancyCursor::new_funded(target,bytes-1).is_none());
  let mut initial=group::ArrayCreationVacancyCursor::new_funded(target,bytes).expect("exact birth quote");
  let root=document(2,ns);
  let mut reached=false;
  for _ in 0..100_000 {
   match initial.advance(&root,1).unwrap() {
    (_,group::ArrayGroupStatus::NeedStorage(OverlapStorage::Nodes(_)))=>{reached=true;break;}
    (_,group::ArrayGroupStatus::NeedStorage(d))=>{initial.reserve(d).unwrap();}
    (_,group::ArrayGroupStatus::Complete)=>break,
    _=>{}
   }
  }
  assert!(reached);initial.begin_retirement();assert!(!initial.retirement_ready());
  let demand=initial.next_inline_retirement().expect("record retained before first buffer");
  assert_eq!(demand.owner,OverlapInlineOwner::Record);assert!(demand.copy_bytes>0);assert_eq!(initial.next_release_bytes(),0);
  assert_eq!(initial.retire_inline(demand,demand.copy_bytes-1).unwrap(),None);assert_eq!(initial.next_inline_retirement(),Some(demand));
  let stale=OverlapInlineDemand{owner:OverlapInlineOwner::Removal,copy_bytes:demand.copy_bytes};
  assert!(initial.retire_inline(stale,usize::MAX).is_err());assert_eq!(initial.next_inline_retirement(),Some(demand));
  assert_eq!(initial.retire_inline(demand,demand.copy_bytes).unwrap(),Some(demand.copy_bytes));
  assert!(initial.next_inline_retirement().is_none());assert!(initial.retirement_ready());
  assert_eq!(initial.advance(&root,1).unwrap_err(),"array vacancy is closing");
  for cut in [0,1,50,100,500,2000] {
   let mut cursor=group::ArrayCreationVacancyCursor::new(target);
   for _ in 0..cut {
    match cursor.advance(&root,1) {
     Ok((_,group::ArrayGroupStatus::NeedStorage(d)))=>{cursor.reserve(d).unwrap();}
     Ok((_,group::ArrayGroupStatus::Complete))|Err(_)=>break,
     _=>{}
    }
   }
   cursor.begin_retirement();
   while let Some(demand)=cursor.next_inline_retirement(){
    assert_eq!(cursor.retire_inline(demand,demand.copy_bytes-1).unwrap(),None);
    assert_eq!(cursor.next_inline_retirement(),Some(demand));
    assert_eq!(cursor.retire_inline(demand,demand.copy_bytes).unwrap(),Some(demand.copy_bytes));
   }
   while cursor.next_release_bytes()!=0 {
    let n=cursor.next_release_bytes();assert_eq!(cursor.release_storage(n-1),0);assert_eq!(cursor.release_storage(n),n);
   }
   assert!(cursor.take_retirement_diagnostic().is_none());assert!(cursor.retirement_ready());
   assert!(cursor.next_inline_retirement().is_none());assert_eq!(cursor.advance(&root,1).unwrap_err(),"array vacancy is closing");
  }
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
    vacancy=vacancy_override
    if "dispatch_paid" not in group or "dispatch_paid" not in vacancy:
        subprocess.run([sys.executable,str(ticket/"stage-xlsx-array-one-unit.py"),str(staged)],check=True)
        group=(staged/"array-groups.rs").read_text()
        vacancy=(staged/"vacancy.rs").read_text()
    group=group[group.index("const OVERLAP:"):]
    vacancy=vacancy[vacancy.index("/// 📐️ Validates"):]
    body="\n".join([head,names,attrs,axis,range_text,overlap,placement,f'#[path = "{cell_path}"] mod worksheet_cells;', "mod group { use super::*; use super::worksheet_cells::{WorksheetCellCursor,WorksheetCellPosition,WorksheetCellStatus}; mod merges { use super::*;",merge,"} use merges::MergeOverlapCursor; mod vacancy { use super::*;",vacancy,"} pub use vacancy::*;",group,"}",law])
    src=work/"law.rs"
    src.write_text(body)
    exe=work/("law.exe" if sys.platform=="win32" else "law")
    subprocess.run(["rustc","--edition=2024","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60)
    subprocess.run([str(exe)],check=True,timeout=10)
print("real scanner and exact inline lifecycle gates passed in both namespaces")
