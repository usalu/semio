"""🧪 Compose actual workbook, sheet target and group worker under shaped Store/allocator."""
from pathlib import Path
import runpy,subprocess,shutil,tempfile,re
T=Path(__file__).parent
p=runpy.run_path(str(T/"audit-xlsx-sheet-target.py"));scan=runpy.run_path(str(T/"audit-xlsx-array-one-unit-real.py"));repo=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
shape=p["shape"]
shape=shape[:shape.index("struct WorksheetInsertionView")]
shape=shape.replace("#[derive(Clone,Copy)]enum WorksheetChildInsertion{Cell}","use insertion::{WorksheetChildInsertion,WorksheetInsertionView};")
start=shape.index("impl InsertionRevisionOutput{fn authenticate(");end=shape.index("#[derive(Default,Clone,Copy)]struct RetirementDemand",start)
shape=shape[:start]+r"""impl InsertionRevisionOutput{fn authenticate(&self,g:u64,r:[u8;32],o:&Arc<XlsxSnapshot>,cx:&StepContext)->Result<(&(),&XmlNode,WorksheetChildInsertion),ValueError>{self.authenticated_read(g,r,o,cx)?;Ok((&(),&self.node,WorksheetChildInsertion::Cell{sheet_data:0,row:0,cell:1}))}fn cell_revision_tree(&self)->Option<(&XmlNode,&XmlNode)>{let root=self.read.snapshot().xml_parts.iter().find(|p|p.path=="xl/worksheets/sheet1.xml")?.document.root.as_ref()?;Some((root,&self.node))}}
"""+shape[end:]
shape=shape.replace("struct InsertionRevisionOutput{read:OriginalWorksheetRead}","struct InsertionRevisionOutput{read:OriginalWorksheetRead,node:XmlNode}")
shape=shape.replace("struct RetirementDemand{copy_bytes:usize,depth:usize}","struct RetirementDemand{copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}")
shape=shape.replace("struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}","struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,released_bytes:usize}")
shape=shape.replace("fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}","fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}fn retained_progress(&self)->RetainedCloneProgress{Default::default()}")
shape=shape.replace("self.copy>=d.copy_bytes}","self.copy>=d.copy_bytes}")
group=next(repo.rglob("🧮️reference-work/sheet-groups.rs")).read_text();group=group[group.index("/// 🚦 The first"):]
extra=r"""
struct OverlapGrowth{request:OverlapStorage,done:bool}impl OverlapGrowth{fn is_complete(&self)->bool{self.done}fn terminal_is_empty(&self)->bool{true}fn close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(Default::default())}fn close_step(&mut self,_:&mut Effect)->RetainedWorkOutcome{unreachable!()}}
use group::{ArrayCreationVacancyCursor,ArrayGroupStatus};
impl ArrayCreationVacancyCursor{fn select_growth(&self,d:OverlapStorage)->Result<OverlapGrowth,ValueError>{Ok(OverlapGrowth{request:d,done:false})}fn growth_demand(&self,_:&OverlapGrowth)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:1024,capacity_bytes:1024,..Default::default()})}fn advance_growth(&mut self,g:&mut OverlapGrowth,e:&mut Effect)->RetainedWorkOutcome{e.performed(1).unwrap();self.reserve(g.request).unwrap();g.done=true;RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:1}}}
"""
fixture=r"""
mod entries{use super::*;ENTRIES}use entries::{WorkbookEntriesCursor,WorkbookEntryStatus};mod workbook_source{use super::*;WORKER}use workbook_source::WorkbookSource;mod sheet{use super::*;TARGET}use sheet::WorksheetTarget;mod groups{use super::*;GROUP}
fn e(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs:attrs.iter().map(|(n,v)|XmlAttr{name:(*n).into(),value:(*v).into()}).collect(),children}}
fn main(){
 let ns=SPREADSHEETML_NAMESPACES[0];let worksheet=|row:&str,cell:&str,formula:Vec<XmlNode>|e("worksheet",&[("xmlns",ns)],vec![e("sheetData",&[],vec![e("row",&[("r",row)],vec![e("c",&[("r",cell)],formula)])])]);
 let root=e("workbook",&[("xmlns",ns),("xmlns:r",OFFICE_RELATIONSHIP_NAMESPACES[0])],vec![e("sheets",&[],vec![e("sheet",&[("name","First"),("r:id","rId1")],vec![]),e("sheet",&[("name","Second"),("r:id","rId2")],vec![])])]);
 let rels=vec![Relationship{id:"rId1".into(),rel_type:"worksheet".into(),target:"worksheets/sheet1.xml".into()},Relationship{id:"rId2".into(),rel_type:"worksheet".into(),target:"worksheets/sheet2.xml".into()}];let second_formula=e("f",&[("t","array"),("ref","A2:A3")],vec![]);
 let owner=Arc::new(XlsxSnapshot{opc:OpcPackage{relationships:Relationships(vec![("".into(),vec![Relationship{id:"root".into(),rel_type:"transitional".into(),target:"xl/workbook.xml".into()}]),("xl/workbook.xml".into(),rels)])},xml_parts:vec![Part{path:"xl/worksheets/sheet2.xml".into(),document:Document{root:Some(worksheet("2","A2",vec![second_formula]))}},Part{path:"xl/workbook.xml".into(),document:Document{root:Some(root)}},Part{path:"xl/worksheets/sheet1.xml".into(),document:Document{root:Some(worksheet("1","A1",vec![]))}}]});
 let staged=e("c",&[("r","B1")],vec![e("f",&[("t","array"),("ref","B1:C1")],vec![])]);let proof=InsertionRevisionOutput{read:OriginalWorksheetRead{owner:Arc::clone(&owner),stale:std::cell::Cell::new(false)},node:staged};let mut wbpath=[0u8;100];let mut wb=None;assert!(WorkbookSource::receive(&proof,&owner,7,[8;32],&mut wbpath,&mut wb,&mut turn(usize::MAX,false)).unwrap());let mut observed=Vec::new();
 for _ in 0..2{for _ in 0..10000{if wb.as_mut().unwrap().advance(&mut turn(usize::MAX,false)).unwrap()==workbook_source::WorkbookSourceStep::Entry{break}}{let mut path=[0u8;100];let mut target=None;assert!(WorksheetTarget::receive(wb.as_ref().unwrap(),&mut path,&mut target,&mut turn(usize::MAX,false)).unwrap());for _ in 0..20000{if target.as_mut().unwrap().advance(&mut turn(usize::MAX,false)).unwrap()==sheet::WorksheetTargetStep::Ready{break}}{let mut worker=None;assert!(groups::SheetGroupWork::receive(target.as_ref().unwrap(),&mut worker,&mut turn(usize::MAX,false)).unwrap());for _ in 0..50000{let w=worker.as_mut().unwrap();let mut turn1=turn(usize::MAX,false);match w.advance(&mut turn1).unwrap(){groups::SheetGroupStep::Ready=>{let v=w.group(&turn(usize::MAX,false)).unwrap().unwrap();observed.push((v.sheet_index,v.sheet_name.to_owned(),v.path,v.bounds));assert!(w.acknowledge(&mut turn(usize::MAX,false)).unwrap())},groups::SheetGroupStep::Complete=>break,groups::SheetGroupStep::Progress=>assert_eq!(turn1.work,1),x=>panic!("unexpected {x:?}")}}for _ in 0..100{if worker.is_none(){break}groups::SheetGroupWork::close(&mut worker,&mut turn(usize::MAX,true)).unwrap();}assert!(worker.is_none());}assert!(WorksheetTarget::close(&mut target,&mut turn(usize::MAX,true)).unwrap());}assert!(wb.as_mut().unwrap().acknowledge(&mut turn(usize::MAX,false)).unwrap());}
 assert_eq!(observed,vec![(0,"First".into(),[0,0,1],[1,1,1,2]),(1,"Second".into(),[0,0,0],[2,0,3,0])]);assert!(WorkbookSource::close(&mut wb,&mut turn(usize::MAX,true)).unwrap());println!("joined actual workbook, worksheet target and two-pass group order passed");
}
""".replace("ENTRIES",p["entries"]).replace("WORKER",p["work"]).replace("TARGET",p["source"]).replace("GROUP",group)
body=scan["body"].replace(scan["law"],"\n".join([shape,p["p"]["relationship"],p["rel"],p["p"]["part"],re.sub(r"\bPhase\b","TargetPhase",p["p"]["target"]),extra,fixture]))
body=body.replace('const OFFICE_RELATIONSHIP_NAMESPACES:[&str;0]=[];', 'const OFFICE_RELATIONSHIP_NAMESPACES:[&str;2]=["http://schemas.openxmlformats.org/officeDocument/2006/relationships","http://purl.oclc.org/ooxml/officeDocument/relationships"];')
with tempfile.TemporaryDirectory(prefix="sheet-groups-joined-",dir=T/"🗑️generated") as d:
 d=Path(d);source=d/"law.rs";exe=d/"law";source.write_text(body);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(source),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
