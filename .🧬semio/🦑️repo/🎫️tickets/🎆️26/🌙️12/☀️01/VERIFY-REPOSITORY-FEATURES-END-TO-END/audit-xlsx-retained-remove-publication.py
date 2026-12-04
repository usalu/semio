"""🧪 Compose the actual numeric removal proof and sparse publication against XML."""
from pathlib import Path
import runpy,subprocess,tempfile,shutil
from xml.dom import minidom
from io import BytesIO
from zipfile import ZipFile
from openpyxl import Workbook,load_workbook

ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/'audit-xlsx-retained-remove.py'))
s=prior['s']
s=s.replace('pub struct XmlChildrenDiff{added:Vec<XmlChildAdded>}','#[derive(Default)]pub struct XmlChildrenDiff{added:Vec<XmlChildAdded>,removed:Vec<usize>,modified:Vec<XmlChildModified>}')
s=s.replace('pub mod model { pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema {','pub mod model { pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema { pub mod diff { pub use crate::{XlsxDiff,XlsxXmlPartDiff,XlsxXmlPartModification,XlsxXmlPartsDelta}; }')
s=s.replace("work:u128,_p:PhantomData<&'a()>","work:u128,actual:Option<usize>,_p:PhantomData<&'a()>")
s=s.replace("fn grant(&self)->RetainedCloneGrant{self.grant}","fn actual(&mut self)->&mut Option<usize>{&mut self.actual}fn grant(&self)->RetainedCloneGrant{self.grant}")
s=s.replace("work:0,_p:PhantomData", "work:0,actual:None,_p:PhantomData")
s=s.replace('pub mod schema {', 'pub mod schema { pub mod diff { pub use crate::{XlsxDiff,XlsxXmlPartDiff,XlsxXmlPartModification,XlsxXmlPartsDelta,XmlNodeDiff,XmlAttrAdded,XmlAttributesDiff,XmlChildModified,XmlChildrenDiff,XmlDiff,XmlElementDiff}; }',1)
s=s.replace('pub mod schema {', 'pub mod schema { pub mod diff { pub use crate::{XlsxDiff,XlsxXmlPartDiff,XlsxXmlPartModification,XlsxXmlPartsDelta}; }',1) if False else s
# The XML and XLSX aliases share this shaped schema; one diff namespace supplies both.
root=next(Path('✏️s').rglob('↩️retained-inverse/remove-frame.rs')).parent
anchor=(root.parent/'🧳️retained-insert/🧷️successor-patch.rs').read_text().replace('//!','//',1).replace('effect.grant().maximum_capacity_bytes','usize::MAX')
frame=(root/'remove-frame.rs').read_text().replace('//!','//',1).replace('effect.grant().maximum_capacity_bytes','usize::MAX')
replacement=(root/'replacement-frame.rs').read_text().replace('//!','//',1)
replacement=replacement.replace('semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::','crate::schema::diff::')
frame=frame.replace('use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::{XlsxDiff, XlsxXmlPartDiff, XlsxXmlPartModification, XlsxXmlPartsDelta}, vocabulary::revision::WorksheetChildRemoval};','use crate::schema::diff::{XlsxDiff, XlsxXmlPartDiff, XlsxXmlPartModification, XlsxXmlPartsDelta}; use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::WorksheetChildRemoval;')
types=r"""
pub enum XmlNodeDiff { Element(XmlElementDiff), Replace{node:Option<XmlNode>} }
#[derive(Default)]pub struct XmlElementDiff{pub name:Option<String>,pub attributes:Option<XmlAttributesDiff>,pub children:Option<XmlChildrenDiff>}
pub struct XmlAttrAdded {pub name:String,pub value:String}
#[derive(Default)]pub struct XmlAttributesDiff {pub order:Vec<String>,pub added:Vec<XmlAttrAdded>,pub removed:Vec<String>,pub modified:Vec<()>}
pub struct XmlChildModified{pub index:usize,pub diff:XmlNodeDiff}
#[derive(Default)]pub struct XmlDiff{pub root:Option<XmlNodeDiff>,pub prolog:Option<()>,pub epilog:Option<()>,pub doctype:Option<()>,pub declaration:Option<()>}
pub struct XlsxXmlPartDiff{pub content_type:Option<String>,pub document:Option<XmlDiff>}
pub struct XlsxXmlPartModification{pub id:String,pub patch:XlsxXmlPartDiff}
#[derive(Default)]pub struct XlsxXmlPartsDelta{pub modified:Vec<XlsxXmlPartModification>,pub removed:Vec<()>,pub inserted:Vec<()>,pub moved:Vec<()>}
pub struct XlsxDiff{pub opc:Option<()>,pub xml_parts:Option<XlsxXmlPartsDelta>}
"""
marker='fn element(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode'
assert marker in s
s=s.replace(marker, types+'\nmod replacement {\n'+replacement+'\n}\nuse replacement::ReplacementDiffParts;\nmod successor_patch {\n'+anchor+'\n}\nuse successor_patch::*;\nmod remove_frame {\n'+frame+'\n}\nuse remove_frame::*;\n'+marker,1)
needle=' assert_eq!(actual,Some(expected));if expected=="ready"'
insert=r"""
 if expected=="ready"{
  let mut parts=ReplacementDiffParts{part_path:Some(original.address.part_path.clone()),node:None,cell:Vec::with_capacity(1),row:Vec::with_capacity(1),sheet_data:Vec::with_capacity(1),parts:Vec::with_capacity(1)};
  let mut removed=Vec::new();let quote=removal_index_demand();
  prepare_removal_index(&mut removed,&mut effect(quote.copy_bytes,0)).unwrap();assert_eq!(removed.capacity(),0);
  prepare_removal_index(&mut removed,&mut effect(quote.copy_bytes,1)).unwrap();let index_allocation=removed.as_ptr();
  let site=proof.site(source,address,root,node).unwrap();
  let stage_anchor=||{site.anchor.as_ref().map(|anchor|SuccessorPatchDraft::receive(root,[path[0],path[1],anchor.index],SuccessorReferenceEdit::Append(anchor.reference())).unwrap())};
  if site.anchor.is_some(){
   for cut in 0..400{
    let mut draft=stage_anchor().unwrap();
    let mut retained=0;
    for _ in 0..cut {
     let quote=draft.quote().unwrap();
     let mut granted=effect(quote.copy_bytes,1);
     let receipt=draft.advance(root,&mut granted).unwrap().progress();
     assert_eq!(receipt.retained_capacity_bytes,granted.actual().unwrap_or(0));
     assert!(receipt.copied_bytes<=quote.copy_bytes);
     retained+=receipt.retained_capacity_bytes;
     if draft.ready(){break;}
    }
    let ready=draft.ready();
    while let Some(quote)=draft.close_quote(){
     let denied=draft.close(&mut effect(quote.copy_bytes,0)).unwrap().progress();assert_eq!(denied.released_bytes,0);
     let released=draft.close(&mut effect(quote.copy_bytes,1)).unwrap().progress().released_bytes;
     assert_eq!(released,quote.release_bytes);retained-=released;
    }
    assert_eq!(retained,0);
    if ready{break;}
   }
  }
  let mut anchor=stage_anchor();
  if let Some(draft)=anchor.as_mut(){
   while !draft.ready(){
    let q=draft.quote().unwrap();
    let denied=draft.advance(root,&mut effect(q.copy_bytes,0)).unwrap().progress();assert_eq!(denied.copied_bytes,0);
    draft.advance(root,&mut effect(q.copy_bytes,1)).unwrap();
   }
  }
  let mut output=None;let quote=numeric_removal_frame_demand();let work=numeric_removal_frame_work(anchor.is_some());
  frame_numeric_removal_paid(&proof,source,address,root,node,&mut parts,&mut removed,&mut anchor,&mut output,&mut effect(quote.copy_bytes,work-1)).unwrap();assert!(output.is_none());
  assert!(frame_numeric_removal_paid(&proof,alien,address,root,node,&mut parts,&mut removed,&mut anchor,&mut output,&mut effect(quote.copy_bytes,work)).is_err());
  frame_numeric_removal_paid(&proof,source,address,root,node,&mut parts,&mut removed,&mut anchor,&mut output,&mut effect(quote.copy_bytes,work)).unwrap();
  let part=&output.as_ref().unwrap().xml_parts.as_ref().unwrap().modified[0];
  let XmlNodeDiff::Element(r)=part.patch.document.as_ref().unwrap().root.as_ref().unwrap() else{panic!()};let data=&r.children.as_ref().unwrap().modified[0].diff;
  let XmlNodeDiff::Element(d)=data else{panic!()};let deletion=if removal=="row"{d}else{let XmlNodeDiff::Element(row)=&d.children.as_ref().unwrap().modified[0].diff else{panic!()};row};
  assert_eq!(deletion.children.as_ref().unwrap().removed.as_ptr(),index_allocation);assert_eq!(deletion.children.as_ref().unwrap().removed.as_slice(), &[if removal=="row"{path[1]}else{path[2]}]);
  let changes=&deletion.children.as_ref().unwrap().modified;
  if let Some((index,reference))=expected_anchor {
   let [edit]=changes.as_slice() else{panic!("missing generated coordinate")};assert_eq!(edit.index,index);
   let XmlNodeDiff::Element(patch)=&edit.diff else{panic!("expected successor attributes")};
   let attrs=patch.attributes.as_ref().unwrap();let [generated]=attrs.added.as_slice() else{panic!("unexpected attribute rows")};
   assert_eq!((generated.name.as_str(),generated.value.as_str()),("r",reference));
   let XmlNode::Element{children,..}=root.get() else{panic!()};let XmlNode::Element{children,..}=&children[path[0]] else{panic!()};let XmlNode::Element{children,..}=&children[path[1]] else{panic!()};let XmlNode::Element{attrs:original,..}=&children[index] else{panic!()};
   assert!(attrs.order.iter().map(String::as_str).eq(original.iter().map(|attr|attr.name.as_str()).chain(["r"])));
  }else{assert!(changes.is_empty());}
  let mut binding=None;let q=NumericRemovalDiffBinding::demand();
  NumericRemovalDiffBinding::receive(&proof,source,address,root,node,&output,&mut binding,&mut effect(q.copy_bytes,12)).unwrap();
  let b=binding.as_mut().unwrap();let q=NumericRemovalDiffBinding::path_demand();
  while !b.matches_publication(&output){b.advance_path(address,&output,2,&mut effect(q.copy_bytes,2)).unwrap();}
  let result=output.take().unwrap();let admitted=RetainedCloneRef{value:&result,identity:(77,0,0,0)};
  assert_eq!(b.matches_admitted(address,admitted,&mut effect(usize::MAX,11)).result.unwrap().is_none(),true);
  assert_eq!(b.matches_admitted(address,admitted,&mut effect(usize::MAX,12)).result.unwrap().unwrap().0,true);
  let other=XlsxDiff{opc:None,xml_parts:None};let foreign=RetainedCloneRef{value:&other,identity:(88,0,0,0)};assert!(b.matches_admitted(address,foreign,&mut effect(usize::MAX,12)).result.is_err());
  NumericRemovalDiffBinding::retire(&mut binding,&mut effect(NumericRemovalDiffBinding::demand().copy_bytes,1)).unwrap();
 }
"""
assert needle in s;s=s.replace(needle,insert+needle,1)
with tempfile.TemporaryDirectory(prefix='numeric-publication-',dir=ticket/'🗑️generated') as d:
 src=Path(d)/'law.rs';exe=Path(d)/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
for item in prior['cases']:
 if item['status']!='ready': continue
 doc=minidom.parseString(item['xml'].replace('$NS',prior['ns']));worksheet=doc.documentElement
 data=worksheet.childNodes[0];row=data.childNodes[0];cell=row.childNodes[0]
 assert cell.getAttribute('r')=='B2'
 before=[node.getAttribute('r') for node in worksheet.getElementsByTagNameNS(prior['ns'],'c')]
 parent,target=(data,row) if item['removal']=='row' else (row,cell)
 if "anchor" in item:
  index,reference=item["anchor"]
  row.childNodes[index].setAttribute("r",reference)
  before[1]=reference
 parent.removeChild(target)
 after=[node.getAttribute('r') for node in worksheet.getElementsByTagNameNS(prior['ns'],'c')]
 assert after==before[1:] and (row.parentNode is None)==(item['removal']=='row')
 if "anchor" in item:
  fixture_book=Workbook();fixture_book.active["C2"]=1
  seed=BytesIO();fixture_book.save(seed)
  saved=BytesIO()
  with ZipFile(seed) as original, ZipFile(saved,"w") as archive:
   for name in original.namelist():
    data=original.read(name)
    if name=="xl/worksheets/sheet1.xml":data=worksheet.toxml(encoding="utf-8")
    archive.writestr(name,data)
  independent=load_workbook(saved).active
  assert independent["B2"].value is None and independent["C2"].value==5

book=Workbook();book.active['B2']=12.5;book.active['C2']=9;del book.active['B2'];data=BytesIO();book.save(data);sheet=load_workbook(data).active;assert sheet['B2'].value is None and sheet['C2'].value==9
print('Actual proof and sparse typed removal publication passed; OpenPyXL confirms neighboring cell')
