"""🧪 Compile and exercise the real workbook-root source authority."""
from pathlib import Path
import runpy, shutil, subprocess, tempfile
ticket=Path(__file__).parent
base=runpy.run_path(str(ticket/"audit-xlsx-sparse-swap.py"))
source=next(Path("✏️s").rglob("workbook-root-plan.rs")).resolve()
law=base["law"].replace("pub mod schema{pub mod snapshot", "pub mod schema{pub mod diff{pub mod retained_children_clone{pub struct RetainedXmlChildrenClone;}}pub mod snapshot",1)
stub=r'''
mod candidate_slot{pub struct WorksheetCandidateAllocation;}
mod indexed_insertion{
 use super::*;
 pub struct WorksheetIndexedEdit;
 impl WorksheetIndexedEdit{
 pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1}}
 pub fn birth_work()->u64{1}
 pub fn stage_swap_work()->u64{1}
 pub fn receive(_:retained_clone::RetainedCloneRef<XmlNode>,_:retained_clone::RetainedCloneRef<XmlNode>,_:&mut schema::diff::retained_children_clone::RetainedXmlChildrenClone,_:&mut Option<candidate_slot::WorksheetCandidateAllocation>,_:usize,_:&mut Option<Self>,_:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{RetainedWorkOutcome{result:Ok(None),work:0}}
 pub fn receive_replacement(a:retained_clone::RetainedCloneRef<XmlNode>,b:retained_clone::RetainedCloneRef<XmlNode>,c:&mut schema::diff::retained_children_clone::RetainedXmlChildrenClone,d:&mut Option<candidate_slot::WorksheetCandidateAllocation>,e:usize,f:&mut Option<Self>,g:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{Self::receive(a,b,c,d,e,f,g)}
 pub fn receive_removal(a:retained_clone::RetainedCloneRef<XmlNode>,b:retained_clone::RetainedCloneRef<XmlNode>,c:&mut schema::diff::retained_children_clone::RetainedXmlChildrenClone,d:&mut Option<candidate_slot::WorksheetCandidateAllocation>,e:usize,f:&mut Option<Self>,g:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{Self::receive(a,b,c,d,e,f,g)}
 pub fn stage_swap<S:sparse_swap::WorksheetChildrenStorage>(&mut self,_:retained_clone::RetainedCloneRef<S>,_:retained_clone::RetainedCloneRef<XmlNode>,_:&mut S,_:sparse_swap::WorksheetChildrenTarget,_:&mut Option<sparse_swap::WorksheetChildrenSwap>,_:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{RetainedWorkOutcome{result:Ok(None),work:0}}
 }}
mod swap_transaction{
 use super::*;pub struct WorksheetSwapTransaction;
 impl WorksheetSwapTransaction {
 pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1}}
 pub fn stage<F>(_:&mut Option<Self>,_:u64,e:&mut RetainedAllocationEffect,f:F)->RetainedWorkOutcome<Option<RetainedCloneProgress>> where F:FnOnce(&mut Option<sparse_swap::WorksheetChildrenSwap>,&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{f(&mut None,e)}
 }}
#[path="SOURCE"] mod workbook_root_plan;
'''.replace("SOURCE",str(source))
law=law.replace("STORAGE", "STORAGE") if False else law
law=law.replace("use sparse_swap as live;",stub+"\nuse sparse_swap as live;",1)
test=r'''
 use workbook_root_plan::{WorkbookRootChildEdit as E,WorkbookRootChildPlan as P};
 let original=workbook();let root=original.xml_parts[0].document.root.as_ref().unwrap();
 let snap=RetainedCloneRef{v:&original,id:(8,0,&original as *const _ as usize,0)};
 let rootref=RetainedCloneRef{v:root,id:(8,0,root as *const _ as usize,0)};
 let XmlNode::Element{children}=root else{panic!()};let old=&children[0];
 let previous=RetainedCloneRef{v:old,id:(8,0,old as *const _ as usize,0)};
 let new=element(vec![]);let authored=RetainedCloneRef{v:&new,id:(9,0,&new as *const _ as usize,0)};
 let q=P::birth_demand().copy_bytes;
 for (edit,old,new) in [(E::Insert(0),None,Some(authored)),(E::Replace(0),Some(previous),Some(authored)),(E::Remove(0),Some(previous),None)]{
  let mut owner=None;
  assert!(P::receive(snap,rootref,old,new,0,edit,&mut owner,&mut effect(q-1,2,1)).result.unwrap().is_none());
  assert!(P::receive(snap,rootref,old,new,0,edit,&mut owner,&mut effect(q,1,1)).result.unwrap().is_none());
  assert!(P::receive(snap,rootref,old,new,0,edit,&mut owner,&mut effect(q,2,1)).result.unwrap().is_some());
  assert!(matches!(owner.as_ref().unwrap().target(),T::Root{part:0}));
  let mut capture=schema::diff::retained_children_clone::RetainedXmlChildrenClone;
  let mut candidate=None;let mut indexed=None;
  let bound=owner.as_ref().unwrap();
  assert!(bound.begin_indexed(snap,rootref,old,new,&mut capture,&mut candidate,&mut indexed,&mut effect(P::indexed_demand().copy_bytes,P::indexed_work(),2)).result.is_err());
  assert!(bound.begin_indexed(snap,rootref,old,new,&mut capture,&mut candidate,&mut indexed,&mut effect(P::indexed_demand().copy_bytes,P::indexed_work(),1)).result.unwrap().is_none());
  let close=P::close_demand().copy_bytes;
  assert!(P::close(&mut owner,&mut effect(close,1,2)).result.is_err());
  assert!(P::close(&mut owner,&mut effect(close-1,1,1)).result.unwrap().is_none());assert!(owner.is_some());
  assert!(P::close(&mut owner,&mut effect(close,1,1)).result.unwrap().is_some());assert!(owner.is_none());

 }
 let mut output=None;
 assert!(P::receive(snap,rootref,Some(previous),None,0,E::Remove(1),&mut output,&mut effect(q,2,1)).result.is_err());
 assert!(P::receive(snap,rootref,None,Some(authored),1,E::Insert(0),&mut output,&mut effect(q,2,1)).result.is_err());
 let foreign=RetainedCloneRef{v:root,id:(77,0,root as *const _ as usize,0)};
 assert!(P::receive(snap,foreign,None,Some(authored),0,E::Insert(0),&mut output,&mut effect(q,2,1)).result.is_err());
'''
law=law.replace(' println!("live XLSX worksheet',test+' println!("live XLSX worksheet',1)
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 src=Path(d)/"law.rs";src.write_text(law)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(src),"-o",str(Path(d)/"law")],check=True)
 subprocess.run([str(Path(d)/"law")],check=True)
print("actual root-plan source binding compiled and passed shaped source/coordinate/grant checks")
