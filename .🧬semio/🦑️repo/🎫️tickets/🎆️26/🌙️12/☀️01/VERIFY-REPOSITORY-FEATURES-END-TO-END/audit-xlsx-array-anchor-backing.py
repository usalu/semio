"""🧪 Exercise paid XML anchor vector birth, transfer, and retirement."""
import ast
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import xml.dom.minidom as xml

ticket=Path(__file__).parent
repo=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
fixture=json.loads((ticket/"xlsx-array-anchor-backing-law.json").read_text())
fixture_xml=xml.parseString(fixture["xml"]).documentElement
formula=fixture_xml.firstChild
assert formula.firstChild.data==fixture["expression"]
assert [fixture_xml.tagName,formula.tagName]==fixture["names"]
tree=ast.parse((ticket/"audit-xlsx-array-anchor-lexemes.py").read_text())
support=next(ast.literal_eval(node.value) for node in tree.body if isinstance(node,ast.Assign) and isinstance(node.targets[0],ast.Name) and node.targets[0].id=="support")
vocab=next(repo.rglob("🗣️vocabulary/🦀️.rs")).parent
inputs=r'''
extern crate self as semio_s_artifact_stdio_xml;
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema { pub mod vocabulary { pub mod revision { pub use crate::XmlNode; } } } } } } }

pub mod schema { pub mod snapshot { pub use crate::{XmlAttr,XmlNode}; } }
#[derive(Debug,PartialEq,Eq)]
pub struct XmlAttr{pub name:String,pub value:String}
#[derive(Debug,PartialEq,Eq)]
pub enum XmlNode {
 Element{name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode>},
 Text{text:String},
}
use array_anchor::{ArrayAnchorCursor,ArrayAnchorParts};
use backing::ArrayAnchorBacking;
use funding::FundedArrayAnchor;
use assembly::ArrayAnchorInput;
use lexemes::{ArrayAnchorCoordinates,ArrayAnchorText};
use backing as array_anchor_backing;
use lexemes as array_anchor_lexemes;
fn attr(name:&str,value:&str)->XmlAttr{XmlAttr{name:name.into(),value:value.into()}}
fn parts()->ArrayAnchorParts{ArrayAnchorParts{
 cell_name:CELL.into(),formula_name:FORMULA.into(),reference:attr("r",COORDINATE),array_type:attr("t","array"),
 array_ref:attr("ref",RANGE),expression:EXPRESSION.into(),cell_attrs:Vec::new(),formula_attrs:Vec::new(),
 formula_children:Vec::new(),cell_children:Vec::new(),
}}
fn full(demand:RetirementDemand)->RetainedAllocationEffect<'static>{
 let mut turn=RetainedAllocationEffect::new(1,demand.copy_bytes,1);
 turn.grant.maximum_capacity_bytes=demand.capacity_bytes;
 turn.grant.maximum_release_bytes=demand.release_bytes;
 turn
}
fn add(owner:&mut ArrayAnchorBacking)->usize{
 let demand=owner.next_demand().unwrap();
 let mut short=full(demand);
 short.grant.maximum_capacity_bytes-=1;
 assert_eq!(owner.advance(&mut short).unwrap().progress(),RetainedCloneProgress::default());
 assert_eq!(short.actual,None);
 let mut short=full(demand);
 short.grant.maximum_copy_bytes-=1;
 assert_eq!(owner.advance(&mut short).unwrap().progress(),RetainedCloneProgress::default());
 assert_eq!(short.work,0);
 let mut turn=full(demand);
 let receipt=owner.advance(&mut turn).unwrap().progress();
 assert_eq!(turn.actual,Some(receipt.retained_capacity_bytes));
 assert_eq!(receipt.retained_capacity_bytes,demand.capacity_bytes);
 assert_eq!(turn.work,1);
 receipt.retained_capacity_bytes
}
fn drain(owner:&mut ArrayAnchorBacking)->usize{
 let mut released=0;
 for _ in 0..5{
  let d=owner.close_demand();
  let before=RELEASED.load(Ordering::Relaxed);
  if d.release_bytes>0{
   let mut narrow=full(d);
   narrow.grant.maximum_release_bytes-=1;
   assert_eq!(owner.close(&mut narrow).unwrap().progress(),RetainedCloneProgress::default());
   assert_eq!(RELEASED.load(Ordering::Relaxed),before);
  }
  let receipt=owner.close(&mut full(d)).unwrap().progress();
  assert_eq!(receipt.released_bytes,d.release_bytes);
  assert_eq!(RELEASED.load(Ordering::Relaxed)-before,d.release_bytes);
  released+=receipt.released_bytes;
 }
 assert!(owner.advance(&mut full(RetirementDemand::default())).is_err());
 released
}
fn static_stage<T:Send+'static>(state:T)->T{state}

fn row_input_law() {
 for [parent,name,value] in ROWS {
  let coordinates=ArrayAnchorCoordinates::new(1,0,1,0).unwrap();
  let mut denied=full(ArrayAnchorInput::receive_demand());
  assert!(ArrayAnchorInput::receive_row("row",&coordinates,&mut None,&mut denied).is_err());
  assert_eq!(denied.work,0);
  let number=value.parse().unwrap();
  let coords=ArrayAnchorCoordinates::new(number,12,number,12).unwrap();
  let mut cuts=None;
  for cut in 0..256 {
   let mut pending=None;
   let d=ArrayAnchorInput::receive_demand();
   ArrayAnchorInput::receive_row(parent,&coords,&mut pending,&mut full(d)).unwrap();
   let mut pending=pending.unwrap();
   let mut reserved=0;
   let mut allocations=0;
   let mut turns=0;
   for _ in 0..cut {
    let Some(d)=pending.next_demand(parent) else{break};
    let mut effect=full(d);
    let p=pending.advance(parent,&mut effect).unwrap().progress();
    allocations+=usize::from(effect.actual.is_some());
    reserved+=p.retained_capacity_bytes;
    turns+=1;
   }
   if pending.is_ready() {
    cuts=Some(turns);
    assert_eq!(allocations,5);
    assert!(pending.take_parts(&mut Some(String::from(EXPRESSION)),&mut None,&mut full(ArrayAnchorInput::take_demand())).is_err());
    let d=ArrayAnchorInput::take_row_demand();
    let mut short=full(d);short.grant.maximum_copy_bytes-=1;
    let mut row=None;
    assert_eq!(pending.take_row(&mut row,&mut short).unwrap().progress(),RetainedCloneProgress::default());
    assert!(row.is_none());
    let before=ALLOCS.load(Ordering::Relaxed);
    assert_eq!(pending.take_row(&mut row,&mut full(d)).unwrap().progress().copied_bytes,d.copy_bytes);
    assert_eq!(ALLOCS.load(Ordering::Relaxed),before);
    let Some(XmlNode::Element{name:row_name,attrs,children})=row.as_ref() else{panic!("missing staged row")};
    assert_eq!((row_name.as_str(),attrs[0].name.as_str(),attrs[0].value.as_str()),(name,"r",value));
    assert!(children.is_empty()&&children.capacity()>=1);
    let mut ingredients=None;
    ArrayAnchorInput::receive(parent,&coords,&mut ingredients,&mut full(ArrayAnchorInput::receive_demand())).unwrap();
    let mut ingredients=ingredients.unwrap();
    while let Some(d)=ingredients.next_demand(parent){ingredients.advance(parent,&mut full(d)).unwrap();}
    let formula=EXPRESSION.to_owned();
    let original=formula.as_ptr();
    let mut parts=None;
    ingredients.take_parts(&mut Some(formula),&mut parts,&mut full(ArrayAnchorInput::take_demand())).unwrap();
    let mut cursor=None;
    FundedArrayAnchor::receive(&mut parts,&mut cursor,&mut full(FundedArrayAnchor::receive_demand())).unwrap();
    let mut cursor=cursor.unwrap();
    for _ in 0..5{let d=cursor.advance_demand().unwrap();cursor.advance(&mut full(d)).unwrap();}
    let mut anchor=None;
    cursor.finish(&mut anchor,&mut full(FundedArrayAnchor::finish_demand())).unwrap();
    let mut wrapper=row_wrap::FundedArrayRow::default();
    let step=row_wrap::FundedArrayRow::demand();
    let before=ALLOCS.load(Ordering::Relaxed);
    wrapper.attach(&mut row,&mut anchor,&mut full(step)).unwrap();
    let Some(XmlNode::Element{children,..})=anchor.as_ref() else{panic!("missing row")};
    let [XmlNode::Element{children,..}]=children.as_slice() else{panic!("missing anchor cell")};
    let [XmlNode::Element{children,..}]=children.as_slice() else{panic!("missing formula")};
    let [XmlNode::Text{text}]=children.as_slice() else{panic!("missing formula text")};
    assert_eq!(text.as_ptr(),original);
    wrapper.detach(&mut row,&mut anchor,&mut full(step)).unwrap();
    cursor.reclaim(&mut anchor,&mut full(FundedArrayAnchor::reclaim_demand())).unwrap();
    assert_eq!(ALLOCS.load(Ordering::Relaxed),before);
    cursor.begin_close(&mut full(FundedArrayAnchor::seal_demand())).unwrap();
    for _ in 0..5{let d=cursor.close_demand().unwrap();cursor.unwind(&mut full(d)).unwrap();}
    cursor.take_parts(&mut parts,&mut full(FundedArrayAnchor::return_demand())).unwrap();
    assert_eq!(parts.unwrap().expression.as_ptr(),original);
    break;
   }
   let mut released=0;
   for _ in 0..12 {
    let d=pending.close_demand();
    let before=RELEASED.load(Ordering::Relaxed);
    let step=pending.close(&mut full(d)).unwrap();
    let done=matches!(step,RetainedCloneStep::Complete(_));
    let p=step.progress();
    assert_eq!(RELEASED.load(Ordering::Relaxed)-before,p.released_bytes);
    released+=p.released_bytes;
    if done{break;}
   }
   assert_eq!(released,reserved);
  }
  assert!(cuts.is_some());
 }
 println!("Verified paid row templates, five allocations per row and every partial retirement cut.");
}
fn main(){
 row_input_law();
 let original=EXPRESSION.to_owned();
 let original_pointer=original.as_ptr();
 let mut formula=Some(original);
 let parent=String::from("s:row");
 let coordinates=ArrayAnchorCoordinates::new(2,1,4,1).unwrap();
 let mut owner=None;
 let d=ArrayAnchorInput::receive_demand();
 ArrayAnchorInput::receive(&parent,&coordinates,&mut owner,&mut full(d)).unwrap();
 let mut owner=static_stage(owner.unwrap());
 let foreign=String::from("s:row");
 assert!(owner.next_demand(&foreign).is_none());
 let mut denied=full(RetirementDemand{copy_bytes:usize::MAX,..Default::default()});
 assert!(owner.advance(&foreign,&mut denied).is_err());
 assert_eq!(denied.work,0);
 let mut allocated=0;
 let mut turns=0;
 while let Some(d)=owner.next_demand(&parent) {
  let mut short=full(d);short.grant.maximum_copy_bytes-=1;
  assert_eq!(owner.advance(&parent,&mut short).unwrap().progress(),RetainedCloneProgress::default());
  let mut effect=full(d);
  let progress=owner.advance(&parent,&mut effect).unwrap().progress();
  assert_eq!(effect.work,1);
  allocated+=usize::from(effect.actual.is_some());
  assert_eq!(effect.actual.unwrap_or(0),progress.retained_capacity_bytes);
  turns+=1;
  assert!(turns<=512);
 }
 assert_eq!(allocated,12);
 let mut built=None;
 let d=ArrayAnchorInput::take_demand();
 let mut short=full(d);short.grant.maximum_copy_bytes-=1;
 assert_eq!(owner.take_parts(&mut formula,&mut built,&mut short).unwrap().progress(),RetainedCloneProgress::default());
 assert!(formula.is_some()&&built.is_none());
 owner.take_parts(&mut formula,&mut built,&mut full(d)).unwrap();
 assert!(formula.is_none());
 let mut cursor=None;
 FundedArrayAnchor::receive(&mut built,&mut cursor,&mut full(FundedArrayAnchor::receive_demand())).unwrap();
 let mut cursor=cursor.unwrap();
 for _ in 0..5 {let d=cursor.advance_demand().unwrap();cursor.advance(&mut full(d)).unwrap();}
 let mut node=None;
 cursor.finish(&mut node,&mut full(FundedArrayAnchor::finish_demand())).unwrap();
 let XmlNode::Element{name,attrs,children}=node.unwrap()else{panic!("missing assembled cell")};
 assert_eq!((name.as_str(),attrs[0].name.as_str(),attrs[0].value.as_str()),(CELL,"r",COORDINATE));
 let [XmlNode::Element{name,attrs,children}]=children.as_slice()else{panic!("missing assembled formula")};
 assert_eq!((name.as_str(),attrs[0].name.as_str(),attrs[0].value.as_str(),attrs[1].name.as_str(),attrs[1].value.as_str()),(FORMULA,"t","array","ref",RANGE));
 let [XmlNode::Text{text}]=children.as_slice()else{panic!("missing assembled expression")};
 assert_eq!((text.as_str(),text.as_ptr()),(EXPRESSION,original_pointer));
 for cut in 0..=turns {
  let mut owner=None;
  ArrayAnchorInput::receive(&parent,&coordinates,&mut owner,&mut full(ArrayAnchorInput::receive_demand())).unwrap();
  let mut owner=owner.unwrap();
  let mut reserved=0;
  let mut released=0;
  for _ in 0..cut {
   let d=owner.next_demand(&parent).unwrap();
   reserved+=owner.advance(&parent,&mut full(d)).unwrap().progress().retained_capacity_bytes;
  }
  for _ in 0..32 {
   let d=owner.close_demand();
   if d.release_bytes>0 {
    let mut short=full(d);short.grant.maximum_release_bytes-=1;
    assert_eq!(owner.close(&mut short).unwrap().progress(),RetainedCloneProgress::default());
   }
   let before=RELEASED.load(Ordering::Relaxed);
   let step=owner.close(&mut full(d)).unwrap();
   let done=matches!(step,RetainedCloneStep::Complete(_));
   let progress=step.progress();
   assert_eq!(RELEASED.load(Ordering::Relaxed)-before,progress.released_bytes);
   released+=progress.released_bytes;
   if done {break;}
  }
  assert_eq!(reserved,released);
 }
 println!("Composed all twelve XML allocations and original-formula transfer, with {} cancellation cuts.",turns+1);
 for cut in 0..=4 {
  let mut owner=ArrayAnchorBacking::default();
  let reserved=(0..cut).map(|_|add(&mut owner)).sum::<usize>();
  assert_eq!(drain(&mut owner),reserved);
 }
 for cut in 0..4 {
  let mut owner=ArrayAnchorBacking::default();
  let reserved=(0..cut).map(|_|add(&mut owner)).sum::<usize>();
  let d=owner.next_demand().unwrap();
  let mut turn=full(d);
  FAIL_NEXT.store(true,Ordering::Relaxed);
  let error=owner.advance(&mut turn).err().unwrap();
  assert_eq!(turn.actual,Some(0));
  assert_eq!(error.1.retained_capacity_bytes,0);
  assert!(owner.advance(&mut full(d)).is_err());
  assert_eq!(drain(&mut owner),reserved);
 }
 let mut owner=ArrayAnchorBacking::default();
 let reserved=(0..4).map(|_|add(&mut owner)).sum::<usize>();
 assert_eq!(reserved,3*std::mem::size_of::<XmlAttr>()+2*std::mem::size_of::<XmlNode>());
 let d=ArrayAnchorBacking::transfer_demand();
 let mut occupied=parts();
 occupied.formula_attrs=vec![attr("preserved","present")];
 let previous=occupied.formula_attrs.as_ptr();
 let mut denied=full(d);
 assert!(owner.transfer(&mut occupied,&mut denied).is_err());
 assert_eq!(denied.work,0);
 assert_eq!(occupied.formula_attrs.as_ptr(),previous);
 assert_eq!(occupied.formula_attrs[0].name,"preserved");
 let mut parts=parts();
 let address=parts.expression.as_ptr();
 let mut short=full(d);short.grant.maximum_copy_bytes-=1;
 assert_eq!(owner.transfer(&mut parts,&mut short).unwrap().progress(),RetainedCloneProgress::default());
 assert_eq!(parts.cell_attrs.capacity(),0);
 let before_transfer=ALLOCS.load(Ordering::Relaxed);
 owner.transfer(&mut parts,&mut full(d)).unwrap();
 assert_eq!(ALLOCS.load(Ordering::Relaxed),before_transfer);
 assert_eq!((parts.cell_attrs.capacity(),parts.formula_attrs.capacity(),parts.formula_children.capacity(),parts.cell_children.capacity()),(1,2,1,1));
 let before=ALLOCS.load(Ordering::Relaxed);
 let mut input=Some(parts);
 let mut cursor=None;
 let d=FundedArrayAnchor::receive_demand();
 let mut short=full(d);short.grant.maximum_copy_bytes-=1;
 assert_eq!(FundedArrayAnchor::receive(&mut input,&mut cursor,&mut short).unwrap().progress(),RetainedCloneProgress::default());
 assert!(input.is_some()&&cursor.is_none());
 FundedArrayAnchor::receive(&mut input,&mut cursor,&mut full(d)).unwrap();
 assert!(input.is_none());
 let mut cursor=cursor.unwrap();
 for _ in 0..5{
  let d=cursor.advance_demand().unwrap();
  let mut short=full(d);short.grant.maximum_copy_bytes-=1;
  assert_eq!(cursor.advance(&mut short).unwrap().progress(),RetainedCloneProgress::default());
  let mut paid=full(d);
  assert_eq!(cursor.advance(&mut paid).unwrap().progress().copied_bytes,d.copy_bytes);
  assert_eq!(paid.work,1);
 }
 let mut output=None;
 let d=FundedArrayAnchor::finish_demand();
 let mut short=full(d);short.grant.maximum_copy_bytes-=1;
 assert_eq!(cursor.finish(&mut output,&mut short).unwrap().progress(),RetainedCloneProgress::default());
 assert!(output.is_none());
 cursor.finish(&mut output,&mut full(d)).unwrap();
 assert_eq!(ALLOCS.load(Ordering::Relaxed),before);
 let XmlNode::Element{name,attrs,children}=output.unwrap()else{panic!("anchor element absent")};
 assert_eq!((name.as_str(),attrs[0].value.as_str()),(CELL,COORDINATE));
 let [XmlNode::Element{name,attrs,children}]=children.as_slice()else{panic!("formula element absent")};
 assert_eq!((name.as_str(),attrs[0].value.as_str(),attrs[1].value.as_str()),(FORMULA,"array",RANGE));
 let [XmlNode::Text{text}]=children.as_slice()else{panic!("expression absent")};
 assert_eq!(text,EXPRESSION);
 assert_eq!(text.as_ptr(),address);
 for cut in 0..=6{
  let mut backing=ArrayAnchorBacking::default();
  for _ in 0..4{add(&mut backing);}
  let mut input_fields=self::parts();
  let before=input_fields.expression.as_ptr();
  backing.transfer(&mut input_fields,&mut full(ArrayAnchorBacking::transfer_demand())).unwrap();
  let mut input=Some(input_fields);
  let mut cursor=None;
  FundedArrayAnchor::receive(&mut input,&mut cursor,&mut full(FundedArrayAnchor::receive_demand())).unwrap();
  let mut cursor=cursor.unwrap();
  for _ in 0..cut.min(5) {
   let d=cursor.advance_demand().unwrap();
   cursor.advance(&mut full(d)).unwrap();
  }
  if cut==6 {
   let mut loan=None;
   cursor.finish(&mut loan,&mut full(FundedArrayAnchor::finish_demand())).unwrap();
   assert!(cursor.begin_close(&mut full(FundedArrayAnchor::seal_demand())).is_err());
   assert!(cursor.close_demand().is_err());
   let d=FundedArrayAnchor::reclaim_demand();
   assert!(cursor.reclaim(&mut None,&mut full(d)).is_err());
   let mut alias_backing=ArrayAnchorBacking::default();
   for _ in 0..4{add(&mut alias_backing);}
   let mut alias=self::parts();
   alias_backing.transfer(&mut alias,&mut full(ArrayAnchorBacking::transfer_demand())).unwrap();
   let mut alias_cursor=None;
   FundedArrayAnchor::receive(&mut Some(alias),&mut alias_cursor,&mut full(FundedArrayAnchor::receive_demand())).unwrap();
   let mut alias_cursor=alias_cursor.unwrap();
   for _ in 0..5{
    let next=alias_cursor.advance_demand().unwrap();
    alias_cursor.advance(&mut full(next)).unwrap();
   }
   let mut wrong=None;
   alias_cursor.finish(&mut wrong,&mut full(FundedArrayAnchor::finish_demand())).unwrap();
   let mut unpaid=full(d);
   assert!(cursor.reclaim(&mut wrong,&mut unpaid).is_err());
   assert_eq!(unpaid.work,0);
   assert!(wrong.is_some());
   let mut short=full(d);short.grant.maximum_copy_bytes-=1;
   assert_eq!(cursor.reclaim(&mut loan,&mut short).unwrap().progress(),RetainedCloneProgress::default());
   assert!(loan.is_some());
   let allocations=ALLOCS.load(Ordering::Relaxed);
   let mut paid=full(d);
   assert_eq!(cursor.reclaim(&mut loan,&mut paid).unwrap().progress().copied_bytes,d.copy_bytes);
   assert_eq!(paid.work,1);
   assert_eq!(ALLOCS.load(Ordering::Relaxed),allocations);
   assert!(loan.is_none());
  }
  let d=FundedArrayAnchor::seal_demand();
  let mut short=full(d);short.grant.maximum_copy_bytes-=1;
  assert_eq!(cursor.begin_close(&mut short).unwrap().progress(),RetainedCloneProgress::default());
  cursor.begin_close(&mut full(d)).unwrap();
  assert!(cursor.advance_demand().is_err());
  for _ in 0..cut.min(5) {
   let d=cursor.close_demand().unwrap();
   let mut short=full(d);short.grant.maximum_copy_bytes-=1;
   assert_eq!(cursor.unwind(&mut short).unwrap().progress(),RetainedCloneProgress::default());
   cursor.unwind(&mut full(d)).unwrap();
  }
  let mut returned=None;
  let d=FundedArrayAnchor::return_demand();
  let mut short=full(d);short.grant.maximum_copy_bytes-=1;
  assert_eq!(cursor.take_parts(&mut returned,&mut short).unwrap().progress(),RetainedCloneProgress::default());
  cursor.take_parts(&mut returned,&mut full(d)).unwrap();
  let returned=returned.unwrap();
  assert_eq!(returned.expression.as_ptr(),before);
  assert_eq!(returned.expression,EXPRESSION);
  assert!(returned.formula_attrs.is_empty()&&returned.cell_attrs.is_empty()&&returned.formula_children.is_empty()&&returned.cell_children.is_empty());
 }
}
'''
def rust_string(value):
    return json.dumps(value,ensure_ascii=False)
names={"CELL":fixture_xml.tagName,"FORMULA":formula.tagName,"COORDINATE":fixture_xml.getAttribute("r"),"RANGE":formula.getAttribute("ref"),"EXPRESSION":formula.firstChild.data}
constants="\n".join(f"const {name}: &str={rust_string(value)};" for name,value in names.items())
rows=[]
for item in fixture["rows"]:
    row=xml.parseString(item["xml"]).documentElement
    rows.append([item["parent"],row.tagName,row.getAttribute("r")])
constants+=f"\nconst ROWS:[[&str;3];{len(rows)}]={json.dumps(rows,ensure_ascii=False)};\n"

with tempfile.TemporaryDirectory(prefix="anchor-backing-",dir=ticket/"🗑️generated") as work:
    place=Path(work)
    code=place/"law.rs"
    exe=place/("law.exe" if __import__("sys").platform=="win32" else "law")
    anchor=(vocab/"🧮️array-anchor/🦀️.rs").read_text().replace("#[derive(semio_framework_value::RetireOwned)]\n","")
    mods="mod array_anchor{\n"+anchor+"\n}\n" + f'#[path="{(vocab/"array-anchor-backing.rs").resolve()}"] mod backing;\n#[path="{(vocab/"array-anchor-funding.rs").resolve()}"] mod funding;\n'
    for module,file in [("lexemes","array-anchor-lexemes.rs"),("assembly","array-anchor-input.rs")]:
        mods += f'#[path="{(vocab/file).resolve()}"] mod {module};\n'
    wrap=next(repo.rglob("array-row-wrap.rs"))
    mods += f'#[path="{wrap.resolve()}"] mod row_wrap;\n'
    provider=(vocab/"🦀️.rs").read_text()
    i=provider.index("fn column_letter_in(")
    column=provider[i:provider.index("\n}",i)+2]
    names=(vocab/"🏷️qualified-names/🦀️.rs").read_text()
    cursor=names[names.index("#[derive(Clone, Copy, Debug, Default)]"):names.index("/// 🧭️ Incremental last-declaration")]
    code.write_text(support+mods+constants+column+"mod qualified_names{"+cursor+"}"+inputs)
    subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(code),"-o",str(exe)],check=True,timeout=30)
    subprocess.run([str(exe)],check=True,timeout=10)
print("Verified exact vector grants, seven retirement cuts, four allocator refusals and original formula recovery after node transfer.")
