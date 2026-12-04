"""🧪 Exercise actual paged traversal with staged per-step effect charges."""
from pathlib import Path
import runpy,subprocess,sys,tempfile
p=Path(__file__).resolve().parent
source_path=Path('🧰️framework/🔨️modules/🌱️value/📋️list/🦀️.rs')
source=source_path.read_text()
start=source.index('    /// 🫴️ Appends the original donor with one original-effect charge per traversed step.')
end=source.index('    pub fn push_reserved(&mut self, value: T)',start)
import textwrap
live_method=textwrap.dedent(source[start:end])
read=Path.read_text
def patched(path,*args,**kwargs):
 value=read(path,*args,**kwargs)
 return value[:start]+value[end:] if path==source_path else value
try:
 Path.read_text=patched
 prior=runpy.run_path(str(p/'audit-xlsx-paged-native-work.py'))
finally:Path.read_text=read
stub=prior['stub']
stub=stub.replace('#[derive(Debug,Default)] pub struct RetirementDemand','#[derive(Debug,Default,Clone,Copy)] pub struct RetirementDemand')
stub=stub.replace('pub enum ValueRefusalKind {OwnershipLimit}','pub enum ValueRefusalKind {OwnershipLimit,WorkLimit}')
anchor='    #[derive(Debug)] pub struct RetainedWorkOutcome'
assert stub.count(anchor)==1
extra="""
    pub fn retained_clone_grant_admits(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_depth>=d.depth}
    pub struct RetainedAllocationEffect<'a>{pub remaining:u64,pub done:u64,pub grant:RetainedCloneGrant,pub marker:std::marker::PhantomData<&'a ()>}
    impl RetainedAllocationEffect<'_>{pub fn grant(&self)->RetainedCloneGrant{self.grant}pub fn performed_boundary(&self)->u64{self.done}pub fn performed_since(&self,b:u64)->Result<u128,ValueError>{Ok((self.done-b) as u128)}pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)}pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.remaining{return Ok(false)}self.remaining-=n;self.done+=n;Ok(true)}}
"""
stub=stub.replace(anchor,extra+anchor)
stub=stub.replace('impl<T,const N:usize> PagedList<T,N>{','impl From<PagedListError> for semio_framework_value_control_contract::ValueError{fn from(_:PagedListError)->Self{Self}}\nimpl<T,const N:usize> PagedList<T,N>{')
method=live_method
assert method.strip()==(p/'xlsx-paged-effect-append-stage.rs').read_text().strip()
prefix=prior['end'][:prior['end'].index('fn main(){')]
law=r"""
fn effect(work:u64)->semio_framework_value_control_contract::RetainedAllocationEffect<'static>{semio_framework_value_control_contract::RetainedAllocationEffect{remaining:work,done:0,grant:semio_framework_value_control_contract::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_depth:usize::MAX},marker:std::marker::PhantomData}}
fn main(){
 let mut good=list(false);let q=good.push_reserved_source_work_demand().unwrap();let mut input=Some(52);let mut no=effect(q-1);
 let denied=good.push_reserved_effect(&mut input,&mut no);assert_eq!(denied.work,0);assert_eq!(no.done,0);assert_eq!(input,Some(52));assert_eq!(good.length,3);
 let mut yes=effect(q);let done=good.push_reserved_effect(&mut input,&mut yes);assert!(done.result.is_ok());assert_eq!(done.work,q as u128);assert_eq!(yes.done,q);assert_eq!(input,None);assert_eq!(good.length,4);
 let mut broken=list(true);let q=broken.push_reserved_source_work_demand().unwrap();let mut input=Some(52);let mut loan=effect(q);let failed=broken.push_reserved_effect(&mut input,&mut loan);assert!(failed.result.is_err());assert!(failed.work<q as u128);assert_eq!(failed.work,loan.done as u128);assert_eq!(input,Some(52));assert_eq!(broken.length,3);
 println!("per-step append: denial 0, success {q}, broken path {}",failed.work);
}
"""
gen=p/'🗑️generated';gen.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='paged-effect-',dir=gen) as temp:
 src=Path(temp)/'proof.rs';exe=Path(temp)/'proof';src.write_text(stub+prior['actual']+'\n'+method+prefix+law)
 subprocess.run(['rustc','--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60)
 subprocess.run([str(exe)],check=True,timeout=10)
