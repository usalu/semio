"""🧪 Real numeric removal decision, proof and sparse frame with paid interruption cuts."""
from pathlib import Path
import runpy,tempfile,subprocess,shutil

ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/'audit-xlsx-retained-remove-publication.py'))
s=prior['s']
s=s.replace('extern crate self as semio_framework_value;','extern crate self as semio_framework_value; extern crate self as semio_s_artifact_stdio_xlsx_base_retained_insert;')
s=s.replace('pub mod retained_clone{','pub mod retained_clone{ #[derive(Clone,Copy,PartialEq,Eq)] pub struct OriginalSourceTurnIdentity(pub u64,pub u64); #[derive(Clone,Copy,PartialEq,Eq)] pub struct OriginalSourceTurnIssuerIdentity(pub u64); impl OriginalSourceTurnIdentity{pub fn issuer(self)->OriginalSourceTurnIssuerIdentity{OriginalSourceTurnIssuerIdentity(self.0)}}')
s=s.replace("actual:Option<usize>,_p:PhantomData<&'a()>","actual:Option<usize>,dispatch:u64,_p:PhantomData<&'a()>")
s=s.replace('actual:None,_p:PhantomData','actual:None,dispatch:DISPATCH.fetch_add(1,std::sync::atomic::Ordering::Relaxed),_p:PhantomData')
s=s.replace('use std::marker::PhantomData;','use std::marker::PhantomData; static DISPATCH:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);')
s=s.replace('fn actual(&mut self)->&mut Option<usize>{&mut self.actual}', 'fn work_source_turn(&self)->Option<retained_clone::OriginalSourceTurnIdentity>{Some(retained_clone::OriginalSourceTurnIdentity(7,self.dispatch))} fn actual(&mut self)->&mut Option<usize>{&mut self.actual}')
s=s.replace("fn invariant(_:&'static str)->Self{Self}","fn invariant(_:&'static str)->Self{Self} fn retained_progress(&self)->RetainedCloneProgress{Default::default()}")
s=s.replace('pub enum RetainedCloneStep{','impl RetainedCloneProgress{fn saturating_add(self,o:Self)->Self{Self{copied_items:self.copied_items.saturating_add(o.copied_items),copied_bytes:self.copied_bytes.saturating_add(o.copied_bytes),retained_capacity_bytes:self.retained_capacity_bytes.saturating_add(o.retained_capacity_bytes),released_bytes:self.released_bytes.saturating_add(o.released_bytes)}} fn checked_add(self,o:Self)->Result<Self,ValueError>{Ok(self.saturating_add(o))}}\npub enum RetainedCloneStep{',1)
root=next(Path('✏️s').rglob('↩️retained-inverse/remove-decision.rs')).parent
backing_path=next(Path('✏️s').rglob('🧳️retained-insert/💾️diff-backing/🦀️.rs'))
b=backing_path.read_text();b=b[b.index('#[derive(Clone, Copy)]'):];b=b[:b.index('impl ScalarDiffBacking')]+b[b.index('impl<L> Drop for WorksheetDiffBacking'):];b=b.replace('grant.maximum_capacity_bytes','usize::MAX')
source=(root/'remove-decision.rs').read_text().replace('//!','//',1).replace('effect.grant().maximum_capacity_bytes','usize::MAX').replace('semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::','crate::schema::diff::')
header='mod backing { use super::*; use crate::retained_clone::retained_clone_grant_admits; use std::mem::{size_of,take}; '+b+'} pub use backing::WorksheetDiffBacking; mod decision { '+source+'} use decision::*;'
marker='fn element(name:&str,attrs:&[(&str,&str)],children:Vec<XmlNode>)->XmlNode'
assert marker in s;s=s.replace(marker,header+'\n'+marker,1)
needle=' if expected=="ready"{\n  let mut parts='
insert=r"""
 if expected=="ready"{
  let ds=NumericRemovalDecisionSources{mutation:source,address,root,node};let mut completed=0;
  for cut in 0..400{let mut decision=None;let mut result=None;let birth=NumericRemovalDecision::receive_demand();
   NumericRemovalDecision::receive(&proof,ds,&mut result,&mut decision,&mut effect(birth.copy_bytes,NumericRemovalDecision::receive_work()-1)).unwrap();assert!(decision.is_none());
   NumericRemovalDecision::receive(&proof,ds,&mut result,&mut decision,&mut effect(birth.copy_bytes,NumericRemovalDecision::receive_work())).unwrap();let mut turn=0;
   loop{let owner=decision.as_mut().unwrap();let(q,w)=owner.demand(ds,128).unwrap();
    assert_eq!(owner.advance(&proof,ds,&mut result,128,&mut effect(q.copy_bytes,w-1)).work,0);
    if turn==cut{break}let step=owner.advance(&proof,ds,&mut result,128,&mut effect(q.copy_bytes,w));assert!(step.work<=w as u128);let mark=step.result.unwrap().progress();assert!(mark.copied_bytes<=q.copy_bytes);assert!(mark.retained_capacity_bytes<=q.capacity_bytes);
    if owner.published(&result){let mut binding=None;owner.take_binding(&result,&mut binding,&mut effect(usize::MAX,1)).unwrap();assert!(binding.is_some());NumericRemovalDiffBinding::retire(&mut binding,&mut effect(usize::MAX,1)).unwrap();completed+=1;break}turn+=1;
   }
   let owner=decision.as_mut().unwrap();owner.begin_close(&mut effect(usize::MAX,0)).unwrap();owner.begin_close(&mut effect(usize::MAX,1)).unwrap();assert!(owner.demand(ds,128).is_err());for _ in 0..16{let q=owner.close_demand();let mut denied=effect(q.copy_bytes,0);assert!(matches!(owner.close(&mut denied).unwrap(),RetainedCloneStep::Progress(_)));let done=owner.close(&mut effect(q.copy_bytes,1)).unwrap();if matches!(done,RetainedCloneStep::Complete(_)){break}}
   assert!(owner.terminal_is_empty());NumericRemovalDecision::retire(&mut decision,&mut effect(birth.copy_bytes,1)).unwrap();assert!(decision.is_none());drop(result);if completed>0{assert!(turn>10);break}
  }assert_eq!(completed,1);
 }
"""
assert needle in s;s=s.replace(needle,insert+needle,1)
with tempfile.TemporaryDirectory(prefix='numeric-removal-decision-',dir=ticket/'🗑️generated') as d:
 src=Path(d)/'law.rs';exe=Path(d)/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=60)
print('Actual proof, sparse backing, decision and publication pass interruption cuts')
