"""🧪 Exercise actual paged-list path methods inside staged AVL overlap traversal."""
from pathlib import Path
import runpy, subprocess, sys, tempfile
p=Path(__file__).resolve().parent
prior=runpy.run_path(str(p/'audit-xlsx-overlap-active-insert.py'))

args=sys.argv
try:
    sys.argv=[str(p/'stage-xlsx-overlap-active-insert.py')]
    staged=runpy.run_path(sys.argv[0])['source']
finally:sys.argv=args
staged=staged[staged.index('use std::cmp'):staged.index('#[cfg(test)]')]
def once(s,a,b):
    assert s.count(a)==1,(a,s.count(a));return s.replace(a,b,1)
staged=once(staged,'    parents: [usize; AVL_DEPTH],\n    right: [bool; AVL_DEPTH],','    path: PathOwner,')
staged=once(staged,'parents: [0; AVL_DEPTH], right: [false; AVL_DEPTH],','path: PathOwner::new(),')
staged=once(staged,'                        cursor.parents[cursor.depth] = parent;\n                        cursor.right[cursor.depth] = right;', '                        cursor.path.push(PathEntry { node: parent, right });')
staged=once(staged,'                    let parent = cursor.parents[cursor.depth];\n                    let right = cursor.right[cursor.depth];', '                    let PathEntry { node: parent, right } = cursor.path.pop();')
source=Path('🧰️framework/🔨️modules/🌱️value/📋️list/🦀️.rs').read_text()
def piece(start,end):
    assert source.count(start)==1 and source.count(end)==1
    return source[source.index(start):source.index(end)]
methods='\n'.join([
    piece('    fn page_items(&self)','    pub fn iter(&self)'),
    piece('    fn leaf_mut(&mut self, index: usize)','    /// ⛽️ Quotes the exact index-digit'),
    piece('    pub fn push_reserved_source_work_demand(', '    pub fn push_reserved(&mut self, value: T)'),
    piece('    pub fn pop_source_work_demand(', '    /// 📤️ Moves the original tail into its empty resident'),
    piece('    pub fn pop(&mut self)', '    /// ♻️ Returns the exact physical byte grant')]).replace("RetainedAllocationEffect<'_>",'RetainedAllocationEffect')
root=r"""
#![allow(dead_code,unused_imports)]
mod semio_framework_value_control_contract {
    #[derive(Clone,Copy,Debug)] pub struct RetainedCloneGrant {pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_depth:usize}
    #[derive(Debug,Default,Clone,Copy)] pub struct RetirementDemand {pub copy_bytes:usize,pub depth:usize}
    pub fn retained_clone_grant_admits(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_depth>=d.depth}
    #[derive(Debug,Default)] pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize}
    #[derive(Debug)] pub enum RetainedCloneStep {Progress(RetainedCloneProgress), Complete(RetainedCloneProgress)}
    #[derive(Debug)] pub struct ValueError;
    #[derive(Debug)] pub enum ValueRefusalKind {OwnershipLimit,WorkLimit}
    impl ValueError {pub fn literal(_:ValueRefusalKind,_:&str)->Self{Self} pub fn invariant(_:&str)->Self{Self}}
    #[derive(Debug)] pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError>{pub result:Result<T,E>,pub work:u128}
    pub struct RetainedAllocationEffect {pub remaining:u64,pub done:u64,pub grant:RetainedCloneGrant}
    impl RetainedAllocationEffect {pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)} pub fn grant(&self)->RetainedCloneGrant{self.grant} pub fn performed_boundary(&self)->u64{self.done} pub fn performed_since(&self,b:u64)->Result<u128,ValueError>{Ok((self.done-b) as u128)} pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if self.remaining<n{return Ok(false)}self.remaining-=n;self.done+=n;Ok(true)}}
}
"""
addon=r"""
use crate::semio_framework_value_control_contract;
use semio_framework_value_control_contract::*;
use std::mem::size_of;
const FANOUT:usize=16;
#[derive(Debug)] enum PagedListRefusalKind {OwnershipLimit,InvariantViolated}
#[derive(Debug)] struct PagedListError {kind:PagedListRefusalKind, reason:&'static str}
impl From<PagedListError> for ValueError{fn from(_:PagedListError)->Self{ValueError}}
enum Page<T>{Branch{height:usize,children:[Vec<Page<T>>;FANOUT]},Leaf{items:Vec<T>,slots:usize}}
struct PagedList<T,const N:usize>{root:Vec<Page<T>>,length:usize,capacity:usize,payload_page_bytes:usize}
impl<T,const N:usize> PagedList<T,N>{
    fn has_reserved_slot(&self)->bool {self.length<self.capacity}
METHODS
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] struct PathEntry{node:usize,right:bool}
pub fn live_paths()->usize{ALIVE.load(std::sync::atomic::Ordering::SeqCst)}
static ALIVE:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
struct PathOwner{list:PagedList<PathEntry,4096>}
impl PathOwner {
 fn new()->Self {
  ALIVE.fetch_add(1,std::sync::atomic::Ordering::SeqCst);
  Self{list:PagedList{root:vec![Page::Leaf{items:Vec::with_capacity(AVL_DEPTH),slots:AVL_DEPTH}],length:0,capacity:AVL_DEPTH,payload_page_bytes:AVL_DEPTH*size_of::<PathEntry>()}}
 }
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:usize::MAX,maximum_depth:usize::MAX}}
 fn push(&mut self,value:PathEntry){
  let q=self.list.push_reserved_source_work_demand().unwrap();let mut input=Some(value);
  let denied=self.list.push_reserved_source_step(&mut input,1,Self::grant());assert_eq!(denied.work,0);assert_eq!(input,Some(value));
  let outcome=self.list.push_reserved_source_step(&mut input,q,Self::grant());assert_eq!(outcome.work,q as u128);assert!(matches!(outcome.result,Ok(RetainedCloneStep::Complete(_))));assert!(input.is_none());
 }
 fn pop(&mut self)->PathEntry{
  let q=self.list.pop_source_work_demand().unwrap();let mut output=None;
  let mut effect=RetainedAllocationEffect{remaining:1,done:0,grant:Self::grant()};let denied=self.list.pop_source_step(&mut output,&mut effect);assert_eq!(denied.work,0);assert!(output.is_none());
  let mut effect=RetainedAllocationEffect{remaining:q,done:0,grant:Self::grant()};let done=self.list.pop_source_step(&mut output,&mut effect);assert_eq!(done.work,q as u128);assert!(matches!(done.result,Ok(RetainedCloneStep::Complete(_))));output.unwrap()
 }
}
impl Drop for PathOwner{fn drop(&mut self){ALIVE.fetch_sub(1,std::sync::atomic::Ordering::SeqCst);}}
""".replace('METHODS',methods)
law=prior['law'].replace('let amount=retired.next_release_bytes();','let alive_before=staged::live_paths();let amount=retired.next_release_bytes();').replace('assert!(staged::insertion(&retired).is_none());','assert!(staged::insertion(&retired).is_none());assert_eq!(staged::live_paths()+1,alive_before);')
harness=root+'\nmod old {'+prior['original']+prior['layout']+'}\nmod staged {'+addon+staged+prior['probe']+prior['layout']+'}\n'+law
gen=p/'🗑️generated';gen.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='paged-overlap-',dir=gen) as temp:
    src=Path(temp)/'proof.rs';binary=Path(temp)/'proof';src.write_text(harness)
    subprocess.run(['rustc','--edition=2024','-Awarnings',str(src),'-o',str(binary)],check=True,timeout=60)
    subprocess.run([str(binary)],check=True,timeout=30)
print('actual path bodies wired to overlap AVL; randomized live scanner parity and early cleanup passed')
