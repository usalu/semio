"""🧪 Compare real scope-plan retirement receipts with native allocator releases."""
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
scope = (ticket / 'wgpu-group-scopes-dec13.rs').read_text()
types = scope.split('/// 🎨 A validated isolated surface, composited once against its parent at close.\n', 1)[1].split('/// ⚠️ Rejects the entire plan', 1)[0]
stub = '''
extern crate self as semio_framework_job;
extern crate self as semio_renderer_wgpu_scene_state;
#[derive(Clone, Copy, Default)] pub struct RetainedCloneGrant { pub maximum_items:usize, pub maximum_copy_bytes:usize, pub maximum_capacity_bytes:usize, pub maximum_release_bytes:usize, pub maximum_depth:usize }
#[derive(Default)] pub struct RetainedCloneProgress { pub copied_items:usize, pub copied_bytes:usize, pub retained_capacity_bytes:usize, pub released_bytes:usize }
'''
tests = '''
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
struct Count;
static RECORD: AtomicBool = AtomicBool::new(false);
static RELEASED: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count {
 unsafe fn alloc(&self,l:Layout)->*mut u8 { unsafe {System.alloc(l)} }
 unsafe fn dealloc(&self,p:*mut u8,l:Layout) { if RECORD.load(Ordering::SeqCst) { RELEASED.fetch_add(l.size(),Ordering::SeqCst); } unsafe {System.dealloc(p,l)} }
}
#[global_allocator] static ALLOC:Count=Count;
#[path = "../canvas-scope-plan-retirement-dec13.rs"] mod retirement;
use retirement::CanvasScopePlanRetirement;
fn owned(text:&str,capacity:usize)->String { let mut s=String::with_capacity(capacity);s.push_str(text);s }
fn plan()->Vec<CanvasScopeOp> {
 let mut v=Vec::with_capacity(11);
 v.push(CanvasScopeOp::Begin(CanvasScope {identity:CanvasScopeIdentity::Group(owned("group",29)),opacity:0.5,blend_mode:owned("multiply",37)}));
 v.push(CanvasScopeOp::Begin(CanvasScope {identity:CanvasScopeIdentity::Layer(3),opacity:1.,blend_mode:owned("normal",23)}));
 v.push(CanvasScopeOp::Paint(3)); v.push(CanvasScopeOp::End(CanvasScopeIdentity::Layer(3)));
 v.push(CanvasScopeOp::End(CanvasScopeIdentity::Group(owned("group",31)))); v
}
#[test] fn releases_each_exact_allocation_and_refuses_underfunding() {
 let mut owner=CanvasScopePlanRetirement::new(plan()); let mut total=0; let mut steps=0;
 while !owner.is_empty() {
  let demand=owner.next_demand().unwrap();
  let (done,receipt)=owner.close_step(RetainedCloneGrant::default()).unwrap(); assert!(!done); assert_eq!(receipt.copied_items,0);
  RELEASED.store(0,Ordering::SeqCst); RECORD.store(true,Ordering::SeqCst);
  let (_,receipt)=owner.close_step(demand).unwrap(); RECORD.store(false,Ordering::SeqCst);
  assert_eq!(receipt.copied_items,1); assert_eq!(receipt.released_bytes,demand.maximum_release_bytes);
  assert_eq!(RELEASED.load(Ordering::SeqCst),receipt.released_bytes);
  total+=receipt.released_bytes; steps+=1;
 }
 assert_eq!(steps,10); assert_eq!(total,29+37+23+31+11*std::mem::size_of::<CanvasScopeOp>());
 assert!(owner.close_step(RetainedCloneGrant::default()).unwrap().0);
}
#[test] fn zero_length_allocated_string_is_not_discarded_early() {
 let mut v=Vec::new(); v.push(CanvasScopeOp::End(CanvasScopeIdentity::Group(String::with_capacity(19))));
 let mut owner=CanvasScopePlanRetirement::new(v); assert_eq!(owner.next_demand().unwrap().maximum_release_bytes,19);
 let mut under=owner.next_demand().unwrap();under.maximum_release_bytes=18;
 assert!(!owner.close_step(under).unwrap().0);assert_eq!(owner.next_demand().unwrap().maximum_release_bytes,19);
 while !owner.is_empty() {let grant=owner.next_demand().unwrap();owner.close_step(grant).unwrap();}
}
'''
out = ticket / '🗑️generated'
source = out / 'canvas-scope-retirement-test.rs'
binary = out / ('canvas-scope-retirement-test.exe' if sys.platform == 'win32' else 'canvas-scope-retirement-test')
source.write_text(stub + types + tests)
try:
    subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--', '--edition=2024', '--test', str(source), '-o', str(binary)], check=True)
    subprocess.run([str(binary), '--test-threads=1'], check=True)
finally:
    source.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
