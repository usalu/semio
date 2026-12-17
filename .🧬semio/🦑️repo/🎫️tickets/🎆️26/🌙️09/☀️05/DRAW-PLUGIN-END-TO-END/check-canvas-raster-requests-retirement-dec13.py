"""🧪 Compare real private raster retirement receipts with native allocation releases."""
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
collector = (ticket / 'canvas-raster-requests-dec13.rs').read_text()
retirement = (ticket / 'canvas-raster-requests-retirement-dec13.rs').read_text().split('\n', 1)[1]
stub = '''
extern crate self as semio_framework_job;
#[derive(Clone,Copy,Default)] pub struct RetainedCloneGrant {pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
#[derive(Default)] pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
const RASTER_UPLOAD_KEY_BYTE_CAPACITY:usize=512; const RASTER_UPLOAD_BYTE_CAPACITY:usize=65536;
pub enum RasterUploadRefusal {Busy,Invalid(&'static str)}
fn queue_canvas_image_upload_sized(_: &str,_:&str,_:&str)->(Result<String,RasterUploadRefusal>,usize){panic!("retirement must not publish")}
'''
tests = '''
use std::alloc::{GlobalAlloc,Layout,System}; use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
struct Count; static RECORD:AtomicBool=AtomicBool::new(false);static RELEASED:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count { unsafe fn alloc(&self,l:Layout)->*mut u8 {unsafe{System.alloc(l)}} unsafe fn dealloc(&self,p:*mut u8,l:Layout){if RECORD.load(Ordering::SeqCst){RELEASED.fetch_add(l.size(),Ordering::SeqCst);}unsafe{System.dealloc(p,l)}} }
#[global_allocator] static ALLOC:Count=Count;
#[test] fn retire_requests_one_allocation_at_a_time() {
 let mut requests=CanvasRasterRequests::new(4,10000);
 requests.collect("surface","a","data:image/a").unwrap(); requests.collect("surface","b","data:image/b").unwrap();
 let mut owner=CanvasRasterRequestsRetirement::new(requests); let mut count=0;
 while !owner.is_empty() {
  let demand=owner.next_demand().unwrap(); let (done,receipt)=owner.close_step(RetainedCloneGrant::default()).unwrap();assert!(!done);assert_eq!(receipt.copied_items,0);
  RELEASED.store(0,Ordering::SeqCst);RECORD.store(true,Ordering::SeqCst);
  let (_,receipt)=owner.close_step(demand).unwrap();RECORD.store(false,Ordering::SeqCst);
  assert_eq!(receipt.copied_items,1);assert_eq!(receipt.released_bytes,demand.maximum_release_bytes);assert_eq!(RELEASED.load(Ordering::SeqCst),receipt.released_bytes);count+=1;
 }
 assert_eq!(count,11);assert_eq!(owner.owner.source_bytes,0); assert!(owner.close_step(RetainedCloneGrant::default()).unwrap().0);
}
#[test] fn capacity_is_retired_even_for_empty_collector() {
 let mut requests=CanvasRasterRequests::new(4,10000);requests.requests.reserve_exact(7);
 let mut owner=CanvasRasterRequestsRetirement::new(requests);let demand=owner.next_demand().unwrap();assert!(demand.maximum_release_bytes>0);
 let mut small=demand;small.maximum_release_bytes-=1;assert!(!owner.close_step(small).unwrap().0);
 RELEASED.store(0,Ordering::SeqCst);RECORD.store(true,Ordering::SeqCst);let (done,receipt)=owner.close_step(demand).unwrap();RECORD.store(false,Ordering::SeqCst);
 assert!(done);assert_eq!(RELEASED.load(Ordering::SeqCst),receipt.released_bytes);
}
'''
out = ticket / '🗑️generated'
source = out / 'canvas-raster-retirement-test.rs'
binary = out / ('canvas-raster-retirement-test.exe' if sys.platform == 'win32' else 'canvas-raster-retirement-test')
source.write_text(stub + collector + retirement + tests)
try:
    subprocess.run(['repo', 'tools', 'exec', '--light', 'rustc', '--', '--edition=2024', '--test', str(source), '-o', str(binary)], check=True)
    subprocess.run([str(binary), '--test-threads=1'], check=True)
finally:
    source.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
