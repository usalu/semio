# Compare source-bound vacancy orchestration with independent workbook ranges.
from pathlib import Path
from io import BytesIO
import json, tempfile, subprocess, shutil, runpy
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.formula import ArrayFormula
from openpyxl.utils import get_column_letter
prior=runpy.run_path(str(Path(__file__).parent/'audit-xlsx-retained-insert.py'))
root=prior['root']; cases=json.loads((root/'🧬️mutations/🧪️tests/📋️retained-insert/🧮️.json').read_text())['cases']
for case in cases:
    book=Workbook(); sheet=book.active
    for a,b,c,d in case['groups']:
        start=f'{get_column_letter(b+1)}{a}';end=f'{get_column_letter(d+1)}{c}'
        sheet[start]=ArrayFormula(ref=f'{start}:{end}',text='=1')
    if case['merged']: sheet.merge_cells('A1:C3')
    stream=BytesIO();book.save(stream);sheet=load_workbook(stream).active
    target_row,target_col=case['target'];assert sheet.cell(target_row,target_col+1).value is None
    owned=any(a<=target_row<=c and b<=target_col<=d for a,b,c,d in case['groups'])
    assert case['admitted']==(not owned)
    if case['groups']: assert sheet['A1'].value.ref=='A1:C3'
    if case['merged']: assert 'A1:C3' in [str(item) for item in sheet.merged_cells.ranges]
s=prior['stubs']; start=s.index('mod component {'); end=s.index('\nuse retained_clone::RetainedCloneRef;',start)
actual=(root/'🧬️mutations/🧳️retained-insert/🦀️.rs').read_text().replace('//!','//',1)
s=s[:start]+'mod component {\n'+actual+'\n}\n'+s[end:]
s=s.replace('pub events:Vec<WorksheetCellStatus>','pub events:Vec<WorksheetCellStatus>, pub groups:Vec<(u32,u32,u32,u32)>')
s=s.replace('mod xlsx_model { pub mod vocabulary {',"pub struct ValueError; pub struct RetirementDemand; pub struct RetainedAllocationEffect<'a>(pub std::marker::PhantomData<&'a ()>); pub struct RetainedCloneStep; pub struct RetainedWorkOutcome<T,E>(pub std::marker::PhantomData<(T,E)>);\nmod xlsx_model { pub mod vocabulary { pub mod rectangle_overlap { pub mod growth {pub struct OverlapGrowth;} }")
s=s.replace('pub mod cell_address {pub const',"""pub mod cell_address { pub mod array_groups {
 use crate::{schema::snapshot::XmlNode, xlsx_model::vocabulary::rectangle_overlap::growth::OverlapGrowth,ValueError,RetirementDemand,RetainedAllocationEffect,RetainedWorkOutcome,RetainedCloneStep};
 #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum OverlapStorage { Nodes(usize) }
 #[derive(Clone,Copy)] pub enum ArrayGroupStatus { Progress,NeedBudget(usize),NeedStorage(OverlapStorage),Complete }
 pub struct ArrayCreationVacancyCursor { target:(u32,u32,u32,u32), done:bool, retiring:bool, storage:bool, owned:bool }
 impl ArrayCreationVacancyCursor {
  pub fn new(target:(u32,u32,u32,u32))->Self{Self{target,done:false,retiring:false,storage:false,owned:false}}
  pub fn advance_membership(&mut self,root:&XmlNode,_:usize)->Result<(usize,ArrayGroupStatus),&'static str>{if !root.groups.is_empty()&&!self.storage{return Ok((1,ArrayGroupStatus::NeedStorage(OverlapStorage::Nodes(1))))}self.owned=root.groups.iter().any(|&(a,b,c,d)|a<=self.target.0&&self.target.0<=c&&b<=self.target.1&&self.target.1<=d);self.done=true;Ok((1,ArrayGroupStatus::Complete))}
  pub fn membership(&self)->Option<bool>{self.done.then_some(self.owned)}
  pub fn is_retiring(&self)->bool{self.retiring}
  pub fn select_growth(&self,_:OverlapStorage)->Result<OverlapGrowth,ValueError>{Ok(OverlapGrowth)}
  pub fn growth_demand(&self,_:&OverlapGrowth)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand)}
  pub fn advance_growth(&mut self,_:&mut OverlapGrowth,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,ValueError>{self.storage=true;RetainedWorkOutcome(std::marker::PhantomData)}
  pub fn begin_retirement(&mut self){self.retiring=true}
  pub fn take_retirement_diagnostic(&mut self)->Option<&'static str>{None}
  pub fn next_release_bytes(&self)->usize{usize::from(self.storage)}
  pub fn next_release_copy_bytes(&self)->usize{usize::from(self.storage)}
  pub fn release_storage(&mut self,_:usize)->usize{let n=usize::from(self.storage);self.storage=false;n}
  pub fn retirement_ready(&self)->bool{self.retiring&&!self.storage}
 }
 } pub const""")
s=s.replace('super::cell_address::array_groups','crate::xlsx_inferences::cell_address::array_groups')
checks=[]
for c in cases:
    groups=','.join('('+','.join(map(str,g))+')' for g in c['groups'])
    events=','.join('S::Row{index:0,row:'+str(g[0])+',explicit:true},S::Cell(P{path:[0,0,0],row:'+str(g[0])+',col:'+str(g[1])+',explicit:true})' for g in c['groups'])
    expected='assert!(ready&&!error);' if c['admitted'] else 'assert!(error&&!ready);'
    checks.append('{let root=XmlNode{events:vec!['+events+'],groups:vec!['+groups+']};let source=RetainedCloneRef{value:&root,id:2};let mut proof=ScalarVacancyProof::new(source,'+str(c['target'][0])+','+str(c['target'][1])+').unwrap();assert_eq!(proof.advance(source,2).unwrap().0,0);assert!(proof.advance(RetainedCloneRef{value:&root,id:3},3).is_err());let(mut ready,mut error)=(false,false);for _ in 0..100 {match proof.advance(source,3){Ok((w,ScalarVacancyProgress::NeedStorage(d)))=>{assert!(w<=3);let mut growth=proof.select_growth(d).ok().unwrap();let mut effect=RetainedAllocationEffect(std::marker::PhantomData);let _=proof.advance_growth(&mut growth,&mut effect);},Ok((w,ScalarVacancyProgress::Complete(_)))=>{assert!(w<=3);ready=true;break},Ok((w,_))=>assert!(w<=3),Err(_)=>{error=true;break}}}'+expected+'proof.begin_retirement();let(bytes,_)=proof.next_release();proof.release_storage(bytes);assert!(proof.retirement_ready());}')
with tempfile.TemporaryDirectory(prefix='vacancy-',dir=Path(__file__).parent/'🗑️generated') as d:
    d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(s+'fn main(){'+''.join(checks)+'}')
    subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60)
    subprocess.run([str(exe)],check=True,timeout=30)
print('Scalar vacancy orchestration and OpenPyXL array/merge cases passed')
