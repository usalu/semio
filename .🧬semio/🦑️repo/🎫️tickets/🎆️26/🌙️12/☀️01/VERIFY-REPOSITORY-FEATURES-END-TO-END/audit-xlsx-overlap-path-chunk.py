"""🧪 Exercise a real fixed-size allocation for one AVL path chunk."""
from pathlib import Path
import json
import runpy
import subprocess
import sys
import tempfile

ticket=Path(__file__).resolve().parent
case=json.loads((ticket/"xlsx-overlap-path-chunk-cases.json").read_text())
def rows(items):
    return ",".join(f'chunk::PathStep{{node:{item["node"]},right:{str(item["right"]).lower()}}}' for item in items)
steps=rows(case["steps"])
expected=rows(case["expectedPop"])
prior=ticket/"stage-xlsx-overlap-active-insert.py"
args=sys.argv
try:
    sys.argv=[str(prior)]
    source=runpy.run_path(str(prior))["source"]
finally:
    sys.argv=args
start=source.index("const AVL_DEPTH:")
end=source.index("struct TreeRemove",start) if "struct TreeRemove" in source[start:] else source.index("/// 🧮️ Keeps pending",start)
actual=source[start:end]
chunk=(ticket/"xlsx-overlap-path-chunk.rs").read_text()
chunk=chunk[chunk.index("use std::alloc"):]
chunk += "\nimpl PathChunkOwner {pub fn observed_page(&self)->Option<usize>{self.page.as_deref().map(|p|p as *const PathChunk as usize)}}"
harness=r'''
#![allow(dead_code)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
struct Observed;
static TARGET:AtomicUsize=AtomicUsize::new(0);
static ATTEMPTS:AtomicUsize=AtomicUsize::new(0);
static ACQUIRED:AtomicUsize=AtomicUsize::new(0);
static RELEASED:AtomicUsize=AtomicUsize::new(0);
static FAIL:AtomicBool=AtomicBool::new(false);
unsafe impl GlobalAlloc for Observed {
 unsafe fn alloc(&self,l:Layout)->*mut u8 { unsafe{System.alloc(l)} }
 unsafe fn alloc_zeroed(&self,l:Layout)->*mut u8 {
  if l.size()==TARGET.load(Ordering::SeqCst) {
   ATTEMPTS.fetch_add(1,Ordering::SeqCst);
   if FAIL.load(Ordering::SeqCst){return std::ptr::null_mut()}
   let p=unsafe{System.alloc_zeroed(l)};
   if !p.is_null(){ACQUIRED.fetch_add(l.size(),Ordering::SeqCst);}
   p
  }else{unsafe{System.alloc_zeroed(l)}}
 }
 unsafe fn dealloc(&self,p:*mut u8,l:Layout){
  if l.size()==TARGET.load(Ordering::SeqCst){RELEASED.fetch_add(l.size(),Ordering::SeqCst);}
  unsafe{System.dealloc(p,l)}
 }
}
#[global_allocator] static ALLOCATOR:Observed=Observed;
ACTUAL
mod chunk { CHUNK }
fn grant(r:chunk::ChunkReceipt)->chunk::ChunkGrant{
 chunk::ChunkGrant{work:r.work,copy_bytes:r.copy_bytes,capacity_bytes:r.capacity_bytes,release_bytes:r.release_bytes}
}
fn main(){
 let entries=[STEPS];
 let expected=[EXPECTED];
 let birth=chunk::PathChunkOwner::birth_quote();
 assert!(birth.capacity_bytes>0&&birth.capacity_bytes<=4096);
 assert!(std::mem::size_of::<chunk::PathChunkOwner>()<128);
 TARGET.store(birth.capacity_bytes,Ordering::SeqCst);
 let mut owner=chunk::PathChunkOwner::default();
 let mut denied=grant(birth);denied.capacity_bytes-=1;
 assert_eq!(owner.birth(denied),chunk::ChunkStep::Denied);
 let mut denied=grant(birth);denied.copy_bytes-=1;
 assert_eq!(owner.birth(denied),chunk::ChunkStep::Denied);
 let mut denied=grant(birth);denied.work=0;
 assert_eq!(owner.birth(denied),chunk::ChunkStep::Denied);
 assert_eq!(ATTEMPTS.load(Ordering::SeqCst),0);
 FAIL.store(true,Ordering::SeqCst);
 let failure=owner.birth(grant(birth));
 FAIL.store(false,Ordering::SeqCst);
 let chunk::ChunkStep::AllocatorRefused(receipt)=failure else {panic!("expected allocation refusal")};
 assert_eq!(receipt.work,1);assert_eq!(receipt.attempted_capacity_bytes,birth.capacity_bytes);
 assert_eq!(receipt.capacity_bytes,0);assert_eq!(owner.len(),0);
 assert_eq!(ACQUIRED.load(Ordering::SeqCst),0);assert_eq!(ATTEMPTS.load(Ordering::SeqCst),1);
 assert_eq!(owner.birth(grant(birth)),chunk::ChunkStep::Progress(birth));assert_eq!(ATTEMPTS.load(Ordering::SeqCst),2);
 let owner_address=&owner as *const _ as usize;let page_address=owner.observed_page().unwrap();
 assert_eq!(ACQUIRED.load(Ordering::SeqCst),birth.capacity_bytes);
 let entry=chunk::PathChunkOwner::entry_quote();let mut active=ActiveInsert::new(0,None);
 for item in entries {
  let mut denied=grant(entry);denied.copy_bytes-=1;
  let before=owner.len();assert_eq!(owner.push(item,denied),chunk::ChunkStep::Denied);assert_eq!(owner.len(),before);
  active.parents[active.depth]=item.node;active.right[active.depth]=item.right;active.depth+=1;
  assert_eq!(owner.push(item,grant(entry)),chunk::ChunkStep::Progress(entry));
  assert_eq!(&owner as *const _ as usize,owner_address);assert_eq!(owner.observed_page(),Some(page_address));
 }
 assert_eq!(owner.push(entries[0],grant(entry)),chunk::ChunkStep::Full);
 for item in expected {
  let mut denied=grant(entry);denied.work=0;
  let before=owner.len();assert_eq!(owner.pop(denied),(chunk::ChunkStep::Denied,None));assert_eq!(owner.len(),before);
  active.depth-=1;
  assert_eq!(owner.pop(grant(entry)),(chunk::ChunkStep::Progress(entry),Some(item)));
  assert_eq!((active.parents[active.depth],active.right[active.depth]),(item.node,item.right));
 }
 assert_eq!(owner.pop(grant(entry)),(chunk::ChunkStep::Empty,None));
 let no=chunk::ChunkGrant::default();assert_eq!(owner.begin_close(no),chunk::ChunkStep::Denied);
 let close_start=chunk::ChunkGrant{work:1,copy_bytes:std::mem::size_of::<bool>(),..Default::default()};
 assert!(matches!(owner.begin_close(close_start),chunk::ChunkStep::Progress(_)));
 let release=owner.close_quote().unwrap();let mut denied=grant(release);denied.release_bytes-=1;
 assert_eq!(owner.close_step(denied),chunk::ChunkStep::Denied);assert_eq!(RELEASED.load(Ordering::SeqCst),0);
 let mut denied=grant(release);denied.copy_bytes-=1;
 assert_eq!(owner.close_step(denied),chunk::ChunkStep::Denied);assert_eq!(RELEASED.load(Ordering::SeqCst),0);
 assert_eq!(owner.close_step(grant(release)),chunk::ChunkStep::Progress(release));
 assert_eq!(RELEASED.load(Ordering::SeqCst),birth.capacity_bytes);assert!(owner.terminal_is_empty());assert_eq!(owner.observed_page(),None);
 assert_eq!(owner.push(entries[0],grant(entry)),chunk::ChunkStep::Closed);
 for cut in 0..=entries.len() {
  let mut page=chunk::PathChunkOwner::default();assert!(matches!(page.birth(grant(birth)),chunk::ChunkStep::Progress(_)));
  for item in &entries[..cut] {assert!(matches!(page.push(*item,grant(entry)),chunk::ChunkStep::Progress(_)));}
  assert!(matches!(page.begin_close(close_start),chunk::ChunkStep::Progress(_)));
  let demand=page.close_quote().unwrap();let mut denied=grant(demand);denied.release_bytes-=1;
  let before=RELEASED.load(Ordering::SeqCst);assert_eq!(page.close_step(denied),chunk::ChunkStep::Denied);assert_eq!(RELEASED.load(Ordering::SeqCst),before);
  assert!(matches!(page.close_step(grant(demand)),chunk::ChunkStep::Progress(_)));assert!(page.terminal_is_empty());
  assert_eq!(page.pop(grant(entry)),(chunk::ChunkStep::Closed,None));
 }
 assert_eq!(ACQUIRED.load(Ordering::SeqCst),RELEASED.load(Ordering::SeqCst));
 println!("chunk owner={} page={} copy-birth={} allocation/failure/retirement passed",std::mem::size_of::<chunk::PathChunkOwner>(),birth.capacity_bytes,birth.copy_bytes);
}
'''.replace("ACTUAL",actual).replace("CHUNK",chunk).replace("STEPS",steps).replace("EXPECTED",expected)
gen=ticket/"🗑️generated"
gen.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="overlap-chunk-",dir=gen) as work:
    src=Path(work)/"law.rs";exe=Path(work)/("law.exe" if sys.platform=="win32" else "law")
    src.write_text(harness)
    subprocess.run(["rustc","--edition=2024","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60)
    subprocess.run([str(exe)],check=True,timeout=10)
print("actual AVL path storage and neutral chunk parity passed")
