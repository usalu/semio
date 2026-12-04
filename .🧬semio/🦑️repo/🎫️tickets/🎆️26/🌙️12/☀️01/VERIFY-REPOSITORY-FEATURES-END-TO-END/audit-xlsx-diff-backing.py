# Test actual-source paid diff backing against shaped effect receipts.
from pathlib import Path
from io import BytesIO
import json,runpy,tempfile,subprocess,shutil
from openpyxl import Workbook,load_workbook
fixture=json.loads(next(Path('✏️s').rglob('📋️retained-insert/💾️.json')).read_text())
b=Workbook();b.active[fixture['originalCell']]=fixture['originalValue'];stream=BytesIO();b.save(stream);before=stream.getvalue();assert load_workbook(BytesIO(before)).active[fixture['originalCell']].value==fixture['originalValue']
prior=runpy.run_path(str(Path(__file__).parent/'audit-xlsx-retained-diff.py'));s=prior['stubs'];s=s[:s.index('fn main(){')]
s=s.replace('pub mod retained_clone {',"pub mod retained_clone { use crate::{Grant,RetirementDemand}; pub fn retained_clone_grant_admits(g:Grant,d:RetirementDemand)->bool{g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes} ")
mock="""
#[derive(Clone,Copy,Default)]pub struct RetirementDemand{pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
#[derive(Clone,Copy)]pub struct Grant{pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize}
#[derive(Default)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
pub enum RetainedCloneStep{Complete(RetainedCloneProgress),Progress(RetainedCloneProgress)}
#[derive(Debug)]pub struct ValueError;impl ValueError{pub fn invariant(_: &str)->Self{Self}pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}}
pub struct RetainedAllocationEffect<'a>{pub grant:Grant,pub marker:&'a mut Option<usize>,pub work:u64}impl<'a> RetainedAllocationEffect<'a>{pub fn grant(&self)->Grant{self.grant}pub fn actual(&mut self)->&mut Option<usize>{self.marker}pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.work)}pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if self.work<n{return Ok(false)}self.work-=n;Ok(true)}}
"""
s=mock+s
actual=next(Path('✏️s').rglob('🧳️retained-insert/💾️diff-backing/🦀️.rs')).read_text().replace('//!','//',1)
s+='\nmod backing {\n'+actual+'\n}\nuse backing::*;\n'
checks="""
fn effect<'a>(marker:&'a mut Option<usize>,paid:bool)->RetainedAllocationEffect<'a>{RetainedAllocationEffect{grant:Grant{maximum_copy_bytes:if paid{usize::MAX}else{0},maximum_capacity_bytes:if paid{usize::MAX}else{0},maximum_release_bytes:if paid{usize::MAX}else{0}},marker,work:if paid{10}else{0}}}
fn main(){
 for count in [0,1,2,3,4] {let mut backing=ScalarDiffBacking::default();for _ in 0..count{let d=backing.next_demand().unwrap();let mut marker=None;let mut e=effect(&mut marker,false);assert!(matches!(backing.advance(&mut e).unwrap(),RetainedCloneStep::Progress(_)));assert!(marker.is_none());let mut e=effect(&mut marker,true);let step=backing.advance(&mut e).unwrap();let receipt=match step{RetainedCloneStep::Progress(p)|RetainedCloneStep::Complete(p)=>p};assert_eq!(marker,Some(receipt.retained_capacity_bytes));assert!(receipt.retained_capacity_bytes>=d.capacity_bytes);}
 loop{let d=backing.close_demand();if backing.is_empty()&&d.release_bytes==0{let mut marker=None;let mut e=effect(&mut marker,true);let _=backing.close(&mut e).unwrap();break}let mut marker=None;let mut e=effect(&mut marker,false);let _=backing.close(&mut e).unwrap();assert_eq!(backing.close_demand().release_bytes,d.release_bytes);let mut e=effect(&mut marker,true);let step=backing.close(&mut e).unwrap();let receipt=match step{RetainedCloneStep::Progress(p)|RetainedCloneStep::Complete(p)=>p};assert_eq!(receipt.released_bytes,d.release_bytes);}
 assert!(backing.is_empty());}
 let mut backing=ScalarDiffBacking::default();for _ in 0..4 {let mut marker=None;let mut e=effect(&mut marker,true);let _=backing.advance(&mut e).unwrap();}
 let mut input=ScalarDiffInputs{part_path:Some("sheet.xml".into()),node:Some(XmlNode(7)),added:vec![],inner:vec![],outer:vec![],parts:vec![]};let mut marker=None;let mut e=effect(&mut marker,false);let _=backing.transfer(&mut input,&mut e).unwrap();assert!(input.added.capacity()==0);let mut e=effect(&mut marker,true);let _=backing.transfer(&mut input,&mut e).unwrap();assert!(backing.is_empty());
 while scalar_diff_inputs_close_demand(&input).unwrap().release_bytes>0{let demand=scalar_diff_inputs_close_demand(&input).unwrap();let mut marker=None;let mut e=effect(&mut marker,true);let step=close_scalar_diff_inputs(&mut input,&mut e).unwrap();let receipt=match step{RetainedCloneStep::Progress(p)|RetainedCloneStep::Complete(p)=>p};assert_eq!(receipt.released_bytes,demand.release_bytes);assert_eq!(input.node.as_ref().unwrap().0,7);assert_eq!(input.part_path.as_deref(),Some("sheet.xml"));}
}
"""
assert fixture['cancelAfterAllocations']==[0,1,2,3,4] and fixture['transferThenCancel']
with tempfile.TemporaryDirectory(prefix='diff-backing-',dir=Path(__file__).parent/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(s+checks);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
assert load_workbook(BytesIO(before)).active[fixture['originalCell']].value==fixture['originalValue']
print('Paid vector staging, cancellation and original workbook checks passed')
